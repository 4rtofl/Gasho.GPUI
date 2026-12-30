// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the launch form offers of orchestration (the trial feature orchestration, 4rtofl/Gasho.Epic#1735) on a working
//! server: the models its orchestrator can start with, and what a launch asks for of those picked.

#![cfg(feature = "canary")]

use gasho_gpui_core::launch::Orchestration;
use gasho_gpui_core::state::{ANTIGRAVITY, CLAUDE, CODEX, MachineInfo, Machines, QWEN};
use gasho_gpui_core::trial::orchestration::{Picks, commander, model_choices};
use serde_json::{Value, json};

/// A day after gasho-daemon read the models' names of `/model`.
const NOW: f64 = 86_400_000.;

/// m1, whose gasho-daemon takes orchestration and the models of agents besides Claude Code, with the fields of `more`
/// in place of its own.
fn machine(more: Value) -> MachineInfo {
    let model = |id: &str, name: &str| json!({"id": id, "name": name, "efforts": ["low", "high"]});
    let agent = |models: Value| json!({"canLaunch": true, "status": "available", "models": models});
    let mut fields = json!({
        "id": "m1", "name": "box", "connected": true, "canLaunch": true,
        "canLaunchOrchestration": true, "canLaunchAgentModel": true, "canPickAccount": true,
        "agents": {
            "codex": agent(json!([model("gpt-6", "GPT-6"), model("gpt-6-mini", "GPT-6 mini")])),
            "antigravity": agent(json!([model("gemini-4-pro", "Gemini 4 Pro")])),
            "qwen": agent(json!([])),
        },
        "modelCatalog": [
            {"value": "default", "resolvedModel": "claude-opus-5-5", "displayName": "Default (recommended)"},
            {"value": "opus", "resolvedModel": "claude-opus-5-5", "displayName": "Opus 5.5"},
            {"value": "sonnet", "resolvedModel": "claude-sonnet-5-5", "displayName": "Sonnet 5.5"},
            {"value": "claude-opus-5", "displayName": "Opus 5", "overflow": true}
        ],
        "accounts": {"claude": {"accounts": [
            {"id": "home", "status": "available", "default": true},
            {"id": "work", "status": "available", "default": false, "modelCatalog": [
                {"value": "default", "resolvedModel": "claude-sonnet-5-5", "displayName": "Default (recommended)"},
                {"value": "sonnet", "resolvedModel": "claude-sonnet-5-5", "displayName": "Sonnet 5.5"}
            ]},
            {"id": "api", "status": "available", "default": false, "api": {"name": "社内", "model": "qwen3"}}
        ]}}
    });
    fields
        .as_object_mut()
        .unwrap()
        .extend(more.as_object().unwrap().clone());
    serde_json::from_value(fields).expect("a machine")
}

/// gasho-hub with `server`'s defaults for new sessions.
fn hub(server: Value) -> Machines {
    let mut machines = Machines::default();
    machines.server = Some(serde_json::from_value(server).expect("a server"));
    machines
}

/// The choices as (what is sent, what is shown).
fn choices(server: Value, machine: &MachineInfo, agent: &str, account: Option<&str>) -> Vec<(String, String)> {
    model_choices(&hub(server), machine, agent, account, NOW)
        .into_iter()
        .map(|c| (c.id.unwrap_or_default(), c.name))
        .collect()
}

fn pairs(of: &[(&str, &str)]) -> Vec<(String, String)> {
    of.iter().map(|(id, name)| ((*id).into(), (*name).into())).collect()
}

#[test]
fn claude_code_s_models_are_those_of_the_account_with_its_default_first() {
    let m1 = machine(json!({}));
    assert_eq!(
        choices(json!({}), &m1, CLAUDE, None),
        pairs(&[
            ("", "既定（Opus 5.5）"),
            ("opus", "Opus 5.5"),
            ("sonnet", "Sonnet 5.5"),
            ("claude-opus-5", "Opus 5"),
        ])
    );
    assert_eq!(
        choices(json!({}), &m1, CLAUDE, Some("work")),
        pairs(&[("", "既定（Sonnet 5.5）"), ("sonnet", "Sonnet 5.5")])
    );
    // An API connection runs its own model alone.
    assert!(choices(json!({}), &m1, CLAUDE, Some("api")).is_empty());
}

#[test]
fn without_claude_code_s_list_its_five_models_are_offered() {
    let names = |m: &MachineInfo| {
        choices(json!({}), m, CLAUDE, None)
            .into_iter()
            .map(|(id, _)| id)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        names(&machine(json!({"modelCatalog": null}))),
        ["", "opus", "fable", "sonnet", "haiku"]
    );
    assert_eq!(
        names(&machine(json!({"modelCatalog": [], "claudeSubscriptionType": "pro"}))),
        ["", "opus", "sonnet", "haiku"],
        "Pro has no Fable"
    );
}

#[test]
fn the_models_of_another_agent_are_offered_only_where_gasho_daemon_starts_it_with_one() {
    let m1 = machine(json!({}));
    assert_eq!(
        choices(json!({}), &m1, CODEX, None),
        pairs(&[("", "既定"), ("gpt-6", "GPT-6"), ("gpt-6-mini", "GPT-6 mini")])
    );
    assert_eq!(
        choices(json!({}), &m1, ANTIGRAVITY, None),
        pairs(&[("", "既定"), ("gemini-4-pro", "Gemini 4 Pro")])
    );
    assert!(
        choices(json!({}), &m1, QWEN, None).is_empty(),
        "its models were not read"
    );

    let older = machine(json!({"canLaunchAgentModel": null}));
    assert!(choices(json!({}), &older, CODEX, None).is_empty());
    assert!(choices(json!({}), &older, ANTIGRAVITY, None).is_empty());
    assert_eq!(
        choices(json!({}), &older, CLAUDE, None).len(),
        4,
        "Claude Code's as ever"
    );
}

// The default is the one set in the settings, which gasho-daemon starts a session of no model with.
#[test]
fn the_default_is_named_by_the_model_set_in_the_settings() {
    let m1 = machine(json!({}));
    let first = |server: Value, agent: &str| choices(server, &m1, agent, None).swap_remove(0).1;
    assert_eq!(first(json!({"defaultModel": "sonnet"}), CLAUDE), "既定（Sonnet 5.5）");
    assert_eq!(first(json!({"defaultModel": "default"}), CLAUDE), "既定（Opus 5.5）");
    assert_eq!(
        first(json!({"defaultModel": "claude-gone-1"}), CLAUDE),
        "既定",
        "not in the account's list: what it starts with is not known"
    );
    let codex = json!({"agentDefaults": {"codex": {"model": "gpt-6-mini", "effort": null}}});
    assert_eq!(first(codex.clone(), CODEX), "既定（GPT-6 mini）");
    assert_eq!(first(codex, ANTIGRAVITY), "既定");
}

#[test]
fn off_nothing_is_asked_for_and_on_the_model_picked_of_the_agent_is() {
    let (m1, hub) = (machine(json!({})), hub(json!({})));
    let asked = |picks: &Picks, agent: &str| picks.launch(&hub, &m1, agent, None, NOW);
    let mut picks = Picks::default();
    picks.pick_model(CODEX, Some("gpt-6"));
    assert_eq!(asked(&picks, CODEX), None);

    picks.on = true;
    let with = |model: Option<&str>| {
        Some(Orchestration {
            model: model.map(Into::into),
        })
    };
    assert_eq!(asked(&picks, CODEX), with(Some("gpt-6")));
    assert_eq!(asked(&picks, CLAUDE), with(None), "Codex's model is not Claude Code's");
    picks.pick_model(CLAUDE, Some("sonnet"));
    assert_eq!(asked(&picks, CLAUDE), with(Some("sonnet")));
    picks.pick_model(CLAUDE, None);
    assert_eq!(asked(&picks, CLAUDE), with(None));
}

#[test]
fn nothing_is_asked_for_that_the_working_server_does_not_take() {
    let hub = hub(json!({}));
    let mut picks = Picks::default();
    picks.on = true;
    picks.pick_model(CLAUDE, Some("opus"));
    for older in [json!(false), Value::Null] {
        let m1 = machine(json!({"canLaunchOrchestration": older}));
        assert_eq!(picks.launch(&hub, &m1, CLAUDE, None, NOW), None, "{older}");
    }
    // gasho-daemon starts no orchestrator of Qwen Code, whose models it lists too.
    let models = json!([{"id": "qwen4-coder", "name": "Qwen4 Coder", "efforts": []}]);
    let qwen = json!({"qwen": {"canLaunch": true, "status": "available", "models": models}});
    let m1 = machine(json!({"agents": qwen}));
    assert_eq!(picks.launch(&hub, &m1, QWEN, None, NOW), None);
    // The account picked since has no such model.
    let m1 = machine(json!({}));
    assert_eq!(
        picks.launch(&hub, &m1, CLAUDE, Some("work"), NOW),
        Some(Orchestration { model: None })
    );
}

// The orchestrator is set for every client from the list of one working server: a model only Claude Code's list has
// starts on another whose list is not read yet too, which gasho-daemon takes, and not its default in its place.
#[test]
fn a_model_only_claude_code_s_list_has_is_kept_where_that_list_was_not_read() {
    let started = |machine: &MachineInfo, set: Value, account: Option<&str>| {
        let hub = hub(json!({"orchestration": {"commander": set}}));
        let mut picks = Picks::default();
        picks.switch((None, None), commander(&hub, machine));
        let choices = picks.choices(&hub, machine, CLAUDE, account, NOW);
        let ids: Vec<_> = choices.into_iter().map(|c| c.id.unwrap_or_default()).collect();
        (ids, picks.launch(&hub, machine, CLAUDE, account, NOW).unwrap().model)
    };
    let opus_5 = json!({"agent": "claude", "model": "claude-opus-5"});
    for unread in [Value::Null, json!([])] {
        let m2 = machine(json!({"modelCatalog": unread}));
        let (ids, model) = started(&m2, opus_5.clone(), None);
        assert_eq!(ids, ["", "opus", "fable", "sonnet", "haiku", "claude-opus-5"]);
        assert_eq!(model.as_deref(), Some("claude-opus-5"));
    }
    let m2 = machine(json!({"modelCatalog": null}));
    let (ids, model) = started(&m2, json!({"agent": "claude", "model": "sonnet"}), None);
    assert_eq!(ids, ["", "opus", "fable", "sonnet", "haiku"], "once");
    assert_eq!(model.as_deref(), Some("sonnet"));

    // The account's own list was read, and has none such.
    let (ids, model) = started(&m2, opus_5.clone(), Some("work"));
    assert_eq!((ids, model), (vec![String::new(), "sonnet".into()], None));
    // An API connection runs its own model alone.
    assert_eq!(started(&m2, opus_5, Some("api")), (vec![], None));
    // Pro has no Fable, whose name is known without the list.
    let pro = machine(json!({"modelCatalog": null, "claudeSubscriptionType": "pro"}));
    let (ids, model) = started(&pro, json!({"agent": "claude", "model": "fable"}), None);
    assert_eq!(ids, ["", "opus", "sonnet", "haiku"]);
    assert_eq!(model, None);
}
