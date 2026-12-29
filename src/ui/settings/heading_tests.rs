// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The names of the worktrees' headings, written over as gasho-web's fields (`components/heading-settings.tsx`), which
//! they are from the first.

use gpui::{Bounds, ClipboardItem, Entity, Modifiers, Pixels, TestAppContext, VisualTestContext, point, px};
use serde_json::json;

use super::super::anim::set_motion_reduced;
use super::super::test_hub::ws_hub;
use super::super::tests::{connect_for_test, root_for_test};
use super::super::{Root, Route, Screen, parts::window_for_test};
use super::{Category, SettingsField, heading_name_stop};

/// The settings at the headings h1 (進行中) and h2 (レビュー待ち), their fields as `Root::new` makes them.
fn screen(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let Screen::Connected(live) = &mut root.screen else {
            panic!("expected connected screen");
        };
        live.machines.server = Some(
            serde_json::from_value(json!({"version": "1.0.0", "headings": [
                {"id": "h1", "title": "進行中"}, {"id": "h2", "title": "レビュー待ち"}
            ]}))
            .unwrap(),
        );
        root.go(Route::Settings, cx);
        root.change_settings(cx, |settings| settings.nav.category = Some(Category::Sidebar));
        root
    });
    cx.update(|window, cx| {
        window.activate_window();
        set_motion_reduced(cx, true);
        root.update(cx, |root, cx| {
            // The tests' root is not told of what is typed, as `Root::new`'s is.
            for field in [SettingsField::HeadingNew, SettingsField::HeadingTitle] {
                let input = root.settings_field(field, cx);
                cx.subscribe_in(&input, window, move |root, _, event, window, cx| {
                    root.settings_field_event(field, event, window, cx)
                })
                .detach();
            }
            let title = root.settings_field_focus(SettingsField::HeadingTitle, cx);
            cx.on_blur(&title, window, |root, _, cx| root.save_heading_title(cx))
                .detach();
        });
    });
    cx.simulate_resize(gpui::size(px(1280.), px(2000.)));
    redraw(&root, cx);
    // They are last, under the edge of the dialog of Gasho Canary's settings.
    root.read_with(cx, |root, cx| root.settings_page(cx).scroll.scroll_to_bottom());
    redraw(&root, cx);
    (root, cx)
}

fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
}

fn press(root: &Entity<Root>, cx: &mut VisualTestContext, key: &str) {
    cx.simulate_keystrokes(key);
    redraw(root, cx);
}

/// The control the keys are at, by its id among the screen's.
fn stop(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<String> {
    cx.update(|window, cx| {
        root.read(cx)
            .settings_page(cx)
            .stops
            .focused_id(window)
            .map(|id| id.to_string())
    })
}

fn to_stop(root: &Entity<Root>, cx: &mut VisualTestContext, id: &str) {
    let id = id.to_owned();
    cx.update(|window, cx| {
        let focus = root.read(cx).settings_page(cx).stops.get(id, cx);
        window.focus(&focus, cx);
    });
    redraw(root, cx);
}

/// The heading whose name the keys write over.
fn writing(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<String> {
    cx.update(|window, cx| {
        let root = root.read(cx);
        let there = root
            .settings_field_focus(SettingsField::HeadingTitle, cx)
            .is_focused(window);
        root.settings_page(cx).renaming.clone().filter(|_| there)
    })
}

fn value(root: &Entity<Root>, cx: &mut VisualTestContext, field: SettingsField) -> String {
    root.read_with(cx, |root, cx| root.settings_field(field, cx).read(cx).text().to_owned())
}

fn name(cx: &mut VisualTestContext, id: &str) -> Bounds<Pixels> {
    cx.debug_bounds(format!("heading-name-{id}").leak())
        .unwrap_or_else(|| panic!("the name of {id} is not drawn"))
}

// Tab comes to a heading's name as to an `input`, all of it chosen: what is typed takes its place at once, and is kept
// as Tab leaves it. From the button before it, and back from the one after it.
#[test]
fn a_name_tab_comes_to_is_written_over_at_once() {
    let (url, next) = ws_hub(&["heading.rename"]);
    let mut app = TestAppContext::single();
    let (root, cx) = screen(&mut app);
    root.update(cx, |root, cx| connect_for_test(root, &url, cx));
    to_stop(&root, cx, "heading-remove-h1");
    press(&root, cx, "tab");
    assert_eq!(writing(&root, cx).as_deref(), Some("h2"));
    assert_eq!(value(&root, cx, SettingsField::HeadingTitle), "レビュー待ち");
    cx.simulate_input("review");
    assert_eq!(value(&root, cx, SettingsField::HeadingTitle), "review");

    press(&root, cx, "tab");
    assert_eq!(stop(&root, cx).as_deref(), Some("heading-up-h2"));
    let wire = next();
    assert_eq!((&wire["id"], &wire["title"]), (&json!("h2"), &json!("review")));

    press(&root, cx, "shift-tab");
    assert_eq!(writing(&root, cx).as_deref(), Some("h2"), "back to it");
    press(&root, cx, "shift-tab");
    assert_eq!(stop(&root, cx).as_deref(), Some("heading-remove-h1"));
}

// Enter keeps the name and leaves its field (`blur()`), which does not open again by itself: Tab goes on from it.
#[test]
fn enter_leaves_a_name_and_tab_goes_on_from_it() {
    let (url, next) = ws_hub(&["heading.rename"]);
    let mut app = TestAppContext::single();
    let (root, cx) = screen(&mut app);
    root.update(cx, |root, cx| connect_for_test(root, &url, cx));
    to_stop(&root, cx, "heading-remove-h1");
    press(&root, cx, "tab");
    cx.simulate_input("review");
    press(&root, cx, "enter");
    assert_eq!(next()["title"], "review");
    redraw(&root, cx);
    assert_eq!(writing(&root, cx), None);
    assert_eq!(stop(&root, cx), Some(heading_name_stop("h2")));
    press(&root, cx, "tab");
    assert_eq!(stop(&root, cx).as_deref(), Some("heading-up-h2"));
}

// Closing the settings leaves the field of the name being written, which keeps it, as leaving their page does.
#[cfg(feature = "canary")]
#[test]
fn closing_the_settings_keeps_the_name_being_written() {
    let (url, next) = ws_hub(&["heading.rename"]);
    let mut app = TestAppContext::single();
    let (root, cx) = screen(&mut app);
    root.update(cx, |root, cx| connect_for_test(root, &url, cx));
    to_stop(&root, cx, "heading-remove-h1");
    press(&root, cx, "tab");
    cx.simulate_input("review");
    let close = cx.debug_bounds("settings-modal-close").expect("the close button");
    cx.simulate_click(close.center(), Modifiers::none());
    redraw(&root, cx);
    assert!(cx.debug_bounds("settings-modal").is_none());
    let wire = next();
    assert_eq!((&wire["id"], &wire["title"]), (&json!("h2"), &json!("review")));
}

// `maxLength={80}`, in UTF-16 units, of a name and of the field that adds a heading: typed or pasted, no more go in.
#[gpui::test]
fn no_more_than_80_characters_go_in_a_name_nor_in_the_field_that_adds_one(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    for field in [SettingsField::HeadingTitle, SettingsField::HeadingNew] {
        if field == SettingsField::HeadingTitle {
            to_stop(&root, cx, "heading-remove-h1");
            press(&root, cx, "tab");
        } else {
            let focus = root.read_with(cx, |root, cx| root.settings_field_focus(field, cx));
            cx.update(|window, cx| window.focus(&focus, cx));
            redraw(&root, cx);
        }
        cx.simulate_input(&"a".repeat(85));
        assert_eq!(value(&root, cx, field), "a".repeat(80), "typed in {field:?}");
        cx.write_to_clipboard(ClipboardItem::new_string("😀".repeat(50)));
        cx.simulate_keystrokes("ctrl-a ctrl-v");
        assert_eq!(value(&root, cx, field), "😀".repeat(40), "pasted in {field:?}");
    }
}

// Pressed, a name is written over from where it was pressed, as an `input` is.
#[gpui::test]
fn a_name_pressed_has_its_cursor_where_it_was_pressed(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    for (from_left, typed) in [(px(11.), "x進行中"), (px(300.), "進行中x")] {
        let at = name(cx, "h1");
        cx.simulate_click(point(at.left() + from_left, at.center().y), Modifiers::none());
        redraw(&root, cx);
        redraw(&root, cx);
        assert_eq!(writing(&root, cx).as_deref(), Some("h1"));
        cx.simulate_input("x");
        assert_eq!(value(&root, cx, SettingsField::HeadingTitle), typed);
        // Left without keeping it.
        root.update(cx, |root, cx| root.cancel_heading_rename(cx));
        redraw(&root, cx);
    }
}
