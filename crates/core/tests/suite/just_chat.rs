// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the built-in Chat goes by of the plugin just-chat: its names, its API and how a chat's conversation comes to be
//! shown (4rtofl/Gasho.GPUI#954).

use std::time::Duration;

use gasho_gpui_core::just_chat::{
    Agent, Chat, ChatList, Conversation, FRESH_FOR, JustChat, Key, Next, Phase, WORKING_SERVER,
};
use serde_json::{Value, json};
use web_time::Instant;

fn chat(more: Value) -> Chat {
    let mut chat = json!({"id": "c1", "agent": "claude", "createdAt": 1796700000000_u64, "cwd": "/chats/c1"});
    chat.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    serde_json::from_value(chat).unwrap()
}

fn with_session() -> Chat {
    chat(json!({"sessionId": "s1"}))
}

#[test]
fn the_plugin_and_its_shared_state_have_the_names_gasho_hub_keeps_them_by() {
    assert_eq!(JustChat::ID, "just-chat");
    assert_eq!(JustChat::API, "1.30");
    assert_eq!(WORKING_SERVER, "workingServer");
}

#[test]
fn an_agent_goes_by_the_same_id_in_json_and_in_the_app() {
    let names = Agent::ALL.map(|agent| {
        assert_eq!(serde_json::to_value(agent).unwrap(), agent.id());
        assert_eq!(serde_json::from_value::<Agent>(json!(agent.id())).unwrap(), agent);
        (agent.id(), agent.label(), agent.start_name())
    });
    assert_eq!(
        names,
        [
            ("claude", "Claude Code", "Claude"),
            ("codex", "Codex", "GPT"),
            ("antigravity", "Antigravity", "Gemini"),
        ]
    );
}

#[test]
fn a_new_chat_asks_for_a_model_only_of_claude_code() {
    let asked = Agent::ALL.map(|agent| serde_json::to_value(agent.new_chat()).unwrap());
    assert_eq!(
        asked,
        [
            json!({"agent": "claude", "model": "opus"}),
            json!({"agent": "codex"}),
            json!({"agent": "antigravity"}),
        ]
    );
}

#[test]
fn the_list_of_chats_is_read_as_the_daemon_part_gives_it() {
    let list: ChatList = serde_json::from_value(json!({"chats": [
        {"id": "c1", "title": "買い物", "agent": "codex", "model": "gpt-5", "effort": "high",
            "createdAt": 1796700000000.5, "sessionId": "s1", "cwd": "/chats/c1"},
        {"id": "c2", "agent": "antigravity", "createdAt": 1, "cwd": "/chats/c2"},
    ]}))
    .unwrap();
    let [first, second] = list.chats.as_slice() else {
        panic!("{} chats", list.chats.len());
    };
    assert_eq!((first.id.as_str(), first.cwd.as_str()), ("c1", "/chats/c1"));
    assert_eq!(first.title.as_deref(), Some("買い物"));
    assert_eq!(first.options.agent, Agent::Codex);
    assert_eq!(first.options.model.as_deref(), Some("gpt-5"));
    assert_eq!(first.options.effort.as_deref(), Some("high"));
    assert_eq!(first.created_at, 1796700000000.5);
    assert_eq!(first.session_id.as_deref(), Some("s1"));
    assert_eq!(second.options.agent, Agent::Antigravity);
    assert_eq!((&second.title, &second.session_id), (&None, &None));
    assert_eq!((&second.options.model, &second.options.effort), (&None, &None));
}

#[test]
fn a_chat_is_called_by_its_own_name_then_its_session_s() {
    let named = chat(json!({"title": " 買い物 "}));
    assert_eq!(named.title(Some("題"), Some("名前")), Some("買い物"));
    let blank = chat(json!({"title": "  "}));
    assert_eq!(blank.title(Some("題"), Some("名前")), Some("題"));
    assert_eq!(blank.title(Some(" "), Some("名前")), Some("名前"));
    // The name Gasho gives a session itself says nothing of the chat.
    assert_eq!(blank.title(None, Some("c1-gasho")), None);
    assert_eq!(chat(json!({})).title(None, None), None);
}

#[test]
fn chats_of_the_same_id_on_two_servers_are_two() {
    assert_eq!(Key::new("m1", "c1"), Key::new("m1", "c1"));
    assert_ne!(Key::new("m1", "c1"), Key::new("m2", "c1"));
}

#[test]
fn nothing_is_started_while_offline() {
    let mut conversation = Conversation::default();
    assert_eq!(
        conversation.next(&with_session(), false, false, Instant::now()),
        Next::Offline
    );
    assert_eq!(conversation.phase, Phase::Unopened);
}

#[test]
fn a_chat_without_a_session_is_launched_and_one_listed_is_shown() {
    let now = Instant::now();
    let mut conversation = Conversation::default();
    assert_eq!(conversation.next(&chat(json!({})), true, false, now), Next::Launch);
    assert_eq!(conversation.next(&with_session(), true, true, now), Next::Show);
    assert_eq!(conversation.phase, Phase::Open);
}

#[test]
fn a_session_not_listed_is_resumed_once() {
    let now = Instant::now();
    let chat = with_session();
    let mut conversation = Conversation::default();
    assert_eq!(conversation.next(&chat, true, false, now), Next::Resume("s1"));
    assert_eq!(conversation.phase, Phase::Opening);
    assert_eq!(conversation.next(&chat, true, false, now), Next::Hold);

    conversation.started(Ok(()), now);
    let just_before = now + FRESH_FOR - Duration::from_millis(1);
    assert_eq!(conversation.next(&chat, true, false, just_before), Next::Waiting);
    assert_eq!(conversation.next(&chat, true, false, now + FRESH_FOR), Next::Hold);
    assert_eq!(conversation.phase, Phase::OpenFailed(None));
}

#[test]
fn a_conversation_being_started_or_that_failed_is_left_as_it_is() {
    for phase in [
        Phase::Starting,
        Phase::Opening,
        Phase::StartFailed("x".into()),
        Phase::OpenFailed(Some("x".into())),
    ] {
        let mut conversation = Conversation::default();
        conversation.phase = phase;
        assert_eq!(
            conversation.next(&with_session(), true, false, Instant::now()),
            Next::Hold
        );
    }
}

#[test]
fn a_failure_says_whether_the_chat_was_being_started_or_opened() {
    let failed = |phase| {
        let mut conversation = Conversation::default();
        conversation.phase = phase;
        conversation.started(Err("理由".into()), Instant::now());
        conversation.phase
    };
    assert_eq!(failed(Phase::Starting), Phase::StartFailed("理由".into()));
    assert_eq!(failed(Phase::Opening), Phase::OpenFailed(Some("理由".into())));
}
