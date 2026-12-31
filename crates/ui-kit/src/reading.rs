// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The side the screens are read from (4rtofl/Gasho.Epic#1310), for what points along the line, for what stays from left
//! to right in a window gpui draws the other way round, and for what the keys do the other way round: the language in use
//! is gasho-gpui-core's, so the screens say it here as they tell gpui's window its direction.

use std::cell::Cell;

use gpui::{AnyElement, IntoElement, KeyDownEvent, LayoutDirection, div, prelude::*};

// The app draws on one thread, and reads it there: it is the process's. Each test has its own (its own thread), as with
// the colors in use (theme/palette.rs).
#[cfg(not(any(test, feature = "test-support")))]
static FROM_RIGHT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
#[cfg(any(test, feature = "test-support"))]
thread_local! {
    static FROM_RIGHT: Cell<bool> = const { Cell::new(false) };
}

/// Draws what points along the line for screens read from the right from now on, or from the left.
pub fn read_from_right(from_right: bool) {
    #[cfg(not(any(test, feature = "test-support")))]
    FROM_RIGHT.store(from_right, std::sync::atomic::Ordering::Relaxed);
    #[cfg(any(test, feature = "test-support"))]
    FROM_RIGHT.set(from_right);
}

pub(crate) fn from_right() -> bool {
    #[cfg(not(any(test, feature = "test-support")))]
    let from_right = FROM_RIGHT.load(std::sync::atomic::Ordering::Relaxed);
    #[cfg(any(test, feature = "test-support"))]
    let from_right = FROM_RIGHT.get();
    from_right
}

/// `child` from left to right on every screen: code, and what lines up with it.
pub fn left_to_right(child: impl IntoElement) -> AnyElement {
    if from_right() {
        gpui::left_to_right(child).into_any_element()
    } else {
        child.into_any_element()
    }
}

/// `child`, which draws `text`, from the side `text` is read from, as a browser's `dir="auto"`: an English reply starts
/// at the left on Arabic screens too. On screens read from left to right, every text does.
pub fn as_it_reads(text: &str, child: impl IntoElement) -> AnyElement {
    if !from_right() {
        return child.into_any_element();
    }
    match LayoutDirection::of_text(text) {
        Some(LayoutDirection::LeftToRight) => left_to_right(child),
        _ => child.into_any_element(),
    }
}

/// Fast superset check for Unicode code points that can have strong RTL bidi class (`R` or `AL`).
/// Avoids UTF-8 re-encoding and bidi table lookup for ASCII, Latin, CJK, and emoji characters.
#[inline]
fn may_be_rtl(c: char) -> bool {
    matches!(
        c,
        '\u{0590}'..='\u{08FF}'
            | '\u{200F}'
            | '\u{FB1D}'..='\u{FEFF}'
            | '\u{10800}'..='\u{10FFF}'
            | '\u{1E800}'..='\u{1EFFF}'
    )
}

/// Whether `text` has a letter that is read from right to left.
pub fn has_right_to_left(text: &str) -> bool {
    !text.is_ascii()
        && text.chars().any(|c| {
            may_be_rtl(c) && LayoutDirection::of_text(c.encode_utf8(&mut [0; 4])) == Some(LayoutDirection::RightToLeft)
        })
}

/// The key that does on screens read from left to right what `key` does on these: → for ←, and ← for →, where they are
/// read from right to left.
pub fn along(key: &str) -> &str {
    if TURNED.get() {
        return key;
    }
    match key {
        "left" if from_right() => "right",
        "right" if from_right() => "left",
        _ => key,
    }
}

thread_local! {
    /// Whether the key being told is already the one [`along`] gives.
    static TURNED: Cell<bool> = const { Cell::new(false) };
}

/// `child`, one of egpui's, which goes by ← and → as on screens read from left to right: on the others it is told the
/// key that does there what the one pressed does here.
pub fn keys_along(child: impl IntoElement) -> AnyElement {
    if !from_right() {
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
pub fn step(key: &str) -> isize {
    if along(key) == "left" { -1 } else { 1 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_right_to_left_matches_layout_direction_for_every_unicode_scalar() {
        let mut buf = [0u8; 4];
        for cp in 0..=0x10_FFFFu32 {
            let Some(c) = char::from_u32(cp) else {
                continue;
            };
            let s = c.encode_utf8(&mut buf);
            let expected = LayoutDirection::of_text(s) == Some(LayoutDirection::RightToLeft);
            assert_eq!(
                has_right_to_left(s),
                expected,
                "mismatch at U+{cp:04X} ({c:?}): may_be_rtl={}",
                may_be_rtl(c)
            );
        }
    }

    #[test]
    fn has_right_to_left_handles_mixed_scripts_and_isolation_controls() {
        assert!(!has_right_to_left(""));
        assert!(!has_right_to_left("Hello, world! 123"));
        assert!(!has_right_to_left("日本語のテキストと🚀絵文字"));
        assert!(has_right_to_left("Hello مرحبا world"));
        assert!(has_right_to_left("日本語 שלום"));
        assert!(has_right_to_left("\u{200F}1. "));
        // FSI/PDI isolate marks themselves are not strong RTL letters.
        assert!(!has_right_to_left("\u{2068}abc\u{2069}"));
        assert!(has_right_to_left("\u{2068}مرحبا\u{2069}"));
    }
}
