// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A card's solids as triangles, and how they are looked at and painted (`model/draw.rs`) as [`crate::triangles`] draws
//! them, which draws the Viewer's models too. It knows nothing of the cards whose solids are made into one
//! (`cards/scene.rs`). Gasho Canary's alone.
//!
//! What is meant to be different from the Viewer's:
//!
//! - It is seen from [`draw::EYE`] and not from far away, and 1 is half the width of the picture, not of its shorter
//!   side.
//! - [`Part::shut`]: the back of a shut surface is not drawn, so that one seen through is seen through once.
//! - Its colors are as they are told, black too: an agent chose them.
//! - There are no pictures on it, and it is not panned, nor zoomed by the wheel.
//! - It is also asked where a point is seen ([`draw::View::camera`]), for what is pressed and written on the picture.

pub mod draw;

use crate::triangles::{self, Back, Mesh, Painted, Seen, Spread};

pub struct Model {
    /// The corners of the triangles.
    pub points: Vec<[f32; 3]>,
    /// Which way the surface faces at each corner: 0 where its triangles are flat.
    pub normals: Vec<[f32; 3]>,
    /// The color of each corner, which its part's is multiplied by.
    pub colors: Vec<[u8; 4]>,
    pub triangles: Vec<[u32; 3]>,
    pub parts: Vec<Part>,
}

/// Triangles painted alike.
pub struct Part {
    /// How many they are, after those of the parts before it.
    pub count: usize,
    pub paint: Paint,
    /// They have no way in, and go counterclockwise seen from out of them.
    pub shut: bool,
}

#[derive(Clone, Copy)]
pub struct Paint {
    /// Red, green and blue as a screen shows them, and how much it hides, each up to 1.
    pub color: [f32; 4],
    pub hides: Hides,
}

/// How a paint hides what is behind it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Hides {
    All,
    /// As much as it says.
    Partly,
}

impl Painted for Model {
    type Part = Part;
    // What is said to be seen through is, however little.
    const SOLID: f32 = f32::INFINITY;
    const CELL: Option<usize> = None;

    fn mesh(&self) -> Mesh<'_> {
        Mesh {
            points: &self.points,
            normals: &self.normals,
            colors: &self.colors,
            triangles: &self.triangles,
        }
    }

    fn parts(&self) -> &[Part] {
        &self.parts
    }

    fn count(part: &Part) -> usize {
        part.count
    }

    fn back(part: &Part) -> Back {
        if part.shut { Back::Hidden } else { Back::Seen }
    }

    fn seen_through(part: &Part) -> Option<f32> {
        (part.paint.hides == Hides::Partly).then_some(part.paint.color[3])
    }

    #[inline]
    fn colors<'a>(&'a self, part: &'a Part, seen: &Seen) -> impl triangles::Colors {
        let paint = part.paint.color;
        let shades = seen.lit().map(|(color, light)| {
            let [red, green, blue, hides] = color.map(f32::from);
            [
                paint[0] * red * light,
                paint[1] * green * light,
                paint[2] * blue * light,
                paint[3] * hides / 255.,
            ]
        });
        let shade = (shades[0] != shades[1] || shades[0] != shades[2]).then(|| seen.spread(shades));
        Colors {
            first: shades[0],
            shade,
        }
    }
}

/// The colors of a triangle, lit.
struct Colors {
    /// That at its first corner, which all of it has where there is no `shade`.
    first: [f32; 4],
    shade: Option<Spread<4>>,
}

impl triangles::Colors for Colors {
    #[inline(always)]
    fn at(&self, x: f32, y: f32) -> Option<[f32; 4]> {
        Some(self.shade.as_ref().map_or(self.first, |shade| shade.at(x, y)))
    }
}
