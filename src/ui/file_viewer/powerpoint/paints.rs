// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the PDF has not as a slide does, made into pictures once rpptx has laid it out (`powerpoint.rs`): the shadow of a
//! shape, which it leaves out; a gradient that can be seen through, which it has over white; and one from the middle on and a
//! pattern, which it has as squares with what is behind them seen between them.

use std::array::from_fn;
use std::collections::HashSet;
use std::sync::Arc;

use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use oxml_layout::{
    Color, Effect, FillRule, GradientStop, GroupElement, MediaId, PageFrame, Paint, Path, PathCommand, PathElement,
    Point, PositionedElement, Rect, Transform,
};
use rpptx_layout::{ResolvedContent, ResolvedGeometry, ResolvedShape};

use super::pictures::written;

/// The most pixels of all that is made for a deck, each of which is in the memory as the PDF is written.
const MOST_PIXELS: usize = 32 << 20;
/// The most of one.
const MOST_OF_ONE: usize = 4 << 20;
/// The most that a shadow is across or down.
const MOST_OF_SHADOW: f64 = 512.;
/// How many a gradient that can be seen through is along the way it goes.
const ALONG: u32 = 1024;

/// What is made for a deck.
#[derive(Default)]
pub(super) struct Paints {
    pictures: HashSet<MediaId>,
    /// How many pixels are in those.
    pixels: usize,
}

impl Paints {
    /// Has `shape`, which is drawn as `group`, painted as PowerPoint does.
    pub(super) fn put_right(&mut self, shape: &ResolvedShape, group: &mut GroupElement) {
        let shadow = self.shadow(shape, group);
        self.put_right_among(&mut group.children);
        if let Some(shadow) = shadow {
            group.children.insert(0, shadow);
        }
    }

    /// The same of what is behind all of `page`.
    pub(super) fn put_right_behind(&mut self, page: &mut PageFrame) {
        let whole = Path::rect(Rect {
            x: 0.,
            y: 0.,
            width: page.width,
            height: page.height,
        });
        let made = page.background.as_ref().and_then(|paint| self.filled(&whole, paint));
        if let Some(made) = made {
            page.background = None;
            page.elements.insert(0, made);
        }
    }

    fn put_right_among(&mut self, elements: &mut Vec<PositionedElement>) {
        let mut at = 0;
        while let Some(element) = elements.get_mut(at) {
            match element {
                PositionedElement::Group(group) => self.put_right_among(&mut group.children),
                PositionedElement::MarkedContent { children, .. } => self.put_right_among(children),
                PositionedElement::Path(its) => {
                    let fill = its.fill.as_ref().and_then(|paint| self.filled(&its.path, paint));
                    let line = self.line(its);
                    if fill.is_some() {
                        its.fill = None;
                    }
                    if line.is_some() {
                        its.stroke = None;
                    }
                    // Its line is over its fill.
                    let made: Vec<_> = fill.into_iter().chain(line).collect();
                    let many = made.len();
                    drop(elements.splice(at..at, made));
                    at += many;
                }
                _ => {}
            }
            at += 1;
        }
    }

    /// `path` filled with `paint`, if the PDF would not have that as it is.
    fn filled(&mut self, path: &Path, paint: &Paint) -> Option<PositionedElement> {
        let around = widened(path.bounds()?, 1.);
        let its = match paint {
            Paint::Linear { start, end, stops, .. } if stops.iter().any(|its| its.color.a < 1.) => {
                self.gradient(around, [*start, *end], stops.clone())?
            }
            Paint::Grid {
                bounds,
                columns,
                colors,
                ..
            } => self.squares(around, *bounds, usize::from(*columns), colors)?,
            _ => return None,
        };
        Some(group(Transform::IDENTITY, Some(path.clone()), vec![its]))
    }

    /// The line of `its`, if that is straight and has such a gradient: it often goes out of sight at its ends.
    fn line(&mut self, its: &PathElement) -> Option<PositionedElement> {
        let line = its.stroke.as_ref().filter(|its| its.dash.is_none())?;
        let [PathCommand::MoveTo(from), PathCommand::LineTo(to)] = its.path.commands.as_slice() else {
            return None;
        };
        let [x, y] = [to.x - from.x, to.y - from.y];
        let long = x.hypot(y);
        if long <= 0. {
            return None;
        }
        let half = line.width / 2. / long;
        let beside = |its: &Point, by: f64| Point {
            x: its.x - y * by,
            y: its.y + x * by,
        };
        let [one, other] = [beside(from, half), beside(from, -half)];
        let [far_other, far_one] = [beside(to, -half), beside(to, half)];
        let mut commands = vec![PathCommand::MoveTo(one)];
        commands.extend([other, far_other, far_one].map(PathCommand::LineTo));
        commands.push(PathCommand::Close);
        let fill_rule = FillRule::NonZero;
        self.filled(&Path { commands, fill_rule }, &line.paint)
    }

    /// The gradient of `stops` that goes `from` one point to another, in all of `around`.
    fn gradient(
        &mut self,
        around: Rect,
        [from, to]: [Point; 2],
        mut stops: Vec<GradientStop>,
    ) -> Option<PositionedElement> {
        let long = (to.x - from.x).hypot(to.y - from.y);
        if long <= 0. {
            return None;
        }
        let [x, y] = [(to.x - from.x) / long, (to.y - from.y) / long];
        // It is the same all along what is across from its way, on which a picture of one row is.
        let way = Transform {
            a: x,
            b: y,
            c: -y,
            d: x,
            e: from.x,
            f: from.y,
        };
        let back = Transform {
            a: x,
            b: -y,
            c: y,
            d: x,
            e: -(x * from.x + y * from.y),
            f: y * from.x - x * from.y,
        };
        let place = back.transform_rect_bbox(around);
        stops.sort_by(|one, other| one.offset.total_cmp(&other.offset));
        let picture = RgbaImage::from_fn(ALONG, 1, |at, _| {
            let at = place.x + (f64::from(at) + 0.5) / f64::from(ALONG) * place.width;
            pixel(color_at(&stops, at / long))
        });
        Some(group(way, None, vec![self.placed(picture, place)?]))
    }

    /// `colors`, which are `columns` to a row, as large as `tile` and again on each side of it, in all of `around`.
    fn squares(&mut self, around: Rect, tile: Rect, columns: usize, colors: &[Color]) -> Option<PositionedElement> {
        let rows = colors.len() / columns;
        let side = [tile.width / columns as f64, tile.height / rows as f64];
        // rpptx has eight of them for each point of a pattern. That is two pixels wide, or none would be left between two.
        let mut many = if side[0] <= 0.125 { 4 } else { 1 };
        let most = MOST_OF_ONE.min(MOST_PIXELS.saturating_sub(self.pixels)) as f64;
        let ([left, top], [across, down]) = loop {
            let pixel = side.map(|its| its * many as f64);
            let from = [(around.x - tile.x) / pixel[0], (around.y - tile.y) / pixel[1]].map(f64::floor);
            let to = [
                (around.x + around.width - tile.x) / pixel[0],
                (around.y + around.height - tile.y) / pixel[1],
            ];
            let size: [f64; 2] = from_fn(|at| to[at].ceil() - from[at]);
            if size[0] * size[1] <= most {
                break (from, size);
            }
            if many >= columns.min(rows) {
                return None;
            }
            many *= 2;
        };

        // Each pixel is of as many across and down.
        let [columns_made, rows_made] = [columns / many, rows / many];
        let made_of = |at: usize| {
            let first = (at / columns_made * columns + at % columns_made) * many;
            let its = (0..many * many).map(|at| colors[first + at / many * columns + at % many]);
            pixel(mean(its))
        };
        let made: Vec<Rgba<u8>> = (0..columns_made * rows_made).map(made_of).collect();
        let again = |from: f64, at: u32, many: usize| (from as i64 + i64::from(at)).rem_euclid(many as i64) as usize;
        let picture = RgbaImage::from_fn(across as u32, down as u32, |x, y| {
            made[again(top, y, rows_made) * columns_made + again(left, x, columns_made)]
        });
        let [width, height] = side.map(|its| its * many as f64);
        let place = Rect {
            x: tile.x + left * width,
            y: tile.y + top * height,
            width: across * width,
            height: down * height,
        };
        self.placed(picture, place)
    }

    /// The shadow of `shape`, which is drawn as `group`: of what it is filled with, as that of a line is hardly seen.
    fn shadow(&mut self, shape: &ResolvedShape, group: &GroupElement) -> Option<PositionedElement> {
        let Some(Effect::OuterShadow { dx, dy, blur, color }) = &shape.shadow else {
            return None;
        };
        let picture = match &shape.content {
            ResolvedContent::Image(its) => Some(its),
            _ => shape.image_fill.as_ref(),
        };
        let opacity = match (&shape.fill, picture) {
            (Some(Paint::Solid(color)), _) => color.a,
            (Some(Paint::Linear { stops, .. }), _) => mean(stops.iter().map(|its| its.color)).a,
            (Some(Paint::Grid { colors, .. }), _) => mean(colors.iter().copied()).a,
            (Some(_), _) => 1.,
            // One that can be seen through has a shadow of another form than its own.
            (None, Some(picture)) if is_whole(&group.children) => picture.opacity,
            _ => return None,
        };
        let color = Color {
            a: color.a * opacity,
            ..*color
        };

        // It goes the same way however its shape is turned.
        let Transform { a, b, c, d, .. } = group.transform;
        let size = a * d - b * c;
        let by = [(d * dx - c * dy) / size, (a * dy - b * dx) / size];
        if color.a <= 0. || !by.iter().all(|its| its.is_finite()) {
            return None;
        }
        let way = Transform {
            e: by[0],
            f: by[1],
            ..Transform::IDENTITY
        };
        let whole = [Path::rect(Rect {
            x: 0.,
            y: 0.,
            width: shape.bounds.width,
            height: shape.bounds.height,
        })];
        let paths = match &shape.geometry {
            ResolvedGeometry::Custom { paths, .. } => paths.as_slice(),
            _ => &whole,
        };
        let its = self.blurred(paths, *blur, color).map(|its| vec![its]);
        // One with an edge.
        let its = its.unwrap_or_else(|| {
            let paths = paths.iter().cloned();
            let filled = paths.map(|path| PathElement {
                path,
                fill: Some(Paint::Solid(color)),
                stroke: None,
            });
            filled.map(PositionedElement::Path).collect()
        });
        Some(self::group(way, None, its))
    }

    /// `paths` in `color`, which goes out of sight from as far as `blur` in them to as far out of them.
    fn blurred(&mut self, paths: &[Path], blur: f64, color: Color) -> Option<PositionedElement> {
        let bounds = paths.iter().filter_map(Path::bounds).reduce(|one, other| {
            let [x, y] = [one.x.min(other.x), one.y.min(other.y)];
            Rect {
                x,
                y,
                width: (one.x + one.width).max(other.x + other.width) - x,
                height: (one.y + one.height).max(other.y + other.height) - y,
            }
        })?;
        let around = widened(bounds, blur);
        let side = (blur / 4.).max(around.width.max(around.height) / MOST_OF_SHADOW);
        // Twice over as many squares, which is as far together.
        let radius = (blur / 2. / side).round();
        if radius.is_nan() || radius < 1. {
            return None;
        }
        let around = widened(around, side);
        let [columns, rows] = [around.width, around.height].map(|its| (its / side).ceil() as usize);
        if self.pixels + columns * rows > MOST_PIXELS {
            return None;
        }

        let mut covered = vec![0f32; columns * rows];
        for path in paths {
            cover(path, around, side, columns, &mut covered);
        }
        for its in &mut covered {
            *its = its.min(1.);
        }
        for _ in 0..2 {
            spread(&mut covered, (rows, columns), (columns, 1), radius as usize);
            spread(&mut covered, (columns, 1), (rows, columns), radius as usize);
        }
        let picture = RgbaImage::from_fn(columns as u32, rows as u32, |x, y| {
            let covered = f64::from(covered[y as usize * columns + x as usize]);
            pixel(Color {
                a: color.a * covered,
                ..color
            })
        });
        let place = Rect {
            width: columns as f64 * side,
            height: rows as f64 * side,
            ..around
        };
        self.placed(picture, place)
    }

    /// `picture` as large as `place`.
    fn placed(&mut self, picture: RgbaImage, place: Rect) -> Option<PositionedElement> {
        let pixels = picture.width() as usize * picture.height() as usize;
        let is_whole = picture.pixels().all(|its| its[3] == u8::MAX);
        let mut picture = DynamicImage::from(picture);
        if is_whole {
            picture = picture.into_rgb8().into();
        }
        let data: Arc<[u8]> = written(&picture, ImageFormat::Png)?.into();
        let media_id = MediaId::from_bytes(&data);
        // The PDF has the same one once.
        if self.pictures.insert(media_id) {
            self.pixels += pixels;
        }
        Some(PositionedElement::Image {
            rect: place,
            data,
            content_type: "image/png".into(),
            media_id,
        })
    }
}

fn group(transform: Transform, clip: Option<Path>, children: Vec<PositionedElement>) -> PositionedElement {
    PositionedElement::Group(GroupElement {
        transform,
        clip,
        opacity: 1.,
        effects: Vec::new(),
        children,
    })
}

/// `its` with as much more as `by` on each side.
fn widened(its: Rect, by: f64) -> Rect {
    Rect {
        x: its.x - by,
        y: its.y - by,
        width: its.width + by * 2.,
        height: its.height + by * 2.,
    }
}

fn pixel(color: Color) -> Rgba<u8> {
    Rgba([color.r, color.g, color.b, color.a].map(|its| (its * 255.).round() as u8))
}

/// What `colors` are together from afar.
fn mean(colors: impl Iterator<Item = Color>) -> Color {
    let [mut r, mut g, mut b, mut a, mut many] = [0.; 5];
    for its in colors {
        r += its.r * its.a;
        g += its.g * its.a;
        b += its.b * its.a;
        a += its.a;
        many += 1.;
    }
    let of_all = |its: f64| if a > 0. { its / a } else { 0. };
    Color {
        r: of_all(r),
        g: of_all(g),
        b: of_all(b),
        a: if many > 0. { a / many } else { 0. },
    }
}

/// The color that `stops`, in their order, have `at` how much of the way.
fn color_at(stops: &[GradientStop], at: f64) -> Color {
    let next = stops.iter().position(|its| its.offset > at).unwrap_or(stops.len());
    let around = [next.checked_sub(1), Some(next)].map(|at| at.and_then(|at| stops.get(at)));
    let (one, other) = match around {
        [Some(one), Some(other)] => (one, other),
        [Some(its), None] | [None, Some(its)] => return its.color,
        [None, None] => return Color::BLACK,
    };
    let share = (at - one.offset) / (other.offset - one.offset);
    let between = |one: f64, other: f64| one + (other - one) * share;
    let (one, other) = (one.color, other.color);
    Color {
        r: between(one.r, other.r),
        g: between(one.g, other.g),
        b: between(one.b, other.b),
        a: between(one.a, other.a),
    }
}

/// Whether nothing is seen through any of the pictures among `elements`, as they go in the PDF, if there is one.
fn is_whole(elements: &[PositionedElement]) -> bool {
    let mut many = 0;
    let mut whole = 0;
    oxml_layout::walk(elements, &mut |its, _| {
        if let PositionedElement::Image { data, .. } = its {
            many += 1;
            // A JPEG, or a PNG that tells of three colors alone.
            whole += usize::from(data.starts_with(&[0xFF, 0xD8]) || data.get(25) == Some(&2));
        }
    });
    many > 0 && whole == many
}

/// Adds how much of each square of `side` in `around`, `columns` of which are a row, is in `path` to `covered`.
fn cover(path: &Path, around: Rect, side: f64, columns: usize, covered: &mut [f32]) {
    /// How many lines across are looked at in each row.
    const LINES: usize = 4;
    let mut crossings: Vec<Vec<(f64, i32)>> = vec![Vec::new(); covered.len() / columns * LINES];
    for ends in lines(path) {
        let [from, to] = ends.map(|its| [(its.x - around.x) / side, (its.y - around.y) / side * LINES as f64]);
        let (above, below, way) = if from[1] <= to[1] {
            (from, to, 1)
        } else {
            (to, from, -1)
        };
        // Those whose middle is between the two.
        let [first, last] = [above, below].map(|its| (its[1] - 0.5).ceil().max(0.) as usize);
        for (line, its) in crossings.iter_mut().enumerate().take(last).skip(first) {
            let share = (line as f64 + 0.5 - above[1]) / (below[1] - above[1]);
            its.push((above[0] + (below[0] - above[0]) * share, way));
        }
    }
    for (line, its) in crossings.iter_mut().enumerate() {
        its.sort_by(|one, other| one.0.total_cmp(&other.0));
        let row = &mut covered[line / LINES * columns..][..columns];
        let mut winding = 0;
        for pair in its.windows(2) {
            winding += pair[0].1;
            let is_in = match path.fill_rule {
                FillRule::NonZero => winding != 0,
                FillRule::EvenOdd => winding % 2 != 0,
            };
            let [from, to] = [pair[0].0, pair[1].0].map(|its| its.clamp(0., columns as f64));
            if is_in {
                for (at, its) in row.iter_mut().enumerate().take(to.ceil() as usize).skip(from as usize) {
                    let part = to.min(at as f64 + 1.) - from.max(at as f64);
                    *its += part as f32 / LINES as f32;
                }
            }
        }
    }
}

/// The straight lines that `path` goes along, back to where each part of it starts.
fn lines(path: &Path) -> Vec<[Point; 2]> {
    /// How many a curve is made of.
    const CURVE: u32 = 16;
    let mut lines = Vec::new();
    let mut start = Point { x: 0., y: 0. };
    let mut from = start;
    for command in &path.commands {
        match *command {
            PathCommand::MoveTo(to) => {
                lines.push([from, start]);
                (start, from) = (to, to);
            }
            PathCommand::LineTo(to) => {
                lines.push([from, to]);
                from = to;
            }
            PathCommand::CurveTo { c1, c2, to } => {
                let start = from;
                for at in 1..=CURVE {
                    let at = f64::from(at) / f64::from(CURVE);
                    let left = 1. - at;
                    let on = |[a, b, c, d]: [f64; 4]| {
                        a * left.powi(3) + 3. * at * left * (b * left + c * at) + d * at.powi(3)
                    };
                    let to = Point {
                        x: on([start.x, c1.x, c2.x, to.x]),
                        y: on([start.y, c1.y, c2.y, to.y]),
                    };
                    lines.push([from, to]);
                    from = to;
                }
            }
            PathCommand::Close => {
                lines.push([from, start]);
                from = start;
            }
        }
    }
    lines.push([from, start]);
    lines
}

/// Has each of `covered` as those `radius` before it to `radius` after it are together, along each of the lines of `long`
/// that they are in. Of both, there is how many there are and how far each is from the one before it.
fn spread(covered: &mut [f32], lines: (usize, usize), long: (usize, usize), radius: usize) {
    let mut sums = vec![0f32; long.0 + 1];
    for line in 0..lines.0 {
        let place = |at: usize| line * lines.1 + at * long.1;
        for at in 0..long.0 {
            sums[at + 1] = sums[at] + covered[place(at)];
        }
        for at in 0..long.0 {
            let its = sums[(at + radius + 1).min(long.0)] - sums[at.saturating_sub(radius)];
            covered[place(at)] = its / (radius * 2 + 1) as f32;
        }
    }
}
