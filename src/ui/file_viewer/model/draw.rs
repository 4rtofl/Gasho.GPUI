// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A model drawn into a picture, by the CPU: gpui has nothing that draws one, and so the three OSes draw it alike. It is
//! seen from far away, where what is behind is as large as what is in front. The nearest triangle of each sample is kept,
//! and a pixel is the mean of its samples. The picture is cut into bands of rows, each drawn by a thread of its own.

use std::array::from_fn;
use std::f32::consts::FRAC_PI_2;
use std::iter::successors;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use super::{Hides, Model, Paint, Picture, Pixels, WHITE, Wrap, dot, minus, unit};

/// How much of the box a model fills at most, before it is zoomed.
const FILLED: f32 = 0.95;
const MOST_ZOOM: f32 = 50.;
/// How far it is turned by a drag of one pixel before it is zoomed, in radians.
const TURN: f32 = 0.01;
/// Where the light comes from: over the left shoulder of who looks at it.
const LIGHT: [f32; 3] = [-0.45, 0.65, 0.61];
/// How light it is where none comes.
const SHADE: f32 = 0.3;
/// What is seen of black, as its surface gives back some of the light: on the dark of the window it would tell no form.
const BLACK: f32 = 0.3 * 255.;
/// By how much a share may be told as less than it is, by rounding.
const ROUNDED: f32 = 1e-4;
/// How many triangles are drawn before it is looked whether the picture is still wanted.
const LOOK: usize = 256;
/// How many pixels across what [`Depths`] tells apart is.
const CELL: usize = 2;
/// What hides at least this much hides all, but for rounding.
const SOLID: f32 = 254.5 / 255.;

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

/// Where the points of a model are in the samples of a picture.
#[derive(Clone, Copy)]
struct Camera {
    /// The sine and the cosine of each.
    yaw: (f32, f32),
    pitch: (f32, f32),
    /// How many samples a model reaches from its middle.
    reach: f32,
    /// The place in it that is in the middle of the picture, which is here.
    about: [f32; 3],
    middle: [f32; 2],
}

impl Camera {
    fn new(view: View, frame: Frame) -> Self {
        let size = [frame.width, frame.height].map(|side| (side * frame.smooth) as f32);
        Self {
            yaw: view.yaw.sin_cos(),
            pitch: view.pitch.sin_cos(),
            reach: reach(size) * view.zoom,
            about: view.about,
            middle: frame.middle,
        }
    }

    /// The way `[x, y, z]` in the model as it is seen: to the right, up and near.
    fn turned(&self, [x, y, z]: [f32; 3]) -> [f32; 3] {
        let ((sin, cos), (dip, level)) = (self.yaw, self.pitch);
        let (x, z) = (cos * x + sin * z, cos * z - sin * x);
        [x, level * y - dip * z, dip * y + level * z]
    }

    /// The sample `point` is in, to the right and down, and how near it is.
    fn sample(&self, point: [f32; 3]) -> [f32; 3] {
        let [x, y, z] = self.turned(minus(point, self.about)).map(|side| side * self.reach);
        [self.middle[0] + x, self.middle[1] - y, z]
    }

    /// How much farther a triangle is than where it is, when its `back` is seen: that of what has a paint on its front
    /// alone is behind all the rest, seen where there is nothing else.
    fn behind(&self, paint: &Paint, back: bool) -> f32 {
        if back && !paint.both_sides { self.reach * 4. } else { 0. }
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
    let given_up = &|| unwanted.load(Ordering::Relaxed) || Instant::now() >= until;
    // One is left to the window.
    let threads = std::thread::available_parallelism().map_or(1, |all| (all.get() - 1).clamp(1, 8));
    let camera = &Camera::new(view, frame);
    let mut samples = vec![[0f32; 3]; model.points.len()];
    let share = samples.len().div_ceil(threads).max(1);
    std::thread::scope(|scope| {
        for (samples, points) in samples.chunks_mut(share).zip(model.points.chunks(share)) {
            scope.spawn(move || {
                for (sample, point) in samples.iter_mut().zip(points) {
                    *sample = camera.sample(*point);
                }
            });
        }
    });

    let samples = &samples;
    let seen_through = &seen_through(model, camera, samples);
    let mut picture = vec![0; frame.width * frame.height * 4];
    let columns = frame.width.div_ceil(CELL);
    let mut nearest = vec![f32::NEG_INFINITY; columns * frame.height.div_ceil(CELL)];
    // No cell is in two bands.
    let rows = frame.height.div_ceil(threads).next_multiple_of(CELL);
    let drawn = std::thread::scope(|scope| {
        let bands: Vec<_> = picture
            .chunks_mut(rows * frame.width * 4)
            .zip(nearest.chunks_mut(rows / CELL * columns))
            .enumerate()
            .map(|(at, (pixels, nearest))| {
                scope.spawn(move || {
                    let mut band = Band::new(
                        frame.width * frame.smooth,
                        at * rows * frame.smooth,
                        pixels.len() / (frame.width * 4) * frame.smooth,
                    );
                    let drawn = band.draw(model, camera, samples, seen_through, given_up);
                    if drawn {
                        band.average(frame.smooth, pixels);
                        band.keep_nearest(camera, CELL * frame.smooth, columns, nearest);
                    }
                    drawn
                })
            })
            .collect();
        // All of them are waited for, also once one has stopped.
        let drawn: Vec<bool> = bands.into_iter().map(|band| band.join().unwrap_or(false)).collect();
        drawn.into_iter().all(|drawn| drawn)
    });
    if !drawn {
        return None;
    }
    color_beside(&mut picture, frame.width);
    let depths = Depths {
        view,
        camera: *camera,
        cell: CELL * frame.smooth,
        columns,
        nearest,
    };
    Some((picture, depths))
}

/// Gives a pixel nothing is drawn on the color of one beside it, as it goes on hiding nothing. Of a picture that is shown
/// larger than it is, the pixels go over into one another, and black would be seen around the model.
fn color_beside(picture: &mut [u8], width: usize) {
    let pixels = picture.as_chunks_mut::<4>().0;
    let is_drawn = |pixel: &[u8; 4]| pixel[3] > 0;
    // From where to where something is drawn in each row. Most of a picture may be beyond that, and is not looked at: this
    // is done again and again as the model is turned.
    let drawn: Vec<(usize, usize)> = pixels
        .chunks(width)
        .map(|row| {
            let from = row.iter().position(is_drawn).unwrap_or(width);
            (from, row.iter().rposition(is_drawn).map_or(0, |last| last + 1))
        })
        .collect();
    for y in 0..drawn.len() {
        let rows = y.saturating_sub(1)..drawn.len().min(y + 2);
        let (from, to) = drawn[rows.clone()]
            .iter()
            .fold((width, 0), |(from, to), row| (from.min(row.0), to.max(row.1)));
        for x in from.saturating_sub(1)..width.min(to + 1) {
            if is_drawn(&pixels[y * width + x]) {
                continue;
            }
            let beside = rows
                .clone()
                .flat_map(|y| (x.saturating_sub(1)..width.min(x + 2)).map(move |x| y * width + x))
                .find(|&at| is_drawn(&pixels[at]));
            if let Some(at) = beside {
                let [blue, green, red, _] = pixels[at];
                pixels[y * width + x] = [blue, green, red, 0];
            }
        }
    }
}

/// The triangles something may be seen through, how near each is and its paint: the farthest first, for each to be drawn
/// over those behind it.
fn seen_through<'a>(model: &'a Model, camera: &Camera, samples: &[[f32; 3]]) -> Vec<(f32, &'a Paint, [u32; 3])> {
    let mut found = Vec::new();
    let mut start = 0;
    for part in &model.parts {
        let triangles = &model.triangles[start..start + part.count];
        start += part.count;
        if part.paint.hides.partly() {
            found.extend(triangles.iter().filter_map(|triangle| {
                let corners = triangle.map(|corner| samples[corner as usize]);
                let (_, back) = facing(corners)?;
                let near = corners.iter().map(|corner| corner[2]).sum::<f32>() / 3.;
                Some((near - camera.behind(&part.paint, back), &part.paint, *triangle))
            }));
        }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found
}

/// How near what is seen at a sample is where that is the back alone of what is seen through and has one side.
const BACK: f32 = f32::MIN;

/// Rows of samples.
struct Band {
    width: usize,
    top: usize,
    rows: usize,
    /// How near what is seen at each sample is.
    nearest: Vec<f32>,
    /// How near the nearest of what is seen through is. Empty when nothing is.
    through: Vec<f32>,
    /// Red, green, blue and how much it hides.
    colors: Vec<[u8; 4]>,
}

/// What a triangle has at each of its corners, spread evenly between them.
struct Spread<const N: usize> {
    corner: [f32; 2],
    at_corner: [f32; N],
    right: [f32; N],
    down: [f32; N],
}

impl<const N: usize> Spread<N> {
    fn new([a, b, c]: [[f32; 3]; 3], [at_a, at_b, at_c]: [[f32; N]; 3]) -> Self {
        let (b, c) = (minus(b, a), minus(c, a));
        let area = b[0] * c[1] - c[0] * b[1];
        Self {
            corner: [a[0], a[1]],
            at_corner: at_a,
            right: from_fn(|n| ((at_b[n] - at_a[n]) * c[1] - (at_c[n] - at_a[n]) * b[1]) / area),
            down: from_fn(|n| ((at_c[n] - at_a[n]) * b[0] - (at_b[n] - at_a[n]) * c[0]) / area),
        }
    }

    fn at(&self, x: f32, y: f32) -> [f32; N] {
        let (x, y) = (x - self.corner[0], y - self.corner[1]);
        from_fn(|n| self.at_corner[n] + self.right[n] * x + self.down[n] * y)
    }
}

/// The first sample whose middle is not before `at`.
fn first(at: f32) -> usize {
    (at - 0.5).ceil().max(0.) as usize
}

fn least_and_most(of: [f32; 3]) -> (f32, f32) {
    (of[0].min(of[1]).min(of[2]), of[0].max(of[1]).max(of[2]))
}

/// From where to where the triangle is across, at `y` down.
fn across(corners: [[f32; 3]; 3], y: f32) -> (f32, f32) {
    let (mut left, mut right) = (f32::INFINITY, f32::NEG_INFINITY);
    for (from, to) in [(0, 1), (1, 2), (2, 0)] {
        let (a, b) = (corners[from], corners[to]);
        // From its upper end in both triangles a side is of, for them to meet without a gap.
        let (a, b) = if a[1] <= b[1] { (a, b) } else { (b, a) };
        if a[1] <= y && y < b[1] {
            let x = a[0] + (b[0] - a[0]) * ((y - a[1]) / (b[1] - a[1]));
            left = left.min(x);
            right = right.max(x);
        }
    }
    (left, right)
}

/// Which way a triangle faces, of its two sides the one that is seen, and whether that is its back, from which its
/// corners go around to the right; none when it is seen from its edge, or is none.
fn facing([a, b, c]: [[f32; 3]; 3]) -> Option<([f32; 3], bool)> {
    let seen = |[x, y, z]: [f32; 3]| [x, -y, z];
    let (u, v) = (seen(minus(b, a)), seen(minus(c, a)));
    let normal = unit([
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ])?;
    if normal[2] == 0. {
        None
    } else if normal[2] < 0. {
        Some((normal.map(|side| -side), true))
    } else {
        Some((normal, false))
    }
}

fn light(normal: [f32; 3]) -> f32 {
    SHADE + (1. - SHADE) * dot(normal, LIGHT).max(0.)
}

/// How much is added to a color for what its surface gives back, by the `most` of its red, green and blue: up to 255.
fn given_back(most: f32) -> f32 {
    (BLACK - most * (BLACK / 127.5)).max(0.)
}

/// `color` over what is `under` it, which it hides as much of as it says.
fn over(under: [u8; 4], color: [f32; 4]) -> [u8; 4] {
    let hides = color[3].clamp(0., 1.);
    let left = f32::from(under[3]) / 255. * (1. - hides);
    let both = hides + left;
    if both <= 0. {
        return under;
    }
    let mut mixed: [f32; 4] = from_fn(|at| (color[at] * hides + f32::from(under[at]) * left) / both);
    mixed[3] = both * 255.;
    mixed.map(|channel| (channel + 0.5) as u8)
}

impl Band {
    fn new(width: usize, top: usize, rows: usize) -> Self {
        Self {
            width,
            top,
            rows,
            nearest: vec![f32::NEG_INFINITY; width * rows],
            through: Vec::new(),
            colors: vec![[0; 4]; width * rows],
        }
    }

    /// Draws what of the model is in these rows; false when it is `given_up` before.
    fn draw(
        &mut self,
        model: &Model,
        camera: &Camera,
        samples: &[[f32; 3]],
        seen_through: &[(f32, &Paint, [u32; 3])],
        given_up: &impl Fn() -> bool,
    ) -> bool {
        // Of a paint something may be seen through, what hides all is drawn here all the same: after the others, for it to
        // lie on one of them that is as near.
        for partly in [false, true] {
            let mut start = 0;
            for part in &model.parts {
                let triangles = &model.triangles[start..start + part.count];
                start += part.count;
                if part.paint.hides.partly() != partly || partly && part.paint.color[3] < SOLID {
                    continue;
                }
                for some in triangles.chunks(LOOK) {
                    if given_up() {
                        return false;
                    }
                    for triangle in some {
                        self.triangle(model, camera, samples, &part.paint, *triangle, false);
                    }
                }
            }
        }
        if !seen_through.is_empty() {
            self.through = vec![f32::NEG_INFINITY; self.nearest.len()];
        }
        for some in seen_through.chunks(LOOK) {
            if given_up() {
                return false;
            }
            for (_, paint, triangle) in some {
                self.triangle(model, camera, samples, paint, *triangle, true);
            }
        }
        true
    }

    /// Draws a triangle: where it hides all, or, `over` that, where something is seen through it.
    fn triangle(
        &mut self,
        model: &Model,
        camera: &Camera,
        samples: &[[f32; 3]],
        paint: &Paint,
        triangle: [u32; 3],
        seen_through: bool,
    ) {
        let numbers = triangle.map(|corner| corner as usize);
        let corners = numbers.map(|corner| samples[corner]);
        let (high, low) = least_and_most(corners.map(|corner| corner[1]));
        let rows = first(high).max(self.top)..first(low).min(self.top + self.rows);
        if rows.is_empty() {
            return;
        }
        let Some((facing, back)) = facing(corners) else {
            return;
        };
        let behind = camera.behind(paint, back);
        // What of a back hides all is left for later too: here, it would be seen through the front.
        if behind > 0. && paint.hides.partly() && !seen_through {
            return;
        }
        // Its color, how much it hides, and how much light it has.
        let shades: [[f32; 5]; 3] = numbers.map(|number| {
            let normal = model.normals.get(number).filter(|normal| **normal != [0.; 3]);
            // The side that is seen is lit, whichever the file says it is.
            let normal = normal.map_or(facing, |normal| {
                let normal = camera.turned(*normal);
                if dot(normal, facing) < 0. {
                    normal.map(|side| -side)
                } else {
                    normal
                }
            });
            let color = model.colors.get(number).copied().unwrap_or(WHITE);
            let light = if paint.unlit { 1. } else { light(normal) };
            let [red, green, blue, hides] = from_fn(|channel| paint.color[channel] * f32::from(color[channel]));
            [red, green, blue, hides / 255., light]
        });
        let shade = (shades[0] != shades[1] || shades[0] != shades[2]).then(|| Spread::<5>::new(corners, shades));
        let laid = paint.picture.or(paint.glowing());
        let places = laid.map(|_| numbers.map(|number| model.places[number]));
        let place = places.map(|places| Spread::<2>::new(corners, places));
        let bare = |number: &usize| model.colors.get(*number).is_none_or(|color| color[..3] == WHITE[..3]);
        // Where nothing but light changes the colors of a picture, those of its pixels that are dark are made as light as
        // they are seen before they go over into others: black and white in turn are as light however small they are seen.
        let raise = paint.picture.is_some()
            && !paint.unlit
            && paint.glow.is_none()
            && paint.color[..3] == [1.; 3]
            && numbers.iter().all(bare);
        let picture = paint.picture.zip(places).map(|(picture, places)| {
            let picture = &model.pictures[picture];
            let (shown, dark) = picture.shown(places, corners, paint.hides, raise);
            let sharp = paint.sharp && shown.width == picture.whole.width;
            // What is cut out is told by the whole of it: made smaller, less than half is left of a pixel with a leaf in it.
            let cut = matches!(paint.hides, Hides::From(_)).then_some(&picture.whole);
            (shown, sharp, cut, dark)
        });
        let glow = paint.glow.as_ref().map(|glow| {
            let [red, green, blue] = glow.color.map(|channel| channel * 255.);
            let picture = glow.picture.zip(places).map(|(picture, places)| {
                let picture = &model.pictures[picture];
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
                    .any(|&number| model.colors.get(number).is_some_and(|color| *color != WHITE)));
        let near = Spread::<1>::new(corners, corners.map(|corner| [corner[2]]));
        let (farthest, nearest) = least_and_most(corners.map(|corner| corner[2]));
        for row in rows {
            let y = row as f32 + 0.5;
            let (left, right) = across(corners, y);
            let start = (row - self.top) * self.width;
            for column in first(left)..first(right).min(self.width) {
                let x = column as f32 + 0.5;
                let at = start + column;
                // Of one seen almost from its edge, what is past its corners by rounding is far off.
                let near = near.at(x, y)[0].clamp(farthest, nearest) - behind;
                // The back of what is seen through and has one side is seen where there is nothing else.
                let hidden = behind > 0. && seen_through && self.nearest[at] > BACK;
                // Of two as near, the later is laid on the other.
                if near < self.nearest[at] || hidden {
                    continue;
                }
                let [red, green, blue, hides, light] = shade.as_ref().map_or(shades[0], |shade| shade.at(x, y));
                let mut color = [red, green, blue, hides];
                let place = place.as_ref().map(|place| place.at(x, y));
                if let Some(((picture, sharp, cut, dark), place)) = picture.as_ref().zip(place) {
                    let mut pixel = picture.at(place, paint.wrap, *sharp, *dark);
                    if let Some(whole) = cut {
                        pixel[3] = whole.at(place, paint.wrap, paint.sharp, false)[3];
                    }
                    color = from_fn(|channel| color[channel] * pixel[channel]);
                }
                if let Some((light, picture)) = &glow {
                    let pixel = picture
                        .as_ref()
                        .zip(place)
                        .map_or([1.; 4], |((picture, sharp), place)| {
                            picture.at(place, paint.wrap, *sharp, false)
                        });
                    // Nearly as a screen shows the light of both. Lighter than it can, it is made darker as a whole: cut
                    // off, a light on what is white would have no color.
                    let [red, green, blue, hides] =
                        from_fn(|channel| color[channel].hypot(light[channel] * pixel[channel]));
                    let share = 255. / red.max(green).max(blue).max(255.);
                    color = [red * share, green * share, blue * share, hides];
                }
                if paint.hides == Hides::Evenly {
                    color[3] = paint.color[3];
                }
                if !own_black {
                    let back = if raise {
                        0.
                    } else {
                        given_back(color[0].max(color[1]).max(color[2]))
                    };
                    for channel in &mut color[..3] {
                        *channel = (*channel + back) * light;
                    }
                }
                match paint.hides {
                    // Nothing is of it there.
                    Hides::Partly | Hides::Evenly if color[3] <= 0. => continue,
                    // What hides all is there already, and what is nearer may be over it.
                    Hides::Partly | Hides::Evenly if seen_through && behind == 0. && color[3] >= SOLID => continue,
                    Hides::Partly | Hides::Evenly if seen_through => {
                        self.through[at] = self.through[at].max(near + behind);
                        // The front of what has one side is seen in place of its back, and not over it.
                        let under = if behind == 0. && self.nearest[at] == BACK {
                            self.nearest[at] = f32::NEG_INFINITY;
                            [0; 4]
                        } else {
                            self.colors[at]
                        };
                        self.colors[at] = over(under, color);
                        if behind > 0. {
                            self.nearest[at] = BACK;
                        }
                        continue;
                    }
                    Hides::Partly | Hides::Evenly if color[3] < SOLID => continue,
                    Hides::From(least) if color[3] + ROUNDED < least => continue,
                    _ => {}
                }
                let [red, green, blue, _] = color.map(|channel| (channel + 0.5) as u8);
                self.colors[at] = [red, green, blue, 255];
                self.nearest[at] = near;
            }
        }
    }

    /// Puts the mean of the samples of each pixel in `pixels`, as gpui takes them.
    fn average(&self, smooth: usize, pixels: &mut [u8]) {
        let width = self.width / smooth;
        let samples = (smooth * smooth) as u32;
        for (at, pixel) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let (left, top) = (at % width * smooth, at / width * smooth);
            let mut sum = [0u32; 4];
            for row in top..top + smooth {
                for color in &self.colors[row * self.width + left..][..smooth] {
                    let [red, green, blue, hides] = color.map(u32::from);
                    let hidden = [red * hides, green * hides, blue * hides, hides];
                    sum = from_fn(|channel| sum[channel] + hidden[channel]);
                }
            }
            let [red, green, blue, hides] = sum;
            if let Some(blue_mean) = blue.checked_div(hides) {
                *pixel = [blue_mean, green / hides, red / hides, hides / samples].map(|channel| channel as u8);
            }
        }
    }

    /// How near what is at a sample is: what is seen through counts where there is nothing else.
    fn near(&self, camera: &Camera, at: usize) -> f32 {
        let near = self.nearest[at];
        if near <= BACK {
            self.through.get(at).copied().unwrap_or(f32::NEG_INFINITY)
        } else if near < -camera.reach * 2. {
            // Farther than any of the model is, it is the back of what has one side.
            near + camera.reach * 4.
        } else {
            near
        }
    }

    /// Puts how near the nearest sample of each cell is in `nearest`, a row of which has so many `columns`.
    fn keep_nearest(&self, camera: &Camera, cell: usize, columns: usize, nearest: &mut [f32]) {
        for (at, nearest) in nearest.iter_mut().enumerate() {
            let (left, top) = (at % columns * cell, at / columns * cell);
            for row in top..self.rows.min(top + cell) {
                for column in left..self.width.min(left + cell) {
                    *nearest = nearest.max(self.near(camera, row * self.width + column));
                }
            }
        }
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
