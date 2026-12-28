// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The pictures of a pptx that tell what to draw, one step after another, as Windows draws: an EMF, and a WMF, its older
//! form. A table of Excel and an equation are most often on a slide as one. What makes the PDF draws nothing of a WMF, and
//! of an EMF no text and few of the fills: a table would be there with its lines alone.

use std::collections::{BTreeSet, HashMap};
use std::f64::consts::{FRAC_PI_2, TAU};
use std::mem::{replace, take};
use std::rc::Rc;
use std::sync::Arc;

use docboss_font::symbol_to_unicode;
use encoding_rs::Encoding;
use image::imageops::FilterType;
use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use oxml_layout::output::FontData;
use oxml_layout::{
    Color, FillRule, FontFile, FontId, FontManager, GlyphRun, LineCap, LineJoin, MediaId, Paint, Path, PathCommand,
    PathElement, Point, PositionedElement, Rect, Stroke, Transform,
};
use ttf_parser::{Face, name_id};

use super::super::office;
use super::paints::group;
use super::symbols::{Symbols, is_symbol};

/// The most points that all of what is drawn of one has, about as many as a page is drawn with in no time.
const MOST_POINTS: usize = 200_000;
/// The most pixels of a picture in one.
const MOST_PIXELS: u64 = 4096 * 4096;
/// The most states that are kept to go back to, the most things of a WMF, and the most places that are left out at once.
const MOST_KEPT: usize = 1000;
/// The most that what is drawn is seen in all of.
const MOST_CLIPS: usize = 32;
/// How far one place goes over another that it is beside, for how numbers are rounded.
const SLACK: f64 = 1e-6;
/// In how many of the steps after it a fill that is there twice is looked for.
const MOST_BETWEEN: usize = 64;
/// The least that a line is wide, in points: one as wide as a dot of a printer would hardly be seen.
const LEAST_LINE: f64 = 0.4;

/// What a WMF begins with that tells how large it is.
const PLACEABLE: [u8; 4] = [0xD7, 0xCD, 0xC6, 0x9A];

/// What a picture, or a fill, makes with what is behind it: that where it is white (and) or black (or), or the other way
/// around where it is white (xor).
const AND: u32 = 0x0088_00C6;
const OR: u32 = 0x00EE_0086;
const XOR: u32 = 0x0066_0046;
const FILL: u32 = 0x00F0_0021;
const FILL_AND: u32 = 0x00A0_00C9;
const FILL_XOR: u32 = 0x005A_0049;
const BLACK: u32 = 0x0000_0042;
const WHITE: u32 = 0x00FF_0062;

/// Whether `file` is an EMF or a WMF.
pub(super) fn is_one(file: &[u8]) -> bool {
    is_emf(file) || is_wmf(file)
}

fn is_emf(file: &[u8]) -> bool {
    file.starts_with(&[1, 0, 0, 0]) && file.get(40..44) == Some(b" EMF".as_slice())
}

fn is_wmf(file: &[u8]) -> bool {
    file.starts_with(&PLACEABLE) || matches!(file, [1 | 2, 0, 9, 0, 0, 1 | 3, ..])
}

/// Adds the fonts that the text in `file` is in to `fonts`, and what it is written with to `characters`.
pub(super) fn said(file: &[u8], fonts: &mut BTreeSet<String>, characters: &mut BTreeSet<char>) {
    let mut letters = Letters::default();
    let _ = played(file, 0., &mut letters, &|color| color, &|_| None::<Vec<u8>>);
    for (font, character) in letters.asked {
        characters.extend(meant(&font, character));
        fonts.insert(font.to_string());
    }
}

/// What is drawn of `file`, which is `size` points large on a slide, in the fonts of `letters` and with each color after
/// `change`. `kept` makes the file that the PDF has of a picture in it. None if it is not to be read, or too much for a
/// page.
pub(super) fn drawn(
    file: &[u8],
    size: f64,
    letters: &mut Letters,
    change: &dyn Fn([u8; 4]) -> [u8; 4],
    kept: &dyn Fn(DynamicImage) -> Option<Vec<u8>>,
) -> Option<Drawn> {
    played(file, size, letters, change, kept)
}

/// What is drawn of one, in the units it is told in.
pub(super) struct Drawn {
    /// Where the picture is in those.
    frame: Rect,
    elements: Vec<PositionedElement>,
    /// How many points those have.
    pub(super) points: usize,
}

impl Drawn {
    /// It in `place`.
    pub(super) fn placed(&self, place: Rect) -> PositionedElement {
        let [across, down] = [place.width / self.frame.width, place.height / self.frame.height];
        let transform = Transform {
            a: across,
            b: 0.,
            c: 0.,
            d: down,
            e: place.x - self.frame.x * across,
            f: place.y - self.frame.y * down,
        };
        // Half of a line at its edge is out of it.
        let [x, y] = [LEAST_LINE / across, LEAST_LINE / down].map(|its| its.abs().clamp(1., 1e6));
        let clip = Path::rect(Rect {
            x: self.frame.x - x,
            y: self.frame.y - y,
            width: self.frame.width + 2. * x,
            height: self.frame.height + 2. * y,
        });
        group(transform, Some(clip), self.elements.clone())
    }
}

/// Goes over all of `file`, which is `size` points large on a slide.
fn played(
    file: &[u8],
    size: f64,
    letters: &mut Letters,
    change: &dyn Fn([u8; 4]) -> [u8; 4],
    kept: &dyn Fn(DynamicImage) -> Option<Vec<u8>>,
) -> Option<Drawn> {
    let head = Record(file);
    let mut state = State::default();
    let mut per_millimeter = [96. / 25.4; 2];
    let frame = if is_emf(file) {
        let [from, to] = [head.pair(24)?, head.pair(32)?];
        let [pixels, millimeters] = [head.pair(72)?, head.pair(80)?];
        for at in 0..2 {
            if pixels[at] > 0. && millimeters[at] > 0. {
                per_millimeter[at] = pixels[at] / millimeters[at];
            }
        }
        // In hundredths of a millimeter.
        let of_frame = [from, to].map(|its| [0, 1].map(|at| its[at] / 100. * per_millimeter[at]));
        let of_frame = between(of_frame).filter(|its| its.width > 0. && its.height > 0.);
        of_frame.or_else(|| between([head.pair(8)?, head.pair(16)?]))?
    } else {
        let its = size_of_wmf(file)?;
        state.mode = 8;
        state.window = its;
        state.viewport[1] = its[1].map(f64::abs);
        between([[0.; 2], state.viewport[1]])?
    };
    if !(frame.width > 0. && frame.height > 0.) {
        return None;
    }
    let mut player = Player {
        state,
        saved: Vec::new(),
        rest: &[],
        objects: HashMap::new(),
        path: None,
        told: Vec::new(),
        inverted: None,
        held: Vec::new(),
        drawn: Vec::new(),
        points: 0,
        leaves_out: false,
        per_millimeter,
        least: LEAST_LINE * frame.width.max(frame.height) / size.max(1.),
        letters,
        change,
        kept,
    };
    if is_emf(file) {
        player.play(file);
    } else {
        player.play_wmf(file);
    }
    player.put_held();
    let Player {
        drawn,
        points,
        leaves_out,
        ..
    } = player;
    let elements: Vec<_> = drawn
        .into_iter()
        .flat_map(|(clip, elements)| clip.around(elements))
        .collect();
    // One may be empty, but not one that is told in what is not read here alone.
    (points <= MOST_POINTS && !(elements.is_empty() && leaves_out)).then_some(Drawn {
        frame,
        elements,
        points,
    })
}

fn between([from, to]: [[f64; 2]; 2]) -> Option<Rect> {
    let its = Rect {
        x: from[0].min(to[0]),
        y: from[1].min(to[1]),
        width: (to[0] - from[0]).abs(),
        height: (to[1] - from[1]).abs(),
    };
    [its.x, its.y, its.width, its.height]
        .iter()
        .all(|its| its.is_finite())
        .then_some(its)
}

/// Where a WMF begins and how large it is, in the units it is told in.
fn size_of_wmf(file: &[u8]) -> Option<[[f64; 2]; 2]> {
    if file.starts_with(&PLACEABLE) {
        let head = Record(file);
        let [from, to] = [head.short_pair(6)?, head.short_pair(10)?];
        return Some([from, [to[0] - from[0], to[1] - from[1]]]).filter(|its| its[1].iter().all(|side| *side != 0.));
    }
    let of = |kind: u32| {
        let (_, its) = records_of_wmf(file).find(|(its, _)| *its == kind)?;
        let [y, x] = its.short_pair(0)?;
        Some([x, y])
    };
    let size = of(0x020C).filter(|its| its.iter().all(|side| *side != 0.))?;
    Some([of(0x020B).unwrap_or_default(), size])
}

/// The steps of a WMF, each of what it does, and with what.
fn records_of_wmf(file: &[u8]) -> impl Iterator<Item = (u32, Record<'_>)> {
    let mut at = 18 + if file.starts_with(&PLACEABLE) { 22 } else { 0 };
    std::iter::from_fn(move || {
        let head = Record(file.get(at..)?);
        let size = (head.whole(0)? as usize).checked_mul(2).filter(|its| *its >= 6)?;
        let kind = u32::from(head.short(4)?);
        let its = head.0.get(6..size)?;
        at += size;
        (kind != 0).then_some((kind, Record(its)))
    })
}

/// The first of the `steps` of an EMF, of what it does and with what, and those after it.
fn first(steps: &[u8]) -> Option<(u32, Record<'_>, &[u8])> {
    let head = Record(steps);
    let kind = head.whole(0).filter(|kind| *kind != 14)?;
    let size = head.size(4).filter(|size| *size >= 8)?;
    let (its, rest) = steps.split_at_checked(size)?;
    Some((kind, Record(its), rest))
}

/// What is told in a step, in numbers with their lowest byte first.
#[derive(Clone, Copy)]
struct Record<'a>(&'a [u8]);

impl<'a> Record<'a> {
    fn whole(self, at: usize) -> Option<u32> {
        let its = self.0.get(at..at.checked_add(4)?)?;
        Some(u32::from_le_bytes(its.try_into().ok()?))
    }

    fn short(self, at: usize) -> Option<u16> {
        let its = self.0.get(at..at.checked_add(2)?)?;
        Some(u16::from_le_bytes(its.try_into().ok()?))
    }

    fn size(self, at: usize) -> Option<usize> {
        usize::try_from(self.whole(at)?).ok()
    }

    fn number(self, at: usize) -> Option<f64> {
        Some(f64::from(self.whole(at)? as i32))
    }

    fn pair(self, at: usize) -> Option<[f64; 2]> {
        Some([self.number(at)?, self.number(at + 4)?])
    }

    fn short_pair(self, at: usize) -> Option<[f64; 2]> {
        Some([self.short(at)?, self.short(at + 2)?].map(|its| f64::from(its as i16)))
    }

    fn color(self, at: usize) -> Option<[u8; 3]> {
        let [red, green, blue, _] = self.whole(at)?.to_le_bytes();
        Some([red, green, blue])
    }

    /// The `many` pairs from `at` on, of 4 bytes a number or of 2.
    fn pairs(self, at: usize, many: usize, is_short: bool) -> Option<Vec<[f64; 2]>> {
        let size = if is_short { 4 } else { 8 };
        let its = self.0.get(at..at.checked_add(many.checked_mul(size)?)?)?;
        its.chunks_exact(size)
            .map(|its| {
                if is_short {
                    Record(its).short_pair(0)
                } else {
                    Record(its).pair(0)
                }
            })
            .collect()
    }

    /// The parts of a bitmap, which are where it tells from `at` on.
    fn bitmap(self, at: usize) -> Option<[&'a [u8]; 2]> {
        let part = |at: usize| {
            let from = self.size(at)?;
            self.0.get(from..from.checked_add(self.size(at + 4)?)?)
        };
        Some([part(at)?, part(at + 8)?]).filter(|[_, bits]| !bits.is_empty())
    }
}

#[derive(Clone)]
struct State {
    world: Transform,
    /// Where the window begins and how large it is, and the same of where that is seen.
    window: [[f64; 2]; 2],
    viewport: [[f64; 2]; 2],
    mode: u32,
    at: [f64; 2],
    pen: Option<Rc<Pen>>,
    brush: Option<Brush>,
    font: Rc<Font>,
    color: [u8; 3],
    behind: [u8; 3],
    is_opaque: bool,
    align: u32,
    fill_rule: FillRule,
    /// Whether an arc goes to the right from where it begins.
    is_clockwise: bool,
    /// What a fill or a line makes with what is behind it.
    combines: u32,
    clip: Clip,
    /// The clip that is there when there is no other.
    floor: Clip,
}

impl Default for State {
    fn default() -> Self {
        Self {
            world: Transform::IDENTITY,
            window: [[0.; 2], [1.; 2]],
            viewport: [[0.; 2], [1.; 2]],
            mode: 1,
            at: [0.; 2],
            pen: Some(Rc::new(Pen::of([0; 3]))),
            brush: Some(Brush::Solid([u8::MAX; 3])),
            font: Rc::default(),
            color: [0; 3],
            behind: [u8::MAX; 3],
            is_opaque: true,
            align: 0,
            fill_rule: FillRule::EvenOdd,
            is_clockwise: false,
            combines: 13,
            clip: Clip::default(),
            floor: Clip::default(),
        }
    }
}

/// Where what is drawn is seen: in all of these.
#[derive(Clone, Default)]
struct Clip {
    rect: Option<Rect>,
    paths: Vec<Arc<Path>>,
    /// And in none of these, which are apart from each other. What has another form than a rectangle is told as all that is
    /// around it, in hundreds of them.
    left_out: Vec<Rect>,
    /// The last rectangle that it was told as, and how that became one on the screen.
    told: Option<([[f64; 2]; 2], Transform)>,
}

impl Clip {
    fn within(&mut self, path: Path) {
        if self.paths.len() < MOST_CLIPS {
            self.paths.push(Arc::new(path));
        }
    }

    fn within_rect(&mut self, its: Rect) {
        self.rect = Some(self.rect.map_or(its, |rect| {
            let [x, y] = [rect.x.max(its.x), rect.y.max(its.y)];
            let [right, bottom] = [
                (rect.x + rect.width).min(its.x + its.width),
                (rect.y + rect.height).min(its.y + its.height),
            ];
            Rect {
                x,
                y,
                width: (right - x).max(0.),
                height: (bottom - y).max(0.),
            }
        }));
    }

    fn without(&mut self, its: Rect) {
        let is_apart = |other: &Rect| {
            let [across, down] = [
                (its.x, its.width, other.x, other.width),
                (its.y, its.height, other.y, other.height),
            ]
            .map(|(one, size, other, of_other)| one + size <= other + SLACK || other + of_other <= one + SLACK);
            across || down
        };
        if self.left_out.len() >= MOST_KEPT || !self.left_out.iter().all(is_apart) {
            let others = take(&mut self.left_out);
            self.within(all_but(&others));
        }
        self.left_out.push(its);
    }

    /// How many points tell it.
    fn points(&self) -> usize {
        self.left_out.len() + self.paths.iter().map(|its| its.commands.len()).sum::<usize>()
    }

    fn is_same(&self, other: &Self) -> bool {
        let mut paths = self.paths.iter().zip(&other.paths);
        self.rect == other.rect
            && self.left_out == other.left_out
            && self.paths.len() == other.paths.len()
            && paths.all(|(one, other)| Arc::ptr_eq(one, other))
    }

    fn around(self, elements: Vec<PositionedElement>) -> Vec<PositionedElement> {
        let paths = self.paths.into_iter().map(|its| (*its).clone());
        let left_out = (!self.left_out.is_empty()).then(|| all_but(&self.left_out));
        let clips = self.rect.map(Path::rect).into_iter().chain(paths);
        let clips = clips.chain(left_out);
        clips.fold(elements, |its, clip| vec![group(Transform::IDENTITY, Some(clip), its)])
    }
}

/// All that there is but `places`, which are apart from each other.
fn all_but(places: &[Rect]) -> Path {
    let around = 1e6;
    let all = Rect {
        x: -around,
        y: -around,
        width: 2. * around,
        height: 2. * around,
    };
    let its = [&all].into_iter().chain(places);
    Path {
        commands: its.flat_map(|its| Path::rect(*its).commands).collect(),
        fill_rule: FillRule::EvenOdd,
    }
}

struct Pen {
    color: [u8; 3],
    /// None for one that is as wide as a dot, however large the picture is.
    width: Option<f64>,
    /// How long it is drawn and left out in turn, in its widths or as it is told (`Err`).
    dash: Result<&'static [f64], Vec<f64>>,
    cap: LineCap,
    join: LineJoin,
}

impl Pen {
    fn of(color: [u8; 3]) -> Self {
        Self {
            color,
            width: None,
            dash: Ok(&[]),
            cap: LineCap::Round,
            join: LineJoin::Round,
        }
    }

    /// The one of `style`, if that draws anything.
    fn styled(style: u32, width: f64, color: [u8; 3]) -> Option<Self> {
        let dash: &[f64] = match style & 0xF {
            1 => &[3., 1.],
            2 | 8 => &[1., 1.],
            3 => &[3., 1., 1., 1.],
            4 => &[3., 1., 1., 1., 1., 1.],
            5 => return None,
            _ => &[],
        };
        Some(Self {
            width: (width != 0.).then_some(width.abs()),
            dash: Ok(dash),
            cap: match style & 0xF00 {
                0x100 => LineCap::Square,
                0x200 => LineCap::Butt,
                _ => LineCap::Round,
            },
            join: match style & 0xF000 {
                0x1000 => LineJoin::Bevel,
                0x2000 => LineJoin::Miter,
                _ => LineJoin::Round,
            },
            ..Self::of(color)
        })
    }
}

#[derive(Clone, Copy)]
enum Brush {
    Solid([u8; 3]),
    /// Lines of a color, with what is behind them seen between them.
    Lines([u8; 3]),
    /// A pattern of the color of the text and of that behind it: how much of it is the latter.
    Pattern(f64),
}

struct Font {
    name: Rc<str>,
    is_bold: bool,
    is_italic: bool,
    is_underlined: bool,
    is_struck: bool,
    /// How large it is: the letters, or a line of them if that is more than nothing.
    height: f64,
    /// How far its lines are turned to the left, in degrees.
    turned: f64,
    charset: u8,
}

impl Default for Font {
    fn default() -> Self {
        Self::called("Arial", 12.)
    }
}

impl Font {
    /// The font `name`, which may tell how it looks too: 「Arial Bold Italic」.
    fn called(mut name: &str, height: f64) -> Self {
        let mut looks = [false; 2];
        while let Some((at, its)) = [" Bold", " Italic"]
            .iter()
            .enumerate()
            .find_map(|(at, look)| Some((at, name.strip_suffix(look)?)))
        {
            looks[at] = true;
            name = its;
        }
        Self {
            // That of a text from top to bottom.
            name: name.strip_prefix('@').unwrap_or(name).into(),
            is_bold: looks[0],
            is_italic: looks[1],
            is_underlined: false,
            is_struck: false,
            height,
            turned: 0.,
            charset: 0,
        }
    }
}

enum Object {
    Pen(Option<Rc<Pen>>),
    Brush(Option<Brush>),
    Font(Rc<Font>),
}

/// A picture that is held until what is drawn next tells how it is seen.
struct Held {
    way: Transform,
    picture: DynamicImage,
    combines: u32,
    clip: Clip,
}

/// A text, and how far each of its letters goes if that is told.
struct Text {
    letters: Vec<(Letter, Option<f64>)>,
    from: [f64; 2],
    /// What it is seen in, or has behind it, as its options tell.
    place: Option<[[f64; 2]; 2]>,
    options: u32,
    /// Whether it is upright however the picture is turned over.
    is_upright: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Letter {
    Character(char),
    /// One of the glyphs in the font.
    Glyph(u16),
}

impl Letter {
    /// The part of a sign that it is in `font`, if it is not drawn as one alone.
    fn part_in(self, font: &Font) -> Option<Part> {
        match self {
            Self::Character(its) if font.name.eq_ignore_ascii_case("Symbol") => Part::of(place_of(its)),
            Self::Character(its) if font.name.eq_ignore_ascii_case(OF_EQUATIONS) => Part::over(place_of(its)),
            _ => None,
        }
    }
}

/// A part of a tall bracket or of a tall integral, as the font Symbol has it, or of an arrow over letters. Few others have
/// these, and none has them where they meet each other there and leave room for the rest of an equation.
struct Part {
    /// Its line, how thick that is and how far it goes, in the size of the font.
    commands: Vec<PathCommand>,
    thick: f64,
    wide: f64,
}

impl Part {
    /// The one at `place`.
    fn of(place: char) -> Option<Self> {
        let place = u32::from(place);
        // Those that are the other way around: each at the right is as one at the left, and those at the bottom as at the
        // top.
        let is_of_right = (0xF6..=0xFE).contains(&place);
        let left = if is_of_right { place - 16 } else { place };
        let is_at_bottom = matches!(left, 0xE8 | 0xEB | 0xEE | 0xF5);
        let is_turned = is_of_right || left == 0xF5;

        let at = |[x, y]: [f64; 2]| Point { x, y };
        let from = |x: f64| PathCommand::MoveTo(at([x, -0.081]));
        let line = |to: [f64; 2]| PathCommand::LineTo(at(to));
        let curve = |[c1, c2, to]: [[f64; 2]; 3]| PathCommand::CurveTo {
            c1: at(c1),
            c2: at(c2),
            to: at(to),
        };
        // Its line, and from where on it is that when it is turned: from its right.
        let (commands, right) = match left {
            0xE6 | 0xE8 => {
                let its = curve([[0.065, 0.5], [0.19, 0.76], [0.43, 0.921]]);
                (vec![from(0.065), line([0.065, 0.186]), its], 0.384)
            }
            0xE7 => (vec![from(0.065), line([0.065, 0.926])], 0.384),
            0xE9 | 0xEB => (vec![from(0.024), line([0.024, 0.902]), line([0.343, 0.902])], 0.36),
            0xEA => (vec![from(0.024), line([0.024, 0.926])], 0.36),
            0xEC | 0xEE => {
                let its = curve([[0.229, 0.8], [0.31, 0.9], [0.444, 0.915]]);
                (vec![from(0.229), line([0.229, 0.6]), its], 0.458)
            }
            0xED => {
                let its = [
                    from(0.229),
                    line([0.229, 0.13]),
                    curve([[0.229, 0.3], [0.14, 0.4], [0.014, 0.4225]]),
                    curve([[0.14, 0.445], [0.229, 0.55], [0.229, 0.715]]),
                    line([0.229, 0.926]),
                ];
                (its.into(), 0.458)
            }
            0xEF => (vec![from(0.229), line([0.229, 0.926])], 0.458),
            0xF3 | 0xF5 => {
                let its = [
                    from(0.373),
                    line([0.373, 0.42]),
                    curve([[0.373, 0.75], [0.44, 0.9], [0.62, 0.9]]),
                    curve([[0.66, 0.9], [0.69, 0.88], [0.69, 0.85]]),
                ];
                (its.into(), 0.746)
            }
            0xF4 => (vec![from(0.373), line([0.373, 0.97])], 0.746),
            _ => return None,
        };
        // From the line on up.
        let way = Transform {
            a: if is_turned { -1. } else { 1. },
            b: 0.,
            c: 0.,
            d: if is_at_bottom { 1. } else { -1. },
            e: if is_turned { right } else { 0. },
            f: if is_at_bottom { -0.845 } else { 0. },
        };
        let (thick, wide) = match left {
            0xE6..=0xEB => (0.047, 0.384),
            0xEC..=0xEF => (0.047, 0.494),
            _ => (0.084, 0.686),
        };
        Some(Self {
            commands: moved(commands, way),
            thick,
            wide,
        })
    }

    /// The one at `place` in the font of equations: the end of an arrow, or what makes it longer.
    fn over(place: char) -> Option<Self> {
        let at = |x: f64, y: f64| Point { x, y };
        let mut commands = vec![PathCommand::MoveTo(at(0., 0.)), PathCommand::LineTo(at(0.43, 0.))];
        let wide = match place {
            'u' => 0.42,
            'r' => {
                commands.extend([
                    PathCommand::LineTo(at(0.49, 0.)),
                    PathCommand::MoveTo(at(0.38, -0.1)),
                    PathCommand::LineTo(at(0.5, 0.)),
                    PathCommand::LineTo(at(0.38, 0.1)),
                ]);
                0.52
            }
            _ => return None,
        };
        Some(Self {
            commands,
            thick: 0.047,
            wide,
        })
    }

    /// It in a font of the size `em`, from `[e, f]` on.
    fn drawn(self, [e, f]: [f64; 2], em: f64, color: Color) -> PositionedElement {
        let way = Transform {
            a: em,
            b: 0.,
            c: 0.,
            d: em,
            e,
            f,
        };
        PositionedElement::Path(PathElement {
            path: Path {
                commands: moved(self.commands, way),
                fill_rule: FillRule::NonZero,
            },
            fill: None,
            stroke: Some(Stroke::new(Paint::Solid(color), self.thick * em)),
        })
    }
}

struct Player<'a> {
    state: State,
    saved: Vec<State>,
    /// The steps of an EMF after the one that is done.
    rest: &'a [u8],
    objects: HashMap<u32, Object>,
    /// The path that is being told, and the last that was.
    path: Option<Vec<PathCommand>>,
    told: Vec<PathCommand>,
    /// The color that all is the other way around with, until it is so again: what is black then is of that color, and the
    /// rest as it was.
    inverted: Option<[u8; 3]>,
    held: Vec<Held>,
    drawn: Vec<(Clip, Vec<PositionedElement>)>,
    points: usize,
    /// Whether something in it is not drawn.
    leaves_out: bool,
    per_millimeter: [f64; 2],
    least: f64,
    letters: &'a mut Letters,
    change: &'a dyn Fn([u8; 4]) -> [u8; 4],
    kept: &'a dyn Fn(DynamicImage) -> Option<Vec<u8>>,
}

impl<'a> Player<'a> {
    fn play(&mut self, file: &'a [u8]) {
        self.rest = file;
        while let Some((kind, its, rest)) = first(self.rest)
            && self.points <= MOST_POINTS
        {
            self.rest = rest;
            // One that cannot be read draws nothing.
            self.leaves_out |= self.step(kind, its).is_none();
        }
    }

    /// Does what a record of an EMF tells.
    fn step(&mut self, kind: u32, its: Record) -> Option<()> {
        let state = &mut self.state;
        match kind {
            9 | 11 if matches!(state.mode, 7 | 8) => {
                let size = its.pair(8).filter(|its| its.iter().all(|side| *side != 0.))?;
                *(if kind == 9 {
                    &mut state.window[1]
                } else {
                    &mut state.viewport[1]
                }) = size;
            }
            10 => state.window[0] = its.pair(8)?,
            12 => state.viewport[0] = its.pair(8)?,
            17 => state.mode = its.whole(8)?,
            18 => state.is_opaque = its.whole(8)? == 2,
            19 => {
                state.fill_rule = match its.whole(8)? {
                    2 => FillRule::NonZero,
                    _ => FillRule::EvenOdd,
                }
            }
            20 => state.combines = its.whole(8)?,
            22 => state.align = its.whole(8)?,
            24 => state.color = its.color(8)?,
            25 => state.behind = its.color(8)?,
            27 => {
                state.at = its.pair(8)?;
                let at = self.point(self.state.at);
                if let Some(path) = &mut self.path {
                    path.push(PathCommand::MoveTo(at));
                }
            }
            28 => state.floor = state.clip.clone(),
            29 | 30 => {
                let place = [its.pair(8)?, its.pair(16)?];
                let way = self.way();
                // One that is told again in other units is where it was before: so is the place that a picture is put in
                // another at, with each text of that picture.
                let is_told = self
                    .state
                    .clip
                    .told
                    .is_some_and(|(its, before)| its == place && before != way);
                if kind == 29 {
                    self.clip_to(place, false);
                } else if !is_told {
                    self.clip_to(place, true);
                    self.state.clip.told = Some((place, way));
                }
            }
            31 | 32 if matches!(state.mode, 7 | 8) => {
                let [across, down] = [its.pair(8)?, its.pair(16)?].map(|[by, of]| by / of);
                let size = if kind == 31 {
                    &mut state.viewport[1]
                } else {
                    &mut state.window[1]
                };
                let scaled = [size[0] * across, size[1] * down];
                *size = Some(scaled).filter(|its| its.iter().all(|side| side.is_finite() && *side != 0.))?;
            }
            33 if self.saved.len() < MOST_KEPT => self.saved.push(state.clone()),
            34 => {
                let back = its.whole(8)? as i32;
                let to = self
                    .saved
                    .len()
                    .checked_sub(usize::try_from(back.checked_neg()?).ok()?)?;
                self.state = self.saved.drain(to..).next()?;
            }
            35 | 36 => {
                let part = |at: usize| Some(f64::from(f32::from_bits(its.whole(8 + 4 * at)?)));
                let way = Transform {
                    a: part(0)?,
                    b: part(1)?,
                    c: part(2)?,
                    d: part(3)?,
                    e: part(4)?,
                    f: part(5)?,
                };
                let mode = if kind == 35 { 4 } else { its.whole(32)? };
                let world = match mode {
                    1 => Transform::IDENTITY,
                    2 => way.then(state.world),
                    3 => state.world.then(way),
                    _ => way,
                };
                let parts = [world.a, world.b, world.c, world.d, world.e, world.f];
                // No picture goes further, and the PDF has no number for it.
                state.world = parts.iter().all(|its| its.abs() < 1e9).then_some(world)?;
            }
            37 => self.select(its.whole(8)?)?,
            38 => {
                let pen = Pen::styled(its.whole(12)?, its.number(16)?, its.color(24)?);
                self.objects.insert(its.whole(8)?, Object::Pen(pen.map(Rc::new)));
            }
            39 => {
                let color = its.color(16)?;
                let brush = match its.whole(12)? {
                    1 => None,
                    2 => Some(Brush::Lines(color)),
                    _ => Some(Brush::Solid(color)),
                };
                self.objects.insert(its.whole(8)?, Object::Brush(brush));
            }
            40 => drop(self.objects.remove(&its.whole(8)?)),
            82 => {
                let name = units(its.0.get(40..104)?);
                let name = String::from_utf16_lossy(name.split(|its| *its == 0).next()?);
                let mut font = Font::called(&name, its.number(12)?);
                font.turned = its.number(20)? / 10.;
                font.is_bold |= its.number(28)? >= 600.;
                let &[italic, underlined, struck, charset] = its.0.get(32..36)? else {
                    return None;
                };
                font.is_italic |= italic != 0;
                [font.is_underlined, font.is_struck] = [underlined != 0, struck != 0];
                font.charset = charset;
                self.objects.insert(its.whole(8)?, Object::Font(Rc::new(font)));
            }
            93 | 94 => {
                let brush = its.bitmap(16).and_then(|its| pattern(its, kind == 93));
                self.objects.insert(its.whole(8)?, Object::Brush(brush));
            }
            95 => {
                let [style, of_brush] = [its.whole(28)?, its.whole(36)?];
                // One that is not told in the units of the picture is as wide as a dot.
                let width = if style & 0xF_0000 == 0 { 0. } else { its.number(32)? };
                let mut pen = Pen::styled(style, width, its.color(40)?).filter(|_| of_brush != 1);
                if let Some(pen) = pen.as_mut().filter(|_| style & 0xF == 7) {
                    let many = its.size(48)?.min(16);
                    pen.dash = Err((0..many).map(|at| its.number(52 + 4 * at)).collect::<Option<_>>()?);
                }
                self.objects.insert(its.whole(8)?, Object::Pen(pen.map(Rc::new)));
            }
            42..=44 => {
                let place = between([its.pair(8)?, its.pair(16)?])?;
                let path = match kind {
                    42 => Path::ellipse(place),
                    43 => Path::rect(place),
                    _ => {
                        let [across, down] = its.pair(24)?;
                        Path::round_rect(place, across.abs().min(down.abs()) / 2.)
                    }
                };
                self.figure(moved(path.commands, self.way()), false, true);
            }
            45..=47 => {
                let [place, ends] = [8, 24].map(|at| Some([its.pair(at)?, its.pair(at + 8)?]));
                self.arc(kind, place?, ends?)?;
            }
            57 => state.is_clockwise = its.whole(8)? == 2,
            54 => self.go_on(vec![its.pair(8)?], false),
            2..=6 | 85..=89 => {
                let is_short = kind >= 85;
                let points = its.pairs(28, its.size(24)?, is_short)?;
                match if is_short { kind - 83 } else { kind } {
                    2 => self.figure(self.curves(&points), false, false),
                    3 => self.figure(self.lines(&points, true), false, true),
                    4 => self.figure(self.lines(&points, false), false, false),
                    goes_on => self.go_on(points, goes_on == 5),
                }
            }
            7 | 8 | 90 | 91 => {
                let many = its.size(24)?;
                let counts = its.0.get(32..32_usize.checked_add(many.checked_mul(4)?)?)?;
                let points = its.pairs(32 + 4 * many, its.size(28)?, kind >= 90)?;
                let mut points = &points[..];
                let is_closed = matches!(kind, 8 | 91);
                let mut commands = Vec::new();
                for count in counts.as_chunks::<4>().0 {
                    let (figure, others) = points.split_at_checked(Record(count).size(0)?)?;
                    commands.extend(self.lines(figure, is_closed));
                    points = others;
                }
                self.figure(commands, false, is_closed);
            }
            59 => self.path = Some(Vec::new()),
            60 => self.told = self.path.take()?,
            61 => self.path.as_mut()?.push(PathCommand::Close),
            62..=64 => {
                let path = take(&mut self.told);
                self.draw(path, kind != 64, kind != 62);
            }
            67 => {
                let path = Path {
                    commands: take(&mut self.told),
                    fill_rule: state.fill_rule,
                };
                if its.whole(8)? != 1 {
                    state.clip = state.floor.clone();
                }
                state.clip.within(path);
            }
            68 => self.path = None,
            // What is told for GDI+, most often with the same for others.
            70 if its.0.get(12..16) == Some(b"EMF+".as_slice()) => return None,
            // A gradient, of a color at each of its corners: in rectangles from one to another, or in triangles.
            118 => {
                let [many, parts] = [its.size(24)?, its.size(28)?];
                let sides = if its.whole(32)? == 2 { 3 } else { 2 };
                for part in 0..parts {
                    let corners = (0..sides).map(|at| {
                        let from = 36 + 16 * its.size(36 + 16 * many + 4 * (sides * part + at))?;
                        let color = [its.short(from + 8)?, its.short(from + 10)?, its.short(from + 12)?];
                        Some((its.pair(from)?, color.map(|its| f64::from(its) / 256.)))
                    });
                    let (corners, colors): (Vec<_>, Vec<_>) = corners.collect::<Option<Vec<_>>>()?.into_iter().unzip();
                    let mixed = |at: usize| colors.iter().map(|its: &[f64; 3]| its[at]).sum::<f64>() / sides as f64;
                    let color = [0, 1, 2].map(|at| mixed(at).round() as u8);
                    let figure = match corners[..] {
                        [[x, y], [to_x, to_y]] => self.lines(&[[x, y], [to_x, y], [to_x, to_y], [x, to_y]], true),
                        _ => self.lines(&corners, true),
                    };
                    self.fill_with(Brush::Solid(color), 13, figure);
                    if self.points > MOST_POINTS {
                        break;
                    }
                }
            }
            75 => {
                match its.whole(12)? {
                    1 => {}
                    5 => state.clip = state.floor.clone(),
                    _ => return None,
                }
                // Of rectangles, each where it is on the screen.
                let many = if its.size(8)? >= 32 { its.size(24)? } else { 0 };
                let its = its.pairs(48, many.checked_mul(2)?, false)?;
                let places = its.as_chunks::<2>().0.iter().filter_map(|its| between(*its));
                match &places.collect::<Vec<_>>()[..] {
                    [] => {}
                    [one] => state.clip.within_rect(*one),
                    places => state.clip.within(Path {
                        commands: places.iter().flat_map(|its| Path::rect(*its).commands).collect(),
                        fill_rule: FillRule::NonZero,
                    }),
                }
            }
            76 | 77 | 81 | 114 if self.letters.fonts.is_none() => {}
            76 | 77 | 114 => {
                let [from, size] = [its.pair(24)?, its.pair(32)?];
                let combines = its.whole(40)?;
                let Some([head, bits]) = its.bitmap(84) else {
                    if combines == FILL_XOR {
                        self.invert(its);
                    }
                    return self.fill(from, size, combines);
                };
                let mut picture = bitmap(head, bits)?;
                if kind == 114 {
                    let [_, _, opacity, has] = combines.to_le_bytes();
                    picture = with_opacity(picture, (has & 1 == 1).then_some([head, bits]), opacity);
                }
                let seen = if kind == 76 { size } else { its.pair(100)? };
                let picture = part_of(picture, its.pair(44)?, seen.map(f64::abs));
                self.put_picture(from, size, picture, combines);
            }
            81 => {
                let [head, bits] = its.bitmap(48)?;
                let picture = bitmap(head, bits)?;
                let [[x, y], size] = [its.pair(32)?, its.pair(40)?];
                // From its lowest row, as most are told.
                let from_top = f64::from(picture.height()) - y - size[1];
                let picture = part_of(picture, [x, from_top], size);
                self.put_picture(its.pair(24)?, its.pair(72)?, picture, its.whole(68)?);
            }
            83 | 84 => {
                let [many, from] = [its.size(44)?, its.size(48)?];
                let options = its.whole(52)?;
                let text = |size: usize| its.0.get(from..from.checked_add(many.checked_mul(size)?)?);
                // With how far down each letter goes after how far it goes, in some.
                let step = if options & 0x2000 != 0 { 8 } else { 4 };
                let widths = its.size(72).filter(|its| *its > 0);
                let width = |at: usize| its.number(widths?.checked_add(at * step)?);
                let letters = if kind == 83 {
                    self.spelled(text(1)?, &width)
                } else if options & 0x10 != 0 {
                    let glyphs = units(text(2)?).into_iter().enumerate();
                    glyphs.map(|(at, its)| (Letter::Glyph(its), width(at))).collect()
                } else {
                    let mut at = 0;
                    let characters = char::decode_utf16(units(text(2)?));
                    let characters = characters.map(|its| its.unwrap_or(char::REPLACEMENT_CHARACTER));
                    let letters = characters.map(|its| {
                        let from = at;
                        at += its.len_utf16();
                        let widths: Option<Vec<f64>> = (from..at).map(&width).collect();
                        (Letter::Character(its), widths.map(|its| its.iter().sum::<f64>()))
                    });
                    letters.collect()
                };
                self.say(Text {
                    letters,
                    from: its.pair(36)?,
                    place: its.pair(56).zip(its.pair(64)).map(|(from, to)| [from, to]),
                    options,
                    is_upright: its.whole(24)? == 1,
                });
            }
            // A short text, which may tell no place that it is seen in.
            108 => {
                let [many, options] = [its.size(16)?, its.size(20)?];
                let has_place = options & 0x100 == 0;
                let from: usize = if has_place { 52 } else { 36 };
                let text = |size: usize| its.0.get(from..from.checked_add(many.checked_mul(size)?)?);
                let text: String = match options & 0x210 {
                    0 => String::from_utf16_lossy(&units(text(2)?)),
                    // Each is told in the lower of its two bytes.
                    0x200 => text(1)?.iter().map(|its| char::from(*its)).collect(),
                    _ => return None,
                };
                let place = [its.pair(36), its.pair(44)].map(|its| its.filter(|_| has_place));
                self.say(Text {
                    letters: text.chars().map(|its| (Letter::Character(its), None)).collect(),
                    from: its.pair(8)?,
                    place: place[0].zip(place[1]).map(|(from, to)| [from, to]),
                    options: options as u32,
                    is_upright: its.whole(24)? == 1,
                });
            }
            // Other ways to draw a dot, an arc, a text or a picture, and to fill a region.
            15 | 41 | 53 | 55 | 56 | 71..=74 | 78..=80 | 96 | 97 | 116 => return None,
            _ => {}
        }
        Some(())
    }

    /// Does what each record of a WMF tells, most of them as the one of an EMF that does the same.
    fn play_wmf(&mut self, file: &[u8]) {
        for (kind, its) in records_of_wmf(file) {
            if self.points > MOST_POINTS {
                break;
            }
            self.leaves_out |= self.step_of_wmf(kind, its).is_none();
        }
    }

    fn step_of_wmf(&mut self, kind: u32, its: Record) -> Option<()> {
        let short = |at: usize| Some(i32::from(its.short(2 * at)? as i16));
        // The numbers of a place are told from the last on.
        let last = |many: usize| (0..many).rev().map(&short).collect::<Option<Vec<_>>>();
        let color = |at: usize| Some(its.whole(at)? as i32);
        match kind {
            0x020B => self.tell(10, &last(2)?),
            0x020C => self.tell(9, &last(2)?),
            0x0102 => self.tell(18, &[short(0)?]),
            0x0104 => self.tell(20, &[short(0)?]),
            0x0106 => self.tell(19, &[short(0)?]),
            0x012E => self.tell(22, &[short(0)?]),
            0x0201 => self.tell(25, &[color(0)?]),
            0x0209 => self.tell(24, &[color(0)?]),
            0x001E => self.tell(33, &[]),
            0x0127 => self.tell(34, &[short(0)?]),
            0x012D => self.tell(37, &[i32::from(its.short(0)?)]),
            0x01F0 => self.tell(40, &[i32::from(its.short(0)?)]),
            0x0214 => self.tell(27, &last(2)?),
            0x0213 => self.tell(54, &last(2)?),
            0x0415 => self.tell(29, &last(4)?),
            0x0416 => self.tell(30, &last(4)?),
            // A region, which is none here.
            0x012C => {
                self.state.clip = self.state.floor.clone();
                Some(())
            }
            0x0418 => self.tell(42, &last(4)?),
            0x041B => self.tell(43, &last(4)?),
            0x061C => self.tell(44, &last(6)?),
            0x0817 => self.tell(45, &last(8)?),
            0x0830 => self.tell(46, &last(8)?),
            0x081A => self.tell(47, &last(8)?),
            0x02FA => {
                let at = self.free()?;
                self.tell(38, &[at as i32, short(0)?, short(1)?, 0, color(6)?])
            }
            0x02FC => {
                let at = self.free()?;
                self.tell(39, &[at as i32, short(0)?, color(2)?])
            }
            0x02FB => {
                let &[italic, underlined, struck, charset, ..] = its.0.get(10..)? else {
                    return None;
                };
                let name = its.0.get(18..)?.split(|its| *its == 0).next()?;
                let mut font = Font::called(&decoded(name, charset), f64::from(short(0)?));
                font.turned = f64::from(short(2)?) / 10.;
                font.is_bold |= short(4)? >= 600;
                font.is_italic |= italic != 0;
                [font.is_underlined, font.is_struck] = [underlined != 0, struck != 0];
                font.charset = charset;
                self.objects.insert(self.free()?, Object::Font(Rc::new(font)));
                Some(())
            }
            // A palette, a pattern or a region.
            0x00F7 | 0x0142 | 0x01F9 | 0x06FF => {
                self.objects.insert(self.free()?, Object::Brush(None));
                Some(())
            }
            0x0324 | 0x0325 | 0x0538 => {
                let many = usize::from(its.short(0)?);
                let mut numbers = vec![0; 4];
                let from = if kind == 0x0538 {
                    let counts = its.0.get(2..2 + 2 * many)?.as_chunks::<2>().0;
                    let counts: Vec<i32> = counts.iter().map(|its| i32::from(u16::from_le_bytes(*its))).collect();
                    let all: i64 = counts.iter().map(|its| i64::from(*its)).sum();
                    numbers.extend([many as i32, i32::try_from(all).ok()?]);
                    numbers.extend(counts);
                    1 + many
                } else {
                    numbers.push(many as i32);
                    1
                };
                let points = its.0.get(2 * from..)?.as_chunks::<2>().0;
                numbers.extend(points.iter().map(|its| i32::from(i16::from_le_bytes(*its))));
                let kind = match kind {
                    0x0324 => 3,
                    0x0325 => 4,
                    _ => 8,
                };
                self.tell(kind, &numbers)
            }
            0x061D => {
                let [x, y, width, height]: [i32; 4] = last(6)?[..4].try_into().ok()?;
                self.fill([x, y].map(f64::from), [width, height].map(f64::from), its.whole(0)?)
            }
            0x0940 | 0x0B41 | 0x0F43 if self.letters.fonts.is_none() => Some(()),
            // One with no picture is a fill.
            0x0940 if its.0.len() <= 18 => {
                let [x, y, width, height]: [i32; 4] = last(9)?[..4].try_into().ok()?;
                self.fill([x, y].map(f64::from), [width, height].map(f64::from), its.whole(0)?)
            }
            0x0940 | 0x0B41 | 0x0F43 => {
                // What it is taken from comes first, and which of it: all of it for the first of these.
                let of_part = match kind {
                    0x0940 => 0,
                    0x0B41 => 2,
                    _ => 3,
                };
                let from = 2 + of_part + 2;
                let [height, width, y, x] =
                    [short(from)?, short(from + 1)?, short(from + 2)?, short(from + 3)?].map(f64::from);
                let (head, bits) = parts_of_bitmap(its.0.get(2 * (from + 4)..)?)?;
                let mut picture = bitmap(head, bits)?;
                if of_part > 0 {
                    let at = of_part;
                    let [rows, columns, top, left] =
                        [short(at)?, short(at + 1)?, short(at + 2)?, short(at + 3)?].map(f64::from);
                    let top = if kind == 0x0F43 {
                        f64::from(picture.height()) - top - rows
                    } else {
                        top
                    };
                    picture = part_of(picture, [left, top], [columns, rows]);
                }
                self.put_picture([x, y], [width, height], picture, its.whole(0)?);
                Some(())
            }
            0x0521 => {
                let many = usize::from(its.short(0)?);
                let after = 1 + many.div_ceil(2);
                self.say(Text {
                    letters: self.spelled(its.0.get(2..2 + many)?, &|_| None),
                    from: [short(after + 1)?, short(after)?].map(f64::from),
                    place: None,
                    options: 0,
                    is_upright: true,
                });
                Some(())
            }
            0x0A32 => {
                let many = usize::from(its.short(4)?);
                let options = u32::from(its.short(6)?);
                let has_place = options & 6 != 0;
                let place = has_place
                    .then(|| Some([its.short_pair(8)?, its.short_pair(12)?]))
                    .flatten();
                let from = if has_place { 16 } else { 8 };
                let widths = Record(its.0.get(from + many.next_multiple_of(2)..).unwrap_or_default());
                let width = |at: usize| Some(f64::from(widths.short(2 * at)? as i16));
                self.say(Text {
                    letters: self.spelled(its.0.get(from..from + many)?, &width),
                    from: [short(1)?, short(0)?].map(f64::from),
                    place,
                    options,
                    is_upright: true,
                });
                Some(())
            }
            // As those of an EMF that are not drawn here.
            0x0228 | 0x012A | 0x012B | 0x0429 | 0x0419 | 0x0548 | 0x041F | 0x0922 | 0x0B23 | 0x0D33 => None,
            _ => Some(()),
        }
    }

    /// The first place that nothing is in, which the next thing of a WMF takes.
    fn free(&self) -> Option<u32> {
        (0..MOST_KEPT as u32).find(|at| !self.objects.contains_key(at))
    }

    /// Does what the record `kind` of an EMF does with `numbers`.
    fn tell(&mut self, kind: u32, numbers: &[i32]) -> Option<()> {
        let size = 8 + 4 * numbers.len() as u32;
        let head = [kind, size].into_iter().flat_map(u32::to_le_bytes);
        let its: Vec<u8> = head.chain(numbers.iter().flat_map(|its| its.to_le_bytes())).collect();
        self.step(kind, Record(&its))
    }

    /// The letters of `text`, in those of the font's language, each byte of which goes as far as `width` tells.
    fn spelled(&self, text: &[u8], width: &dyn Fn(usize) -> Option<f64>) -> Vec<(Letter, Option<f64>)> {
        let charset = self.state.font.charset;
        let mut letters = Vec::new();
        let mut at = 0;
        while at < text.len() {
            // Only a letter of East Asia is of more bytes than one, of which the first is no letter alone.
            let is_alone = text[at] < 0x80 || encoding(charset).is_single_byte() || at + 1 == text.len();
            let many = if is_alone || charset == 128 && (0xA1..=0xDF).contains(&text[at]) {
                1
            } else {
                2
            };
            let its: Option<Vec<f64>> = (at..at + many).map(width).collect();
            let character = decoded(&text[at..at + many], charset).chars().next();
            letters.extend(
                character.map(|character| (Letter::Character(character), its.map(|its| its.iter().sum::<f64>()))),
            );
            at += many;
        }
        letters
    }

    /// Takes what is `at` its place from now on.
    fn select(&mut self, at: u32) -> Option<()> {
        let state = &mut self.state;
        let grey = |its: u8| Some(Brush::Solid([its; 3]));
        // Those that there always are.
        match at {
            0x8000_0000 => state.brush = grey(0xFF),
            0x8000_0001 => state.brush = grey(0xC0),
            0x8000_0002 => state.brush = grey(0x80),
            0x8000_0003 => state.brush = grey(0x40),
            0x8000_0004 => state.brush = grey(0),
            0x8000_0005 => state.brush = None,
            0x8000_0006 => state.pen = Some(Rc::new(Pen::of([0xFF; 3]))),
            0x8000_0007 => state.pen = Some(Rc::new(Pen::of([0; 3]))),
            0x8000_0008 => state.pen = None,
            0x8000_000A..=0x8000_0011 => state.font = Rc::default(),
            _ => match self.objects.get(&at)? {
                Object::Pen(its) => state.pen = its.clone(),
                Object::Brush(its) => state.brush = *its,
                Object::Font(its) => state.font = its.clone(),
            },
        }
        Some(())
    }

    /// How the units on a page become those of the screen: how many times as large, across and down.
    fn scale(&self) -> [f64; 2] {
        let State {
            mode,
            window: [_, window],
            viewport: [_, viewport],
            ..
        } = &self.state;
        let across = viewport[0] / window[0];
        let down = viewport[1] / window[1];
        // How long a unit is, in millimeters.
        let unit = match mode {
            2 => 0.1,
            3 => 0.01,
            4 => 0.254,
            5 => 0.0254,
            6 => 25.4 / 1440.,
            7 => {
                let least = across.abs().min(down.abs());
                return [least.copysign(across), least.copysign(down)];
            }
            8 => return [across, down],
            _ => return [1.; 2],
        };
        [unit * self.per_millimeter[0], -unit * self.per_millimeter[1]]
    }

    /// How what is told becomes what is on the screen.
    fn way(&self) -> Transform {
        let [a, d] = self.scale();
        let [window, _] = self.state.window;
        let [viewport, _] = self.state.viewport;
        self.state.world.then(Transform {
            a,
            b: 0.,
            c: 0.,
            d,
            e: viewport[0] - window[0] * a,
            f: viewport[1] - window[1] * d,
        })
    }

    fn point(&self, [x, y]: [f64; 2]) -> Point {
        self.way().apply(Point { x, y })
    }

    fn lines(&self, points: &[[f64; 2]], is_closed: bool) -> Vec<PathCommand> {
        let way = self.way();
        let mut its: Vec<_> = points
            .iter()
            .map(|[x, y]| PathCommand::LineTo(way.apply(Point { x: *x, y: *y })))
            .collect();
        if let Some(PathCommand::LineTo(from)) = its.first() {
            its[0] = PathCommand::MoveTo(*from);
        }
        if is_closed && !its.is_empty() {
            its.push(PathCommand::Close);
        }
        its
    }

    /// From the first of `points`, with three of them to each curve after that.
    fn curves(&self, points: &[[f64; 2]]) -> Vec<PathCommand> {
        let way = self.way();
        let points: Vec<Point> = points.iter().map(|[x, y]| way.apply(Point { x: *x, y: *y })).collect();
        let Some((from, others)) = points.split_first() else {
            return Vec::new();
        };
        let curves = others.as_chunks::<3>().0.iter();
        let curves = curves.map(|&[c1, c2, to]| PathCommand::CurveTo { c1, c2, to });
        [PathCommand::MoveTo(*from)].into_iter().chain(curves).collect()
    }

    /// Draws what goes around in the rectangle `place` as an ellipse does, from the way that the first of `ends` is from its
    /// middle to that of the other: a line (45), or all up to a line between its ends (46) or up to its middle (47).
    fn arc(&mut self, kind: u32, place: [[f64; 2]; 2], ends: [[f64; 2]; 2]) -> Option<()> {
        let place = between(place).filter(|its| its.width > 0. && its.height > 0.)?;
        let [wide, high] = [place.width / 2., place.height / 2.];
        let [x, y] = [place.x + wide, place.y + high];
        let [from, to] = ends.map(|its| ((its[1] - y) / high).atan2((its[0] - x) / wide));
        let way = self.way();
        // As it is seen, also where the units go up.
        let goes_down = way.a * way.d - way.b * way.c > 0.;
        let turn = if goes_down == self.state.is_clockwise { 1. } else { -1. };
        let all = ((to - from) * turn).rem_euclid(TAU);
        // All around if it ends where it begins.
        let all = if all > 0. { all } else { TAU };
        let many = (all / FRAC_PI_2).ceil();
        let step = all * turn / many;
        let aside = 4. / 3. * (step / 4.).tan();
        // The place at an angle, or one beside it that a curve to there or from there goes towards.
        let at = |angle: f64, aside: f64| {
            let (sin, cos) = angle.sin_cos();
            way.apply(Point {
                x: x + wide * (cos - aside * sin),
                y: y + high * (sin + aside * cos),
            })
        };
        let start = at(from, 0.);
        let mut commands = if kind == 47 {
            let middle = way.apply(Point { x, y });
            vec![PathCommand::MoveTo(middle), PathCommand::LineTo(start)]
        } else {
            vec![PathCommand::MoveTo(start)]
        };
        commands.extend((0..many as u32).map(|part| {
            let from = from + f64::from(part) * step;
            let to = from + step;
            PathCommand::CurveTo {
                c1: at(from, aside),
                c2: at(to, -aside),
                to: at(to, 0.),
            }
        }));
        if kind != 45 {
            commands.push(PathCommand::Close);
        }
        self.figure(commands, false, kind != 45);
        Some(())
    }

    /// Lines, or curves, from where the last thing ended.
    fn go_on(&mut self, points: Vec<[f64; 2]>, is_curved: bool) {
        let Some(last) = points.last().copied() else {
            return;
        };
        let points: Vec<_> = [self.state.at].into_iter().chain(points).collect();
        self.state.at = last;
        let its = if is_curved {
            self.curves(&points)
        } else {
            self.lines(&points, false)
        };
        self.figure(its, true, false);
    }

    /// Draws `commands`, or adds them to the path that is being told, which one that `goes_on` begins nothing new in.
    fn figure(&mut self, commands: Vec<PathCommand>, goes_on: bool, is_filled: bool) {
        match &mut self.path {
            Some(path) => {
                let from = usize::from(goes_on && !path.is_empty());
                self.points += commands.len();
                path.extend(commands.into_iter().skip(from));
            }
            None => self.draw(commands, is_filled, true),
        }
    }

    fn draw(&mut self, commands: Vec<PathCommand>, is_filled: bool, is_lined: bool) {
        let state = &self.state;
        let fill = state.brush.filter(|_| is_filled).and_then(|brush| self.combined(brush));
        let line = state.pen.clone().filter(|_| is_lined);
        let line = line.and_then(|pen| Some((self.combined(Brush::Solid(pen.color))?, pen)));
        self.points += commands.len();
        if commands.len() < 2 || fill.is_none() && line.is_none() {
            return;
        }
        let stroke = line.map(|(color, pen)| {
            let way = self.way();
            let scale = (way.a * way.d - way.b * way.c).abs().sqrt();
            let width = pen.width.map_or(1., |its| its * scale).max(self.least);
            let dash = match &pen.dash {
                Ok([]) => None,
                // One of a dot is not to be told from a line without any left out.
                Ok(its) => Some(its.iter().map(|its| its * width.max(3. * self.least)).collect()),
                Err(its) => Some(its.iter().map(|its| its * scale).collect::<Vec<_>>())
                    .filter(|its| its.iter().sum::<f64>() > 0.),
            };
            Stroke {
                paint: Paint::Solid(color),
                width,
                cap: if dash.is_some() { LineCap::Butt } else { pen.cap },
                join: pen.join,
                dash,
            }
        });
        let path = Path {
            commands,
            fill_rule: state.fill_rule,
        };
        let fill = fill.map(Paint::Solid);
        self.put(PositionedElement::Path(PathElement { path, fill, stroke }));
    }

    /// The color that `brush` has with what is behind it.
    fn combined(&self, brush: Brush) -> Option<Color> {
        let State {
            color,
            behind,
            combines,
            ..
        } = &self.state;
        let its = match (self.inverted, brush, *combines) {
            (_, _, 11) => return None,
            (Some(color), its, _) => {
                let light = match its {
                    Brush::Solid(its) | Brush::Lines(its) => light(its),
                    Brush::Pattern(its) => its,
                };
                with_alpha(color, 1. - light)
            }
            (_, Brush::Solid(its), 9) => through(its, true),
            (_, Brush::Solid(its), 15) => through(its, false),
            (_, Brush::Solid(its), _) => with_alpha(its, 1.),
            (_, Brush::Lines(its), _) => with_alpha(its, 0.3),
            (_, Brush::Pattern(its), _) => {
                let mixed = |at: usize| f64::from(color[at]) * (1. - its) + f64::from(behind[at]) * its;
                with_alpha([0, 1, 2].map(|at| mixed(at).round() as u8), 1.)
            }
        };
        Some(self.color(its)).filter(|its| its.a > 0.)
    }

    /// `color` after what is made of those of the picture.
    fn color(&self, color: [u8; 4]) -> Color {
        let [r, g, b, a] = (self.change)(color).map(|its| f64::from(its) / 255.);
        Color { r, g, b, a }
    }

    /// Turns all around where `its`, a fill, is, or back if it is so. Only for one that is there again soon: that is how a
    /// pattern is drawn in one color with nothing in the others.
    fn invert(&mut self, its: Record) {
        let place = |its: Record| its.0.get(24..44).map(<[u8]>::to_vec);
        let mut rest = self.rest;
        let is_again = (0..MOST_BETWEEN).any(|_| {
            let Some((kind, other, after)) = first(rest) else {
                return false;
            };
            rest = after;
            kind == 76 && place(other) == place(its)
        });
        self.inverted = match self.state.brush {
            Some(Brush::Solid(color)) if is_again && self.inverted.is_none() => Some(color),
            _ => None,
        };
    }

    /// Fills a rectangle as `combines` tells.
    fn fill(&mut self, from: [f64; 2], size: [f64; 2], combines: u32) -> Option<()> {
        let brush = match combines {
            BLACK => Brush::Solid([0; 3]),
            WHITE => Brush::Solid([u8::MAX; 3]),
            FILL | FILL_AND => self.state.brush?,
            _ => return Some(()),
        };
        let way = placed(from, size, self.way());
        let unit = Rect {
            x: 0.,
            y: 0.,
            width: 1.,
            height: 1.,
        };
        let commands = moved(Path::rect(unit).commands, way);
        self.fill_with(brush, if combines == FILL_AND { 9 } else { 13 }, commands);
        Some(())
    }

    /// Fills `commands` with `brush`, and with that alone.
    fn fill_with(&mut self, brush: Brush, combines: u32, commands: Vec<PathCommand>) {
        let brush = self.state.brush.replace(brush);
        let combines = replace(&mut self.state.combines, combines);
        self.draw(commands, true, false);
        self.state.combines = combines;
        self.state.brush = brush;
    }

    fn clip_to(&mut self, [from, to]: [[f64; 2]; 2], is_within: bool) {
        let way = self.way();
        let Some(place) = between([from, to]) else {
            return;
        };
        let clip = &mut self.state.clip;
        if way.b == 0. && way.c == 0. {
            let place = way.transform_rect_bbox(place);
            if is_within {
                clip.within_rect(place);
            } else {
                clip.without(place);
            }
            return;
        }
        let mut path = all_but(&[]);
        if is_within {
            path.commands.clear();
        }
        path.commands.extend(moved(Path::rect(place).commands, way));
        clip.within(path);
    }

    /// Draws `picture`, or holds it for what it is seen with: one that can be seen through is most often drawn as two, the
    /// first of which tells where.
    fn put_picture(&mut self, from: [f64; 2], size: [f64; 2], picture: DynamicImage, combines: u32) {
        let way = placed(from, size, self.way());
        if self.held.last().is_some_and(|last| last.way != way) {
            self.put_held();
        }
        if ![AND, OR, XOR].contains(&combines) {
            self.put_held();
            self.put_in(way, picture);
            return;
        }
        let clip = self.state.clip.clone();
        self.held.push(Held {
            way,
            picture,
            combines,
            clip,
        });
        let kinds: Vec<u32> = self.held.iter().map(|its| its.combines).collect();
        let (its, mask, is_light) = match kinds[..] {
            [AND, OR | XOR] => (1, 0, true),
            [OR, AND] => (1, 0, false),
            [XOR, AND, XOR] => (0, 1, true),
            [_] | [XOR, AND] => return,
            _ => return self.put_held(),
        };
        let picture = masked(&self.held[its].picture, &self.held[mask].picture, is_light);
        self.held.clear();
        self.put_in(way, picture);
    }

    /// Draws those that are held, of which nothing more is told.
    fn put_held(&mut self) {
        for its in take(&mut self.held) {
            let mut picture = its.picture.into_rgba8();
            for pixel in picture.pixels_mut() {
                let Rgba([red, green, blue, _]) = *pixel;
                pixel.0 = through([red, green, blue], its.combines == AND);
            }
            let clip = replace(&mut self.state.clip, its.clip);
            self.put_in(its.way, picture.into());
            self.state.clip = clip;
        }
    }

    /// Draws `picture` where the first unit across and down is after `way`.
    fn put_in(&mut self, way: Transform, picture: DynamicImage) {
        if self.letters.fonts.is_none() {
            return;
        }
        let Some(data) = (self.kept)(picture) else {
            return;
        };
        let data: Arc<[u8]> = data.into();
        let its = PositionedElement::Image {
            rect: Rect {
                x: 0.,
                y: 0.,
                width: 1.,
                height: 1.,
            },
            media_id: MediaId::from_bytes(&data),
            data,
            content_type: "image/png".into(),
        };
        self.put(group(way, None, vec![its]));
    }

    fn put(&mut self, element: PositionedElement) {
        self.put_held();
        let clip = &self.state.clip;
        match self.drawn.last_mut() {
            Some((last, elements)) if last.is_same(clip) => elements.push(element),
            _ => {
                self.points += clip.points();
                self.drawn.push((clip.clone(), vec![element]));
            }
        }
    }

    fn say(&mut self, text: Text) {
        // It would be a part of the path.
        if self.path.is_some() {
            return;
        }
        let font = self.state.font.clone();
        let mut signs = Vec::new();
        for (letter, width) in text.letters {
            let part = letter.part_in(&font);
            let glyph = match part {
                Some(_) => None,
                None => self.letters.glyph(&font, letter),
            };
            signs.push((letter, glyph, part, width));
        }
        let Some([ascent, descent]) = self.letters.lines(&font) else {
            return;
        };
        let em = if font.height > 0. {
            font.height / (ascent + descent)
        } else {
            -font.height
        };
        let wide = |glyph: &Option<Glyph>, part: &Option<Part>, width: &Option<f64>| {
            let its = glyph.map(|its| its.wide).or(part.as_ref().map(|its| its.wide));
            width.unwrap_or(its.unwrap_or(0.) * em)
        };
        let width: f64 = signs
            .iter()
            .map(|(_, glyph, part, width)| wide(glyph, part, width))
            .sum();
        if em <= 0. || !em.is_finite() || !width.is_finite() {
            return;
        }

        // Where its line begins, from where it is told to be: at its left end or its right one, or in its middle, and at
        // the top, at the bottom or on the line.
        let align = self.state.align;
        let from = if align & 1 == 1 { self.state.at } else { text.from };
        let x = match align & 6 {
            6 => -width / 2.,
            2 => -width,
            _ => 0.,
        };
        let y = match align & 24 {
            24 => 0.,
            8 => -descent * em,
            _ => ascent * em,
        };
        let mut way = self.way();
        if text.is_upright {
            let [across, down] = self.scale().map(f64::signum);
            way = Transform {
                a: way.a * across,
                b: way.b * down,
                c: way.c * across,
                d: way.d * down,
                ..way
            };
        }
        let Point { x: e, y: f } = self.point(from);
        let way = Transform::rotate_about(-font.turned, 0., 0.).then(Transform { e, f, ..way });

        let clip = self.state.clip.clone();
        let place = text
            .place
            .and_then(between)
            .filter(|its| its.width > 0. && its.height > 0.);
        let color = self.color(with_alpha(self.state.color, 1.));
        let behind = self.color(with_alpha(self.state.behind, 1.));
        if let Some(place) = place {
            if text.options & 2 != 0 {
                let commands = moved(Path::rect(place).commands, self.way());
                self.put(filled(commands, behind));
            }
            if text.options & 4 != 0 {
                self.clip_to(
                    [[place.x, place.y], [place.x + place.width, place.y + place.height]],
                    true,
                );
            }
        }
        let across = |top: f64, height: f64| {
            let its = Rect {
                x,
                y: top,
                width,
                height,
            };
            moved(Path::rect(its).commands, way)
        };
        if self.state.is_opaque && text.options & 2 == 0 {
            self.put(filled(across(y - ascent * em, (ascent + descent) * em), behind));
        }
        self.points += signs.len();

        // As many together as are of one font.
        let mut at = x;
        let mut is_next = false;
        let mut runs: Vec<GlyphRun> = Vec::new();
        let mut parts = Vec::new();
        for (letter, glyph, part, width) in signs {
            let wide = wide(&glyph, &part, &width);
            if let Some(part) = part {
                parts.push(part.drawn([at, y], em, color));
            }
            is_next &= glyph.is_some();
            if let Some(glyph) = glyph {
                if !(is_next && runs.last().is_some_and(|run| run.font_id == glyph.font)) {
                    runs.push(GlyphRun {
                        origin: Point { x: at, y },
                        font_id: glyph.font,
                        font_size: em,
                        glyph_ids: Vec::new(),
                        advances: Vec::new(),
                        text: String::new(),
                        source: None,
                        color,
                        bold: font.is_bold,
                        italic: font.is_italic,
                        field_kind: None,
                        field_source: None,
                        note: None,
                        note_reference_source: None,
                        tab_aligned: None,
                    });
                }
                if let Some(run) = runs.last_mut() {
                    run.glyph_ids.push(glyph.id);
                    run.advances.push(wide);
                    is_next = true;
                    run.text.push(match letter {
                        Letter::Character(its) => its,
                        Letter::Glyph(_) => char::REPLACEMENT_CHARACTER,
                    });
                }
            }
            at += wide;
        }
        let mut signs: Vec<_> = runs.into_iter().map(PositionedElement::Text).collect();
        signs.extend(parts);
        if !signs.is_empty() {
            self.put(group(way, None, signs));
        }
        for (is_drawn, top) in [(font.is_underlined, 0.1), (font.is_struck, -0.3)] {
            if is_drawn {
                self.put(filled(across(y + top * em, 0.06 * em), color));
            }
        }
        self.state.clip = clip;
        if align & 1 == 1 {
            self.state.at[0] += width;
        }
    }
}

/// Where the first unit across and down is that `way` has at `from`, as large as `size`.
fn placed([e, f]: [f64; 2], [a, d]: [f64; 2], way: Transform) -> Transform {
    Transform {
        a,
        b: 0.,
        c: 0.,
        d,
        e,
        f,
    }
    .then(way)
}

fn moved(mut commands: Vec<PathCommand>, way: Transform) -> Vec<PathCommand> {
    for its in &mut commands {
        match its {
            PathCommand::MoveTo(to) | PathCommand::LineTo(to) => *to = way.apply(*to),
            PathCommand::CurveTo { c1, c2, to } => {
                for its in [c1, c2, to] {
                    *its = way.apply(*its);
                }
            }
            PathCommand::Close => {}
        }
    }
    commands
}

fn filled(commands: Vec<PathCommand>, color: Color) -> PositionedElement {
    PositionedElement::Path(PathElement {
        path: Path {
            commands,
            fill_rule: FillRule::NonZero,
        },
        fill: Some(Paint::Solid(color)),
        stroke: None,
    })
}

/// `text` in the 2 bytes of each of its units.
fn units(text: &[u8]) -> Vec<u16> {
    text.as_chunks::<2>()
        .0
        .iter()
        .map(|its| u16::from_le_bytes(*its))
        .collect()
}

/// How light `color` is, from 0 to 1.
fn light(color: [u8; 3]) -> f64 {
    let [red, green, blue] = color.map(f64::from);
    (0.299 * red + 0.587 * green + 0.114 * blue) / 255.
}

fn with_alpha([red, green, blue]: [u8; 3], alpha: f64) -> [u8; 4] {
    [red, green, blue, (alpha * 255.).round() as u8]
}

/// `color` with as much seen through it as there is of white in it (`is_light`), or of black: over that, it is as it was.
fn through(color: [u8; 3], is_light: bool) -> [u8; 4] {
    let none = if is_light { u8::MAX } else { 0 };
    let alpha = color.iter().map(|its| its.abs_diff(none)).max().unwrap_or(0);
    let part = |its: u8| (u32::from(its.abs_diff(none)) * 255 / u32::from(alpha.max(1))) as u8;
    let [red, green, blue] = color.map(|its| none.abs_diff(part(its)));
    [red, green, blue, alpha]
}

/// `picture` where `mask` is dark, if what is light in that is seen through (`is_light`), or where that is light.
fn masked(picture: &DynamicImage, mask: &DynamicImage, is_light: bool) -> DynamicImage {
    let mut picture = picture.to_rgba8();
    let (width, height) = picture.dimensions();
    let mask = if (mask.width(), mask.height()) == (width, height) {
        mask.to_luma8()
    } else {
        mask.resize_exact(width, height, FilterType::Nearest).to_luma8()
    };
    for (pixel, mask) in picture.pixels_mut().zip(mask.pixels()) {
        pixel[3] = if is_light { u8::MAX - mask[0] } else { mask[0] };
    }
    picture.into()
}

/// How a pattern looks from afar, which is of the colors of the text and of what is behind it alone if it `has_none`.
fn pattern([head, bits]: [&[u8]; 2], has_none: bool) -> Option<Brush> {
    let its = Record(head);
    let [width, height] = [its.size(4)?, (its.whole(8)? as i32).unsigned_abs() as usize];
    if !has_none {
        let picture = bitmap(head, bits)?.resize_exact(1, 1, FilterType::Triangle).into_rgb8();
        return Some(Brush::Solid(picture.get_pixel(0, 0).0));
    }
    let row = width.div_ceil(32).checked_mul(4).filter(|its| *its > 0)?;
    let rows = bits.chunks_exact(row).take(height);
    let is_second = |row: &[u8], at: usize| row[at / 8] >> (7 - at % 8) & 1 == 1;
    let of_row = |row: &[u8]| (0..width).filter(|at| is_second(row, *at)).count();
    let many = width.checked_mul(rows.len()).filter(|its| *its > 0)?;
    Some(Brush::Pattern(rows.map(of_row).sum::<usize>() as f64 / many as f64))
}

/// The picture of a bitmap, which is told as in a BMP but for what that begins with.
fn bitmap(head: &[u8], bits: &[u8]) -> Option<DynamicImage> {
    let its = Record(head);
    let [width, height] = [its.whole(4)? as i32, its.whole(8)? as i32].map(|its| u64::from(its.unsigned_abs()));
    if !(1..=MOST_PIXELS).contains(&(width * height)) {
        return None;
    }
    // One in a JPEG or a PNG.
    if matches!(its.whole(16)?, 4 | 5) {
        return image::load_from_memory(bits).ok();
    }
    let from = 14 + head.len() as u32;
    let mut file = b"BM".to_vec();
    file.extend(
        [from + bits.len() as u32, 0, from]
            .into_iter()
            .flat_map(u32::to_le_bytes),
    );
    file.extend(head);
    file.extend(bits);
    image::load_from_memory_with_format(&file, ImageFormat::Bmp).ok()
}

/// What a bitmap with nothing between them has before its pixels, and those.
fn parts_of_bitmap(its: &[u8]) -> Option<(&[u8], &[u8])> {
    let head = Record(its);
    let [size, bits, colors] = [head.size(0)?, usize::from(head.short(14)?), head.size(32)?];
    let colors = if colors == 0 && bits <= 8 { 1 << bits } else { colors };
    // How each color is told in the pixels.
    let masks = if size == 40 && head.whole(16)? == 3 { 12 } else { 0 };
    its.split_at_checked(size.checked_add(masks)?.checked_add(colors.checked_mul(4)?)?)
}

/// The part of `picture` that is `size` large from `from` on, if it is not all of it.
fn part_of(picture: DynamicImage, from: [f64; 2], size: [f64; 2]) -> DynamicImage {
    let whole = [picture.width(), picture.height()].map(f64::from);
    let is_part = |at: usize| from[at] >= 0. && size[at] >= 1. && from[at] + size[at] <= whole[at];
    if size == whole || !(is_part(0) && is_part(1)) {
        return picture;
    }
    let [[x, y], [width, height]] = [from, size].map(|its| its.map(|its| its as u32));
    picture.crop_imm(x, y, width, height)
}

/// `picture` seen through as `opacity` tells, and as each pixel of its bitmap does in its fourth byte, if it `has` that.
fn with_opacity(picture: DynamicImage, has: Option<[&[u8]; 2]>, opacity: u8) -> DynamicImage {
    let mut picture: RgbaImage = picture.into_rgba8();
    let (width, height) = picture.dimensions();
    let has = has.filter(|[head, _]| Record(head).short(14) == Some(32));
    let of_pixel = |x: u32, y: u32| {
        let [head, bits] = has?;
        let is_from_top = (Record(head).whole(8)? as i32) < 0;
        let row = if is_from_top { y } else { height - 1 - y };
        let at = (u64::from(row) * u64::from(width) + u64::from(x)) * 4 + 3;
        bits.get(usize::try_from(at).ok()?).copied()
    };
    for (x, y, pixel) in picture.enumerate_pixels_mut() {
        let its = of_pixel(x, y).unwrap_or(u8::MAX);
        // The colors are told as they are over black.
        for color in &mut pixel.0[..3] {
            *color = (u32::from(*color) * 255 / u32::from(its.max(1))).min(255) as u8;
        }
        pixel[3] = (u32::from(its) * u32::from(opacity) / 255) as u8;
    }
    picture.into()
}

/// How a font of `charset` has its letters.
fn encoding(charset: u8) -> &'static Encoding {
    match charset {
        128 => encoding_rs::SHIFT_JIS,
        129 => encoding_rs::EUC_KR,
        134 => encoding_rs::GBK,
        136 => encoding_rs::BIG5,
        161 => encoding_rs::WINDOWS_1253,
        162 => encoding_rs::WINDOWS_1254,
        177 => encoding_rs::WINDOWS_1255,
        178 => encoding_rs::WINDOWS_1256,
        186 => encoding_rs::WINDOWS_1257,
        204 => encoding_rs::WINDOWS_1251,
        222 => encoding_rs::WINDOWS_874,
        238 => encoding_rs::WINDOWS_1250,
        _ => encoding_rs::WINDOWS_1252,
    }
}

fn decoded(text: &[u8], charset: u8) -> String {
    // A font of symbols has them at places of their own.
    if charset == 2 {
        return text.iter().map(|its| char::from(*its)).collect();
    }
    encoding(charset).decode_without_bom_handling(text).0.into_owned()
}

/// The font of the signs of equations that few letters have.
const OF_EQUATIONS: &str = "MT Extra";
/// What looks as those do, sixteen in a line, from the place 0x20 on. Not the parts that a longer one is made of.
const SIGNS: [&str; 9] = [
    "   ˋˆ˜˙ \u{2323}\u{2322}      ",
    "          ∼≃⊲≪⊳≫",
    "≜≙≐∐ƛ    ∩℧…⋯⋮⋰⋱",
    "∥∵∡∢ ∪△□▭▱↗↙ ↘↖ ",
    "‵↦↕⇕○⊙≻ ℏ   ℓ∓ ∘",
    "≺               ",
    "⇄  ⇌  ⇀↽        ",
    "                ",
    " ℝℤℂℚℕ \u{301A}\u{301B}       ",
];

/// Where a font of symbols has `character`, which may be told by another place that is for those alone.
fn place_of(character: char) -> char {
    match u32::from(character) {
        its @ 0xF020..=0xF0FF => char::from_u32(its - 0xF000).unwrap_or(character),
        _ => character,
    }
}

fn is_of_symbols(font: &str) -> bool {
    font.eq_ignore_ascii_case(OF_EQUATIONS) || Symbols::of(font).is_some()
}

/// How far `font` goes over a line and under it, in its size, if it is one that many Japanese texts are in: what is in its
/// place on a machine without it goes further.
fn known_lines(font: &str) -> Option<[f64; 2]> {
    match font {
        "Meiryo UI" => Some([1.06, 0.21]),
        "Meiryo" | "\u{30E1}\u{30A4}\u{30EA}\u{30AA}" => Some([1.06, 0.44]),
        _ => {
            let is_of_windows = font.strip_prefix("MS ");
            let is_one = is_of_windows.is_some_and(|its| its.ends_with("Gothic") || its.ends_with("Mincho"));
            (is_one || font.starts_with("\u{FF2D}\u{FF33} ")).then_some([0.859, 0.141])
        }
    }
}

/// What `character` is in `font`: itself, or if that is one of symbols, what it draws at that place, as the character that
/// looks most like it and as another.
fn meant(font: &str, character: char) -> Vec<char> {
    let place = place_of(character);
    let is_said = |its: &char| !its.is_whitespace() && !its.is_control() && !office::is_unseen(*its);
    let its: Vec<char> = if font.eq_ignore_ascii_case(OF_EQUATIONS) {
        let at = (u32::from(place) as usize).checked_sub(0x20);
        let its = at.and_then(|at| SIGNS.get(at / 16)?.chars().nth(at % 16));
        its.into_iter().collect()
    } else if let Some(symbols) = Symbols::of(font) {
        let of_symbol = font
            .eq_ignore_ascii_case("Symbol")
            .then(|| symbol_to_unicode("Symbol", place))
            .flatten();
        of_symbol.into_iter().chain(symbols.drawn(place)).collect()
    } else if is_symbol(character) {
        vec![place]
    } else {
        vec![character]
    };
    its.into_iter().filter(is_said).collect()
}

/// The fonts that text is drawn in, those that rpptx draws that of the slides in, or none for what is asked of them to be
/// kept alone.
#[derive(Default)]
pub(super) struct Letters {
    fonts: Option<FontManager>,
    asked: BTreeSet<(Rc<str>, char)>,
    /// The one that is drawn for each character, by its font and how that looks.
    known: HashMap<(Rc<str>, [bool; 2], Letter), Option<Glyph>>,
    /// From where on its fonts are told from the others in the PDF.
    first: u32,
}

#[derive(Clone, Copy)]
struct Glyph {
    font: FontId,
    id: u16,
    /// How far it goes, in the size of the font.
    wide: f64,
}

impl Letters {
    /// Those in `fonts`, of which the first is the one of the number `first` in the PDF.
    pub(super) fn of(fonts: &[(&str, &[u8])], first: u32) -> Option<Self> {
        let mut its = FontManager::new_deterministic().ok()?;
        let files = fonts.iter().map(|(name, font)| FontFile {
            family: (*name).to_owned(),
            data: Arc::from(*font),
        });
        its.load_additional_fonts(&files.collect::<Vec<_>>());
        Some(Self {
            fonts: Some(its),
            first,
            ..Self::default()
        })
    }

    /// The fonts that something was drawn in, for the PDF.
    pub(super) fn used(self) -> Vec<FontData> {
        let used: BTreeSet<FontId> = self.known.values().flatten().map(|its| its.font).collect();
        let its = used.into_iter().filter_map(|id| {
            let its = self.fonts.as_ref()?.font_data(FontId(id.0 - self.first)).ok()?;
            Some(FontData { id, ..its })
        });
        its.collect()
    }

    /// How far a line of `font` goes over the letters and under them, in its size.
    fn lines(&mut self, font: &Font) -> Option<[f64; 2]> {
        let fonts = self.fonts.as_mut()?;
        let its = fonts
            .resolve_font(Some(&*font.name), font.is_bold, font.is_italic)
            .ok()?;
        let its = fonts.metrics(its, 1.).ok()?;
        known_lines(&font.name).or(Some([its.ascent, its.descent]))
    }

    /// What draws `letter` in `font`, if anything does.
    fn glyph(&mut self, font: &Font, letter: Letter) -> Option<Glyph> {
        if self.fonts.is_none() {
            let its = match letter {
                Letter::Character(its) => its,
                Letter::Glyph(_) => ' ',
            };
            self.asked.insert((font.name.clone(), its));
            return None;
        }
        let key = (font.name.clone(), [font.is_bold, font.is_italic], letter);
        if let Some(its) = self.known.get(&key) {
            return *its;
        }
        let its = self.found(font, letter);
        self.known.insert(key, its);
        its
    }

    fn found(&mut self, font: &Font, letter: Letter) -> Option<Glyph> {
        let first = self.first;
        let fonts = self.fonts.as_mut()?;
        let name = Some(&*font.name);
        let own = fonts.resolve_font(name, font.is_bold, font.is_italic).ok()?;
        let shaped = |fonts: &FontManager, id: FontId, character: char| {
            let its = fonts.shape_text(id, character.encode_utf8(&mut [0; 4]), 1.).ok()?;
            Some(Glyph {
                font: FontId(id.0 + first),
                id: *its.glyph_ids.first()?,
                wide: *its.advances.first()?,
            })
        };
        let character = match letter {
            Letter::Character(its) => its,
            // It is another one in any other font. No PDF can be made with one that is not there.
            Letter::Glyph(id) => {
                let its = fonts.font_data(own).ok()?;
                let face = Face::parse(&its.data, its.face_index).ok()?;
                let is_there = id < face.number_of_glyphs() && is_called(&face, &font.name);
                return is_there.then_some(Glyph {
                    font: FontId(own.0 + first),
                    id,
                    wide: 0.,
                });
            }
        };
        if character.is_whitespace() {
            return shaped(fonts, own, ' ');
        }

        for its in meant(&font.name, character) {
            let id = fonts.resolve_font_for_text(name, font.is_bold, font.is_italic, its.encode_utf8(&mut [0; 4]));
            let its = shaped(fonts, id.ok()?, its).filter(|its| its.id != 0);
            if its.is_some() {
                return its;
            }
        }
        // A box, as in a text of the slide. What a font of symbols has there is not known.
        let is_seen = !character.is_control() && !office::is_unseen(character);
        (is_seen && !is_of_symbols(&font.name))
            .then(|| shaped(fonts, own, character))
            .flatten()
    }
}

/// Whether `face` is the one of the family `name`, and not one in place of it.
fn is_called(face: &Face, name: &str) -> bool {
    face.names().into_iter().any(|its| {
        [name_id::FAMILY, name_id::TYPOGRAPHIC_FAMILY].contains(&its.name_id)
            && its.to_string().is_some_and(|its| its.eq_ignore_ascii_case(name))
    })
}
