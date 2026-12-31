// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The reducer of the open conversation: which page of it is awaited, and what comes of it.

use gasho_gpui_core::state::{ClientToHub, HubToClient, Transcript, result_lost};
use gasho_gpui_core::store::conversation::{Conversation, Effect, Input, Page, Reading};
use gasho_gpui_core::store::{Next, Reducer};
use serde_json::{Value, json};

const LIMIT: u64 = 50;

fn message(message: Value) -> HubToClient {
    serde_json::from_value(message).expect("a message this app reads")
}

fn entries(uuids: &[&str]) -> Value {
    uuids
        .iter()
        .map(|uuid| json!({"uuid": uuid, "role": "user", "blocks": []}))
        .collect()
}

/// A page of the open conversation, which has the entries `uuids` from `start` on, of `total`.
fn page(uuids: &[&str], start: u64, total: u64) -> HubToClient {
    message(json!({
        "type": "transcript.page", "machine": "m1", "sessionId": "s1",
        "entries": entries(uuids), "start": start, "total": total,
    }))
}

fn failed_page(error: &str) -> HubToClient {
    message(json!({"type": "transcript.page", "machine": "m1", "sessionId": "s1", "error": error}))
}

fn turn(index: u64, uuid: &str, prompt: &str) -> Value {
    json!({"index": index, "uuid": uuid, "prompt": prompt})
}

fn told(turn: Value) -> HubToClient {
    message(json!({"type": "transcript.turn", "machine": "m1", "sessionId": "s1", "turn": turn}))
}

fn opened() -> Conversation {
    Conversation::new(Transcript::new("m1", "s1"))
}

fn read(conversation: Conversation, page: Page) -> Next<Conversation, Effect> {
    conversation.reduce(Input::Read { page, limit: LIMIT })
}

/// `input` taken with nothing to be done.
fn quietly(conversation: Conversation, input: Input) -> Conversation {
    let next = conversation.reduce(input);
    assert_eq!(next.effects, []);
    next.state
}

/// The conversation with its latest page: entries `c` and `d`, after `start` others.
fn loaded(start: u64) -> Conversation {
    let waiting = read(opened(), Page::Latest).state;
    quietly(waiting, Input::Message(page(&["c", "d"], start, start + 2)))
}

fn uuids(conversation: &Conversation) -> Vec<&str> {
    (conversation.transcript().entries.iter())
        .map(|e| e.uuid.as_str())
        .collect()
}

fn asks(before: Option<u64>, turns: bool) -> Effect {
    Effect::Send(ClientToHub::TranscriptGet {
        machine: "m1".into(),
        session_id: "s1".into(),
        before,
        limit: LIMIT,
        turns,
    })
}

fn failed(page: Page, error: &str) -> Reading {
    Reading::Failed {
        page,
        error: error.into(),
    }
}

#[test]
fn the_latest_page_is_asked_for_with_the_turns_and_awaited() {
    assert_eq!(*opened().reading(), Reading::Idle);
    let next = read(opened(), Page::Latest);
    assert_eq!(*next.state.reading(), Reading::Waiting(Page::Latest));
    assert_eq!(next.effects, [asks(None, true)]);
}

#[test]
fn nothing_more_is_asked_for_while_a_page_is_awaited() {
    let latest = read(opened(), Page::Latest).state;
    let older = read(loaded(10), Page::Older).state;
    for waiting in [latest, older] {
        for page in [Page::Latest, Page::Older] {
            assert_eq!(read(waiting.clone(), page), Next::state(waiting.clone()));
        }
    }
}

#[test]
fn the_older_entries_are_asked_for_only_where_there_are_some_before_those_shown() {
    assert_eq!(read(opened(), Page::Older), Next::state(opened()));
    assert_eq!(read(loaded(0), Page::Older), Next::state(loaded(0)));

    let next = read(loaded(10), Page::Older);
    assert_eq!(*next.state.reading(), Reading::Waiting(Page::Older));
    assert_eq!(next.effects, [asks(Some(10), false)]);
}

#[test]
fn the_pages_come_with_their_entries_and_the_turns() {
    let waiting = read(opened(), Page::Latest).state;
    let latest = message(json!({
        "type": "transcript.page", "machine": "m1", "sessionId": "s1",
        "entries": entries(&["c", "d"]), "start": 2, "total": 4, "turns": [turn(0, "a", "1")],
    }));
    let latest = quietly(waiting, Input::Message(latest));
    assert_eq!(uuids(&latest), ["c", "d"]);
    assert_eq!(*latest.reading(), Reading::Idle);

    let waiting = read(latest, Page::Older).state;
    let whole = quietly(waiting, Input::Message(page(&["a", "b"], 0, 4)));
    assert_eq!(uuids(&whole), ["a", "b", "c", "d"]);
    assert_eq!(whole.transcript().start, 0);
    // An older page has no turns: those that came with the latest stay.
    assert_eq!(whole.transcript().turns.as_ref().map(Vec::len), Some(1));
}

#[test]
fn a_page_no_longer_awaited_is_dropped() {
    let known = loaded(10);
    let late = Input::Message(page(&["x"], 0, 1));
    assert_eq!(quietly(known.clone(), late), known);
}

#[test]
fn a_page_that_could_not_be_read_leaves_the_entries_and_says_which_it_was() {
    for which in [Page::Latest, Page::Older] {
        let waiting = read(loaded(10), which).state;
        let told = quietly(waiting, Input::Message(failed_page("no")));
        assert_eq!(uuids(&told), ["c", "d"]);
        assert_eq!(*told.reading(), failed(which, "no"));

        let again = read(told, which);
        assert_eq!(*again.state.reading(), Reading::Waiting(which));
        assert_eq!(again.effects.len(), 1);
    }
}

#[test]
fn what_could_not_be_sent_is_not_awaited_nor_taken_for_asked() {
    let waiting = read(opened(), Page::Latest).state;
    let told = quietly(waiting, Input::NotSent { error: "off".into() });
    assert_eq!(*told.reading(), failed(Page::Latest, "off"));
    assert!(!told.transcript().asked_turns);

    // Once asked for, a conversation that came without turns has none.
    assert!(loaded(0).transcript().asked_turns);
}

#[test]
fn a_lost_connection_ends_the_wait_and_only_the_older_entries_say_so() {
    let lost = |conversation| quietly(conversation, Input::ConnectionLost);

    let latest = lost(read(opened(), Page::Latest).state);
    assert_eq!(*latest.reading(), Reading::Idle);
    assert_eq!(read(latest, Page::Latest).effects, [asks(None, true)]);

    let older = lost(read(loaded(10), Page::Older).state);
    assert_eq!(*older.reading(), failed(Page::Older, &result_lost()));
    // What was already said stays.
    assert_eq!(lost(older.clone()), older);
    assert_eq!(lost(loaded(10)), loaded(10));
}

#[test]
fn an_append_and_an_input_that_was_not_awaited_leave_the_wait_as_it_is() {
    let append = message(json!({
        "type": "transcript.append", "machine": "m1", "sessionId": "s1", "entries": entries(&["d", "e"]),
    }));
    let waiting = read(loaded(10), Page::Older).state;
    let grown = quietly(waiting, Input::Message(append));
    assert_eq!(uuids(&grown), ["c", "d", "e"]);
    assert_eq!(*grown.reading(), Reading::Waiting(Page::Older));

    assert_eq!(quietly(loaded(10), Input::NotSent { error: "off".into() }), loaded(10));
}

#[test]
fn a_turn_that_begins_is_told_but_not_one_whose_title_was_made() {
    // No page has brought the turns yet: this one will come with it.
    assert_eq!(quietly(loaded(0), Input::Message(told(turn(0, "c", "1")))), loaded(0));

    let waiting = read(opened(), Page::Latest).state;
    let latest = message(json!({
        "type": "transcript.page", "machine": "m1", "sessionId": "s1", "entries": [], "turns": [turn(0, "c", "1")],
    }));
    let known = quietly(waiting, Input::Message(latest));

    let begun = known.reduce(Input::Message(told(turn(2, "e", "2"))));
    assert_eq!(begun.effects, [Effect::TurnBegan]);
    let titled = json!({"index": 2, "uuid": "e", "prompt": "2", "title": {"text": "済み", "state": "done"}});
    let titled = quietly(begun.state, Input::Message(told(titled)));
    let turns = titled.transcript().turns.as_ref().expect("the page brought them");
    assert_eq!(turns.len(), 2);
    assert!(turns[1].title.is_some());
}

#[test]
fn what_is_not_of_the_open_conversation_is_passed_on_whole_and_changes_nothing() {
    let waiting = read(loaded(10), Page::Older).state;
    let other = |mut json: Value, key: &str| {
        json["machine"] = "m1".into();
        json["sessionId"] = "s1".into();
        json[key] = "other".into();
        message(json)
    };
    let mut messages = vec![
        HubToClient::Pong,
        message(json!({"type": "command.result", "requestId": "r1", "machine": "m1", "result": {"ok": true}})),
    ];
    for key in ["machine", "sessionId"] {
        messages.extend([
            other(
                json!({"type": "transcript.page", "entries": entries(&["x"]), "total": 1}),
                key,
            ),
            other(json!({"type": "transcript.append", "entries": entries(&["x"])}), key),
            other(json!({"type": "transcript.turn", "turn": turn(0, "x", "1")}), key),
        ]);
    }
    for message in messages {
        let next = waiting.clone().reduce(Input::Message(message.clone()));
        assert_eq!(next.state, waiting);
        assert_eq!(next.effects, [Effect::PassOn(message)]);
    }
}
