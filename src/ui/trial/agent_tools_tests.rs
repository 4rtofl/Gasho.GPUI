// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 4rtofl/Gasho.GPUI#1154: the button of the tools on the sessions of every agent, with Codex's Fast, Plan, the goal
//! and the orchestration in Gasho Canary, and the message box as before in Gasho. Each test names the condition of the
//! issue it is for (完了の条件).

use std::time::Duration;

use gpui::{Bounds, Entity, Modifiers, Pixels, TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};

use super::super::parts::window_for_test;
use super::super::tab_stops::session_tests::hub;
use super::super::tests::root_for_test;
use super::super::{Root, Screen};

/// What each agent's sessions do, as gasho-daemon says it.
const CLAUDE: &[&str] = &[
    "model",
    "effort",
    "ultracode",
    "fast",
    "files",
    "plan",
    "goal",
    "orchestration",
];
const CODEX: &[&str] = &["model", "effort", "fast", "files", "plan", "goal", "orchestration"];
const ANTIGRAVITY: &[&str] = &["model", "effort", "files", "plan", "goal", "orchestration"];
#[cfg(feature = "canary")]
const QWEN: &[&str] = &["model", "files", "plan", "goal"];

/// What a gasho-daemon with all of it switches with an input.
const FEATURES: &[&str] = CLAUDE;

/// The working server m1, which switches `features`, with the session s1 of `agent`, whose sessions do `operations`:
/// what `session` says of it is added to what it is started with. An agent but Claude Code lists two models: `quick`,
/// which has Fast, and `slow`.
fn machine(features: &[&str], agent: &str, operations: &[&str], session: &Value) -> Value {
    let mut info = json!({"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle", "agent": agent});
    let started = match agent {
        "claude" => json!({"model": "Opus 5.5", "effort": "high"}),
        _ => json!({"model": "quick", "agentEffort": "low"}),
    };
    for more in [&started, session] {
        (info.as_object_mut().expect("a session")).extend(more.as_object().expect("an object").clone());
    }
    let mut told = json!({"status": "available", "canLaunch": true, "operations": operations});
    if agent != "claude" {
        told["models"] = json!([
            {"id": "quick", "name": "Quick", "efforts": ["low", "high"], "defaultEffort": "low", "fast": true},
            {"id": "slow", "name": "Slow", "efforts": ["low", "high"], "defaultEffort": "low"}
        ]);
    }
    json!({
        "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.150.0", "features": features,
        "models": [{"id": "default", "name": "Opus 5.5"}, {"id": "opus", "name": "Opus 5.5"}],
        "agents": {agent: told}, "sessions": [info]
    })
}

/// A window on the session s1 of `machine`.
fn window(app: &mut TestAppContext, machine: Value) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window_for_test(app, move |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = vec![serde_json::from_value(machine).expect("a machine")].into();
        live.follow_open_session();
        root
    });
    cx.simulate_resize(size(px(1200.), px(900.)));
    cx.run_until_parked();
    (root, cx)
}

/// Where `selector` is drawn, once what moves has come to rest.
fn bounds(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &'static str) -> Option<Bounds<Pixels>> {
    cx.executor().advance_clock(Duration::from_secs(1));
    root.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    cx.debug_bounds(selector)
}

/// Sends `text` from the message box.
fn send(root: &Entity<Root>, cx: &mut VisualTestContext, text: &str) {
    root.update(cx, |root, cx| {
        root.message_box(cx).update(cx, |input, cx| input.set_text(text, cx));
        root.send_input(cx);
    });
    cx.run_until_parked();
}

/// What `sent` asks to switch.
fn switched(mut sent: Value) -> Value {
    for key in ["type", "requestId", "machine", "sessionId", "text"] {
        sent.as_object_mut().expect("an object").remove(key);
    }
    sent
}

// 完了の条件 11: whatever the working server and its agents take, Gasho has no button of the tools, and sends none of
// them.
#[cfg(not(feature = "canary"))]
#[test]
fn gasho_has_none_of_the_tools_of_the_agents() {
    for (agent, operations) in [("claude", CLAUDE), ("codex", CODEX), ("antigravity", ANTIGRAVITY)] {
        let mut app = TestAppContext::single();
        let session = json!({"plan": true, "orchestration": true});
        let (root, cx) = window(&mut app, machine(FEATURES, agent, operations, &session));
        assert!(bounds(&root, cx, "pick-effort").is_some(), "{agent}");
        assert!(cx.debug_bounds("pick-tools").is_none(), "{agent}");
        let next = hub(&root, cx, &["session.input"]);
        send(&root, cx, "hi");
        assert_eq!(switched(next()), json!({}), "{agent}");
    }
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, machine(FEATURES, "claude", CLAUDE, &json!({})));
    let effort = bounds(&root, cx, "pick-effort").expect("the effort button is drawn");
    cx.simulate_click(effort.center(), Modifiers::none());
    assert!(bounds(&root, cx, "effort-picker").is_some());
    for row in ["plan-row", "goal-row", "orchestration-row"] {
        assert!(cx.debug_bounds(row).is_none(), "{row}");
    }
}

#[cfg(feature = "canary")]
mod canary {
    use gasho_gpui::state::CommandResult;
    use gasho_gpui::usage::now_ms;

    use super::super::super::MAX_INPUT;
    use super::super::super::pickers::Pick;
    use super::*;

    /// The working server with all of it, and the session s1 of `agent`.
    fn all(agent: &str, session: Value) -> Value {
        let operations = match agent {
            "claude" => CLAUDE,
            "codex" => CODEX,
            "antigravity" => ANTIGRAVITY,
            _ => QWEN,
        };
        machine(FEATURES, agent, operations, &session)
    }

    /// The names of the rows of the menu of the tools, and whether each is on: none without the button.
    fn tools(root: &Entity<Root>, cx: &mut VisualTestContext) -> Vec<(String, bool)> {
        root.read_with(cx, |root, _| {
            let tools = root.box_pickers().and_then(|pickers| pickers.tools);
            tools.map_or_else(Vec::new, |tools| {
                (tools.rows())
                    .map(|(tool, switch)| (tool.name().to_string(), switch.value))
                    .collect()
            })
        })
    }

    fn names(root: &Entity<Root>, cx: &mut VisualTestContext) -> Vec<String> {
        tools(root, cx).into_iter().map(|(name, _)| name).collect()
    }

    /// Whether the tool `name` is on, for the next message.
    fn is_on(root: &Entity<Root>, cx: &mut VisualTestContext, name: &str) -> bool {
        let tools = tools(root, cx);
        let of = tools.iter().find(|(of, _)| of == name);
        of.unwrap_or_else(|| panic!("no {name} among {tools:?}")).1
    }

    /// What the button of the tools says under the pointer, which is its name for assistive technology too.
    fn title(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
        root.read_with(cx, |root, _| {
            let tools = root.box_pickers().and_then(|pickers| pickers.tools);
            tools.expect("the button of the tools").title().to_string()
        })
    }

    fn click(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &'static str) {
        let at = bounds(root, cx, selector).unwrap_or_else(|| panic!("{selector} is not drawn"));
        cx.simulate_click(at.center(), Modifiers::none());
        cx.run_until_parked();
    }

    /// Presses the switch `row` in the menu of the tools, opened for it and closed after.
    fn press(root: &Entity<Root>, cx: &mut VisualTestContext, row: &'static str) {
        click(root, cx, "pick-tools");
        click(root, cx, row);
        cx.simulate_keystrokes("escape");
        assert!(bounds(root, cx, "tools-picker").is_none(), "the menu is closed");
    }

    /// The working server tells of itself and its session anew.
    fn told(root: &Entity<Root>, cx: &mut VisualTestContext, machine: Value) {
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.machines.list = vec![serde_json::from_value(machine).expect("a machine")].into();
            root.settle_picks(cx);
            cx.notify();
        });
        cx.run_until_parked();
    }

    /// gasho-daemon answers the input `sent` with `result`.
    fn answered(root: &Entity<Root>, cx: &mut VisualTestContext, sent: &Value, result: Value) {
        let result: CommandResult = serde_json::from_value(result).expect("a result");
        let request = sent["requestId"].as_str().expect("the request's id");
        root.update(cx, |root, cx| root.handle_input_result(request, &result, cx));
        cx.run_until_parked();
    }

    // 完了の条件 1
    #[test]
    fn the_sessions_of_every_agent_have_the_button_of_the_tools_they_have() {
        let agents: [(&str, &[&str]); 4] = [
            (
                "claude",
                &["Ultracode", "Fast", "Plan", "ゴール", "オーケストレーション"],
            ),
            ("codex", &["Fast", "Plan", "ゴール", "オーケストレーション"]),
            ("antigravity", &["Plan", "ゴール", "オーケストレーション"]),
            ("qwen", &["Plan", "ゴール"]),
        ];
        for (agent, has) in agents {
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, all(agent, json!({})));
            assert_eq!(names(&root, cx), has, "{agent}");
            assert_eq!(title(&root, cx), has.join("・"), "{agent}");
            click(&root, cx, "pick-tools");
            let menu = bounds(&root, cx, "tools-picker").unwrap_or_else(|| panic!("the menu of {agent} is open"));
            let mut top = menu.top();
            let rows = ["ultracode-row", "fast-row", "plan-row", "goal-row", "orchestration-row"];
            for (row, name) in rows
                .into_iter()
                .zip(["Ultracode", "Fast", "Plan", "ゴール", "オーケストレーション"])
            {
                let drawn = cx.debug_bounds(row);
                assert_eq!(drawn.is_some(), has.contains(&name), "{agent}: {row}");
                if let Some(drawn) = drawn {
                    assert!(top <= drawn.top() && drawn.bottom() <= menu.bottom(), "{agent}: {row}");
                    top = drawn.bottom();
                }
            }
            // On in the session: on the button by its icon.
            assert!(cx.debug_bounds("pick-tools-plan").is_none(), "{agent}");
            told(&root, cx, all(agent, json!({"plan": true})));
            assert!(bounds(&root, cx, "pick-tools-plan").is_some(), "{agent}");
        }
    }

    // 完了の条件 1: an agent whose list of models did not come through has the button alone.
    #[test]
    fn an_agent_without_the_list_of_its_models_has_the_button_of_the_tools() {
        let mut app = TestAppContext::single();
        let mut machine = all("antigravity", json!({}));
        machine["agents"]["antigravity"]["models"] = json!([]);
        let (root, cx) = window(&mut app, machine);
        assert!(bounds(&root, cx, "pick-model").is_none());
        let next = hub(&root, cx, &["session.input"]);
        press(&root, cx, "plan-row");
        send(&root, cx, "計画して");
        assert_eq!(switched(next()), json!({"plan": true}));
    }

    // 完了の条件 2
    #[test]
    fn codex_has_fast_on_a_model_with_it_alone_and_sends_none_on_another() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, all("codex", json!({"model": "slow"})));
        assert_eq!(names(&root, cx), ["Plan", "ゴール", "オーケストレーション"]);
        let next = hub(&root, cx, &["session.input"]);

        // On the model picked for the next message, not the session's.
        let pick = |model: &str, cx: &mut VisualTestContext| {
            let pick = Pick::AgentModel(Some(model.into()));
            root.update(cx, |root, cx| root.pick(pick, true, cx));
        };
        pick("quick", cx);
        press(&root, cx, "fast-row");
        assert!(is_on(&root, cx, "Fast"));
        send(&root, cx, "急いで");
        assert_eq!(switched(next()), json!({"agentModel": "quick", "fast": true}));

        // Fast goes with the model that has it, and is not sent though it was picked.
        pick("slow", cx);
        assert_eq!(names(&root, cx), ["Plan", "ゴール", "オーケストレーション"]);
        send(&root, cx, "ゆっくり");
        assert_eq!(switched(next()), json!({}));

        pick("quick", cx);
        told(&root, cx, all("codex", json!({"fast": true})));
        assert!(is_on(&root, cx, "Fast"));
        press(&root, cx, "fast-row");
        send(&root, cx, "標準で");
        assert_eq!(switched(next())["fast"], json!(false));
    }

    // 完了の条件 3
    #[test]
    fn plan_is_sent_with_the_message_that_turns_it_on_or_off() {
        for agent in ["claude", "codex", "antigravity", "qwen"] {
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, all(agent, json!({})));
            let next = hub(&root, cx, &["session.input"]);
            press(&root, cx, "plan-row");
            // To be switched to: the dot on the button, and what it says.
            assert!(bounds(&root, cx, "pending-dot").is_some(), "{agent}");
            assert!(cx.debug_bounds("pick-tools-plan").is_some(), "{agent}");
            assert_eq!(title(&root, cx), "送るときに切り替えます", "{agent}");
            send(&root, cx, "計画して");
            assert_eq!(switched(next()), json!({"plan": true}), "{agent}");

            // The session is in Plan: it goes on so, with nothing sent.
            told(&root, cx, all(agent, json!({"plan": true})));
            assert!(is_on(&root, cx, "Plan"), "{agent}");
            assert!(bounds(&root, cx, "pending-dot").is_none(), "{agent}");
            send(&root, cx, "続けて");
            assert_eq!(switched(next()), json!({}), "{agent}");

            press(&root, cx, "plan-row");
            send(&root, cx, "進めて");
            assert_eq!(switched(next()), json!({"plan": false}), "{agent}");
        }
    }

    // 完了の条件 4
    #[test]
    fn plan_goes_off_as_the_agent_leaves_it() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, all("claude", json!({})));
        let next = hub(&root, cx, &["session.input"]);
        press(&root, cx, "plan-row");
        send(&root, cx, "計画して");
        assert_eq!(switched(next()), json!({"plan": true}));
        told(&root, cx, all("claude", json!({"plan": true})));
        assert!(is_on(&root, cx, "Plan"));
        // Its plan approved, Claude Code goes on in another mode.
        told(&root, cx, all("claude", json!({})));
        assert!(!is_on(&root, cx, "Plan"));
        assert!(bounds(&root, cx, "pending-dot").is_none());
        assert!(cx.debug_bounds("pick-tools-plan").is_none());
        send(&root, cx, "続けて");
        assert_eq!(switched(next()), json!({}));
    }

    // 完了の条件 5
    #[test]
    fn the_goal_goes_with_one_message() {
        for agent in ["claude", "codex", "antigravity", "qwen"] {
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, all(agent, json!({})));
            let next = hub(&root, cx, &["session.input"]);
            press(&root, cx, "goal-row");
            assert!(is_on(&root, cx, "ゴール"), "{agent}");
            assert!(bounds(&root, cx, "pick-tools-goal").is_some(), "{agent}");
            send(&root, cx, "試験を通す");
            assert_eq!(switched(next()), json!({"goal": true}), "{agent}");
            // Off as it is sent, before anything is answered.
            assert!(!is_on(&root, cx, "ゴール"), "{agent}");
            assert!(bounds(&root, cx, "pick-tools-goal").is_none(), "{agent}");
            send(&root, cx, "続けて");
            assert_eq!(switched(next()), json!({}), "{agent}");

            // Turned on and off again, nothing is sent.
            press(&root, cx, "goal-row");
            press(&root, cx, "goal-row");
            send(&root, cx, "もう一度");
            assert_eq!(switched(next()), json!({}), "{agent}");
        }
    }

    // 完了の条件 5: a message that could not be sent is put back in the box, and its goal with it.
    #[test]
    fn the_goal_comes_back_with_a_message_that_was_not_sent() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, all("claude", json!({})));
        let next = hub(&root, cx, &["session.input"]);
        press(&root, cx, "goal-row");
        send(&root, cx, "試験を通す");
        answered(&root, cx, &next(), json!({"ok": false, "error": "送れませんでした"}));
        assert!(is_on(&root, cx, "ゴール"));
        root.update(cx, |root, cx| root.send_input(cx));
        let again = next();
        assert_eq!((&again["text"], &again["goal"]), (&json!("試験を通す"), &json!(true)));

        // As with one put back since the connection was lost before its result came.
        assert!(!is_on(&root, cx, "ゴール"));
        root.update(cx, |root, cx| root.clear_inflight_inputs(cx));
        assert!(!is_on(&root, cx, "ゴール"), "not before it is put back");
        cx.update(|window, cx| root.update(cx, |root, cx| root.put_back_unsent(window, cx)));
        assert!(is_on(&root, cx, "ゴール"));

        // When the user already typed a draft in the box, putting back an unsent goal must not mark the draft as a goal.
        root.update(cx, |root, cx| root.send_input(cx));
        let _ = next();
        assert!(!is_on(&root, cx, "ゴール"));
        root.update(cx, |root, cx| root.clear_inflight_inputs(cx));
        root.update(cx, |root, cx| {
            root.message_box(cx)
                .update(cx, |input, cx| input.set_text("別の下書き", cx));
        });
        cx.update(|window, cx| root.update(cx, |root, cx| root.put_back_unsent(window, cx)));
        assert!(!is_on(&root, cx, "ゴール"), "draft must not become a goal");
        assert_eq!(
            root.read_with(cx, |root, cx| root.message_box(cx).read(cx).text().to_owned()),
            "別の下書き\n試験を通す"
        );
    }

    // 完了の条件 5: a message kept to be sent later cannot be a goal, which would come as a plain message, and make a goal
    // of the next one sent. Plan stays picked for that one, as Fast does.
    #[test]
    fn a_goal_is_not_scheduled_and_stays_picked_with_what_was_written() {
        let mut app = TestAppContext::single();
        let mut machine = all("claude", json!({}));
        machine["canScheduleMessages"] = json!(true);
        let (root, cx) = window(&mut app, machine);
        let next = hub(&root, cx, &["schedule.create"]);
        press(&root, cx, "plan-row");
        press(&root, cx, "goal-row");
        root.update(cx, |root, _| {
            root.detail_mut().expect("the session is open").send_at = Some(now_ms() as i64 + 3_600_000);
        });
        send(&root, cx, "試験を通す");
        root.read_with(cx, |root, cx| {
            let detail = root.detail_ref().expect("the session is open");
            assert_eq!(
                detail.error.as_ref().map(ToString::to_string).as_deref(),
                Some("ゴールは予約できません。ゴールをオフにするか、予約をやめてください。")
            );
            assert!(detail.scheduling.is_empty());
            assert!(detail.send_at.is_some());
            assert_eq!(root.message_box(cx).read(cx).text(), "試験を通す");
        });
        assert!(is_on(&root, cx, "ゴール"));

        press(&root, cx, "goal-row");
        send(&root, cx, "続けて");
        let kept = next();
        assert_eq!(kept["text"], "続けて", "nothing was kept before it");
        assert_eq!((&kept["plan"], &kept["goal"]), (&Value::Null, &Value::Null));
        assert!(is_on(&root, cx, "Plan"));
    }

    // 完了の条件 6
    #[test]
    fn the_orchestration_is_under_the_line_and_sent_with_the_message_that_turns_it_on_or_off() {
        for agent in ["claude", "codex", "antigravity"] {
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, all(agent, json!({})));
            let next = hub(&root, cx, &["session.input"]);
            click(&root, cx, "pick-tools");
            let line = bounds(&root, cx, "tools-line").unwrap_or_else(|| panic!("the line of {agent}"));
            let goal = cx.debug_bounds("goal-row").expect("the goal's row");
            let row = cx.debug_bounds("orchestration-row").expect("the orchestration's row");
            assert!(goal.bottom() <= line.top() && line.bottom() <= row.top(), "{agent}");
            cx.simulate_keystrokes("escape");

            press(&root, cx, "orchestration-row");
            send(&root, cx, "分けて");
            assert_eq!(switched(next()), json!({"orchestration": true}), "{agent}");
            told(&root, cx, all(agent, json!({"orchestration": true})));
            assert!(is_on(&root, cx, "オーケストレーション"), "{agent}");
            assert!(bounds(&root, cx, "pick-tools-orchestration").is_some(), "{agent}");
            press(&root, cx, "orchestration-row");
            send(&root, cx, "ひとりで");
            assert_eq!(switched(next()), json!({"orchestration": false}), "{agent}");
        }
    }

    // 完了の条件 7
    #[test]
    fn no_orchestration_is_offered_to_qwen_code_a_chat_a_subtask_or_a_reaction() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, all("qwen", json!({})));
        assert_eq!(names(&root, cx), ["Plan", "ゴール"]);
        for (what, session) in [
            ("a subtask", json!({"subtask": {"firstSessionId": "s1"}})),
            ("a Reaction's conversation", json!({"automationId": "r1"})),
        ] {
            told(&root, cx, all("claude", session));
            assert_eq!(names(&root, cx), ["Ultracode", "Fast", "Plan", "ゴール"], "{what}");
        }
        // A chat's box has no button of the tools at all.
        told(&root, cx, all("claude", json!({"profile": "chat"})));
        assert_eq!(names(&root, cx), Vec::<String>::new());
    }

    // 完了の条件 8
    #[test]
    fn what_was_not_switched_is_no_longer_picked_and_why_is_said() {
        const WHY: &str = "Plan とオーケストレーションに切り替えられませんでした。";
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, all("codex", json!({})));
        let next = hub(&root, cx, &["session.input"]);
        for row in ["fast-row", "plan-row", "goal-row", "orchestration-row"] {
            press(&root, cx, row);
        }
        send(&root, cx, "始めて");
        let sent = next();
        assert_eq!(
            switched(sent.clone()),
            json!({"fast": true, "plan": true, "goal": true, "orchestration": true})
        );
        let unapplied = ["plan", "goal", "orchestration"];
        let result = json!({"ok": true, "warning": WHY, "unapplied": unapplied});
        answered(&root, cx, &sent, result);
        let on: Vec<_> = tools(&root, cx).into_iter().filter(|(_, on)| *on).collect();
        assert_eq!(on, [("Fast".to_owned(), true)], "what was switched stays picked");
        let said = root.read_with(cx, |root, _| {
            let detail = root.detail_ref().expect("the session is open");
            detail.notice.as_ref().map(ToString::to_string)
        });
        assert_eq!(said.as_deref(), Some(WHY));
        send(&root, cx, "続けて");
        assert_eq!(switched(next()), json!({"fast": true}));
    }

    // 完了の条件 8: why is still read as that message is delivered and the agent works on it, both of which come at once
    // after the answer. It goes with the next message.
    #[test]
    fn why_it_was_not_switched_stays_until_the_next_message() {
        const WHY: &str = "コマンドはゴールにできないため、そのまま送りました。";
        let said = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| {
                let detail = root.detail_ref().expect("the session is open");
                detail.notice.as_ref().map(ToString::to_string)
            })
        };
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, all("codex", json!({})));
        let next = hub(&root, cx, &["session.input"]);
        press(&root, cx, "goal-row");
        send(&root, cx, "始めて");
        let result = json!({"ok": true, "warning": WHY, "unapplied": ["goal"]});
        answered(&root, cx, &next(), result);
        root.update(cx, |root, cx| {
            let entry = json!({
                "uuid": "u1", "ts": "2100-01-01T00:00:00Z", "role": "user",
                "blocks": [{"type": "text", "text": "始めて"}]
            });
            let mut transcript = root.detail_mut().expect("the session is open").transcript_mut();
            transcript
                .entries
                .push(serde_json::from_value(entry).expect("an entry"));
            drop(transcript);
            root.settle_open_pending(cx);
            assert!(root.pending_inputs.is_empty(), "it is delivered");
        });
        assert_eq!(said(&root, cx).as_deref(), Some(WHY));
        for status in ["idle", "busy", "idle"] {
            told(&root, cx, all("codex", json!({"status": status})));
            root.update(cx, |root, cx| root.sync_pending_for_machines(cx));
            assert_eq!(said(&root, cx).as_deref(), Some(WHY), "{status}");
        }
        send(&root, cx, "続けて");
        assert_eq!(said(&root, cx), None);
    }

    // 完了の条件 9
    #[test]
    fn the_keys_come_to_each_row_and_switch_it() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, all("claude", json!({})));
        assert!(bounds(&root, cx, "pick-tools").is_some());
        cx.update(|window, cx| {
            let tools = root.read(cx).composer.read(cx).toolbar_focus.tools.clone();
            window.focus(&tools, cx);
        });
        cx.run_until_parked();
        cx.simulate_keystrokes("enter down down space");
        assert!(is_on(&root, cx, "Plan"));
        cx.simulate_keystrokes("down enter");
        assert!(is_on(&root, cx, "ゴール"));
        // Past the line, to the last row.
        cx.simulate_keystrokes("down space");
        assert!(is_on(&root, cx, "オーケストレーション"));
        assert!(bounds(&root, cx, "tools-picker").is_some(), "the menu stays open");
        cx.simulate_keystrokes("space home end up up enter");
        let on: Vec<_> = tools(&root, cx).into_iter().filter(|(_, on)| *on).collect();
        assert_eq!(on, [("ゴール".to_owned(), true)]);
        // By the start of its name.
        cx.simulate_keystrokes("home p enter escape");
        assert!(is_on(&root, cx, "Plan"));
        assert!(bounds(&root, cx, "tools-picker").is_none());
    }

    // 完了の条件 12: the menu is whole in a window as narrow as a phone, and Plan is seen on the button among the many
    // that are on.
    #[test]
    fn a_narrow_window_has_the_whole_menu_and_shows_that_plan_is_on() {
        const WIDTH: f32 = 402.;
        let on = json!({"ultracode": true, "fast": true, "plan": true, "orchestration": true});
        for (agent, last) in [
            ("claude", "orchestration-row"),
            ("codex", "orchestration-row"),
            ("antigravity", "orchestration-row"),
            ("qwen", "goal-row"),
        ] {
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, all(agent, on.clone()));
            cx.simulate_resize(size(px(WIDTH), px(700.)));
            cx.run_until_parked();
            click(&root, cx, "pick-tools");
            let menu = bounds(&root, cx, "tools-picker").unwrap_or_else(|| panic!("the menu of {agent} is open"));
            assert!(menu.left() >= px(0.) && menu.right() <= px(WIDTH), "{agent}: {menu:?}");
            let row = cx.debug_bounds(last).unwrap_or_else(|| panic!("{agent}: {last}"));
            assert!(
                row.left() >= menu.left() && row.right() <= menu.right(),
                "{agent}: {row:?}"
            );
            assert!(row.bottom() <= menu.bottom(), "{agent}: {row:?}");
            assert!(cx.debug_bounds("pick-tools-plan").is_some(), "{agent}");
            let seen = cx.debug_bounds("pick-tools-ultracode").is_some();
            assert!(!seen, "{agent}: one icon, and how many more are on");
        }
    }

    /// The buttons under the message, the first first, and the one that sends.
    const ROW: [&str; 4] = ["pick-model", "pick-effort", "pick-tools", "send"];

    // 完了の条件 12: whichever are on, in a window as narrow as a phone, and beside the sidebar.
    #[test]
    fn the_button_of_the_tools_stays_clear_of_the_one_that_sends() {
        let on = json!({"ultracode": true, "fast": true, "plan": true, "orchestration": true});
        for (agent, width, text) in [
            ("claude", 402., 0),
            ("codex", 402., 0),
            ("codex", 402., MAX_INPUT - 10),
            ("codex", 780., 0),
        ] {
            let what = format!("{agent}, {width}px wide, {text} written");
            let mut app = TestAppContext::single();
            let mut machine = all(agent, on.clone());
            if agent == "codex" {
                machine["agents"][agent]["models"][0]["name"] = json!("Quick, whose name is a long one");
            }
            let (root, cx) = window(&mut app, machine);
            press(&root, cx, "goal-row");
            root.update(cx, |root, cx| {
                root.message_box(cx)
                    .update(cx, |input, cx| input.set_text(&"a".repeat(text), cx));
            });
            cx.simulate_resize(size(px(width), px(700.)));
            cx.run_until_parked();
            let drawn = ROW.map(|name| bounds(&root, cx, name).unwrap_or_else(|| panic!("{what}: {name}")));
            for pair in drawn.windows(2) {
                assert!(pair[0].right() <= pair[1].left(), "{what}: {drawn:?}");
            }
            assert!(drawn[0].size.width >= px(80.), "{what}: something of the name is left");
        }
    }

    // 完了の条件 12: where there is room, no name is cut for the tools, and no button is elsewhere than without them.
    #[test]
    fn the_buttons_are_where_they_were_while_there_is_room() {
        let before = ["model", "effort", "ultracode", "fast", "files"];
        for width in [402., 780., 1200.] {
            let laid = |machine: Value| {
                let mut app = TestAppContext::single();
                let (root, cx) = window(&mut app, machine);
                cx.simulate_resize(size(px(width), px(700.)));
                cx.run_until_parked();
                ROW.map(|name| bounds(&root, cx, name).unwrap_or_else(|| panic!("{width}: {name}")))
            };
            let was = laid(machine(&before, "claude", CLAUDE, &json!({})));
            let is = laid(all("claude", json!({})));
            for (was, is) in was.iter().zip(&is) {
                let moved = [
                    was.left() - is.left(),
                    was.right() - is.right(),
                    was.top() - is.top(),
                    was.bottom() - is.bottom(),
                ];
                assert!(moved.iter().all(|by| by.abs() <= px(1.)), "{width}: {was:?}, {is:?}");
            }
        }
    }

    /// `machine`, whose `agent` takes 「回答を簡略化」 too (4rtofl/Gasho.GPUI#786).
    fn that_simplifies(mut machine: Value, agent: &str) -> Value {
        let operations = machine["agents"][agent]["operations"].as_array_mut();
        operations.expect("the operations").push(json!("simplify"));
        machine
    }

    /// A row of the menu of the tools, by its selector, and its name.
    type Row = (&'static str, &'static str);

    /// The rows of the menu of the tools, in its order.
    static EVERY: [Row; 6] = [
        ("ultracode-row", "Ultracode"),
        ("fast-row", "Fast"),
        ("plan-row", "Plan"),
        ("goal-row", "ゴール"),
        ("simplify-row", "回答を簡略化"),
        ("orchestration-row", "オーケストレーション"),
    ];

    /// Opens the menu of the tools, which has the rows `has` of [`EVERY`] alone, one under the other, and the line over
    /// the row `under` alone: none without it.
    fn has_the_line_over(
        root: &Entity<Root>,
        cx: &mut VisualTestContext,
        has: &[Row],
        under: Option<&str>,
        what: &str,
    ) {
        let said: Vec<_> = has.iter().map(|(_, name)| *name).collect();
        assert_eq!(names(root, cx), said, "{what}");
        assert_eq!(title(root, cx), said.join("・"), "{what}");
        click(root, cx, "pick-tools");
        assert!(bounds(root, cx, "tools-picker").is_some(), "the menu of {what} is open");
        let rows: Vec<_> = (has.iter())
            .map(|(row, _)| cx.debug_bounds(row).unwrap_or_else(|| panic!("{what}: {row}")))
            .collect();
        let line = cx.debug_bounds("tools-line");
        assert_eq!(line.is_some(), under.is_some(), "{what}");
        for (at, pair) in rows.windows(2).enumerate() {
            if Some(has[at + 1].0) == under {
                let line = line.unwrap_or_else(|| panic!("the line of {what}"));
                assert!(
                    pair[0].bottom() < line.top() && line.bottom() < pair[1].top(),
                    "{what}: {line:?} between {pair:?}"
                );
            } else {
                // No room for a line.
                let between = pair[1].top() - pair[0].bottom();
                assert!(between.abs() < px(6.), "{what}: {pair:?}");
            }
        }
    }

    // 4rtofl/Gasho.GPUI#1226's 1: the goal says its name alone, as the others.
    #[test]
    fn every_row_of_the_menu_is_as_high_as_the_others() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, that_simplifies(all("claude", json!({})), "claude"));
        click(&root, cx, "pick-tools");
        assert!(bounds(&root, cx, "tools-picker").is_some());
        let heights = EVERY.map(|(row, _)| cx.debug_bounds(row).unwrap_or_else(|| panic!("{row}")).size.height);
        assert!(
            heights.iter().all(|height| (*height - heights[0]).abs() < px(0.5)),
            "{heights:?}"
        );
    }

    // 4rtofl/Gasho.GPUI#1226's 2 and 3: the agents' own tools are over the line, and Gasho's under it, in Qwen Code
    // 「回答を簡略化」 alone.
    #[test]
    fn the_line_is_between_the_tools_of_the_agents_and_those_of_gasho() {
        for (agent, has) in [
            ("claude", &EVERY[..]),
            ("codex", &EVERY[1..]),
            ("antigravity", &EVERY[2..]),
            ("qwen", &EVERY[2..5]),
        ] {
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, that_simplifies(all(agent, json!({})), agent));
            has_the_line_over(&root, cx, has, Some("simplify-row"), agent);
        }
    }

    // 4rtofl/Gasho.GPUI#1226's 4: an agent that does not take 「回答を簡略化」.
    #[test]
    fn the_line_is_over_the_orchestration_without_simplify() {
        let has = [EVERY[0], EVERY[1], EVERY[2], EVERY[3], EVERY[5]];
        for (agent, has) in [("claude", &has[..]), ("codex", &has[1..]), ("antigravity", &has[2..])] {
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, all(agent, json!({})));
            has_the_line_over(&root, cx, has, Some("orchestration-row"), agent);
        }
    }

    // 4rtofl/Gasho.GPUI#1226's 5: a line with nothing on one of its sides is not drawn.
    #[test]
    fn there_is_no_line_with_the_tools_of_the_agents_or_of_gasho_alone() {
        let cases: [(&[&str], &[Row]); 4] = [
            (&["model", "plan", "goal"], &EVERY[2..4]),
            (&["model", "simplify"], &EVERY[4..5]),
            (&["model", "orchestration"], &EVERY[5..]),
            (&["model", "simplify", "orchestration"], &EVERY[4..]),
        ];
        for (operations, has) in cases {
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, machine(FEATURES, "antigravity", operations, &json!({})));
            has_the_line_over(&root, cx, has, None, &operations.join("・"));
        }
    }

    // 4rtofl/Gasho.GPUI#1226's 6: down over the line to the last row, and up over it to the first.
    #[test]
    fn the_keys_come_to_every_row_over_and_under_the_line() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, that_simplifies(all("claude", json!({})), "claude"));
        assert!(bounds(&root, cx, "pick-tools").is_some());
        cx.update(|window, cx| {
            let tools = root.read(cx).composer.read(cx).toolbar_focus.tools.clone();
            window.focus(&tools, cx);
        });
        cx.run_until_parked();
        let switched = |cx: &mut VisualTestContext| -> Vec<bool> {
            assert!(bounds(&root, cx, "tools-picker").is_some(), "the menu stays open");
            tools(&root, cx).into_iter().map(|(_, on)| on).collect()
        };
        cx.simulate_keystrokes("enter");
        for (at, (_, name)) in EVERY.iter().enumerate() {
            cx.simulate_keystrokes(if at == 0 { "space" } else { "down space" });
            let on: Vec<_> = (0..EVERY.len()).map(|row| row <= at).collect();
            assert_eq!(switched(cx), on, "down to {name}");
        }
        for (at, (_, name)) in EVERY.iter().enumerate().rev() {
            cx.simulate_keystrokes(if at + 1 == EVERY.len() { "enter" } else { "up enter" });
            let on: Vec<_> = (0..EVERY.len()).map(|row| row < at).collect();
            assert_eq!(switched(cx), on, "up to {name}");
        }
    }

    // 4rtofl/Gasho.GPUI#786's 1 and 3: with every tool on, in a window as narrow as a phone.
    #[test]
    fn every_tool_with_simplify_fits_a_narrow_window() {
        const WIDTH: f32 = 402.;
        let on = json!({"ultracode": true, "fast": true, "plan": true, "simplify": true, "orchestration": true});
        for agent in ["claude", "codex"] {
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, that_simplifies(all(agent, on.clone()), agent));
            press(&root, cx, "goal-row");
            cx.simulate_resize(size(px(WIDTH), px(700.)));
            cx.run_until_parked();
            assert!(tools(&root, cx).iter().all(|(_, on)| *on), "{agent}");
            let drawn = ROW.map(|name| bounds(&root, cx, name).unwrap_or_else(|| panic!("{agent}: {name}")));
            for pair in drawn.windows(2) {
                assert!(pair[0].right() <= pair[1].left(), "{agent}: {drawn:?}");
            }
            assert!(
                cx.debug_bounds("pick-tools-plan").is_some(),
                "{agent}: Plan is always seen"
            );
            assert!(
                cx.debug_bounds("pick-tools-simplify").is_none(),
                "{agent}: one icon alone"
            );
            click(&root, cx, "pick-tools");
            let menu = bounds(&root, cx, "tools-picker").unwrap_or_else(|| panic!("the menu of {agent} is open"));
            assert!(menu.left() >= px(0.) && menu.right() <= px(WIDTH), "{agent}: {menu:?}");
            assert!(menu.top() >= px(0.), "{agent}: {menu:?}");
            for row in ["simplify-row", "orchestration-row"] {
                let row = cx.debug_bounds(row).unwrap_or_else(|| panic!("{agent}: {row}"));
                assert!(
                    row.left() >= menu.left() && row.right() <= menu.right() && row.bottom() <= menu.bottom(),
                    "{agent}: {row:?} in {menu:?}"
                );
            }
        }
    }

    // 4rtofl/Gasho.GPUI#786's 3: its icon takes the room of another also where the agent has none of the tools of every
    // agent.
    #[test]
    fn the_button_stays_clear_of_the_one_that_sends_with_simplify_and_none_of_the_others() {
        let mut app = TestAppContext::single();
        let on = json!({"fast": true, "simplify": true});
        let mut machine = machine(
            FEATURES,
            "codex",
            &["model", "effort", "fast", "files", "simplify"],
            &on,
        );
        machine["agents"]["codex"]["models"][0]["name"] = json!("Quick, whose name is a long one");
        let (root, cx) = window(&mut app, machine);
        assert_eq!(names(&root, cx), ["Fast", "回答を簡略化"]);
        cx.simulate_resize(size(px(402.), px(700.)));
        cx.run_until_parked();
        let drawn = ROW.map(|name| bounds(&root, cx, name).unwrap_or_else(|| panic!("{name}")));
        for pair in drawn.windows(2) {
            assert!(pair[0].right() <= pair[1].left(), "{drawn:?}");
        }
        assert!(cx.debug_bounds("pick-tools-simplify").is_some());
    }

    // 完了の条件 10
    #[test]
    fn a_working_server_or_an_agent_without_them_leaves_the_box_as_it_was() {
        let before = ["model", "effort", "ultracode", "fast", "files"];
        let own = ["model", "effort", "files"];
        let cases = [
            // An older gasho-daemon, or one behind an older gasho-hub, which does not tell of what it does not know.
            ("claude", machine(&before, "claude", CLAUDE, &json!({}))),
            ("claude", machine(&before, "claude", &before, &json!({}))),
            ("claude", machine(FEATURES, "claude", &before, &json!({}))),
            ("codex", machine(&before, "codex", &own, &json!({}))),
            ("codex", machine(FEATURES, "codex", &own, &json!({}))),
            (
                "antigravity",
                machine(&["model"], "antigravity", ANTIGRAVITY, &json!({})),
            ),
            ("qwen", machine(&before, "qwen", QWEN, &json!({}))),
        ];
        for (at, (agent, machine)) in cases.into_iter().enumerate() {
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, all(agent, json!({})));
            let next = hub(&root, cx, &["session.input"]);
            for row in ["plan-row", "goal-row"] {
                press(&root, cx, row);
            }
            // Gone back to: what was picked is not sent either.
            told(&root, cx, machine);
            if agent == "claude" {
                assert_eq!(title(&root, cx), "Ultracode と Fast", "{at}");
                assert_eq!(names(&root, cx), ["Ultracode", "Fast"], "{at}");
            } else {
                assert!(bounds(&root, cx, "pick-model").is_some(), "{at}: {agent}");
                assert!(cx.debug_bounds("pick-tools").is_none(), "{at}: {agent}");
            }
            send(&root, cx, "hi");
            assert_eq!(switched(next()), json!({}), "{at}: {agent}");
        }
    }
}
