// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 合掌モード outside the screens (4rtofl/Gasho.GPUI#1279): how it is kept, and when and how gasho-daemon is told of it. A
//! test named `cN_…` is of its 完了の条件 N.

use gasho_gpui_core::config::{self, Config};
use gasho_gpui_core::launch::Launch;
use gasho_gpui_core::state::{CLAUDE, CODEX, ClientToHub, MachineInfo, Machines};
use gasho_gpui_core::trial;
use gasho_gpui_test_support::temp_dir;
use serde_json::{Value, json};

const CANARY: bool = cfg!(feature = "canary");

/// A working server with `features`, whose Claude Code can do `claude`, and whose Codex can do nothing of it.
fn machine(features: Value, claude: Value) -> MachineInfo {
    serde_json::from_value(json!({
        "id": "m1", "name": "box", "connected": true, "features": features,
        "agents": {
            "claude": {"status": "available", "canLaunch": true, "operations": claude},
            "codex": {"status": "available", "canLaunch": true, "operations": ["model"]}
        }
    }))
    .unwrap()
}

fn takes() -> MachineInfo {
    machine(json!(["model", "gasshoMode"]), json!(["model", "gasshoMode"]))
}

#[test]
fn c3_the_mode_is_off_until_it_is_switched_and_is_kept() {
    let old: Config = serde_json::from_value(json!({"server": "http://127.0.0.1:7742"})).unwrap();
    assert!(!old.gassho_mode);
    let path = temp_dir("gassho-mode").join("gpui.json");
    for on in [true, false] {
        let config = Config {
            gassho_mode: on,
            ..old.clone()
        };
        config::save(&path, &config).unwrap();
        assert_eq!(config::load(&path).unwrap().unwrap().gassho_mode, on);
    }
    let kept: Config = serde_json::from_value(json!({"server": "http://127.0.0.1:7742", "gasshoMode": true})).unwrap();
    assert!(kept.gassho_mode);
}

#[test]
fn c4_gasho_canary_tells_an_agent_that_takes_the_mode_whether_it_is_on() {
    for on in [true, false] {
        let told = trial::gassho_mode(Some(&takes()), CLAUDE, on);
        assert_eq!(told, CANARY.then_some(on));
    }
}

#[test]
fn c4_nothing_is_told_where_the_mode_is_not_taken() {
    let has = json!(["gasshoMode"]);
    for (machine, agent) in [
        (Some(takes()), CODEX),
        (Some(takes()), "another"),
        (Some(machine(json!([]), has.clone())), CLAUDE),
        (Some(machine(json!(["model"]), has.clone())), CLAUDE),
        (Some(machine(has.clone(), json!(["model"]))), CLAUDE),
        (Some(machine(has, Value::Null)), CLAUDE),
        (None, CLAUDE),
    ] {
        assert_eq!(
            trial::gassho_mode(machine.as_ref(), agent, true),
            None,
            "{agent} {machine:?}"
        );
    }
}

#[test]
fn c4_a_launch_tells_the_mode_to_the_agent_it_starts() {
    let mut machines = Machines::default();
    machines.list = vec![takes()].into();
    let sent = |agent: Option<&str>, on| {
        let launch = Launch {
            agent: agent.map(Into::into),
            ..Launch::at("m1", "/repo")
        };
        let wire = serde_json::to_value(launch.message("r1", false, &machines, on)).unwrap();
        wire.get("gasshoMode").cloned()
    };
    for on in [true, false] {
        let told = CANARY.then_some(Value::Bool(on));
        assert_eq!(sent(None, on), told, "Claude Code");
        assert_eq!(sent(Some(CLAUDE), on), told);
        assert_eq!(sent(Some(CODEX), on), None);
    }
}

#[test]
fn c4_the_mode_goes_as_gassho_mode_and_not_at_all_where_it_is_not_told() {
    for (mode, wire) in [
        (Some(true), json!(true)),
        (Some(false), json!(false)),
        (None, Value::Null),
    ] {
        let input = ClientToHub::SessionInput {
            request_id: "r1".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
            text: "進めて".into(),
            model: None,
            effort: None,
            ultracode: None,
            fast: None,
            plan: None,
            goal: None,
            orchestration: None,
            simplify: None,
            gassho_mode: mode,
            agent_model: None,
            agent_effort: None,
            files: None,
            via: None,
        };
        let input = serde_json::to_value(&input).unwrap();
        assert_eq!(input.get("gasshoMode").is_some(), mode.is_some());
        assert_eq!(input["gasshoMode"], wire);
    }
}
