// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What is behind the slides of a pptx, where rpptx does not look for it (`rewrites.rs`).

use std::fmt::Write;
use std::iter;

use roxmltree::{Document, Node};
use rpptx::OpcPackage;

use super::colors::Colors;
use super::pictures::edges;
use super::xml::{
    Edits, IMAGE, NAMESPACES, R, at, called, child, copied, fill_in, from_theme, is, is_on, number, text, written_in,
};

/// The picture that the theme has behind the slide `part`, as one of its own: rpptx does not look for those of a theme.
pub(super) fn behind(package: &mut OpcPackage, part: &str, document: &Document) -> Edits {
    let background = at(document.root_element(), &["cSld", "bg", "bgRef"]);
    let made = background.and_then(|its| Some((its.range(), picture_behind(package, part, its)?)));
    made.into_iter().collect()
}

fn picture_behind(package: &mut OpcPackage, part: &str, background: Node) -> Option<String> {
    let style = (number(background, "idx")? as usize).checked_sub(1001)?;
    let theme = from_theme(package, part).pop()?;
    let xml = text(package, &theme)?;
    let styles = Document::parse(&xml).ok()?;
    let styles = at(styles.root_element(), &["themeElements", "fmtScheme", "bgFillStyleLst"])?;
    let fill = styles.children().filter(Node::is_element).nth(style)?;
    let blip = child(fill, "blip")?;
    let picture = called(package, &theme, blip.attribute((R, "embed"))?)?;

    let colors = Colors::of(package, part);
    let of_slide = background.first_element_child().and_then(|its| colors.color(its, None));
    let mut two_colors = String::new();
    for its in child(blip, "duotone")
        .into_iter()
        .flat_map(|its| its.children())
        .filter(Node::is_element)
    {
        let _ = write!(two_colors, r#"<a:srgbClr val="{}"/>"#, colors.color(its, of_slide)?);
    }
    if !two_colors.is_empty() {
        two_colors = format!("<a:duotone>{two_colors}</a:duotone>");
    }
    let as_it_is = |id: &str| id.to_owned();
    let fades = child(blip, "alphaModFix")
        .map(|its| copied(its, &as_it_is))
        .unwrap_or_default();
    let placed: String = (fill.children().filter(|its| !is(*its, "blip")))
        .map(|its| copied(its, &as_it_is))
        .collect();
    let id = package.get_or_create_part_rels(part).add(IMAGE, &picture);
    Some(format!(
        r#"<p:bgPr {NAMESPACES}><a:blipFill><a:blip r:embed="{id}">{two_colors}{fades}</a:blip>{placed}</a:blipFill><a:effectLst/></p:bgPr>"#
    ))
}

/// Fills the shapes of `document`, the `part` of `xml`, that show what is behind their slide with that: rpptx has them in
/// the color of their style. `after` is what `part` is made after, and `styles` is what is in those.
pub(super) fn in_shapes(
    package: &mut OpcPackage,
    part: &str,
    xml: &str,
    document: &Document,
    after: &[String],
    styles: &[Document],
) -> Edits {
    let others = after.iter().map(String::as_str).zip(styles);
    let background = iter::once((part, document))
        .chain(others)
        .find_map(|(from, its)| Some((from, at(its.root_element(), &["cSld", "bg"])?)));
    let slide = styles.iter().find_map(|its| {
        let size = child(its.root_element(), "sldSz")?;
        Some([number(size, "cx")?, number(size, "cy")?])
    });
    let mut edits = Edits::new();
    let shows_it = |shape: &Node| is(*shape, "sp") && is_on(shape.attribute("useBgFill"));
    for shape in document.descendants().filter(shows_it) {
        let Some(properties) = child(shape, "spPr").filter(|its| fill_in(*its).is_none()) else {
            continue;
        };
        // One of the theme's is told in the same way in the style of a shape.
        if let Some(its) = background.and_then(|(_, its)| child(its, "bgRef")) {
            let color: String = (its.children().filter(Node::is_element))
                .map(|its| copied(its, &|id| id.to_owned()))
                .collect();
            // The first of those behind a slide is 1001, and 1000 is none of them.
            let index = its.attribute("idx").filter(|its| *its != "1000").unwrap_or("0");
            let made = format!(r#"<a:fillRef {NAMESPACES} idx="{index}">{color}</a:fillRef>"#);
            if let Some(its) = at(shape, &["style", "fillRef"]) {
                edits.push((its.range(), made));
            } else {
                let [before, after] = [
                    r#"<a:lnRef idx="0"/>"#,
                    r#"<a:effectRef idx="0"/><a:fontRef idx="none"/>"#,
                ];
                let end = properties.range().end;
                let style = format!("<p:style {NAMESPACES}>{before}{made}{after}</p:style>");
                edits.push((end..end, style));
            }
            continue;
        }
        let made = background.and_then(|(from, its)| {
            let fill = fill_in(child(its, "bgPr")?)?;
            if is(fill, "blipFill") {
                return picture_in(package, part, shape, from, fill, slide);
            }
            Some(copied(fill, &|id| id.to_owned()))
        });
        let made = made.unwrap_or_else(|| r#"<a:solidFill><a:schemeClr val="bg1"/></a:solidFill>"#.to_owned());
        let made = made.replacen('>', &format!(" {NAMESPACES}>"), 1);
        let comes_after = |name: &str| !["xfrm", "custGeom", "prstGeom"].contains(&name);
        edits.extend(written_in(xml, properties, &made, comes_after));
    }
    edits
}

/// What there is in the place of `shape`, on `part`, of the picture that `fill` of the part `from` has behind a slide as
/// large as `slide`.
fn picture_in(
    package: &mut OpcPackage,
    part: &str,
    shape: Node,
    from: &str,
    fill: Node,
    slide: Option<[f64; 2]>,
) -> Option<String> {
    let picture = called(package, from, child(fill, "blip")?.attribute((R, "embed"))?)?;
    let id = package.get_or_create_part_rels(part).add(IMAGE, &picture);
    let made = copied(fill, &|_| id.clone());

    // One in a group is placed in the measures of that.
    let is_on_slide = shape.parent().is_some_and(|its| is(its, "spTree"));
    let place = at(shape, &["spPr", "xfrm"]).filter(|_| is_on_slide).and_then(|its| {
        let [from, size] = [child(its, "off")?, child(its, "ext")?];
        let across = [number(from, "x")?, number(size, "cx").filter(|its| *its > 0.)?];
        let down = [number(from, "y")?, number(size, "cy").filter(|its| *its > 0.)?];
        Some([across, down])
    });
    let (Some(stretch), Some(slide), Some(place)) = (child(fill, "stretch"), slide, place) else {
        return Some(made);
    };
    let its = edges(child(stretch, "fillRect"));
    let [[left, right], [top, bottom]] = [0, 1].map(|at| {
        let [from, size] = place[at];
        let before = its[at] * slide[at] - from;
        let after = from + size - (1. - its[at + 2]) * slide[at];
        [before, after].map(|its| its / size * 100_000.)
    });
    let told =
        format!(r#"<a:stretch><a:fillRect l="{left:.0}" t="{top:.0}" r="{right:.0}" b="{bottom:.0}"/></a:stretch>"#);
    Some(made.replace(&copied(stretch, &|id| id.to_owned()), &told))
}
