// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The settings as a view of their own (4rtofl/Gasho.Epic#1884): what is done in them draws neither the rest of the
//! window's state nor the conversation again, and they keep where they are scrolled to and their focus. Gasho's are a
//! screen, and Gasho Canary's a dialog over the one shown.

use std::time::Duration;

use gpui::{
    Entity, EntityInputHandler, Focusable, Modifiers, Pixels, Point, ScrollDelta, ScrollEvent, TestAppContext,
    VisualTestContext, point, px, size,
};
use serde_json::{Value, json};

use super::super::parts::drawn;
use super::super::test_hub::ws_hub;
use super::super::tests::connect_for_test;
use super::screen_tests::{at, machine, redraw, screen, show};
use super::*;

/// What the settings keep.
fn page<'a>(root: &Root, cx: &'a App) -> &'a Settings {
    root.settings_page(cx)
}

/// The settings at 「サイドバー」, with the headings h1 (進行中) and h2 (レビュー待ち).
fn at_headings(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    let server = json!({"version": "1.0.0", "homeNotificationKinds": ["waiting"], "headings": [
        {"id": "h1", "title": "進行中"}, {"id": "h2", "title": "レビュー待ち"}
    ]});
    let (root, cx) = screen(app, server, machine(&[], &json!([])));
    show(&root, cx, Category::Sidebar);
    root.read_with(cx, |root, cx| page(root, cx).scroll.scroll_to_bottom());
    redraw(&root, cx);
    (root, cx)
}

/// The settings at 「プラグイン」, with one that has a setting.
fn at_plugins(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = screen(app, json!({"version": "1.0.0"}), machine(&[], &json!([])));
    root.update(cx, |root, _| {
        live(root).machines.plugins = serde_json::from_value(json!([{"id": "github", "enabled": true, "manifest": {
            "name": "GitHub", "version": "1.0.0",
            "settings": {"notify": {"label": "通知", "scope": "server", "type": "boolean"}}}}]))
        .expect("a plugin");
    });
    show(&root, cx, Category::Plugins);
    (root, cx)
}

fn live(root: &mut Root) -> &mut Live {
    let Screen::Connected(live) = &mut root.screen else {
        unreachable!("the tests' window is connected")
    };
    live
}

/// gasho-hub, which hears `kinds`.
fn connect(
    root: &Entity<Root>,
    cx: &mut VisualTestContext,
    kinds: &'static [&'static str],
) -> impl Fn() -> Value + use<> {
    let (url, next) = ws_hub(kinds);
    root.update(cx, |root, cx| connect_for_test(root, &url, cx));
    redraw(root, cx);
    next
}

/// How many times the window's state and the conversation were drawn.
fn drawn_times(root: &Entity<Root>, cx: &mut VisualTestContext) -> (usize, usize) {
    let conversation = root.read_with(cx, |root, _| root.parts.conversation.entity_id());
    (drawn::times(root.entity_id()), drawn::times(conversation))
}

/// How many times each was drawn again as `act` was done.
fn drawn_by(
    root: &Entity<Root>,
    cx: &mut VisualTestContext,
    act: impl FnOnce(&mut VisualTestContext),
) -> (usize, usize) {
    let before = drawn_times(root, cx);
    act(cx);
    cx.run_until_parked();
    let after = drawn_times(root, cx);
    (after.0 - before.0, after.1 - before.1)
}

fn move_to(cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_mouse_move(at, None, Modifiers::none());
}

fn focused(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
    cx.update(|window, cx| root.read(cx).focus_described(window, cx))
}

/// The field pressed in at `selector`, and whether it is one of the window's.
fn pressed_field(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &str) -> (Entity<TextInput>, bool) {
    let field = at(cx, selector).center();
    cx.simulate_click(field, Modifiers::none());
    redraw(root, cx);
    cx.update(|window, cx| {
        let root = root.read(cx);
        let focused = |field: &Entity<TextInput>| field.focus_handle(cx).is_focused(window);
        let own = root.own_fields(cx).any(focused);
        let mut fields = root.own_fields(cx).chain(root.additional_fields(cx));
        let field = fields.find(|field| focused(field)).cloned();
        (field.unwrap_or_else(|| panic!("{selector} takes the focus")), own)
    })
}

// 完了の条件 2.
#[gpui::test]
fn the_pointer_over_the_settings_draws_only_them(app: &mut TestAppContext) {
    let (root, cx) = at_headings(app);
    let name = at(cx, "heading-name-h2");
    move_to(cx, name.center());
    cx.run_until_parked();
    for (at, part) in [
        (
            point(name.right() + px(20.), name.center().y),
            "the button that moves one",
        ),
        (name.center(), "its name"),
    ] {
        let drawn = drawn_by(&root, cx, |cx| move_to(cx, at));
        assert_eq!(drawn, (0, 0), "over {part}");
    }
}

// 完了の条件 2.
#[gpui::test]
fn scrolling_the_settings_draws_only_them_and_they_stay_scrolled(app: &mut TestAppContext) {
    let (root, cx) = screen(app, json!({"version": "1.0.0"}), machine(&[], &json!([])));
    cx.simulate_resize(size(px(1280.), px(300.)));
    show(&root, cx, Category::Display);
    let from = at(cx, "chat-text-smaller");
    let over = root.read_with(cx, |root, cx| page(root, cx).scroll.bounds().center());
    move_to(cx, over);
    cx.run_until_parked();
    let drawn = drawn_by(&root, cx, |cx| {
        cx.simulate_event(ScrollEvent {
            position: over,
            delta: ScrollDelta::Pixels(point(px(0.), px(-30.))),
            ..Default::default()
        });
    });
    assert_eq!(drawn, (0, 0));
    let scrolled = from.top() - px(30.);
    assert_eq!(at(cx, "chat-text-smaller").top(), scrolled);
    redraw(&root, cx);
    assert_eq!(
        at(cx, "chat-text-smaller").top(),
        scrolled,
        "the window's state drawn again"
    );
}

// 完了の条件 2: what only the settings show, changed by a press.
#[gpui::test]
fn a_plugin_s_section_opened_draws_only_the_settings(app: &mut TestAppContext) {
    let (root, cx) = at_plugins(app);
    let folded = at(cx, "plugin-settings-github").size.height;
    let drawn = drawn_by(&root, cx, |cx| {
        root.update(cx, |root, cx| root.toggle_plugin_section("github", cx));
    });
    redraw(&root, cx);
    assert!(at(cx, "plugin-settings-github").size.height > folded);
    assert_eq!(drawn, (0, 0));
}

// 完了の条件 2: said for 2 seconds, and no longer.
#[gpui::test]
fn the_versions_copied_draw_only_the_settings(app: &mut TestAppContext) {
    let (root, cx) = screen(app, json!({"version": "1.0.0"}), machine(&[], &json!([])));
    show(&root, cx, Category::About);
    let said = |cx: &mut VisualTestContext| root.read_with(cx, |root, cx| page(root, cx).copied.is_some());
    let drawn = drawn_by(&root, cx, |cx| {
        root.update(cx, |root, cx| root.copy_versions("1.0.0".into(), cx));
    });
    assert!(said(cx));
    assert_eq!(drawn, (0, 0), "copied");
    let drawn = drawn_by(&root, cx, |cx| cx.executor().advance_clock(Duration::from_secs(3)));
    assert!(!said(cx));
    assert_eq!(drawn, (0, 0), "no longer said");
}

// 完了の条件 2: what was sent and is not answered in time.
#[gpui::test]
fn a_change_sent_and_not_answered_draws_only_the_settings(app: &mut TestAppContext) {
    let (root, cx) = at_headings(app);
    let next = connect(
        &root,
        cx,
        &["heading.move", "homeNotificationKinds.set", "defaultModel.set"],
    );
    type Change = fn(&mut Root, &mut Context<Root>);
    type Said = fn(&Settings) -> bool;
    let changes: [(&str, Change, Said); 3] = [
        (
            "heading.move",
            |root, cx| root.move_heading("h2", -1, cx),
            |settings| settings.headings.error.is_some(),
        ),
        (
            "homeNotificationKinds.set",
            |root, cx| root.set_home_kind("waiting", false, cx),
            |settings| settings.home_kinds.error.is_some(),
        ),
        (
            "defaultModel.set",
            |root, cx| root.set_default(Section::Model, Some("opus"), cx),
            |settings| settings.model.error.is_some(),
        ),
    ];
    for (kind, change, said) in changes {
        let drawn = drawn_by(&root, cx, |cx| root.update(cx, change));
        assert_eq!(next()["type"], kind);
        assert_eq!(drawn, (0, 0), "{kind} sent");
        let drawn = drawn_by(&root, cx, |cx| {
            cx.executor().advance_clock(SETTINGS_TIMEOUT + Duration::from_secs(1));
        });
        assert!(root.read_with(cx, |root, cx| said(page(root, cx))), "{kind} says so");
        assert_eq!(drawn, (0, 0), "{kind} not answered");
    }
}

// 完了の条件 2: the frames of a row dragged are the settings' alone.
#[cfg(feature = "canary")]
#[gpui::test]
fn an_item_of_the_sidebar_dragged_draws_only_the_settings(app: &mut TestAppContext) {
    use gpui::MouseButton;

    let server = json!({"version": "1.0.0", "sidebarItems": {"order": [], "hidden": []}});
    let (root, cx) = screen(app, server, machine(&[], &json!([])));
    show(&root, cx, Category::Sidebar);
    let row = at(cx, "sidebar-item-home").center();
    let held = |cx: &mut VisualTestContext, at| cx.simulate_mouse_move(at, Some(MouseButton::Left), Modifiers::none());
    cx.simulate_mouse_down(row, MouseButton::Left, Modifiers::none());
    held(cx, row + point(px(0.), px(10.)));
    cx.run_until_parked();
    let drawn = drawn_by(&root, cx, |cx| held(cx, row + point(px(0.), px(20.))));
    let dragging = root.read_with(cx, |root, cx| page(root, cx).items.sort.order(&()).is_some());
    assert!(dragging, "the row follows the pointer");
    assert_eq!(drawn, (0, 0));
}

// 完了の条件 1, 2: the fields are the settings' own, and typing in one draws them alone.
#[gpui::test]
fn a_heading_is_typed_in_none_of_the_window_s_fields_and_draws_only_the_settings(app: &mut TestAppContext) {
    let (root, cx) = at_headings(app);
    for selector in ["heading-new", "heading-name-h1"] {
        let (field, own) = pressed_field(&root, cx, selector);
        assert!(!own, "{selector}: it is one of Root's fields");
        // gpui draws the whole window again as the keys are taken up after the pointer.
        cx.simulate_input("a");
        cx.simulate_keystrokes("ctrl-a");
        let drawn = drawn_by(&root, cx, |cx| cx.simulate_input("b"));
        assert_eq!(
            field.read_with(cx, |field, _| field.text().to_owned()),
            "b",
            "{selector}"
        );
        assert_eq!(drawn, (0, 0), "{selector}");
    }
}

// 完了の条件 1: 「設定を探す」, in the sidebar or in the dialog.
#[gpui::test]
fn the_settings_are_searched_in_none_of_the_window_s_fields(app: &mut TestAppContext) {
    let (root, cx) = at_headings(app);
    let (field, own) = pressed_field(&root, cx, "search-bar");
    assert!(!own, "it is one of Root's fields");
    cx.simulate_input("通知");
    assert_eq!(field.read_with(cx, |field, _| field.text().to_owned()), "通知");
}

// Drawn from gpui's cache, the settings miss nothing of the window's state they are drawn from.
#[gpui::test]
fn the_settings_are_drawn_again_with_what_they_are_drawn_from(app: &mut TestAppContext) {
    let (root, cx) = at_headings(app);
    assert!(cx.debug_bounds("heading-name-h3").is_none());
    root.update(cx, |root, cx| {
        let server = json!({"version": "1.0.0", "headings": [{"id": "h3", "title": "保留"}]});
        live(root).machines.server = Some(serde_json::from_value(server).expect("a server"));
        cx.notify();
    });
    cx.run_until_parked();
    at(cx, "heading-name-h3");
}

// 完了の条件 2: gasho-web's focus, which stays on the control as the settings are drawn again.
#[gpui::test]
fn the_focus_stays_on_a_heading_s_button_as_the_settings_are_drawn_again(app: &mut TestAppContext) {
    let (root, cx) = at_headings(app);
    let next = connect(&root, cx, &["heading.move"]);
    let button = "settings:heading-up-h2";
    let stop = root.read_with(cx, |root, cx| page(root, cx).stops.get("heading-up-h2", cx));
    cx.update(|window, cx| window.focus(&stop, cx));
    cx.run_until_parked();
    assert_eq!(focused(&root, cx), button);
    let name = at(cx, "heading-name-h1").center();
    move_to(cx, name);
    cx.run_until_parked();
    assert_eq!(focused(&root, cx), button, "the settings drawn again");
    redraw(&root, cx);
    assert_eq!(focused(&root, cx), button, "the window's state drawn again");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(next()["id"], "h2", "Enter presses it");
    assert_eq!(focused(&root, cx), button, "once Enter pressed it");
}

// What the IME converts takes the keys first: Esc reaches neither the name nor the settings.
#[gpui::test]
fn the_keys_of_a_heading_being_converted_do_not_reach_the_settings(app: &mut TestAppContext) {
    let (root, cx) = at_headings(app);
    let (field, _) = pressed_field(&root, cx, "heading-name-h1");
    cx.update(|window, cx| {
        field.update(cx, |field, cx| {
            field.replace_and_mark_text_in_range(Some(0..3), "しんこう", None, window, cx);
        });
    });
    cx.simulate_keystrokes("escape");
    let text = |cx: &mut VisualTestContext| field.read_with(cx, |field, _| field.text().to_owned());
    assert_eq!(text(cx), "しんこう", "Esc is the IME's");
    cx.update(|window, cx| field.update(cx, |field, cx| field.unmark_text(window, cx)));
    cx.simulate_keystrokes("escape");
    assert_eq!(text(cx), "進行中", "converted, Esc gives the name back");
}

// The connection lost, the settings stay and say so of what was sent; signed out, they are no longer drawn, and are
// afresh for who signs in next.
#[gpui::test]
fn the_settings_outlive_a_lost_connection_and_not_a_sign_out(app: &mut TestAppContext) {
    let (root, cx) = at_headings(app);
    let next = connect(&root, cx, &["heading.move"]);
    root.update(cx, |root, cx| root.move_heading("h2", -1, cx));
    next();
    root.update(cx, |root, cx| {
        root.ws_event(gasho_gpui::ws::Event::Reconnecting { error: "lost".into() }, cx);
    });
    redraw(&root, cx);
    at(cx, "heading-name-h1");
    let (pending, error) = root.read_with(cx, |root, cx| {
        let headings = &page(root, cx).headings;
        (headings.pending.len(), headings.error.clone())
    });
    assert_eq!(pending, 0);
    assert!(error.is_some_and(|error| error.contains(&*result_lost())));
    root.update(cx, |root, cx| {
        root.ws_event(gasho_gpui::ws::Event::Unauthorized, cx);
        cx.notify();
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("heading-name-h1").is_none());
}

#[gpui::test]
#[ignore = "run with --nocapture for timings"]
fn profile_the_pointer_over_the_settings(app: &mut TestAppContext) {
    let (root, cx) = at_headings(app);
    cx.simulate_resize(size(px(1280.), px(900.)));
    root.update(cx, |root, cx| {
        let mut list = live(root).machines.list.to_vec();
        list[0].sessions = (0..500)
            .map(|i| gasho_gpui::state::SessionInfo {
                session_id: format!("s{i}"),
                cwd: format!("/worktrees/{i}"),
                managed: true,
                ..Default::default()
            })
            .collect();
        live(root).machines.list = list.into();
        cx.notify();
    });
    cx.run_until_parked();
    let name = at(cx, "heading-name-h2");
    let over = [name.center(), point(name.right() + px(20.), name.center().y)];
    let mut times: Vec<u128> = Vec::new();
    let drawn = drawn_by(&root, cx, |cx| {
        for i in 0..60 {
            let start = std::time::Instant::now();
            move_to(cx, over[i % 2]);
            cx.run_until_parked();
            times.push(start.elapsed().as_micros());
        }
    });
    times.sort_unstable();
    eprintln!(
        "the pointer moved: median {} µs, 95% {} µs, draws {drawn:?}",
        times[30], times[57]
    );
}
