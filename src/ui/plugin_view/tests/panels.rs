// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The plugins' panels beside a session, and their tabs of a worktree (4rtofl/Gasho.GPUI#842), in a window.

use gasho_gpui::plugin::PluginAt;
use gasho_gpui::plugin_tree::{SessionRef, Target};
use gasho_gpui::{config, worktree};

use super::super::super::tab_stops::session_tests::press_and_let_go;
use super::super::super::trail::Way;
use super::super::super::{CLONE_QUERY, SidePanel};
use super::super::part_tests::part;
use super::super::typing_tests::{self, of};
use super::pages::render;
use super::*;

/// The plugin `id`, with a panel that has a button, one that has none, and a tab, which its daemon part draws, which
/// stands as `daemon` on the working servers.
pub(super) fn placed(id: &str, daemon: Value) -> Value {
    let mut plugin = a_plugin(id, daemon);
    plugin["manifest"]["wasm"]["contributes"] = json!({
        "sessionPanel": [{"id": "panel", "label": format!("{id} のパネル"), "icon": "list"}, {"id": "more"}],
        "worktreeView": [{"id": "ci", "label": format!("{id} のタブ")}],
    });
    plugin
}

fn on_both() -> Value {
    json!({"m1": {"state": "running", "wasm": true}, "m2": {"state": "running", "wasm": true}})
}

/// [`window`], the sessions s1 (at work) and s2 of m1 in /repo and s3 in /other, and t1 of m2 in /repo, with `plugins`.
pub(super) fn screen(
    app: &mut TestAppContext,
    plugins: Value,
) -> (Entity<Root>, &mut VisualTestContext, impl Fn() -> Option<Value> + use<>) {
    let (root, cx, sent) = window(app);
    root.update(cx, |root, cx| {
        let live = root.live_mut().unwrap();
        let session = |id: &str, cwd: &str, status: &str, at: u32| {
            json!({"sessionId": id, "cwd": cwd, "status": status, "managed": true, "startedAt": at})
        };
        live.machines.list = serde_json::from_value(json!([
            {"id": "m1", "name": "box", "connected": true, "sessions": [
                session("s1", "/repo", "busy", 1), session("s2", "/repo", "idle", 2), session("s3", "/other", "idle", 3)]},
            {"id": "m2", "name": "desk", "connected": true, "sessions": [session("t1", "/repo", "idle", 1)]},
        ]))
        .unwrap();
        live.machines.plugins = serde_json::from_value(plugins).unwrap();
        cx.notify();
    });
    redraw(&root, cx);
    (root, cx, sent)
}

/// The mouse pressed and let go on what `selector` names.
fn click(root: &Entity<Root>, selector: &'static str, cx: &mut VisualTestContext) {
    let at = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is drawn"));
    cx.simulate_click(at.center(), Modifiers::none());
    redraw(root, cx);
}

pub(super) fn plugin_at(id: &str, params: &[(&str, &str)]) -> PluginAt {
    PluginAt {
        plugin: "p".into(),
        id: id.into(),
        params: (params.iter())
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect(),
    }
}

pub(super) fn panel(root: &Entity<Root>, cx: &mut VisualTestContext) -> SidePanel {
    root.read_with(cx, |root, _| root.panel.clone())
}

pub(super) fn route(root: &Entity<Root>, cx: &mut VisualTestContext) -> Route {
    root.update(cx, |root, _| root.live_mut().unwrap().route.clone())
}

pub(super) fn on_session(machine: &str, session_id: &str) -> Route {
    Route::Session {
        machine: machine.into(),
        session_id: session_id.into(),
    }
}

pub(super) fn on_tab(machine: &str, path: &str, view: PluginAt) -> Route {
    Route::PluginTab {
        machine: machine.into(),
        path: path.into(),
        view,
    }
}

/// The view of the panel or of the tab open: the only one.
fn shown(root: &Entity<Root>, cx: &mut VisualTestContext) -> Entity<PluginView> {
    root.update(cx, |root, _| {
        let views = &root.live_mut().unwrap().plugin_views;
        let mut all = views.all();
        let view = all.next().expect("a view is open").clone();
        assert!(all.next().is_none(), "one view");
        view
    })
}

fn focused(view: &Entity<PluginView>, cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| view.read(cx).focused(window, cx))
}

/// What the handler of the view open asks of the screen is done.
fn asks(root: &Entity<Root>, actions: &[Value], cx: &mut VisualTestContext) {
    let key = shown(root, cx).read_with(cx, |view, _| view.key.clone());
    root.update(cx, |root, cx| root.do_on_screen(&key, actions, cx));
    redraw(root, cx);
}

/// The render asked for next, closing the views left before it or after it: its working server and its `view`.
fn asked(sent: &impl Fn() -> Option<Value>) -> (Value, Value) {
    loop {
        let wire = sent().expect("a view is asked for");
        if wire["type"] == "plugin.view.render" {
            return (wire["machine"].clone(), wire["view"].clone());
        }
        assert_eq!(wire["type"], "plugin.view.close", "{wire}");
    }
}

/// 4rtofl/Gasho.GPUI#842 (1): a panel with a label has a button over the session, which opens it and closes it again.
#[test]
fn the_button_over_a_session_opens_the_plugin_s_panel_and_closes_it() {
    let (written, mut app) = written();
    let (root, cx, sent) = screen(&mut app, json!([placed("p", on_m1())]));
    assert!(cx.debug_bounds("meta-plugin-p-panel").is_some());
    assert!(!written.drew("p のパネル"), "its name is said under the pointer");
    assert!(cx.debug_bounds("meta-plugin-p-more").is_none(), "it has no label");

    click(&root, "meta-plugin-p-panel", cx);
    assert_eq!(panel(&root, cx), SidePanel::Plugin(plugin_at("panel", &[])));
    let wire = sent().unwrap();
    let view = &wire["view"];
    assert_eq!(
        (&view["slot"], &view["id"], &view["sessionId"]),
        (&json!("session-panel"), &json!("panel"), &json!("s1"))
    );
    written.clear();
    draws(&root, &wire, tree("パネルの木", &[]), cx);
    redraw(&root, cx);
    assert!(written.drew("パネルの木"));
    let dock = cx.debug_bounds("dock").expect("beside the conversation");
    let room = shown(&root, cx).read_with(cx, |view, _| view.room.get().unwrap().bounds);
    assert!(
        room.left() >= dock.left() && room.right() <= dock.right() && room.top() > dock.top(),
        "{room:?} in {dock:?}"
    );

    // Typing in the message box draws the page again, and not the panel, which stays.
    cx.update(|window, cx| root.update(cx, |root, cx| window.focus(&root.focus(INPUT, cx), cx)));
    cx.simulate_input("abc");
    cx.run_until_parked();
    assert_eq!(
        shown(&root, cx).read_with(cx, |view, _| view.room.get().map(|place| place.bounds)),
        Some(room)
    );

    click(&root, "meta-plugin-p-panel", cx);
    assert_eq!(panel(&root, cx), SidePanel::None);
    assert_eq!(sent().unwrap()["type"], "plugin.view.close");
    assert_eq!(sent(), None);
}

/// 4rtofl/Gasho.GPUI#842 (2): the panel follows to another session, whose own it is there.
#[gpui::test]
fn the_panel_is_drawn_again_for_the_session_gone_to(app: &mut TestAppContext) {
    let (root, cx, sent) = screen(app, json!([placed("p", on_m1())]));
    click(&root, "meta-plugin-p-panel", cx);
    let first = sent().unwrap();
    root.update(cx, |root, cx| root.open_session("m1", "s2", cx));
    redraw(&root, cx);
    assert_eq!(panel(&root, cx), SidePanel::Plugin(plugin_at("panel", &[])));
    let second = sent().unwrap();
    assert_eq!(second["view"]["sessionId"], "s2");
    assert_ne!(second["instance"], first["instance"]);
    let close = sent().unwrap();
    assert_eq!(
        (&close["type"], &close["instance"]),
        (&json!("plugin.view.close"), &first["instance"])
    );
    // The answer for the session before does not come to it.
    draws(&root, &first, tree("s1 の木", &[]), cx);
    assert!(shown(&root, cx).read_with(cx, |view, _| view.tree.is_none()));

    // One opened by a handler, with arguments of that session's, does not follow; nor does one to a working server
    // that does not run the plugin.
    asks(
        &root,
        &[json!({"type": "open-panel", "panel": "more", "params": {"run": "7"}})],
        cx,
    );
    root.update(cx, |root, cx| root.open_session("m1", "s1", cx));
    redraw(&root, cx);
    assert_eq!(panel(&root, cx), SidePanel::None);
    click(&root, "meta-plugin-p-panel", cx);
    root.update(cx, |root, cx| root.open_session("m2", "t1", cx));
    redraw(&root, cx);
    assert_eq!(panel(&root, cx), SidePanel::None);
}

/// 4rtofl/Gasho.GPUI#842 (3): the panel takes the width the other panels do, the whole page of a narrow window, and the
/// place of the panel open before it.
#[gpui::test]
fn the_panel_takes_the_width_given_and_the_page_of_a_narrow_window(app: &mut TestAppContext) {
    let (root, cx, sent) = screen(app, json!([placed("p", on_m1())]));
    click(&root, "meta-plugin-p-panel", cx);
    draws(
        &root,
        &sent().unwrap(),
        tree("p", &[button("1", "one"), button("2", "two")]),
        cx,
    );
    let room = |cx: &mut VisualTestContext| shown(&root, cx).read_with(cx, |view, _| view.room.get().unwrap().bounds);
    for width in [450., 600.] {
        root.update(cx, |root, cx| {
            root.panel_width = Some(width);
            cx.notify();
        });
        redraw(&root, cx);
        assert_eq!(cx.debug_bounds("dock").unwrap().size.width, px(width));
        // Its border at the left.
        assert_eq!(room(cx).size.width, px(width - 1.));
    }

    cx.simulate_resize(size(px(600.), px(800.)));
    redraw(&root, cx);
    assert!(cx.debug_bounds("top-bar-panel").is_some());
    assert_eq!(room(cx).size.width, px(600.));
    // Tab goes round what is in it, the conversation being under it.
    let view = shown(&root, cx);
    let mut gone = Vec::new();
    for _ in 0..3 {
        tab(&root, cx, false);
        gone.push(cx.update(|window, cx| view.read(cx).stops.focused_id(window).unwrap().to_string()));
    }
    assert_eq!(gone, ["button-k:one", "button-k:two", "button-k:one"]);
    // The drawer opened over it closes first.
    root.update(cx, |root, cx| {
        root.sidebar.drawer = true;
        cx.notify();
    });
    redraw(&root, cx);
    cx.simulate_keystrokes("escape");
    redraw(&root, cx);
    assert!(!root.read_with(cx, |root, _| root.sidebar.drawer));
    assert_eq!(panel(&root, cx), SidePanel::Plugin(plugin_at("panel", &[])));
    cx.simulate_keystrokes("escape");
    redraw(&root, cx);
    assert_eq!(panel(&root, cx), SidePanel::None);
    assert_eq!(sent().unwrap()["type"], "plugin.view.close");

    cx.simulate_resize(size(px(1400.), px(900.)));
    redraw(&root, cx);
    click(&root, "meta-plugin-p-panel", cx);
    assert_eq!(sent().unwrap()["type"], "plugin.view.render");
    let folder = SidePanel::Folder { path: String::new() };
    root.update(cx, |root, cx| root.open_panel(folder.clone(), cx));
    redraw(&root, cx);
    assert_eq!(panel(&root, cx), folder);
    assert_eq!(sent().unwrap()["type"], "plugin.view.close");
}

/// 4rtofl/Gasho.GPUI#842 (4): a handler opens a panel with its arguments, puts one in its place, and closes it.
#[gpui::test]
fn a_handler_opens_a_panel_with_its_arguments_replaces_it_and_closes_it(app: &mut TestAppContext) {
    let (root, cx, sent) = screen(app, json!([placed("p", on_m1())]));
    let plain = SidePanel::Plugin(plugin_at("panel", &[]));
    let run = |run: &str| SidePanel::Plugin(plugin_at("more", &[("run", run)]));
    click(&root, "meta-plugin-p-panel", cx);
    asked(&sent);
    asks(
        &root,
        &[json!({"type": "open-panel", "panel": "more", "params": {"run": "7"}})],
        cx,
    );
    assert_eq!(panel(&root, cx), run("7"));
    let (_, view) = asked(&sent);
    assert_eq!(
        (&view["id"], &view["params"], &view["sessionId"]),
        (&json!("more"), &json!({"run": "7"}), &json!("s1"))
    );
    // The keys go with it.
    let opened = shown(&root, cx);
    assert!(focused(&opened, cx));

    asks(
        &root,
        &[json!({"type": "replace-panel", "panel": "more", "params": {"run": "8"}})],
        cx,
    );
    assert_eq!(panel(&root, cx), run("8"));
    assert_eq!(asked(&sent).1["params"], json!({"run": "8"}));
    // Back goes past the one replaced, to the one it was opened from.
    root.update(cx, |root, cx| root.travel(Way::Back, cx));
    redraw(&root, cx);
    assert_eq!(panel(&root, cx), plain);

    asks(
        &root,
        &[json!({"type": "open-panel", "panel": "none", "params": {}})],
        cx,
    );
    assert_eq!(panel(&root, cx), plain, "it has no such panel");
    asks(&root, &[json!({"type": "close-panel"})], cx);
    assert_eq!(panel(&root, cx), SidePanel::None);
}

/// 4rtofl/Gasho.GPUI#842 (4): a view of another session than the one shown opens its panel beside its own.
#[gpui::test]
fn a_view_s_panel_opens_beside_its_own_session(app: &mut TestAppContext) {
    let (root, cx, sent) = screen(app, json!([placed("p", on_m1())]));
    click(&root, "meta-plugin-p-panel", cx);
    asked(&sent);
    let key = shown(&root, cx).read_with(cx, |view, _| view.key.clone());
    root.update(cx, |root, cx| {
        root.go(Route::Home, cx);
        let open = json!({"type": "open-panel", "panel": "more", "params": {}});
        root.do_on_screen(&key, &[open], cx);
    });
    redraw(&root, cx);
    assert_eq!(route(&root, cx), on_session("m1", "s1"));
    assert_eq!(panel(&root, cx), SidePanel::Plugin(plugin_at("more", &[])));
    root.update(cx, |root, cx| root.travel(Way::Back, cx));
    assert_eq!(route(&root, cx), Route::Home, "one place, the session with its panel");
}

/// 4rtofl/Gasho.Epic#1260: the handler may answer once the person has gone on to a file, whose Viewer is over the panel.
#[gpui::test]
fn a_panel_a_handler_opens_under_the_viewer_leaves_it_the_keys(app: &mut TestAppContext) {
    let (root, cx, _sent) = screen(app, json!([placed("p", on_m1())]));
    click(&root, "meta-plugin-p-panel", cx);
    // As one opened by a key, the Viewer has them at its first button.
    tab(&root, cx, false);
    root.update(cx, |root, cx| {
        // Too large to be read, which no gasho-hub is asked for.
        root.open_file_viewer("/repo/a.zip".into(), "a.zip".into(), Some(u64::MAX), cx)
    });
    cx.run_until_parked();
    redraw(&root, cx);
    assert_eq!(at(&root, cx), "viewer:close");

    asks(
        &root,
        &[json!({"type": "open-panel", "panel": "more", "params": {}})],
        cx,
    );
    assert_eq!(panel(&root, cx), SidePanel::Plugin(plugin_at("more", &[])));
    assert_eq!(at(&root, cx), "viewer:close");

    // Esc closes one after the other, and the agent goes on.
    press_and_let_go(&root, cx, "escape");
    assert!(cx.debug_bounds("file-viewer").is_none());
    assert!(focused(&shown(&root, cx), cx));
    press_and_let_go(&root, cx, "escape");
    assert_eq!(panel(&root, cx), SidePanel::None);
}

/// 4rtofl/Gasho.Epic#1260: a button of a plugin's, over the Viewer, that leads to the session under it, or to a panel
/// beside that, closes the file; not one that leads to a panel the plugin does not have.
#[gpui::test]
fn what_a_button_over_the_viewer_leads_to_under_it_closes_the_file(app: &mut TestAppContext) {
    let (root, cx, _sent) = screen(app, json!([placed("p", on_m1())]));
    click(&root, "meta-plugin-p-panel", cx);
    let s1 = SessionRef {
        machine: "m1".into(),
        session_id: "s1".into(),
    };
    let to_panel = |id: &str| Target::Panel {
        id: id.into(),
        params: vec![],
    };
    for (to, closes) in [
        (to_panel("none"), false),
        (Target::Session(s1), true),
        (to_panel("more"), true),
    ] {
        root.update(cx, |root, cx| {
            // Too large to be read, which no gasho-hub is asked for.
            root.open_file_viewer("/repo/a.zip".into(), "a.zip".into(), Some(u64::MAX), cx)
        });
        redraw(&root, cx);
        assert!(cx.debug_bounds("file-viewer").is_some());
        let view = shown(&root, cx);
        root.update(cx, |root, cx| root.plugin_view_said(view, &Said::Go(to.clone()), cx));
        redraw(&root, cx);
        assert_eq!(cx.debug_bounds("file-viewer").is_none(), closes, "{to:?}");
    }
    assert_eq!(panel(&root, cx), SidePanel::Plugin(plugin_at("more", &[])));
}

/// 4rtofl/Gasho.Epic#1260: what the panel shows may come once the person has gone on to a file: what they type would go
/// to its field, unseen under the Viewer.
#[gpui::test]
fn a_field_that_appears_under_the_viewer_leaves_it_the_keys(app: &mut TestAppContext) {
    let (root, cx, sent) = screen(app, json!([placed("p", on_m1())]));
    click(&root, "meta-plugin-p-panel", cx);
    let wire = render(&sent);
    tab(&root, cx, false);
    root.update(cx, |root, cx| {
        // Too large to be read, which no gasho-hub is asked for.
        root.open_file_viewer("/repo/a.zip".into(), "a.zip".into(), Some(u64::MAX), cx)
    });
    redraw(&root, cx);
    assert_eq!(at(&root, cx), "viewer:close");

    draws(
        &root,
        &wire,
        of(&[typing_tests::field("t", json!({"autofocus": true}))]),
        cx,
    );
    redraw(&root, cx);
    assert_eq!(at(&root, cx), "viewer:close");
}

/// 4rtofl/Gasho.Epic#1260: as the Viewer closes, the keys go to the panel opened under it while that is there, beside the
/// same session; else to what had them before.
#[gpui::test]
fn the_keys_go_back_past_a_panel_that_did_not_outlast_the_viewer(app: &mut TestAppContext) {
    let (root, cx, _sent) = screen(app, json!([placed("p", on_m1())]));
    click(&root, "meta-plugin-p-panel", cx);
    let from = shown(&root, cx).read_with(cx, |view, _| view.key.clone());
    asks(&root, &[json!({"type": "close-panel"})], cx);
    let button = "tabs:meta-plugin-p-panel";
    for _ in 0..60 {
        if at(&root, cx) == button {
            break;
        }
        tab(&root, cx, false);
    }
    assert_eq!(at(&root, cx), button);
    let view_file = |cx: &mut VisualTestContext| {
        root.update(cx, |root, cx| {
            // Too large to be read, which no gasho-hub is asked for.
            root.open_file_viewer("/repo/a.zip".into(), "a.zip".into(), Some(u64::MAX), cx)
        });
        cx.run_until_parked();
        redraw(&root, cx);
        assert_eq!(at(&root, cx), "viewer:close");
    };
    let open = [json!({"type": "open-panel", "panel": "panel", "params": {}})];

    view_file(cx);
    for asked in [&open, &[json!({"type": "close-panel"})]] {
        root.update(cx, |root, cx| root.do_on_screen(&from, asked, cx));
        redraw(&root, cx);
    }
    press_and_let_go(&root, cx, "escape");
    assert!(cx.debug_bounds("file-viewer").is_none());
    assert_eq!(at(&root, cx), button, "the panel is closed again");

    // Told of between two frames, with the Esc that closes the Viewer.
    view_file(cx);
    root.update(cx, |root, cx| {
        root.close_viewer(cx);
        root.do_on_screen(&from, &open, cx);
    });
    redraw(&root, cx);
    assert!(focused(&shown(&root, cx), cx));

    // A dialog that opens in the Viewer's place has them until it closes as well.
    asks(&root, &[json!({"type": "close-panel"})], cx);
    view_file(cx);
    root.update(cx, |root, cx| root.do_on_screen(&from, &open, cx));
    redraw(&root, cx);
    cx.update(|window, cx| root.update(cx, |root, cx| root.open_clone(window, cx)));
    redraw(&root, cx);
    assert_eq!(at(&root, cx), format!("input {CLONE_QUERY}"));
    press_and_let_go(&root, cx, "escape");
    assert!(focused(&shown(&root, cx), cx));

    view_file(cx);
    root.update(cx, |root, cx| root.do_on_screen(&from, &open, cx));
    redraw(&root, cx);
    root.update(cx, |root, cx| root.open_session("m1", "s2", cx));
    redraw(&root, cx);
    assert_eq!(panel(&root, cx), SidePanel::Plugin(plugin_at("panel", &[])));
    assert!(!focused(&shown(&root, cx), cx), "it is another session's");
}

/// 4rtofl/Gasho.Epic#1678: Esc closes the plugin's panel just opened, and the agent goes on.
#[gpui::test]
fn esc_closes_the_panel_and_does_not_interrupt_the_agent(app: &mut TestAppContext) {
    let (root, cx, sent) = screen(app, json!([placed("p", on_m1())]));
    for in_field in [false, true] {
        click(&root, "meta-plugin-p-panel", cx);
        draws(&root, &sent().unwrap(), tree("p", &[field("f")]), cx);
        redraw(&root, cx);
        if in_field {
            let at = control(&shown(&root, cx), "field", "f", cx);
            cx.simulate_click(at.center(), Modifiers::none());
            redraw(&root, cx);
        }
        assert!(focused(&shown(&root, cx), cx), "in its field: {in_field}");
        cx.simulate_keystrokes("escape");
        redraw(&root, cx);
        assert_eq!(panel(&root, cx), SidePanel::None, "in its field: {in_field}");
        assert_eq!(sent().unwrap()["type"], "plugin.view.close");
        assert_eq!(sent(), None, "nothing is interrupted");
        assert_eq!(at(&root, cx), format!("input {INPUT}"));
    }
}

/// 4rtofl/Gasho.Epic#1678: the keys alone open the panel, and reach and press what is in it.
#[gpui::test]
fn the_keys_alone_open_the_panel_and_press_what_is_in_it(app: &mut TestAppContext) {
    let (root, cx, sent) = screen(app, json!([placed("p", on_m1())]));
    let button_over = |cx: &mut VisualTestContext| {
        root.update_in(cx, |root, window, cx| {
            root.tabs(cx).stops.focused_id(window).as_deref() == Some("meta-plugin-p-panel")
        })
    };
    for _ in 0..60 {
        if button_over(cx) {
            break;
        }
        tab(&root, cx, false);
    }
    assert!(button_over(cx), "Tab comes to the button over the session");
    cx.simulate_keystrokes("enter");
    redraw(&root, cx);
    draws(
        &root,
        &sent().unwrap(),
        tree("p", &[button("1", "one"), button("2", "two")]),
        cx,
    );
    redraw(&root, cx);
    let view = shown(&root, cx);
    let mut gone = Vec::new();
    for _ in 0..2 {
        tab(&root, cx, false);
        gone.push(cx.update(|window, cx| view.read(cx).stops.focused_id(window).unwrap().to_string()));
    }
    assert_eq!(gone, ["button-k:one", "button-k:two"]);
    cx.simulate_keystrokes("enter");
    assert_eq!(sent().unwrap()["event"]["action"], "two");
}

/// The focus ring, 2px around a control, shows whole on those at the edges of the panel, and as Tab scrolls one in.
#[gpui::test]
fn the_ring_of_what_is_at_the_panel_s_edge_is_not_cut(app: &mut TestAppContext) {
    let (root, cx, sent) = screen(app, json!([placed("p", on_m1())]));
    click(&root, "meta-plugin-p-panel", cx);
    let keys: Vec<String> = (0..40).map(|i| format!("b{i}")).collect();
    let buttons: Vec<Value> = keys.iter().map(|key| button(key, key)).collect();
    draws(&root, &sent().unwrap(), tree("p", &buttons), cx);
    redraw(&root, cx);
    let view = shown(&root, cx);
    let room = view.read_with(cx, |view, _| view.room.get().unwrap().bounds);
    let mut whole = |back: bool, key: &str| {
        tab(&root, cx, back);
        redraw(&root, cx);
        let focused = cx.update(|window, cx| view.read(cx).stops.focused_id(window).unwrap().to_string());
        assert_eq!(focused, format!("button-k:{key}"));
        let ring = control(&view, "button", key, cx).dilate(px(2.));
        assert!(
            ring.left() >= room.left()
                && ring.right() <= room.right()
                && ring.top() >= room.top()
                && ring.bottom() <= room.bottom(),
            "{key}: {ring:?} in {room:?}"
        );
    };
    for key in &keys {
        whole(false, key);
    }
    for key in keys.iter().rev().skip(1) {
        whole(true, key);
    }
}

/// 4rtofl/Gasho.GPUI#842 (5): a plugin's view of a worktree has a tab after the sessions', which shows it under them.
#[test]
fn a_plugin_s_tab_of_a_worktree_shows_its_view() {
    let (written, mut app) = written();
    let (root, cx, sent) = screen(&mut app, json!([placed("p", on_m1())]));
    assert!(written.drew("p のタブ"));
    let (last, tab) = (
        cx.debug_bounds("tab-s2").unwrap(),
        cx.debug_bounds("tab-plugin-p-ci").unwrap(),
    );
    assert!(tab.left() > last.right());
    click(&root, "tab-plugin-p-ci", cx);
    assert_eq!(route(&root, cx), on_tab("m1", "/repo", plugin_at("ci", &[])));
    let wire = sent().unwrap();
    let view = &wire["view"];
    assert_eq!(
        (&view["slot"], &view["id"], &view["worktree"]),
        (&json!("worktree-view"), &json!("ci"), &json!("/repo"))
    );
    written.clear();
    draws(&root, &wire, tree("タブの木", &[button("1", "one")]), cx);
    redraw(&root, cx);
    assert!(written.drew("タブの木"));
    // Of a worktree with sessions, it stays; and its keys go in it.
    assert_eq!(route(&root, cx), on_tab("m1", "/repo", plugin_at("ci", &[])));
    let view = shown(&root, cx);
    for _ in 0..60 {
        if focused(&view, cx) {
            break;
        }
        super::tab(&root, cx, false);
    }
    assert!(focused(&view, cx));
    // Pressed again, nothing changes; the session's tab goes to it.
    click(&root, "tab-plugin-p-ci", cx);
    assert_eq!(sent(), None);
    click(&root, "tab-s2", cx);
    assert_eq!(route(&root, cx), on_session("m1", "s2"));
    assert_eq!(sent().unwrap()["type"], "plugin.view.close");
}

/// 4rtofl/Gasho.GPUI#842 (6): back goes to the tab left, and the app opened again to the one it was left on.
#[gpui::test]
fn back_and_the_app_opened_again_go_to_the_tab_left(app: &mut TestAppContext) {
    let (root, cx, sent) = screen(app, json!([placed("p", on_m1())]));
    let tab = on_tab("m1", "/repo", plugin_at("ci", &[]));
    click(&root, "tab-plugin-p-ci", cx);
    asked(&sent);
    root.update(cx, |root, cx| root.go(Route::Devices, cx));
    redraw(&root, cx);
    assert_eq!(sent().unwrap()["type"], "plugin.view.close");
    root.update(cx, |root, cx| root.travel(Way::Back, cx));
    redraw(&root, cx);
    assert_eq!(route(&root, cx), tab);
    assert_eq!(asked(&sent).1["worktree"], "/repo");

    // What is kept of it, as the app starts at the home.
    let restart = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        root.update(cx, |root, cx| {
            let kept = config::Sidebar {
                selected: root.selected.clone(),
                selected_tab: root.selected_tab.clone(),
                ..config::Sidebar::default()
            };
            root.replacing(cx, |root, cx| root.go(Route::Home, cx));
            root.restore_sidebar(kept, cx);
            root.restore_selected(cx);
        });
        redraw(root, cx);
    };
    restart(&root, cx);
    assert_eq!(route(&root, cx), tab);
    // Left on a session's, it is that.
    root.update(cx, |root, cx| root.open_session("m1", "s2", cx));
    restart(&root, cx);
    assert_eq!(route(&root, cx), on_session("m1", "s2"));
}

/// 4rtofl/Gasho.GPUI#842 (7): a handler goes to a session, and to its own tab of a worktree, one with no session too.
#[gpui::test]
fn a_handler_goes_to_a_session_and_to_its_tab_of_a_worktree(app: &mut TestAppContext) {
    let (root, cx, sent) = screen(app, json!([placed("p", on_m1())]));
    root.update(cx, |root, cx| {
        let kept = worktree::Kept {
            worktrees: vec![worktree::Remembered {
                machine: "m1".into(),
                path: "/empty".into(),
                label: "empty".into(),
                repo: None,
                git: true,
                branch: Some("empty".into()),
                repo_folder: None,
            }],
            parents: Vec::new(),
        };
        root.live_mut().unwrap().machines.list.keep(kept.clone());
        root.sidebar_view.as_mut(cx).kept = kept;
        cx.notify();
    });
    click(&root, "tab-plugin-p-ci", cx);
    asked(&sent);
    for path in ["/other", "/empty"] {
        let open =
            json!({"type": "open-worktree-view", "machine": "m1", "path": path, "view": "ci", "params": {"run": "7"}});
        asks(&root, &[open], cx);
        assert_eq!(route(&root, cx), on_tab("m1", path, plugin_at("ci", &[("run", "7")])));
        let (_, view) = asked(&sent);
        assert_eq!(
            (&view["worktree"], &view["params"]),
            (&json!(path), &json!({"run": "7"}))
        );
        assert!(cx.debug_bounds("tab-plugin-p-ci").is_some(), "{path}");
    }
    let none = json!({"type": "open-worktree-view", "machine": "m1", "path": "/repo", "view": "none", "params": {}});
    asks(&root, &[none], cx);
    assert_eq!(
        route(&root, cx),
        on_tab("m1", "/empty", plugin_at("ci", &[("run", "7")])),
        "it has no such view"
    );
    let session = json!({"type": "open-session", "machine": "m1", "sessionId": "s3"});
    asks(&root, &[session], cx);
    assert_eq!(route(&root, cx), on_session("m1", "s3"));
}

/// 4rtofl/Gasho.GPUI#842 (8): a plugin turned off, or gone, takes its panel, its button and its tabs with it, and the
/// worktree goes to another of its screens.
#[gpui::test]
fn a_plugin_turned_off_takes_its_panel_and_its_tabs_with_it(app: &mut TestAppContext) {
    let (root, cx, sent) = screen(app, json!([placed("p", on_m1())]));
    let mut off = placed("p", on_m1());
    off["enabled"] = json!(false);
    let plugins = |list: Value| json!({"type": "plugins", "plugins": list});
    click(&root, "meta-plugin-p-panel", cx);
    asked(&sent);
    says(&root, plugins(json!([off])), cx);
    redraw(&root, cx);
    assert_eq!(panel(&root, cx), SidePanel::None);
    for gone in ["meta-plugin-p-panel", "tab-plugin-p-ci"] {
        assert!(cx.debug_bounds(gone).is_none(), "{gone}");
    }

    says(&root, plugins(json!([placed("p", on_m1())])), cx);
    redraw(&root, cx);
    root.update(cx, |root, cx| root.open_session("m1", "s2", cx));
    redraw(&root, cx);
    click(&root, "tab-plugin-p-ci", cx);
    says(&root, plugins(json!([])), cx);
    redraw(&root, cx);
    assert_eq!(route(&root, cx), on_session("m1", "s2"), "the one it had open last");
    assert!(cx.debug_bounds("tab-plugin-p-ci").is_none());
    root.update(cx, |root, _| {
        assert_eq!(root.live_mut().unwrap().plugin_views.all().count(), 0);
    });
}

/// 4rtofl/Gasho.GPUI#842 (9): with a plugin on two working servers, a panel and a tab are asked of their own alone, and
/// one that does not run it has neither its button nor its tab.
#[gpui::test]
fn a_panel_and_a_tab_are_drawn_by_their_own_working_server_alone(app: &mut TestAppContext) {
    let (root, cx, sent) = screen(app, json!([placed("p", on_both()), placed("q", on_m1())]));
    for (machine, session) in [("m1", "s1"), ("m2", "t1")] {
        root.update(cx, |root, cx| {
            root.close_panel(cx);
            root.open_session(machine, session, cx);
        });
        redraw(&root, cx);
        for of_q in ["meta-plugin-q-panel", "tab-plugin-q-ci"] {
            assert_eq!(cx.debug_bounds(of_q).is_some(), machine == "m1", "{of_q} on {machine}");
        }
        click(&root, "meta-plugin-p-panel", cx);
        let (asked_of, view) = asked(&sent);
        assert_eq!((&asked_of, &view["sessionId"]), (&json!(machine), &json!(session)));
        click(&root, "tab-plugin-p-ci", cx);
        let (asked_of, view) = asked(&sent);
        assert_eq!((&asked_of, &view["worktree"]), (&json!(machine), &json!("/repo")));
    }
    // Told by the other that it changed, m2's is not asked for again.
    while sent().is_some() {}
    let view = shown(&root, cx);
    let (instance, n) = view.read_with(cx, |view, _| (view.instance.clone(), view.parts.sources.len()));
    assert_eq!(n, 1);
    let of_m1 = json!({"type": "plugin.view.invalidate", "machine": "m1", "plugin": "p", "instance": instance});
    says(&root, of_m1, cx);
    assert_eq!(sent(), None);
}

/// The render asked for of the panel `id`, past what else is sent.
fn render_of(sent: &impl Fn() -> Option<Value>, id: &str) -> Value {
    loop {
        let wire = render(sent);
        if wire["view"]["id"] == id {
            return wire;
        }
    }
}

/// `open-panel` or `replace-panel` (`how`) of the panel "more", for the run `run`.
fn more(how: &str, run: &str) -> Value {
    json!({"type": how, "panel": "more", "params": {"run": run}})
}

fn to_message_box(root: &Entity<Root>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| root.update(cx, |root, cx| window.focus(&root.focus(INPUT, cx), cx)));
    redraw(root, cx);
}

/// 4rtofl/Gasho.GPUI#853 (14): a panel whose arguments alone change leaves the keys where they are: on its control that
/// was pressed, or elsewhere. One of the first parts, whose view is made anew, has those that were in it.
#[test]
fn the_keys_stay_as_the_arguments_of_the_panel_change() {
    for (revision, how) in [(2, "replace-panel"), (2, "open-panel"), (1, "replace-panel")] {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = screen(&mut app, json!([placed("p", on_m1())]));
        let drawn = |cx: &mut VisualTestContext| {
            let wire = render_of(&sent, "more");
            let buttons = [button("1", "one"), button("2", "two")];
            let message = json!({"type": "plugin.view.tree", "requestId": wire["requestId"], "revision": revision,
                "tree": tree("画面", &buttons)});
            says(&root, message, cx);
            redraw(&root, cx);
        };
        click(&root, "meta-plugin-p-panel", cx);
        asks(&root, &[more("open-panel", "1")], cx);
        drawn(cx);
        let view = shown(&root, cx);
        assert!(focused(&view, cx), "nothing else was typed in");
        let id = format!("button-{}", kept_by(&view, "two", cx));
        let pressed = cx.update(|window, cx| {
            let focus = view.read(cx).stops.get(id, cx);
            window.focus(&focus, cx);
            focus
        });
        redraw(&root, cx);

        asks(&root, &[more(how, "2")], cx);
        assert_eq!(panel(&root, cx), SidePanel::Plugin(plugin_at("more", &[("run", "2")])));
        drawn(cx);
        let now = shown(&root, cx);
        if revision == 2 {
            assert!(now == view, "{how}");
            assert!(cx.update(|window, _| pressed.is_focused(window)), "{how}");
        } else {
            assert!(now != view && focused(&now, cx), "{how}");
        }

        to_message_box(&root, cx);
        asks(&root, &[more(how, "3")], cx);
        drawn(cx);
        let own = format!("input {INPUT}");
        assert_eq!(at(&root, cx), own, "{revision} {how}");
    }
}

/// 4rtofl/Gasho.GPUI#853 (14): another panel that a plugin opens takes no keys from what the person types in, but from
/// the message box while it is empty, and from a field that goes as the panel comes; Esc closes it then.
#[gpui::test]
fn a_panel_a_plugin_opens_leaves_the_person_typing(app: &mut TestAppContext) {
    let (root, cx, sent) = screen(app, json!([placed("p", on_m1())]));
    click(&root, "meta-plugin-p-panel", cx);
    draws(&root, &render_of(&sent, "panel"), tree("p", &[field("f")]), cx);
    redraw(&root, cx);
    to_message_box(&root, cx);
    cx.simulate_input("書き");
    asks(&root, &[more("open-panel", "1")], cx);
    redraw(&root, cx);
    cx.simulate_input("かけ");
    let written = root.read_with(cx, |root, cx| root.message_box(cx).read(cx).text().to_owned());
    assert_eq!(written, "書きかけ");
    assert!(!focused(&shown(&root, cx), cx));

    root.update(cx, |root, cx| root.set_value(INPUT, "", cx));
    let plain = json!({"type": "open-panel", "panel": "panel", "params": {}});
    asks(&root, &[plain], cx);
    let view = shown(&root, cx);
    assert!(focused(&view, cx), "nothing was typed");

    draws(&root, &render_of(&sent, "panel"), tree("p", &[field("f")]), cx);
    redraw(&root, cx);
    click_field(&root, &view, cx);
    cx.simulate_input("x");
    asks(&root, &[more("replace-panel", "2")], cx);
    redraw(&root, cx);
    let now = shown(&root, cx);
    assert!(now != view && focused(&now, cx), "its field is gone");
    cx.simulate_keystrokes("escape");
    redraw(&root, cx);
    assert_eq!(panel(&root, cx), SidePanel::None);
}

fn click_field(root: &Entity<Root>, view: &Entity<PluginView>, cx: &mut VisualTestContext) {
    let at = control(view, "field", "f", cx);
    cx.simulate_click(at.center(), Modifiers::none());
    redraw(root, cx);
}

/// 4rtofl/Gasho.GPUI#861 (20): what is being written in the message box of a panel is there again, whichever way the
/// person left it.
#[gpui::test]
fn what_is_written_in_a_panel_s_message_box_is_back_with_the_panel(app: &mut TestAppContext) {
    let mut plugin = placed("p", on_m1());
    plugin["manifest"]["wasm"]["permissions"] = json!(["session.input"]);
    let (root, cx, sent) = screen(app, json!([plugin]));
    let opens = |cx: &mut VisualTestContext| {
        root.update(cx, |root, cx| {
            root.open_panel(SidePanel::Plugin(plugin_at("panel", &[])), cx);
        });
        redraw(&root, cx);
        let input = json!({"session": {"machine": "m1", "sessionId": "s1"}, "placeholder": "続けて頼む"});
        let shown_now = tree("p", &[part("f", "message-input", input)]);
        draws(&root, &render_of(&sent, "panel"), shown_now, cx);
        redraw(&root, cx);
        shown(&root, cx)
    };
    let view = opens(cx);
    click_field(&root, &view, cx);
    cx.simulate_input("書きかけ");
    for left in ["close", "escape", "another panel", "another screen"] {
        match left {
            "close" => {
                root.update(cx, |root, cx| root.close_panel(cx));
            }
            "escape" => {
                click_field(&root, &shown(&root, cx), cx);
                cx.simulate_keystrokes("escape");
            }
            "another panel" => {
                let other = SidePanel::Plugin(plugin_at("more", &[]));
                root.update(cx, |root, cx| root.open_panel(other, cx));
            }
            _ => {
                root.update(cx, |root, cx| root.go(Route::Home, cx));
            }
        }
        redraw(&root, cx);
        if left == "another screen" {
            root.update(cx, |root, cx| {
                root.open_session("m1", "s1", cx);
                root.close_panel(cx);
            });
            redraw(&root, cx);
        }
        let again = opens(cx);
        let written = again.read_with(cx, |view, cx| view.fields()[0].read(cx).text().to_owned());
        assert_eq!(written, "書きかけ", "{left}");
    }
}
