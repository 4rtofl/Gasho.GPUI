// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「回答を簡略化」 in the window (4rtofl/Gasho.GPUI#786): each test names the condition of the issue it is for
//! (完了の条件).

use std::time::Duration;

use gasho_gpui::state::{CommandResult, SessionInfo};
use gpui::{Bounds, Entity, Modifiers, Pixels, TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};

use crate::ui::parts::window_for_test;
use crate::ui::tab_stops::session_tests::hub;
use crate::ui::tests::root_for_test;
use crate::ui::{Root, Screen};

/// A window on the session s1 of m1, whose `agents` are gasho-daemon's, with its `sessions`.
fn window(app: &mut TestAppContext, agents: Value, sessions: Value) -> (Entity<Root>, &mut VisualTestContext) {
    let machine = json!({
        "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.140.0",
        "features": ["model", "effort", "ultracode", "fast", "files", "simplify"],
        "models": [{"id": "default", "name": "Opus 5.5"}, {"id": "opus", "name": "Opus 5.5"}],
        "agents": agents, "sessions": sessions
    });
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

/// Claude Code of a gasho-daemon that tells it to simplify its replies.
fn claude() -> Value {
    json!({"claude": {"status": "available", "canLaunch": true,
        "operations": ["model", "effort", "ultracode", "fast", "files", "simplify"]}})
}

/// The session `id` of Claude Code, which simplifies its replies where it is `on`: gasho-daemon has no field otherwise.
fn session(id: &str, on: bool) -> Value {
    let mut session = json!({"sessionId": id, "cwd": "/repo", "managed": true, "status": "idle",
        "model": "Opus 5.5", "effort": "high"});
    if on {
        session["simplify"] = json!(true);
    }
    session
}

/// Where `selector` is drawn, once what moves has come to rest.
fn bounds(root: &Entity<Root>, selector: &'static str, cx: &mut VisualTestContext) -> Option<Bounds<Pixels>> {
    cx.executor().advance_clock(Duration::from_secs(1));
    root.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    cx.debug_bounds(selector)
}

fn click(root: &Entity<Root>, selector: &'static str, cx: &mut VisualTestContext) {
    let at = bounds(root, selector, cx).unwrap_or_else(|| panic!("{selector} is not drawn"));
    cx.simulate_click(at.center(), Modifiers::none());
    cx.run_until_parked();
}

/// Presses the switch in the menu of the tools, opened where it is not.
fn switch(root: &Entity<Root>, cx: &mut VisualTestContext) {
    if bounds(root, "tools-picker", cx).is_none() {
        click(root, "pick-tools", cx);
    }
    click(root, "simplify-row", cx);
}

/// What is picked for the next message.
fn picked(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<bool> {
    root.read_with(cx, |root, _| {
        root.detail_ref().expect("the session is open").picks.simplify
    })
}

/// What the button of the tools says by the pointer, which is its name for assistive technology too.
fn title(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
    root.read_with(cx, |root, _| {
        let tools = root.box_pickers().and_then(|pickers| pickers.tools);
        tools.expect("the button of the tools").title().into_owned()
    })
}

fn send(root: &Entity<Root>, text: &str, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        root.message_box(cx).update(cx, |input, cx| input.set_text(text, cx));
        root.send_input(cx);
    });
}

/// gasho-daemon tells that s1 simplifies its replies, or no longer does.
fn told(root: &Entity<Root>, on: bool, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        let mut machine = live.machines.list[0].clone();
        machine.sessions[0].simplify = on;
        live.machines.list = vec![machine].into();
        root.settle_picks(cx);
        cx.notify();
    });
}

// 完了の条件 1
#[test]
fn the_menu_of_the_tools_has_the_row_under_the_line_under_ultracode_and_fast() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, claude(), json!([session("s1", false)]));
    assert_eq!(title(&root, cx), "Ultracode・Fast・回答を簡略化");
    click(&root, "pick-tools", cx);
    let menu = bounds(&root, "tools-picker", cx).expect("the menu is open");
    let ultracode = cx.debug_bounds("ultracode-row").expect("Ultracode is in the menu");
    let fast = cx.debug_bounds("fast-row").expect("Fast is in the menu");
    let simplify = cx
        .debug_bounds("simplify-row")
        .expect("「回答を簡略化」 is in the menu");
    let line = cx.debug_bounds("tools-line").expect("the line is in the menu");
    assert!(ultracode.bottom() <= fast.top() && fast.bottom() <= line.top() && line.bottom() <= simplify.top());
    assert!(simplify.bottom() <= menu.bottom() && simplify.right() <= menu.right());
    // Its switch keeps the menu open, as theirs.
    click(&root, "simplify-row", cx);
    assert_eq!(picked(&root, cx), Some(true));
    assert!(bounds(&root, "tools-picker", cx).is_some());
}

// 完了の条件 1: by the keys, as Ultracode and Fast.
#[test]
fn the_keys_come_to_the_row_and_switch_it() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, claude(), json!([session("s1", false)]));
    bounds(&root, "pick-tools", cx).expect("the button of the tools is drawn");
    cx.update(|window, cx| {
        let tools = root.read(cx).composer.read(cx).toolbar_focus.tools.clone();
        window.focus(&tools, cx);
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("enter end space");
    assert_eq!(picked(&root, cx), Some(true));
    assert!(bounds(&root, "tools-picker", cx).is_some());
    cx.simulate_keystrokes("enter");
    assert_eq!(picked(&root, cx), Some(false));
}

// 完了の条件 2: as Ultracode and Fast, it is sent with the message where it differs from what the session has, which
// goes on with it until it is told otherwise.
#[test]
fn on_and_off_are_sent_with_the_message_that_changes_it() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, claude(), json!([session("s1", false)]));
    let next = hub(&root, cx, &["session.input"]);
    send(&root, "そのまま", cx);
    assert_eq!(next().get("simplify"), None, "never switched");

    switch(&root, cx);
    send(&root, "短く", cx);
    let sent = next();
    assert_eq!((&sent["text"], &sent["simplify"]), (&json!("短く"), &json!(true)));

    told(&root, true, cx);
    send(&root, "続けて", cx);
    assert_eq!(next().get("simplify"), None, "the session has it already");

    switch(&root, cx);
    send(&root, "詳しく", cx);
    let sent = next();
    assert_eq!((&sent["text"], &sent["simplify"]), (&json!("詳しく"), &json!(false)));
    // Nothing else is switched with it.
    for other in ["model", "effort", "ultracode", "fast"] {
        assert_eq!(sent.get(other), None, "{other}");
    }
}

// What a card or 「再送」 sends has the session go on as it is, whatever is picked for the next message.
#[test]
fn a_message_sent_from_a_card_does_not_switch_it() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, claude(), json!([session("s1", false)]));
    let next = hub(&root, cx, &["session.input"]);
    switch(&root, cx);
    root.update(cx, |root, cx| root.regenerate("a1", "B にしてください。".into(), cx));
    let sent = next();
    assert_eq!(sent["text"], json!("B にしてください。"));
    assert_eq!(sent.get("simplify"), None);
}

// 完了の条件 3
#[test]
fn the_button_has_the_mark_and_says_so_while_it_is_on() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, claude(), json!([session("s1", false)]));
    assert!(bounds(&root, "pick-tools", cx).is_some());
    assert!(cx.debug_bounds("pick-tools-simplify").is_none());
    // Picked for the next message.
    switch(&root, cx);
    let mark = bounds(&root, "pick-tools-simplify", cx).expect("the mark is on the button");
    let button = cx.debug_bounds("pick-tools").expect("the button of the tools is drawn");
    assert!(button.contains(&mark.center()), "{mark:?} on {button:?}");
    assert_eq!(title(&root, cx), "送るときに切り替えます（回答を簡略化：オン）");
    // The session has it.
    told(&root, true, cx);
    assert!(bounds(&root, "pick-tools-simplify", cx).is_some());
    assert_eq!(title(&root, cx), "Ultracode・Fast・回答を簡略化（オン）");
    // Turned off for the next message.
    switch(&root, cx);
    assert!(bounds(&root, "pick-tools-simplify", cx).is_none());
    assert_eq!(title(&root, cx), "送るときに切り替えます");
}

// 完了の条件 4
#[test]
fn each_session_shows_its_own() {
    let mut app = TestAppContext::single();
    let sessions = json!([session("s1", false), session("s2", true), session("s3", false)]);
    let (root, cx) = window(&mut app, claude(), sessions);
    let shows = |id: &str, cx: &mut VisualTestContext| {
        root.update(cx, |root, cx| root.open_session("m1", id, cx));
        assert!(bounds(&root, "pick-tools", cx).is_some(), "{id}");
        cx.debug_bounds("pick-tools-simplify").is_some()
    };
    switch(&root, cx);
    assert!(shows("s2", cx), "the session has it");
    assert!(!shows("s3", cx));
    // What was picked and not sent yet stays with its session.
    assert!(shows("s1", cx));
    // A new session begins without it.
    assert!(!SessionInfo::default().simplify);
}

// 完了の条件 5
#[test]
fn a_session_that_does_not_take_it_has_no_row() {
    let without = json!({"claude": {"status": "available", "canLaunch": true,
        "operations": ["model", "effort", "ultracode", "fast", "files"]}});
    // A gasho-daemon that does not tell what its agents do takes none of it.
    for agents in [without, json!({})] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, agents, json!([session("s1", false)]));
        assert_eq!(title(&root, cx), "Ultracode と Fast");
        click(&root, "pick-tools", cx);
        assert!(bounds(&root, "fast-row", cx).is_some());
        assert!(cx.debug_bounds("simplify-row").is_none());
        // Nor is it sent, were it picked before gasho-daemon went back to an older version.
        let next = hub(&root, cx, &["session.input"]);
        root.update(cx, |root, _| {
            root.detail_mut().expect("the session is open").picks.simplify = Some(true);
        });
        send(&root, "短く", cx);
        assert_eq!(next().get("simplify"), None);
    }
}

// 完了の条件 1・5: it goes by what each agent does, so that an agent without the other tools has the button for it
// alone, also where the list of its models did not come through.
#[test]
fn an_agent_with_no_other_tool_has_the_button_where_it_takes_it() {
    let codex = |operations: Value, models: Value| json!({"codex": {"status": "available", "canLaunch": true, "operations": operations, "models": models}});
    let models = json!([{"id": "a", "name": "A", "efforts": ["low"]}]);
    let s1 = json!([{"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle", "agent": "codex",
        "model": "a", "agentEffort": "low"}]);
    for models in [models.clone(), json!([])] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(
            &mut app,
            codex(json!(["model", "effort", "simplify"]), models),
            s1.clone(),
        );
        assert_eq!(title(&root, cx), "回答を簡略化");
        let next = hub(&root, cx, &["session.input"]);
        click(&root, "pick-tools", cx);
        assert!(bounds(&root, "tools-picker", cx).is_some());
        assert!(cx.debug_bounds("ultracode-row").is_none() && cx.debug_bounds("fast-row").is_none());
        click(&root, "simplify-row", cx);
        send(&root, "短く", cx);
        assert_eq!(next()["simplify"], json!(true));
    }
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, codex(json!(["model", "effort"]), models), s1);
    assert!(bounds(&root, "pick-model", cx).is_some());
    assert!(cx.debug_bounds("pick-tools").is_none());
}

// A Claude Code an older gasho-daemon started cannot be told yet: gasho-daemon says so as it takes the message, where
// the other warnings of a message are said.
#[test]
fn that_the_agent_cannot_be_told_yet_is_said_over_the_box() {
    const WARNING: &str = "「回答を簡略化」をまだ Claude に伝えられません。";
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, claude(), json!([session("s1", false)]));
    let next = hub(&root, cx, &["session.input"]);
    switch(&root, cx);
    send(&root, "短く", cx);
    let sent = next();
    let result: CommandResult = serde_json::from_value(json!({"ok": true, "warning": WARNING})).expect("a result");
    root.update(cx, |root, cx| {
        let request = sent["requestId"].as_str().expect("the request's id");
        root.handle_input_result(request, &result, cx);
        let detail = root.detail_ref().expect("the session is open");
        assert_eq!(detail.notice.as_ref().map(|n| n.to_string()).as_deref(), Some(WARNING));
        assert_eq!(detail.error, None);
    });
}
