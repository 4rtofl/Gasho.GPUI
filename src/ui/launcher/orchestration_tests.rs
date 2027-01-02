// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! orchestration (4rtofl/Gasho.Epic#1735) in the launch form of each app: Gasho Canary's has the switch and the
//! orchestrator's model where gasho-daemon takes them, and Gasho's is as it was, also there.

use std::time::Duration;

#[cfg(feature = "canary")]
use gasho_gpui::state::{ANTIGRAVITY, QWEN};
use gpui::{Modifiers, MouseButton, TestAppContext, VisualTestContext, size};
use serde_json::{Value, json};

use super::super::LaunchPlacement;
use super::super::parts::window_for_test;
use super::super::test_hub::ws_hub;
#[cfg(feature = "canary")]
use super::super::tests::hub_event;
use super::super::tests::{connect_for_test, root_for_test};
use super::*;

const SWITCH: &str = "launch-orchestration";
const MODELS: &str = "launch-model-field";

/// The launch form in its dialog on m1, whose gasho-daemon takes orchestration and the models of the agents besides
/// Claude Code; m2's takes neither. What is sent to start a session goes to the hub at `url`.
fn form<'a>(app: &'a mut TestAppContext, url: &str) -> (Entity<Root>, &'a mut VisualTestContext) {
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        let agent = |id: &str, name: &str| json!({"canLaunch": true, "status": "available", "models": [{"id": id, "name": name, "efforts": []}]});
        let machine = |id: &str, takes: bool| {
            json!({
                "id": id, "name": id, "connected": true, "canLaunch": true, "daemonVersion": "1.99.0",
                "folders": ["/repo"], "canLaunchOrchestration": takes, "canLaunchAgentModel": takes,
                "agents": {
                    "codex": agent("gpt-6", "GPT-6"), "antigravity": agent("gemini-4-pro", "Gemini 4 Pro"),
                    "qwen": agent("qwen4-coder", "Qwen4 Coder")
                },
                "modelCatalog": [
                    {"value": "default", "resolvedModel": "claude-opus-5-5", "displayName": "Default (recommended)"},
                    {"value": "sonnet", "resolvedModel": "claude-sonnet-5-5", "displayName": "Sonnet 5.5"}
                ]
            })
        };
        live.machines.list = serde_json::from_value(json!([machine("m1", true), machine("m2", false)])).unwrap();
        root
    });
    cx.simulate_resize(size(px(1280.), px(1000.)));
    root.update(cx, |root, cx| {
        connect_for_test(root, url, cx);
        root.new_session(LaunchPlacement::Modal, cx);
    });
    settle(&root, cx);
    (root, cx)
}

fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.executor().advance_clock(Duration::from_millis(500));
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }
}

fn press(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &'static str) {
    let at = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is drawn"))
        .center();
    cx.simulate_click(at, Modifiers::none());
    settle(root, cx);
}

/// 「起動する」 is pressed: what is sent, without its `requestId`.
fn launched(root: &Entity<Root>, cx: &mut VisualTestContext, next: &impl Fn() -> Value) -> (Value, String) {
    press(root, cx, "launch");
    without_id(next())
}

fn without_id(mut sent: Value) -> (Value, String) {
    let id = sent.as_object_mut().unwrap().remove("requestId").unwrap();
    (sent, id.as_str().unwrap().to_owned())
}

/// What starting a session on m1 as the form opens sent before orchestration.
fn as_before() -> Value {
    json!({"type": "session.launch", "machine": "m1", "cwd": "/repo"})
}

// 完了の条件 6 of 4rtofl/Gasho.GPUI#879.
#[cfg(not(feature = "canary"))]
#[test]
fn gasho_s_form_has_no_orchestration_and_sends_what_it_did() {
    let (url, next) = ws_hub(&["session.launch"]);
    let mut app = TestAppContext::single();
    let (root, cx) = form(&mut app, &url);
    assert!(cx.debug_bounds("launch").is_some());
    assert!(cx.debug_bounds(SWITCH).is_none());
    assert!(cx.debug_bounds(MODELS).is_none());
    assert_eq!(launched(&root, cx, &next).0, as_before());
}

// 完了の条件 1: the switch is there, off, where gasho-daemon takes orchestration, and is not where it does not.
#[cfg(feature = "canary")]
#[test]
fn the_form_has_the_switch_off_only_where_gasho_daemon_takes_orchestration() {
    let (url, _next) = ws_hub(&["session.launch"]);
    let mut app = TestAppContext::single();
    let (root, cx) = form(&mut app, &url);
    let on = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        root.read_with(cx, |root, cx| root.launcher(cx).unwrap().orchestration.on)
    };
    assert!(cx.debug_bounds(SWITCH).is_some());
    assert!(!on(&root, cx));
    assert!(cx.debug_bounds(MODELS).is_none(), "no model to pick while it is off");
    press(&root, cx, SWITCH);
    assert!(on(&root, cx));
    assert!(cx.debug_bounds(MODELS).is_some());

    root.update(cx, |root, cx| root.launcher_machine("m2", cx));
    settle(&root, cx);
    assert!(cx.debug_bounds("launch").is_some());
    assert!(cx.debug_bounds(SWITCH).is_none());
    assert!(cx.debug_bounds(MODELS).is_none());

    // Off again on coming back, as the agent and the folder go back.
    root.update(cx, |root, cx| root.launcher_machine("m1", cx));
    settle(&root, cx);
    assert!(cx.debug_bounds(SWITCH).is_some());
    assert!(!on(&root, cx));
}

// 完了の条件 1 for Qwen Code, which gasho-daemon starts no orchestrator of: the switch is not there, and what was
// switched on for another agent is not asked for.
#[cfg(feature = "canary")]
#[test]
fn qwen_code_has_no_switch_and_starts_without_orchestration_also_once_it_was_on() {
    let (url, next) = ws_hub(&["session.launch"]);
    let mut app = TestAppContext::single();
    let (root, cx) = form(&mut app, &url);
    press(&root, cx, SWITCH);
    assert!(cx.debug_bounds(MODELS).is_some());

    root.update(cx, |root, cx| root.pick_launch_agent(QWEN, cx));
    settle(&root, cx);
    assert!(cx.debug_bounds("launch").is_some());
    assert!(cx.debug_bounds(SWITCH).is_none());
    assert!(cx.debug_bounds(MODELS).is_none());
    assert!(stops_between(&root, cx).is_empty(), "nor does Tab come to them");
    let mut want = as_before();
    want["agent"] = json!(QWEN);
    let (sent, id) = launched(&root, cx, &next);
    assert_eq!(sent, want);

    // Another agent has it as it was left.
    refused(&root, cx, &id);
    root.update(cx, |root, cx| root.pick_launch_agent(CODEX, cx));
    settle(&root, cx);
    assert!(cx.debug_bounds(SWITCH).is_some());
    want["agent"] = json!(CODEX);
    want["orchestration"] = json!(true);
    assert_eq!(launched(&root, cx, &next).0, want);
}

// 完了の条件 2.
#[cfg(feature = "canary")]
#[test]
fn off_what_is_sent_is_as_before_and_on_it_says_orchestration() {
    let (url, next) = ws_hub(&["session.launch"]);
    let mut app = TestAppContext::single();
    let (root, cx) = form(&mut app, &url);
    let (sent, id) = launched(&root, cx, &next);
    assert_eq!(sent, as_before());

    refused(&root, cx, &id);
    press(&root, cx, SWITCH);
    let mut on = as_before();
    on["orchestration"] = json!(true);
    let (sent, id) = launched(&root, cx, &next);
    assert_eq!(sent, on);

    // Off again, it is as before.
    refused(&root, cx, &id);
    press(&root, cx, SWITCH);
    assert_eq!(launched(&root, cx, &next).0, as_before());
}

/// gasho-daemon could not start what was sent with `id`: the form is there to send again.
#[cfg(feature = "canary")]
fn refused(root: &Entity<Root>, cx: &mut VisualTestContext, id: &str) {
    answered(root, cx, id, json!({"ok": false, "error": "起動できない理由"}));
}

#[cfg(feature = "canary")]
fn answered(root: &Entity<Root>, cx: &mut VisualTestContext, id: &str, result: Value) {
    let event = hub_event(json!({"type": "command.result", "requestId": id, "machine": "m1", "result": result}));
    root.update(cx, |root, cx| root.ws_event(event, cx));
    settle(root, cx);
}

// 完了の条件 3: the model is picked from the list of the agent picked, whose first is its default.
#[cfg(feature = "canary")]
#[test]
fn on_the_agent_and_the_model_picked_are_sent() {
    for (agent, model) in [(CLAUDE, "sonnet"), (CODEX, "gpt-6"), (ANTIGRAVITY, "gemini-4-pro")] {
        let (url, next) = ws_hub(&["session.launch"]);
        let mut app = TestAppContext::single();
        let (root, cx) = form(&mut app, &url);
        root.update(cx, |root, cx| root.pick_launch_agent(agent, cx));
        settle(&root, cx);
        press(&root, cx, SWITCH);
        press(&root, cx, MODELS);
        press(&root, cx, "launch-model-option-1");
        let mut want = as_before();
        if agent != CLAUDE {
            want["agent"] = json!(agent);
        }
        want["orchestration"] = json!(true);
        want["model"] = json!(model);
        assert_eq!(launched(&root, cx, &next).0, want);
    }
}

// 完了の条件 4: 「信頼して起動する」 sends the same launch again. Switched off or with another model instead, the
// question goes, as it was of the launch before.
#[cfg(feature = "canary")]
#[test]
fn trusting_the_folder_keeps_orchestration_and_the_model_and_changing_them_takes_the_question_away() {
    let (url, next) = ws_hub(&["session.launch"]);
    let mut app = TestAppContext::single();
    let (root, cx) = form(&mut app, &url);
    press(&root, cx, SWITCH);
    root.update(cx, |root, cx| root.pick_launch_model(CLAUDE, Some("sonnet"), cx));
    settle(&root, cx);
    let (first, id) = launched(&root, cx, &next);
    let asks = json!({"ok": false, "needsTrust": true, "trustWarnings": []});
    answered(&root, cx, &id, asks.clone());
    root.update(cx, |root, cx| root.trust_launch(cx));
    let (again, id) = without_id(next());
    let mut want = first;
    want["trust"] = json!(true);
    assert_eq!(again, want);
    assert_eq!(
        (&want["orchestration"], &want["model"]),
        (&json!(true), &json!("sonnet"))
    );

    refused(&root, cx, &id);
    let asked = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        root.read_with(cx, |root, cx| root.launcher(cx).unwrap().flow.to_trust().is_some())
    };
    let (_, id) = launched(&root, cx, &next);
    answered(&root, cx, &id, asks.clone());
    assert!(asked(&root, cx));
    root.update(cx, |root, cx| root.pick_launch_model(CLAUDE, None, cx));
    settle(&root, cx);
    assert!(!asked(&root, cx));

    let (_, id) = launched(&root, cx, &next);
    answered(&root, cx, &id, asks);
    assert!(asked(&root, cx));
    press(&root, cx, SWITCH);
    assert!(!asked(&root, cx));
}

/// What Tab comes to in the form after the agent and before the folder, whose 「i」 is left out.
#[cfg(feature = "canary")]
fn stops_between(root: &Entity<Root>, cx: &mut VisualTestContext) -> Vec<Stop> {
    root.read_with(cx, |root, cx| {
        let stops: Vec<Stop> = (root.dialog_stops(cx).expect("the form is open").into_iter())
            .map(|(stop, _)| stop)
            .filter(|stop| *stop != Stop::Control(Control::Tip))
            .collect();
        let at = |control: Control| {
            let control = Stop::Control(control);
            stops.iter().position(|stop| *stop == control).unwrap()
        };
        stops[at(Control::LaunchAgent) + 1..at(Control::LaunchFolder)].to_vec()
    })
}

// Tab goes through them after the agent and before the folder, as they show; not to the model while it is off.
#[cfg(feature = "canary")]
#[test]
fn tab_comes_to_the_switch_and_then_the_model() {
    let (url, _next) = ws_hub(&["session.launch"]);
    let mut app = TestAppContext::single();
    let (root, cx) = form(&mut app, &url);
    assert_eq!(stops_between(&root, cx), [Stop::Control(Control::LaunchOrchestration)]);
    press(&root, cx, SWITCH);
    assert_eq!(
        stops_between(&root, cx),
        [
            Stop::Control(Control::LaunchOrchestration),
            Stop::Control(Control::LaunchModel)
        ]
    );
}

// 完了の条件 6 of 4rtofl/Gasho.GPUI#881: the orchestrator set is picked as it is switched on, and another picked after
// is what starts.
#[cfg(feature = "canary")]
#[test]
fn switched_on_it_starts_the_orchestrator_set_unless_another_is_picked() {
    let (url, next) = ws_hub(&["session.launch"]);
    let mut app = TestAppContext::single();
    let (root, cx) = form(&mut app, &url);
    root.update(cx, |root, _| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        let server = json!({"orchestration": {"commander": {"agent": "codex", "model": "gpt-6"}}});
        live.machines.server = Some(serde_json::from_value(server).unwrap());
    });
    settle(&root, cx);
    press(&root, cx, SWITCH);
    let mut set = as_before();
    set["agent"] = json!("codex");
    set["orchestration"] = json!(true);
    set["model"] = json!("gpt-6");
    let (sent, id) = launched(&root, cx, &next);
    assert_eq!(sent, set);
    refused(&root, cx, &id);

    // Another agent, with its default model.
    root.update(cx, |root, cx| root.pick_launch_agent(ANTIGRAVITY, cx));
    settle(&root, cx);
    let mut other = as_before();
    other["agent"] = json!("antigravity");
    other["orchestration"] = json!(true);
    let (sent, id) = launched(&root, cx, &next);
    assert_eq!(sent, other);
    refused(&root, cx, &id);

    // Switched off and on again it is the one set, and off, the agent there was before.
    press(&root, cx, SWITCH);
    press(&root, cx, SWITCH);
    press(&root, cx, SWITCH);
    let mut off = as_before();
    off["agent"] = json!("antigravity");
    assert_eq!(launched(&root, cx, &next).0, off);
}

// 完了の条件 1 and 2 of 4rtofl/Gasho.GPUI#1282: with none set it is the one built in, where its agent can be used.
#[cfg(feature = "canary")]
#[test]
fn switched_on_it_starts_the_orchestrator_built_in_while_none_is_set() {
    let set = json!({"commander": {"agent": "codex", "model": "gpt-6"}});
    for (set, there, starts) in [
        (json!({}), true, Some(("antigravity", "gemini-4-pro"))),
        (json!({}), false, None),
        (set, true, Some(("codex", "gpt-6"))),
    ] {
        let (url, next) = ws_hub(&["session.launch"]);
        let mut app = TestAppContext::single();
        let (root, cx) = form(&mut app, &url);
        let case = format!("set: {set}, Antigravity is there: {there}");
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.machines.server = Some(serde_json::from_value(json!({"orchestration": set})).unwrap());
            let machine = &mut live.machines.list[0];
            let built_in = json!({"commander": {"agent": "antigravity", "model": "gemini-4-pro"}});
            machine.orchestration_defaults = Some(serde_json::from_value(built_in).unwrap());
            if !there {
                machine.agents.remove(ANTIGRAVITY);
            }
        });
        settle(&root, cx);
        press(&root, cx, SWITCH);
        let mut want = as_before();
        want["orchestration"] = json!(true);
        if let Some((agent, model)) = starts {
            want["agent"] = json!(agent);
            want["model"] = json!(model);
        }
        assert_eq!(launched(&root, cx, &next).0, want, "{case}");
    }
}

/// The 「＋」 of the sidebar's project, and that of the tabs.
const PLUSES: [&str; 2] = ["group-launch-m1\u{1f}/repo", "tabs-launch"];
const IN_MENU: &str = "menu-launch-orchestration";

/// The page of a session in /repo on m1, whose gasho-daemon `takes` orchestration or not. Claude Code is its only agent,
/// or Codex is there too (`codex`).
fn page(app: &mut TestAppContext, takes: bool, codex: bool) -> (Entity<Root>, &mut VisualTestContext) {
    let mut agents = json!({"claude": {"canLaunch": true, "status": "available"}});
    if codex {
        agents["codex"] = agents["claude"].clone();
    }
    let machine = json!({
        "id": "m1", "name": "box", "connected": true, "canLaunch": true, "daemonVersion": "1.99.0",
        "folders": ["/repo"], "canLaunchOrchestration": takes, "agents": agents,
        "modelCatalog": [
            {"value": "default", "resolvedModel": "claude-opus-5-5", "displayName": "Default (recommended)"},
            {"value": "sonnet", "resolvedModel": "claude-sonnet-5-5", "displayName": "Sonnet 5.5"}
        ],
        "sessions": [{
            "sessionId": "s1", "managed": true, "cwd": "/repo", "status": "idle", "lastActivityAt": 1., "startedAt": 1.,
            "worktree": {"path": "/repo", "repo": "/repo", "branch": "main"}
        }]
    });
    let server = json!({"orchestration": {"commander": {"agent": "claude", "model": "sonnet"}}});
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        root.sidebar_view.as_mut(cx).grouping = gasho_gpui::worktree::grouping::Grouping::Repo;
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = serde_json::from_value(json!([machine])).unwrap();
        live.machines.server = Some(serde_json::from_value(server).unwrap());
        live.follow_open_session();
        root
    });
    cx.simulate_resize(size(px(1280.), px(1000.)));
    settle(&root, cx);
    (root, cx)
}

fn right_press(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &'static str) {
    let at = cx.debug_bounds(selector).expect("a 「＋」").center();
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    settle(root, cx);
}

// 完了の条件 8 and 9 of 4rtofl/Gasho.GPUI#881: the menu is there for it alone too, where there is no other agent to pick.
#[test]
fn the_menu_of_a_plus_has_orchestration_only_in_canary_where_gasho_daemon_takes_it() {
    for plus in PLUSES {
        for (takes, codex) in [(true, false), (true, true), (false, false), (false, true)] {
            let mut app = TestAppContext::single();
            let (root, cx) = page(&mut app, takes, codex);
            right_press(&root, cx, plus);
            let offered = takes && cfg!(feature = "canary");
            let case = format!("{plus}, takes it: {takes}, Codex too: {codex}");
            assert_eq!(cx.debug_bounds(IN_MENU).is_some(), offered, "{case}");
            let menu = root.read_with(cx, |root, _| root.menu.is_some());
            assert_eq!(menu, offered || codex, "{case}");
        }
    }
}

// 完了の条件 9 of 4rtofl/Gasho.GPUI#881.
#[cfg(feature = "canary")]
#[test]
fn orchestration_in_the_menu_of_a_plus_opens_the_form_there_with_it_on_and_starts_nothing_yet() {
    for plus in PLUSES {
        let (url, next) = ws_hub(&["session.launch"]);
        let mut app = TestAppContext::single();
        let (root, cx) = page(&mut app, true, false);
        root.update(cx, |root, cx| connect_for_test(root, &url, cx));
        right_press(&root, cx, plus);
        press(&root, cx, IN_MENU);
        root.read_with(cx, |root, cx| {
            assert!(root.menu.is_none());
            let Screen::Connected(live) = &root.screen else {
                unreachable!("the tests' window is connected")
            };
            let launcher = live.launcher(cx).expect("the form is open");
            assert!(launcher.orchestration.on && launcher.placement == LaunchPlacement::Modal);
            assert!(!launcher.busy() && !live.tab_launching() && live.heading_launch.is_none());
        });
        let mut want = as_before();
        want["orchestration"] = json!(true);
        want["model"] = json!("sonnet");
        assert_eq!(
            launched(&root, cx, &next).0,
            want,
            "{plus}: the first sent, with the orchestrator set"
        );
    }
}

// Where a session is of Qwen Code unless another agent is picked, the form opens on Claude Code, which can be an
// orchestrator, and stays on it switched off.
#[cfg(feature = "canary")]
#[test]
fn orchestration_in_the_menu_opens_on_claude_code_where_qwen_code_is_the_default() {
    let (url, next) = ws_hub(&["session.launch"]);
    let mut app = TestAppContext::single();
    let (root, cx) = page(&mut app, true, false);
    root.update(cx, |root, cx| {
        connect_for_test(root, &url, cx);
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        let qwen = json!({"canLaunch": true, "status": "available"});
        let agents = &mut live.machines.list[0].agents;
        agents.insert(QWEN.to_owned(), serde_json::from_value(qwen).unwrap());
        live.machines.server = Some(serde_json::from_value(json!({"defaultAgent": QWEN})).unwrap());
    });
    settle(&root, cx);
    right_press(&root, cx, PLUSES[0]);
    press(&root, cx, IN_MENU);
    let mut want = as_before();
    want["orchestration"] = json!(true);
    let (sent, id) = launched(&root, cx, &next);
    assert_eq!(sent, want);

    refused(&root, cx, &id);
    press(&root, cx, SWITCH);
    assert!(cx.debug_bounds(SWITCH).is_some());
    assert_eq!(launched(&root, cx, &next).0, as_before());
}

// Pressed as it is, a 「＋」 starts a session at once, as before.
#[test]
fn a_plus_pressed_starts_without_orchestration_at_once() {
    for plus in PLUSES {
        let (url, next) = ws_hub(&["session.launch"]);
        let mut app = TestAppContext::single();
        let (root, cx) = page(&mut app, true, false);
        root.update(cx, |root, cx| connect_for_test(root, &url, cx));
        press(&root, cx, plus);
        assert_eq!(without_id(next()).0, as_before(), "{plus}");
    }
}
