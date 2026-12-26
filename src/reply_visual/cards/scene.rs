// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The solids of a card's `Scene`: made into the triangles that are drawn ([`crate::reply_visual::model`]), and where on
//! the picture what is written and pressed is.
//!
//! The solids are an agent's, and are not trusted: the triangles are no more than [`MOST`] whatever they are, a solid
//! with a number that is none is left out, and one far off is no further than [`FARTHEST`].

use std::array::from_fn;
use std::f64::consts::{PI, TAU};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::mem::discriminant;
use std::sync::Arc;

use g2rusl::tree::{Body, Color, Press, Scene, Solid, Theme};

use crate::reply_visual::model::draw::{Camera, View};
use crate::reply_visual::model::{Hides, Model, Paint, Part, WHITE, unit};

#[cfg(test)]
mod tests;

/// The most triangles a scene is made of: with more, all of its solids are made of fewer.
pub const MOST: usize = 100_000;
/// The furthest a corner is from the middle, in halves of the picture's width.
const FARTHEST: f64 = 1e3;
/// How far from round a round solid is at most, in pixels, where the triangles are enough for it.
const ROUND: f64 = 0.2;
/// The most sides one has around it, and the fewest.
const SIDES: (f64, f64) = (128., 6.);
/// The least a tube is drawn wide, from its middle, in pixels: a thinner one would be seen in pieces.
const THINNEST: f64 = 0.6;

type Point = [f64; 3];

/// Where the solids of a body are.
#[derive(Clone, Copy)]
struct Place {
    at: Point,
    /// Where each axis goes.
    axes: [Point; 3],
    scale: f64,
}

impl Place {
    const WHOLE: Self = Self {
        at: [0.; 3],
        axes: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]],
        scale: 1.,
    };

    fn way(&self, way: Point) -> Point {
        from_fn(|to| (0..3).map(|axis| self.axes[axis][to] * way[axis]).sum::<f64>() * self.scale)
    }

    fn point(&self, point: Point) -> Point {
        let way = self.way(point);
        from_fn(|to| self.at[to] + way[to])
    }

    /// That of a body in this one: turned around z, then x, then y, by degrees.
    fn inside(&self, at: Point, [x, y, z]: Point, scale: f64) -> Self {
        let turn = |a: f64, b: f64, angle: f64| {
            let (sin, cos) = angle.to_radians().sin_cos();
            (a * cos - b * sin, a * sin + b * cos)
        };
        let turned = |[a, b, c]: Point| {
            let (a, b) = turn(a, b, z);
            let (b, c) = turn(b, c, x);
            let (c, a) = turn(c, a, y);
            [a, b, c]
        };
        let whole = Self { scale: 1., ..*self };
        Self {
            at: self.point(at),
            axes: Self::WHOLE.axes.map(|axis| whole.way(turned(axis))),
            scale: self.scale * scale,
        }
    }
}

/// A solid that is no body, where it is.
struct Placed<'a> {
    body: &'a Body,
    place: Place,
    opacity: f64,
    /// Which of the presses of the scene it is.
    press: Option<usize>,
}

/// What is pressed in a scene, in the order it is written, and the one it is in.
struct Pressed<'a> {
    press: &'a Press,
    inside: Option<usize>,
}

#[derive(Default)]
struct Laid<'a> {
    solids: Vec<Placed<'a>>,
    presses: Vec<Pressed<'a>>,
}

impl<'a> Laid<'a> {
    fn of(scene: &'a Scene) -> Self {
        let mut laid = Self::default();
        laid.lay(&scene.solids, &Place::WHOLE, 1., None);
        laid
    }

    fn lay(&mut self, solids: &'a [Solid], place: &Place, opacity: f64, inside: Option<usize>) {
        for solid in solids {
            let opacity = opacity * solid.opacity;
            let press = match &solid.press {
                Some(press) => {
                    self.presses.push(Pressed { press, inside });
                    Some(self.presses.len() - 1)
                }
                None => inside,
            };
            if let Body::Body {
                x,
                y,
                z,
                turn_x,
                turn_y,
                turn_z,
                scale,
                solids,
            } = &solid.form
            {
                let place = place.inside([*x, *y, *z], [*turn_x, *turn_y, *turn_z], *scale);
                self.lay(solids, &place, opacity, press);
            } else if opacity > 0. {
                self.solids.push(Placed {
                    body: &solid.form,
                    place: *place,
                    opacity,
                    press,
                });
            }
        }
    }
}

/// The presses of a scene, in the order it is written: a body's before those in it.
pub fn presses(scene: &Scene) -> Vec<&Press> {
    Laid::of(scene).presses.iter().map(|pressed| pressed.press).collect()
}

/// Gives each number of a scene to `each`, but how large its picture is, which it is laid out by.
pub fn numbers(scene: &mut Scene, each: &mut impl FnMut(&mut f64)) {
    fn of(solids: &mut [Solid], each: &mut impl FnMut(&mut f64)) {
        for solid in solids {
            each(&mut solid.opacity);
            match &mut solid.form {
                Body::Body {
                    x,
                    y,
                    z,
                    turn_x,
                    turn_y,
                    turn_z,
                    scale,
                    solids,
                } => {
                    [x, y, z, turn_x, turn_y, turn_z, scale]
                        .into_iter()
                        .for_each(&mut *each);
                    of(solids, each);
                }
                Body::Sphere { x, y, z, r, .. } => {
                    [x, y, z, r].into_iter().for_each(&mut *each);
                }
                Body::Box { x, y, z, w, h, d, .. } => {
                    [x, y, z, w, h, d].into_iter().for_each(&mut *each);
                }
                Body::Tube {
                    x1,
                    y1,
                    z1,
                    x2,
                    y2,
                    z2,
                    r,
                    r2,
                    ..
                } => {
                    [x1, y1, z1, x2, y2, z2, r, r2].into_iter().for_each(&mut *each);
                }
                Body::Surface {
                    heights, w, d, x, y, z, ..
                } => {
                    [w, d, x, y, z].into_iter().for_each(&mut *each);
                    heights.iter_mut().flatten().for_each(&mut *each);
                }
                Body::Mark { x, y, z, .. } => {
                    [x, y, z].into_iter().for_each(&mut *each);
                }
            }
        }
    }
    [&mut scene.size, &mut scene.yaw, &mut scene.pitch]
        .into_iter()
        .for_each(&mut *each);
    of(&mut scene.solids, each);
}

/// What the numbers of a scene are of: those of one with the same solids go to where they are set.
pub fn kind(scene: &Scene) -> u64 {
    fn of(solids: &[Solid], hasher: &mut DefaultHasher) {
        solids.len().hash(hasher);
        for solid in solids {
            discriminant(&solid.form).hash(hasher);
            match &solid.form {
                Body::Body { solids, .. } => of(solids, hasher),
                Body::Surface { heights, .. } => {
                    [heights.len(), heights.first().map_or(0, Vec::len)].hash(hasher);
                }
                _ => {}
            }
        }
    }
    let mut hasher = DefaultHasher::new();
    of(&scene.solids, &mut hasher);
    hasher.finish()
}

/// The way a scene is looked at, turned `by` so far, in radians, from the way it says.
pub fn view(scene: &Scene, by: [f32; 2]) -> View {
    let sound = |degrees: f64| if degrees.is_finite() { degrees } else { 0. };
    View {
        yaw: sound(scene.yaw).rem_euclid(360.).to_radians() as f32 + by[0],
        pitch: sound(scene.pitch).to_radians() as f32 + by[1],
        zoom: 1.,
    }
    // No further than from right over it, or right under.
    .turned([0.; 2])
}

/// `point` from the middle of the picture, whose width is 2 and holds twice `half`: none where a number of it is none.
fn seen(point: Point, half: f64) -> Option<[f32; 3]> {
    let point = point.map(|side| side / half);
    (!point.iter().any(|side| side.is_nan())).then(|| point.map(|side| side.clamp(-FARTHEST, FARTHEST) as f32))
}

/// Half of what the width of the picture holds.
fn half(scene: &Scene) -> f64 {
    let half = scene.size / 2.;
    if half.is_finite() && half > 0. { half } else { 1. }
}

/// A scene as it is drawn.
pub struct Made {
    pub model: Model,
    /// Which of the presses of the scene each part of the model is.
    presses: Vec<Option<usize>>,
}

/// How a solid is cut into triangles.
enum Cut {
    Ball {
        rows: usize,
        sides: usize,
    },
    Block,
    Tube {
        sides: usize,
    },
    /// Its rows and columns, by the numbers of its heights.
    Land {
        rows: Vec<usize>,
        columns: Vec<usize>,
    },
}

impl Cut {
    /// `fine` of it all, up to 1, in a picture of `pixels` to a length of 1.
    fn of(placed: &Placed, pixels: f64, fine: f64) -> Option<Self> {
        let pixels = pixels * placed.place.scale.abs();
        let sides = |r: f64| {
            // The sides of a circle are as far from it as its radius by the cosine of half of each.
            let sides = PI * (r * pixels / ROUND / 2.).sqrt();
            // Not `clamp`, for one that is none.
            (sides.min(SIDES.0) * fine).max(SIDES.1).ceil() as usize
        };
        Some(match placed.body {
            Body::Sphere { r, .. } => {
                let sides = sides(*r);
                Self::Ball {
                    rows: sides.div_ceil(2),
                    sides,
                }
            }
            Body::Box { .. } => Self::Block,
            Body::Tube { r, r2, .. } => Self::Tube {
                sides: sides(r.max(*r2)),
            },
            Body::Surface { heights, w, d, .. } => {
                let across = heights.iter().map(Vec::len).min().unwrap_or(0);
                if heights.len() < 2 || across < 2 {
                    return None;
                }
                let picked = |count: usize, long: f64| {
                    // No smaller than two pixels.
                    let cells = ((count - 1) as f64).min(long * pixels / 2.);
                    let cells = ((cells * fine).ceil() as usize).max(1);
                    (0..=cells).map(|at| at * (count - 1) / cells).collect()
                };
                Self::Land {
                    rows: picked(heights.len(), *d),
                    columns: picked(across, *w),
                }
            }
            Body::Body { .. } | Body::Mark { .. } => return None,
        })
    }

    fn count(&self) -> usize {
        match self {
            Self::Ball { rows, sides } => 2 * (rows - 1) * sides,
            Self::Block => 12,
            Self::Tube { sides } => 4 * sides,
            Self::Land { rows, columns } => 2 * (rows.len() - 1) * (columns.len() - 1),
        }
    }
}

/// The colors of a solid at its least and at its most: none where it is not painted.
fn colors(body: &Body, theme: Theme) -> Option<[[u8; 3]; 2]> {
    let (from, to): (Color, Color) = match body {
        Body::Sphere { color, .. } | Body::Box { color, .. } | Body::Tube { color, .. } => (*color, *color),
        Body::Surface { color, color2, .. } => (*color, *color2),
        Body::Body { .. } | Body::Mark { .. } => return None,
    };
    let from = from.rgb(theme)?;
    Some([from, to.rgb(theme).unwrap_or(from)])
}

/// The middle of a solid, by which those seen through are drawn one over another.
fn middle(body: &Body) -> Point {
    match body {
        Body::Tube {
            x1, y1, z1, x2, y2, z2, ..
        } => [(x1 + x2) / 2., (y1 + y2) / 2., (z1 + z2) / 2.],
        Body::Body { x, y, z, .. }
        | Body::Sphere { x, y, z, .. }
        | Body::Box { x, y, z, .. }
        | Body::Surface { x, y, z, .. }
        | Body::Mark { x, y, z, .. } => [*x, *y, *z],
    }
}

impl Made {
    /// `scene` on a card of `theme`, for a picture that looks at it as `view`, and in which its width is `width` pixels.
    pub fn new(scene: &Scene, theme: Theme, view: View, width: f32) -> Self {
        let half = half(scene);
        let pixels = f64::from(width) / 2. / half;
        let camera = Camera::new(view, [2., 2.]);
        let laid = Laid::of(scene);
        let mut solids: Vec<(f32, &Placed, [[u8; 3]; 2])> = (laid.solids.iter())
            .filter_map(|placed| {
                let colors = colors(placed.body, theme)?;
                let near = if placed.opacity >= 1. {
                    f32::NEG_INFINITY
                } else {
                    camera.turned(seen(placed.place.point(middle(placed.body)), half)?)[2]
                };
                Some((near, placed, colors))
            })
            .collect();
        // What is seen through is drawn from the farthest.
        solids.sort_by(|(a, ..), (b, ..)| a.total_cmp(b));

        let cut = |fine: f64| -> Vec<Option<Cut>> {
            (solids.iter())
                .map(|(_, placed, _)| Cut::of(placed, pixels, fine))
                .collect()
        };
        let mut fine = 1.;
        let mut cuts = cut(fine);
        // It comes to an end: the fewest triangles of all the solids there can be are fewer.
        while cuts.iter().flatten().map(Cut::count).sum::<usize>() > MOST {
            fine *= 0.8;
            cuts = cut(fine);
        }
        let mut making = Making {
            half,
            thinnest: THINNEST / pixels,
            place: Place::WHOLE,
            broken: false,
            model: Model {
                points: Vec::new(),
                normals: Vec::new(),
                colors: Vec::new(),
                triangles: Vec::new(),
                parts: Vec::new(),
            },
        };
        let mut presses = Vec::new();
        for ((_, placed, colors), cut) in solids.iter().zip(cuts) {
            if let Some(cut) = cut
                && making.solid(placed, *colors, &cut)
            {
                presses.push(placed.press);
            }
        }
        Self {
            model: making.model,
            presses,
        }
    }

    /// Which press of the scene is nearest at `at` of the picture as `camera` sees it: none where nothing is, and none
    /// inside where the nearest is not pressed.
    pub fn at(&self, camera: &Camera, [x, y]: [f32; 2]) -> Option<Option<usize>> {
        let model = &self.model;
        let mut nearest: Option<(f32, Option<usize>)> = None;
        let mut start = 0;
        for (part, press) in model.parts.iter().zip(&self.presses) {
            for corners in &model.triangles[start..start + part.count] {
                let [a, b, c] = corners.map(|corner| camera.sample(model.points[corner as usize]));
                let area = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
                let to_b = ((x - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (y - a[1])) / area;
                let to_c = ((b[0] - a[0]) * (y - a[1]) - (x - a[0]) * (b[1] - a[1])) / area;
                // Of one seen from its edge, neither is a number.
                if !(to_b >= 0. && to_c >= 0. && to_b + to_c <= 1.) {
                    continue;
                }
                let near = a[2] + (b[2] - a[2]) * to_b + (c[2] - a[2]) * to_c;
                if nearest.is_none_or(|(before, _)| near > before) {
                    nearest = Some((near, *press));
                }
            }
            start += part.count;
        }
        nearest.map(|(_, press)| press)
    }
}

/// A model being made.
struct Making {
    half: f64,
    thinnest: f64,
    /// Where the solid being made is.
    place: Place,
    /// It has a number that is none.
    broken: bool,
    model: Model,
}

/// The cross product of `a` and `b`.
fn cross(a: Point, b: Point) -> Point {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn plus(a: Point, b: Point, times: f64) -> Point {
    from_fn(|axis| a[axis] + b[axis] * times)
}

impl Making {
    /// Adds a solid: false where none is, as a number of it is none.
    fn solid(&mut self, placed: &Placed, colors: [[u8; 3]; 2], cut: &Cut) -> bool {
        let (points, triangles) = (self.model.points.len(), self.model.triangles.len());
        self.place = placed.place;
        self.broken = false;
        match (placed.body, cut) {
            (Body::Sphere { x, y, z, r, .. }, Cut::Ball { rows, sides }) => {
                self.ball([*x, *y, *z], *r, *rows, *sides);
            }
            (Body::Box { x, y, z, w, h, d, .. }, _) => self.block([*x, *y, *z], [*w, *h, *d]),
            (
                Body::Tube {
                    x1,
                    y1,
                    z1,
                    x2,
                    y2,
                    z2,
                    r,
                    r2,
                    ..
                },
                Cut::Tube { sides },
            ) => self.tube([[*x1, *y1, *z1], [*x2, *y2, *z2]], [*r, *r2], *sides),
            (
                Body::Surface {
                    heights, w, d, x, y, z, ..
                },
                Cut::Land { rows, columns },
            ) => self.land(heights, [*x, *y, *z], [*w, *d], rows, columns, colors),
            _ => {}
        }
        let count = self.model.triangles.len() - triangles;
        if self.broken || count == 0 {
            self.model.points.truncate(points);
            self.model.normals.truncate(points);
            self.model.colors.truncate(points);
            self.model.triangles.truncate(triangles);
            return false;
        }
        let shut = !matches!(cut, Cut::Land { .. });
        // Seen in a mirror, what went counterclockwise goes the other way.
        if self.place.scale < 0. {
            for corners in &mut self.model.triangles[triangles..] {
                corners.swap(1, 2);
            }
        }
        // The corners of a land have its colors themselves.
        let color = if shut { colors[0] } else { [255; 3] };
        let [r, g, b] = color.map(|channel| f32::from(channel) / 255.);
        let hides = if placed.opacity >= 1. {
            Hides::All
        } else {
            Hides::Partly
        };
        self.model.parts.push(Part {
            count,
            paint: Paint {
                color: [r, g, b, placed.opacity as f32],
                hides,
            },
            shut,
        });
        true
    }

    fn corner(&mut self, point: Point, normal: Point, color: [u8; 4]) -> u32 {
        let point = seen(self.place.point(point), self.half);
        self.broken |= point.is_none();
        self.model.points.push(point.unwrap_or_default());
        let normal = unit(self.place.way(normal).map(|side| side as f32));
        self.model.normals.push(normal.unwrap_or_default());
        self.model.colors.push(color);
        self.model.points.len() as u32 - 1
    }

    /// The two triangles between four corners.
    fn four(&mut self, [a, b, c, d]: [u32; 4]) {
        self.model.triangles.extend([[a, b, c], [a, c, d]]);
    }

    fn ball(&mut self, at: Point, r: f64, rows: usize, sides: usize) {
        let first = self.model.points.len() as u32;
        let across = sides as u32 + 1;
        for row in 0..=rows {
            let (out, up) = (row as f64 / rows as f64 * PI).sin_cos();
            for side in 0..=sides {
                let (z, x) = (side as f64 / sides as f64 * TAU).sin_cos();
                let way = [out * x, up, out * z];
                self.corner(plus(at, way, r), way, WHITE);
            }
        }
        for row in 0..rows as u32 {
            for side in 0..sides as u32 {
                let a = first + row * across + side;
                // Those at its ends are of one triangle each.
                if row > 0 {
                    self.model.triangles.push([a, a + 1, a + across]);
                }
                if row + 1 < rows as u32 {
                    self.model.triangles.push([a + 1, a + across + 1, a + across]);
                }
            }
        }
    }

    fn block(&mut self, at: Point, sides: Point) {
        for axis in 0..3 {
            for side in [1., -1.] {
                let mut normal = [0.; 3];
                normal[axis] = side;
                let corners = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]].map(|[u, v]| {
                    let mut way = normal;
                    way[(axis + 1) % 3] = u;
                    way[(axis + 2) % 3] = v;
                    let point = from_fn(|axis| at[axis] + way[axis] * sides[axis] / 2.);
                    self.corner(point, normal, WHITE)
                });
                let [a, b, c, d] = corners;
                self.four(if side > 0. { corners } else { [d, c, b, a] });
            }
        }
    }

    fn tube(&mut self, ends: [Point; 2], r: [f64; 2], sides: usize) {
        let along = plus(ends[1], ends[0], -1.);
        let long = along.iter().map(|side| side * side).sum::<f64>().sqrt();
        // One of no length is as round as it is wide all the same.
        let along = if long > 0. {
            along.map(|side| side / long)
        } else {
            [0., 1., 0.]
        };
        let least = self.thinnest / self.place.scale.abs();
        let r = r.map(|r| if r > 0. { r.max(least) } else { 0. });
        let other = if along[1].abs() > 0.9 {
            [1., 0., 0.]
        } else {
            [0., 1., 0.]
        };
        let u = cross(along, other);
        let wide = u.iter().map(|side| side * side).sum::<f64>().sqrt();
        let u = u.map(|side| side / wide);
        // `u`, `v` and `along` are as x, y and z.
        let v = cross(along, u);
        let leans = if long > 0. { (r[0] - r[1]) / long } else { 0. };
        let ways: Vec<Point> = (0..=sides)
            .map(|side| {
                let (sin, cos) = (side as f64 / sides as f64 * TAU).sin_cos();
                from_fn(|axis| u[axis] * cos + v[axis] * sin)
            })
            .collect();
        let ring = |making: &mut Self, end: usize, normal: &dyn Fn(Point) -> Point| -> Vec<u32> {
            (ways.iter())
                .map(|way| making.corner(plus(ends[end], *way, r[end]), normal(*way), WHITE))
                .collect()
        };
        let lean = |way: Point| plus(way, along, leans);
        let (from, to) = (ring(self, 0, &lean), ring(self, 1, &lean));
        for side in 0..sides {
            self.four([from[side], from[side + 1], to[side + 1], to[side]]);
        }
        for (end, out) in [(0, -1.), (1, 1.)] {
            if r[end] <= 0. {
                continue;
            }
            let normal = along.map(|side| side * out);
            let middle = self.corner(ends[end], normal, WHITE);
            let around = ring(self, end, &|_| normal);
            for side in 0..sides {
                let (a, b) = (around[side], around[side + 1]);
                (self.model.triangles).push(if out > 0. { [middle, a, b] } else { [middle, b, a] });
            }
        }
    }

    fn land(
        &mut self,
        heights: &[Vec<f64>],
        at: Point,
        [w, d]: [f64; 2],
        rows: &[usize],
        columns: &[usize],
        colors: [[u8; 3]; 2],
    ) {
        let across = columns.last().map_or(1, |last| last + 1);
        let deep = heights.len();
        let (low, high) = extent(heights);
        let first = self.model.points.len() as u32;
        // From one before it to one after it, or from itself at an edge.
        let about = |at: usize, count: usize| (at.saturating_sub(1), (at + 1).min(count - 1));
        for &row in rows {
            for &column in columns {
                let height = heights[row][column];
                let place = |at: usize, count: usize| at as f64 / (count - 1) as f64 - 0.5;
                let point = [
                    at[0] + place(column, across) * w,
                    at[1] + height,
                    at[2] + place(row, deep) * d,
                ];
                let ((left, right), (back, front)) = (about(column, across), about(row, deep));
                let slope = |rise: f64, cells: usize, long: f64, count: usize| {
                    rise / (cells as f64 * long / (count - 1) as f64)
                };
                let normal = [
                    -slope(heights[row][right] - heights[row][left], right - left, w, across),
                    1.,
                    -slope(heights[front][column] - heights[back][column], front - back, d, deep),
                ];
                let part = if high > low { (height - low) / (high - low) } else { 0. };
                let mixed = |channel: usize| {
                    let [from, to] = colors.map(|color| f64::from(color[channel]));
                    (from + (to - from) * part + 0.5) as u8
                };
                self.corner(point, normal, [mixed(0), mixed(1), mixed(2), 255]);
            }
        }
        let wide = columns.len() as u32;
        for row in 0..rows.len() as u32 - 1 {
            for column in 0..wide - 1 {
                let a = first + row * wide + column;
                self.four([a, a + wide, a + wide + 1, a + 1]);
            }
        }
    }
}

/// The least and the most of `heights`.
fn extent(heights: &[Vec<f64>]) -> (f64, f64) {
    (heights.iter().flatten()).fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), &height| {
        (low.min(height), high.max(height))
    })
}

/// A box on the picture: its left, top, right and bottom.
pub type Around = [f32; 4];

/// The box each press of a scene is seen in, looked at as `view`, in the lengths of its picture and no further than
/// that: none where nothing of it is seen.
pub fn around(scene: &Scene, view: View) -> Vec<Option<Around>> {
    let laid = Laid::of(scene);
    let half = half(scene);
    let size = [scene.width as f32, scene.height as f32];
    let camera = Camera::new(view, size);
    let mut boxes: Vec<Option<Around>> = vec![None; laid.presses.len()];
    let mut put = |mut press: Option<usize>, [x, y]: [f32; 2], r: f32| {
        while let Some(at) = press {
            let around = boxes[at].get_or_insert([f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY]);
            *around = [
                around[0].min(x - r),
                around[1].min(y - r),
                around[2].max(x + r),
                around[3].max(y + r),
            ];
            press = laid.presses[at].inside;
        }
    };
    for placed in laid.solids.iter().filter(|placed| placed.press.is_some()) {
        let mut point = |point: Point, r: f64| {
            if let Some(point) = seen(placed.place.point(point), half) {
                let [x, y, _] = camera.sample(point);
                let r = f64::from(camera.grown(point)) * r * placed.place.scale.abs() / half * f64::from(size[0]) / 2.;
                put(placed.press, [x, y], if r.is_finite() { r as f32 } else { 0. });
            }
        };
        let mut corners = |at: Point, low: Point, high: Point| {
            for corner in 0..8 {
                point(
                    from_fn(|axis| {
                        at[axis]
                            + if (corner >> axis) & 1 == 0 {
                                low[axis]
                            } else {
                                high[axis]
                            }
                    }),
                    0.,
                );
            }
        };
        match placed.body {
            Body::Sphere { x, y, z, r, .. } => point([*x, *y, *z], *r),
            Body::Box { x, y, z, w, h, d, .. } => {
                let half = [w / 2., h / 2., d / 2.];
                corners([*x, *y, *z], half.map(|side| -side), half);
            }
            Body::Tube {
                x1,
                y1,
                z1,
                x2,
                y2,
                z2,
                r,
                r2,
                ..
            } => {
                point([*x1, *y1, *z1], *r);
                point([*x2, *y2, *z2], *r2);
            }
            Body::Surface {
                heights, w, d, x, y, z, ..
            } if !heights.is_empty() => {
                let (low, high) = extent(heights);
                corners([*x, *y, *z], [-w / 2., low, -d / 2.], [w / 2., high, d / 2.]);
            }
            Body::Mark { x, y, z, .. } => point([*x, *y, *z], 0.),
            _ => {}
        }
    }
    let within = |[left, top, right, bottom]: Around| {
        let around = [left.max(0.), top.max(0.), right.min(size[0]), bottom.min(size[1])];
        (around[0] <= around[2] && around[1] <= around[3]).then_some(around)
    };
    boxes.into_iter().map(|around| around.and_then(within)).collect()
}

/// A `Mark`: its words and where on the picture it is, in the lengths of that.
#[derive(Clone, Debug, PartialEq)]
pub struct Marked {
    pub text: Arc<str>,
    pub at: [f32; 2],
    pub opacity: f32,
    /// Which of the presses of the scene it is.
    pub press: Option<usize>,
}

/// The marks of a scene looked at as `view`, those outside its picture aside. They are over its solids whatever is in
/// front of them, for their words to be read.
pub fn marks(scene: &Scene, view: View) -> Vec<Marked> {
    let half = half(scene);
    let size = [scene.width as f32, scene.height as f32];
    let camera = Camera::new(view, size);
    (Laid::of(scene).solids.iter())
        .filter_map(|placed| {
            let Body::Mark { x, y, z, text } = placed.body else {
                return None;
            };
            let [x, y, _] = camera.sample(seen(placed.place.point([*x, *y, *z]), half)?);
            let inside = (0. ..=size[0]).contains(&x) && (0. ..=size[1]).contains(&y);
            inside.then(|| Marked {
                text: text.clone(),
                at: [x, y],
                opacity: placed.opacity.clamp(0., 1.) as f32,
                press: placed.press,
            })
        })
        .collect()
}

/// Where the words of a mark at `at`, `words` wide and high, are in a picture of `room`: right of it, left of it where
/// there is no room for them there, and inside in any case.
pub fn beside([x, y]: [f32; 2], words: [f32; 2], room: [f32; 2]) -> [f32; 2] {
    /// From the mark to its words.
    const GAP: f32 = 8.;
    let right = x + GAP;
    let left = x - GAP - words[0];
    let left = if right + words[0] > room[0] && left >= 0. {
        left
    } else {
        right
    };
    let top = y - words[1] / 2.;
    [
        left.min(room[0] - words[0]).max(0.),
        top.min(room[1] - words[1]).max(0.),
    ]
}
