// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What was put on a chart by hand: a text or an arrow, say. PowerPoint keeps that in a part of the chart, with where it is
//! told in shares of how large the chart is.

use std::array::from_fn;

use roxmltree::{Document, Node};
use rpptx::OpcPackage;

use super::xml::{at, brought, child, copied, is, is_on, number, text};

/// The shapes that `drawing`, a part of a chart, has on that, which is as large as `size` and is on the slide `part`. `last`
/// is the last id that something on the slide has.
pub(super) fn shapes(
    package: &mut OpcPackage,
    part: &str,
    drawing: &str,
    size: [f64; 2],
    last: &mut u32,
) -> Option<String> {
    let xml = text(package, drawing)?;
    let document = Document::parse(&xml).ok()?;
    let ids = brought(package, drawing, part);
    let id = |its: &str| ids.get(its).cloned().unwrap_or_default();
    let mut made = String::new();
    for anchor in document.root_element().children() {
        if let Some(place) = place(anchor, size) {
            let shapes = anchor.children().filter_map(|its| shape(its, Some(place), &id, last));
            made.extend(shapes);
        }
    }
    Some(made)
}

/// Where what is in `anchor` is on a chart as large as `size`: its left, its top, its width and its height.
fn place(anchor: Node, size: [f64; 2]) -> Option<[f64; 4]> {
    let spot = |name: &str| {
        let its = child(anchor, name)?;
        let share = |name: &str| child(its, name)?.text()?.trim().parse::<f64>().ok();
        Some([share("x")? * size[0], share("y")? * size[1]])
    };
    let from = spot("from")?;
    let its = if let Some(its) = child(anchor, "ext") {
        [number(its, "cx")?, number(its, "cy")?]
    } else {
        let to = spot("to")?;
        from_fn(|at| to[at] - from[at])
    };
    // No slide is as large, and rpptx opens none with a number that is not one.
    let is_one = |its: &f64| its.abs() < 1e9;
    let place = [from[0], from[1], its[0].max(0.), its[1].max(0.)];
    place.iter().all(is_one).then_some(place)
}

/// `node` as a slide has it, if it is something that is drawn: in `place`, or where it tells that it is in its group.
fn shape(node: Node, place: Option<[f64; 4]>, id: &dyn Fn(&str) -> String, last: &mut u32) -> Option<String> {
    let (names, properties) = match node.tag_name().name() {
        "sp" => ("nvSpPr", "spPr"),
        "cxnSp" => ("nvCxnSpPr", "spPr"),
        "pic" => ("nvPicPr", "spPr"),
        "grpSp" => ("nvGrpSpPr", "grpSpPr"),
        // One of which there is another kind for what does not know it.
        "AlternateContent" => {
            let kinds = ["Fallback", "Choice"].into_iter();
            let mut its = kinds
                .filter_map(|name| child(node, name))
                .flat_map(|its| its.children());
            return its.find_map(|its| shape(its, place, id, last));
        }
        _ => return None,
    };
    if is_on(at(node, &[names, "cNvPr"]).and_then(|its| its.attribute("hidden"))) {
        return None;
    }
    let properties = child(node, properties)?;
    let own = child(properties, "xfrm");
    let place = place.map_or_else(
        || own.map(|its| copied(its, id)).unwrap_or_default(),
        |place| placed(own, place, id),
    );
    let looks = properties.children().filter(|its| !is(*its, "xfrm"));
    let looks: String = looks.map(|its| copied(its, id)).collect();
    let of = |name: &str| child(node, name).map(|its| copied(its, id)).unwrap_or_default();
    *last += 1;
    let name = format!(r#"<p:cNvPr id="{last}" name=""/>"#);
    Some(match node.tag_name().name() {
        "pic" => format!(
            "<p:pic><p:nvPicPr>{name}<p:cNvPicPr/><p:nvPr/></p:nvPicPr>{}<p:spPr>{place}{looks}</p:spPr></p:pic>",
            of("blipFill")
        ),
        "grpSp" => {
            let shapes = node.children().filter_map(|its| shape(its, None, id, last));
            let shapes: String = shapes.collect();
            format!(
                "<p:grpSp><p:nvGrpSpPr>{name}<p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr>{place}{looks}</p:grpSpPr>{shapes}</p:grpSp>"
            )
        }
        // A line that joins two others is one as any other.
        _ => format!(
            "<p:sp><p:nvSpPr>{name}<p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr>{place}{looks}</p:spPr>{}{}</p:sp>",
            of("style"),
            of("txBody")
        ),
    })
}

/// How something is in `place` that has `own` for that: it may be turned, and a group tells there how large what is in it is.
fn placed(own: Option<Node>, place: [f64; 4], id: &dyn Fn(&str) -> String) -> String {
    let [mut left, mut top, mut width, mut height] = place;
    // The place is that of what is seen of it, where it lies on its side.
    let turned = own.and_then(|its| number(its, "rot")).unwrap_or(0.) / 60_000.;
    if (45. ..135.).contains(&turned.rem_euclid(180.)) {
        left += (width - height) / 2.;
        top += (height - width) / 2.;
        (width, height) = (height, width);
    }
    let way = ["rot", "flipH", "flipV"].into_iter();
    let way = way.filter_map(|name| Some(format!(r#" {name}="{}""#, own?.attribute(name)?)));
    let way: String = way.collect();
    let inside = ["chOff", "chExt"].into_iter().filter_map(|name| child(own?, name));
    let inside: String = inside.map(|its| copied(its, id)).collect();
    format!(
        r#"<a:xfrm{way}><a:off x="{left:.0}" y="{top:.0}"/><a:ext cx="{width:.0}" cy="{height:.0}"/>{inside}</a:xfrm>"#
    )
}
