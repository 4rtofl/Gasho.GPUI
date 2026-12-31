// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Picking the text of a file shown in the panel: its Markdown drawn, and its lines.

use gpui::{Modifiers, TestAppContext, VisualTestContext, point, size};
use serde_json::json;

use super::super::parts::window_for_test;
use super::super::tests::root_for_test;
use super::*;

/// A window 1400px wide and 900px high on the file `path` of the session s1, whose text is `text`.
fn window<'a>(app: &'a mut TestAppContext, path: &str, text: &str) -> (Entity<Root>, &'a mut VisualTestContext) {
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = serde_json::from_value(json!([{
            "id": "m1", "name": "box", "connected": true,
            "sessions": [{"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"}]
        }]))
        .expect("a machine");
        root
    });
    cx.simulate_resize(size(px(1400.), px(900.)));
    let file = serde_json::from_value(json!({
        "path": path, "size": text.len(), "mtime": 0, "writable": true, "hash": "h1", "text": text
    }))
    .expect("a file");
    root.update(cx, |root, cx| {
        root.open_file(path.into(), cx);
        root.dock.update(cx, |dock, cx| dock.panel_file_received(file, cx));
    });
    for _ in 0..2 {
        cx.executor().advance_clock(std::time::Duration::from_secs(1));
        redraw(&root, cx);
    }
    (root, cx)
}

fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
}

/// What Ctrl+C copies.
fn copy(cx: &mut VisualTestContext) -> String {
    cx.write_to_clipboard(ClipboardItem::new_string(String::new()));
    cx.simulate_keystrokes("ctrl-c");
    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    copied.expect("a text")
}

/// Where the byte `at` of the line `line` is drawn, halfway down it.
#[track_caller]
fn place(root: &Entity<Root>, cx: &mut VisualTestContext, line: usize, at: usize) -> gpui::Point<Pixels> {
    root.read_with(cx, |root, cx| root.dock.read(cx).files.pick.place_in(line, at))
        .unwrap_or_else(|| panic!("line {line} is drawn"))
}

/// A press of the `clicks`th click at `at`, let go of.
fn click(cx: &mut VisualTestContext, at: gpui::Point<Pixels>, clicks: usize) {
    press(cx, at, clicks);
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
}

fn press(cx: &mut VisualTestContext, at: gpui::Point<Pixels>, clicks: usize) {
    cx.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position: at,
        modifiers: Modifiers::none(),
        click_count: clicks,
        first_mouse: false,
    });
}

#[test]
fn a_file_s_markdown_is_picked_and_copied_and_its_links_open() {
    let mut app = TestAppContext::single();
    let text = "# 見出し\n\n本文の段落。\n\n[続きの頁](https://a.example/next)";
    let (root, cx) = window(&mut app, "docs/notes.md", text);
    let picks = root.read_with(cx, |root, cx| root.dock.read(cx).files.picks.clone());
    let place = |text: &str, at: usize| {
        (picks.place_in(text, at)).unwrap_or_else(|| panic!("no piece {text:?} in {:?}", picks.pieces()))
    };
    let (from, to) = (place("見出し", 0), place("本文の段落。", "本文の段落。".len()));
    cx.simulate_mouse_move(from, None, Modifiers::none());
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    assert_eq!(copy(cx), "見出し\n本文の段落。");

    cx.simulate_click(place("続きの頁", "続き".len()), Modifiers::none());
    assert_eq!(cx.opened_url().as_deref(), Some("https://a.example/next"));

    // Shown as its text, nothing of what was drawn is picked.
    click(cx, from, 2);
    assert!(picks.text().is_some());
    root.update(cx, |root, cx| root.set_file_source(true, cx));
    cx.run_until_parked();
    assert_eq!(
        root.read_with(cx, |root, cx| root.dock.read(cx).files.picked_text()),
        None
    );
}

#[test]
fn two_clicks_pick_a_word_of_a_file_s_text_and_three_a_line() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, "src/a.rs", "let answer = 42;\n    次の行\nend");
    let at = place(&root, cx, 0, "let ans".len());
    click(cx, at, 1);
    click(cx, at, 2);
    assert_eq!(copy(cx), "answer");
    press(cx, at, 3);
    assert_eq!(copy(cx), "let answer = 42;\n");

    // Dragged from there, by lines.
    let next = place(&root, cx, 1, 5);
    cx.simulate_mouse_move(next, Some(MouseButton::Left), Modifiers::none());
    cx.simulate_mouse_up(next, MouseButton::Left, Modifiers::none());
    assert_eq!(copy(cx), "let answer = 42;\n    次の行\n");

    // The last line has no line break to take.
    let last = place(&root, cx, 2, 1);
    click(cx, last, 3);
    assert_eq!(copy(cx), "end");
}

// 4rtofl/Gasho.Epic#1310.
#[test]
fn a_file_s_text_is_from_left_to_right_where_the_language_is_read_from_the_right() {
    let drawn = |cx: &mut VisualTestContext| cx.debug_bounds("panel-file-text").expect("the text is drawn");
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, "src/a.rs", "let first = second;");
    let (ground, word) = (drawn(cx), place(&root, cx, 0, "let fir".len()));

    gasho_gpui::i18n::use_language_on_this_thread(&gasho_gpui::i18n::ARABIC);
    let mut app = TestAppContext::single();
    let (_root, cx) = window(&mut app, "src/a.rs", "let first = second;");
    let turned = drawn(cx);
    assert!(turned.right() < px(700.), "in the panel on the left: {turned:?}");
    // As far from the left of the text as on the other screens.
    let at = point(turned.left() + (word.x - ground.left()), word.y);
    click(cx, at, 2);
    assert_eq!(copy(cx), "first");
}

#[test]
fn a_drag_past_the_foot_of_a_file_s_text_scrolls_it_and_picks_on() {
    let mut app = TestAppContext::single();
    let text: Vec<String> = (1..=300).map(|i| format!("{i} 行目")).collect();
    let (root, cx) = window(&mut app, "log.txt", &text.join("\n"));
    let scroll = root.read_with(cx, |root, cx| root.dock.read(cx).files.scroll.clone());
    let from = place(&root, cx, 2, 0);
    let foot = point(from.x, scroll.bounds().bottom() + px(30.));

    // The press alone, however near the edge, scrolls nothing.
    let edge = point(from.x, scroll.bounds().bottom() - px(4.));
    press(cx, edge, 1);
    redraw(&root, cx);
    cx.simulate_mouse_up(edge, MouseButton::Left, Modifiers::none());
    assert_eq!(scroll.offset().y, px(0.));

    let last = |cx: &mut VisualTestContext| {
        root.read_with(cx, |root, cx| {
            root.dock.read(cx).files.pick.ends.expect("a pick").1.piece
        })
    };
    press(cx, from, 1);
    cx.simulate_mouse_move(foot, Some(MouseButton::Left), Modifiers::none());
    redraw(&root, cx);
    let (scrolled, picked) = (scroll.offset().y, last(cx));
    assert!(scrolled < px(0.), "down");
    redraw(&root, cx);
    redraw(&root, cx);
    assert!(scroll.offset().y < scrolled, "on at each frame");
    assert!(last(cx) > picked, "and the pick with it");

    cx.simulate_mouse_up(foot, MouseButton::Left, Modifiers::none());
    let scrolled = scroll.offset().y;
    redraw(&root, cx);
    assert_eq!(scroll.offset().y, scrolled, "until the button is let go");
    assert!(copy(cx).starts_with("3 行目\n4 行目\n"));
}
