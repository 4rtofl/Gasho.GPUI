// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Triangles drawn into a picture, by the CPU: gpui has nothing that draws them, and so the three OSes draw them alike.
//! The solids of a reply's card (`reply_visual/model.rs`) and the 3D models of the Viewer (the app's
//! `src/ui/file_viewer/model.rs`) are both drawn here. Gasho Canary's alone, as they are.
//!
//! The nearest triangle of each sample is kept, the later of two that are as near, and a pixel is the mean of its
//! samples. What something is seen through is drawn over the rest, triangle by triangle from the farthest. The picture
//! is cut into bands of rows, each drawn by a thread of its own where there are several.
//!
//! What is different between the two is told by them: where they are seen from by the [`Camera`], and what they are
//! painted with by [`Painted`]. Each has the code made for it alone, so that none waits for what only the other has, as
//! the pictures on a model. The Viewer's is made in another crate: what is done to each triangle and sample is `inline`.
//!
//! x goes to the right, y up, and z toward whoever looks at the front.

use std::array::from_fn;

#[cfg(test)]
mod tests;

/// Where the light comes from: over the left shoulder of who looks at it.
const LIGHT: [f32; 3] = [-0.45, 0.65, 0.61];
/// How light it is where none comes.
const SHADE: f32 = 0.3;
/// The nearest to the eye something is drawn as it is.
const NEAREST: f32 = 0.1;
/// How many triangles are drawn before it is looked whether the picture is given up.
const LOOK: usize = 256;
/// And how many samples are gone over: a few triangles may be as large as the picture, one over another.
const LOOK_SAMPLES: usize = 1 << 20;
/// How near what is seen at a sample is where that is the back alone of what is seen through and has one side.
const BACK: f32 = f32::MIN;

pub const WHITE: [u8; 4] = [255; 4];

/// The triangles of a model. What tells of corners has as many as there are points, or none.
#[derive(Clone, Copy)]
pub struct Mesh<'a> {
    pub points: &'a [[f32; 3]],
    /// Which way the surface faces at each corner: 0 where its triangles are flat, as all are where there is none.
    pub normals: &'a [[f32; 3]],
    /// The color of each corner: white where there is none.
    pub colors: &'a [[u8; 4]],
    pub triangles: &'a [[u32; 3]],
}

/// What is seen of a triangle from its back, from which its corners go around to the right.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Back {
    /// As much as from its front.
    Seen,
    Hidden,
    /// It is behind all the rest, seen where there is nothing else.
    Behind,
}

/// A model that is drawn, and how each of its parts, triangles painted alike, is painted.
pub trait Painted: Sync {
    type Part: Sync;
    /// Of a part something may be seen through, what hides at least this much hides all. Infinite where none of it does.
    const SOLID: f32;
    /// How many pixels across a cell is that it is told of how near what is in it is; none where that is not asked for.
    const CELL: Option<usize>;

    fn mesh(&self) -> Mesh<'_>;

    /// The parts, in the order of the triangles.
    fn parts(&self) -> &[Self::Part];

    /// How many triangles a part is, after those of the parts before it.
    fn count(part: &Self::Part) -> usize;

    fn back(part: &Self::Part) -> Back;

    /// How much a part hides at most where something may be seen through it, up to 1; none where it hides all.
    fn seen_through(part: &Self::Part) -> Option<f32>;

    /// The colors of a triangle.
    fn colors<'a>(&'a self, part: &'a Self::Part, seen: &Seen) -> impl Colors;
}

/// The colors of a triangle. They are asked for at every sample: `at` is to be `inline(always)`, which a closure can not
/// be told to be.
pub trait Colors {
    /// That at a place of the picture: red, green and blue up to 255, and how much it hides up to 1, which counts where
    /// something may be seen through the part alone. None where nothing is of it.
    fn at(&self, x: f32, y: f32) -> Option<[f32; 4]>;
}

/// The picture to draw: its size in pixels, neither 0, and how many samples across a pixel is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub width: usize,
    pub height: usize,
    pub smooth: usize,
}

/// Where the points of a model are in the samples of a picture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    /// The sine and the cosine of how far it is turned to the right, and then toward who looks at it.
    pub yaw: (f32, f32),
    pub pitch: (f32, f32),
    /// How many samples 1 is.
    pub reach: f32,
    /// The place in the model that is in the middle of the picture, and the sample that is.
    pub about: [f32; 3],
    pub middle: [f32; 2],
    /// How far from that place it is seen from, where what is behind is a little smaller than what is in front. None
    /// where it is seen from far away, and is as large.
    pub eye: Option<f32>,
}

impl Camera {
    /// The way `[x, y, z]` in the model as it is seen: to the right, up and near.
    #[inline]
    pub fn turned(&self, [x, y, z]: [f32; 3]) -> [f32; 3] {
        let ((sin, cos), (dip, level)) = (self.yaw, self.pitch);
        let (x, z) = (cos * x + sin * z, cos * z - sin * x);
        [x, level * y - dip * z, dip * y + level * z]
    }

    /// How much larger what is so `near` is seen than in the middle.
    #[inline]
    fn grown_by(&self, near: f32) -> f32 {
        self.eye.map_or(1., |eye| eye / (eye - near).max(NEAREST))
    }

    /// How much larger what is at `point` is seen than in the middle.
    pub fn grown(&self, point: [f32; 3]) -> f32 {
        self.grown_by(self.turned(minus(point, self.about))[2])
    }

    /// The sample `point` is in, to the right and down, and how near it is: flat stays flat.
    #[inline]
    pub fn sample(&self, point: [f32; 3]) -> [f32; 3] {
        let seen = self.turned(minus(point, self.about));
        let grown = self.reach * self.grown_by(seen[2]);
        let [x, y, z] = seen.map(|side| side * grown);
        [self.middle[0] + x, self.middle[1] - y, z]
    }

    /// How much farther what is [`Back::Behind`] is than where it is: farther than any of the model.
    fn behind(&self) -> f32 {
        self.reach * 4.
    }
}

/// A triangle as it is in the picture.
pub struct Seen<'a> {
    mesh: &'a Mesh<'a>,
    camera: &'a Camera,
    /// The numbers of its corners, and the samples they are in.
    pub numbers: [usize; 3],
    pub corners: [[f32; 3]; 3],
    /// Which way the side of it faces that is seen.
    facing: [f32; 3],
}

impl Seen<'_> {
    /// The color the model has at each corner, and how much light is there.
    #[inline(always)]
    pub fn lit(&self) -> [([u8; 4], f32); 3] {
        self.numbers.map(|number| {
            let normal = self.mesh.normals.get(number).filter(|normal| **normal != [0.; 3]);
            // The side that is seen is lit, whichever the file says it is.
            let normal = normal.map_or(self.facing, |normal| {
                let normal = self.camera.turned(*normal);
                if dot(normal, self.facing) < 0. {
                    normal.map(|side| -side)
                } else {
                    normal
                }
            });
            let color = self.mesh.colors.get(number).copied().unwrap_or(WHITE);
            (color, SHADE + (1. - SHADE) * dot(normal, LIGHT).max(0.))
        })
    }

    /// What it has at each of its corners, spread evenly between them.
    #[inline(always)]
    pub fn spread<const N: usize>(&self, at_corners: [[f32; N]; 3]) -> Spread<N> {
        Spread::new(self.corners, at_corners)
    }
}

/// What a triangle has at each of its corners, spread evenly between them.
pub struct Spread<const N: usize> {
    corner: [f32; 2],
    at_corner: [f32; N],
    right: [f32; N],
    down: [f32; N],
}

impl<const N: usize> Spread<N> {
    #[inline(always)]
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

    #[inline(always)]
    pub fn at(&self, x: f32, y: f32) -> [f32; N] {
        let (x, y) = (x - self.corner[0], y - self.corner[1]);
        from_fn(|n| self.at_corner[n] + self.right[n] * x + self.down[n] * y)
    }
}

/// How many threads a picture is drawn on.
pub fn threads() -> usize {
    // One is left to the window. The web does not know how many it has, and has one.
    std::thread::available_parallelism().map_or(1, |all| (all.get() - 1).clamp(1, 8))
}

/// `model` drawn on so many threads as `camera` sees it: its pixels from the top left, each blue, green, red and how much
/// it hides, and the nearest sample of each cell ([`Painted::CELL`]), less than any number where nothing is. None once it
/// is `given_up`.
pub fn draw<M: Painted>(
    threads: usize,
    model: &M,
    camera: &Camera,
    frame: Frame,
    given_up: impl Fn() -> bool + Sync,
) -> Option<(Vec<u8>, Vec<f32>)> {
    let mesh = model.mesh();
    let mut samples = vec![[0f32; 3]; mesh.points.len()];
    let share = samples.len().div_ceil(threads).max(1);
    let shares = samples.chunks_mut(share).zip(mesh.points.chunks(share));
    let seen = each(threads, shares, |(samples, points)| {
        for (sample, point) in samples.iter_mut().zip(points) {
            *sample = camera.sample(*point);
        }
        true
    });
    if !seen {
        return None;
    }

    let drawing = Drawing {
        model,
        mesh,
        camera,
        through: seen_through(model, camera, &samples),
        samples,
    };
    let cell = M::CELL.unwrap_or(1);
    let columns = frame.width.div_ceil(cell);
    let mut picture = vec![0; frame.width * frame.height * 4];
    let cells = M::CELL.map_or(0, |cell| columns * frame.height.div_ceil(cell));
    let mut nearest = vec![f32::NEG_INFINITY; cells];
    // No cell is in two bands.
    let rows = frame.height.div_ceil(threads).next_multiple_of(cell);
    let mut cells = nearest.chunks_mut(rows / cell * columns);
    let bands = (picture.chunks_mut(rows * frame.width * 4).enumerate())
        .map(|(at, pixels)| (at, pixels, cells.next().unwrap_or_default()));
    let drawn = each(threads, bands, |(at, pixels, nearest)| {
        let mut band = Band::new(
            frame.width * frame.smooth,
            at * rows * frame.smooth,
            pixels.len() / (frame.width * 4) * frame.smooth,
        );
        let drawn = band.draw(&drawing, &given_up);
        if drawn {
            band.average(frame.smooth, pixels);
            band.keep_nearest(camera, cell * frame.smooth, columns, nearest);
        }
        drawn
    });
    drawn.then_some((picture, nearest))
}

/// Does `work` to each of `bands`: on a thread of its own, or with one thread here, in turn, as the web can start none.
/// Whether it was done to all of them.
fn each<T: Send>(threads: usize, mut bands: impl Iterator<Item = T>, work: impl Fn(T) -> bool + Sync) -> bool {
    if threads <= 1 {
        return bands.all(work);
    }
    let work = &work;
    std::thread::scope(|scope| {
        let bands: Vec<_> = bands.map(|band| scope.spawn(move || work(band))).collect();
        // All of them are waited for, also once one has stopped.
        let done: Vec<bool> = bands.into_iter().map(|band| band.join().unwrap_or(false)).collect();
        done.into_iter().all(|done| done)
    })
}

/// A triangle something may be seen through, and how near its middle is.
struct Through<'a, P> {
    near: f32,
    part: &'a P,
    triangle: [u32; 3],
}

/// The triangles something may be seen through: the farthest first, for each to be drawn over those behind it.
fn seen_through<'a, M: Painted>(model: &'a M, camera: &Camera, samples: &[[f32; 3]]) -> Vec<Through<'a, M::Part>> {
    let mut found = Vec::new();
    for (part, triangles) in parts(model) {
        if M::seen_through(part).is_none() {
            continue;
        }
        found.extend(triangles.iter().filter_map(|triangle| {
            let corners = triangle.map(|corner| samples[corner as usize]);
            let (_, back) = facing(corners)?;
            let behind = match M::back(part) {
                Back::Hidden if back => return None,
                Back::Behind if back => camera.behind(),
                _ => 0.,
            };
            Some(Through {
                near: corners.iter().map(|corner| corner[2]).sum::<f32>() / 3. - behind,
                part,
                triangle: *triangle,
            })
        }));
    }
    // Those as near as each other stay in the order of the parts.
    found.sort_by(|a, b| a.near.total_cmp(&b.near));
    found
}

/// The parts of a model, each with its triangles.
fn parts<M: Painted>(model: &M) -> impl Iterator<Item = (&M::Part, &[[u32; 3]])> {
    let mut left = model.mesh().triangles;
    model.parts().iter().map(move |part| {
        let (triangles, after) = left.split_at(M::count(part));
        left = after;
        (part, triangles)
    })
}

/// How a picture that is shown larger than it is takes the color of a pixel nothing is drawn on: that of the first beside
/// it that something is on, so far to the right and down. Where two colors meet at an outline, the order tells which.
pub type Beside = [[isize; 2]; 8];

/// Those at its sides first, and then those at its corners.
pub const SIDES_FIRST: Beside = [[-1, 0], [1, 0], [0, -1], [0, 1], [-1, -1], [1, -1], [-1, 1], [1, 1]];
/// As they are read.
pub const IN_ROWS: Beside = [[-1, -1], [0, -1], [1, -1], [-1, 0], [1, 0], [-1, 1], [0, 1], [1, 1]];

/// Gives the pixels where nothing is, of a picture `width` wide, the color of one `beside` them, as they go on hiding
/// nothing. Of a picture that is shown larger than it is, the pixels go over into one another, and black would be seen
/// around what is in it.
pub fn spread_colors(picture: &mut [u8], width: usize, beside: &Beside) {
    if width == 0 {
        return;
    }
    let pixels = picture.as_chunks_mut::<4>().0;
    let is_drawn = |pixel: &[u8; 4]| pixel[3] > 0;
    // From where to where something is drawn in each row. Most of a picture may be beyond that, and is not looked at: this
    // is done again and again as it is turned.
    let drawn: Vec<(usize, usize)> = pixels
        .chunks(width)
        .map(|row| {
            let from = row.iter().position(is_drawn).unwrap_or(width);
            (from, row.iter().rposition(is_drawn).map_or(0, |last| last + 1))
        })
        .collect();
    let height = drawn.len();
    for y in 0..height {
        let (from, to) = drawn[y.saturating_sub(1)..height.min(y + 2)]
            .iter()
            .fold((width, 0), |(from, to), row| (from.min(row.0), to.max(row.1)));
        for x in from.saturating_sub(1)..width.min(to + 1) {
            if is_drawn(&pixels[y * width + x]) {
                continue;
            }
            // One given a color still hides nothing, and so is not taken for something by the next.
            let found = beside.iter().find_map(|[right, down]| {
                let (x, y) = (x.checked_add_signed(*right)?, y.checked_add_signed(*down)?);
                let pixel = (x < width && y < height).then(|| pixels[y * width + x])?;
                is_drawn(&pixel).then_some(pixel)
            });
            if let Some([blue, green, red, _]) = found {
                pixels[y * width + x] = [blue, green, red, 0];
            }
        }
    }
}

/// What the bands of a picture are drawn of.
struct Drawing<'a, M: Painted> {
    model: &'a M,
    mesh: Mesh<'a>,
    camera: &'a Camera,
    /// Where each point is.
    samples: Vec<[f32; 3]>,
    through: Vec<Through<'a, M::Part>>,
}

/// Rows of samples.
struct Band {
    width: usize,
    top: usize,
    rows: usize,
    /// How near what is seen at each sample is.
    nearest: Vec<f32>,
    /// How near the nearest of what is seen through is. Empty where nothing is, or where that is not asked for.
    through: Vec<f32>,
    /// Red, green, blue and how much it hides.
    colors: Vec<[u8; 4]>,
    /// The samples gone over since it was looked whether the picture is given up.
    looked: usize,
}

/// The first sample whose middle is not before `at`.
#[inline]
fn first(at: f32) -> usize {
    (at - 0.5).ceil().max(0.) as usize
}

#[inline]
fn least_and_most(of: [f32; 3]) -> (f32, f32) {
    (of[0].min(of[1]).min(of[2]), of[0].max(of[1]).max(of[2]))
}

/// From where to where the triangle is across, at `y` down.
#[inline]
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
#[inline]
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

/// `color` over what is `under` it, which it hides as much of as it says.
#[inline]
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
            looked: 0,
        }
    }

    /// Draws what of the model is in these rows; false when it is `given_up` before.
    fn draw<M: Painted>(&mut self, drawing: &Drawing<M>, given_up: &impl Fn() -> bool) -> bool {
        // Of a part something may be seen through, what hides all is drawn here all the same: after the others, for it to
        // lie on one of them that is as near.
        for partly in [false, true] {
            for (part, triangles) in parts(drawing.model) {
                let most = M::seen_through(part);
                if most.is_some() != partly || most.is_some_and(|most| most < M::SOLID) {
                    continue;
                }
                for some in triangles.chunks(LOOK) {
                    let some = some.iter().map(|triangle| (part, *triangle));
                    if !self.triangles::<M, false>(drawing, some, given_up) {
                        return false;
                    }
                }
            }
        }
        if M::CELL.is_some() && !drawing.through.is_empty() {
            self.through = vec![f32::NEG_INFINITY; self.nearest.len()];
        }
        drawing.through.chunks(LOOK).all(|some| {
            let some = some.iter().map(|through| (through.part, through.triangle));
            self.triangles::<M, true>(drawing, some, given_up)
        })
    }

    /// Draws `some` of the triangles one after another, `OVER` what hides all or not; false when it is `given_up` before.
    fn triangles<'a, M: Painted<Part: 'a>, const OVER: bool>(
        &mut self,
        drawing: &Drawing<M>,
        some: impl Iterator<Item = (&'a M::Part, [u32; 3])>,
        given_up: &impl Fn() -> bool,
    ) -> bool {
        if given_up() {
            return false;
        }
        self.looked = 0;
        for (part, triangle) in some {
            self.triangle::<M, OVER>(drawing, part, triangle);
            if self.looked >= LOOK_SAMPLES {
                if given_up() {
                    return false;
                }
                self.looked = 0;
            }
        }
        true
    }

    /// Draws a triangle: where it hides all, or, `over` that, where something is seen through it.
    fn triangle<M: Painted, const OVER: bool>(&mut self, drawing: &Drawing<M>, part: &M::Part, triangle: [u32; 3]) {
        let numbers = triangle.map(|corner| corner as usize);
        let corners = numbers.map(|corner| drawing.samples[corner]);
        let (high, low) = least_and_most(corners.map(|corner| corner[1]));
        let rows = first(high).max(self.top)..first(low).min(self.top + self.rows);
        if rows.is_empty() {
            return;
        }
        let Some((facing, back)) = facing(corners) else {
            return;
        };
        let partly = M::seen_through(part).is_some();
        let behind = match M::back(part) {
            Back::Hidden if back => return,
            // What of a back hides all is left for later too: here, it would be seen through the front.
            Back::Behind if back && partly && !OVER => return,
            Back::Behind if back => drawing.camera.behind(),
            _ => 0.,
        };
        let seen = Seen {
            mesh: &drawing.mesh,
            camera: drawing.camera,
            numbers,
            corners,
            facing,
        };
        let colors = drawing.model.colors(part, &seen);
        let near = Spread::<1>::new(corners, corners.map(|corner| [corner[2]]));
        let (farthest, nearest) = least_and_most(corners.map(|corner| corner[2]));
        for row in rows {
            let y = row as f32 + 0.5;
            let (left, right) = across(corners, y);
            let start = (row - self.top) * self.width;
            let columns = first(left)..first(right).min(self.width);
            self.looked += columns.len();
            for column in columns {
                let x = column as f32 + 0.5;
                let at = start + column;
                // Of one seen almost from its edge, what is past its corners by rounding is far off.
                let near = near.at(x, y)[0].clamp(farthest, nearest) - behind;
                // The back of what is seen through and has one side is seen where there is nothing else.
                let hidden = behind > 0. && OVER && self.nearest[at] > BACK;
                // Of two as near, the later is laid on the other.
                if near < self.nearest[at] || hidden {
                    continue;
                }
                let Some(color) = colors.at(x, y) else {
                    continue;
                };
                if partly {
                    // Nothing is of it there.
                    if color[3] <= 0. {
                        continue;
                    }
                    if OVER {
                        // What hides all is there already, and what is nearer may be over it.
                        if behind == 0. && color[3] >= M::SOLID {
                            continue;
                        }
                        if M::CELL.is_some() {
                            self.through[at] = self.through[at].max(near + behind);
                        }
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
                    if color[3] < M::SOLID {
                        continue;
                    }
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
            near + camera.behind()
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

#[inline]
pub fn minus(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    from_fn(|axis| a[axis] - b[axis])
}

#[inline]
pub fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// `a` made 1 long; none when it is of no length to tell which way it goes.
#[inline]
pub fn unit(a: [f32; 3]) -> Option<[f32; 3]> {
    let length = dot(a, a).sqrt();
    (length > 0. && length.is_finite()).then(|| a.map(|side| side / length))
}
