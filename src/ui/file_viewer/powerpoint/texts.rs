// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What rpptx does not do with a text once it has made the lines of it: going on in the next one of its columns, having
//! the characters of East Asia upright where it goes down, going another way than its shape does, and having a line around
//! its characters. What only the file tells of a text is marked in that before rpptx has it, at the end of its language,
//! which rpptx hands on with what it lays out.

use std::cell::LazyCell;
use std::f64::consts::TAU;
use std::iter;
use std::mem::take;

use oxml_drawing::color::RgbColor;
use oxml_layout::font::{STACKED, UPRIGHT, is_upright, stays_upright};
use oxml_layout::{Color, GlyphCluster, GroupElement, Point, PositionedElement, Rect, TextDirection, Transform};
use roxmltree::{Document, Node};
use rpptx::OpcPackage;
use rpptx_layout::{ParagraphAlignment, ResolvedContent, ResolvedGeometry, ResolvedShape, ResolvedTextBody};

use super::colors::Colors;
use super::rewrites::of_place;
use super::shapes::of_text;
use super::xml::{
    Edits, at, child, escaped, fill_in, is, is_on, is_on_side, number, prefix, scale_of, set, written_in,
};

/// How the language of a text that is one of [`Texts`] ends, before which of them it is.
const TEXT: &str = "-x-text-";
/// What is in the language of a text with a line around its characters, before the color and the width of that.
const LINE: &str = "-x-line-";

/// Those that are not as rpptx has them.
#[derive(Default)]
pub(super) struct Texts(Vec<Text>);

/// What a text has that rpptx does not look for.
#[derive(Default)]
struct Text {
    columns: Option<Columns>,
    /// How far it is turned in its shape, in degrees.
    turned: f64,
    /// It is not turned with its shape.
    is_level: bool,
    /// All of its lines are in the middle of its shape together.
    is_in_middle: bool,
}

/// How many columns a text has, how far each is from the one before it, and where they start and end, from the top of
/// their shape: in points.
struct Columns {
    count: usize,
    step: f64,
    top: f64,
    bottom: f64,
}

impl Texts {
    /// Marks those in `document`, the `part` of `xml`, which may be in the places that `styles` have for them.
    pub(super) fn marked(
        &mut self,
        package: &OpcPackage,
        part: &str,
        xml: &str,
        document: &Document,
        styles: &[Document],
    ) -> Edits {
        let colors = LazyCell::new(|| Colors::of(package, part));
        let is_slide = is(document.root_element(), "sld");
        let mut edits = Edits::new();
        for body in document.descendants().filter(|its| is(*its, "txBody")) {
            let Some((shape, properties)) = body.parent().zip(child(body, "bodyPr")) else {
                continue;
            };
            let place = at(shape, &["nvSpPr", "nvPr", "ph"]);
            // It is not drawn, and what is written in it would be that of the slides too.
            if place.is_some() && !is_slide {
                continue;
            }
            let places = styles.iter().filter_map(|its| of_place(place?, its));
            let shapes: Vec<Node> = iter::once(shape).chain(places).collect();
            let told = |name: &str| {
                let mut bodies = shapes.iter().filter_map(|its| at(*its, &["txBody", "bodyPr"]));
                bodies.find_map(|its| its.attribute(name))
            };

            // rpptx does not look for that of a cell, which is not with its text.
            let of_cell = child(shape, "tcPr").and_then(|its| its.attribute("vert"));
            let way = of_cell.or_else(|| told("vert")).unwrap_or("horz");
            let (way_drawn, upright) = match way {
                "eaVert" => (of_cell, UPRIGHT),
                // One with its letters upright too. rpptx turns it to the left.
                "wordArtVertRtl" | "wordArtVert" => (Some("eaVert"), STACKED),
                _ => (of_cell, ""),
            };
            edits.extend(way_drawn.map(|way| set(xml, properties, "vert", way)));
            let columns = Columns::of(&shapes, told).filter(|_| way == "horz");
            let columns = columns.map(|(columns, side, inset)| {
                edits.push(set(xml, properties, side, &format!("{inset:.0}")));
                columns
            });
            let is_level = is_on(told("upright"));
            if is_level && way == "horz" && columns.is_none() {
                let insets = on_its_side(&shapes, told).into_iter();
                edits.extend(insets.map(|(side, inset)| set(xml, properties, side, &inset)));
            }
            let turned = told("rot").filter(|_| !is_level);
            let turned = turned.and_then(|its| its.trim().parse::<f64>().ok());
            let text = Text {
                turned: turned.filter(|its| its.is_finite()).unwrap_or(0.) / 60_000.,
                is_level,
                is_in_middle: is_on(told("anchorCtr")) && way == "horz" && columns.is_none(),
                columns,
            };
            let mark = if text.is_as_any_other() {
                upright.to_owned()
            } else {
                self.0.push(text);
                format!("{TEXT}{}{upright}", self.0.len() - 1)
            };
            for run in body.descendants().filter(|its| is(*its, "r") || is(*its, "fld")) {
                let properties = child(run, "rPr");
                let line = properties.and_then(|its| line_around(its, child(its, "ln")?, &colors));
                let mark = line.unwrap_or_default() + &mark;
                if mark.is_empty() {
                    continue;
                }
                if let Some(its) = properties {
                    let language = its.attribute("lang").filter(|its| !its.is_empty());
                    let language = escaped(language.unwrap_or("und"));
                    edits.push(set(xml, its, "lang", &format!("{language}{mark}")));
                } else {
                    let made = format!(r#"<{}rPr lang="und{mark}"/>"#, prefix(xml, run));
                    edits.extend(written_in(xml, run, &made, |_| true));
                }
            }
        }
        edits
    }

    /// Does for those in `shape`, which is laid out as `group`, what rpptx does not.
    pub(super) fn put_right(&self, shape: &ResolvedShape, group: &mut GroupElement) {
        let ResolvedContent::Text(text) = &shape.content else {
            self.put_right_among(&mut group.children);
            return;
        };
        // The text is after what its shape is drawn with.
        let is_of_shape = |its: &PositionedElement| matches!(its, PositionedElement::Path(_));
        let of_shape = group.children.iter().rposition(is_of_shape).map_or(0, |at| at + 1);
        let said = group.children.split_off(of_shape);
        let is_mirrored = group.transform.a * group.transform.d < group.transform.b * group.transform.c;
        group.children.extend(self.put_right_in(shape, text, is_mirrored, said));
    }

    /// `said`, all that there is of `text`, as it is in `shape`, which may be mirrored.
    fn put_right_in(
        &self,
        shape: &ResolvedShape,
        text: &ResolvedTextBody,
        is_mirrored: bool,
        mut said: Vec<PositionedElement>,
    ) -> Vec<PositionedElement> {
        let its = self.put_right_among(&mut said);
        let place = match &shape.geometry {
            ResolvedGeometry::Custom {
                text_rect: Some(its), ..
            } => *its,
            _ => Rect {
                x: 0.,
                y: 0.,
                width: shape.bounds.width,
                height: shape.bounds.height,
            },
        };
        let [x, y] = [place.x + place.width / 2., place.y + place.height / 2.];
        let mut way = Transform::IDENTITY;
        if let Some(its) = its {
            // One whose lines are in the middle each is there already.
            let mut paragraphs = text.paragraphs.iter();
            if its.is_in_middle && paragraphs.all(|its| its.alignment != ParagraphAlignment::Center) {
                let ends = said.iter().filter_map(across);
                let ends = ends.reduce(|one, other| [one[0].min(other[0]), one[1].max(other[1])]);
                let [left, right] = ends.unwrap_or([x, x]);
                let middle = x + (text.insets.left - text.insets.right) / 2.;
                for element in &mut said {
                    move_by(element, [middle - (left + right) / 2., 0.]);
                }
            }
            let with_shape = if its.is_level { shape.rotation_deg } else { 0. };
            way = Transform::rotate_about(its.turned - with_shape, x, y);
        }
        // PowerPoint mirrors no text: that of a shape on its other side stays as it is, and that of one that is upside down
        // is turned so. To mirror it from side to side again does both.
        if is_mirrored {
            way = way.then(Transform {
                a: -1.,
                e: 2. * x,
                ..Transform::IDENTITY
            });
        }
        if way.is_identity() {
            return said;
        }
        vec![PositionedElement::Group(GroupElement {
            transform: way,
            clip: None,
            opacity: 1.,
            effects: Vec::new(),
            children: said,
        })]
    }

    /// Does it for the lines of the texts in `elements`, and gives the last of [`Texts`] that is one of them.
    fn put_right_among(&self, elements: &mut Vec<PositionedElement>) -> Option<&Text> {
        let mut last = None;
        for element in elements.iter_mut() {
            let its = match element {
                PositionedElement::Group(group) => self.put_right_among(&mut group.children),
                PositionedElement::MarkedContent { children, .. } => self.put_right_among(children),
                _ => None,
            };
            last = its.or(last);
        }
        // All of a text is in one group, and nothing of another.
        let mark = elements.iter().find_map(|element| {
            let PositionedElement::MultilingualText(run) = element else {
                return None;
            };
            run.language.as_deref().filter(|its| its.contains("-x-"))
        });
        let Some(mark) = mark else {
            return last;
        };
        let its = mark.split_once(TEXT).and_then(|(_, its)| {
            let (at, _) = its.split_once('-').unwrap_or((its, ""));
            self.0.get(at.parse::<usize>().ok()?)
        });
        let goes_down = mark.ends_with(UPRIGHT) || mark.ends_with(STACKED);
        if let Some(columns) = its.and_then(|its| its.columns.as_ref()) {
            columns.fill(elements);
        }
        *elements = take(elements).into_iter().flat_map(with_line).collect();
        if goes_down {
            *elements = take(elements).into_iter().flat_map(upright).collect();
        }
        its.or(last)
    }
}

impl Text {
    fn is_as_any_other(&self) -> bool {
        self.columns.is_none() && self.turned == 0. && !self.is_level && !self.is_in_middle
    }
}

/// How the language of a text with `properties` tells of `line`, the one around its characters, if that is seen beside them.
fn line_around(properties: Node, line: Node, colors: &Colors) -> Option<String> {
    let color = |of: Node| {
        let fill = fill_in(of)?;
        if is(fill, "gradFill") {
            return colors.middle(fill);
        }
        let its = fill.first_element_child().filter(|_| is(fill, "solidFill"))?;
        let there = child(its, "alpha").and_then(|its| number(its, "val"));
        Some((colors.color(its, None)?, there.unwrap_or(100_000.)))
    };
    let (of_line, there) = color(line)?;
    // Under a text that is not whole, all of it would be seen.
    let is_under = |(of_text, there): (RgbColor, f64)| there < 100_000. || of_text == of_line;
    if there < 100_000. || color(properties).is_some_and(is_under) {
        return None;
    }
    let width = number(line, "w").unwrap_or(9_525.);
    Some(format!("{LINE}{of_line}-{width:.0}"))
}

/// The color that `language` tells of such a line, and how far it goes out from the characters.
fn line_in(language: &str) -> Option<(Color, f64)> {
    let (_, its) = language.split_once(LINE)?;
    let (color, rest) = its.split_once('-')?;
    let [r, g, b] = RgbColor::parse(color)
        .ok()?
        .components()
        .map(|its| f64::from(its) / 255.);
    let width: f64 = rest.split('-').next()?.parse().ok()?;
    // A thinner one would not be seen, as what is over the characters is left out.
    Some((Color { r, g, b, a: 1. }, (width / 12_700. / 2.).max(0.75)))
}

/// `element` after what is seen of the line around its characters, if it has one: the same text in the color of that, to
/// each side of it.
fn with_line(element: PositionedElement) -> Vec<PositionedElement> {
    let line = match &element {
        PositionedElement::MultilingualText(run) => run.language.as_deref().and_then(line_in),
        _ => None,
    };
    let Some((color, far)) = line else {
        return vec![element];
    };
    let to_a_side = |at: u32| {
        let mut its = element.clone();
        if let PositionedElement::MultilingualText(run) = &mut its {
            run.color = color;
            run.source = None;
        }
        let (down, across) = (f64::from(at) * TAU / 8.).sin_cos();
        move_by(&mut its, [across * far, down * far]);
        its
    };
    let mut made: Vec<_> = (0..8).map(to_a_side).collect();
    made.push(element);
    made
}

/// How far from each side of the first of `shapes`, one that is turned by itself, a text that is not turned with it is, for
/// that to be in what is seen of it: as high as it is wide, where it lies on its side. The others are the places it is in,
/// and `told` gives what the properties of the text do.
fn on_its_side<'a>(shapes: &[Node], told: impl Fn(&str) -> Option<&'a str>) -> Vec<(&'static str, String)> {
    let mut places = shapes.iter().filter_map(|its| at(*its, &["spPr", "xfrm"]));
    if !places.next().is_some_and(is_on_side) {
        return Vec::new();
    }
    let Some(size) = size_of(shapes) else {
        return Vec::new();
    };
    let [width, height] = of_text(shapes[0], size);
    let more = (width - height) / 2.;
    let sides = [
        ("lIns", 91_440., more),
        ("rIns", 91_440., more),
        ("tIns", 45_720., -more),
        ("bIns", 45_720., -more),
    ];
    Vec::from(sides.map(|(side, or, more)| {
        let inset = of_body(&told, side, or) + more;
        (side, format!("{inset:.0}"))
    }))
}

/// The number that `told` gives for `name`, or the one that PowerPoint has where nothing tells, `or`.
fn of_body<'a>(told: &impl Fn(&str) -> Option<&'a str>, name: &str, or: f64) -> f64 {
    let its = told(name).and_then(|its| its.trim().parse().ok());
    its.filter(|its: &f64| its.is_finite()).unwrap_or(or)
}

/// How wide and how high the first of `shapes` is, which may have that from the others, the places it is in, once rpptx has
/// it as large as its group does.
fn size_of(shapes: &[Node]) -> Option<[f64; 2]> {
    let mut places = shapes.iter().filter_map(|its| at(*its, &["spPr", "xfrm", "ext"]));
    let [width, height] = places.find_map(|its| Some([number(its, "cx")?, number(its, "cy")?]))?;
    let [across, down] = scale_of(shapes[0]);
    Some([width * across, height * down])
}

impl Columns {
    /// Those of the text of the first of `shapes`, the others of which are the places it is in, and what the first of them
    /// has for the others: the inset of which side, and how much. `told` gives what its properties do.
    fn of<'a>(shapes: &[Node], told: impl Fn(&str) -> Option<&'a str>) -> Option<(Self, &'static str, f64)> {
        const POINT: f64 = 12_700.;
        let of_body = |name: &str, or: f64| of_body(&told, name, or);
        let count = of_body("numCol", 1.);
        if !(2. ..=16.).contains(&count) || told("wrap") == Some("none") || !is(shapes[0], "sp") {
            return None;
        }
        // A text is not in all of a shape of another kind.
        let mut geometries = shapes.iter().filter_map(|its| {
            let mut properties = child(*its, "spPr")?.children();
            properties.find(|its| is(*its, "prstGeom") || is(*its, "custGeom"))
        });
        if geometries
            .next()
            .is_some_and(|its| its.attribute("prst") != Some("rect"))
        {
            return None;
        }

        let [width, height] = size_of(shapes)?;
        let [left, right] = ["lIns", "rIns"].map(|name| of_body(name, 91_440.));
        let [top, bottom] = ["tIns", "bIns"].map(|name| of_body(name, 45_720.));
        let between = of_body("spcCol", 0.).max(0.);
        let each = (width - left - right - between * (count - 1.)) / count;
        // From the right, for a language that is read from there.
        let is_from_right = is_on(told("rtlCol"));
        let step = if is_from_right { -each - between } else { each + between };
        let columns = Self {
            count: count as usize,
            step: step / POINT,
            top: top / POINT,
            bottom: (height - bottom) / POINT,
        };
        let (side, inset) = if is_from_right { ("lIns", right) } else { ("rIns", left) };
        (each >= POINT).then_some((columns, side, width - inset - each))
    }

    /// Moves the lines that the first one has no room for to the others. `elements` is all that is in the shape.
    fn fill(&self, elements: &mut [PositionedElement]) {
        // How far down each of them is, and how large the smallest and the largest text on it are.
        let mut lines: Vec<[f64; 3]> = Vec::new();
        for element in elements.iter() {
            let PositionedElement::MultilingualText(run) = element else {
                continue;
            };
            let (at, size) = (run.origin.y, run.font_size);
            match lines.last_mut() {
                // Some of it may be raised or lowered.
                Some([down, least, most]) if at - *down < 0.6 * least.min(size) => {
                    [*down, *least, *most] = [down.max(at), least.min(size), most.max(size)];
                }
                _ => lines.push([at, size, size]),
            }
        }
        let Some([first, _, size]) = lines.first().copied() else {
            return;
        };
        // How far below the top of a column its first line is, by the size of that. One that goes out of its shape at
        // the top too, as its place has it in the middle, does not tell.
        let lead = Some((first - self.top) / size).filter(|its| (0.6..=1.6).contains(its));
        let lead = lead.unwrap_or(0.95);
        let mut column = 0;
        let mut up = first - self.top - lead * size;
        let mut moves: Vec<(f64, [f64; 2])> = Vec::new();
        for [down, _, size] in lines {
            // Little of a line is under it.
            let is_out = down - up + 0.1 * size > self.bottom;
            if is_out && !moves.is_empty() && column + 1 < self.count {
                column += 1;
                up = down - self.top - lead * size;
            }
            // As little as the lines may be apart, the one before it is above that.
            moves.push((down - 0.7 * size, [column as f64 * self.step, -up]));
        }
        if column == 0 {
            return;
        }
        for element in elements {
            let down = match element {
                PositionedElement::Text(run) => run.origin.y,
                PositionedElement::MultilingualText(run) => run.origin.y,
                PositionedElement::Line { start, .. } => start.y,
                PositionedElement::FilledRect { rect, .. } | PositionedElement::LinkAnnotation { rect, .. } => {
                    rect.y + rect.height / 2.
                }
                _ => continue,
            };
            let line = moves.partition_point(|(top, _)| *top <= down).max(1) - 1;
            move_by(element, moves[line].1);
        }
    }
}

/// From where to where `element` goes, if it is one with text.
fn across(element: &PositionedElement) -> Option<[f64; 2]> {
    let (from, advances) = match element {
        PositionedElement::Text(run) => (run.origin.x, &run.advances),
        PositionedElement::MultilingualText(run) => (run.origin.x, &run.x_advances),
        _ => return None,
    };
    Some([from, from + advances.iter().sum::<f64>()])
}

fn move_by(element: &mut PositionedElement, [x, y]: [f64; 2]) {
    let moved = |its: &mut Point| {
        *its = Point {
            x: its.x + x,
            y: its.y + y,
        }
    };
    match element {
        PositionedElement::Text(run) => moved(&mut run.origin),
        PositionedElement::MultilingualText(run) => moved(&mut run.origin),
        PositionedElement::Line { start, end, .. } => {
            moved(start);
            moved(end);
        }
        PositionedElement::FilledRect { rect, .. } | PositionedElement::LinkAnnotation { rect, .. } => {
            rect.x += x;
            rect.y += y;
        }
        _ => {}
    }
}

/// `element` of a text that goes down, which is laid out as any other and then turned, with its characters that stay
/// upright turned back.
fn upright(element: PositionedElement) -> Vec<PositionedElement> {
    let run = match element {
        PositionedElement::MultilingualText(run) if run.is_valid() && run.direction != TextDirection::RightToLeft => {
            run
        }
        PositionedElement::Text(run) if run.text.chars().count() == 1 && run.text.chars().all(stays_upright) => {
            let middle = run.origin.x + run.advances.iter().sum::<f64>() / 2.;
            let place = [middle, run.origin.y, run.font_size];
            return vec![turned_back(PositionedElement::Text(run), place)];
        }
        its => return vec![its],
    };
    let characters: Vec<char> = run.logical_text.chars().collect();
    let first = |its: &GlyphCluster| characters[its.char_start as usize];
    let language = run.language.as_deref().unwrap_or_default();
    let is_turned = |its: &GlyphCluster| !is_upright(language, first(its));
    let mut x = run.origin.x;
    (run.clusters.chunk_by(|one, other| is_turned(one) && is_turned(other)))
        .map(|clusters| {
            let (start, end) = (clusters[0], clusters[clusters.len() - 1]);
            let glyphs = start.glyph_start as usize..end.glyph_end as usize;
            let said = start.char_start as usize..end.char_end as usize;
            let mut its = run.clone();
            its.origin.x = x;
            its.glyph_ids = run.glyph_ids[glyphs.clone()].to_vec();
            for (its, all) in [
                (&mut its.x_advances, &run.x_advances),
                (&mut its.y_advances, &run.y_advances),
                (&mut its.x_offsets, &run.x_offsets),
                (&mut its.y_offsets, &run.y_offsets),
            ] {
                *its = all[glyphs.clone()].to_vec();
            }
            x += its.x_advances.iter().sum::<f64>();
            its.clusters = (clusters.iter())
                .map(|cluster| GlyphCluster {
                    glyph_start: cluster.glyph_start - start.glyph_start,
                    glyph_end: cluster.glyph_end - start.glyph_start,
                    char_start: cluster.char_start - start.char_start,
                    char_end: cluster.char_end - start.char_start,
                })
                .collect();
            its.logical_text = characters[said].iter().collect();
            its.source = None;
            if is_turned(&start) {
                return PositionedElement::MultilingualText(its);
            }
            let size = its.font_size;
            let place = [its.origin.x + size / 2., its.origin.y, size];
            // At the top right of its place there, and at the bottom left of it anywhere else.
            if matches!(first(&start), '\u{3001}' | '\u{3002}' | '\u{FF0C}' | '\u{FF0E}') {
                its.origin.x += 0.55 * size;
                its.origin.y -= 0.55 * size;
            }
            turned_back(PositionedElement::MultilingualText(its), place)
        })
        .collect()
}

/// `element`, a character whose middle is at `x` on a line at `y`, as large as `size`.
fn turned_back(element: PositionedElement, [x, y, size]: [f64; 3]) -> PositionedElement {
    PositionedElement::Group(GroupElement {
        // One goes from 0.12 of its size below the line to 0.88 above it.
        transform: Transform::rotate_about(-90., x, y - 0.38 * size),
        clip: None,
        opacity: 1.,
        effects: Vec::new(),
        children: vec![element],
    })
}
