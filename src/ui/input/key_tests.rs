// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The keys of a field that go by its rows and its height, as CodeMirror's `standardKeymap` in gasho-web's message box:
//! ⌘ with Backspace, Delete, ↑ and ↓ on macOS, PageUp and PageDown everywhere.

use gpui::{TestAppContext, VisualTestContext};

use super::*;

/// The message box alone in a window `width` across, with `text` and its cursor at `cursor`.
fn prompt<'a>(
    app: &'a mut TestAppContext,
    width: f32,
    text: &str,
    cursor: usize,
) -> (Entity<TextInput>, &'a mut VisualTestContext) {
    let (field, cx) = app.add_window_view(|_, cx| TextInput::new(true, "", "", cx).prompt());
    cx.simulate_resize(size(px(width), px(600.)));
    let focus = field.read_with(cx, |field, _| field.focus.clone());
    cx.update(|window, cx| window.focus(&focus, cx));
    set(&field, cx, text, cursor);
    (field, cx)
}

fn set(field: &Entity<TextInput>, cx: &mut VisualTestContext, text: &str, cursor: usize) {
    field.update(cx, |field, cx| field.set_text_at(text, cursor, cx));
    redraw(field, cx);
}

/// Drawn again, twice: how far the field scrolls is told as it is drawn, and shows from the next time.
fn redraw(field: &Entity<TextInput>, cx: &mut VisualTestContext) {
    for _ in 0..2 {
        field.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }
}

/// Presses `keys` as on macOS, the field drawn after each.
fn mac(field: &Entity<TextInput>, cx: &mut VisualTestContext, keys: &'static str) {
    for key in keys.split(' ') {
        let event = KeyDownEvent {
            keystroke: Keystroke::parse(key).unwrap(),
            is_held: false,
            prefer_character_input: false,
        };
        field.update(cx, |field, cx| field.mac_key_down(&event, cx));
        redraw(field, cx);
    }
}

fn press(field: &Entity<TextInput>, cx: &mut VisualTestContext, keys: &str) {
    for key in keys.split(' ') {
        cx.simulate_keystrokes(key);
        redraw(field, cx);
    }
}

fn text(field: &Entity<TextInput>, cx: &mut VisualTestContext) -> String {
    field.read_with(cx, |field, _| field.text().to_owned())
}

fn selected(field: &Entity<TextInput>, cx: &mut VisualTestContext) -> Range<usize> {
    field.read_with(cx, |field, _| field.selected_range())
}

/// The row the cursor is on, how far under the top of the field it shows, and how tall the field and a row are.
fn cursor(field: &Entity<TextInput>, cx: &mut VisualTestContext) -> (usize, Pixels, Pixels, Pixels) {
    field.read_with(cx, |field, _| {
        let layout = field.layout.as_ref().expect("the field is drawn");
        let (at, row) = layout.position_with_row(field.buffer.cursor(), field.visual_line);
        let view = field.scroll.bounds();
        let top = layout.origin.y + at.y - view.top();
        (row, top, view.size.height, layout.line_height)
    })
}

/// `count` lines, each 「line NN」.
fn lines(count: usize) -> String {
    (0..count)
        .map(|i| format!("line {i:02}"))
        .collect::<Vec<_>>()
        .join("\n")
}

// ⌘Backspace and ⌘Delete (`deleteLineBoundaryBackward`, `Forward`): to the start and the end of the line, there the
// line break, and a selection alone.
#[gpui::test]
fn command_backspace_and_delete_delete_to_the_ends_of_the_line_on_macos(app: &mut TestAppContext) {
    let (field, cx) = prompt(app, 600., "abcd\nefgh\nij", 7);
    mac(&field, cx, "cmd-backspace");
    assert_eq!(
        (text(&field, cx).as_str(), selected(&field, cx)),
        ("abcd\ngh\nij", 5..5)
    );
    mac(&field, cx, "cmd-z");
    assert_eq!(
        (text(&field, cx).as_str(), selected(&field, cx)),
        ("abcd\nefgh\nij", 7..7),
        "taken back at once"
    );
    mac(&field, cx, "cmd-delete");
    assert_eq!(
        (text(&field, cx).as_str(), selected(&field, cx)),
        ("abcd\nef\nij", 7..7)
    );
    mac(&field, cx, "cmd-delete");
    assert_eq!(text(&field, cx), "abcd\nefij", "at the end of the line, its break");
    mac(&field, cx, "cmd-backspace cmd-backspace");
    assert_eq!(
        (text(&field, cx).as_str(), selected(&field, cx)),
        ("abcdij", 4..4),
        "at the start of the line, the break before it"
    );
    mac(&field, cx, "shift-left shift-left cmd-delete");
    assert_eq!(
        (text(&field, cx).as_str(), selected(&field, cx)),
        ("abij", 2..2),
        "what is selected alone"
    );
}

// A line wrapped is deleted by its rows, as CodeMirror's.
#[gpui::test]
fn command_backspace_deletes_to_the_start_of_the_row_of_a_wrapped_line(app: &mut TestAppContext) {
    let whole = "word ".repeat(60);
    let (field, cx) = prompt(app, 240., &whole, 0);
    press(&field, cx, "down down right right right");
    let at = selected(&field, cx).start;
    let (row, ..) = cursor(&field, cx);
    assert_eq!(row, 2, "the third row of the one line");
    mac(&field, cx, "cmd-backspace");
    let start = selected(&field, cx).start;
    assert_eq!(start, at - 3);
    assert_eq!(text(&field, cx), format!("{}{}", &whole[..start], &whole[at..]));
}

// ⌘↑ and ⌘↓ (`cursorDocStart`, `cursorDocEnd`), Shift selecting: in a field of one line too, as macOS's own.
#[gpui::test]
fn command_up_and_down_go_to_the_ends_of_the_text_on_macos(app: &mut TestAppContext) {
    let (field, cx) = prompt(app, 600., "abcd\nefgh\nij", 7);
    mac(&field, cx, "cmd-up");
    assert_eq!(selected(&field, cx), 0..0);
    mac(&field, cx, "cmd-down");
    assert_eq!(selected(&field, cx), 12..12);
    set(&field, cx, "abcd\nefgh\nij", 7);
    mac(&field, cx, "cmd-shift-up");
    assert_eq!(selected(&field, cx), 0..7);
    set(&field, cx, "abcd\nefgh\nij", 7);
    mac(&field, cx, "cmd-shift-down");
    assert_eq!(selected(&field, cx), 7..12);

    // The worktree's keys (⌘⌥↑↓) stay the window's.
    set(&field, cx, "abcd\nefgh\nij", 7);
    mac(&field, cx, "cmd-alt-up cmd-alt-down");
    assert_eq!(selected(&field, cx), 7..7);

    let line = cx.update(|_, cx| cx.new(|cx| TextInput::new(false, "abc", "", cx)));
    line.update(cx, |line, cx| line.set_text_at("abc", 2, cx));
    mac(&line, cx, "cmd-up");
    assert_eq!(selected(&line, cx), 0..0);
}

// PageUp and PageDown (`cursorPageUp`, `cursorPageDown`): as far as the field shows, the cursor staying where it is in
// it; from less than that off the ends of the text, to them, where nothing is recalled.
#[gpui::test]
fn page_up_and_down_go_as_far_as_the_field_shows(app: &mut TestAppContext) {
    let whole = lines(60);
    let (field, cx) = prompt(app, 600., &whole, whole.len());
    let recalled = std::rc::Rc::new(std::cell::Cell::new(false));
    cx.update(|_, cx| {
        let recalled = recalled.clone();
        cx.subscribe(&field, move |_, event: &InputEvent, _| {
            recalled.set(recalled.get() || matches!(event, InputEvent::History(_)));
        })
        .detach();
    });
    press(&field, cx, "up up up");
    let (from, top, view, row) = cursor(&field, cx);
    assert_eq!(from, 56);
    let page = view / row;
    assert!((5. ..30.).contains(&page), "a part of the lines shows: {page}");

    press(&field, cx, "pageup");
    let (to, now, ..) = cursor(&field, cx);
    assert!(
        ((from - to) as f32 - page).abs() <= 1.5,
        "from {from} to {to} by {page}"
    );
    assert!(
        (now - top).abs() <= row,
        "at the same place in the field: {top:?}, {now:?}"
    );
    press(&field, cx, "pagedown");
    let (back, ..) = cursor(&field, cx);
    assert!(back.abs_diff(from) <= 1, "{back}");

    let at = selected(&field, cx).end;
    press(&field, cx, "shift-pageup");
    let selection = selected(&field, cx);
    assert_eq!(selection.end, at);
    let rows = whole[selection.clone()].matches('\n').count();
    assert!((rows as f32 - page).abs() <= 1.5, "{rows} rows selected by {page}");
    press(&field, cx, "pageup");
    assert_eq!(
        selected(&field, cx),
        selection.start..selection.start,
        "to the selection's start first"
    );

    press(
        &field,
        cx,
        "pageup pageup pageup pageup pageup pageup pageup pageup pageup pageup",
    );
    assert_eq!(selected(&field, cx), 0..0);
    press(&field, cx, "pageup");
    assert_eq!(selected(&field, cx), 0..0);
    let ten = "pagedown pagedown pagedown pagedown pagedown pagedown pagedown pagedown pagedown pagedown";
    press(&field, cx, ten);
    assert_eq!(selected(&field, cx), whole.len()..whole.len());
    let (_, top, view, row) = cursor(&field, cx);
    assert!(
        top >= px(0.) && top + row <= view,
        "the cursor shows: {top:?} in {view:?}"
    );
    assert!(!recalled.get(), "no message sent before is recalled");
}

// A text that all shows is less than a page: to its start and its end.
#[gpui::test]
fn page_up_and_down_go_to_the_ends_of_a_text_that_all_shows(app: &mut TestAppContext) {
    let (field, cx) = prompt(app, 600., "abcd\nefgh\nij", 7);
    press(&field, cx, "pageup");
    assert_eq!(selected(&field, cx), 0..0);
    press(&field, cx, "shift-pagedown");
    assert_eq!(selected(&field, cx), 0..12);
}

/// A file's editor in what scrolls it, as the files' panel has it.
struct Scrolled {
    editor: Entity<TextInput>,
    scroll: ScrollHandle,
}

impl Render for Scrolled {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("scrolled")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(self.editor.clone())
    }
}

// The file's editor is as tall as its text: a page is what shows of it.
#[gpui::test]
fn page_down_in_a_file_goes_as_far_as_what_shows_of_it(app: &mut TestAppContext) {
    let (view, cx) = app.add_window_view(|_, cx| {
        let scroll = ScrollHandle::new();
        let outer = scroll.clone();
        let editor = cx.new(|cx| {
            let mut editor = TextInput::editor(&lines(200), true, cx);
            editor.set_outer_scroll(outer);
            editor
        });
        Scrolled { editor, scroll }
    });
    cx.simulate_resize(size(px(600.), px(400.)));
    let (editor, scroll) = view.read_with(cx, |view, _| (view.editor.clone(), view.scroll.clone()));
    let focus = editor.read_with(cx, |editor, _| editor.focus.clone());
    cx.update(|window, cx| window.focus(&focus, cx));
    redraw(&editor, cx);
    press(&editor, cx, "pagedown");
    let (row, _, _, height) = cursor(&editor, cx);
    let page = scroll.bounds().size.height / height;
    assert!(page < 200.);
    assert!((row as f32 - page).abs() <= 1.5, "to {row} by {page}");
    assert!(scroll.offset().y < px(0.), "scrolled with it");
}
