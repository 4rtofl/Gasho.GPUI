// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Whether to trust the folder of a subtask (4rtofl/Gasho.Epic#2185, 4rtofl/Gasho.GPUI#1221): what an orchestrator's
//! session asks, how it is answered, and how each answer goes.

#![cfg(feature = "canary")]

use gasho_gpui_core::state::{ClientToHub, CommandResult, SessionInfo};
use gasho_gpui_core::trial::orchestration::trust::{Answers, State, TrustRequest};
use serde_json::{Value, json};

const WARNING: &str = "⚠ This folder pre-approves 2 tool permissions";

fn request(id: &str, name: &str, at: u64) -> Value {
    json!({"id": id, "name": name, "folder": format!("/repo/{name}"), "warnings": [WARNING], "at": at})
}

fn session(requests: Value) -> SessionInfo {
    serde_json::from_value(json!({"sessionId": "s1", "cwd": "/repo", "trustRequests": requests})).expect("a session")
}

fn read(request: Value) -> TrustRequest {
    serde_json::from_value(request).expect("a request")
}

/// The ids of the cards, each with how it goes.
fn cards<'a>(answers: &'a Answers, session: &'a SessionInfo) -> Vec<(&'a str, State<'a>)> {
    let cards = answers.cards("m1", session);
    cards
        .into_iter()
        .map(|(asked, state)| (asked.id.as_str(), state))
        .collect()
}

const ASKING: State<'static> = State::Asking { changed: false };

fn sent(answers: &mut Answers, asked: Value, trust: bool) {
    let request_id = format!("r-{}", asked["id"].as_str().expect("an id"));
    answers.sent("m1", "s1", &read(asked), trust, Ok(request_id));
}

fn failed(why: &str) -> CommandResult {
    CommandResult {
        error: Some(why.into()),
        ..CommandResult::default()
    }
}

fn done() -> CommandResult {
    CommandResult {
        ok: true,
        ..CommandResult::default()
    }
}

// 完了の条件 6: an older gasho-daemon sends none, and what cannot be read whole is not asked with a part of it left out.
#[test]
fn a_session_is_read_with_what_it_asks_and_without_what_cannot_be_read() {
    let read = session(json!([request("t1", "website", 1), request("t2", "tools", 2)]));
    assert_eq!(read.trust_requests.len(), 2);
    let first = &read.trust_requests[0];
    assert_eq!(
        (first.id.as_str(), first.name.as_str(), first.folder.as_str()),
        ("t1", "website", "/repo/website")
    );
    assert_eq!(first.warnings, [WARNING]);

    for none in [json!(null), json!([]), json!("later")] {
        assert!(session(none).trust_requests.is_empty());
    }
    let older: SessionInfo = serde_json::from_value(json!({"sessionId": "s1", "cwd": "/repo"})).expect("a session");
    assert!(older.trust_requests.is_empty());
    for key in ["id", "name", "folder", "warnings", "at"] {
        let mut part = request("t1", "website", 1);
        part.as_object_mut().expect("an object").remove(key);
        assert!(session(json!([part])).trust_requests.is_empty(), "without {key}");
    }
}

// 完了の条件 2・3.
#[test]
fn an_answer_names_the_request_it_is_of() {
    for trust in [true, false] {
        let answer = ClientToHub::SessionTrustFolder {
            request_id: "r".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
            trust_request: "t1".into(),
            trust,
        };
        assert_eq!(
            serde_json::to_value(answer).expect("JSON"),
            json!({
                "type": "session.trustFolder", "requestId": "r", "machine": "m1", "sessionId": "s1",
                "trustRequest": "t1", "trust": trust
            })
        );
    }
}

// 完了の条件 2・4: gasho-daemon takes the request off the list as it starts the subtask, and answers once it has.
#[test]
fn a_card_waits_until_its_subtask_has_started_and_the_others_can_be_answered_meanwhile() {
    let both = session(json!([request("t1", "website", 1), request("t2", "tools", 2)]));
    let mut answers = Answers::default();
    assert_eq!(cards(&answers, &both), [("t1", ASKING), ("t2", ASKING)]);

    sent(&mut answers, request("t1", "website", 1), true);
    let sending = State::Sending { trust: true };
    assert_eq!(cards(&answers, &both), [("t1", sending), ("t2", ASKING)]);
    assert_eq!(answers.waiting().collect::<Vec<_>>(), ["r-t1"]);
    let second = session(json!([request("t2", "tools", 2)]));
    assert_eq!(cards(&answers, &second), [("t1", sending), ("t2", ASKING)], "starting");
    let elsewhere = answers.cards("m2", &second);
    assert_eq!(elsewhere.len(), 1, "another working server's session has no card of it");

    assert!(answers.answered("r-other", &done()).is_none());
    let told = answers.answered("r-t1", &done()).expect("it waited");
    assert_eq!((told.asked.name.as_str(), told.says), ("website", None));
    assert_eq!(cards(&answers, &second), [("t2", ASKING)]);
    // Nor is it asked again where the list comes later than the answer.
    assert_eq!(cards(&answers, &both), [("t2", ASKING)]);
    assert_eq!(answers.waiting().count(), 0);
}

#[test]
fn what_was_not_taken_can_be_answered_again_while_it_is_asked() {
    let asks = session(json!([request("t1", "website", 1)]));
    let mut answers = Answers::default();
    sent(&mut answers, request("t1", "website", 1), false);
    assert_eq!(cards(&answers, &asks), [("t1", State::Sending { trust: false })]);
    let told = answers.answered("r-t1", &failed("lost")).expect("it waited");
    assert_eq!(told.says.as_deref(), Some("lost"));
    assert_eq!(cards(&answers, &asks), [("t1", State::Failed("lost"))]);
    assert!(answers.tells("m1", &asks, &told.asked), "the card says why");

    sent(&mut answers, request("t1", "website", 1), false);
    assert_eq!(cards(&answers, &asks), [("t1", State::Sending { trust: false })]);

    // Not sent at all: it says why at once.
    answers.sent("m1", "s1", &told.asked, true, Err("not connected".into()));
    assert_eq!(cards(&answers, &asks), [("t1", State::Failed("not connected"))]);
    assert_eq!(answers.waiting().count(), 0);

    // No longer asked, it has no card to say it.
    let none = session(json!([]));
    assert_eq!(cards(&answers, &none), []);
    assert!(!answers.tells("m1", &none, &told.asked));
}

// What Claude Code points out changed since: nothing was trusted, and it is asked again under another id.
#[test]
fn asked_again_with_other_warnings_the_new_card_says_so_in_place_of_the_old_one() {
    let mut anew = request("t3", "website", 1);
    anew["warnings"] = json!([WARNING, "⚠ This folder runs 1 hook"]);
    let again = session(json!([anew, request("t2", "tools", 2)]));
    let mut answers = Answers::default();
    sent(&mut answers, request("t1", "website", 1), true);
    let changed = State::Asking { changed: true };
    assert_eq!(cards(&answers, &again), [("t3", changed), ("t2", ASKING)]);
    let told = answers.answered("r-t1", &failed("changed")).expect("it waited");
    assert!(answers.tells("m1", &again, &told.asked), "the new card says it");
    assert_eq!(cards(&answers, &again), [("t3", changed), ("t2", ASKING)]);

    // The new one is answered as any other, and once it is, neither is left.
    answers.sent("m1", "s1", &read(anew), true, Ok("r-t3".into()));
    let second = session(json!([request("t2", "tools", 2)]));
    assert_eq!(
        cards(&answers, &second),
        [("t3", State::Sending { trust: true }), ("t2", ASKING)]
    );
    answers.answered("r-t3", &done()).expect("it waited");
    assert_eq!(cards(&answers, &second), [("t2", ASKING)]);

    // One given later in the same folder is another: nothing of it changed.
    let later = session(json!([request("t4", "website", 9)]));
    assert_eq!(cards(&answers, &later), [("t4", ASKING)]);
}

// 完了の条件 1.
#[test]
fn trusting_is_said_to_run_what_the_folder_sets_and_to_be_kept() {
    let about = gasho_gpui_core::i18n::text("orchestration-trust-about");
    for said in ["設定やフック", "確認なしで動く", "保存され", "次からは尋ねません"] {
        assert!(about.contains(said), "{said}: {about}");
    }
}
