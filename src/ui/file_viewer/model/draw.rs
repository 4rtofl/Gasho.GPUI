// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! How a model is looked at, and what it is painted with as `gasho_gpui::triangles` draws it, which draws the solids of a
//! reply's card too. It is seen from far away, where what is behind is as large as what is in front. What is black is
//! seen lighter than it is, and how near what is in the picture is, is kept for what a press holds ([`Depths`]).

use std::array::from_fn;
use std::f32::consts::FRAC_PI_2;
use std::iter::successors;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use gasho_gpui::triangles::{self, Back, Camera, IN_ROWS, Mesh, Painted, Seen, Spread, WHITE, dot, minus};

use super::{Hides, Model, Paint, Part, Picture, Pixels, Wrap};

/// How much of the box a model fills at most, before it is zoomed.
const FILLED: f32 = 0.95;
const MOST_ZOOM: f32 = 50.;
/// How far it is turned by a drag of one pixel before it is zoomed, in radians.
const TURN: f32 = 0.01;
/// What is seen of black, as its surface gives back some of the light: on the dark of the window it would tell no form.
const BLACK: f32 = 0.3 * 255.;
/// By how much a share may be told as less than it is, by rounding.
const ROUNDED: f32 = 1e-4;
/// How many pixels across what [`Depths`] tells apart is.
const CELL: usize = 2;

/// The way a model is looked at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::ui::file_viewer) struct View {
    /// How far it is turned to the right, and then toward who looks at it, in radians.
    yaw: f32,
    pitch: f32,
    zoom: f32,
    /// The place in it that is in the middle of the box. Of those behind one another there, it is the nearest it may be.
    about: [f32; 3],
}

impl View {
    pub(in crate::ui::file_viewer) const FRONT: Self = Self {
        yaw: 0.,
        pitch: 0.,
        zoom: 1.,
        about: [0.; 3],
    };
    pub(in crate::ui::file_viewer) const TOP: Self = Self {
        pitch: FRAC_PI_2,
        ..Self::FRONT
    };
    /// From the right.
    pub(in crate::ui::file_viewer) const SIDE: Self = Self {
        yaw: -FRAC_PI_2,
        ..Self::FRONT
    };

    /// How a model of `size` is looked at first: from the front, or, where little of it is seen from there, as of a plate
    /// that lies, from where the most is.
    pub(in crate::ui::file_viewer) fn first([width, height, depth]: [f64; 3]) -> Self {
        let (top, side) = (width * depth, height * depth);
        if width * height * 10. >= top.max(side) {
            Self::FRONT
        } else if top >= side {
            Self::TOP
        } else {
            Self::SIDE
        }
    }

    /// Whether anything of a model of `size` is seen from here: a sheet is not, from its edge.
    pub(in crate::ui::file_viewer) fn shows(&self, size: [f64; 3]) -> bool {
        let [_, _, near] = self.ways();
        // Along the axis it is seen along, nothing is seen of how large it is.
        let along = (1..3).fold(0, |most, axis| {
            if near[axis].abs() > near[most].abs() {
                axis
            } else {
                most
            }
        });
        size[(along + 1) % 3] > 0. && size[(along + 2) % 3] > 0.
    }

    /// Turned by a drag of so many pixels to the right and down: what is in front goes with the pointer, as fast however
    /// far it is zoomed.
    pub(in crate::ui::file_viewer) fn turned(self, [right, down]: [f32; 2]) -> Self {
        let turn = TURN / self.zoom;
        Self {
            yaw: self.yaw + right * turn,
            pitch: (self.pitch + down * turn).clamp(-FRAC_PI_2, FRAC_PI_2),
            ..self
        }
    }

    /// Turned by a drag of so many pixels while what is `held` stays where it is seen, as far as the model, which reaches
    /// `half` from its middle along each axis, does not leave the box.
    pub(in crate::ui::file_viewer) fn turned_about(self, by: [f32; 2], held: &Held, half: [f32; 3]) -> Self {
        let view = self.turned(by);
        let ways = view.ways();
        let from_there = |axis: usize| (0..3).map(|way| ways[way][axis] * held.seen[way]).sum::<f32>();
        view.with_middle(from_fn(|axis| held.place[axis] - from_there(axis)), half)
    }

    /// What a press at `at` holds, so far to the right of the middle of a box of `size` and down from it: what the picture
    /// that is there, of the `depths`, has at that place, or else in its middle. Where neither is anything, the model is
    /// turned about what is as near as its own middle.
    pub(in crate::ui::file_viewer) fn held(&self, at: [f32; 2], size: [f32; 2], depths: Option<&Depths>) -> Held {
        let seen = depths.and_then(|depths| [at, [0.; 2]].into_iter().find_map(|at| depths.seen(at, size)));
        let place = seen.unwrap_or_else(|| {
            let [_, _, near] = self.ways();
            let nearer = dot(near, self.about);
            from_fn(|axis| self.about[axis] - near[axis] * nearer)
        });
        Held::new(place, self)
    }

    /// Zoomed by `factor` about `at`, so far to the right of the middle of a box of `size` and down from it. It does not
    /// get smaller than it fits, nor leaves the box. The model reaches `half` from its middle along each axis.
    pub(in crate::ui::file_viewer) fn zoomed(self, factor: f32, at: [f32; 2], size: [f32; 2], half: [f32; 3]) -> Self {
        let zoom = (self.zoom * factor).clamp(1., MOST_ZOOM);
        if zoom == self.zoom {
            return self;
        }
        // Past the model, it is zoomed about the nearest of it.
        let [_, _, near] = self.ways();
        let there = moved_into(half, self.under(at, size), near);
        // It stays there, as what is in the middle goes toward it, or away from it as the model is made smaller.
        let left = self.zoom / zoom;
        let about = from_fn(|axis| there[axis] + (self.about[axis] - there[axis]) * left);
        Self { zoom, ..self }.with_middle(about, half)
    }

    /// With `about` in the middle of the box, or what is seen nearest to it for which the model does not leave the box.
    fn with_middle(self, about: [f32; 3], half: [f32; 3]) -> Self {
        let [_, _, near] = self.ways();
        let half = half.map(|half| half * (1. - 1. / self.zoom));
        Self {
            about: moved_into(half, about, near),
            ..self
        }
    }

    /// A place that is seen so far to the right of the middle of a box of `size` and down from it.
    fn under(&self, [across, down]: [f32; 2], size: [f32; 2]) -> [f32; 3] {
        let scale = reach(size) * self.zoom;
        let [right, up, _] = self.ways();
        from_fn(|axis| self.about[axis] + (right[axis] * across - up[axis] * down) / scale)
    }

    /// The ways in the model that are seen as to the right, up and near.
    fn ways(&self) -> [[f32; 3]; 3] {
        let ((sin, cos), (dip, level)) = (self.yaw.sin_cos(), self.pitch.sin_cos());
        [
            [cos, 0., sin],
            [sin * dip, level, -cos * dip],
            [-sin * level, dip, cos * level],
        ]
    }
}

/// A place in a model that stays where it is seen as the model is turned.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::ui::file_viewer) struct Held {
    place: [f32; 3],
    /// How far from what is in the middle of the box it is seen: to the right, up and near.
    seen: [f32; 3],
}

impl Held {
    fn new(place: [f32; 3], view: &View) -> Self {
        let from_middle = minus(place, view.about);
        Self {
            place,
            seen: view.ways().map(|way| dot(way, from_middle)),
        }
    }

    /// The same place, where `view` has it.
    pub(in crate::ui::file_viewer) fn seen_as(self, view: &View) -> Self {
        Self::new(self.place, view)
    }
}

/// The place in a block, which reaches `half` from its middle along each axis, that is seen nearest to `place` by who looks
/// along `near`: `place` moved nearer or farther, which is not seen, and only then to the side. Of those behind one
/// another, it is the nearest.
fn moved_into(half: [f32; 3], place: [f32; 3], near: [f32; 3]) -> [f32; 3] {
    // Along an axis it is seen from the side of, but for rounding, nothing is nearer.
    let near = near.map(|side| if side.abs() < 1e-4 { 0. } else { side });
    let moved = |by: f32| -> [f32; 3] { from_fn(|axis| place[axis] + near[axis] * by) };
    let into = |place: [f32; 3]| -> [f32; 3] { from_fn(|axis| place[axis].clamp(-half[axis], half[axis])) };
    // No place of a model is farther than 1 from its middle.
    let level = -dot(near, place);
    let (mut from, mut to) = (level - 1., level + 1.);
    for _ in 0..24 {
        let by = (from + to) / 2.;
        let place = moved(by);
        // Once it is past the block, it is too near, and the more so the nearer it is.
        if dot(near, minus(place, into(place))) > 0. {
            to = by;
        } else {
            from = by;
        }
    }
    into(moved(from))
}

/// How far from its middle a model reaches in a box of `size`, before it is zoomed.
fn reach([width, height]: [f32; 2]) -> f32 {
    width.min(height) / 2. * FILLED
}

/// The picture to draw: its size in pixels, neither 0, and how many samples across a pixel is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::ui::file_viewer) struct Frame {
    pub(in crate::ui::file_viewer) width: usize,
    pub(in crate::ui::file_viewer) height: usize,
    smooth: usize,
    /// The sample its middle is in.
    middle: [f32; 2],
}

impl Frame {
    /// Of a box of `size` in the window, each of whose pixels is `scale` across in it.
    pub(in crate::ui::file_viewer) fn new(size: [f32; 2], scale: f32, smooth: usize) -> Self {
        let [width, height] = size.map(|side| (side * scale).round() as usize);
        // In the middle of a sample, for what is thinner than one not to be between two, as a plate is from its edge.
        // Of a picture of however many, it is the one nearest to the same place of the window, for the model not to move
        // as a finer one takes the place of a rough one.
        let middle = size.map(|side| (((side / 2.).floor() + 0.5) * scale * smooth as f32).ceil() - 0.5);
        Self {
            width,
            height,
            smooth,
            middle,
        }
    }
}

/// Where the points of a model that is looked at as `view` are in the samples of a picture.
fn camera(view: View, frame: Frame) -> Camera {
    let size = [frame.width, frame.height].map(|side| (side * frame.smooth) as f32);
    Camera {
        yaw: view.yaw.sin_cos(),
        pitch: view.pitch.sin_cos(),
        reach: reach(size) * view.zoom,
        about: view.about,
        middle: frame.middle,
        eye: None,
    }
}

/// How near what is seen in a picture is.
pub(in crate::ui::file_viewer) struct Depths {
    view: View,
    camera: Camera,
    /// How many samples across a cell is, and how many cells a row has.
    cell: usize,
    columns: usize,
    /// The nearest sample of each cell, less than any number where nothing is.
    nearest: Vec<f32>,
}

impl Depths {
    /// The place in the model that is seen in the picture so far to the right of the middle and down from it, as it is
    /// shown in a box of `size`. None where nothing is.
    fn seen(&self, at: [f32; 2], size: [f32; 2]) -> Option<[f32; 3]> {
        let place = self.view.under(at, size);
        let [x, y, depth] = self.camera.sample(place);
        let [column, row] = [x, y].map(|at| (at / self.cell as f32).floor());
        if column < 0. || column >= self.columns as f32 || row < 0. {
            return None;
        }
        let nearest = *self.nearest.get(row as usize * self.columns + column as usize)?;
        let nearer = (nearest - depth) / self.camera.reach;
        let [_, _, near] = self.view.ways();
        nearest
            .is_finite()
            .then(|| from_fn(|axis| place[axis] + near[axis] * nearer))
    }
}

/// `model` drawn as `view`: its pixels from the top left, each blue, green, red and how much it hides, and how near it is
/// in them. None once it is `unwanted`, or when it is not done by `until`.
pub(in crate::ui::file_viewer) fn draw(
    model: &Model,
    view: View,
    frame: Frame,
    unwanted: &AtomicBool,
    until: Instant,
) -> Option<(Vec<u8>, Depths)> {
    let camera = camera(view, frame);
    let Frame {
        width, height, smooth, ..
    } = frame;
    let (mut picture, nearest) = triangles::draw(
        triangles::threads(),
        model,
        &camera,
        triangles::Frame { width, height, smooth },
        || unwanted.load(Ordering::Relaxed) || Instant::now() >= until,
    )?;
    triangles::spread_colors(&mut picture, width, &IN_ROWS);
    let depths = Depths {
        view,
        camera,
        cell: CELL * smooth,
        columns: width.div_ceil(CELL),
        nearest,
    };
    Some((picture, depths))
}

/// How much is added to a color for what its surface gives back, by the `most` of its red, green and blue: up to 255.
fn given_back(most: f32) -> f32 {
    (BLACK - most * (BLACK / 127.5)).max(0.)
}

impl Painted for Model {
    type Part = Part;
    // But for rounding.
    const SOLID: f32 = 254.5 / 255.;
    const CELL: Option<usize> = Some(CELL);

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
        if part.paint.both_sides {
            Back::Seen
        } else {
            Back::Behind
        }
    }

    fn seen_through(part: &Part) -> Option<f32> {
        part.paint.hides.partly().then_some(part.paint.color[3])
    }

    #[inline]
    fn colors<'a>(&'a self, part: &'a Part, seen: &Seen) -> impl triangles::Colors {
        let paint = &part.paint;
        let (numbers, corners) = (seen.numbers, seen.corners);
        // Its color, how much it hides, and how much light it has.
        let shades: [[f32; 5]; 3] = seen.lit().map(|(color, light)| {
            let [red, green, blue, hides] = from_fn(|channel| paint.color[channel] * f32::from(color[channel]));
            [red, green, blue, hides / 255., if paint.unlit { 1. } else { light }]
        });
        let shade = (shades[0] != shades[1] || shades[0] != shades[2]).then(|| seen.spread(shades));
        let laid = paint.picture.or(paint.glowing());
        let places = laid.map(|_| numbers.map(|number| self.places[number]));
        let place = places.map(|places| seen.spread(places));
        let bare = |number: &usize| self.colors.get(*number).is_none_or(|color| color[..3] == WHITE[..3]);
        // Where nothing but light changes the colors of a picture, those of its pixels that are dark are made as light as
        // they are seen before they go over into others: black and white in turn are as light however small they are seen.
        let raise = paint.picture.is_some()
            && !paint.unlit
            && paint.glow.is_none()
            && paint.color[..3] == [1.; 3]
            && numbers.iter().all(bare);
        let picture = paint.picture.zip(places).map(|(picture, places)| {
            let picture = &self.pictures[picture];
            let (shown, dark) = picture.shown(places, corners, paint.hides, raise);
            let sharp = paint.sharp && shown.width == picture.whole.width;
            // What is cut out is told by the whole of it: made smaller, less than half is left of a pixel with a leaf in it.
            let cut = matches!(paint.hides, Hides::From(_)).then_some(&picture.whole);
            ((shown, sharp), cut, dark)
        });
        let glow = paint.glow.as_ref().map(|glow| {
            let [red, green, blue] = glow.color.map(|channel| channel * 255.);
            let picture = glow.picture.zip(places).map(|(picture, places)| {
                let picture = &self.pictures[picture];
                let (shown, _) = picture.shown(places, corners, Hides::All, false);
                (shown, paint.sharp && shown.width == picture.whole.width)
            });
            ([red, green, blue, 0.], picture)
        });
        // Of what no light changes, a black of its own is as it is told. Black all over, it is seen as any other.
        let own_black = paint.unlit
            && (picture.is_some()
                || numbers
                    .iter()
                    .any(|&number| self.colors.get(number).is_some_and(|color| *color != WHITE)));
        Colors {
            paint,
            first: shades[0],
            shade,
            place,
            picture,
            glow,
            raise,
            own_black,
        }
    }
}

/// A picture as large as a triangle shows it, and whether its pixels are seen sharp.
type Shown<'a> = (&'a Pixels, bool);

/// The colors of a triangle.
struct Colors<'a> {
    paint: &'a Paint,
    /// Its color at its first corner, how much it hides and how much light it has, which all of it has where there is no
    /// `shade`.
    first: [f32; 5],
    shade: Option<Spread<5>>,
    /// Where it is on its pictures.
    place: Option<Spread<2>>,
    /// Its picture, what tells what is cut out of it, and whether its dark pixels are still to be made lighter.
    picture: Option<(Shown<'a>, Option<&'a Pixels>, bool)>,
    /// The color it glows in, and the picture of that.
    glow: Option<([f32; 4], Option<Shown<'a>>)>,
    /// Its dark pixels are made as light as they are seen before they go over into others.
    raise: bool,
    /// What is black is as it is told.
    own_black: bool,
}

impl triangles::Colors for Colors<'_> {
    #[inline(always)]
    fn at(&self, x: f32, y: f32) -> Option<[f32; 4]> {
        let paint = self.paint;
        let [red, green, blue, hides, light] = self.shade.as_ref().map_or(self.first, |shade| shade.at(x, y));
        let mut color = [red, green, blue, hides];
        let place = self.place.as_ref().map(|place| place.at(x, y));
        if let Some((((picture, sharp), cut, dark), place)) = self.picture.as_ref().zip(place) {
            let mut pixel = picture.at(place, paint.wrap, *sharp, *dark);
            if let Some(whole) = cut {
                pixel[3] = whole.at(place, paint.wrap, paint.sharp, false)[3];
            }
            color = from_fn(|channel| color[channel] * pixel[channel]);
        }
        if let Some((light, picture)) = &self.glow {
            let pixel = picture
                .as_ref()
                .zip(place)
                .map_or([1.; 4], |((picture, sharp), place)| {
                    picture.at(place, paint.wrap, *sharp, false)
                });
            // Nearly as a screen shows the light of both. Lighter than it can, it is made darker as a whole: cut
            // off, a light on what is white would have no color.
            let [red, green, blue, hides] = from_fn(|channel| color[channel].hypot(light[channel] * pixel[channel]));
            let share = 255. / red.max(green).max(blue).max(255.);
            color = [red * share, green * share, blue * share, hides];
        }
        match paint.hides {
            Hides::Evenly => color[3] = paint.color[3],
            // Nothing is of it there.
            Hides::From(least) if color[3] + ROUNDED < least => return None,
            _ => {}
        }
        if !self.own_black {
            let back = if self.raise {
                0.
            } else {
                given_back(color[0].max(color[1]).max(color[2]))
            };
            for channel in &mut color[..3] {
                *channel = (*channel + back) * light;
            }
        }
        Some(color)
    }
}

impl Picture {
    /// It as large as a triangle shows it, whose corners are at `places` of it and at `corners` of what is drawn, for a
    /// paint that `hides` so what is behind it. Its dark pixels are to be as light as they are seen where that is to be
    /// `raise`d. Whether they are not yet is told too: made smaller, they are.
    fn shown(&self, places: [[f32; 2]; 3], corners: [[f32; 3]; 3], hides: Hides, raise: bool) -> (&Pixels, bool) {
        let area = |[a, b, c]: [[f32; 2]; 3]| ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])).abs();
        let pixels = area(places) * self.whole.colors.len() as f32;
        let samples = area(corners.map(|[x, y, _]| [x, y]));
        // Each is a quarter of the one before it.
        let halved = ((pixels / samples).log2() / 2.).round() as usize;
        if halved == 0 {
            return (&self.whole, raise);
        }
        // What is cut out is told by the whole of it.
        let hides = if hides > Hides::Evenly {
            Hides::Partly
        } else {
            Hides::All
        };
        let way = usize::from(hides == Hides::Partly) * 2 + usize::from(raise);
        let halves = self.halves[way]
            .get_or_init(|| successors(self.whole.half(hides, raise), |half| half.half(hides, false)).collect());
        match halves.get(halved - 1).or(halves.last()) {
            Some(half) => (half, false),
            None => (&self.whole, raise),
        }
    }
}

impl Pixels {
    /// It half as large, for a paint that `hides` so what is behind it; none once it is one pixel. What is cut out of it is
    /// told by it from then on: a line of one pixel stays, and hides as much. Its dark pixels are as light as they are seen
    /// where that is to be `raise`d.
    pub(super) fn half(&self, hides: Hides, raise: bool) -> Option<Self> {
        if self.colors.len() <= 1 {
            return None;
        }
        let (width, height) = (self.width.div_ceil(2), self.height.div_ceil(2));
        let pixel = |x: usize, y: usize| {
            let pixel = self.pixel(y.min(self.height - 1), x.min(self.width - 1), raise);
            pixel.map(|channel| channel as u32)
        };
        let colors = (0..width * height)
            .map(|at| {
                let (x, y) = (at % width * 2, at / width * 2);
                let four = [pixel(x, y), pixel(x + 1, y), pixel(x, y + 1), pixel(x + 1, y + 1)];
                let mut shares = four.map(|pixel| pixel[3]);
                let seen: u32 = shares.iter().sum();
                shares.sort_unstable();
                from_fn(|channel| {
                    // What nothing is seen of has no color, whatever is told there: most often black.
                    let mean = if channel < 3 && seen > 0 && hides > Hides::Evenly {
                        four.iter().map(|pixel| pixel[channel] * pixel[3]).sum::<u32>() / seen
                    } else if channel == 3 && matches!(hides, Hides::From(_)) {
                        shares[2]
                    } else {
                        four.iter().map(|pixel| pixel[channel]).sum::<u32>() / 4
                    };
                    mean as u8
                })
            })
            .collect();
        Some(Self { width, height, colors })
    }

    /// One of its pixels, as light as it is seen where that is to be `raise`d.
    fn pixel(&self, row: usize, column: usize, raise: bool) -> [f32; 4] {
        let [red, green, blue, hides] = self.colors[row * self.width + column].map(f32::from);
        let back = if raise {
            given_back(red.max(green).max(blue))
        } else {
            0.
        };
        [red + back, green + back, blue + back, hides]
    }

    /// Its color at a place, each channel up to 1: between the pixels about it, or, `sharp`, that of the one it is in. They
    /// are as light as they are seen where that is to be `raise`d.
    fn at(&self, [u, v]: [f32; 2], wrap: [Wrap; 2], sharp: bool, raise: bool) -> [f32; 4] {
        let (x, y) = (u * self.width as f32, v * self.height as f32);
        if sharp {
            let (column, row) = (
                wrap[0].within(x.floor(), self.width),
                wrap[1].within(y.floor(), self.height),
            );
            return self.pixel(row, column, raise).map(|channel| channel / 255.);
        }
        let (x, y) = (x - 0.5, y - 0.5);
        let (left, top) = (x.floor(), y.floor());
        let (right, down) = (x - left, y - top);
        let columns = [left, left + 1.].map(|at| wrap[0].within(at, self.width));
        let rows = [top, top + 1.].map(|at| wrap[1].within(at, self.height));
        let pixel = |row: usize, column: usize| self.pixel(rows[row], columns[column], raise);
        let four = [pixel(0, 0), pixel(0, 1), pixel(1, 0), pixel(1, 1)];
        let shares = [
            (1. - right) * (1. - down),
            right * (1. - down),
            (1. - right) * down,
            right * down,
        ];
        from_fn(|channel| {
            let sum: f32 = four
                .iter()
                .zip(shares)
                .map(|(pixel, share)| pixel[channel] * share)
                .sum();
            sum / 255.
        })
    }
}

impl Wrap {
    /// The pixel `at`, which may be past the sides, of a row or a column of `count`.
    fn within(self, at: f32, count: usize) -> usize {
        let whole = count as f32;
        let at = match self {
            Self::Clamp => at,
            Self::Repeat => at.rem_euclid(whole),
            Self::Mirror => {
                let at = at.rem_euclid(whole * 2.);
                if at >= whole { whole * 2. - 1. - at } else { at }
            }
        };
        (at.max(0.) as usize).min(count - 1)
    }
}
