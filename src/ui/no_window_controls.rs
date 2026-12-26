// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! No titlebar of the app's (`window_controls.rs`) on Android, where the window is the screen.

use gpui::{Div, Empty, InteractiveElement};

/// Of buttons that are not drawn: they take no room.
pub const WIDTH: f32 = 0.;
pub const HEIGHT: f32 = 0.;
/// Where they would lie, which what lies over them is told by.
pub(super) const PRIORITY: usize = super::palette::PRIORITY + 1;

pub fn shown() -> bool {
    false
}

/// Nothing drags the window.
pub(super) fn drags(el: Div, _: &'static str) -> Div {
    el
}

pub(super) fn holds<E: InteractiveElement>(el: E) -> E {
    el
}

/// No buttons.
pub(super) fn render(_maximized: bool, _height: f32) -> Empty {
    Empty
}
