// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The reducer of what gasho-hub tells of the working servers.

use gasho_gpui_core::state::{ClientToHub, HubToClient, Machines};
use gasho_gpui_core::store::Reducer;
use gasho_gpui_core::store::machines::Effect;
use serde_json::{Value, json};

fn read(message: Value) -> HubToClient {
    serde_json::from_value(message).expect("a message this app reads")
}

fn machine(id: &str, seq: u64) -> Value {
    json!({"id": id, "name": id, "connected": true, "sessionsSeq": seq, "sessions": [{"sessionId": "s1", "cwd": "/a"}]})
}

fn snapshot() -> HubToClient {
    read(json!({"type": "snapshot", "machines": [machine("m1", 4)]}))
}

fn sessions(seq: u64, cwd: &str) -> HubToClient {
    read(json!({
        "type": "machine.sessions", "machine": "m1", "seq": seq, "ids": ["s1"],
        "sessions": [{"sessionId": "s1", "cwd": cwd}],
    }))
}

/// `message` taken by the machines, which had come to `machines`, with nothing to be done.
fn quietly(machines: Machines, message: HubToClient) -> Machines {
    let next = machines.reduce(message);
    assert_eq!(next.effects, []);
    next.state
}

fn cwd(machines: &Machines) -> &str {
    &machines.session("m1", "s1").expect("s1 is listed").1.cwd
}

#[test]
fn a_snapshot_is_taken_and_the_tokens_of_the_year_are_asked_for() {
    let next = Machines::default().reduce(snapshot());
    assert!(next.state.received);
    assert_eq!(cwd(&next.state), "/a");
    assert_eq!(next.effects, [Effect::Send(ClientToHub::TokenDaysGet)]);
}

#[test]
fn a_change_of_the_sessions_that_follows_is_taken_with_nothing_to_do() {
    let known = Machines::default().reduce(snapshot()).state;
    assert_eq!(cwd(&quietly(known, sessions(5, "/b"))), "/b");
}

#[test]
fn a_missed_change_asks_for_the_working_server_once_until_it_comes() {
    let known = Machines::default().reduce(snapshot()).state;
    let asked = || Effect::Send(ClientToHub::MachineGet { machine: "m1".into() });

    let next = known.reduce(sessions(6, "/b"));
    assert_eq!(cwd(&next.state), "/a");
    assert_eq!(next.effects, [asked()]);
    let known = quietly(next.state, sessions(7, "/c"));

    let known = quietly(known, read(json!({"type": "machine", "machine": machine("m1", 7)})));
    assert_eq!(known.reduce(sessions(9, "/d")).effects, [asked()]);
}

#[test]
fn a_message_that_is_not_of_the_machines_is_passed_on_whole_and_changes_nothing() {
    let known = Machines::default().reduce(snapshot()).state;
    for message in [
        json!({"type": "pong"}),
        json!({"type": "transcript.page", "machine": "m1", "sessionId": "s1", "total": 3, "error": "no"}),
        json!({"type": "command.result", "requestId": "r1", "machine": "m1", "result": {"ok": true}}),
        json!({"type": "of a newer gasho-hub"}),
    ] {
        let next = known.clone().reduce(read(message.clone()));
        assert_eq!(next.state, known, "{message}");
        assert_eq!(next.effects, [Effect::PassOn(read(message))]);
    }
}

#[test]
fn the_state_is_what_the_screen_s_machines_come_to() {
    let messages = [
        snapshot(),
        sessions(5, "/b"),
        read(json!({"type": "machine", "machine": machine("m0", 1)})),
        read(json!({"type": "machine.memory", "machine": "m1", "memory": {"total": 8, "available": 4}})),
        read(json!({"type": "machine.removed", "id": "m0"})),
        read(json!({"type": "machine.removed", "id": "unknown"})),
    ];
    let mut applied = Machines::default();
    let mut reduced = Machines::default();
    for message in messages {
        applied.apply(message.clone());
        applied.take_stale();
        reduced = reduced.reduce(message).state;
        assert_eq!(reduced, applied);
    }
}
