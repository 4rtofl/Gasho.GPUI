// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The keys in the fields of a plugin's settings: ↑ and ↓ in a number's, as in gasho-web's `<input type="number">`, and
//! Tab, which goes on from each.

use gpui::{Entity, FocusHandle, Focusable, Modifiers, TestAppContext, VisualTestContext, point, px, size};
use serde_json::json;

use super::super::anim::set_motion_reduced;
use super::super::parts::window_for_test;
use super::super::sidebar::heading::tests::connect;
use super::super::tests::root_for_test;
use super::super::{Root, Screen};

/// The settings of the plugin word: the number `size` (100 to 1000 by 100, 800 now) and the text `token` (now 5).
fn window(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("", "", cx);
        let Screen::Connected(live) = &mut root.screen else {
            panic!("expected connected screen");
        };
        live.machines.plugins = serde_json::from_value(json!([{
            "id": "word", "enabled": true, "values": {"size": 800, "token": "5"},
            "manifest": {"name": "Word", "version": "1.0.0", "settings": {
                "size": {"label": "文字数", "scope": "server", "type": "number", "min": 100, "max": 1000, "step": 100},
                "token": {"label": "トークン", "scope": "server", "type": "string"}
            }}
        }]))
        .unwrap();
        root.open_plugin_settings("word", cx);
        root
    });
    cx.update(|window, cx| {
        window.activate_window();
        // The section is open at once.
        set_motion_reduced(cx, true);
    });
    cx.simulate_resize(size(px(1400.), px(900.)));
    redraw(&root, cx);
    (root, cx)
}

fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
}

fn handle(root: &Entity<Root>, cx: &mut VisualTestContext, key: &str) -> FocusHandle {
    let at = ("word".to_owned(), key.to_owned());
    root.read_with(cx, |root, cx| {
        root.plugins_page(cx).fields[&at].input.read(cx).focus_handle(cx)
    })
}

/// Whether the field of the setting `key` has the focus, once the screen is drawn again.
fn focused(root: &Entity<Root>, cx: &mut VisualTestContext, key: &str) -> bool {
    redraw(root, cx);
    let field = handle(root, cx, key);
    cx.update(|window, _| field.is_focused(window))
}

/// The field of the setting `key` with the focus.
fn focus(root: &Entity<Root>, cx: &mut VisualTestContext, key: &str) {
    let field = handle(root, cx, key);
    cx.update(|window, cx| window.focus(&field, cx));
    assert!(focused(root, cx, key), "{key} keeps the focus");
}

/// What the field of the setting `key` says once `keys` is pressed.
fn press(root: &Entity<Root>, cx: &mut VisualTestContext, key: &str, keys: &str) -> String {
    cx.simulate_keystrokes(keys);
    redraw(root, cx);
    let at = ("word".to_owned(), key.to_owned());
    root.read_with(cx, |root, cx| {
        root.plugins_page(cx).fields[&at].input.read(cx).text().to_owned()
    })
}

// 6-9: a step up or down, none past the least and the most; saved as what is typed is, on Enter.
#[gpui::test]
fn the_arrows_step_a_number_between_its_least_and_its_most(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    let sent = root.update(cx, |root, cx| connect(root, "plugin.setting", cx));
    focus(&root, cx, "size");
    for (keys, says) in [("up", "900"), ("up", "1000"), ("up", "1000"), ("down", "900")] {
        assert_eq!(press(&root, cx, "size", keys), says, "{keys}");
    }
    press(&root, cx, "size", "enter");
    let wire = sent().expect("saved");
    assert_eq!(
        (&wire["key"], &wire["value"]),
        (&json!("size"), &json!(900)),
        "nothing was saved before"
    );

    let typed = |root: &Entity<Root>, cx: &mut VisualTestContext, text: &str| {
        root.update(cx, |root, cx| {
            let field = &root.plugins_page(cx).fields[&("word".to_owned(), "size".to_owned())];
            field.input.clone().update(cx, |input, cx| input.set_text(text, cx));
        });
    };
    typed(&root, cx, "150");
    assert_eq!(press(&root, cx, "size", "down"), "100", "to the step under it");
    assert_eq!(press(&root, cx, "size", "down"), "100");
}

#[gpui::test]
fn the_arrows_leave_a_text_as_it_is(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    focus(&root, cx, "token");
    for keys in ["up", "down"] {
        assert_eq!(press(&root, cx, "token", keys), "5", "{keys}");
    }
}

// The screen gives the keys back to the window as it is drawn, but for a field it shows.
#[gpui::test]
fn a_field_has_the_keys_until_tab_goes_on(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    focus(&root, cx, "size");
    cx.simulate_keystrokes("tab");
    assert!(focused(&root, cx, "token"), "the next one");
    cx.simulate_keystrokes("shift-tab");
    assert!(focused(&root, cx, "size"));
}

#[gpui::test]
fn a_field_no_longer_shown_has_the_keys_no_more(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    let shown = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        root.update(cx, |root, cx| root.open_plugin_settings("word", cx));
        redraw(root, cx);
        focus(root, cx, "size");
        handle(root, cx, "size")
    };
    let left = |root: &Entity<Root>, cx: &mut VisualTestContext, field: &FocusHandle| {
        redraw(root, cx);
        cx.update(|window, _| !field.is_focused(window))
    };

    let field = shown(&root, cx);
    root.update(cx, |root, cx| {
        root.change_settings(cx, |settings| settings.show_sidebar())
    });
    assert!(left(&root, cx, &field), "another category");

    // Folded, its fields are drawn on, with no height.
    let field = shown(&root, cx);
    let section = cx.debug_bounds("plugin-settings-word").expect("drawn");
    cx.simulate_click(point(section.center().x, section.top() + px(30.)), Modifiers::none());
    assert!(left(&root, cx, &field), "folded");
    cx.update(|window, cx| window.focus(&field, cx));
    assert!(left(&root, cx, &field), "folded, it takes them no more");

    let field = shown(&root, cx);
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            panic!("expected connected screen");
        };
        live.machines.plugins[0].enabled = false;
        root.plugin_fields(cx);
    });
    assert!(left(&root, cx, &field), "turned off");
}
