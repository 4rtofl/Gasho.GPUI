// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A 3D model read for the Viewer: the triangles of its surface, and what they are painted with. The process that reads
//! a file (`reader.rs`) makes one of an stl (`stl.rs`), an obj (`obj.rs`) or a glb (`glb.rs`); the window draws it into
//! a picture (`draw.rs`), again as it is turned (`model_pane.rs`).
//!
//! Whatever the format, x goes to the right, y up, and z toward whoever looks at the front.

pub(super) mod draw;
mod glb;
mod obj;
mod packed;
mod stl;
#[cfg(test)]
pub(super) mod tests;

use std::array::from_fn;
use std::borrow::Cow;
use std::ops::Neg;
use std::sync::OnceLock;

use gasho_gpui::i18n;
use serde::{Deserialize, Serialize};

use super::formats::{Contents, extension};

/// The most a model takes, in bytes: written as base64, what is taken of the answer of the process that reads it, 64 MiB
/// (`reader.rs`), less a little. A million triangles fit, also when no two have a corner in common.
const MOST: usize = 49_000_000;
/// What a part takes of it.
const PART: usize = 216;
/// How much shorter than the longest side of a model another is that only rounding made.
const ROUNDING: f64 = 1e-6;

/// Why a file is not shown. The process that reads it does not know the language of the screens: the window says it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum Why {
    Broken,
    /// There is no surface in it.
    Empty,
    TooFine,
    /// It is of this version of glTF.
    Version(u32),
    /// It needs this extension of glTF.
    Needs(String),
    /// A part of it is in another file.
    Elsewhere,
}

impl Why {
    pub(super) fn said(&self) -> Cow<'static, str> {
        match self {
            Why::Broken => i18n::text("viewer-model-broken"),
            Why::Empty => i18n::text("viewer-model-empty"),
            Why::TooFine => i18n::text("viewer-model-too-fine"),
            Why::Version(version) => {
                i18n::text_with("viewer-model-version", [("version", i18n::plain(*version))]).into()
            }
            Why::Needs(name) => i18n::text_with("viewer-model-needs", [("name", name.as_str().into())]).into(),
            Why::Elsewhere => i18n::text("viewer-model-elsewhere"),
        }
    }
}

/// What is read of a file, or why it is not.
type Read<T> = Result<T, Why>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Model {
    /// How wide, how high and how deep it is, as the file measures it.
    pub(super) size: [f64; 3],
    /// The file measures it in meters: an stl and an obj do not say in what.
    pub(super) meters: bool,
    /// z is up in the file: an stl and an obj do not say which way is, and are read as the programs mean it that write
    /// them.
    pub(super) z_up: bool,
    /// Some of its pictures could not be read.
    pub(super) pictures_missing: bool,
    /// The corners of the triangles, from the middle of the model, which is within 1 of it.
    #[serde(with = "packed")]
    points: Vec<[f32; 3]>,
    /// Which way the surface faces at each corner, where it is round: 0 where its triangles are flat. Empty when all are.
    #[serde(with = "packed")]
    normals: Vec<[f32; 3]>,
    /// Where each corner is on the picture of its part. Empty when no part has one.
    #[serde(with = "packed")]
    places: Vec<[f32; 2]>,
    /// The color of each corner, which its part's is multiplied by. Empty when all are white.
    #[serde(with = "packed")]
    colors: Vec<[u8; 4]>,
    #[serde(with = "packed")]
    triangles: Vec<[u32; 3]>,
    parts: Vec<Part>,
    pictures: Vec<Picture>,
}

/// Triangles painted alike.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Part {
    /// How many they are, after those of the parts before it.
    count: usize,
    paint: Paint,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Paint {
    /// Red, green and blue as a screen shows them, and how much it hides, each up to 1.
    color: [f32; 4],
    /// Which of the model's pictures is on it.
    picture: Option<usize>,
    /// What is past the sides of the picture, across and down.
    wrap: [Wrap; 2],
    /// The pixels of the picture, where it is seen large, do not go over into one another.
    sharp: bool,
    /// The light it gives off, seen together with its color.
    glow: Option<Glow>,
    hides: Hides,
    /// It is on both sides of the surface, and not only on that from which its corners go around to the left.
    both_sides: bool,
    /// No light changes it.
    unlit: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Glow {
    /// Red, green and blue, as those of a paint.
    color: [f32; 3],
    /// Which of the model's pictures tells how much of it there is at each place. It is laid on as that of the paint.
    picture: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
enum Wrap {
    Repeat,
    Mirror,
    Clamp,
}

/// How a paint hides what is behind it: the later, the more is made of how much its picture says it hides.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
enum Hides {
    All,
    /// As much as its color says, whatever its picture and its corners do.
    Evenly,
    /// As much as it says.
    Partly,
    /// All where it hides at least this much, and nothing elsewhere.
    From(f32),
}

impl Hides {
    /// Whether something is seen through it.
    fn partly(self) -> bool {
        matches!(self, Self::Partly | Self::Evenly)
    }
}

impl Paint {
    /// Which of the model's pictures tells where it gives off light.
    fn glowing(&self) -> Option<usize> {
        self.glow.as_ref()?.picture
    }

    /// Whether anything is seen of what is painted with it.
    fn shows(&self) -> bool {
        match self.hides {
            Hides::From(least) => self.color[3] >= least,
            Hides::Partly => self.color[3] > 0.,
            Hides::All | Hides::Evenly => true,
        }
    }
}

/// The one color of a model whose file tells none.
const PLAIN: Paint = Paint {
    color: [0.72, 0.76, 0.82, 1.],
    picture: None,
    wrap: [Wrap::Repeat; 2],
    sharp: false,
    glow: None,
    hides: Hides::All,
    // An stl and an obj go around either way.
    both_sides: true,
    unlit: false,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Picture {
    whole: Pixels,
    /// It made half as large, again and again down to one pixel, for a surface that shows it small: in each of the ways
    /// that [`Picture::shown`] tells apart. Made as it is drawn.
    #[serde(skip)]
    halves: [OnceLock<Vec<Pixels>>; 4],
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Pixels {
    width: usize,
    height: usize,
    #[serde(with = "packed")]
    colors: Vec<[u8; 4]>,
}

/// What a corner is besides where it is.
#[derive(Clone, Copy)]
struct Look {
    normal: [f32; 3],
    place: [f32; 2],
    color: [u8; 4],
}

const WHITE: [u8; 4] = [255; 4];
const UNPAINTED: Look = Look {
    normal: [0.; 3],
    place: [0.; 2],
    color: WHITE,
};

/// A model as it is read.
#[derive(Default)]
struct Shape {
    points: Vec<[f64; 3]>,
    looks: Vec<Look>,
    triangles: Vec<[u32; 3]>,
    parts: Vec<Part>,
    /// How many of the triangles are in the parts.
    painted: usize,
}

impl Shape {
    /// Adds a corner, and tells its number.
    fn corner(&mut self, point: [f64; 3], look: Look) -> Read<u32> {
        if self.points.len() >= MOST / 12 {
            return Err(Why::TooFine);
        }
        self.points.push(point);
        self.looks.push(look);
        Ok(self.points.len() as u32 - 1)
    }

    /// Adds a triangle by the numbers of its corners.
    fn triangle(&mut self, corners: [u32; 3]) -> Read<()> {
        if self.triangles.len() >= MOST / 12 {
            return Err(Why::TooFine);
        }
        self.triangles.push(corners);
        Ok(())
    }

    /// Paints the triangles added since the last paint.
    fn paint(&mut self, paint: Paint) {
        let count = self.triangles.len() - self.painted;
        self.painted = self.triangles.len();
        match self.parts.last_mut() {
            Some(last) if last.paint == paint => last.count += count,
            _ => self.parts.push(Part { count, paint }),
        }
    }

    /// The model, once all of it is read and painted.
    fn finish(self, meters: bool, z_up: bool) -> Read<Model> {
        if self.triangles.is_empty() {
            return Err(Why::Empty);
        }
        let (mut low, mut high) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for &corner in self.triangles.iter().flatten() {
            let point = self.points.get(corner as usize).ok_or(Why::Broken)?;
            if !point.iter().all(|at| at.is_finite()) {
                return Err(Why::Broken);
            }
            low = from_fn(|axis| low[axis].min(point[axis]));
            high = from_fn(|axis| high[axis].max(point[axis]));
        }
        let size: [f64; 3] = from_fn(|axis| high[axis] - low[axis]);
        let longest = size.iter().fold(0f64, |longest, side| longest.max(*side));
        let radius = size.iter().map(|side| side * side).sum::<f64>().sqrt() / 2.;
        if !radius.is_finite() {
            return Err(Why::Broken);
        }
        // All of its triangles on lines or in points, nothing of it is seen from anywhere.
        let wide = |triangle: &[u32; 3]| {
            let [a, b, c] = triangle.map(|corner| self.points[corner as usize]);
            let [u, v]: [[f64; 3]; 2] = [b, c].map(|corner| from_fn(|axis| (corner[axis] - a[axis]) / radius));
            let area: [f64; 3] = from_fn(|axis| {
                let (next, last) = ((axis + 1) % 3, (axis + 2) % 3);
                u[next] * v[last] - u[last] * v[next]
            });
            let squared = |way: [f64; 3]| way.iter().map(|side| side * side).sum::<f64>();
            squared(area).sqrt() > (squared(u) + squared(v)) * ROUNDING
        };
        if !self.triangles.iter().any(wide) {
            return Err(Why::Empty);
        }
        let middle: [f64; 3] = from_fn(|axis| low[axis] + size[axis] / 2.);
        let looks = &self.looks;
        let round = looks.iter().any(|look| look.normal != UNPAINTED.normal);
        let placed = |part: &Part| part.paint.picture.or(part.paint.glowing()).is_some();
        let placed = self.parts.iter().any(placed);
        let colored = looks.iter().any(|look| look.color != WHITE);
        let mut model = Model {
            // Of a floor that a node turned, a height is left that is none.
            size: size.map(|side| if side < longest * ROUNDING { 0. } else { side }),
            meters,
            z_up,
            pictures_missing: false,
            points: self
                .points
                .iter()
                .map(|point| from_fn(|axis| ((point[axis] - middle[axis]) / radius) as f32))
                .collect(),
            normals: looks.iter().filter(|_| round).map(|look| look.normal).collect(),
            places: looks.iter().filter(|_| placed).map(|look| look.place).collect(),
            colors: looks.iter().filter(|_| colored).map(|look| look.color).collect(),
            triangles: self.triangles,
            parts: self.parts,
            pictures: Vec::new(),
        };
        if model.bytes() > MOST {
            // Of so many triangles, each is too small for the way it faces at its corners to tell.
            model.normals = Vec::new();
        }
        if model.bytes() > MOST {
            return Err(Why::TooFine);
        }
        Ok(model)
    }
}

impl Model {
    /// How many triangles its surface is made of.
    pub(super) fn count(&self) -> usize {
        self.triangles.len()
    }

    /// How far it reaches from its middle along each axis, as its points are kept.
    pub(super) fn half(&self) -> [f32; 3] {
        let whole = self.size.iter().map(|side| side * side).sum::<f64>().sqrt();
        self.size
            .map(|side| if whole > 0. { (side / whole) as f32 } else { 0. })
    }

    /// What it takes of [`MOST`].
    fn bytes(&self) -> usize {
        let pixels: usize = self.pictures.iter().map(|picture| picture.whole.colors.len()).sum();
        12 * (self.points.len() + self.normals.len() + self.triangles.len())
            + 8 * self.places.len()
            + 4 * (self.colors.len() + pixels)
            + PART * (self.parts.len() + self.pictures.len())
    }
}

fn contents(read: Read<Model>) -> Contents {
    match read {
        Ok(model) => Contents::Model(Box::new(model)),
        Err(why) => Contents::Declined(why),
    }
}

pub(super) fn read_stl(bytes: Vec<u8>) -> Contents {
    contents(stl::read(&bytes))
}

pub(super) fn read_obj(bytes: Vec<u8>) -> Contents {
    // What a compiler makes has the same extension, and is no text.
    if bytes.contains(&0) {
        return Contents::Unknown;
    }
    contents(obj::read(bytes))
}

pub(super) fn read_glb(bytes: Vec<u8>) -> Contents {
    contents(glb::read(&bytes))
}

/// A text without the mark that some programs, as PowerShell, write before one in UTF-8.
fn unmarked(text: &[u8]) -> &[u8] {
    text.strip_prefix(b"\xef\xbb\xbf").unwrap_or(text)
}

/// The lines of a text, each as its words.
fn lines(text: &[u8]) -> impl Iterator<Item = impl Iterator<Item = &[u8]>> {
    unmarked(text)
        .split(|&byte| byte == b'\n' || byte == b'\r')
        .map(|line| line.split(u8::is_ascii_whitespace).filter(|word| !word.is_empty()))
}

/// Whether `text`, of the file called `name`, has a surface to show: a face of an obj, or a triangle of an stl. That of a
/// glb has none.
pub(super) fn has_surface(name: &str, text: &str) -> bool {
    let faces = extension(name).is_some_and(|extension| extension.eq_ignore_ascii_case("obj"));
    lines(text.as_bytes()).any(|mut words| {
        if faces {
            matches!(words.next(), Some(b"f"))
        } else {
            words.any(|word| word.eq_ignore_ascii_case(b"facet"))
        }
    })
}

/// The next three words of a line, as numbers.
fn three<'a>(words: &mut impl Iterator<Item = &'a [u8]>) -> Option<[f64; 3]> {
    let mut number = || std::str::from_utf8(words.next()?).ok()?.parse::<f64>().ok();
    Some([number()?, number()?, number()?])
}

/// A place of a program that has z up, with y up.
fn upright<T: Neg<Output = T>>([x, y, z]: [T; 3]) -> [T; 3] {
    [x, z, -y]
}

fn minus(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    from_fn(|axis| a[axis] - b[axis])
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// `a` made 1 long; none when it is of no length to tell which way it goes.
fn unit(a: [f32; 3]) -> Option<[f32; 3]> {
    let length = dot(a, a).sqrt();
    (length > 0. && length.is_finite()).then(|| a.map(|side| side / length))
}
