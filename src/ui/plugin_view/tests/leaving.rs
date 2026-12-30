// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Going elsewhere from the view of a plugin's settings, which is in its detail, over the screen (4rtofl/Gasho.GPUI#852):
//! the detail closes for what opened under it.

use gasho_gpui::plugin::PluginAt;

use super::super::super::SidePanel;
use super::super::super::dialogs::Dialog;
use super::super::part_tests::part;
use super::heads::{bounds, kit, pressing};
use super::pages::{render, view_of, with};
use super::panels::{on_session, on_tab, panel, route};
use super::*;

/// The window with the detail of the plugin kit, opened from the session s1 by the plugins' screen; and the session s2 in
/// a worktree besides.
fn in_settings(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext, impl Fn() -> Option<Value> + use<>) {
    let mut kit = kit(
        json!({"settings": [{"id": "settings"}], "sessionPanel": [{"id": "side"}],
        "worktreeView": [{"id": "board"}]}),
    );
    kit["hub"] = json!({"state": "running"});
    kit["manifest"]["wasm"]["hub"] = json!("hub.wasm");
    let (root, cx, sent) = with(app, json!([kit]));
    root.update(cx, |root, cx| {
        let live = root.live_mut().unwrap();
        live.machines.list[0].sessions.push(
            serde_json::from_value(
                json!({"sessionId": "s2", "cwd": "/app-wt", "status": "idle", "managed": true,
                "worktree": {"path": "/app-wt", "repo": "/app", "branch": "fix/login"}}),
            )
            .unwrap(),
        );
        root.go(Route::Plugins, cx);
        root.open_dialog(Dialog::PluginDetail("kit".into()), cx);
    });
    redraw(&root, cx);
    (root, cx, sent)
}

/// The view of the settings, which shows `node` under `header`.
fn showing(
    root: &Entity<Root>,
    sent: &impl Fn() -> Option<Value>,
    header: &Value,
    node: Value,
    cx: &mut VisualTestContext,
) -> Entity<PluginView> {
    let wire = render(sent);
    assert_eq!(wire["view"]["slot"], "settings");
    let mut tree = json!({"nodes": [node], "fill": false});
    if !header.is_null() {
        tree["header"] = header.clone();
    }
    draws(root, &wire, tree, cx);
    redraw(root, cx);
    redraw(root, cx);
    view_of(root, &wire, cx)
}

fn opens(target: &Value) -> Value {
    pressing("開く", "go", json!({"tag": "open", "val": target}))
}

fn in_detail(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    root.update(
        cx,
        |root, cx| matches!(root.live_mut().unwrap().dialog(cx), Some(Dialog::PluginDetail(id)) if id == "kit"),
    )
}

fn at(id: &str) -> PluginAt {
    PluginAt {
        plugin: "kit".into(),
        id: id.into(),
        params: [].into(),
    }
}

fn session_of(id: &str) -> Value {
    json!({"tag": "session", "val": {"machine": "m1", "sessionId": id}})
}

fn side_of(session: &str, panel: &str) -> Value {
    json!({"tag": "session-panel", "val": {"session": {"machine": "m1", "sessionId": session}, "panel": panel,
        "params": []}})
}

fn screen_of(view: &str) -> Value {
    json!({"tag": "worktree-view", "val": {"worktree": {"machine": "m1", "path": "/app-wt"}, "view": view,
        "params": []}})
}

/// 4rtofl/Gasho.GPUI#852 (7): what a press in the settings leads to shows, the detail closed.
#[test]
fn what_a_press_in_the_settings_leads_to_shows_with_the_detail_closed() {
    for (target, to, beside) in [
        (session_of("s2"), on_session("m1", "s2"), SidePanel::None),
        (
            side_of("s2", "side"),
            on_session("m1", "s2"),
            SidePanel::Plugin(at("side")),
        ),
        (
            screen_of("board"),
            on_tab("m1", "/app-wt", at("board")),
            SidePanel::None,
        ),
    ] {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = in_settings(&mut app);
        let view = showing(&root, &sent, &Value::Null, opens(&target), cx);
        let button = control(&view, "button", "go", cx);
        click(&root, button, cx);
        assert_eq!(route(&root, cx), to, "{target}");
        assert_eq!(panel(&root, cx), beside, "{target}");
        assert!(!in_detail(&root, cx), "{target}");
    }
}

/// 4rtofl/Gasho.GPUI#852 (7): so does what the way back of the settings' header leads to, whether it is what was open
/// just before or not.
#[test]
fn the_way_back_in_the_settings_closes_the_detail() {
    for id in ["s1", "s2"] {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = in_settings(&mut app);
        let header = json!({"title": "設定", "back": session_of(id), "actions": []});
        showing(&root, &sent, &header, opens(&screen_of("board")), cx);
        let back = bounds("plugin-head-back", cx).expect("the way back is drawn");
        click(&root, back, cx);
        assert_eq!(route(&root, cx), on_session("m1", id));
        assert!(!in_detail(&root, cx), "{id}");
    }
}

/// 4rtofl/Gasho.GPUI#852 (7): so does the session, or the worktree, whose row in the settings is pressed.
#[test]
fn a_row_in_the_settings_opens_what_it_is_of_with_the_detail_closed() {
    for (what, row) in [
        (
            "session",
            part("row", "session-item", json!({"machine": "m1", "sessionId": "s2"})),
        ),
        (
            "worktree",
            part("row", "worktree-item", json!({"machine": "m1", "path": "/app-wt"})),
        ),
    ] {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = in_settings(&mut app);
        let view = showing(&root, &sent, &Value::Null, row, cx);
        let row = control(&view, what, "row", cx);
        click(&root, row, cx);
        assert_eq!(route(&root, cx), on_session("m1", "s2"), "{what}");
        assert!(!in_detail(&root, cx), "{what}");
    }
}

/// 4rtofl/Gasho.GPUI#852 (7): the detail stays over the screen where that did not change: a URL is opened out of Gasho,
/// and of a view that the plugin does not have, only a line says so.
#[test]
fn the_detail_stays_where_a_press_in_the_settings_leads_nowhere_in_gasho() {
    let url = json!({"tag": "url", "val": "https://a.example/"});
    for target in [url.clone(), screen_of("none"), side_of("s2", "none")] {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = in_settings(&mut app);
        let view = showing(&root, &sent, &Value::Null, opens(&target), cx);
        let button = control(&view, "button", "go", cx);
        click(&root, button, cx);
        let opened = (target == url).then(|| "https://a.example/".to_owned());
        assert_eq!(cx.opened_url(), opened, "{target}");
        assert_eq!(route(&root, cx), Route::Plugins, "{target}");
        assert!(in_detail(&root, cx), "{target}");
    }
}

/// 4rtofl/Gasho.GPUI#852 (7): what the handler of the settings asks for is as what a press leads to.
#[test]
fn what_the_settings_ask_for_closes_the_detail_where_it_opens() {
    let session = json!({"type": "open-session", "machine": "m1", "sessionId": "s2"});
    let side = |panel: &str| json!({"type": "open-session-panel", "machine": "m1", "sessionId": "s2", "panel": panel, "params": {}});
    let screen = |view: &str| json!({"type": "open-worktree-view", "machine": "m1", "path": "/app-wt", "view": view, "params": {}});
    for (action, to) in [
        (session, on_session("m1", "s2")),
        (side("side"), on_session("m1", "s2")),
        (screen("board"), on_tab("m1", "/app-wt", at("board"))),
        (side("none"), Route::Plugins),
        (screen("none"), Route::Plugins),
    ] {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = in_settings(&mut app);
        let view = showing(&root, &sent, &Value::Null, button("する", "do"), cx);
        let pressed = control(&view, "button", "do", cx);
        click(&root, pressed, cx);
        let event = sent().expect("the button's event is sent");
        assert_eq!(event["type"], "plugin.view.event", "{event}");
        says(
            &root,
            json!({"type": "plugin.view.result", "requestId": event["requestId"], "screen": [action]}),
            cx,
        );
        redraw(&root, cx);
        assert_eq!(route(&root, cx), to, "{action}");
        assert_eq!(in_detail(&root, cx), to == Route::Plugins, "{action}");
    }
}
