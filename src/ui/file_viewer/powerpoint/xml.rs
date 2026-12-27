// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Reading the parts of a pptx, and writing something else in the place of what is in them (`rewrites.rs`).

use std::cmp::Reverse;
use std::collections::{BTreeSet, HashMap};
use std::fmt::Write;
use std::iter::successors;
use std::ops::Range;

use roxmltree::{Document, Node};
use rpptx::OpcPackage;

pub(super) const A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
const P: &str = "http://schemas.openxmlformats.org/presentationml/2006/main";
/// How the shapes of a diagram are written, which is as those of a slide are.
const DSP: &str = "http://schemas.microsoft.com/office/drawing/2008/diagram";
/// The same, of those that are on a chart.
const CDR: &str = "http://schemas.openxmlformats.org/drawingml/2006/chartDrawing";
pub(super) const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
/// The kind of relationship that a part has with a picture on it.
pub(super) const IMAGE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image";

/// The kinds of parts with something on them that is drawn.
pub(super) const SLIDES: [&str; 3] = [".slide+xml", ".slideLayout+xml", ".slideMaster+xml"];

/// What to write in a part, and in the place of what.
pub(super) type Edits = Vec<(Range<usize>, String)>;

/// Writes what `edits` gives for `part` in it.
pub(super) fn edit(
    package: &mut OpcPackage,
    part: &str,
    edits: impl FnOnce(&mut OpcPackage, &str, &Document) -> Edits,
) {
    let Some(xml) = text(package, part) else {
        return;
    };
    let Ok(document) = Document::parse(&xml) else {
        return;
    };
    let edits = edits(package, &xml, &document);
    if !edits.is_empty() {
        package.set_part(part, edited(&xml, edits).into_bytes());
    }
}

/// `xml` after `edits`: of one in another, the outer one alone.
pub(super) fn edited(xml: &str, mut edits: Edits) -> String {
    edits.sort_by_key(|(range, _)| (range.start, Reverse(range.end)));
    let mut made = String::with_capacity(xml.len());
    let mut from = 0;
    for (range, its) in edits {
        if range.start >= from {
            made += &xml[from..range.start];
            made += &its;
            from = range.end;
        }
    }
    made + &xml[from..]
}

pub(super) fn is(node: Node, name: &str) -> bool {
    node.is_element() && node.tag_name().name() == name
}

pub(super) fn children<'a, 'i: 'a>(node: Node<'a, 'i>, name: &str) -> impl Iterator<Item = Node<'a, 'i>> {
    node.children().filter(move |child| is(*child, name))
}

pub(super) fn child<'a, 'i: 'a>(node: Node<'a, 'i>, name: &str) -> Option<Node<'a, 'i>> {
    node.children().find(|child| is(*child, name))
}

/// What is at the end of `names`, each a child of the one before it.
pub(super) fn at<'a, 'i: 'a>(node: Node<'a, 'i>, names: &[&str]) -> Option<Node<'a, 'i>> {
    names.iter().try_fold(node, |node, name| child(node, name))
}

/// The first child of `node` that is called one of `names`.
pub(super) fn one_of<'a, 'i: 'a>(node: Node<'a, 'i>, names: &[&str]) -> Option<Node<'a, 'i>> {
    node.children().find(|its| names.contains(&its.tag_name().name()))
}

/// The fill that `node` has of its own.
pub(super) fn fill_in<'a, 'i: 'a>(node: Node<'a, 'i>) -> Option<Node<'a, 'i>> {
    one_of(node, &["noFill", "solidFill", "gradFill", "blipFill", "pattFill"])
}

/// The last id that something on the slide `document` has. Some have the last that there can be: those of what is put there
/// are from the middle on.
pub(super) fn last_id(document: &Document) -> u32 {
    let ids = document.descendants().filter(|node| is(*node, "cNvPr"));
    let last = ids.filter_map(|node| number(node, "id")).fold(0., f64::max);
    last.min(f64::from(u32::MAX / 2)) as u32
}

/// The number that the attribute `name` of `node` is.
pub(super) fn number(node: Node, name: &str) -> Option<f64> {
    let its: f64 = node.attribute(name)?.trim().parse().ok()?;
    its.is_finite().then_some(its)
}

/// The `val` of the child `name` of `node`.
pub(super) fn val<'a, 'i: 'a>(node: Node<'a, 'i>, name: &str) -> Option<&'a str> {
    child(node, name)?.attribute("val")
}

/// Whether `value` is 「true」, in either of the two ways that is written.
pub(super) fn is_on(value: Option<&str>) -> bool {
    matches!(value, Some("1" | "true"))
}

/// Whether the child `name` of `node` is on, as one that does not say is: python-pptx writes `<c:delete/>`.
pub(super) fn is_set(node: Node, name: &str) -> bool {
    child(node, name).is_some_and(|its| !matches!(its.attribute("val"), Some("0" | "false")))
}

/// Whether something is written in `node`.
pub(super) fn has_text(node: Node) -> bool {
    let mut texts = node.descendants().filter(|its| is(*its, "t"));
    texts.any(|its| its.text().is_some_and(|its| !its.is_empty()))
}

pub(super) fn escaped(text: &str) -> String {
    let mut made = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => made += "&amp;",
            '<' => made += "&lt;",
            '>' => made += "&gt;",
            '"' => made += "&quot;",
            _ => made.push(character),
        }
    }
    made
}

/// `node` with the prefixes of [`NAMESPACES`], whatever they are where it is from, and without its extensions: `id` gives
/// what each of the ids in it is called.
pub(super) fn copied(node: Node, id: &dyn Fn(&str) -> String) -> String {
    let mut made = String::new();
    copy(node, id, &mut made);
    made
}

fn copy(node: Node, id: &dyn Fn(&str) -> String, made: &mut String) {
    if node.is_text() {
        *made += &escaped(node.text().unwrap_or_default());
    }
    let prefix = match node.tag_name().namespace() {
        Some(A) => "a",
        Some(P | DSP | CDR) => "p",
        _ => return,
    };
    let name = node.tag_name().name();
    if name == "extLst" {
        return;
    }
    let _ = write!(made, "<{prefix}:{name}");
    for attribute in node.attributes() {
        let name = attribute.name();
        let _ = match attribute.namespace() {
            None => write!(made, " {name}=\"{}\"", escaped(attribute.value())),
            Some(R) => write!(made, " r:{name}=\"{}\"", escaped(&id(attribute.value()))),
            Some(_) => Ok(()),
        };
    }
    *made += ">";
    for child in node.children() {
        copy(child, id, made);
    }
    let _ = write!(made, "</{prefix}:{name}>");
}

/// `made`, one element that is [`copied`], with what its prefixes are told in it.
pub(super) fn alone(made: &str) -> String {
    made.replacen('>', &format!(" {NAMESPACES}>"), 1)
}

/// What the element around something [`copied`] has.
pub(super) const NAMESPACES: &str = r#"xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships""#;

/// Whether what has its place in `place` lies on its side.
pub(super) fn is_on_side(place: Node) -> bool {
    let turned = number(place, "rot").unwrap_or(0.) / 60_000.;
    (45. ..135.).contains(&turned.rem_euclid(180.))
}

/// How many times as wide, and as high, as `node` says it is the groups that it is in make it.
pub(super) fn scale_of(node: Node) -> [f64; 2] {
    let mut scale = [1.; 2];
    let mut sides = ["cx", "cy"];
    for group in node.ancestors().filter(|its| is(*its, "grpSp")) {
        let Some(place) = at(group, &["grpSpPr", "xfrm"]) else {
            continue;
        };
        if let Some((made, inside)) = child(place, "ext").zip(child(place, "chExt")) {
            for (scale, side) in scale.iter_mut().zip(sides) {
                let sides = number(made, side).zip(number(inside, side));
                *scale *= sides.filter(|(_, its)| *its > 0.).map_or(1., |(made, its)| made / its);
            }
        }
        if is_on_side(place) {
            sides.reverse();
        }
    }
    scale
}

/// `shapes`, placed from the top left of `frame`, as a group in the place of it. They are told in a size that is `scale` times
/// the one that `frame` says it has.
pub(super) fn in_place_of(frame: Node, scale: [f64; 2], shapes: &str) -> Option<String> {
    let place = child(frame, "xfrm")?;
    let size = child(place, "ext")?;
    let [width, height] = [number(size, "cx")? * scale[0], number(size, "cy")? * scale[1]];
    let its_own = |id: &str| id.to_owned();
    let [name, from, size] =
        [at(frame, &["nvGraphicFramePr", "cNvPr"])?, child(place, "off")?, size].map(|node| copied(node, &its_own));
    Some(format!(
        r#"<p:grpSp {NAMESPACES}><p:nvGrpSpPr>{name}<p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr><a:xfrm>{from}{size}<a:chOff x="0" y="0"/><a:chExt cx="{width:.0}" cy="{height:.0}"/></a:xfrm></p:grpSpPr>{shapes}</p:grpSp>"#
    ))
}

/// Gives the slide `to` the pictures and the links that `part` has: what `to` calls each of them, by what `part` does.
pub(super) fn brought(package: &mut OpcPackage, part: &str, to: &str) -> HashMap<String, String> {
    let its = package.get_part_rels(part).cloned().unwrap_or_default();
    let of_slide = package.get_or_create_part_rels(to);
    let is_on_it = |kind: &str| kind.ends_with("/image") || kind.ends_with("/hyperlink");
    (its.items.into_iter().filter(|its| is_on_it(&its.rel_type)))
        .map(|its| {
            let id = if its.target_mode.as_deref() == Some("External") {
                of_slide.add_external(&its.rel_type, &its.target)
            } else {
                of_slide.add(&its.rel_type, &OpcPackage::resolve_rel_target(part, &its.target))
            };
            (its.id, id)
        })
        .collect()
}

/// Writes `made` in `node`, a part of `xml`, before the first in it whose name `comes_after` it.
pub(super) fn written_in(
    xml: &str,
    node: Node,
    made: &str,
    comes_after: impl Fn(&str) -> bool,
) -> Option<(Range<usize>, String)> {
    let mut children = node.children().filter(Node::is_element);
    if let Some(its) = children.find(|its| comes_after(its.tag_name().name())) {
        let at = its.range().start;
        return Some((at..at, made.to_owned()));
    }
    let Range { start, end } = node.range();
    if xml[start..end].ends_with("/>") {
        let name = format!("{}{}", prefix(xml, node), node.tag_name().name());
        return Some((end - 2..end, format!(">{made}</{name}>")));
    }
    let at = start + xml[start..end].rfind("</")?;
    Some((at..at, made.to_owned()))
}

/// Writes `value` as the attribute `name` of `node`, a part of `xml`.
pub(super) fn set(xml: &str, node: Node, name: &str, value: &str) -> (Range<usize>, String) {
    if let Some(its) = node.attribute_node(name) {
        return (its.range_value(), value.to_owned());
    }
    let at = node.range().start + 1 + prefix(xml, node).len() + node.tag_name().name().len();
    (at..at, format!(r#" {name}="{value}""#))
}

/// What is before the name of `node` in the `xml` it is in: 「a:」, most often.
pub(super) fn prefix<'x>(xml: &'x str, node: Node) -> &'x str {
    let name = &xml[node.range().start + 1..];
    let end = name.find([' ', '/', '>', '\t', '\r', '\n']).unwrap_or(name.len());
    name[..end].find(':').map_or("", |colon| &name[..=colon])
}

pub(super) fn text(package: &OpcPackage, part: &str) -> Option<String> {
    String::from_utf8(package.get_part(part)?.to_vec()).ok()
}

/// The parts of `package` of one of `kinds`, each the end of what its content is called.
pub(super) fn parts_of(package: &OpcPackage, kinds: &[&str]) -> BTreeSet<String> {
    let is_of = |part: &&String| {
        let its = package.content_types.content_type_for(part);
        its.is_some_and(|its| kinds.iter().any(|kind| its.ends_with(kind)))
    };
    package.parts.keys().filter(is_of).cloned().collect()
}

/// The part that `part` calls `id`.
pub(super) fn called(package: &OpcPackage, part: &str, id: &str) -> Option<String> {
    let its = package.get_part_rels(part)?.get_by_id(id)?;
    Some(OpcPackage::resolve_rel_target(part, &its.target))
}

/// `part` and what it is made after, as far as its theme: of a slide, its layout and its master.
pub(super) fn from_theme(package: &OpcPackage, part: &str) -> Vec<String> {
    let after = |part: &String| {
        let its = package.get_part_rels(part)?;
        // A master has its layouts too.
        let kinds = ["/theme", "/slideMaster", "/slideLayout"];
        let its = (kinds.iter()).find_map(|kind| its.items.iter().find(|its| its.rel_type.ends_with(kind)))?;
        Some(OpcPackage::resolve_rel_target(part, &its.target))
    };
    successors(Some(part.to_owned()), after).take(4).collect()
}
