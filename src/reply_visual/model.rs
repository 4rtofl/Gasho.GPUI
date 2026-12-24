// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A 3D model as triangles, and what draws it into a picture (`model/draw.rs`). It knows nothing of the cards whose
//! solids are made into one (`cards/scene.rs`). Gasho Canary's alone.
//!
//! Copied from the Viewer's models (4rtofl/Gasho.GPUI#757, `src/ui/file_viewer/model.rs` and `model/draw.rs` at
//! 083209286f39440959d331035479f7b8edf69e22), which are not in main yet: the names, the parts and their order are kept,
//! for the two to be made one once both are. What is different here:
//!
//! - Nothing of the files is here: how they are read, written and measured, the pictures on a model (`Picture`,
//!   `Pixels`, `Wrap`, the places on them) and the paints that hide from an amount on (`Hides::From`).
//! - [`Part::shut`]: the back of a shut surface is not drawn, so that one seen through is seen through once.
//! - It is seen from [`draw::EYE`] and not from far away, and 1 is half the width of the picture, not of its shorter
//!   side.
//! - [`draw::View`] is not panned, nor zoomed by the wheel.
//! - [`draw::Camera`] is also asked where a point is seen, for what is pressed and written on the picture.
//! - [`draw::spread_colors`], for a picture drawn larger than it is as the solids move.
//! - [`draw::draw`] starts no thread where there is one alone, as on the web.
//! - It is looked whether a picture is still wanted by the samples gone over too: a few triangles may be as large as
//!   the picture, one over another.
//!
//! x goes to the right, y up, and z toward whoever looks at the front.

pub mod draw;

use std::array::from_fn;

pub struct Model {
    /// The corners of the triangles.
    pub(super) points: Vec<[f32; 3]>,
    /// Which way the surface faces at each corner: 0 where its triangles are flat.
    pub(super) normals: Vec<[f32; 3]>,
    /// The color of each corner, which its part's is multiplied by.
    pub(super) colors: Vec<[u8; 4]>,
    pub(super) triangles: Vec<[u32; 3]>,
    pub(super) parts: Vec<Part>,
}

/// Triangles painted alike.
pub(super) struct Part {
    /// How many they are, after those of the parts before it.
    pub(super) count: usize,
    pub(super) paint: Paint,
    /// They have no way in, and go counterclockwise seen from out of them.
    pub(super) shut: bool,
}

#[derive(Clone, Copy)]
pub(super) struct Paint {
    /// Red, green and blue as a screen shows them, and how much it hides, each up to 1.
    pub(super) color: [f32; 4],
    pub(super) hides: Hides,
}

/// How a paint hides what is behind it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Hides {
    All,
    /// As much as it says.
    Partly,
}

pub(super) const WHITE: [u8; 4] = [255; 4];

fn minus(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    from_fn(|axis| a[axis] - b[axis])
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// `a` made 1 long; none when it is of no length to tell which way it goes.
pub(super) fn unit(a: [f32; 3]) -> Option<[f32; 3]> {
    let length = dot(a, a).sqrt();
    (length > 0. && length.is_finite()).then(|| a.map(|side| side / length))
}
