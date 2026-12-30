// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The side the screens are read from (4rtofl/Gasho.Epic#1310). Where it is the right, gpui draws the whole window the
//! other way round, and what is here is about what it can not know: what stays from left to right in it, and what the
//! keys do the other way round. Not the cursor of a field, which goes by the text it is in, nor the terminal.

use std::cell::Cell;

use gasho_gpui::i18n;
use gpui::{AnyElement, IntoElement, KeyDownEvent, LayoutDirection, Window, div, prelude::*};

/// Has `window`, and what points along the line in it, start from the side the language in use is read from: run it again
/// as the language changes.
pub(super) fn turn(window: &mut Window) {
    window.set_layout_direction(direction());
    gasho_gpui_ui_kit::reading::read_from_right(i18n::reads_right_to_left());
}

/// The side the screens start from: the window's.
fn direction() -> LayoutDirection {
    if i18n::reads_right_to_left() {
        LayoutDirection::RightToLeft
    } else {
        LayoutDirection::LeftToRight
    }
}

/// `child` from left to right on every screen: code, and what lines up with it.
pub(super) fn left_to_right(child: impl IntoElement) -> AnyElement {
    if i18n::reads_right_to_left() {
        gpui::left_to_right(child).into_any_element()
    } else {
        child.into_any_element()
    }
}

/// `child`, which draws `text`, from the side `text` is read from, as a browser's `dir="auto"`: an English reply starts
/// at the left on Arabic screens too. On screens read from left to right, every text does.
pub(super) fn as_it_reads(text: &str, child: impl IntoElement) -> AnyElement {
    match LayoutDirection::of_text(text) {
        Some(LayoutDirection::LeftToRight) => left_to_right(child),
        _ => child.into_any_element(),
    }
}

/// Whether `text` has a letter that is read from right to left.
pub(super) fn has_right_to_left(text: &str) -> bool {
    !text.is_ascii()
        && text
            .chars()
            .any(|c| LayoutDirection::of_text(c.encode_utf8(&mut [0; 4])) == Some(LayoutDirection::RightToLeft))
}

/// The key that does on screens read from left to right what `key` does on these: → for ←, and ← for →, where they are
/// read from right to left.
pub(super) fn along(key: &str) -> &str {
    if TURNED.get() {
        return key;
    }
    match key {
        "left" if i18n::reads_right_to_left() => "right",
        "right" if i18n::reads_right_to_left() => "left",
        _ => key,
    }
}

thread_local! {
    /// Whether the key being told is already the one [`along`] gives.
    static TURNED: Cell<bool> = const { Cell::new(false) };
}

/// `child`, one of egpui's, which goes by ← and → as on screens read from left to right: on the others it is told the
/// key that does there what the one pressed does here.
pub(super) fn keys_along(child: impl IntoElement) -> AnyElement {
    if !i18n::reads_right_to_left() {
        return child.into_any_element();
    }
    div()
        .min_w_0()
        .capture_key_down(|event: &KeyDownEvent, window, cx| {
            let pressed = &event.keystroke;
            let key = along(&pressed.key);
            if pressed.modifiers.modified() || key == pressed.key {
                return;
            }
            cx.stop_propagation();
            let mut keystroke = pressed.clone();
            keystroke.key = key.to_owned();
            window.defer(cx, move |window, cx| {
                TURNED.set(true);
                window.dispatch_keystroke(keystroke, cx);
                TURNED.set(false);
            });
        })
        .child(child)
        .into_any_element()
}

/// Where `key`, ← or →, goes among what is side by side: -1 to the one before, 1 to the next.
pub(super) fn step(key: &str) -> isize {
    if along(key) == "left" { -1 } else { 1 }
}
