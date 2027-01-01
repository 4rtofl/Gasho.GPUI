// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! How a card's solids are looked at, and the picture of them: [`crate::triangles`] draws it. They are seen from
//! [`EYE`], where what is behind is a little smaller than what is in front.

use std::f32::consts::FRAC_PI_2;
use std::sync::atomic::{AtomicBool, Ordering};

use super::Model;
use crate::triangles::{self, SIDES_FIRST};

pub use crate::triangles::{Camera, Frame};

/// How far from its middle a model is seen from.
const EYE: f32 = 4.8;
/// How far it is turned by a drag of one pixel, in radians.
const TURN: f32 = 0.01;

/// The way a model is looked at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    /// How far it is turned to the right, and then toward who looks at it, in radians.
    pub yaw: f32,
    pub pitch: f32,
    /// How much of the width of the picture 2 is.
    pub zoom: f32,
}

impl View {
    /// Turned by a drag of so many pixels to the right and down: what is in front goes with the pointer.
    pub fn turned(self, [right, down]: [f32; 2]) -> Self {
        Self {
            yaw: self.yaw + right * TURN,
            pitch: (self.pitch + down * TURN).clamp(-FRAC_PI_2, FRAC_PI_2),
            ..self
        }
    }

    /// Where the points of a model are in a picture `size` samples wide and high.
    pub fn camera(self, size: [f32; 2]) -> Camera {
        Camera {
            yaw: self.yaw.sin_cos(),
            pitch: self.pitch.sin_cos(),
            reach: size[0] / 2. * self.zoom,
            about: [0.; 3],
            middle: size.map(|side| side / 2.),
            eye: Some(EYE),
        }
    }
}

/// `model` drawn as `view`: its pixels from the top left, each blue, green, red and how much it hides. None once it is
/// `unwanted`.
pub fn draw(model: &Model, view: View, frame: Frame, unwanted: &AtomicBool) -> Option<Vec<u8>> {
    draw_on(triangles::threads(), model, view, frame, unwanted)
}

/// [`draw`] on so many threads.
pub fn draw_on(threads: usize, model: &Model, view: View, frame: Frame, unwanted: &AtomicBool) -> Option<Vec<u8>> {
    let camera = view.camera([frame.width, frame.height].map(|side| (side * frame.smooth) as f32));
    let (pixels, _) = triangles::draw(threads, model, &camera, frame, || unwanted.load(Ordering::Relaxed))?;
    Some(pixels)
}

/// Gives the pixels where nothing is, of a picture `width` wide, the color of one beside them, for what is drawn larger
/// than it is not to have the black of those mixed in at its outline.
pub fn spread_colors(pixels: &mut [u8], width: usize) {
    triangles::spread_colors(pixels, width, &SIDES_FIRST);
}
