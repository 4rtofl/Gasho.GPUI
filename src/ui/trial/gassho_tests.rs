// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 完了の条件 4 of 4rtofl/Gasho.GPUI#1279, by each build: Gasho Canary tells the agents that take it whether 合掌モード is
//! on, with each message and each session started, and Gasho tells none and shows nothing of it.

use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};

use super::super::parts::window_for_test;
use super::super::tab_stops::session_tests::hub;
use super::super::tests::root_for_test;
use super::super::{Root, Screen};

const CANARY: bool = cfg!(feature = "canary");

/// A window on the session s1 of Claude Code, on a working server whose gasho-daemon and whose Claude Code can do
/// `features` and `operations`.
fn window<'a>(
    app: &'a mut TestAppContext,
    features: &[&str],
    operations: Option<&[&str]>,
) -> (Entity<Root>, &'a mut VisualTestContext) {
    let machine = json!({
        "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.150.0", "canLaunch": true,
        "features": features,
        "agents": {"claude": {"status": "available", "canLaunch": true, "operations": operations}},
        "sessions": [{"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"}]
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

/// The mode is `on`, in Gasho Canary.
fn switch(root: &Entity<Root>, on: bool, cx: &mut VisualTestContext) {
    #[cfg(feature = "canary")]
    root.update(cx, |root, cx| root.set_gassho_mode(on, cx));
    #[cfg(not(feature = "canary"))]
    let _ = (root, on, cx);
}

fn send(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        root.message_box(cx)
            .update(cx, |input, cx| input.set_text("進めて", cx));
        root.send_input(cx);
    });
}

const TAKES: &[&str] = &["model", "files", "gasshoMode"];
const OLDER: &[&str] = &["model", "files"];

#[gpui::test]
fn c4_a_message_tells_whether_the_mode_is_on_in_gasho_canary_alone(app: &mut TestAppContext) {
    let (root, cx) = window(app, TAKES, Some(TAKES));
    let next = hub(&root, cx, &["session.input"]);
    send(&root, cx);
    let told = |on: bool| CANARY.then_some(Value::Bool(on));
    assert_eq!(next().get("gasshoMode").cloned(), told(false));
    for on in [true, false] {
        switch(&root, on, cx);
        send(&root, cx);
        assert_eq!(next().get("gasshoMode").cloned(), told(on), "{on}");
    }
}

#[gpui::test]
fn c4_a_session_started_tells_whether_the_mode_is_on_in_gasho_canary_alone(app: &mut TestAppContext) {
    let (root, cx) = window(app, TAKES, Some(TAKES));
    let next = hub(&root, cx, &["session.launch"]);
    switch(&root, true, cx);
    root.update(cx, |root, cx| root.launch_in_worktree(cx));
    assert_eq!(next().get("gasshoMode").cloned(), CANARY.then_some(Value::Bool(true)));
}

#[gpui::test]
fn c4_an_older_gasho_daemon_is_told_nothing_of_the_mode(app: &mut TestAppContext) {
    let (root, cx) = window(app, OLDER, Some(OLDER));
    let next = hub(&root, cx, &["session.input", "session.launch"]);
    switch(&root, true, cx);
    send(&root, cx);
    assert_eq!(next().get("gasshoMode"), None);
    root.update(cx, |root, cx| root.launch_in_worktree(cx));
    let launch = next();
    assert_eq!(
        (&launch["type"], launch.get("gasshoMode")),
        (&json!("session.launch"), None)
    );
}

#[gpui::test]
fn c4_an_agent_that_does_not_take_the_mode_is_told_nothing_of_it(app: &mut TestAppContext) {
    let (root, cx) = window(app, TAKES, Some(OLDER));
    let next = hub(&root, cx, &["session.input"]);
    switch(&root, true, cx);
    send(&root, cx);
    assert_eq!(next().get("gasshoMode"), None);
}

/// Gasho's 端末 has no 🙏 to press, nor a button of the mode, though Gasho Canary left it on in the settings.
#[cfg(not(feature = "canary"))]
#[gpui::test]
fn c4_gasho_shows_nothing_of_the_mode(app: &mut TestAppContext) {
    let (root, cx) = window(app, TAKES, Some(TAKES));
    for route in [super::super::Route::Devices, super::super::Route::Settings] {
        root.update(cx, |root, cx| root.go(route.clone(), cx));
        cx.run_until_parked();
        for id in ["machines-app-logo", "machines-gassho-off", "gassho"] {
            assert!(cx.debug_bounds(id).is_none(), "{id}");
        }
    }
}
