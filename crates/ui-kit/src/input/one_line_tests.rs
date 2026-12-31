// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A field of one line with a text longer than it (4rtofl/Gasho.GPUI#1183): in one row, sent sideways as the cursor
//! goes, on screens read from the left and from the right.

use std::sync::Arc;

use gpui::{TestAppContext, TestDispatcher, VisualTestContext};

use super::*;
use crate::written::Written;

/// The windows of the two widths the field is seen at.
const WIDTHS: [f32; 2] = [390., 1500.];

/// A text, and whether the screen it is on is read from the right: read as the screen is, or the other way round.
const TEXTS: [(&str, bool); 4] = [
    ("日本語の長い題 with English ", false),
    ("سلام Claude سلام ", false),
    ("سلام Claude سلام ", true),
    ("Claude Code سلام ", true),
];

/// The window's text laid out as a platform does, not in the order of the text.
fn app() -> TestAppContext {
    TestAppContext::build_with_text_system(TestDispatcher::new(0), None, Arc::new(Written::default()))
}

/// A field alone in a window `width` across, with `text` in it and its cursor at the text's start.
fn field<'a>(
    app: &'a mut TestAppContext,
    width: f32,
    multiline: bool,
    text: &str,
    from_right: bool,
) -> (Entity<TextInput>, &'a mut VisualTestContext) {
    reading::read_from_right(from_right);
    let (field, cx) = app.add_window_view(|window, cx| {
        if from_right {
            window.set_layout_direction(LayoutDirection::RightToLeft);
        }
        TextInput::new(multiline, "", "", cx)
    });
    cx.simulate_resize(size(px(width), px(600.)));
    let focus = field.read_with(cx, |field, _| field.focus.clone());
    cx.update(|window, cx| window.focus(&focus, cx));
    put(&field, cx, text, 0);
    (field, cx)
}

fn put(field: &Entity<TextInput>, cx: &mut VisualTestContext, text: &str, cursor: usize) {
    field.update(cx, |field, cx| field.set_text_at(text, cursor, cx));
    redraw(field, cx);
}

fn redraw(field: &Entity<TextInput>, cx: &mut VisualTestContext) {
    for _ in 0..2 {
        field.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }
}

/// The room of the field's text, as the window has it.
fn room(field: &Entity<TextInput>, cx: &mut VisualTestContext) -> Bounds<Pixels> {
    field.read_with(cx, |field, _| {
        let map = field.layout.as_ref().expect("the field is drawn").flow.map;
        map.bounds_in(HorizontalMap::default(), field.bounds().expect("the field is drawn"))
    })
}

/// Where the window shows the cursor were it at `offset`.
fn shown_at(field: &Entity<TextInput>, cx: &mut VisualTestContext, offset: usize) -> Point<Pixels> {
    field.read_with(cx, |field, _| {
        let layout = field.layout.as_ref().expect("the field is drawn");
        let at = layout.origin + layout.position(offset);
        layout.flow.map.point_in(HorizontalMap::default(), at)
    })
}

/// Whether the cursor were it at `offset` is in the field.
#[track_caller]
fn is_shown(field: &Entity<TextInput>, cx: &mut VisualTestContext, offset: usize, of: &str) {
    let (room, at) = (room(field, cx), shown_at(field, cx, offset));
    let within = room.left() - px(0.1)..=room.right() + px(0.1);
    assert!(within.contains(&at.x), "{of}: {offset} at {:?} in {room:?}", at.x);
}

fn selected(field: &Entity<TextInput>, cx: &mut VisualTestContext) -> Range<usize> {
    field.read_with(cx, |field, _| field.selected_range())
}

/// Where the IME is told, in the window, that `range` of the text shows, in UTF-16.
fn told(field: &Entity<TextInput>, cx: &mut VisualTestContext, range: Range<usize>) -> Bounds<Pixels> {
    cx.update(|window, cx| field.update(cx, |field, cx| told_in(field, range, window, cx)))
}

fn told_in(
    field: &mut TextInput,
    range: Range<usize>,
    window: &mut Window,
    cx: &mut Context<TextInput>,
) -> Bounds<Pixels> {
    let map = field.last_paint.as_ref().expect("the field is drawn").flow.map;
    let bounds = field.bounds_for_range(range, Bounds::default(), window, cx);
    map.bounds_in(HorizontalMap::default(), bounds.expect("it is told"))
}

/// Composes `text` in place of what is composed, or at the cursor, the cursor at its end, and where the IME is told
/// then that each of `asked` shows. The window draws the field again once it is asked, not before.
fn compose<const N: usize>(
    field: &Entity<TextInput>,
    cx: &mut VisualTestContext,
    text: &str,
    asked: [Range<usize>; N],
) -> [Bounds<Pixels>; N] {
    let end = text.encode_utf16().count();
    cx.update(|window, cx| {
        field.update(cx, |field, cx| {
            field.apply_replace_and_mark_text(None, text, Some(end..end), cx);
            assert!(field.layout.is_none(), "it is not drawn yet");
            asked.map(|range| told_in(field, range, window, cx))
        })
    })
}

/// The cursor, at the text's end, shows, and the text leaves no more room free than it has to.
#[track_caller]
fn ends_in_view(field: &Entity<TextInput>, cx: &mut VisualTestContext, of: &str) {
    let end = field.read_with(cx, |field, _| field.buffer.text().len());
    assert_eq!(selected(field, cx), end..end, "{of}");
    is_shown(field, cx, end, of);
    let room = room(field, cx).size.width;
    let (across, width) = field.read_with(cx, |field, _| {
        let layout = field.layout.as_ref().expect("the field is drawn");
        (field.last_paint.as_ref().unwrap().across, layout.width())
    });
    let furthest = (width + CURSOR - room).max(px(0.));
    assert!(
        across >= px(0.) && across <= furthest + px(0.1),
        "{of}: {across:?} of {width:?} in {room:?}"
    );
}

fn long(text: &str) -> String {
    text.repeat(40).trim_end().to_owned()
}

// The text stays in one row, and what is at the cursor shows, at both ends and between.
#[test]
fn a_long_text_stays_in_one_row_and_follows_the_cursor() {
    let mut app = app();
    for width in WIDTHS {
        for (text, from_right) in TEXTS {
            let text = long(text);
            let (field, cx) = field(&mut app, width, false, &text, from_right);
            let of = format!("{width}, {from_right}, {text:.20}");
            let rows = field.read_with(cx, |field, _| field.layout.as_ref().unwrap().total_visual_lines());
            assert_eq!(rows, 1, "{of}");
            let high = room(&field, cx).size.height;
            let middle = text.char_indices().nth(text.chars().count() / 2).unwrap().0;
            for (key, at) in [("end", text.len()), ("home", 0)] {
                cx.simulate_keystrokes(key);
                redraw(&field, cx);
                assert_eq!(selected(&field, cx), at..at, "{of}");
                is_shown(&field, cx, at, &of);
            }
            put(&field, cx, &text, middle);
            is_shown(&field, cx, middle, &of);
            for key in ["left", "right", "right"] {
                cx.simulate_keystrokes(key);
                redraw(&field, cx);
                let at = selected(&field, cx).start;
                is_shown(&field, cx, at, &of);
            }
            // As high as a short one.
            put(&field, cx, "a", 0);
            assert_eq!(room(&field, cx).size.height, high, "{of}");
        }
    }
}

// The mouse finds the letters where they show once the text went sideways: a click, and a selection dragged.
#[test]
fn the_mouse_finds_the_letters_of_a_text_that_went_sideways() {
    let mut app = app();
    for (text, from_right) in TEXTS {
        let text = long(text);
        let (field, cx) = field(&mut app, 390., false, &text, from_right);
        let end = text.len();
        let middle = text.char_indices().nth(text.chars().count() / 2).unwrap().0;
        put(&field, cx, &text, end);
        put(&field, cx, &text, middle);
        let room = room(&field, cx);
        // The offsets that show well inside of the field, where no two share a place.
        let places: Vec<(usize, Point<Pixels>)> = (text.char_indices().map(|(at, _)| at))
            .map(|at| (at, shown_at(&field, cx, at)))
            .collect();
        let alone = |x: Pixels| places.iter().filter(|(_, at)| (at.x - x).abs() < px(1.)).count() == 1;
        let inside: Vec<_> = (places.iter())
            .filter(|(_, at)| at.x > room.left() + px(30.) && at.x < room.right() - px(30.) && alone(at.x))
            .collect();
        assert!(inside.len() > 4, "{text:.20}: {}", inside.len());
        let (from, to) = (inside[1], inside[inside.len() - 2]);
        let down = |at: Point<Pixels>| point(at.x, at.y + px(5.));
        cx.simulate_click(down(to.1), Modifiers::none());
        redraw(&field, cx);
        assert_eq!(selected(&field, cx), to.0..to.0, "{from_right}, {text:.20}");
        assert_eq!(shown_at(&field, cx, to.0), to.1, "the text stays where it is");

        cx.simulate_mouse_down(down(from.1), MouseButton::Left, Modifiers::none());
        redraw(&field, cx);
        cx.simulate_mouse_move(down(to.1), MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(down(to.1), MouseButton::Left, Modifiers::none());
        redraw(&field, cx);
        let range = from.0.min(to.0)..from.0.max(to.0);
        assert_eq!(selected(&field, cx), range, "{from_right}, {text:.20}");

        // What is selected is painted in the field alone.
        let scale = cx.update(|window, _| window.scale_factor());
        let field_room = room.scale(scale);
        let grounds: Vec<_> = cx.update(|window, _| {
            let selection = gpui::Background::from(gpui::Hsla::from(overlay(0x33)));
            let quads = window.painted_quads().into_iter();
            quads.filter(|quad| quad.background == selection).collect()
        });
        assert!(!grounds.is_empty(), "{from_right}, {text:.20}");
        for quad in grounds {
            let mask = quad.content_mask.bounds;
            assert!(
                mask.left().0 >= field_room.left().0 - 1. && mask.right().0 <= field_room.right().0 + 1.,
                "{mask:?} in {field_room:?}"
            );
        }
    }
}

// The IME is told where the text it converts shows, before and after that is painted.
#[test]
fn the_ime_finds_what_it_converts_in_a_text_that_went_sideways() {
    let mut app = app();
    for (text, from_right) in TEXTS {
        let text = long(text);
        let (field, cx) = field(&mut app, 390., false, &text, from_right);
        put(&field, cx, &text, text.len());
        let start = text.encode_utf16().count();
        let before = told(&field, cx, start..start);
        assert!((before.left() - shown_at(&field, cx, text.len()).x).abs() < px(2.1));
        compose(&field, cx, "にほんご", []);
        redraw(&field, cx);
        let converted = told(&field, cx, start..start + 4);
        let room = room(&field, cx);
        assert!(converted.left() >= room.left() - px(2.1), "{converted:?} in {room:?}");
        assert!(converted.right() <= room.right() + px(2.1), "{converted:?} in {room:?}");
        is_shown(&field, cx, text.len() + "にほんご".len(), &format!("{text:.20}"));
    }
}

/// Composes `composed` at the end of `before`. Whatever the platform asks of it, the start (Wayland), the cursor (X11,
/// Windows) or a range of it (macOS), it is told a place in the field, for the candidates to show by it: before it is
/// drawn, where it is then drawn.
#[track_caller]
fn told_in_view(field: &Entity<TextInput>, cx: &mut VisualTestContext, before: &str, composed: &str, of: &str) {
    let start = before.encode_utf16().count();
    let end = start + composed.encode_utf16().count();
    let asked = [start..start, end..end, start..end, start..start + 1];
    let undrawn = compose(field, cx, composed, asked.clone());
    redraw(field, cx);
    let room = room(field, cx);
    for (range, undrawn) in asked.into_iter().zip(undrawn) {
        let of = format!("{of}, {start}, {}, {range:?}", composed.len());
        let drawn = told(field, cx, range);
        for (when, told) in [("undrawn", undrawn), ("drawn", drawn)] {
            let within = told.left() >= room.left() - px(0.1) && told.right() <= room.right() + px(0.1);
            assert!(within, "{of}, {when}: {told:?} in {room:?}");
        }
        // To the cursor's width: an empty field on a screen read from the right turns round once Japanese is drawn in
        // it, and the cursor's room is at its other end then.
        let apart = (undrawn.left() - drawn.left())
            .abs()
            .max((undrawn.right() - drawn.right()).abs());
        assert!(apart < CURSOR + px(0.1), "{of}: {undrawn:?}, {drawn:?}");
    }
}

#[test]
fn the_ime_is_told_a_place_in_the_field_as_it_starts_at_the_end_of_a_long_text() {
    let mut app = app();
    for (text, from_right) in TEXTS {
        let text = long(text);
        let (field, cx) = field(&mut app, 390., false, &text, from_right);
        put(&field, cx, &text, text.len());
        for composed in ["に", "にほんご", "に"] {
            told_in_view(&field, cx, &text, composed, &format!("{from_right}, {text:.20}"));
        }
    }
}

#[test]
fn the_ime_is_told_a_place_in_the_field_for_what_is_longer_than_it() {
    let mut app = app();
    for (text, from_right) in TEXTS {
        for before in [String::new(), long(text)] {
            let (field, cx) = field(&mut app, 390., false, &before, from_right);
            put(&field, cx, &before, before.len());
            for composed in ["にほんご".repeat(30), "に".to_owned(), "にほんご".repeat(40)] {
                told_in_view(&field, cx, &before, &composed, &format!("{from_right}, {text:.20}"));
            }
        }
    }
}

// The cursor at a long text's end stays in view, with no room left free past it, as the field gets narrower or wider
// and as the text is deleted.
#[test]
fn the_end_of_a_long_text_stays_in_view_as_the_field_or_the_text_gets_shorter() {
    let mut app = app();
    for (text, from_right) in TEXTS {
        let text = long(text);
        let (field, cx) = field(&mut app, 600., false, &text, from_right);
        cx.simulate_keystrokes("end");
        redraw(&field, cx);
        for width in [600., 390., 200., 900.] {
            cx.simulate_resize(size(px(width), px(600.)));
            redraw(&field, cx);
            ends_in_view(&field, cx, &format!("{width}, {from_right}, {text:.20}"));
        }
        let mut deleted = 0;
        while !field.read_with(cx, |field, _| field.buffer.text().is_empty()) {
            cx.simulate_keystrokes("ctrl-backspace");
            redraw(&field, cx);
            deleted += 1;
            assert!(deleted < 200, "{text:.20} is deleted");
            ends_in_view(&field, cx, &format!("{deleted} deleted, {from_right}, {text:.20}"));
        }
        // All at once, to what fits.
        put(&field, cx, &text, text.len());
        put(&field, cx, "a", 1);
        ends_in_view(&field, cx, &format!("{from_right}, {text:.20}"));
    }
}

// The dots of a password go sideways with its cursor, and are cut at the ends of the field.
#[test]
fn the_dots_of_a_long_password_follow_the_cursor() {
    let mut app = app();
    let text = "secret".repeat(40);
    let (field, cx) = field(&mut app, 390., false, &text, false);
    field.update(cx, |field, cx| field.set_masked(true, cx));
    for (key, at) in [("end", text.len()), ("home", 0)] {
        cx.simulate_keystrokes(key);
        redraw(&field, cx);
        is_shown(&field, cx, at, key);
        let cursor = shown_at(&field, cx, at).x;
        let room = room(&field, cx);
        let scale = cx.update(|window, _| window.scale_factor());
        let dots: Vec<_> = cx.update(|window, _| {
            let quads = window.painted_quads().into_iter();
            quads
                .filter(|quad| {
                    let size = quad.bounds.size;
                    size.width.0 < 20. * scale && (size.width.0 - size.height.0).abs() < 1.
                })
                .collect()
        });
        assert!(dots.len() > 4 && dots.len() < text.len(), "{key}: {}", dots.len());
        let cut = room.scale(scale);
        for dot in &dots {
            let mask = dot.content_mask.bounds;
            assert!(
                mask.left().0 >= cut.left().0 - 1. && mask.right().0 <= cut.right().0 + 1.,
                "{key}: {mask:?} in {cut:?}"
            );
        }
        // One is by the cursor.
        let near = dots
            .iter()
            .any(|dot| (dot.bounds.center().x.0 / scale - f32::from(cursor)).abs() < 16.);
        assert!(near, "{key}: {cursor:?}");
    }
}

// A word typed at the text's end shows whole, whichever way it reads.
#[test]
fn a_word_typed_at_the_end_shows_whole() {
    let mut app = app();
    for (text, from_right) in TEXTS {
        let text = long(text);
        let (field, cx) = field(&mut app, 390., false, &text, from_right);
        put(&field, cx, &text, text.len());
        for word in ["Codex", "سلام"] {
            let typed = format!("{text} {word}");
            put(&field, cx, &typed, typed.len());
            for offset in [text.len() + 1, typed.len()] {
                is_shown(&field, cx, offset, &format!("{from_right}, {text:.20}, {word}"));
            }
        }
    }
}

// Away from the field, its text shows from its start; one that fits stays where it is wherever the cursor goes.
#[test]
fn a_text_shows_from_its_start_away_from_the_field_or_where_it_fits() {
    let mut app = app();
    let text = long("Claude Code ");
    let (field, cx) = field(&mut app, 390., false, &text, false);
    let start = shown_at(&field, cx, 0);
    assert_eq!(start.x, room(&field, cx).left());
    put(&field, cx, &text, text.len());
    cx.update(|window, cx| window.blur(cx));
    redraw(&field, cx);
    assert_eq!(shown_at(&field, cx, 0), start);
    let focus = field.read_with(cx, |field, _| field.focus.clone());
    cx.update(|window, cx| window.focus(&focus, cx));
    for cursor in [0, 5] {
        put(&field, cx, "short", cursor);
        assert_eq!(shown_at(&field, cx, 0), start);
    }
}

// A field of several lines wraps its text as before.
#[test]
fn a_field_of_several_lines_wraps_its_text() {
    let mut app = app();
    for (text, from_right) in TEXTS {
        let text = long(text);
        let (field, cx) = field(&mut app, 390., true, &text, from_right);
        let rows = field.read_with(cx, |field, _| field.layout.as_ref().unwrap().total_visual_lines());
        assert!(rows > 3, "{rows}");
        for offset in [0, text.len()] {
            is_shown(&field, cx, offset, &format!("{text:.20}"));
        }
    }
}
