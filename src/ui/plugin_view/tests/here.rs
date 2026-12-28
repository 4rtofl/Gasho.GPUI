// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the places of the views know of the screen for them (4rtofl/Gasho.GPUI#852): whether what a press leads to is on
//! it, and that a view in a place is, whose dialog then shows over the app. The plugins' parts are answered for by the
//! test.

use gasho_gpui::plugin::PluginAt;
use gasho_gpui::plugin_tree::{SessionRef, Target};
use gpui::{KeyUpEvent, Keystroke};

use super::super::super::SidePanel;
use super::super::super::parts::drawn;
use super::super::super::tab_stops::session_tests::press_and_let_go;
use super::super::opening_tests::in_dialog;
use super::super::typing_tests::wait;
use super::heads::{action, bounds, kit};
use super::pages::{go, page, render, view_of, with};
use super::*;

fn params(of: &[(&str, &str)]) -> Vec<(String, String)> {
    of.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect()
}

fn to_page(id: &str, of: &[(&str, &str)]) -> Target {
    Target::Page {
        id: id.into(),
        params: params(of),
    }
}

/// Whether what `to` leads to is on the screen, as `view` is told.
fn is_here(view: &Entity<PluginView>, to: &Target, cx: &mut VisualTestContext) -> bool {
    view.read_with(cx, |view, cx| view.on_screen.as_ref().expect("its place knows")(to, cx))
}

/// 4rtofl/Gasho.GPUI#852: what a press leads to is marked while it is on the screen, with all the arguments the press
/// has; a view with such a press is drawn again as the screen goes elsewhere.
#[gpui::test]
fn what_a_press_leads_to_is_marked_while_it_is_on_the_screen(app: &mut TestAppContext) {
    let kit = kit(
        json!({"page": [{"id": "list", "label": "一覧"}, {"id": "other", "label": "ほか"}],
        "pagePanel": [{"id": "card", "label": "カード"}], "sessionPanel": [{"id": "side", "label": "横"}]}),
    );
    let (root, cx, sent) = with(app, json!([kit]));
    go(&root, page("kit", "list", &[("tab", "a"), ("sort", "new")]), cx);
    let wire = render(&sent);
    let press = json!({"tag": "open", "val": {"tag": "panel", "val": {"id": "card", "params": []}}});
    let button = json!({"key": "b", "part": {"tag": "button", "val": {"label": "カード", "style": "secondary",
        "press": press, "disabled": false, "busy": false}}});
    draws(&root, &wire, json!({"nodes": [button], "fill": false}), cx);
    redraw(&root, cx);
    let view = view_of(&root, &wire, cx);

    for (to, here) in [
        (to_page("list", &[]), true),
        (to_page("list", &[("tab", "a")]), true),
        (to_page("list", &[("tab", "b")]), false),
        (to_page("other", &[]), false),
        (Target::Gasho("home".into()), false),
        (Target::Url("https://a.example/".into()), false),
    ] {
        assert_eq!(is_here(&view, &to, cx), here, "{to:?}");
    }

    let card = Target::Panel {
        id: "card".into(),
        params: Vec::new(),
    };
    assert!(!is_here(&view, &card, cx));
    let press = |cx: &mut VisualTestContext| {
        let before = drawn::times(view.entity_id());
        let key = view.read_with(cx, |view, _| view.key.clone());
        root.update(cx, |root, cx| root.go_to_target(&key, &card, cx));
        redraw(&root, cx);
        assert!(drawn::times(view.entity_id()) > before, "it is drawn again");
        is_here(&view, &card, cx)
    };
    assert!(press(cx));
    assert!(is_here(&view, &to_page("list", &[]), cx), "with its panel beside it");
    assert!(!press(cx), "it closes what is open");

    let s1 = SessionRef {
        machine: "m1".into(),
        session_id: "s1".into(),
    };
    let side = Target::SessionPanel {
        session: s1.clone(),
        panel: "side".into(),
        params: Vec::new(),
    };
    root.update(cx, |root, cx| root.open_session("m1", "s1", cx));
    redraw(&root, cx);
    assert!(is_here(&view, &Target::Session(s1), cx) && !is_here(&view, &side, cx));
    let at = PluginAt {
        plugin: "kit".into(),
        id: "side".into(),
        params: [("n".to_owned(), "1".to_owned())].into(),
    };
    root.update(cx, |root, cx| root.open_panel(SidePanel::Plugin(at), cx));
    redraw(&root, cx);
    assert!(is_here(&view, &side, cx));
}

/// The button `behind`, and a dialog over the app.
fn with_dialog(behind: Value) -> Value {
    let dialog = json!({"key": "d", "part": {"tag": "dialog", "val": {"title": "聞く", "wide": false, "children": [1],
        "actions": [], "onClose": "close"}}});
    let all = json!({"key": "all", "part": {"tag": "stack", "val": {"direction": "column", "gap": "small",
        "align": "stretch", "spread": false, "children": [0, 2]}}});
    json!({"fill": false, "nodes": [behind, action("中", "inside"), dialog, all]})
}

/// 4rtofl/Gasho.GPUI#851 (6): the dialog of a view in a page, and of one in the conversation, shows over the app; and goes
/// with its view.
#[gpui::test]
fn the_dialog_of_a_view_in_any_place_shows_over_the_app(app: &mut TestAppContext) {
    let kit = kit(json!({"page": [{"id": "list", "label": "一覧"}], "conversationEnd": [{"id": "end"}]}));
    let (root, cx, sent) = with(app, json!([kit]));
    let tree = with_dialog(action("後ろ", "behind"));
    let asks = |cx: &mut VisualTestContext| {
        draws(&root, &render(&sent), tree.clone(), cx);
        for _ in 0..3 {
            redraw(&root, cx);
        }
        bounds("plugin-dialog", cx).is_some()
    };
    assert!(asks(cx), "at the end of the conversation");
    go(&root, page("kit", "list", &[]), cx);
    redraw(&root, cx);
    assert!(bounds("plugin-dialog", cx).is_none());
    assert!(asks(cx), "in the page");
}

/// 4rtofl/Gasho.Epic#1260: a dialog that comes over the Viewer says its tooltips, unlike what is under the Viewer.
#[test]
fn a_dialog_over_the_viewer_says_its_tooltips() {
    let (written, mut app) = written();
    let kit = kit(json!({"conversationEnd": [{"id": "end"}]}));
    let (root, cx, sent) = with(&mut app, json!([kit]));
    let wire = render(&sent);
    root.update(cx, |root, cx| {
        // Too large to be read, which no gasho-hub is asked for.
        root.open_file_viewer("/repo/a.zip".into(), "a.zip".into(), Some(u64::MAX), cx)
    });
    redraw(&root, cx);
    draws(&root, &wire, with_dialog(action("後ろ", "behind")), cx);
    for _ in 0..3 {
        redraw(&root, cx);
    }
    assert!(bounds("file-viewer", cx).is_some() && bounds("plugin-dialog", cx).is_some());
    let view = view_of(&root, &wire, cx);
    let close = control(&view, "close", "d", cx);
    cx.simulate_mouse_move(close.center(), None, Modifiers::none());
    cx.executor().advance_clock(std::time::Duration::from_millis(600));
    cx.run_until_parked();
    assert!(written.drew("閉じる（Esc）"));
}

/// 4rtofl/Gasho.Epic#1260: a dialog over the Viewer has the keys of its buttons, and keeps the keys as the file closes
/// under it; once it closes too, they go back to what had them before the file.
#[gpui::test]
fn a_dialog_over_the_viewer_keeps_the_keys_as_the_file_closes(app: &mut TestAppContext) {
    let kit = kit(json!({"conversationEnd": [{"id": "end"}]}));
    let (root, cx, sent) = with(app, json!([kit]));
    let wire = render(&sent);
    cx.update(|window, cx| {
        let input = root.read(cx).focus(INPUT, cx);
        window.focus(&input, cx);
    });
    redraw(&root, cx);
    root.update(cx, |root, cx| {
        // Too large to be read, which no gasho-hub is asked for.
        root.open_file_viewer("/repo/a.zip".into(), "a.zip".into(), Some(u64::MAX), cx)
    });
    redraw(&root, cx);
    let behind = action("後ろ", "behind");
    let mut tree = with_dialog(behind.clone());
    tree["nodes"][1]["part"]["val"]["shortcut"] = json!({"key": "b", "holdMs": 0});
    draws(&root, &wire, tree, cx);
    for _ in 0..3 {
        redraw(&root, cx);
    }
    wait(&root, 500, cx);
    let view = view_of(&root, &wire, cx);
    assert!(bounds("file-viewer", cx).is_some() && in_dialog(&view, cx));
    press_and_let_go(&root, cx, "b");
    let event = std::iter::from_fn(&sent).find(|wire| wire["type"] == "plugin.view.event");
    let event = event.expect("the key presses its button");
    assert_eq!(event["event"]["action"], "inside");

    let s1 = SessionRef {
        machine: "m1".into(),
        session_id: "s1".into(),
    };
    root.update(cx, |root, cx| {
        root.plugin_view_said(view.clone(), &Said::Go(Target::Session(s1)), cx)
    });
    redraw(&root, cx);
    assert!(bounds("file-viewer", cx).is_none() && bounds("plugin-dialog", cx).is_some());
    assert!(in_dialog(&view, cx));

    let answer = json!({"type": "plugin.view.result", "requestId": event["requestId"]});
    says(&root, answer, cx);
    draws(&root, &render(&sent), json!({"fill": false, "nodes": [behind]}), cx);
    for _ in 0..3 {
        redraw(&root, cx);
    }
    assert!(bounds("plugin-dialog", cx).is_none());
    assert_eq!(at(&root, cx), format!("input {INPUT}"));
}

/// 4rtofl/Gasho.GPUI#861 (7): while the working server is away, a dialog, which could not be closed, is not over the app,
/// and no key presses a button; as it is back, so is the dialog.
#[gpui::test]
fn a_dialog_and_the_keys_of_the_buttons_wait_for_the_working_server(app: &mut TestAppContext) {
    let standing = |state: &str| {
        let mut kit = kit(json!({"page": [{"id": "list", "label": "一覧"}]}));
        kit["daemon"]["m1"]["state"] = json!(state);
        json!({"type": "plugins", "plugins": [kit]})
    };
    let (root, cx, sent) = with(app, standing("running")["plugins"].clone());
    go(&root, page("kit", "list", &[]), cx);
    let mut behind = action("後ろ", "behind");
    behind["part"]["val"]["shortcut"] = json!({"key": "b", "holdMs": 0});
    let wire = render(&sent);
    draws(&root, &wire, json!({"fill": false, "nodes": [behind]}), cx);
    redraw(&root, cx);
    let presses = |cx: &mut VisualTestContext| {
        cx.simulate_keystrokes("b");
        cx.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse("b").unwrap(),
        });
        redraw(&root, cx);
        std::iter::from_fn(&sent).find(|wire| wire["type"] == "plugin.view.event")
    };
    let event = presses(cx).expect("the key presses it");
    let answer = json!({"type": "plugin.view.result", "requestId": event["requestId"]});
    says(&root, answer, cx);
    let view = view_of(&root, &wire, cx);
    invalidate(&root, &view, cx);
    let gives = |cx: &mut VisualTestContext| {
        while let Some(wire) = sent() {
            if wire["type"] == "plugin.view.render" {
                draws(&root, &wire, with_dialog(behind.clone()), cx);
            }
        }
        for _ in 0..3 {
            redraw(&root, cx);
        }
        bounds("plugin-dialog", cx).is_some()
    };
    assert!(gives(cx));

    says(&root, standing("offline"), cx);
    for _ in 0..3 {
        redraw(&root, cx);
    }
    assert!(bounds("plugin-dialog", cx).is_none());
    assert_eq!(presses(cx), None);
    says(&root, standing("running"), cx);
    assert!(gives(cx));
}
