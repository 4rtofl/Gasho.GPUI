// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The keys of the dropdown of the "+N" of the sidebar's Reactions (gasho-web's `MoreReactions`, Radix's
//! `DropdownMenu`).

use gpui::{Bounds, Entity, Modifiers, MouseButton, Pixels, TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};

use super::super::{INPUT, Root, Route, Screen, parts::window_for_test, tests::root_for_test};
use super::{Pane, STACK_MAX};

/// The session s1 beside a sidebar with `count` Reactions, which ran in the order a0, a1, …, the keys in the message
/// box.
fn window(app: &mut TestAppContext, count: usize) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let Screen::Connected(live) = &mut root.screen else {
            panic!("expected connected screen");
        };
        let automations: Vec<Value> = (0..count)
            .map(|i| {
                json!({"id": format!("a{i}"), "name": format!("r{i}"), "enabled": true,
                    "lastRunAt": 1_796_447_040_000_f64 - i as f64 * 60_000., "trigger": {"type": "schedule", "at": "09:00"}})
            })
            .collect();
        live.machines.list = serde_json::from_value(json!([{
            "id": "m1", "name": "box", "connected": true, "canAutomations": true, "canReactions": true,
            "sessions": [{"sessionId": "s1", "cwd": "/repo", "status": "idle", "managed": true}],
            "automations": automations
        }]))
        .unwrap();
        live.machines.received = true;
        root.sync_reactions(cx);
        root
    });
    cx.simulate_resize(size(px(1280.), px(900.)));
    let message = root.read_with(cx, |root, cx| root.focus(INPUT, cx));
    cx.update(|window, cx| {
        window.activate_window();
        window.focus(&message, cx);
    });
    redraw(&root, cx);
    (root, cx)
}

fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..2 {
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }
}

fn press(root: &Entity<Root>, cx: &mut VisualTestContext, key: &str) {
    cx.simulate_keystrokes(key);
    redraw(root, cx);
}

fn drawn(cx: &mut VisualTestContext, selector: &str) -> Option<Bounds<Pixels>> {
    cx.debug_bounds(selector.to_owned().leak())
}

/// The row lit, of the open dropdown.
fn lit(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<usize> {
    root.read_with(cx, |root, _| {
        assert!(root.reactions.more_open, "the dropdown is open");
        root.reactions.more_highlight
    })
}

fn open(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| root.toggle_reactions_more(cx));
    redraw(root, cx);
}

// The parent's case: 「＋N」 pressed, ↑↓, Home and End light its rows, and nothing goes in the message box behind it.
// Enter and Space open the Reaction lit.
#[gpui::test]
fn the_keys_go_through_the_reactions_behind_the_count_and_open_the_one_lit(app: &mut TestAppContext) {
    let (root, cx) = window(app, STACK_MAX + 3);
    let more = drawn(cx, "reactions-more").expect("the count is drawn").center();
    cx.simulate_mouse_down(more, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(more, MouseButton::Left, Modifiers::none());
    redraw(&root, cx);
    assert!(drawn(cx, "reactions-more-menu").is_some());
    assert_eq!(lit(&root, cx), None);
    press(&root, cx, "enter");
    assert_eq!(lit(&root, cx), None, "with none lit, Enter opens none");
    for (key, row) in [
        ("down", 0),
        ("down", 1),
        ("end", 2),
        ("down", 2),
        ("home", 0),
        ("up", 0),
        ("down", 1),
    ] {
        press(&root, cx, key);
        assert_eq!(lit(&root, cx), Some(row), "{key}");
    }
    cx.simulate_input("a");
    assert_eq!(root.read_with(cx, |root, cx| root.value(INPUT, cx)), "");

    for (key, opened) in [("enter", "a6"), ("space", "a5")] {
        if key == "space" {
            open(&root, cx);
            press(&root, cx, "down");
        }
        press(&root, cx, key);
        root.read_with(cx, |root, _| {
            assert!(!root.reactions.more_open, "{key} closes it");
            let Screen::Connected(live) = &root.screen else {
                panic!("expected connected screen");
            };
            assert_eq!(live.route, Route::Automations);
            let pane = Pane::Chat {
                machine: "m1".into(),
                id: opened.into(),
            };
            assert_eq!(root.reactions.pane, pane, "{key}");
        });
    }
}

// Radix gives the focus back as its menu closes: Esc goes back to the message box, where what is typed goes in again.
#[gpui::test]
fn esc_closes_the_reactions_behind_the_count_and_gives_the_focus_back(app: &mut TestAppContext) {
    let (root, cx) = window(app, STACK_MAX + 3);
    let in_box = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        cx.update(|window, cx| root.read(cx).focus(INPUT, cx).is_focused(window))
    };
    assert!(in_box(&root, cx));
    open(&root, cx);
    assert!(!in_box(&root, cx), "it takes the keys");
    press(&root, cx, "down");
    press(&root, cx, "escape");
    assert!(root.read_with(cx, |root, _| !root.reactions.more_open));
    assert!(in_box(&root, cx));
    cx.simulate_input("a");
    assert_eq!(root.read_with(cx, |root, cx| root.value(INPUT, cx)), "a");
}

// More than the dropdown shows at once: the row the keys come to is scrolled into view, and it opens at its top again.
#[gpui::test]
fn the_row_lit_by_the_keys_is_scrolled_into_view(app: &mut TestAppContext) {
    let (root, cx) = window(app, STACK_MAX + 20);
    open(&root, cx);
    let row = |cx: &mut VisualTestContext, id: &str| {
        let row = drawn(cx, &format!("reactions-more-{}", super::key("m1", id))).expect("the row is laid out");
        let menu = drawn(cx, "reactions-more-menu").expect("the dropdown is drawn");
        row.top() >= menu.top() && row.bottom() <= menu.bottom()
    };
    assert!(!row(cx, "a24"), "the last is out of view");
    press(&root, cx, "end");
    assert!(row(cx, "a24"));
    press(&root, cx, "home");
    assert!(row(cx, "a5"));
    press(&root, cx, "end");
    press(&root, cx, "escape");
    open(&root, cx);
    assert!(row(cx, "a5"), "at its top");
}
