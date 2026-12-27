// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What rpptx does not do with a text once it has made the lines of it: going on in the next one of its columns, and
//! having the characters of East Asia upright where it goes down. Such a text is marked before rpptx has it, at the end of
//! its language, which rpptx hands on with what it lays out.

use std::iter;
use std::mem::take;
use std::sync::Arc;

use oxml_layout::font::{UPRIGHT, stays_upright};
use oxml_layout::{GlyphCluster, GroupElement, LayoutResult, Point, PositionedElement, TextDirection, Transform};
use roxmltree::{Document, Node};

use super::rewrites::of_place;
use super::xml::{Edits, at, child, escaped, is, number, prefix, set, written_in};

/// How the language of a text in columns ends, before which of [`Texts`] they are.
const COLUMNS: &str = "-x-columns-";

/// The columns of each text that has more than one.
#[derive(Default)]
pub(super) struct Texts(Vec<Columns>);

/// How many columns a text has, how far each is from the one before it, and where they start and end, from the top of
/// their shape: in points.
struct Columns {
    count: usize,
    step: f64,
    top: f64,
    bottom: f64,
}

impl Texts {
    /// Marks those in `document`, the part of `xml`, which may be in the places that `styles` have for them.
    pub(super) fn marked(&mut self, xml: &str, document: &Document, styles: &[Document]) -> Edits {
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
            edits.extend(of_cell.map(|way| set(xml, properties, "vert", way)));
            let mark = match of_cell.or_else(|| told("vert")).unwrap_or("horz") {
                "eaVert" => UPRIGHT.to_owned(),
                "horz" => {
                    let Some((columns, right)) = Columns::of(&shapes, told) else {
                        continue;
                    };
                    edits.push(set(xml, properties, "rIns", &format!("{right:.0}")));
                    self.0.push(columns);
                    format!("{COLUMNS}{}", self.0.len() - 1)
                }
                _ => continue,
            };
            for run in body.descendants().filter(|its| is(*its, "r") || is(*its, "fld")) {
                if let Some(its) = child(run, "rPr") {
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

    /// Does for those in `layout` what rpptx does not.
    pub(super) fn put_right(&self, layout: &mut LayoutResult) {
        for page in &mut layout.pages {
            self.put_right_among(&mut Arc::make_mut(page).elements);
        }
    }

    fn put_right_among(&self, elements: &mut Vec<PositionedElement>) {
        for element in elements.iter_mut() {
            match element {
                PositionedElement::Group(group) => self.put_right_among(&mut group.children),
                PositionedElement::MarkedContent { children, .. } => self.put_right_among(children),
                _ => {}
            }
        }
        // All of a text is in one group, and nothing of another.
        let mark = elements.iter().find_map(|element| {
            let PositionedElement::MultilingualText(run) = element else {
                return None;
            };
            let language = run.language.as_deref()?;
            Some(&language[language.rfind("-x-")?..])
        });
        let Some(mark) = mark else {
            return;
        };
        if mark == UPRIGHT {
            *elements = take(elements).into_iter().flat_map(upright).collect();
        } else if let Some(at) = mark.strip_prefix(COLUMNS).and_then(|its| its.parse::<usize>().ok())
            && let Some(columns) = self.0.get(at)
        {
            columns.fill(elements);
        }
    }
}

impl Columns {
    /// Those of the text of the first of `shapes`, the others of which are the places it is in, and how far from the
    /// right of it the first of them ends. `told` gives what its properties do.
    fn of<'a>(shapes: &[Node], told: impl Fn(&str) -> Option<&'a str>) -> Option<(Self, f64)> {
        const POINT: f64 = 12_700.;
        let of_body = |name: &str, or: f64| {
            let its = told(name).and_then(|its| its.trim().parse().ok());
            its.filter(|its: &f64| its.is_finite()).unwrap_or(or)
        };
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

        let size = |place: Node, name: &str| {
            let its = child(place, name)?;
            Some([number(its, "cx")?, number(its, "cy")?])
        };
        let mut places = shapes.iter().filter_map(|its| at(*its, &["spPr", "xfrm"]));
        let [mut width, mut height] = places.find_map(|its| size(its, "ext"))?;
        for group in shapes[0].ancestors().filter(|its| is(*its, "grpSp")) {
            let place = at(group, &["grpSpPr", "xfrm"]);
            let sizes = place.and_then(|its| size(its, "ext").zip(size(its, "chExt")));
            if let Some(([across, down], [of_width, of_height])) = sizes
                && of_width > 0.
                && of_height > 0.
            {
                width *= across / of_width;
                height *= down / of_height;
            }
        }
        let [left, right] = ["lIns", "rIns"].map(|name| of_body(name, 91_440.));
        let [top, bottom] = ["tIns", "bIns"].map(|name| of_body(name, 45_720.));
        let between = of_body("spcCol", 0.).max(0.);
        let each = (width - left - right - between * (count - 1.)) / count;
        let columns = Self {
            count: count as usize,
            step: (each + between) / POINT,
            top: top / POINT,
            bottom: (height - bottom) / POINT,
        };
        (each >= POINT).then_some((columns, width - left - each))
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
            moves.push((down - 0.9 * size, [column as f64 * self.step, -up]));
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
    let is_turned = |its: &GlyphCluster| !stays_upright(first(its));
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
            if matches!(first(&start), '、' | '。' | '，' | '．') {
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
