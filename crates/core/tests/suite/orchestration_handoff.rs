// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The usage limits work goes to another model for (4rtofl/Gasho.Epic#1737, 4rtofl/Gasho.GPUI#898): what is read of
//! them of a session, what is said of them, and how a handoff is answered.

#![cfg(feature = "canary")]

use gasho_gpui_core::state::{ClientToHub, SessionInfo};
use gasho_gpui_core::trial::orchestration::handoff::{Limit, LimitText as _};
use gasho_gpui_core::trial::orchestration::settings::ModelRef;
use gasho_gpui_core::usage::reset_label;
use serde_json::{Value, json};

fn session(fields: Value) -> SessionInfo {
    let mut session = json!({"sessionId": "s1", "cwd": "/repo"});
    (session.as_object_mut().unwrap()).extend(fields.as_object().unwrap().clone());
    serde_json::from_value(session).expect("a session")
}

fn limit(agent: &str, window: Value, kind: &str, percent: Value, resets_at: Value) -> Limit {
    serde_json::from_value(json!({
        "agent": agent, "window": window, "kind": kind, "percent": percent, "resetsAt": resets_at
    }))
    .expect("a limit")
}

const WEEK: u32 = 10_080;

// 完了の条件 2・3: the limit is named by its length, its model or group, and whose it is; each may be absent.
#[test]
fn a_limit_is_named_by_what_is_told_of_it() {
    let name =
        |window: Value, account: Option<&str>| limit("codex", window, "near", Value::Null, Value::Null).name(account);
    assert_eq!(name(json!({"minutes": WEEK}), None), "Codex の週の上限");
    assert_eq!(name(json!({"minutes": 300}), None), "Codex の5時間の上限");
    assert_eq!(
        name(json!({"minutes": WEEK, "name": "Fable"}), None),
        "Codex の週の上限（Fable）"
    );
    assert_eq!(
        name(json!({"name": "Gemini Models"}), None),
        "Codex の Gemini Models の上限"
    );
    assert_eq!(name(json!({}), None), "Codex の使用量の上限");
    assert_eq!(
        name(json!({"minutes": WEEK}), Some("仕事用")),
        "Codex（仕事用）の週の上限"
    );
}

#[test]
fn what_happened_is_said_with_the_share_used_where_it_is_told() {
    let week = |kind: &str, percent: Value| limit("codex", json!({"minutes": WEEK}), kind, percent, Value::Null);
    let near = week("near", json!(96.4));
    assert_eq!(near.happened(None), "Codex の週の上限を 96% 使いました。");
    assert_eq!(near.reason(None), "Codex の週の上限を 96% 使っていたため");
    let near = week("near", Value::Null);
    assert_eq!(near.happened(None), "Codex の週の上限が近づいています。");
    assert_eq!(near.reason(None), "Codex の週の上限が近づいていたため");
    let reached = week("reached", json!(100));
    assert_eq!(reached.happened(None), "Codex の週の上限に達しました。");
    assert_eq!(reached.reason(None), "Codex の週の上限に達したため");
}

#[test]
fn when_it_can_be_used_again_is_said_only_where_it_is_known() {
    let now = 1_798_200_000_000.;
    let at = |resets_at: Value, kind: &str| limit("codex", json!({"minutes": 300}), kind, Value::Null, resets_at);
    let later = now + 3_600_000.;
    assert_eq!(
        at(json!(later), "near").resets(now),
        Some(format!("{}されます。", reset_label(later, now)))
    );
    assert_eq!(
        at(json!(now - 1.), "near").resets(now).as_deref(),
        Some("もうリセットされています。")
    );
    assert_eq!(at(Value::Null, "near").resets(now), None);

    // Kept as it is, gasho-daemon does not go on by itself once the limit is reset.
    assert_eq!(at(json!(later), "near").staying(now), "この会話のまま続けられます");
    assert_eq!(
        at(json!(later), "reached").staying(now),
        "リセットのあと、この会話で続けられます"
    );
    assert_eq!(
        at(json!(now), "reached").staying(now),
        "この会話のまま続けられます",
        "it is reset already"
    );
    assert_eq!(
        at(Value::Null, "reached").staying(now),
        "また使えるようになったら、この会話で続けられます"
    );
}

// What a session cannot be read of is left out, and the session stays.
#[test]
fn a_session_is_read_also_with_a_limit_that_cannot_be() {
    let astra = json!({"agent": "codex", "model": "gpt-6.3-astra"});
    let near = json!({"agent": "codex", "window": {"minutes": WEEK}, "kind": "near", "percent": 92});
    let read = session(json!({
        "rerouted": [{"from": astra, "limit": near}, {"from": astra, "limit": {"agent": "codex"}}],
        "handoff": {"id": "h1", "limit": near, "candidates": []}
    }));
    assert_eq!(read.rerouted.len(), 1);
    assert_eq!(read.rerouted[0].from.model, "gpt-6.3-astra");
    assert!(read.handoff.is_some_and(|h| h.id == "h1" && h.candidates.is_empty()));

    let read = session(json!({"rerouted": null, "handoff": {"id": "h1"}}));
    assert!(read.rerouted.is_empty() && read.handoff.is_none());
    let read = session(json!({}));
    assert!(read.rerouted.is_empty() && read.handoff.is_none());
}

// 完了の条件 4・5: without a model to hand over to, it is kept as it is.
#[test]
fn a_handoff_is_answered_with_the_model_or_without_one() {
    let answer = |to: Option<ModelRef>| {
        serde_json::to_value(ClientToHub::SessionHandoff {
            request_id: "r".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
            handoff: "h1".into(),
            to,
        })
        .unwrap()
    };
    let mut wire = json!({
        "type": "session.handoff", "requestId": "r", "machine": "m1", "sessionId": "s1", "handoff": "h1"
    });
    assert_eq!(answer(None), wire);
    let astra = ModelRef {
        agent: "codex".into(),
        account: None,
        model: "gpt-6.3-astra".into(),
    };
    wire["to"] = json!({"agent": "codex", "model": "gpt-6.3-astra"});
    assert_eq!(answer(Some(astra)), wire);
}
