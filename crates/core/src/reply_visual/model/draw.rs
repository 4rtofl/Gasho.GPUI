// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A model drawn into a picture, by the CPU: gpui has nothing that draws one, and so the three OSes draw it alike. It is
//! seen from [`EYE`], where what is behind is a little smaller than what is in front. The nearest triangle of each
//! sample is kept, the later of two that are as near, and a pixel is the mean of its samples. What something is seen
//! through is drawn over the rest, triangle by triangle from the farthest. The picture is cut into bands of rows, each
//! drawn by a thread of its own where there are several. What is different from the Viewer's it is copied from is told
//! in `model.rs`.

use std::array::from_fn;
use std::f32::consts::FRAC_PI_2;
use std::sync::atomic::{AtomicBool, Ordering};

use super::{Hides, Model, Part, WHITE, dot, minus, unit};

#[cfg(test)]
mod tests;

/// How far from its middle a model is seen from, and the nearest to there something is drawn as it is.
const EYE: f32 = 4.8;
const NEAREST: f32 = 0.1;
/// How far it is turned by a drag of one pixel, in radians.
const TURN: f32 = 0.01;
/// Where the light comes from: over the left shoulder of who looks at it.
const LIGHT: [f32; 3] = [-0.45, 0.65, 0.61];
/// How light it is where none comes.
const SHADE: f32 = 0.3;
/// How many triangles are drawn before it is looked whether the picture is still wanted.
const LOOK: usize = 4096;
/// And how many samples are gone over.
const LOOK_SAMPLES: usize = 1 << 20;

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
}

/// The picture to draw: its size in pixels, neither 0, and how many samples across a pixel is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub width: usize,
    pub height: usize,
    pub smooth: usize,
}

/// Where the points of a model are in the samples of a picture.
pub struct Camera {
    /// The sine and the cosine of each.
    yaw: (f32, f32),
    pitch: (f32, f32),
    /// How many samples 1 is, and where the middle of the model is.
    reach: f32,
    middle: [f32; 2],
}

impl Camera {
    /// Of a picture `size` samples wide and high.
    pub fn new(view: View, size: [f32; 2]) -> Self {
        Self {
            yaw: view.yaw.sin_cos(),
            pitch: view.pitch.sin_cos(),
            reach: size[0] / 2. * view.zoom,
            middle: size.map(|side| side / 2.),
        }
    }

    /// `point` as it is seen: to the right, up and near.
    pub fn turned(&self, [x, y, z]: [f32; 3]) -> [f32; 3] {
        let ((sin, cos), (dip, level)) = (self.yaw, self.pitch);
        let (x, z) = (cos * x + sin * z, cos * z - sin * x);
        [x, level * y - dip * z, dip * y + level * z]
    }

    /// How much larger what is at `point` is seen than at the middle.
    pub fn grown(&self, point: [f32; 3]) -> f32 {
        EYE / (EYE - self.turned(point)[2]).max(NEAREST)
    }

    /// The sample `point` is in, to the right and down, and how near it is: flat stays flat.
    pub fn sample(&self, point: [f32; 3]) -> [f32; 3] {
        let grown = self.reach * self.grown(point);
        let [x, y, z] = self.turned(point).map(|side| side * grown);
        [self.middle[0] + x, self.middle[1] - y, z]
    }
}

/// `model` drawn as `view`: its pixels from the top left, each blue, green, red and how much it hides. None once it is
/// `unwanted`.
pub fn draw(model: &Model, view: View, frame: Frame, unwanted: &AtomicBool) -> Option<Vec<u8>> {
    // One is left to the window. The web does not know how many it has, and has one.
    let threads = std::thread::available_parallelism().map_or(1, |all| (all.get() - 1).clamp(1, 8));
    draw_on(threads, model, view, frame, unwanted)
}

/// [`draw`] on so many threads.
pub fn draw_on(threads: usize, model: &Model, view: View, frame: Frame, unwanted: &AtomicBool) -> Option<Vec<u8>> {
    let camera = &Camera::new(
        view,
        [frame.width, frame.height].map(|side| (side * frame.smooth) as f32),
    );
    let mut samples = vec![[0f32; 3]; model.points.len()];
    let share = samples.len().div_ceil(threads).max(1);
    let shares = samples.chunks_mut(share).zip(model.points.chunks(share));
    let seen = each(threads, shares, |(samples, points)| {
        for (sample, point) in samples.iter_mut().zip(points) {
            *sample = camera.sample(*point);
        }
        true
    });

    let samples = &samples;
    let seen_through = &seen_through(model, samples);
    let mut picture = vec![0; frame.width * frame.height * 4];
    let rows = frame.height.div_ceil(threads);
    let bands = picture.chunks_mut(rows * frame.width * 4).enumerate();
    let drawn = seen
        && each(threads, bands, |(at, pixels)| {
            let mut band = Band::new(
                frame.width * frame.smooth,
                at * rows * frame.smooth,
                pixels.len() / (frame.width * 4) * frame.smooth,
            );
            let drawn = band.draw(model, camera, samples, seen_through, unwanted);
            if drawn {
                band.average(frame.smooth, pixels);
            }
            drawn
        });
    drawn.then_some(picture)
}

/// The triangles something is seen through, from the farthest to the nearest, with how near the middle of each is.
fn seen_through<'a>(model: &'a Model, samples: &[[f32; 3]]) -> Vec<(f32, &'a Part, [u32; 3])> {
    let mut found = Vec::new();
    let mut start = 0;
    for part in &model.parts {
        let triangles = &model.triangles[start..start + part.count];
        start += part.count;
        if part.paint.hides == Hides::Partly {
            found.extend(triangles.iter().map(|triangle| {
                let near = triangle.map(|corner| samples[corner as usize][2]);
                (near.iter().sum::<f32>() / 3., part, *triangle)
            }));
        }
    }
    // Those as near as each other stay in the order of the parts.
    found.sort_by(|(a, ..), (b, ..)| a.total_cmp(b));
    found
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

/// Gives the pixels where nothing is, of a picture `width` wide, the color of one beside them, for what is drawn larger
/// than it is not to have the black of those mixed in at its outline.
pub fn spread_colors(pixels: &mut [u8], width: usize) {
    let pixels = pixels.as_chunks_mut::<4>().0;
    let height = pixels.len() / width.max(1);
    for y in 0..height {
        for x in 0..width {
            let at = y * width + x;
            if pixels[at][3] != 0 {
                continue;
            }
            let (left, right) = (x.saturating_sub(1), (x + 1).min(width - 1));
            let (over, under) = (y.saturating_sub(1), (y + 1).min(height - 1));
            // It still hides nothing, and so is not taken for something by the next.
            let beside = [
                (left, y),
                (right, y),
                (x, over),
                (x, under),
                (left, over),
                (right, over),
                (left, under),
                (right, under),
            ];
            if let Some([blue, green, red, _]) = (beside.into_iter())
                .map(|(x, y)| pixels[y * width + x])
                .find(|pixel| pixel[3] != 0)
            {
                pixels[at] = [blue, green, red, 0];
            }
        }
    }
}

/// Rows of samples.
struct Band {
    width: usize,
    top: usize,
    rows: usize,
    /// How near what is seen at each sample is.
    nearest: Vec<f32>,
    /// Red, green, blue and how much it hides.
    colors: Vec<[u8; 4]>,
    /// The samples gone over since it was looked whether the picture is still wanted.
    looked: usize,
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

/// Which way a triangle faces, of its two sides the one that is seen, and whether that is the one it goes
/// counterclockwise on; none when it is seen from its edge, or is none.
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
        Some((normal.map(|side| -side), false))
    } else {
        Some((normal, true))
    }
}

fn light(normal: [f32; 3]) -> f32 {
    SHADE + (1. - SHADE) * dot(normal, LIGHT).max(0.)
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
            colors: vec![[0; 4]; width * rows],
            looked: 0,
        }
    }

    /// Draws what of the model is in these rows; false when it stopped as `unwanted`.
    fn draw(
        &mut self,
        model: &Model,
        camera: &Camera,
        samples: &[[f32; 3]],
        seen_through: &[(f32, &Part, [u32; 3])],
        unwanted: &AtomicBool,
    ) -> bool {
        let is_unwanted = || unwanted.load(Ordering::Relaxed);
        let mut draw = |part: &Part, triangle: [u32; 3]| {
            let corners = triangle.map(|corner| corner as usize);
            self.triangle(model, camera, part, corners, corners.map(|corner| samples[corner]));
            if self.looked < LOOK_SAMPLES {
                return true;
            }
            self.looked = 0;
            !is_unwanted()
        };
        let mut start = 0;
        for part in &model.parts {
            let triangles = &model.triangles[start..start + part.count];
            start += part.count;
            if part.paint.hides == Hides::Partly {
                continue;
            }
            for some in triangles.chunks(LOOK) {
                if is_unwanted() || !some.iter().all(|triangle| draw(part, *triangle)) {
                    return false;
                }
            }
        }
        // What something is seen through is drawn over the rest.
        (seen_through.chunks(LOOK))
            .all(|some| !is_unwanted() && some.iter().all(|(_, part, triangle)| draw(part, *triangle)))
    }

    /// Draws the triangle between the points `numbers`, which are at `corners`.
    fn triangle(&mut self, model: &Model, camera: &Camera, part: &Part, numbers: [usize; 3], corners: [[f32; 3]; 3]) {
        let (high, low) = least_and_most(corners.map(|corner| corner[1]));
        let rows = first(high).max(self.top)..first(low).min(self.top + self.rows);
        if rows.is_empty() {
            return;
        }
        let Some((facing, front)) = facing(corners) else {
            return;
        };
        if part.shut && !front {
            return;
        }
        let paint = &part.paint;
        let shades: [[f32; 4]; 3] = numbers.map(|number| {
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
            let light = light(normal);
            from_fn(|channel| {
                let amount = paint.color[channel] * f32::from(color[channel]);
                if channel < 3 { amount * light } else { amount / 255. }
            })
        });
        let shade = (shades[0] != shades[1] || shades[0] != shades[2]).then(|| Spread::<4>::new(corners, shades));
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
                let near = near.at(x, y)[0].clamp(farthest, nearest);
                if near < self.nearest[at] {
                    continue;
                }
                let color = shade.as_ref().map_or(shades[0], |shade| shade.at(x, y));
                if paint.hides == Hides::Partly {
                    self.colors[at] = over(self.colors[at], color);
                    continue;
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
}
