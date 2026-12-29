// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use std::time::{Duration, Instant};

use gasho_gpui_core::plugin_call::{CALL_TIMEOUT, CallError, PluginCall, PluginCalls};
use gasho_gpui_core::state::{ClientToHub, HubToClient};
use serde_json::{Value, json};

fn response(json: &str) -> HubToClient {
    serde_json::from_str(json).unwrap()
}

fn list() -> PluginCall {
    PluginCall::read("m1", "just-chat", "list")
}

#[test]
fn a_read_call_sends_no_summary_and_a_write_call_sends_its_own() {
    let mut calls = PluginCalls::default();
    let now = Instant::now();
    let mut create = PluginCall::write("m1", "just-chat", "create", "チャットを作る");
    create.params = Some(json!({"agent":"claude"}));
    assert_eq!(
        calls.start("r1", &create, now),
        ClientToHub::PluginRequest {
            request_id: "r1".into(),
            plugin: "just-chat".into(),
            machine: "m1".into(),
            session_id: None,
            method: "create".into(),
            params: Some(json!({"agent":"claude"})),
            summary: Some("チャットを作る".into()),
        }
    );
    let ClientToHub::PluginRequest { summary, .. } = calls.start("r2", &list(), now) else {
        panic!("not a plugin.request");
    };
    assert_eq!(summary, None);
}

#[test]
fn a_result_comes_back_with_the_request_it_answers() {
    let mut calls = PluginCalls::default();
    calls.start("r1", &list(), Instant::now());
    let answer = calls.answer(&response(
        r#"{"type":"plugin.response","requestId":"r1","result":{"chats":[]}}"#,
    ));
    assert_eq!(answer, Some(("r1".into(), Ok(json!({"chats":[]})))));
}

#[test]
fn a_method_that_returns_nothing_gives_null() {
    let mut calls = PluginCalls::default();
    calls.start("r1", &list(), Instant::now());
    let answer = calls.answer(&response(r#"{"type":"plugin.response","requestId":"r1"}"#));
    assert_eq!(answer, Some(("r1".into(), Ok(Value::Null))));
}

#[test]
fn an_error_comes_back_as_the_reason() {
    let mut calls = PluginCalls::default();
    calls.start("r1", &list(), Instant::now());
    let answer = calls.answer(&response(
        r#"{"type":"plugin.response","requestId":"r1","error":"no such chat"}"#,
    ));
    assert_eq!(
        answer,
        Some(("r1".into(), Err(CallError::Failed("no such chat".into()))))
    );
}

#[test]
fn an_answer_is_taken_once_and_only_by_its_own_call() {
    let mut calls = PluginCalls::default();
    calls.start("r1", &list(), Instant::now());
    let other = response(r#"{"type":"plugin.response","requestId":"r9","result":1}"#);
    assert_eq!(calls.answer(&other), None);
    assert_eq!(calls.answer(&response(r#"{"type":"pong"}"#)), None);
    let own = response(r#"{"type":"plugin.response","requestId":"r1","result":1}"#);
    assert!(calls.answer(&own).is_some());
    assert_eq!(calls.answer(&own), None);
}

#[test]
fn a_call_with_no_answer_times_out_and_its_late_answer_is_dropped() {
    let mut calls = PluginCalls::default();
    let start = Instant::now();
    let mut quick = list();
    quick.timeout = Duration::from_secs(5);
    calls.start("r1", &quick, start);
    calls.start("r2", &list(), start);
    assert_eq!(calls.expire(start + Duration::from_secs(4)), vec![]);
    assert_eq!(
        calls.expire(start + Duration::from_secs(5)),
        vec![("r1".into(), CallError::TimedOut)]
    );
    assert_eq!(
        calls.answer(&response(r#"{"type":"plugin.response","requestId":"r1","result":1}"#)),
        None
    );
    assert_eq!(
        calls.expire(start + CALL_TIMEOUT),
        vec![("r2".into(), CallError::TimedOut)]
    );
    assert_eq!(calls.expire(start + CALL_TIMEOUT * 2), vec![]);
}

#[test]
fn a_lost_connection_leaves_the_waiting_calls_with_an_unknown_result() {
    let mut calls = PluginCalls::default();
    let now = Instant::now();
    calls.start("r1", &list(), now);
    calls.start(
        "r2",
        &PluginCall::write("m1", "just-chat", "remove", "チャットを消す"),
        now,
    );
    assert_eq!(
        calls.connection_lost(),
        vec![("r1".into(), CallError::Unknown), ("r2".into(), CallError::Unknown)]
    );
    assert_eq!(calls.connection_lost(), vec![]);
    assert_eq!(
        calls.answer(&response(r#"{"type":"plugin.response","requestId":"r1","result":1}"#)),
        None
    );
}

#[test]
fn a_call_that_could_not_be_sent_waits_for_nothing() {
    let mut calls = PluginCalls::default();
    let start = Instant::now();
    calls.start("r1", &list(), start);
    calls.forget("r1");
    assert_eq!(calls.expire(start + CALL_TIMEOUT), vec![]);
    assert_eq!(calls.connection_lost(), vec![]);
}

#[test]
fn says_why_in_words() {
    assert_eq!(CallError::Failed("no such chat".into()).to_string(), "no such chat");
    assert_eq!(CallError::TimedOut.to_string(), "応答がありませんでした。");
    assert_eq!(
        CallError::Unknown.to_string(),
        "Gasho サーバーとの接続が切れたので、結果が分かりません。"
    );
}
