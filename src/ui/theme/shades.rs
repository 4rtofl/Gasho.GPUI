// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The colors the screens draw with that are not a theme's: Tailwind's colors of states, and the white and the black
//! laid over a ground. They are made for dark grounds; on Light's (4rtofl/Gasho.Epic#1256) each is another, so that it is
//! read as well there. Gasho has no light theme, and draws those of the dark ones alone.

use gpui::{Hsla, Rgba, rgba};

use super::{Tint, is_light};

/// A color as the dark themes draw it, 0xRRGGBB, and as Light does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shade {
    dark: u32,
    light: u32,
    light_wash: u32,
}

impl Shade {
    pub const fn new(dark: u32, light: u32) -> Self {
        Self {
            dark,
            light,
            light_wash: light,
        }
    }

    /// One that stays the `dark` color in Light where it is laid translucent over a ground ([`Tint::wash`]): `light`,
    /// deep enough for text, would muddy the ground, and leave the text on it too little contrast.
    pub const fn washing(dark: u32, light: u32) -> Self {
        Self {
            dark,
            light,
            light_wash: dark,
        }
    }

    /// The color on a ground that is dark in every theme.
    pub fn on_dark(self) -> Rgba {
        gpui::rgb(self.dark)
    }
}

impl Tint for Shade {
    fn tint(self) -> Rgba {
        gpui::rgb(if is_light() { self.light } else { self.dark })
    }

    fn wash(self) -> Rgba {
        gpui::rgb(if is_light() { self.light_wash } else { self.dark })
    }
}

/// White at `alpha` of 255 over a ground, and in Light black at the same.
pub fn overlay(alpha: u8) -> Rgba {
    let over = if is_light() { 0x00000000 } else { 0xffffff00 };
    rgba(over | u32::from(alpha))
}

/// Black at `alpha` of 255 over a ground, for what lies sunk in it. In Light it is a twelfth of that: any more, and the
/// gray text in it would have too little contrast.
pub fn well(alpha: u8) -> Rgba {
    rgba(u32::from(if is_light() { alpha / 12 } else { alpha }))
}

/// `color` at `alpha` of 255, for the ground of what casts a shadow, and in Light all of it: gpui draws the shadow under
/// the ground as well, where CSS draws none, and through a pale ground it would show.
pub fn over_shadow(color: impl Tint, alpha: u8) -> Rgba {
    super::alpha(color, if is_light() { 0xff } else { alpha })
}

/// `color` at `alpha` of 255, for words to be fainter than the others, and in Light all of it: the gray and the brown
/// have little more contrast there than words need.
pub fn faint(color: impl Tint, alpha: u8) -> Rgba {
    super::alpha(color, if is_light() { 0xff } else { alpha })
}

/// The `color` of a deep shadow, as black as a dark ground needs for it to be seen, and in Light two fifths of that.
pub fn shadow(color: impl Into<Hsla>) -> Hsla {
    let color = color.into();
    if is_light() { color.opacity(0.4) } else { color }
}
