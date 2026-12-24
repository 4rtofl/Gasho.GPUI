// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 完了の条件 9, 3 and 10 of the card 「操作 N」 of a plugin opens (4rtofl/Gasho.GPUI#829): what is opened by a touch
//! stays open once the finger is gone, though nothing is left lit.

use gasho_gpui::plugin::PluginTab;

use super::list_tests::moved;
use super::*;

const CARD: &str = "peek-card";

/// The plugins screen with eight plugins installed, p0 to p7: the first asks for little, the others for all a plugin can,
/// and what every other one asks for is far to the right, after a long version.
fn window_of_plugins(app: &mut TestAppContext, touch: bool) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window(app, touch, 0);
    let asked = [
        "session.input",
        "session.launch",
        "session.remove",
        "worktree.remove",
        "session.notification",
        "terminal",
        "process",
        "github.read",
        "github.write",
        "files.read",
        "session.read",
        "session.ask",
    ];
    let plugin = |i: usize| {
        let version = if i % 2 == 1 { "1.0.0-canary.20261224" } else { "1.0.0" };
        let asked = if i == 0 { &asked[..2] } else { &asked[..] };
        json!({"id": format!("p{i}"), "enabled": true,
            "manifest": {"name": format!("P{i}"), "version": version, "permissions": asked}})
    };
    let plugins = json!((0..8).map(plugin).collect::<Vec<_>>());
    root.update(cx, |root, cx| {
        root.go(Route::Plugins, cx);
        root.plugins.grid.tab = PluginTab::Installed;
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.plugins = serde_json::from_value(plugins).expect("plugins");
        cx.notify();
    });
    settle(&root, cx);
    (root, cx)
}

/// The 「操作 N」 that are seen whole, from the top.
fn buttons(cx: &mut VisualTestContext) -> Vec<Bounds<Pixels>> {
    let seen = |button: &Bounds<Pixels>| button.top() >= px(TOP) && button.bottom() <= px(HEIGHT - FOOT);
    (0..8)
        .filter_map(|i| cx.debug_bounds(format!("plugin-card-peek-p{i}").leak()))
        .filter(seen)
        .collect()
}

// 完了の条件 9.
#[test]
fn what_a_plugin_asks_for_stays_open_once_touched_until_something_else_is() {
    let mut app = TestAppContext::single();
    let (root, cx) = window_of_plugins(&mut app, true);
    let button = buttons(cx)[0];
    assert!(cx.debug_bounds(CARD).is_none());
    // And again, once it was put away.
    for _ in 0..2 {
        tap(cx, button.center());
        for _ in 0..3 {
            settle(&root, cx);
            assert!(cx.debug_bounds(CARD).is_some(), "it stays open");
        }
        let pointer = cx.update(|window, _| window.mouse_position());
        assert_eq!(pointer, point(px(-1.), px(-1.)), "nothing is left lit");

        tap(cx, point(px(WIDTH / 2.), px(TOP + 4.)));
        settle(&root, cx);
        assert!(cx.debug_bounds(CARD).is_none(), "a touch elsewhere puts it away");
    }
}

// 完了の条件 9: one is put away as another opens.
#[test]
fn what_another_plugin_asks_for_opens_in_place_of_the_first() {
    let mut app = TestAppContext::single();
    let (root, cx) = window_of_plugins(&mut app, true);
    let buttons = buttons(cx);
    let near = |card: Bounds<Pixels>, button: Bounds<Pixels>| {
        card.top() - button.bottom() < px(20.) && button.top() - card.bottom() < px(20.)
    };
    let (first, last) = (buttons[0], buttons[buttons.len() - 1]);
    tap(cx, first.center());
    settle(&root, cx);
    let card = laid(cx, CARD);
    assert!(near(card, first) && !near(card, last), "{card:?}, {first:?}, {last:?}");
    tap(cx, last.center());
    settle(&root, cx);
    let card = laid(cx, CARD);
    assert!(near(card, last) && !near(card, first), "{card:?}, {first:?}, {last:?}");
}

// 完了の条件 9.
#[test]
fn what_a_plugin_asks_for_goes_as_the_screen_is_scrolled() {
    let mut app = TestAppContext::single();
    let (root, cx) = window_of_plugins(&mut app, true);
    let button = buttons(cx)[0];
    tap(cx, button.center());
    settle(&root, cx);
    assert!(cx.debug_bounds(CARD).is_some());
    let from = point(px(WIDTH / 2.), button.top() - px(30.));
    moved(cx, true, from, point(px(0.), px(-60.)));
    settle(&root, cx);
    assert!(cx.debug_bounds(CARD).is_none());
}

// 完了の条件 3.
#[test]
fn what_each_plugin_asks_for_opens_in_what_is_seen_of_the_window() {
    let mut app = TestAppContext::single();
    let (root, cx) = window_of_plugins(&mut app, true);
    let buttons = buttons(cx);
    assert!(buttons.len() > 2, "{buttons:?}");
    // The card is 256px wide, from the button's left.
    let runs_out = |button: &Bounds<Pixels>| button.left() + px(256.) > px(WIDTH);
    assert!(buttons.iter().any(runs_out), "{buttons:?}");
    for button in buttons {
        tap(cx, button.center());
        settle(&root, cx);
        assert_seen(cx, CARD, HEIGHT - FOOT);
        tap(cx, point(px(WIDTH / 2.), px(TOP + 4.)));
        settle(&root, cx);
    }
}

// 完了の条件 10.
#[test]
fn what_a_plugin_asks_for_opens_under_the_pointer_and_goes_with_it_as_before() {
    let mut app = TestAppContext::single();
    let (root, cx) = window_of_plugins(&mut app, false);
    let button = buttons(cx)[0];
    cx.simulate_mouse_move(button.center(), None, Modifiers::none());
    settle(&root, cx);
    assert!(cx.debug_bounds(CARD).is_some());
    cx.simulate_mouse_move(point(px(WIDTH / 2.), px(TOP + 4.)), None, Modifiers::none());
    settle(&root, cx);
    assert!(cx.debug_bounds(CARD).is_none());

    cx.simulate_click(button.center(), Modifiers::none());
    settle(&root, cx);
    assert!(cx.debug_bounds(CARD).is_some());
}
