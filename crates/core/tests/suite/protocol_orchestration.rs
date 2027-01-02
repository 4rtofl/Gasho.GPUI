// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! How the JSON of orchestration is read and written, apart from what the screens make of it (4rtofl/Gasho.GPUI#1096):
//! what is left out, null, not known or of another shape.

#![cfg(feature = "canary")]

use gasho_gpui_core::trial::orchestration::handoff::{Handoff, Limit, LimitKind, Reroute};
use gasho_gpui_core::trial::orchestration::settings::{
    Candidate, Commander, DefaultLimits, DefaultRole, Defaults, Limits, ModelRef, Profile, RoleSettings, Settings,
};
use gasho_gpui_core::trial::orchestration::subtasks::{Outcome, Subtask};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

fn read<T: DeserializeOwned>(json: Value) -> T {
    serde_json::from_value(json).unwrap()
}

fn refused<T: DeserializeOwned>(json: Value) -> bool {
    serde_json::from_value::<T>(json).is_err()
}

/// `json` as it is written again once read.
fn again<T: DeserializeOwned + Serialize>(json: Value) -> Value {
    serde_json::to_value(read::<T>(json)).unwrap()
}

/// `whole` without the field `key`.
fn without(whole: &Value, key: &str) -> Value {
    let mut changed = whole.clone();
    changed.as_object_mut().unwrap().remove(key).unwrap();
    changed
}

fn model() -> Value {
    json!({"agent": "codex", "model": "gpt-6.3-astra"})
}

#[test]
fn a_model_is_written_with_its_account_only_where_it_has_one() {
    let null = json!({"agent": "codex", "account": null, "model": "gpt-6.3-astra", "later": 1});
    assert_eq!(again::<ModelRef>(null), model());
    let empty = json!({"agent": "codex", "account": "", "model": "gpt-6.3-astra"});
    assert_eq!(again::<ModelRef>(empty.clone()), empty);
    for key in ["agent", "model"] {
        assert!(refused::<ModelRef>(without(&model(), key)), "{key}");
    }
    assert_eq!(
        again::<Commander>(json!({"agent": "claude", "account": null, "model": null})),
        json!({"agent": "claude"})
    );
}

#[test]
fn what_is_set_is_written_as_it_came_without_what_is_null() {
    let whole = json!({
        "commander": {"agent": "claude", "account": "a1", "model": "opus"},
        "models": [{"agent": "codex", "model": "gpt-6.3-astra", "tags": ["調査"], "note": ""}],
        "roles": [{"name": "設計", "effort": "high", "candidates": [
            {"agent": "claude", "model": "opus", "effort": "max"}, {"agent": "codex", "model": "gpt-6.3-astra"}
        ]}],
        "limits": {"worker": 80, "commander": 90},
        "later": {"claude": [null, 1.5]}
    });
    assert_eq!(again::<Settings>(whole.clone()), whole);
    assert_eq!(
        again::<Settings>(json!({"commander": null, "models": [], "roles": [], "limits": null})),
        json!({})
    );
    // A null this app does not know of is kept, and the lists may not be null.
    assert_eq!(again::<Settings>(json!({"later": null})), json!({"later": null}));
    assert!(refused::<Settings>(json!({"models": null})) && refused::<Settings>(json!({"roles": null})));
    assert_eq!(
        again::<Limits>(json!({"worker": null, "commander": 0})),
        json!({"commander": 0})
    );
    assert!(refused::<Limits>(json!({"worker": -1})) && refused::<Limits>(json!({"worker": 1.5})));
}

#[test]
fn the_parts_of_what_is_set_have_what_they_leave_out() {
    let mut profile = model();
    profile["tags"] = json!([]);
    profile["note"] = json!("");
    assert_eq!(again::<Profile>(model()), profile);
    profile["tags"] = Value::Null;
    assert!(refused::<Profile>(profile));
    assert_eq!(again::<Candidate>(model()), model());
    // No candidates are not the same as none set.
    assert_eq!(
        again::<RoleSettings>(json!({"name": "a", "candidates": null})),
        json!({"name": "a"})
    );
    let none = json!({"name": "a", "candidates": []});
    assert_eq!(again::<RoleSettings>(none.clone()), none);
    assert!(refused::<RoleSettings>(json!({"effort": "high"})));
}

#[test]
fn what_is_built_in_may_be_nothing_and_its_roles_have_candidates() {
    assert_eq!(read::<Defaults>(json!({"later": 1})), Defaults::default());
    assert_eq!(read::<Defaults>(json!({"limits": null})), Defaults::default());
    assert!(refused::<Defaults>(json!({"models": null})));
    let role: DefaultRole = read(json!({"name": "実装", "recommended": {"effort": "high"}, "candidates": []}));
    assert!(role.recommended.is_some_and(|r| r.effort == "high" && r.hard.is_none()));
    assert!(
        read::<DefaultRole>(json!({"name": "a", "candidates": []}))
            .recommended
            .is_none()
    );
    assert!(refused::<DefaultRole>(json!({"name": "a"})));
    assert!(refused::<DefaultRole>(
        json!({"name": "a", "candidates": [], "recommended": {}})
    ));
    assert!(refused::<DefaultLimits>(json!({"worker": 80})));
}

// 4rtofl/Gasho.GPUI#1282: what a gasho-daemon or a gasho-hub before it leaves out is none.
#[test]
fn what_is_built_in_may_have_an_orchestrator_and_the_levels_of_its_candidates() {
    let mut high = model();
    high["effort"] = json!("high");
    let built_in: Defaults = read(json!({
        "commander": {"agent": "antigravity", "model": "gemini-4-neon"},
        "roles": [{"name": "設計", "candidates": [high, model()]}]
    }));
    let commander = built_in.commander.expect("the orchestrator built in");
    assert_eq!(
        (commander.agent.as_str(), commander.model.as_deref()),
        ("antigravity", Some("gemini-4-neon"))
    );
    let efforts: Vec<_> = (built_in.roles[0].candidates.iter())
        .map(|c| c.effort.as_deref())
        .collect();
    assert_eq!(efforts, [Some("high"), None]);
    assert!(read::<Defaults>(json!({"commander": null})).commander.is_none());
}

#[test]
fn a_limit_needs_whose_it_is_its_window_and_its_kind() {
    let whole = json!({"agent": "codex", "window": {}, "kind": "near"});
    let limit: Limit = read(whole.clone());
    assert!(limit.account.is_none() && limit.percent.is_none() && limit.resets_at.is_none());
    assert!(limit.window.minutes.is_none() && limit.window.name.is_none());
    for key in ["agent", "window", "kind"] {
        assert!(refused::<Limit>(without(&whole, key)), "{key}");
    }
    let told: Limit = read(json!({
        "agent": "codex", "account": null, "window": {"minutes": 300, "name": ""}, "kind": "reached", "resetsAt": 5,
    }));
    assert_eq!((told.kind, told.resets_at), (LimitKind::Reached, Some(5.)));
    assert_eq!(told.window.name.as_deref(), Some(""));
    // A kind a newer gasho-daemon has is not read.
    assert!(refused::<Limit>(json!({"agent": "codex", "window": {}, "kind": "far"})));

    assert!(refused::<Reroute>(json!({"from": model()})) && refused::<Reroute>(json!({"limit": whole})));
    let handoff = json!({"id": "h", "limit": whole, "candidates": [model()]});
    assert_eq!(read::<Handoff>(handoff.clone()).candidates[0].agent, "codex");
    for key in ["id", "limit", "candidates"] {
        assert!(refused::<Handoff>(without(&handoff, key)), "{key}");
    }
}

#[test]
fn a_subtask_needs_the_session_it_was_handed_to_first() {
    let least: Subtask = read(json!({"firstSessionId": "s", "replacedBy": null, "outcome": null, "later": 1}));
    assert_eq!(read::<Subtask>(json!({"firstSessionId": "s"})), least);
    assert!(least.replaced_by.is_none() && least.outcome.is_none());
    let outcome = |word: &str| json!({"firstSessionId": "s", "outcome": word});
    assert_eq!(read::<Subtask>(outcome("done")).outcome, Some(Outcome::Done));
    assert_eq!(read::<Subtask>(outcome("failed")).outcome, Some(Outcome::Failed));
    assert!(refused::<Subtask>(outcome("stopped")) && refused::<Subtask>(json!({"replacedBy": "t"})));
}
