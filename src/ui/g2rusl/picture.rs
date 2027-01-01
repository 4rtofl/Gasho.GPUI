// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The drawings and the plots of a card. Both are marks (paths, rectangles and words) made of numbers, which go
//! smoothly to where a value sets them ([`Follow`]). They are drawn over the conversation, so that a frame of one is
//! not one of the conversation; a clock's are shown at once, as they already go frame by frame.
//!
//! What is pressed in a drawing is a stop of Tab in the conversation, where it was as that was drawn last. The mouse
//! presses it where it is now, for a clock moves it on.
//!
//! [`Follow`]: gasho_gpui::reply_visual::cards::follow::Follow

use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::Range;
use std::rc::Rc;

use g2rusl::tree::{
    Anchor, Canvas, Color, Form, NodeId, Paint, Part, Plot, PlotPoint, Press, Series, SeriesKind, Shape, Theme, Weight,
};
use g2rusl::{Scalar, Tree};
use gasho_gpui::i18n;
use gasho_gpui::reply_visual::cards::path::{Point as At, Segment, ellipse, read, rounded};
use gasho_gpui::reply_visual::cards::seen::{dashes, laps, within};
use gasho_gpui::reply_visual::cards::ticks::{ACROSS, UP, between, step};
use gpui::{
    Animation, AnyElement, App, BorderStyle, Bounds, ContentMask, CursorStyle, FocusHandle, FontWeight, Hitbox,
    HitboxBehavior, Hsla, LineCap, LineJoin, MouseButton, MouseDownEvent, MouseUpEvent, PathBuilder, PathStyle, Pixels,
    Point, SharedString, StrokeOptions, TextAlign, TextRun, Window, canvas as painted, div, font, point, prelude::*,
    px, quad, relative, size, transparent_black,
};

use super::STILL;
use super::card::Card;
use super::controls;
use super::parts::{Palette, Ui, Way, color, in_window, number};
use crate::ui::anim::{Motion, motion_reduced};
use crate::ui::conversation_pick::TextPicks;
use crate::ui::detail::place;
use crate::ui::focus_ring::focus_visible;
use crate::ui::fonts::sans;

/// The size of the words of a mark and of a plot, and how high a mark is.
const SMALL: f64 = 11.;
const TAG: f64 = 20.;
/// The largest words are drawn, whatever holds them: their glyphs are made at the size they are drawn at.
const LARGEST: f32 = 512.;
/// How far from its frame a drawing goes at most, and how much of what is around the frame a path is drawn in: no more
/// than that is gone through, and what is seen of a larger one is the same.
const FAR: f64 = 1e7;
const AROUND: f64 = 1e4;
/// The widest line.
const WIDE: f32 = 1e5;
/// The most dashes of a line, and of a drawing: a line of more is drawn whole. One of fewer than [`DASHED`], seen or
/// not, is left to gpui.
const DASHES: usize = 2000;
const ALL_DASHES: usize = 10_000;
const DASHED: f64 = 1000.;
/// What is pressed is at least this wide and high on the screen.
const PRESSED: f32 = 24.;

/// What is drawn, in the drawing's own lengths from its top left.
struct Drawing {
    marks: Vec<Mark>,
    /// The numbers of the marks, one after another.
    numbers: Vec<f64>,
    /// What is pressed, and the marks it is.
    presses: Vec<(Press, Range<usize>)>,
}

struct Mark {
    drawn: Drawn,
    /// Its opacity, its width (of a line) or size (of words), and its points.
    numbers: Range<usize>,
}

enum Drawn {
    Rect {
        fill: Option<Hsla>,
        stroke: Option<Hsla>,
    },
    Path {
        steps: Vec<Step>,
        fill: Option<Hsla>,
        stroke: Option<Hsla>,
        /// In widths of the drawing.
        dash: Vec<f64>,
    },
    Words {
        text: SharedString,
        align: Anchor,
        strong: bool,
        color: Hsla,
    },
    Tag {
        text: SharedString,
        on: bool,
    },
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Step {
    Move,
    Line,
    Curve,
    Close,
}

/// Where the shapes of a group are.
#[derive(Clone, Copy)]
struct Frame {
    x: f64,
    y: f64,
    scale: f64,
    angle: f64,
    opacity: f64,
}

const WHOLE: Frame = Frame {
    x: 0.,
    y: 0.,
    scale: 1.,
    angle: 0.,
    opacity: 1.,
};

fn turned((x, y): At, angle: f64) -> At {
    if angle == 0. {
        return (x, y);
    }
    let (sin, cos) = angle.sin_cos();
    (x * cos - y * sin, x * sin + y * cos)
}

impl Frame {
    fn at(&self, (x, y): At) -> At {
        let (x, y) = turned((x * self.scale, y * self.scale), self.angle);
        (self.x + x, self.y + y)
    }
}

/// The middle of the box around `segments`.
fn middle(segments: &[Segment]) -> At {
    let points = segments.iter().flat_map(|segment| match segment {
        Segment::Move(p) | Segment::Line(p) => vec![*p],
        Segment::Curve(a, b, p) => vec![*a, *b, *p],
        Segment::Close => Vec::new(),
    });
    let around = points.fold(None, |around: Option<(At, At)>, (x, y)| {
        let (low, high) = around.unwrap_or(((x, y), (x, y)));
        Some(((low.0.min(x), low.1.min(y)), (high.0.max(x), high.1.max(y))))
    });
    around.map_or((0., 0.), |(low, high)| ((low.0 + high.0) / 2., (low.1 + high.1) / 2.))
}

impl Drawing {
    fn new() -> Self {
        Self {
            marks: Vec::new(),
            numbers: Vec::new(),
            presses: Vec::new(),
        }
    }

    fn mark(&mut self, drawn: Drawn, numbers: impl IntoIterator<Item = f64>) {
        let from = self.numbers.len();
        // Nothing is drawn of a number that is none.
        (self.numbers).extend(numbers.into_iter().map(|n| if n.is_finite() { n } else { 0. }));
        self.marks.push(Mark {
            drawn,
            numbers: from..self.numbers.len(),
        });
    }

    fn path(&mut self, segments: &[Segment], look: &Look, at: impl Fn(At) -> At, scale: f64, opacity: f64) {
        let mut steps = Vec::with_capacity(segments.len());
        let mut numbers = vec![opacity, look.width * scale];
        for segment in segments {
            let mut put = |step: Step, points: &[At]| {
                steps.push(step);
                numbers.extend(points.iter().flat_map(|p| {
                    let (x, y) = at(*p);
                    [x, y]
                }));
            };
            match segment {
                Segment::Move(p) => put(Step::Move, &[*p]),
                Segment::Line(p) => put(Step::Line, &[*p]),
                Segment::Curve(a, b, p) => put(Step::Curve, &[*a, *b, *p]),
                Segment::Close => put(Step::Close, &[]),
            }
        }
        let form = Drawn::Path {
            steps,
            fill: look.fill,
            stroke: look.stroke,
            dash: look.dash.iter().map(|length| length * scale).collect(),
        };
        self.mark(form, numbers);
    }

    #[allow(clippy::too_many_arguments)]
    fn words(&mut self, text: &str, (x, y): At, size: f64, color: Hsla, align: Anchor, strong: bool, opacity: f64) {
        let form = Drawn::Words {
            text: one_line(text),
            align,
            strong,
            color,
        };
        self.mark(form, [opacity, size, x, y]);
    }

    /// The drawing of a `Canvas`.
    fn of_canvas(canvas: &Canvas, theme: Theme) -> Self {
        let mut drawing = Self::new();
        drawing.shapes(&canvas.shapes, &WHOLE, theme);
        drawing
    }

    fn shapes(&mut self, shapes: &[Shape], frame: &Frame, theme: Theme) {
        for shape in shapes {
            let from = self.marks.len();
            // In the order of the presses: a group's before those in it.
            let pressed = shape.press.as_ref().map(|press| {
                self.presses.push((press.clone(), from..from));
                self.presses.len() - 1
            });
            self.shape(shape, frame, theme);
            if let Some(pressed) = pressed {
                self.presses[pressed].1.end = self.marks.len();
            }
        }
    }

    fn shape(&mut self, shape: &Shape, frame: &Frame, theme: Theme) {
        let opacity = frame.opacity * shape.opacity;
        let own = shape.rotate.to_radians();
        let scale = frame.scale.abs();
        let rgb = |of: Color| of.rgb(theme).map(color);
        // Around its own middle, and then as its group is.
        let around = |(mx, my): At| {
            move |(x, y): At| {
                let (x, y) = turned((x - mx, y - my), own);
                frame.at((mx + x, my + y))
            }
        };
        match &shape.form {
            Form::Group { x, y, scale, shapes } => {
                let (x, y) = frame.at((*x, *y));
                let inside = Frame {
                    x,
                    y,
                    scale: frame.scale * scale,
                    angle: frame.angle + own,
                    opacity,
                };
                self.shapes(shapes, &inside, theme);
            }
            Form::Path {
                d,
                points,
                close,
                x,
                y,
                paint,
            } => {
                let mut segments = match d {
                    Some(d) => read(d),
                    None => (points.iter().enumerate())
                        .map(|(i, p)| match i {
                            0 => Segment::Move((p.x, p.y)),
                            _ => Segment::Line((p.x, p.y)),
                        })
                        .collect(),
                };
                if *close && !segments.is_empty() {
                    segments.push(Segment::Close);
                }
                let (mx, my) = middle(&segments);
                // Moved by x and y, and turned around its middle there.
                let at = |(px, py): At| {
                    let (tx, ty) = turned((px - mx, py - my), own);
                    frame.at((mx + x + tx, my + y + ty))
                };
                self.path(&segments, &Look::of(paint, theme), at, scale, opacity);
            }
            Form::Line {
                x1,
                y1,
                x2,
                y2,
                arrow,
                paint,
            } => {
                let at = around(((x1 + x2) / 2., (y1 + y2) / 2.));
                let mut segments = vec![Segment::Move((*x1, *y1)), Segment::Line((*x2, *y2))];
                let look = Look::of(paint, theme);
                self.path(&segments, &look, at, scale, opacity);
                if *arrow {
                    let way = (y2 - y1).atan2(x2 - x1);
                    let long = 4. + 2.2 * paint.width;
                    let end = |by: f64| (x2 - long * (way + by).cos(), y2 - long * (way + by).sin());
                    segments = vec![
                        Segment::Move(end(0.45)),
                        Segment::Line((*x2, *y2)),
                        Segment::Line(end(-0.45)),
                    ];
                    let head = Look {
                        fill: None,
                        dash: Vec::new(),
                        ..look
                    };
                    self.path(&segments, &head, at, scale, opacity);
                }
            }
            Form::Circle { x, y, r, ry, paint } => {
                let outline = ellipse((*x, *y), r.abs(), ry.abs());
                self.path(&outline, &Look::of(paint, theme), around((*x, *y)), scale, opacity);
            }
            Form::Rect {
                x,
                y,
                w,
                h,
                radius,
                paint,
            } => {
                let (w, h) = (w.max(0.), h.max(0.));
                let look = Look::of(paint, theme);
                if own == 0. && frame.angle == 0. && frame.scale >= 0. && look.dash.is_empty() {
                    let (left, top) = frame.at((*x, *y));
                    let numbers = [
                        opacity,
                        look.width * scale,
                        left,
                        top,
                        w * scale,
                        h * scale,
                        radius * scale,
                    ];
                    let form = Drawn::Rect {
                        fill: look.fill,
                        stroke: look.stroke,
                    };
                    self.mark(form, numbers);
                } else {
                    let at = around((x + w / 2., y + h / 2.));
                    self.path(&rounded((*x, *y), w, h, *radius), &look, at, scale, opacity);
                }
            }
            Form::Label {
                x,
                y,
                size,
                align,
                weight,
                fill,
                text,
            } => {
                if let Some(fill) = rgb(*fill) {
                    let strong = *weight == Weight::Strong;
                    self.words(text, frame.at((*x, *y)), size * scale, fill, *align, strong, opacity);
                }
            }
            Form::Tag { x, y, text } => {
                let (x, y) = frame.at((*x, *y));
                let form = Drawn::Tag {
                    text: one_line(text),
                    on: shape.press.as_ref().is_some_and(|press| press.on),
                };
                self.mark(form, [opacity, scale, x, y]);
            }
        }
    }

    /// What its numbers are of: those of a drawing with the same marks go to where they are set.
    fn of(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        for mark in &self.marks {
            std::mem::discriminant(&mark.drawn).hash(&mut hasher);
            if let Drawn::Path { steps, .. } = &mark.drawn {
                steps.hash(&mut hasher);
            }
        }
        hasher.finish()
    }

    /// The box around the marks `range` with their numbers as `shown`: its left, top, right and bottom.
    fn around(&self, range: &Range<usize>, shown: &[f64]) -> Option<[f64; 4]> {
        let marks = self.marks.get(range.clone())?;
        let boxes = marks.iter().filter_map(|mark| {
            let n = shown.get(mark.numbers.clone())?;
            Some(match &mark.drawn {
                Drawn::Rect { .. } => [n[2], n[3], n[2] + n[4], n[3] + n[5]],
                Drawn::Path { .. } => {
                    let half = n[1] / 2.;
                    let (mut low, mut high) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
                    for p in n[2..].as_chunks::<2>().0 {
                        low = (low.0.min(p[0]), low.1.min(p[1]));
                        high = (high.0.max(p[0]), high.1.max(p[1]));
                    }
                    if low.0 > high.0 {
                        return None;
                    }
                    [low.0 - half, low.1 - half, high.0 + half, high.1 + half]
                }
                Drawn::Words { text, align, .. } => {
                    let wide = wide(text) * n[1];
                    let left = match align {
                        Anchor::Start => n[2],
                        Anchor::Center => n[2] - wide / 2.,
                        Anchor::End => n[2] - wide,
                    };
                    [left, n[3] - n[1] * 0.6, left + wide, n[3] + n[1] * 0.6]
                }
                Drawn::Tag { text, .. } => {
                    let half = (tag_width(text) / 2. + 5.) * n[1];
                    [n[2] - half, n[3] - 16. * n[1], n[2] + half, n[3] + 16. * n[1]]
                }
            })
        });
        boxes.reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])])
    }

    fn paint(&self, shown: &[f64], seat: &Seat, colors: &Palette, window: &mut Window, cx: &mut App) {
        let mut dashes_left = ALL_DASHES;
        for mark in &self.marks {
            let Some(n) = shown.get(mark.numbers.clone()) else {
                return;
            };
            let opacity = n[0].clamp(0., 1.) as f32;
            if opacity <= 0. {
                continue;
            }
            let tint = |color: Hsla| color.opacity(opacity);
            match &mark.drawn {
                Drawn::Rect { fill, stroke } => {
                    let width = if stroke.is_some() { seat.long(n[1]) } else { px(0.) };
                    let bounds = Bounds::from_corners(seat.at((n[2], n[3])), seat.at((n[2] + n[4], n[3] + n[5])));
                    let half = width / 2.;
                    window.paint_quad(quad(
                        bounds.dilate(half),
                        seat.long(n[6]) + if n[6] > 0. { half } else { px(0.) },
                        fill.map_or(transparent_black(), tint),
                        width,
                        stroke.map_or(transparent_black(), tint),
                        BorderStyle::Solid,
                    ));
                }
                Drawn::Path {
                    steps,
                    fill,
                    stroke,
                    dash,
                } => {
                    let mut points = n[2..].as_chunks::<2>().0.iter().map(|p| seat.spot((p[0], p[1])));
                    let mut next = || points.next().unwrap_or_default();
                    let whole: Vec<Segment> = (steps.iter())
                        .map(|step| match step {
                            Step::Move => Segment::Move(next()),
                            Step::Line => Segment::Line(next()),
                            Step::Curve => Segment::Curve(next(), next(), next()),
                            Step::Close => Segment::Close,
                        })
                        .collect();
                    let width = seat.long(n[1]).min(px(WIDE));
                    let near = within(&whole, seat.around(AROUND + f64::from(width)));
                    let path = near.as_deref().unwrap_or(&whole);
                    if let Some(fill) = fill
                        && let Some(path) = trace(PathBuilder::fill(), path)
                    {
                        window.paint_path(path, tint(*fill));
                    }
                    if let Some(stroke) = stroke.filter(|_| n[1] > 0.) {
                        let line = PathBuilder::default().with_style(PathStyle::Stroke(StrokeOptions {
                            line_width: width.into(),
                            line_cap: LineCap::Round,
                            line_join: LineJoin::Round,
                            ..StrokeOptions::default()
                        }));
                        let most = DASHES.min(dashes_left);
                        let line = match dashed(&whole, near.is_none(), dash, seat, width, most) {
                            Dashed::Not => trace(line, path),
                            Dashed::Whole(lengths, count) => {
                                dashes_left -= count;
                                trace(line.dash_array(&lengths), path)
                            }
                            Dashed::Seen(dashes, count) => {
                                dashes_left -= count;
                                trace(line, &dashes)
                            }
                        };
                        if let Some(path) = line {
                            window.paint_path(path, tint(stroke));
                        }
                    }
                }
                Drawn::Words {
                    text,
                    align,
                    strong,
                    color,
                } => {
                    let weight = if *strong { FontWeight::BOLD } else { FontWeight::NORMAL };
                    write(
                        text,
                        seat.at((n[2], n[3])),
                        seat.words(n[1]),
                        weight,
                        tint(*color),
                        *align,
                        window,
                        cx,
                    );
                }
                Drawn::Tag { text, on } => {
                    let at = seat.at((n[2], n[3]));
                    let half = (tag_width(text) / 2. * n[1], TAG / 2. * n[1]);
                    let (ground, ink) = if *on {
                        (colors.ink, colors.ground)
                    } else {
                        (colors.ground, colors.ink)
                    };
                    window.paint_quad(quad(
                        Bounds::from_corners(
                            seat.at((n[2] - half.0, n[3] - half.1)),
                            seat.at((n[2] + half.0, n[3] + half.1)),
                        ),
                        seat.long(6. * n[1]),
                        tint(ground),
                        px(1.),
                        tint(colors.soft),
                        BorderStyle::Solid,
                    ));
                    let size = seat.words(SMALL * n[1]);
                    write(
                        text,
                        at,
                        size,
                        FontWeight::MEDIUM,
                        tint(ink),
                        Anchor::Center,
                        window,
                        cx,
                    );
                }
            }
        }
    }
}

/// `segments`, on the screen, as `path` draws them.
fn trace(mut path: PathBuilder, segments: &[Segment]) -> Option<gpui::Path> {
    #[cfg(all(test, target_os = "linux"))]
    TRACED.with_borrow_mut(|traced| traced.push(segments.len()));
    let at = |(x, y): At| point(px(x as f32), px(y as f32));
    for segment in segments {
        match *segment {
            Segment::Move(to) => path.move_to(at(to)),
            Segment::Line(to) => path.line_to(at(to)),
            Segment::Curve(a, b, to) => path.cubic_bezier_to(at(to), at(a), at(b)),
            Segment::Close => path.close(),
        }
    }
    path.build().ok()
}

/// How a line is dashed, and how many dashes that is.
enum Dashed {
    Not,
    /// By gpui, with these lengths.
    Whole(Vec<Pixels>, usize),
    /// These are its dashes that are seen.
    Seen(Vec<Segment>, usize),
}

/// How the line `segments`, `width` wide on the screen, is dashed by `lengths`, with no more than `most`. `near`: all of
/// it is near its frame.
fn dashed(segments: &[Segment], near: bool, lengths: &[f64], seat: &Seat, width: Pixels, most: usize) -> Dashed {
    let lengths: Vec<f64> = lengths.iter().map(|length| length * f64::from(seat.scale)).collect();
    if !lengths.iter().any(|length| *length > 0.) {
        return Dashed::Not;
    }
    let all = laps(segments, &lengths);
    if near && all <= DASHED.min(most as f64) {
        let lengths = lengths.iter().map(|length| px(*length as f32)).collect();
        return Dashed::Whole(lengths, all as usize);
    }
    match dashes(segments, &lengths, seat.around(f64::from(width) + 1.), most) {
        Some((dashes, count)) => Dashed::Seen(dashes, count),
        None => Dashed::Not,
    }
}

/// How a shape is painted.
struct Look {
    fill: Option<Hsla>,
    stroke: Option<Hsla>,
    width: f64,
    dash: Vec<f64>,
}

impl Look {
    fn of(paint: &Paint, theme: Theme) -> Self {
        Self {
            fill: paint.fill.rgb(theme).map(color),
            stroke: paint.stroke.rgb(theme).map(color),
            width: paint.width,
            dash: paint.dash.clone(),
        }
    }

    fn line(stroke: Hsla, width: f64) -> Self {
        Self {
            fill: None,
            stroke: Some(stroke),
            width,
            dash: Vec::new(),
        }
    }

    fn filled(fill: Hsla) -> Self {
        Self {
            fill: Some(fill),
            stroke: None,
            width: 0.,
            dash: Vec::new(),
        }
    }
}

/// How wide `text` is about, to its size.
pub(super) fn wide(text: &str) -> f64 {
    text.chars().map(|c| if c as u32 > 255 { 1. } else { 0.6 }).sum()
}

fn tag_width(text: &str) -> f64 {
    wide(text) * SMALL + 14.
}

/// `text` on one line: gpui shapes no other.
pub(super) fn one_line(text: &str) -> SharedString {
    text.split(['\n', '\r']).collect::<Vec<_>>().join(" ").into()
}

/// Where a drawing is on the screen.
pub(super) struct Seat {
    origin: Point<Pixels>,
    scale: f32,
    frame: Bounds<Pixels>,
}

impl Seat {
    /// As large as goes in `bounds`, in its middle.
    pub(super) fn within(bounds: Bounds<Pixels>, (w, h): At) -> Self {
        let scale = (f32::from(bounds.size.width) / w.max(1.) as f32)
            .min(f32::from(bounds.size.height) / h.max(1.) as f32)
            .max(0.);
        let half = point(px(w as f32 * scale / 2.), px(h as f32 * scale / 2.));
        Self {
            origin: bounds.center() - half,
            scale,
            frame: bounds,
        }
    }

    pub(super) fn at(&self, (x, y): At) -> Point<Pixels> {
        self.origin + point(self.long(x), self.long(y))
    }

    fn long(&self, length: f64) -> Pixels {
        px((length * f64::from(self.scale)).clamp(-FAR, FAR) as f32)
    }

    /// As [`Self::at`], for what is cut before it is drawn: however far it is, but for what is no place.
    fn spot(&self, (x, y): At) -> At {
        const PLACE: f64 = 1e12;
        let on = |origin: Pixels, by: f64| f64::from(origin) + (by * f64::from(self.scale)).clamp(-PLACE, PLACE);
        (on(self.origin.x, x), on(self.origin.y, y))
    }

    /// The frame and `by` around it: its left, top, right and bottom.
    fn around(&self, by: f64) -> [f64; 4] {
        let [left, top] = [self.frame.left(), self.frame.top()].map(|edge| f64::from(edge) - by);
        let [right, bottom] = [self.frame.right(), self.frame.bottom()].map(|edge| f64::from(edge) + by);
        [left, top, right, bottom]
    }

    /// The size of words of `size`: no larger than the frame they are cut at is high.
    fn words(&self, size: f64) -> Pixels {
        self.long(size).min(self.frame.size.height)
    }

    /// The box `[left, top, right, bottom]`, no smaller than is pressed.
    pub(super) fn bounds(&self, [left, top, right, bottom]: [f64; 4]) -> Bounds<Pixels> {
        let bounds = Bounds::from_corners(self.at((left, top)), self.at((right, bottom)));
        let more = |long: Pixels| ((px(PRESSED) - long) / 2.).max(px(0.));
        let more = point(more(bounds.size.width), more(bounds.size.height));
        Bounds::from_corners(bounds.origin - more, bounds.bottom_right() + more)
    }
}

/// Writes `text` on one line, `at` its middle from top to bottom and its `align` side.
#[allow(clippy::too_many_arguments)]
pub(super) fn write(
    text: &SharedString,
    at: Point<Pixels>,
    size: Pixels,
    weight: FontWeight,
    color: Hsla,
    align: Anchor,
    window: &mut Window,
    cx: &mut App,
) {
    if text.is_empty() || size < px(1.) {
        return;
    }
    let size = size.min(px(LARGEST));
    #[cfg(all(test, target_os = "linux"))]
    WRITTEN.with_borrow_mut(|written| written.push(size));
    let mut family = font(sans());
    family.weight = weight;
    let run = TextRun {
        len: text.len(),
        font: family,
        color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let line = window.text_system().shape_line(text.clone(), size, &[run], None);
    let left = match align {
        Anchor::Start => px(0.),
        Anchor::Center => line.width() / 2.,
        Anchor::End => line.width(),
    };
    let high = size * 1.2;
    let origin = point(at.x - left, at.y - high / 2.);
    // A glyph that is not drawn is one the system's fonts lack.
    line.paint(origin, high, TextAlign::Left, None, window, cx).ok();
}

#[cfg(all(test, target_os = "linux"))]
thread_local! {
    static WRITTEN: std::cell::RefCell<Vec<Pixels>> = const { std::cell::RefCell::new(Vec::new()) };
    static TRACED: std::cell::RefCell<Vec<usize>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// How many segments each path traced since it was last asked had, before gpui dashed it.
#[cfg(all(test, target_os = "linux"))]
pub(super) fn traced() -> Vec<usize> {
    TRACED.take()
}

/// The sizes of the words written since it was last asked.
#[cfg(all(test, target_os = "linux"))]
pub(super) fn written() -> Vec<Pixels> {
    WRITTEN.take()
}

/// How wide a plot is drawn.
const PLOT: f64 = 400.;

fn scalar(value: &Scalar) -> String {
    match value {
        Scalar::None => "—".to_owned(),
        Scalar::Flag(true) => i18n::text("g2rusl-yes").into_owned(),
        Scalar::Flag(false) => i18n::text("g2rusl-no").into_owned(),
        Scalar::Number(n) => number(*n),
        Scalar::Text(text) => text.to_string(),
    }
}

/// The numbers a plot goes from and to at its left, and the step between those written.
fn range(plot: &Plot) -> (f64, f64, f64) {
    let ys = || plot.series.iter().flat_map(|s| &s.points).filter_map(|p| p.y);
    let low = ys().fold(plot.min.unwrap_or(0.), f64::min);
    let top = ys().fold(plot.max.unwrap_or(f64::MIN), f64::max).max(low);
    let up = plot.max.unwrap_or(top) - low;
    let step = step((if up > 0. { up } else { 1. }) / 3.3, UP);
    let high = plot.max.unwrap_or_else(|| (top / step).ceil() * step);
    (low, if high > low { high } else { low + step }, step)
}

/// Where the points of a plot are across it.
enum Across {
    /// By their numbers, from the first to the last.
    Numbers(f64, f64),
    /// Side by side, by their names.
    Names(Vec<String>),
}

const LEFT: f64 = 30.;

impl Across {
    fn of(plot: &Plot) -> Self {
        let points = || plot.series.iter().flat_map(|s| &s.points);
        let numbers = || {
            points().map(|p| match p.x {
                Scalar::Number(n) => Some(n),
                _ => None,
            })
        };
        let bars = plot.series.iter().any(|s| s.kind == SeriesKind::Bar);
        if !bars && numbers().all(|n| n.is_some()) && points().next().is_some() {
            let first = numbers().flatten().fold(f64::MAX, f64::min);
            return Self::Numbers(first, numbers().flatten().fold(f64::MIN, f64::max));
        }
        let mut names = Vec::new();
        for name in points().map(|p| scalar(&p.x)) {
            if !names.contains(&name) {
                names.push(name);
            }
        }
        Self::Names(names)
    }

    /// The room of each name.
    fn each(&self) -> f64 {
        match self {
            Self::Numbers(..) => 0.,
            Self::Names(names) => (PLOT - LEFT - 6.) / names.len().max(1) as f64,
        }
    }

    fn at(&self, x: &Scalar) -> f64 {
        match (self, x) {
            (Self::Numbers(first, last), Scalar::Number(n)) => {
                let long = if last > first { last - first } else { 1. };
                LEFT + 4. + (PLOT - LEFT - 12.) * (n - first) / long
            }
            (Self::Numbers(..), _) => LEFT + 4.,
            (Self::Names(names), x) => {
                let name = scalar(x);
                let at = names.iter().position(|other| *other == name).unwrap_or(0);
                LEFT + self.each() * (at as f64 + 0.5)
            }
        }
    }

    /// The names and numbers written under the plot, no more than there is room for.
    fn written(&self) -> Vec<(f64, String)> {
        match self {
            Self::Numbers(first, last) => {
                let long = if last > first { last - first } else { 1. };
                (between(*first, *last, step(long / 6., ACROSS)).into_iter())
                    .map(|n| (self.at(&Scalar::Number(n)), number(n)))
                    .collect()
            }
            Self::Names(names) => (names.iter().enumerate())
                .step_by(names.len().div_ceil(9).max(1))
                .map(|(i, name)| (LEFT + self.each() * (i as f64 + 0.5), name.clone()))
                .collect(),
        }
    }
}

/// The color of the series `at` of a plot.
fn series_color(series: &Series, at: usize, theme: Theme) -> Hsla {
    let own = series.color.rgb(theme);
    color(
        own.or_else(|| Color::Series(at as u8 % 6).rgb(theme))
            .unwrap_or_default(),
    )
}

impl Drawing {
    /// The lines and the numbers around a plot, and its series: these go smoothly whatever numbers are written.
    fn of_plot(plot: &Plot, colors: &Palette) -> [Self; 2] {
        let (low, high, step) = range(plot);
        let bottom = plot.height - 22.;
        // What the numbers are of is over them.
        let top = if plot.unit.is_some() { 30. } else { 12. };
        let up = |y: f64| bottom - (y - low) / (high - low) * (bottom - top);
        let across = Across::of(plot);
        let mut around = Self::new();
        let whole = |p: At| p;
        for y in between(low, high, step) {
            let at = up(y);
            let line = [Segment::Move((LEFT, at)), Segment::Line((PLOT, at))];
            around.path(&line, &Look::line(colors.faint, 1.), whole, 1., 1.);
            around.words(&number(y), (LEFT - 6., at), SMALL, colors.soft, Anchor::End, false, 1.);
        }
        if let Some(unit) = &plot.unit {
            around.words(unit, (4., 9.), SMALL, colors.soft, Anchor::Start, false, 1.);
        }
        for (x, text) in across.written() {
            let at = (x, plot.height - 11.);
            around.words(&text, at, SMALL, colors.soft, Anchor::Center, false, 1.);
        }

        let mut lines = Self::new();
        let bars = plot.series.iter().filter(|s| s.kind == SeriesKind::Bar).count();
        let mut bar = 0;
        for (i, series) in plot.series.iter().enumerate() {
            let tint = series_color(series, i, colors.theme);
            if series.kind == SeriesKind::Bar {
                let wide = (across.each() * 0.62 / bars as f64).min(34.);
                let off = bar as f64 - (bars as f64 - 1.) / 2.;
                bar += 1;
                for point in &series.points {
                    let Some(y) = point.y else { continue };
                    let (a, b) = (up(y), up(low.max(0.).min(high)));
                    let left = across.at(&point.x) + off * wide - wide / 2. + 1.;
                    let form = Drawn::Rect {
                        fill: Some(tint),
                        stroke: None,
                    };
                    let numbers = [1., 0., left, a.min(b), (wide - 2.).max(1.), (a - b).abs(), 3.];
                    lines.mark(form, numbers);
                }
                continue;
            }
            // A point with no value leaves a gap.
            for run in series.points.split(|p| p.y.is_none()) {
                let at = |p: &PlotPoint| (across.at(&p.x), up(p.y.unwrap_or(low)));
                let (Some(first), Some(last)) = (run.first(), run.last()) else {
                    continue;
                };
                let mut line: Vec<Segment> = run.iter().map(|p| Segment::Line(at(p))).collect();
                line[0] = Segment::Move(at(first));
                if series.kind == SeriesKind::Area {
                    let mut area = line.clone();
                    area.push(Segment::Line((at(last).0, bottom)));
                    area.push(Segment::Line((at(first).0, bottom)));
                    area.push(Segment::Close);
                    lines.path(&area, &Look::filled(tint), whole, 1., 0.2);
                }
                let look = Look {
                    dash: if series.dash { vec![5., 5.] } else { Vec::new() },
                    ..Look::line(tint, 2.5)
                };
                lines.path(&line, &look, whole, 1., 1.);
                if series.points.len() <= 12 {
                    for point in run {
                        lines.path(&ellipse(at(point), 3.5, 3.5), &Look::filled(tint), whole, 1., 1.);
                    }
                }
            }
        }
        [around, lines]
    }
}

/// The drawings of the part `id` of `tree`, and how large they are.
fn drawings(tree: &Tree, id: NodeId, colors: &Palette) -> Option<(Vec<Drawing>, At)> {
    match &tree.node(id)?.part {
        Part::Canvas(canvas) => {
            let size = (canvas.width, canvas.height);
            Some((vec![Drawing::of_canvas(canvas, colors.theme)], size))
        }
        Part::Plot(plot) => Some((Drawing::of_plot(plot, colors).into(), (PLOT, plot.height))),
        _ => None,
    }
}

/// A frame of a drawing, ready to be painted.
struct Ready {
    drawings: Vec<(Drawing, Vec<f64>)>,
    seat: Seat,
    /// Its frame.
    bounds: Bounds<Pixels>,
    /// What is pressed, over what is under it.
    presses: Vec<(Press, Hitbox)>,
}

fn ready(
    card: &Card,
    id: NodeId,
    colors: &Palette,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> Option<Ready> {
    let (drawings, size) = drawings(&card.tree(), id, colors)?;
    let seat = Seat::within(bounds, size);
    let still = card.is_running() || motion_reduced(cx) || !window.is_window_active();
    let now = cx.background_executor().now();
    let mut chases = card.chases.borrow_mut();
    let mut moving = false;
    let drawings: Vec<(Drawing, Vec<f64>)> = (drawings.into_iter().enumerate())
        .map(|(i, drawing)| {
            let chase = chases.entry((id, i)).or_default();
            if still {
                chase.follow.jump(drawing.of(), &drawing.numbers);
                chase.last = None;
            } else {
                let seconds = (chase.last).map_or(0., |last| now.saturating_duration_since(last).as_secs_f64());
                let on_its_way = chase.follow.go(drawing.of(), &drawing.numbers, seconds.min(0.1));
                chase.last = on_its_way.then_some(now);
                moving |= on_its_way;
            }
            (drawing, chase.follow.shown().to_vec())
        })
        .collect();
    if moving {
        window.request_animation_frame();
    }
    let presses = (drawings.iter())
        .filter(|_| !card.is_sent())
        .flat_map(|(drawing, shown)| {
            (drawing.presses.iter()).filter_map(|(press, marks)| Some((press.clone(), drawing.around(marks, shown)?)))
        })
        .map(|(press, around)| {
            // No further than the drawing is.
            let hitbox = window.insert_hitbox(seat.bounds(around).intersect(&bounds), HitboxBehavior::Normal);
            (press, hitbox)
        })
        .collect();
    Some(Ready {
        drawings,
        seat,
        bounds,
        presses,
    })
}

/// The one of `presses` the mouse is over: where there are several, the one whose middle is nearest.
fn under_mouse(presses: &[(Press, Hitbox)], at: Point<Pixels>, window: &Window) -> Option<usize> {
    let far = |hitbox: &Hitbox| (hitbox.bounds.center() - at).magnitude();
    (presses.iter().enumerate())
        .filter(|(_, (_, hitbox))| hitbox.is_hovered(window))
        .min_by(|(_, (_, a)), (_, (_, b))| far(a).total_cmp(&far(b)))
        .map(|(i, _)| i)
}

/// Paints the drawing `name` of `card`.
#[allow(clippy::too_many_arguments)]
fn paint(
    card: &Rc<Card>,
    name: &SharedString,
    ready: Ready,
    colors: &Palette,
    stops: &[FocusHandle],
    picks: &TextPicks,
    window: &mut Window,
    cx: &mut App,
) {
    let last = ready.drawings.len() - 1;
    for (i, (drawing, shown)) in ready.drawings.iter().enumerate() {
        // Cut at the frame, but for the numbers around a plot, under its series: one cut would read as another.
        let mask = (i == last).then_some(ContentMask { bounds: ready.bounds });
        window.with_content_mask(mask, |window| {
            drawing.paint(shown, &ready.seat, colors, window, cx);
        });
    }
    for (i, (_, hitbox)) in ready.presses.iter().enumerate() {
        window.set_cursor_style(CursorStyle::PointingHand, hitbox);
        if stops.get(i).is_some_and(|focus| focus_visible(focus, window, cx)) {
            window.paint_quad(quad(
                hitbox.bounds.dilate(px(2.)),
                px(8.),
                transparent_black(),
                px(2.),
                colors.accent,
                BorderStyle::Solid,
            ));
        }
    }
    if ready.presses.is_empty() {
        return;
    }
    let presses = Rc::new(ready.presses);
    let (down, pressed, picks, own) = (presses.clone(), card.clone(), picks.clone(), name.clone());
    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, _| {
        if event.button != MouseButton::Left {
            return;
        }
        // Each drawing of the card hears of it: all let go of what was pressed before, and then the one under the mouse
        // says what is now.
        if !phase.bubble() {
            pressed.pressing.replace(None);
        } else if let Some(at) = under_mouse(&down, event.position, window) {
            picks.hold(in_window(event.position, window));
            pressed.pressing.replace(Some((own.clone(), down[at].0.clone())));
        }
    });
    let (card, own) = (card.clone(), name.clone());
    window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
        if !phase.bubble() || event.button != MouseButton::Left {
            return;
        }
        // What went down on another drawing is that one's to take.
        let began = card.pressing.borrow_mut().take_if(|(drawing, _)| *drawing == own);
        let (Some((_, began)), Some(at)) = (began, under_mouse(&presses, event.position, window)) else {
            return;
        };
        let press = &presses[at].0;
        // `on` may have changed between the two.
        if began.name == press.name && began.value == press.value {
            card.change(cx, |state| state.press(&press.name, press.value.clone()));
        }
    });
}

/// The drawings of the part `id`, over the conversation in the room this takes.
fn seat(ui: &Ui, id: NodeId, stops: Vec<FocusHandle>) -> AnyElement {
    let (card, colors, sent) = (ui.card.clone(), ui.colors, ui.sent);
    let (stops, picks): (Rc<[FocusHandle]>, _) = (stops.into(), ui.md.picks.clone());
    // A plot goes as the card does. What an agent draws is drawn from left to right for every reader.
    let way = match ui.tree.node(id).map(|node| &node.part) {
        Some(Part::Plot(_)) => ui.way,
        _ => Way::FromLeft,
    };
    let name = SharedString::from(format!("{}-g2-drawing-{id}", ui.key));
    let drawing = Motion::new(name.clone(), Animation::new(STILL), move |_| {
        let (ready_card, card, stops, picks) = (card.clone(), card.clone(), stops.clone(), picks.clone());
        let name = name.clone();
        let drawn = painted(
            move |bounds, window, cx| ready(&ready_card, id, &colors, bounds, window, cx),
            move |_, ready, window, cx| {
                if let Some(ready) = ready {
                    paint(&card, &name, ready, &colors, &stops, &picks, window, cx);
                }
            },
        )
        .size_full();
        way.drawn(
            div()
                .size_full()
                .when(sent, |drawing| drawing.opacity(0.5))
                .child(drawn),
        )
    })
    .reduced_to(1.);
    div()
        .absolute()
        .inset_0()
        .child(place(drawing, ui.md.layer))
        .into_any_element()
}

pub(super) fn canvas(ui: &Ui, id: NodeId, canvas: &Canvas) -> AnyElement {
    let drawing = Drawing::of_canvas(canvas, ui.colors.theme);
    let (w, h) = (canvas.width.max(1.), canvas.height.max(1.));
    let scale = (ui.room.get() / w as f32).max(0.01);
    let seat_at = Seat {
        origin: Point::default(),
        scale,
        frame: Bounds::new(Point::default(), size(px(w as f32 * scale), px(h as f32 * scale))),
    };
    let mut stops = Vec::new();
    let presses: Vec<AnyElement> = (drawing.presses.iter().enumerate())
        .filter_map(|(i, (press, marks))| {
            let bounds = seat_at.bounds(drawing.around(marks, &drawing.numbers)?);
            let (control, focus) = controls::press(ui, press, i);
            stops.push(focus);
            // No further than the drawing is.
            let (left, top) = (bounds.left().max(px(0.)), bounds.top().max(px(0.)));
            let right = bounds.right().min(px(w as f32 * scale));
            let bottom = bounds.bottom().min(px(h as f32 * scale));
            Some(
                control
                    .absolute()
                    .left(left)
                    .top(top)
                    .w((right - left).max(px(1.)))
                    .h((bottom - top).max(px(1.)))
                    .into_any_element(),
            )
        })
        .collect();
    div()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            // Its parts that are pressed are where it is drawn.
            Way::FromLeft.drawn(
                div()
                    .relative()
                    .w_full()
                    .h(px(h as f32 * scale))
                    .child(seat(ui, id, stops))
                    .children(presses),
            ),
        )
        .children(controls::omitted(ui, canvas.omitted))
        .into_any_element()
}

pub(super) fn plot(ui: &Ui, id: NodeId, plot: &Plot) -> AnyElement {
    if let Some(series) = plot.series.iter().find(|s| s.kind == SeriesKind::Row) {
        return lying(ui, plot, series);
    }
    let colors = ui.colors;
    let legend = plot.series.iter().filter(|s| s.label.is_some()).count() > 1;
    let legend = legend.then(|| {
        let entries = plot.series.iter().enumerate().filter_map(|(i, series)| {
            let label = SharedString::from(series.label.as_ref()?.to_string());
            Some(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        div()
                            .flex_none()
                            .size(px(8.))
                            .rounded_full()
                            .bg(series_color(series, i, colors.theme)),
                    )
                    .child(label),
            )
        });
        div()
            .flex()
            .flex_wrap()
            .gap_x(px(14.))
            .gap_y(px(4.))
            .text_size(px(12.))
            .text_color(colors.soft)
            .children(entries)
    });
    let high = ui.room.get() * (plot.height / PLOT) as f32;
    div()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(div().relative().w_full().h(px(high)).child(seat(ui, id, Vec::new())))
        .children(legend)
        .children(controls::omitted(ui, plot.omitted))
        .into_any_element()
}

/// Bars that lie down: each with its name before it and its number after it.
fn lying(ui: &Ui, plot: &Plot, series: &Series) -> AnyElement {
    let (low, high, _) = range(plot);
    let tint = series_color(series, 0, ui.colors.theme);
    let rows = series.points.iter().map(|point| {
        let part = point.y.map_or(0., |y| ((y - low) / (high - low)).clamp(0., 1.)) as f32;
        let value = point.y.map_or_else(|| "—".to_owned(), number);
        div()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(10.))
            .text_size(px(12.))
            .child(
                div()
                    .w(relative(0.3))
                    .flex_none()
                    .text_color(ui.colors.soft)
                    .child(SharedString::from(scalar(&point.x))),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h(px(10.))
                    .child(div().h_full().w(relative(part)).min_w(px(1.)).rounded(px(3.)).bg(tint)),
            )
            .child(
                div()
                    .flex_none()
                    .font_weight(FontWeight::BOLD)
                    .child(SharedString::from(value)),
            )
    });
    let rows: Vec<_> = rows.collect();
    div()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(8.))
        .children(rows)
        .children(controls::omitted(ui, plot.omitted))
        .into_any_element()
}
