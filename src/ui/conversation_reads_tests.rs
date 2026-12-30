// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The pages of the open conversation, from what the person does and what gasho-hub answers to what the screen has of
//! them and asks for in turn (4rtofl/Gasho.Epic#2031).

use std::time::Duration;

use gasho_gpui::state::{HubToClient, Transcript, not_connected, result_lost};
use gasho_gpui::store::Reducer;
use gasho_gpui::store::conversation::{Conversation, Effect, Input, Page, Reading};
use gasho_gpui::ws;
use gpui::{AppContext, Context, Entity, TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use super::connection_tests::{connected, hub, online, register, to_register};
use super::parts::run_until;
use super::reconnect::tests::{end, tried};
use super::sidebar::heading::tests::{connect_to, live};
use super::test_hub::Server;
use super::tests::{hub_event, root_for_test};
use super::{Detail, Error, Loading, PAGE, Root, Route, Screen};

const WAIT: Duration = Duration::from_secs(5);

fn snapshot() -> Value {
    let session = |id: &str| json!({"sessionId": id, "cwd": "/repo", "managed": true, "status": "idle"});
    json!({"type": "snapshot", "machines": [{
        "id": "m1", "name": "box", "connected": true, "sessions": [session("s1"), session("s2")]
    }]})
}

/// The entries of `session` from `start` up to `end`, of 110.
fn page(session: &str, start: u64, end: u64) -> Value {
    let entries: Vec<_> = (start..end)
        .map(|i| json!({"uuid": format!("{session}-{i}"), "role": "user", "blocks": []}))
        .collect();
    json!({"type": "transcript.page", "machine": "m1", "sessionId": session, "start": start, "total": 110, "entries": entries})
}

/// The latest page, with the turns of the whole conversation.
fn latest(session: &str, start: u64) -> Value {
    let mut page = page(session, start, 110);
    page["turns"] = json!([
        {"index": 0, "uuid": format!("{session}-0"), "prompt": "最初"},
        {"index": 105, "uuid": format!("{session}-105"), "prompt": "最新"}
    ]);
    page
}

fn failed_page(session: &str, error: &str) -> Value {
    json!({"type": "transcript.page", "machine": "m1", "sessionId": session, "error": error})
}

fn append(session: &str, uuid: &str) -> Value {
    json!({"type": "transcript.append", "machine": "m1", "sessionId": session,
        "entries": [{"uuid": uuid, "role": "assistant", "blocks": []}]})
}

fn turn(session: &str, index: u64) -> Value {
    json!({"type": "transcript.turn", "machine": "m1", "sessionId": session,
        "turn": {"index": index, "uuid": format!("{session}-{index}"), "prompt": "次"}})
}

fn message(json: &Value) -> HubToClient {
    serde_json::from_value(json.clone()).expect("a message this app reads")
}

fn failed(page: Page, error: &str) -> Reading {
    Reading::Failed {
        page,
        error: error.into(),
    }
}

fn transcript(detail: &Detail) -> &Transcript {
    &detail.transcript
}

fn reading(detail: &Detail) -> Reading {
    match (detail.loading, &detail.older_error, &detail.transcript_error) {
        (Some(Loading::Last), ..) => Reading::Waiting(Page::Latest),
        (Some(Loading::Older), ..) => Reading::Waiting(Page::Older),
        (None, Some(error), _) => failed(Page::Older, error),
        (None, None, Some(error)) => failed(Page::Latest, error),
        (None, None, None) => Reading::Idle,
    }
}

fn open(root: &mut Root, session: &str, cx: &mut Context<Root>) {
    let route = Route::Session {
        machine: "m1".into(),
        session_id: session.into(),
    };
    root.show_session("m1", session, route, cx);
}

/// What the reducer makes of what is done, for the screen to be compared with.
struct Expected {
    conversation: Conversation,
    asks: Vec<Value>,
}

impl Expected {
    fn take(&mut self, input: Input) {
        let next = self.conversation.clone().reduce(input);
        self.conversation = next.state;
        for effect in next.effects {
            if let Effect::Send(ask) = effect {
                self.asks
                    .push(serde_json::to_value(ask).expect("a message of gasho-hub's"));
            }
        }
    }

    fn read(&mut self, page: Page, limit: u64) {
        self.take(Input::Read { page, limit });
    }

    #[track_caller]
    fn is_shown_by(&self, root: &mut Root) {
        let detail = live(root).detail.as_ref().expect("a conversation is open");
        assert_eq!(reading(detail), *self.conversation.reading());
        // Whether the turns were asked for tells nothing until the answer to it.
        let awaited = matches!(self.conversation.reading(), Reading::Waiting(_));
        let of = |transcript: &Transcript| {
            let mut transcript = transcript.clone();
            transcript.asked_turns |= awaited;
            transcript
        };
        assert_eq!(of(transcript(detail)), of(self.conversation.transcript()));
    }
}

// The condition 1 of 4rtofl/Gasho.GPUI#1116. Not a `#[gpui::test]`, nor are the others, as those of the working servers.
#[test]
fn what_is_read_of_a_conversation_leaves_the_screen_with_what_the_reducer_makes_of_it() {
    let mut app = TestAppContext::single();
    app.executor().allow_parking();
    let root = app.new(|cx| root_for_test("m1", "s1", cx));
    root.update(&mut app, |root, cx| {
        let sent = connect_to(root, vec!["transcript.get"], cx);
        let known = transcript(live(root).detail.as_ref().unwrap()).clone();
        let mut expected = Expected {
            conversation: Conversation::new(known),
            asks: Vec::new(),
        };
        let tell = |root: &mut Root, expected: &mut Expected, told: Value, cx: &mut Context<Root>| {
            expected.take(Input::Message(message(&told)));
            root.ws_event(hub_event(told), cx);
        };

        // A connection: the conversation open is read again.
        root.ws_event(hub_event(snapshot()), cx);
        expected.take(Input::ConnectionLost);
        expected.read(Page::Latest, PAGE);
        expected.is_shown_by(root);

        // Another one is opened.
        open(root, "s2", cx);
        expected.conversation = Conversation::new(Transcript::new("m1", "s2"));
        expected.read(Page::Latest, PAGE);
        expected.is_shown_by(root);
        // What comes before its page is kept with it.
        tell(root, &mut expected, append("s2", "s2-109"), cx);
        expected.is_shown_by(root);
        tell(root, &mut expected, latest("s2", 90), cx);
        expected.is_shown_by(root);

        // Back to its first turn, whose entries are older than those read.
        root.go_page(0, cx);
        expected.read(Page::Older, 90);
        expected.is_shown_by(root);
        tell(root, &mut expected, failed_page("s2", "読めません"), cx);
        assert_eq!(*expected.conversation.reading(), failed(Page::Older, "読めません"));
        expected.is_shown_by(root);
        // Not read again on its own, but as it is asked for.
        root.go_page(1, cx);
        root.go_page(0, cx);
        expected.is_shown_by(root);
        root.retry_older(cx);
        expected.read(Page::Older, PAGE);
        expected.is_shown_by(root);
        // Not back to the turn yet: what is before is read on.
        tell(root, &mut expected, page("s2", 40, 90), cx);
        expected.read(Page::Older, PAGE);
        expected.is_shown_by(root);

        // The connection is lost meanwhile, and comes back.
        root.ws_event(ws::Event::Reconnecting { error: "lost".into() }, cx);
        expected.take(Input::ConnectionLost);
        assert_eq!(*expected.conversation.reading(), failed(Page::Older, &result_lost()));
        expected.is_shown_by(root);
        root.ws_event(hub_event(snapshot()), cx);
        expected.read(Page::Latest, PAGE);
        expected.is_shown_by(root);

        // The latest page fails, and is asked for again as the conversation is opened again.
        tell(root, &mut expected, failed_page("s2", "開けません"), cx);
        // The page shown is of older entries: they are read.
        expected.read(Page::Older, PAGE);
        expected.is_shown_by(root);
        tell(root, &mut expected, page("s2", 0, 40), cx);
        expected.is_shown_by(root);
        root.ws_event(hub_event(snapshot()), cx);
        expected.read(Page::Latest, PAGE);
        tell(root, &mut expected, failed_page("s2", "開けません"), cx);
        assert_eq!(*expected.conversation.reading(), failed(Page::Latest, "開けません"));
        expected.is_shown_by(root);
        open(root, "s2", cx);
        expected.read(Page::Latest, PAGE);
        expected.is_shown_by(root);
        tell(root, &mut expected, latest("s2", 90), cx);
        tell(root, &mut expected, turn("s2", 110), cx);
        tell(root, &mut expected, append("s2", "s2-110"), cx);
        expected.is_shown_by(root);
        assert_eq!(*expected.conversation.reading(), Reading::Idle);

        let sent: Vec<_> = std::iter::from_fn(sent).collect();
        assert_eq!(sent, expected.asks);

        // Not connected any more.
        live(root).ws = None;
        root.ws_event(hub_event(snapshot()), cx);
        expected.read(Page::Latest, PAGE);
        expected.take(Input::NotSent {
            error: Error::Other(not_connected().into()).to_string(),
        });
        expected.is_shown_by(root);
    });
}

// What changes with 4rtofl/Gasho.Epic#2031: the failure said is the last one.
#[test]
fn of_the_pages_that_could_not_be_read_the_last_one_alone_is_told() {
    let mut app = TestAppContext::single();
    app.executor().allow_parking();
    let root = app.new(|cx| root_for_test("m1", "s1", cx));
    root.update(&mut app, |root, cx| {
        let _sent = connect_to(root, vec!["transcript.get"], cx);
        root.ws_event(hub_event(snapshot()), cx);
        root.ws_event(hub_event(latest("s1", 90)), cx);
        root.go_page(0, cx);
        root.ws_event(hub_event(failed_page("s1", "読めません")), cx);
        let now = |root: &mut Root| reading(live(root).detail.as_ref().unwrap());
        assert_eq!(now(root), failed(Page::Older, "読めません"));

        live(root).ws = None;
        root.ws_event(hub_event(snapshot()), cx);
        let not_sent = Error::Other(not_connected().into()).to_string();
        assert_eq!(now(root), failed(Page::Latest, &not_sent));
    });
}

/// What is told of the conversation of `session` once it was left.
fn late(session: &str) -> [Value; 4] {
    [
        latest(session, 90),
        failed_page(session, "読めません"),
        append(session, "late"),
        turn(session, 110),
    ]
}

// The condition 3, of the conversation left for another.
#[test]
fn what_comes_late_for_the_conversation_left_changes_nothing_of_the_one_shown() {
    let mut app = TestAppContext::single();
    let root = app.new(|cx| root_for_test("m1", "s1", cx));
    root.update(&mut app, |root, cx| {
        let _sent = connect_to(root, vec!["transcript.get"], cx);
        root.ws_event(hub_event(snapshot()), cx);
        let shown = |root: &mut Root| {
            let detail = live(root).detail.as_ref().unwrap();
            let entries = &transcript(detail).entries;
            (transcript(detail).clone(), reading(detail), entries.as_ptr())
        };
        open(root, "s2", cx);
        let awaited = shown(root);
        assert_eq!(awaited.1, Reading::Waiting(Page::Latest));
        for told in late("s1") {
            root.ws_event(hub_event(told.clone()), cx);
            assert_eq!(shown(root), awaited, "{told}");
        }
        root.ws_event(hub_event(latest("s2", 0)), cx);
        let read = shown(root);
        assert_eq!((read.0.entries.len(), &read.1), (110, &Reading::Idle));
        for told in late("s1") {
            root.ws_event(hub_event(told.clone()), cx);
            // The entries are where they were: they are not copied either.
            assert_eq!(shown(root), read, "{told}");
        }
    });
}

fn open_reading(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<(usize, Reading)> {
    root.read_with(cx, |root, _| match &root.screen {
        Screen::Connected(live) => {
            let detail = live.detail.as_ref()?;
            Some((transcript(detail).entries.len(), reading(detail)))
        }
        _ => None,
    })
}

// The condition 3, of the sign-in that ended.
#[test]
fn what_comes_late_for_the_sign_in_that_ended_changes_nothing_of_the_next_one() {
    for revoked in [false, true] {
        let mut app = TestAppContext::single();
        let (root, cx, dir, mut socket, _sockets) = connected(&mut app, hub);
        let listed =
            |cx: &mut VisualTestContext| root.update(cx, |root, _| live(root).machines.session("m1", "s1").is_some());
        socket.tell(&snapshot());
        run_until(cx, listed);
        let before = root.read_with(cx, |root, _| root.connection.opened.expect("a connection is open"));
        root.update(cx, |root, cx| open(root, "s1", cx));
        let awaited = Some((0, Reading::Waiting(Page::Latest)));
        assert_eq!(open_reading(&root, cx), awaited);

        if revoked {
            socket.close_4401();
            run_until(cx, |cx| to_register(&root, cx));
        } else {
            root.update(cx, |root, cx| root.logout(false, cx));
            tried(&root, cx);
        }
        let come_late = |cx: &mut VisualTestContext| {
            let late = late("s1").map(hub_event);
            root.update(cx, |root, cx| root.ws_events(before, late, cx));
        };
        come_late(cx);
        assert!(to_register(&root, cx));

        let (other, others) = Server::start_hub(hub);
        register(&root, &other.url, cx);
        let mut socket = others.recv_timeout(WAIT).unwrap();
        run_until(cx, |cx| online(&root, cx));
        assert_eq!(open_reading(&root, cx), None);
        socket.tell(&snapshot());
        run_until(cx, listed);
        root.update(cx, |root, cx| open(root, "s1", cx));
        come_late(cx);
        assert_eq!(open_reading(&root, cx), awaited);
        // Its own answer is taken.
        socket.tell(&page("s1", 0, 3));
        run_until(cx, |cx| open_reading(&root, cx) == Some((3, Reading::Idle)));
        end(&root, cx, dir);
    }
}
