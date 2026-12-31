// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What of a path can be seen. A drawing may be of any size, and gpui goes through all of a path, however little of it
//! is in its frame: a curve is cut into more pieces the larger it is, and a line into dashes from its one end to the
//! other.

use super::path::{Point, Segment};

/// Left, top, right and bottom.
pub type Room = [f64; 4];

/// How often a curve is halved at most: one of 1e12 is then in pieces that are straight to the eye.
const HALVES: u8 = 24;
/// How far a curve is from a line that is drawn for it.
const FLAT: f64 = 0.1;
/// Shorter than this, nothing is left of a line.
const NOTHING: f64 = 1e-6;

/// `segments` with what is out of `room` brought to its edge, where it goes along; what is in it stays as it was. None
/// where all of it is in there.
pub fn within(segments: &[Segment], room: Room) -> Option<Vec<Segment>> {
    let all = segments.iter().all(|segment| match segment {
        Segment::Move(p) | Segment::Line(p) => is_in(*p, room),
        Segment::Curve(a, b, p) => [a, b, p].into_iter().all(|p| is_in(*p, room)),
        Segment::Close => true,
    });
    if all {
        return None;
    }
    let mut out = Vec::with_capacity(segments.len());
    let (mut at, mut start) = ((0., 0.), (0., 0.));
    for segment in segments {
        match *segment {
            Segment::Move(p) => {
                out.push(Segment::Move(held(p, room)));
                (at, start) = (p, p);
            }
            Segment::Line(p) => {
                along(at, p, room, &mut out);
                at = p;
            }
            Segment::Curve(a, b, p) => {
                pieces([at, a, b, p], HALVES, &mut |piece, halves| {
                    let [from, a, b, to] = piece;
                    if piece.iter().all(|p| is_in(*p, room)) {
                        out.push(Segment::Curve(a, b, to));
                    } else if halves == 0 || is_beside(&piece, room) {
                        along(from, to, room, &mut out);
                    } else {
                        return false;
                    }
                    true
                });
                at = p;
            }
            Segment::Close => {
                along(at, start, room, &mut out);
                out.push(Segment::Close);
                at = start;
            }
        }
    }
    Some(out)
}

/// How many dashes of `lengths` all of `segments` takes, or more.
pub fn laps(segments: &[Segment], lengths: &[f64]) -> f64 {
    let (mut at, mut start, mut long) = ((0., 0.), (0., 0.), 0.);
    for segment in segments {
        let mut to = |p: Point| {
            long += far(at, p);
            at = p;
        };
        match *segment {
            Segment::Move(p) => (at, start) = (p, p),
            Segment::Line(p) => to(p),
            Segment::Curve(a, b, p) => [a, b, p].into_iter().for_each(to),
            Segment::Close => to(start),
        }
    }
    long / lengths.iter().sum::<f64>() * lengths.len() as f64 / 2.
}

/// The dashes of `segments` that are in `seen`, each a path of its own, and how many: `lengths` are of a dash and of the
/// gap after it, in turn, from the start of each path. None where there are more than `most`, or `lengths` are none.
pub fn dashes(segments: &[Segment], lengths: &[f64], seen: Room, most: usize) -> Option<(Vec<Segment>, usize)> {
    let twice = if lengths.len().is_multiple_of(2) { 1 } else { 2 };
    let lengths = lengths.repeat(twice);
    let lap: f64 = lengths.iter().sum();
    if !(lap.is_finite() && lap > 0.) {
        return None;
    }
    let mut dashes = Dashes {
        lengths,
        lap,
        seen,
        most,
        gone: 0.,
        drawing: false,
        count: 0,
        out: Vec::new(),
    };
    let (mut at, mut start) = ((0., 0.), (0., 0.));
    for segment in segments {
        match *segment {
            Segment::Move(p) => {
                (at, start) = (p, p);
                dashes.gone = 0.;
                dashes.drawing = false;
            }
            Segment::Line(p) => {
                dashes.line(at, p);
                at = p;
            }
            Segment::Curve(a, b, p) => {
                pieces([at, a, b, p], HALVES, &mut |piece, halves| {
                    let done = halves == 0 || is_beside(&piece, seen) || is_flat(&piece);
                    if done {
                        dashes.line(piece[0], piece[3]);
                    }
                    done
                });
                at = p;
            }
            Segment::Close => {
                dashes.line(at, start);
                at = start;
            }
        }
        if dashes.count > most {
            return None;
        }
    }
    Some((dashes.out, dashes.count))
}

struct Dashes {
    lengths: Vec<f64>,
    /// All of them.
    lap: f64,
    seen: Room,
    most: usize,
    /// How far along its lap the path is.
    gone: f64,
    /// Whether it is there in the middle of a dash that was drawn up to it.
    drawing: bool,
    count: usize,
    out: Vec<Segment>,
}

impl Dashes {
    fn line(&mut self, from: Point, to: Point) {
        let all = far(from, to);
        if all == 0. {
            return;
        }
        // From or to what is no place.
        if !all.is_finite() {
            self.drawing = false;
            return;
        }
        let gone = self.gone;
        self.gone = (gone + all) % self.lap;
        let goes_on = std::mem::take(&mut self.drawing);
        let Some((first, last)) = crossing(from, to, self.seen) else {
            return;
        };
        let start = between(from, to, first);
        let long = (last - first) * all;
        let way = ((to.0 - from.0) / all, (to.1 - from.1) / all);
        let on = |by: f64| (start.0 + way.0 * by, start.1 + way.1 * by);
        let (mut at, mut left) = self.phase((gone + first * all) % self.lap);
        let mut drawing = goes_on && first == 0. && at.is_multiple_of(2);
        let mut run = 0.;
        while run + NOTHING < long && self.count <= self.most {
            let end = (run + left).min(long);
            if at.is_multiple_of(2) {
                if !drawing {
                    self.count += 1;
                    self.out.push(Segment::Move(on(run)));
                }
                let whole = end == long && last == 1.;
                self.out.push(Segment::Line(if whole { to } else { on(end) }));
            }
            drawing = at.is_multiple_of(2) && end < run + left;
            left -= end - run;
            run = end;
            if !drawing {
                at = (at + 1) % self.lengths.len();
                left = self.lengths[at];
            }
        }
        self.drawing = drawing && last == 1.;
    }

    /// Which of the lengths `along` a lap is in, and what is left of that.
    fn phase(&self, along: f64) -> (usize, f64) {
        let mut end = 0.;
        for (i, length) in self.lengths.iter().enumerate() {
            end += length;
            if along < end {
                return (i, end - along);
            }
        }
        (0, self.lengths[0])
    }
}

fn is_in((x, y): Point, [left, top, right, bottom]: Room) -> bool {
    x >= left && x <= right && y >= top && y <= bottom
}

/// Whether all of `points` are out of `room` on the same side of it, and so what they are the points of.
fn is_beside(points: &[Point], [left, top, right, bottom]: Room) -> bool {
    let all = |out: &dyn Fn(&Point) -> bool| points.iter().all(out);
    all(&|p| p.0 <= left) || all(&|p| p.0 >= right) || all(&|p| p.1 <= top) || all(&|p| p.1 >= bottom)
}

fn held((x, y): Point, [left, top, right, bottom]: Room) -> Point {
    (x.max(left).min(right), y.max(top).min(bottom))
}

fn far(from: Point, to: Point) -> f64 {
    (to.0 - from.0).hypot(to.1 - from.1)
}

fn between(from: Point, to: Point, by: f64) -> Point {
    (from.0 + (to.0 - from.0) * by, from.1 + (to.1 - from.1) * by)
}

/// The line `from` one point `to` another with each of its points held in `room`: it turns only where it goes through
/// what an edge of that is part of, and goes around the room where the line does.
fn along(from: Point, to: Point, room: Room, out: &mut Vec<Segment>) {
    let [left, top, right, bottom] = room;
    let mut turns: Vec<(f64, Point)> = Vec::new();
    if !(is_in(from, room) && is_in(to, room)) {
        for edge in [left, right] {
            let by = (edge - from.0) / (to.0 - from.0);
            turns.push((by, (edge, between(from, to, by).1)));
        }
        for edge in [top, bottom] {
            let by = (edge - from.1) / (to.1 - from.1);
            turns.push((by, (between(from, to, by).0, edge)));
        }
        turns.retain(|(by, _)| *by > 0. && *by < 1.);
        turns.sort_by(|a, b| a.0.total_cmp(&b.0));
    }
    for (_, p) in turns.into_iter().chain([(1., to)]) {
        let line = Segment::Line(held(p, room));
        if out.last() != Some(&line) {
            out.push(line);
        }
    }
}

/// How far along the line `from` one point `to` another comes into `room`, and goes out of it: from 0 to 1.
fn crossing(from: Point, to: Point, [left, top, right, bottom]: Room) -> Option<(f64, f64)> {
    let (mut first, mut last) = (0f64, 1f64);
    for (at, way, low, high) in [
        (from.0, to.0 - from.0, left, right),
        (from.1, to.1 - from.1, top, bottom),
    ] {
        if way == 0. {
            if at < low || at > high {
                return None;
            }
            continue;
        }
        let (a, b) = ((low - at) / way, (high - at) / way);
        first = first.max(a.min(b));
        last = last.min(a.max(b));
    }
    (first < last).then_some((first, last))
}

/// Halves `curve` until `takes` takes each piece, in order: it is told how often that can still be halved. One through
/// what is no place is not, as none of its halves would be nearer to being taken.
fn pieces(curve: [Point; 4], halves: u8, takes: &mut impl FnMut([Point; 4], u8) -> bool) {
    let is_place = |p: &Point| p.0.is_finite() && p.1.is_finite();
    let halves = if curve.iter().all(is_place) { halves } else { 0 };
    if takes(curve, halves) || halves == 0 {
        return;
    }
    let middle = |a: Point, b: Point| ((a.0 + b.0) / 2., (a.1 + b.1) / 2.);
    let [from, a, b, to] = curve;
    let (first, inner, last) = (middle(from, a), middle(a, b), middle(b, to));
    let (before, after) = (middle(first, inner), middle(inner, last));
    let at = middle(before, after);
    pieces([from, first, before, at], halves - 1, takes);
    pieces([at, after, last, to], halves - 1, takes);
}

fn is_flat([from, a, b, to]: &[Point; 4]) -> bool {
    let bend = |a: &Point, b: &Point, c: &Point| (a.0 - 2. * b.0 + c.0).hypot(a.1 - 2. * b.1 + c.1);
    bend(from, a, b).max(bend(a, b, to)) * 0.75 <= FLAT
}
