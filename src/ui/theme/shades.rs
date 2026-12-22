// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The colors of the screens that are not a theme's, which Light draws in others than the dark themes (4rtofl/Gasho.Epic#1256).

use gpui::{Hsla, Rgba, hsla, rgba};

/// White at `alpha` of 255 over a ground, and in Light black at the same.
pub fn overlay(alpha: u8) -> Rgba {
    rgba(0xffffff00 | u32::from(alpha))
}

/// Black at `alpha` of 255 over a ground, for what lies sunk in it, and in Light a fainter one.
pub fn well(alpha: u8) -> Rgba {
    rgba(u32::from(alpha))
}

/// The black of a shadow at `opacity` on the dark grounds, and in Light a fainter one.
pub fn shadow(opacity: f32) -> Hsla {
    hsla(0., 0., 0., opacity)
}
