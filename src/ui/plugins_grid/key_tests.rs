// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The cards of the plugins by the keys, as gasho-web's: Tab goes through each card, its 「操作 N」 and its button, and
//! what the plugin asks for shows while the focus is on 「操作 N」.

use gasho_gpui::plugin::PluginTab;
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use serde_json::json;

use super::super::focus_ring::drawn;
use super::super::parts::window_for_test;
use super::super::tab_stops::session_tests::{at, redraw, tab, tab_to};
use super::super::tests::root_for_test;
use super::super::theme::{RING, alpha};
use super::super::{Root, Route, Screen};

/// The plugins screen, 1400 wide, with the plugins a and b, each of which asks for something.
fn window(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("", "", cx);
        let Screen::Connected(live) = &mut root.screen else {
            panic!("expected connected screen");
        };
        live.machines.plugins = serde_json::from_value(json!([
            {"id": "a", "enabled": true,
                "manifest": {"name": "a", "version": "1.0.0", "permissions": ["terminal"]}},
            {"id": "b", "enabled": true,
                "manifest": {"name": "b", "version": "1.0.0", "permissions": ["terminal", "session.input"]}}
        ]))
        .unwrap();
        root.go(Route::Plugins, cx);
        root.change_plugins(cx, |page| page.grid.tab = PluginTab::Installed);
        root
    });
    cx.update(|window, _| window.activate_window());
    cx.simulate_resize(size(px(1400.), px(900.)));
    redraw(&root, cx);
    (root, cx)
}

// 6-4: 「操作 N」 is a stop between a card and its button, not where Tab starts over.
#[gpui::test]
fn tab_goes_from_what_a_plugin_asks_for_on_to_its_button_and_the_next_card(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    tab_to(&root, cx, "plugins:card-a");
    let expected = [
        "plugins:card-peek-a",
        "plugins:card-button-a",
        "plugins:card-b",
        "plugins:card-peek-b",
        "plugins:card-button-b",
    ];
    for expected in expected {
        tab(&root, cx, false);
        assert_eq!(at(&root, cx), expected);
    }
    for expected in expected.iter().rev().skip(1) {
        tab(&root, cx, true);
        assert_eq!(at(&root, cx), *expected, "back");
    }
}

#[gpui::test]
fn what_a_plugin_asks_for_shows_while_the_keys_are_on_it(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    assert!(cx.debug_bounds("peek-card").is_none());
    tab_to(&root, cx, "plugins:card-peek-a");
    redraw(&root, cx);
    assert!(cx.debug_bounds("peek-card").is_some());
    // gasho-web's `focus-visible:ring-2 focus-visible:ring-ring/50`.
    let before = drawn::times();
    redraw(&root, cx);
    assert_eq!(drawn::times() - before, 1, "it alone is ringed");
    assert_eq!(drawn::last(), Some(alpha(RING(), 0x80).into()));
}
