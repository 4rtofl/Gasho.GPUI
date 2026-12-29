// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A field with text read from right to left, and on screens read from there (4rtofl/Gasho.Epic#1310).

use std::sync::Arc;

use gasho_gpui::i18n::{ARABIC, use_language_on_this_thread};
use gpui::{TestAppContext, TestDispatcher, VisualTestContext};

use super::*;
use crate::ui::detail::layer_tests::Written;

const WIDTH: Pixels = px(400.);

/// The window's text laid out as a platform does, not in the order of the text.
fn app() -> TestAppContext {
    TestAppContext::build_with_text_system(TestDispatcher::new(0), None, Arc::new(Written::default()))
}

/// The message box alone on an Arabic screen, `text` in it and its cursor at `cursor`.
fn prompt<'a>(
    app: &'a mut TestAppContext,
    text: &str,
    cursor: usize,
) -> (Entity<TextInput>, &'a mut VisualTestContext) {
    use_language_on_this_thread(&ARABIC);
    let (field, cx) = app.add_window_view(|window, cx| {
        window.set_layout_direction(reading::direction());
        let mut field = TextInput::new(true, "", "", cx).prompt();
        field.set_markdown(true, cx);
        field
    });
    cx.simulate_resize(size(WIDTH, px(600.)));
    let focus = field.read_with(cx, |field, _| field.focus.clone());
    cx.update(|window, cx| window.focus(&focus, cx));
    field.update(cx, |field, cx| field.set_text_at(text, cursor, cx));
    redraw(&field, cx);
    (field, cx)
}

fn redraw(field: &Entity<TextInput>, cx: &mut VisualTestContext) {
    for _ in 0..2 {
        field.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }
}

fn press(field: &Entity<TextInput>, cx: &mut VisualTestContext, key: &str) {
    cx.simulate_keystrokes(key);
    redraw(field, cx);
}

/// Where the screen shows the cursor were it at `offset`: how far from its left, and on which row.
fn shown_at(field: &Entity<TextInput>, cx: &mut VisualTestContext, offset: Option<usize>) -> (f32, usize) {
    field.read_with(cx, |field, _| {
        let layout = field.layout.as_ref().expect("the field is drawn");
        let (at, row) = match offset {
            Some(offset) => layout.position_with_row(offset, None),
            None => layout.position_with_row(field.buffer.cursor(), field.visual_line),
        };
        let at = layout.flow.map.point_in(HorizontalMap::default(), layout.origin + at);
        (at.x.into(), row)
    })
}

fn cursor(field: &Entity<TextInput>, cx: &mut VisualTestContext) -> usize {
    field.read_with(cx, |field, _| field.buffer.cursor())
}

// The cursor waits at the right, and goes to the left of each letter typed.
#[test]
fn arabic_is_typed_from_the_right() {
    let mut app = app();
    let (field, cx) = prompt(&mut app, "", 0);
    let (mut from, _) = shown_at(&field, cx, None);
    assert!(from > f32::from(WIDTH) * 0.9, "{from}");
    for letter in ["س", "ل", "ا", "م"] {
        cx.simulate_input(letter);
        redraw(&field, cx);
        let (at, _) = shown_at(&field, cx, None);
        assert!(at < from, "from {from} to {at} for {letter}");
        from = at;
    }
}

// The cursor goes where the key points through letters read either way, and from the end of a row to the next one.
#[test]
fn the_arrow_keys_go_as_what_shows_does() {
    let text = "سلام Claude 5 سلام\nسلام";
    let mut app = app();
    let (field, cx) = prompt(&mut app, text, 0);
    for (key, sign, end) in [("left", -1., text.len()), ("right", 1., 0)] {
        let (mut from, mut row) = shown_at(&field, cx, None);
        let mut presses = 0;
        while cursor(&field, cx) != end {
            press(&field, cx, key);
            let (at, on) = shown_at(&field, cx, None);
            if on == row {
                assert!((at - from) * sign > 0., "{key} from {from} to {at}");
            } else {
                assert_eq!(on.abs_diff(row), 1);
            }
            (from, row) = (at, on);
            presses += 1;
            assert!(presses < 40, "{key} gets nowhere at {}", cursor(&field, cx));
        }
        press(&field, cx, key);
        assert_eq!(cursor(&field, cx), end, "no further");
    }
}

// A line longer than the field: its rows one after the other, and Home and End to the ends of one.
#[test]
fn the_arrow_keys_go_through_the_rows_of_a_wrapped_line() {
    let text = "سلام ".repeat(30);
    let mut app = app();
    let (field, cx) = prompt(&mut app, &text, 0);
    let mut rows = vec![0];
    for _ in 0..400 {
        press(&field, cx, "left");
        let (_, row) = shown_at(&field, cx, None);
        if rows.last() != Some(&row) {
            rows.push(row);
        }
    }
    assert_eq!(cursor(&field, cx), text.len());
    assert!(rows.len() > 2 && rows.is_sorted(), "{rows:?}");

    press(&field, cx, "home");
    let (start, row) = shown_at(&field, cx, None);
    press(&field, cx, "end");
    let (end, same) = shown_at(&field, cx, None);
    assert_eq!(row, same);
    assert!(end < start, "a row ends at its left: {start}, {end}");
}

// → and ← from what is selected, to its end on that side.
#[test]
fn an_arrow_key_leaves_the_selection_on_its_side() {
    let text = "سلام";
    let mut app = app();
    for (key, to) in [("left", text.len()), ("right", 0)] {
        let (field, cx) = prompt(&mut app, text, 0);
        field.update(cx, |field, cx| field.select_all(cx));
        redraw(&field, cx);
        press(&field, cx, key);
        assert_eq!(cursor(&field, cx), to, "{key}");
    }
}

// What starts in a language read from left to right is drawn so, as a browser's `dir="auto"`, and the mouse finds its
// letters there.
#[test]
fn english_starts_at_the_left_on_an_arabic_screen() {
    let mut app = app();
    let (field, cx) = prompt(&mut app, "Claude Code", 0);
    let (start, _) = shown_at(&field, cx, None);
    assert!(start < f32::from(WIDTH) * 0.1, "{start}");
    for offset in [6, 2] {
        let (x, _) = shown_at(&field, cx, Some(offset));
        let y = field.read_with(cx, |field, _| field.layout.as_ref().unwrap().origin.y + px(5.));
        cx.simulate_click(point(px(x + 1.), y), Modifiers::none());
        redraw(&field, cx);
        assert_eq!(cursor(&field, cx), offset);
    }
}

// Code in an Arabic message keeps its indents at the left.
#[test]
fn a_code_block_in_an_arabic_message_goes_from_left_to_right() {
    let text = "سلام\n```\n  let a;\n```\nسلام";
    let code = text.find("  let").unwrap();
    let mut app = app();
    let (field, cx) = prompt(&mut app, text, code);
    let (start, row) = shown_at(&field, cx, Some(code));
    let (end, same) = shown_at(&field, cx, Some(code + "  let a;".len()));
    assert_eq!(row, same);
    assert!(start < end, "{start}, {end}");
    assert!(start < f32::from(WIDTH) * 0.1, "{start}");
    press(&field, cx, "right");
    assert_eq!(cursor(&field, cx), code + 1);
}

// A field of code starts at the left whatever is in it, but for what an empty one says of itself.
#[test]
fn a_field_of_code_goes_from_left_to_right() {
    use_language_on_this_thread(&ARABIC);
    let app = app();
    app.update(|cx| {
        let stays = |field: TextInput| field.stays_left_to_right();
        cx.new(|cx| {
            assert!(stays(TextInput::new(false, "200000", "", cx).mono()));
            assert!(stays(TextInput::new(false, "", "200000", cx).mono()));
            assert!(stays(TextInput::new(false, "", "feat/", cx)));
            assert!(!stays(TextInput::new(false, "", "بحث", cx).font_mono()));
            assert!(!stays(TextInput::new(false, "", "", cx)));
            assert!(!stays(TextInput::new(false, "سلام Claude", "", cx)));
            TextInput::new(false, "", "", cx)
        });
    });
}
