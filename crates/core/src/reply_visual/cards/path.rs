// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A path as SVG writes it (`d`), read into lines and cubic curves from one absolute point to the next.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

pub type Point = (f64, f64);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Segment {
    Move(Point),
    Line(Point),
    Curve(Point, Point, Point),
    Close,
}

/// The segments of `d`, up to the first thing in it that is no path, as a browser draws it.
pub fn read(d: &str) -> Vec<Segment> {
    let mut reader = Reader {
        rest: d.as_bytes(),
        out: Vec::new(),
        at: (0., 0.),
        start: (0., 0.),
        control: None,
    };
    let _ = reader.segments();
    reader.out
}

/// The control point of the last curve, which a smooth one after it mirrors.
#[derive(Clone, Copy)]
enum Control {
    Cubic(Point),
    Quadratic(Point),
}

struct Reader<'a> {
    rest: &'a [u8],
    out: Vec<Segment>,
    at: Point,
    start: Point,
    control: Option<Control>,
}

impl Reader<'_> {
    fn segments(&mut self) -> Option<()> {
        self.space();
        while let Some((&letter, rest)) = self.rest.split_first() {
            if !letter.is_ascii_alphabetic() || (self.out.is_empty() && !matches!(letter, b'M' | b'm')) {
                return None;
            }
            self.rest = rest;
            let mut letter = letter;
            loop {
                self.segment(letter)?;
                self.space();
                // More numbers go on with the letter; after a move, they are lines.
                match self.rest.first() {
                    Some(b) if !b.is_ascii_alphabetic() && !matches!(letter, b'Z' | b'z') => {}
                    _ => break,
                }
                letter = match letter {
                    b'M' => b'L',
                    b'm' => b'l',
                    letter => letter,
                };
            }
        }
        Some(())
    }

    fn segment(&mut self, letter: u8) -> Option<()> {
        let from = if letter.is_ascii_lowercase() { self.at } else { (0., 0.) };
        let mut control = None;
        match letter.to_ascii_uppercase() {
            b'M' => {
                self.at = self.point(from)?;
                self.start = self.at;
                self.out.push(Segment::Move(self.at));
            }
            b'L' => {
                let to = self.point(from)?;
                self.line(to);
            }
            b'H' => {
                let x = self.number()? + from.0;
                self.line((x, self.at.1));
            }
            b'V' => {
                let y = self.number()? + from.1;
                self.line((self.at.0, y));
            }
            b'C' => {
                let (a, b, to) = (self.point(from)?, self.point(from)?, self.point(from)?);
                self.curve(a, b, to);
                control = Some(Control::Cubic(b));
            }
            b'S' => {
                let a = match self.control {
                    Some(Control::Cubic(c)) => mirrored(c, self.at),
                    _ => self.at,
                };
                let (b, to) = (self.point(from)?, self.point(from)?);
                self.curve(a, b, to);
                control = Some(Control::Cubic(b));
            }
            b'Q' => {
                let (c, to) = (self.point(from)?, self.point(from)?);
                self.quadratic(c, to);
                control = Some(Control::Quadratic(c));
            }
            b'T' => {
                let c = match self.control {
                    Some(Control::Quadratic(c)) => mirrored(c, self.at),
                    _ => self.at,
                };
                let to = self.point(from)?;
                self.quadratic(c, to);
                control = Some(Control::Quadratic(c));
            }
            b'A' => {
                let radii = (self.number()?.abs(), self.number()?.abs());
                let turned = self.number()?.to_radians();
                let (large, sweep) = (self.flag()?, self.flag()?);
                let to = self.point(from)?;
                self.arc(radii, turned, large, sweep, to);
            }
            b'Z' => {
                self.out.push(Segment::Close);
                self.at = self.start;
            }
            _ => return None,
        }
        self.control = control;
        Some(())
    }

    fn line(&mut self, to: Point) {
        self.out.push(Segment::Line(to));
        self.at = to;
    }

    fn curve(&mut self, a: Point, b: Point, to: Point) {
        self.out.push(Segment::Curve(a, b, to));
        self.at = to;
    }

    fn quadratic(&mut self, c: Point, to: Point) {
        let toward = |p: Point| (p.0 + (c.0 - p.0) * 2. / 3., p.1 + (c.1 - p.1) * 2. / 3.);
        self.curve(toward(self.at), toward(to), to);
    }

    /// An arc of an ellipse, as curves of a quarter turn at most (SVG 2, B.2.4 and B.2.5).
    fn arc(&mut self, (mut rx, mut ry): Point, turned: f64, large: bool, sweep: bool, to: Point) {
        let from = self.at;
        if from == to {
            return;
        }
        if rx == 0. || ry == 0. {
            return self.line(to);
        }
        let (sin, cos) = turned.sin_cos();
        let half = ((from.0 - to.0) / 2., (from.1 - to.1) / 2.);
        let (x, y) = (cos * half.0 + sin * half.1, cos * half.1 - sin * half.0);
        let short = (x / rx).powi(2) + (y / ry).powi(2);
        if short > 1. {
            rx *= short.sqrt();
            ry *= short.sqrt();
        }
        let under = (rx * y).powi(2) + (ry * x).powi(2);
        let mut by = (((rx * ry).powi(2) - under).max(0.) / under).sqrt();
        if large == sweep {
            by = -by;
        }
        let (cx, cy) = (by * rx * y / ry, -by * ry * x / rx);
        let middle = (
            cos * cx - sin * cy + (from.0 + to.0) / 2.,
            sin * cx + cos * cy + (from.1 + to.1) / 2.,
        );
        let start = ((y - cy) / ry).atan2((x - cx) / rx);
        let end = ((-y - cy) / ry).atan2((-x - cx) / rx);
        let mut along = end - start;
        if sweep && along < 0. {
            along += TAU;
        } else if !sweep && along > 0. {
            along -= TAU;
        }
        if !(along.is_finite() && middle.0.is_finite() && middle.1.is_finite()) {
            return self.line(to);
        }
        let on = |(x, y): Point| {
            (
                middle.0 + cos * x * rx - sin * y * ry,
                middle.1 + sin * x * rx + cos * y * ry,
            )
        };
        for (i, [a, b, end]) in quarters(start, along).into_iter().enumerate() {
            let last = i + 1 == pieces(along);
            self.curve(on(a), on(b), if last { to } else { on(end) });
        }
    }

    fn point(&mut self, from: Point) -> Option<Point> {
        Some((self.number()? + from.0, self.number()? + from.1))
    }

    fn space(&mut self) {
        while let [b' ' | b'\t' | b'\n' | b'\r' | b'\x0c' | b',', rest @ ..] = self.rest {
            self.rest = rest;
        }
    }

    /// `0` or `1`, which need no space after them.
    fn flag(&mut self) -> Option<bool> {
        self.space();
        let (flag, rest) = self.rest.split_first()?;
        self.rest = rest;
        match flag {
            b'0' => Some(false),
            b'1' => Some(true),
            _ => None,
        }
    }

    fn number(&mut self) -> Option<f64> {
        self.space();
        let digits = |from: usize| self.rest[from..].iter().take_while(|b| b.is_ascii_digit()).count();
        let mut end = usize::from(matches!(self.rest.first(), Some(b'+' | b'-')));
        let whole = digits(end);
        end += whole;
        let mut part = 0;
        if self.rest.get(end) == Some(&b'.') {
            part = digits(end + 1);
            end += 1 + part;
        }
        if whole + part == 0 {
            return None;
        }
        if matches!(self.rest.get(end), Some(b'e' | b'E')) {
            let sign = usize::from(matches!(self.rest.get(end + 1), Some(b'+' | b'-')));
            let power = digits(end + 1 + sign);
            if power > 0 {
                end += 1 + sign + power;
            }
        }
        let (number, rest) = self.rest.split_at(end);
        self.rest = rest;
        let number: f64 = std::str::from_utf8(number).ok()?.parse().ok()?;
        number.is_finite().then_some(number)
    }
}

fn mirrored(c: Point, at: Point) -> Point {
    (2. * at.0 - c.0, 2. * at.1 - c.1)
}

/// How many curves draw `along` of a turn, each a quarter at most.
fn pieces(along: f64) -> usize {
    ((along.abs() / FRAC_PI_2 - 1e-9).ceil().max(1.)) as usize
}

/// The curves along the circle of radius 1 from the angle `start`, `along` of it: the two control points and the end of
/// each.
pub fn quarters(start: f64, along: f64) -> Vec<[Point; 3]> {
    let count = pieces(along);
    let each = along / count as f64;
    let reach = 4. / 3. * (each / 4.).tan();
    (0..count)
        .map(|i| {
            let (a, b) = (start + each * i as f64, start + each * (i + 1) as f64);
            let ((sa, ca), (sb, cb)) = (a.sin_cos(), b.sin_cos());
            [
                (ca - reach * sa, sa + reach * ca),
                (cb + reach * sb, sb - reach * cb),
                (cb, sb),
            ]
        })
        .collect()
}

/// The outline of an ellipse around `middle`.
pub fn ellipse(middle: Point, rx: f64, ry: f64) -> Vec<Segment> {
    let on = |(x, y): Point| (middle.0 + x * rx, middle.1 + y * ry);
    let mut out = vec![Segment::Move(on((1., 0.)))];
    out.extend((quarters(0., 2. * PI).into_iter()).map(|[a, b, to]| Segment::Curve(on(a), on(b), on(to))));
    out.push(Segment::Close);
    out
}

/// The outline of a rectangle with corners round by `radius`.
pub fn rounded((x, y): Point, w: f64, h: f64, radius: f64) -> Vec<Segment> {
    let r = radius.min(w / 2.).min(h / 2.).max(0.);
    if r <= 0. {
        let corners = [(x + w, y), (x + w, y + h), (x, y + h)];
        let mut out = vec![Segment::Move((x, y))];
        out.extend(corners.map(Segment::Line));
        out.push(Segment::Close);
        return out;
    }
    let mut out = vec![Segment::Move((x + r, y))];
    let middles = [
        (x + w - r, y + r),
        (x + w - r, y + h - r),
        (x + r, y + h - r),
        (x + r, y + r),
    ];
    let starts = [(x + w - r, y), (x + w, y + h - r), (x + r, y + h), (x, y + r)];
    for (i, (middle, start)) in middles.into_iter().zip(starts).enumerate() {
        out.push(Segment::Line(start));
        for [a, b, to] in quarters(-FRAC_PI_2 + FRAC_PI_2 * i as f64, FRAC_PI_2) {
            let on = |(x, y): Point| (middle.0 + x * r, middle.1 + y * r);
            out.push(Segment::Curve(on(a), on(b), on(to)));
        }
    }
    out.push(Segment::Close);
    out
}
