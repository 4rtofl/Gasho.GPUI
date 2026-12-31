// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The bubble over the message box (4rtofl/Gasho.GPUI#882, its 完了の条件 1 to 7), in a window.

use std::time::Duration;

use gasho_gpui::session_ui_state::PendingState;
use gasho_gpui::state::{CLAUDE, CommandResult};
use gpui::{Bounds, Entity, Modifiers, Pixels, TestAppContext, VisualTestContext, size};
use serde_json::{Value, json};

use super::super::input::InputEvent;
use super::super::parts::window_for_test;
use super::super::tests::root_for_test;
use super::super::{Screen, Sending};
use super::bubble::{Source, State};
use super::*;

const REFUSED: &str = "/rewind は Gasho から送れません。ターミナルで送ってください。";
const UNSENT: &str = "接続が切れ、最後の指示が届いたか分かりません。";
const WARNED: &str = "次の返答は会話をすべて読み直すので、時間とトークンが多くかかります。";
const UNANSWERABLE: &str = "この確認は Gasho から答えられません。ターミナルか公式アプリで答えてください。";

/// A window `width` wide on the session s1, idle, with what `session` says of it besides.
fn window_at(app: &mut TestAppContext, width: f32, session: Value) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window_for_test(app, |cx| {
        let root = root_for_test("m1", "s1", cx);
        cx.subscribe(&root.message_box(cx), |root: &mut Root, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Edited) {
                root.box_rewritten(cx);
            }
        })
        .detach();
        root
    });
    cx.simulate_resize(size(px(width), px(900.)));
    change(&root, cx, true, session);
    (root, cx)
}

fn window(app: &mut TestAppContext, session: Value) -> (Entity<Root>, &mut VisualTestContext) {
    window_at(app, 1200., session)
}

/// The working server, `connected` or not, says `session` of s1 now.
fn change(root: &Entity<Root>, cx: &mut VisualTestContext, connected: bool, session: Value) {
    let mut info = json!({"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"});
    info.as_object_mut()
        .expect("an object")
        .extend(session.as_object().expect("an object").clone());
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        let machine = json!({"id": "m1", "name": "box", "connected": connected, "sessions": [info]});
        live.machines.list = vec![serde_json::from_value(machine).expect("a machine")].into();
        live.follow_open_session();
        root.sync_pending_for_machines(cx);
    });
    settle(root, cx);
}

/// Drawn again once what moves has come to rest.
fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
    draw(root, cx);
    cx.executor().advance_clock(Duration::from_secs(1));
    draw(root, cx);
}

fn draw(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
}

/// What the bubble drawn says, and of what.
fn shown(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<(Source, String)> {
    settle(root, cx);
    let said = root.read_with(cx, |root, cx| {
        let Screen::Connected(live) = &root.screen else {
            unreachable!("the tests' window is connected")
        };
        let (machine, session) = live.open_session().expect("s1 is open");
        let detail = root.detail_ref().expect("s1 is open");
        bubble::said(machine, session, detail, root.unsent_view(detail, cx), false)
            .map(|said| (said.source, said.text.to_string()))
    });
    assert_eq!(cx.debug_bounds("composer-bubble").is_some(), said.is_some(), "{said:?}");
    said
}

fn says(source: Source, text: &str) -> Option<(Source, String)> {
    Some((source, text.to_owned()))
}

#[track_caller]
fn at(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is drawn"))
}

fn click(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &'static str) {
    let center = at(cx, selector).center();
    cx.simulate_click(center, Modifiers::none());
    settle(root, cx);
}

/// `text` is sent, and gasho-daemon answers `result`.
fn send(root: &Entity<Root>, cx: &mut VisualTestContext, text: &str, result: Value) {
    let result: CommandResult = serde_json::from_value(result).expect("a result");
    root.update(cx, |root, cx| {
        root.composer
            .as_mut(cx)
            .sending_inputs
            .push(Sending::for_test(("m1", "s1"), "r1", text));
        root.handle_input_result("r1", &result, cx);
    });
    settle(root, cx);
}

fn refuse(root: &Entity<Root>, cx: &mut VisualTestContext) {
    send(root, cx, "/rewind", json!({"ok": false, "error": REFUSED}));
}

/// The connection is lost before the results of `texts` come.
fn lose(root: &Entity<Root>, cx: &mut VisualTestContext, texts: &[&str]) {
    root.update(cx, |root, cx| {
        for text in texts {
            root.composer
                .as_mut(cx)
                .sending_inputs
                .push(Sending::for_test(("m1", "s1"), text, text));
        }
        root.clear_inflight_inputs(cx);
    });
    settle(root, cx);
}

/// The message box is written in by hand.
fn write(root: &Entity<Root>, cx: &mut VisualTestContext, text: &str) {
    root.update(cx, |root, cx| {
        root.message_box(cx)
            .update(cx, |input, cx| input.edit_text_at(text, text.len(), cx));
    });
    settle(root, cx);
}

fn value(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
    root.read_with(cx, |root, cx| root.message_box(cx).read(cx).text().to_owned())
}

/// `text`, sent and not delivered yet.
fn sent(text: &str) -> Pending {
    Pending {
        text: text.into(),
        files: vec![],
        state: PendingState::Sent,
        request_id: text.into(),
        after: 0,
        while_working: false,
        sent_at: None,
        page: false,
        at: now_ms(),
    }
}

/// An instruction sent now reaches the session: its conversation shows it.
fn deliver(root: &Entity<Root>, cx: &mut VisualTestContext, text: &str) {
    root.update(cx, |root, cx| {
        root.pending_inputs
            .insert(("m1".to_owned(), "s1".to_owned()), vec![sent(text)]);
        let entry = json!({
            "uuid": "u1", "ts": "2100-01-01T00:00:00Z", "role": "user", "blocks": [{"type": "text", "text": text}]
        });
        let mut transcript = root.detail_mut().expect("s1 is open").transcript_mut();
        transcript
            .entries
            .push(serde_json::from_value(entry).expect("an entry"));
        drop(transcript);
        root.settle_open_pending(cx);
        assert!(root.pending_inputs.is_empty(), "it is delivered");
    });
    settle(root, cx);
}

// 完了の条件 1.
#[test]
fn a_command_not_sent_is_told_in_one_bubble_over_the_box_and_not_under_it() {
    for (width, profile) in [(1200., None), (600., None), (1200., Some("chat"))] {
        let mut app = TestAppContext::single();
        let (root, cx) = window_at(&mut app, width, json!({"profile": profile}));
        assert_eq!(shown(&root, cx), None);
        let foot = |cx: &mut VisualTestContext| at(cx, "composer-column").bottom() - at(cx, "message-box").bottom();
        let under = foot(cx);
        root.update(cx, |root, _| {
            let skill = serde_json::from_value(json!({"name": "rewind-all"})).expect("a skill");
            root.detail_mut().expect("s1 is open").skills = Some(vec![skill]);
        });

        refuse(&root, cx);
        assert_eq!(shown(&root, cx), says(Source::Failed, REFUSED), "{width} {profile:?}");
        assert_eq!(value(&root, cx), "/rewind", "it is back in the box");
        assert!(
            root.read_with(cx, |root, cx| root.slash_matches(cx).is_none()),
            "no list over the bubble"
        );
        let (bubble, message_box) = (at(cx, "composer-bubble"), at(cx, "message-box"));
        assert_eq!(bubble.left(), message_box.left() + px(12.));
        assert_eq!(bubble.bottom() + px(10.), message_box.top());
        assert!(bubble.right() <= message_box.right() - px(12.));
        assert_eq!(foot(cx), under, "nothing is said under the box");
    }
}

// 完了の条件 2.
#[test]
fn what_was_not_sent_is_told_before_what_may_not_have_been_and_that_before_a_notice() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    send(&root, cx, "続けて", json!({"ok": true, "warning": WARNED}));
    assert_eq!(shown(&root, cx), says(Source::Notice, WARNED));
    lose(&root, cx, &["直して"]);
    assert_eq!(shown(&root, cx), says(Source::Unsent, UNSENT));
    refuse(&root, cx);
    assert_eq!(shown(&root, cx), says(Source::Failed, REFUSED));
}

// 完了の条件 3: however many inputs may not have been sent.
#[test]
fn the_bubble_is_closed_by_its_button() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    refuse(&root, cx);
    click(&root, cx, "bubble-close");
    assert_eq!(shown(&root, cx), None);
    lose(&root, cx, &["one", "two"]);
    click(&root, cx, "bubble-close");
    assert_eq!(shown(&root, cx), None);
    send(&root, cx, "続けて", json!({"ok": true, "warning": WARNED}));
    click(&root, cx, "bubble-close");
    assert_eq!(shown(&root, cx), None);

    // What the session's state says stays closed until it is so anew.
    let waiting = json!({"status": "waiting", "waitingFor": "input needed"});
    change(&root, cx, true, waiting.clone());
    assert_eq!(shown(&root, cx), says(Source::State(State::Unanswerable), UNANSWERABLE));
    click(&root, cx, "bubble-close");
    assert_eq!(shown(&root, cx), None);
    change(&root, cx, true, waiting.clone());
    assert_eq!(shown(&root, cx), None, "still the same");
    change(&root, cx, true, json!({}));
    change(&root, cx, true, waiting);
    assert!(shown(&root, cx).is_some(), "it waits anew");
}

// 完了の条件 4.
#[test]
fn the_bubble_goes_as_the_message_is_rewritten() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    refuse(&root, cx);
    write(&root, cx, "/rewin");
    assert_eq!(shown(&root, cx), None);
    lose(&root, cx, &["直して"]);
    write(&root, cx, "ほかの指示");
    assert_eq!(shown(&root, cx), None);
    send(&root, cx, "続けて", json!({"ok": true, "warning": WARNED}));
    write(&root, cx, "もう 1 つ");
    assert_eq!(shown(&root, cx), None);
}

// 完了の条件 5.
#[test]
fn the_bubble_goes_as_the_next_instruction_is_delivered() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    send(&root, cx, "続けて", json!({"ok": true, "warning": WARNED}));
    assert!(shown(&root, cx).is_some());
    deliver(&root, cx, "次の指示");
    assert_eq!(shown(&root, cx), None);

    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    lose(&root, cx, &["直して"]);
    assert!(shown(&root, cx).is_some());
    deliver(&root, cx, "次の指示");
    assert_eq!(shown(&root, cx), None);
}

// One sent before it says nothing of it, as the conversation is read again.
#[test]
fn what_may_not_have_been_sent_stays_as_one_sent_before_it_is_delivered() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    root.update(cx, |root, _| {
        root.pending_inputs
            .insert(("m1".to_owned(), "s1".to_owned()), vec![sent("前の指示")]);
    });
    lose(&root, cx, &["直して"]);
    deliver(&root, cx, "前の指示");
    assert_eq!(shown(&root, cx), says(Source::Unsent, UNSENT));
}

// What was not sent, or may not have been, stays as the work ends: it is read. A notice goes.
#[test]
fn a_notice_goes_as_the_session_s_state_changes_and_what_was_not_sent_stays() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({"status": "busy"}));
    send(&root, cx, "続けて", json!({"ok": true, "warning": WARNED}));
    change(&root, cx, true, json!({"status": "busy"}));
    assert!(shown(&root, cx).is_some(), "nothing changed");
    change(&root, cx, true, json!({}));
    assert_eq!(shown(&root, cx), None);

    refuse(&root, cx);
    change(&root, cx, true, json!({"status": "busy"}));
    assert_eq!(shown(&root, cx), says(Source::Failed, REFUSED));
    click(&root, cx, "bubble-close");
    lose(&root, cx, &["直して"]);
    change(&root, cx, false, json!({}));
    change(&root, cx, true, json!({}));
    assert_eq!(shown(&root, cx), says(Source::Unsent, UNSENT));
}

// 完了の条件 6.
#[test]
fn the_button_in_the_bubble_puts_what_may_not_have_been_sent_back() {
    for width in [1200., 600.] {
        let mut app = TestAppContext::single();
        let (root, cx) = window_at(&mut app, width, json!({}));
        lose(&root, cx, &["直して"]);
        assert_eq!(shown(&root, cx), says(Source::Unsent, UNSENT), "{width}");
        assert_eq!(value(&root, cx), "", "not before it is asked for");
        let (bubble, button) = (at(cx, "composer-bubble"), at(cx, "bubble-put-back"));
        assert!(
            button.left() > bubble.left() && button.right() < bubble.right(),
            "{width}"
        );
        click(&root, cx, "bubble-put-back");
        assert_eq!(value(&root, cx), "直して", "{width}");
        assert_eq!(shown(&root, cx), None, "{width}");
    }
}

// 完了の条件 7: an input to go into the work going on, with and without something to answer.
#[test]
fn what_waits_is_said_to_wait_for_an_answer_only_while_something_is_asked() {
    let queued: Vec<WaitingInput> =
        serde_json::from_value(json!([{"id": "q1", "text": "それと", "next": false}])).expect("what waits");
    let note = |asking: bool| waiting_rows(&[], Some(&queued), CLAUDE, 3, asking)[0].note.clone();
    assert_eq!(note(true), "確認に答えたら届きます");
    assert_eq!(note(false), "今の手順が終わったら届きます");

    let session = |fields: Value| -> SessionInfo {
        let mut info = json!({"sessionId": "s1", "cwd": "/repo", "managed": true});
        info.as_object_mut()
            .expect("an object")
            .extend(fields.as_object().expect("an object").clone());
        serde_json::from_value(info).expect("a session")
    };
    assert!(!asking(&session(json!({"status": "busy"}))));
    assert!(!asking(&session(json!({"status": "idle"}))));
    assert!(asking(&session(json!({"status": "waiting"}))));
    let request = json!([{"id": "p1", "toolName": "Bash", "input": "{}"}]);
    assert!(asking(&session(
        json!({"status": "busy", "permissionRequests": request})
    )));
}

// A long text goes on in lines, the bubble within the box's sides.
#[test]
fn a_long_text_goes_on_in_lines_within_the_box_s_sides() {
    let mut app = TestAppContext::single();
    let (root, cx) = window_at(&mut app, 420., json!({}));
    send(&root, cx, "直して", json!({"ok": false, "error": REFUSED.repeat(4)}));
    let (bubble, message_box) = (at(cx, "composer-bubble"), at(cx, "message-box"));
    assert!(
        bubble.right() <= message_box.right() - px(12.),
        "{bubble:?} over {message_box:?}"
    );
    assert!(at(cx, "bubble-text").size.height >= px(48.));
    assert!(at(cx, "bubble-close").right() < bubble.right());
}

// As the other bubbles (4rtofl/Gasho.Epic#1754): it comes in 160ms, 4px up, and goes in 120ms, while it can be neither
// pressed nor stopped at; the room it had goes with it.
#[gpui::test]
fn the_bubble_moves_as_it_comes_and_goes(app: &mut TestAppContext) {
    let (root, cx) = window(app, json!({}));
    let say = |cx: &mut VisualTestContext, error: Option<&'static str>| {
        root.update(cx, |root, _| {
            root.detail_mut().expect("s1 is open").error = error.map(Into::into)
        });
        draw(&root, cx);
    };
    let wait = |cx: &mut VisualTestContext, ms: u64| {
        cx.executor().advance_clock(Duration::from_millis(ms));
        draw(&root, cx);
    };
    say(cx, Some(REFUSED));
    let from = at(cx, "composer-bubble");
    wait(cx, 200);
    let there = at(cx, "composer-bubble");
    assert_eq!(from.top() - there.top(), px(4.), "it comes 4px up");

    say(cx, None);
    assert!(cx.debug_bounds("composer-bubble").is_none(), "it is told no more");
    assert!(cx.debug_bounds("bubble-close").is_some(), "but still there as it goes");
    wait(cx, 150);
    assert!(cx.debug_bounds("bubble-close").is_none(), "gone");

    cx.update(|_, cx| super::super::anim::set_motion_reduced(cx, true));
    say(cx, Some(REFUSED));
    assert_eq!(at(cx, "composer-bubble"), there, "with less motion, there at once");
    say(cx, None);
    assert!(cx.debug_bounds("bubble-close").is_none(), "and gone at once");
}
