// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The diagrams on a slide, which PowerPoint calls SmartArt. rpptx lays few kinds of them out, and draws a frame alone in
//! the place of any other. PowerPoint leaves in the file the shapes that it drew each with: those are put on the slide.

use std::fmt::Write;

use roxmltree::{Document, Node};
use rpptx::OpcPackage;

use super::xml::{R, at, brought, called, child, children, copied, in_place_of, is, number, text};

/// The shapes of the diagram that `frame` on the slide `part` has, if it has one. `last` is the last id that something on
/// the slide has.
pub(super) fn shapes(package: &mut OpcPackage, part: &str, frame: Node, last: &mut u32) -> Option<String> {
    let parts = at(frame, &["graphic", "graphicData", "relIds"])?;
    let data = text(package, &called(package, part, parts.attribute((R, "dm"))?)?)?;
    let data = Document::parse(&data).ok()?;
    let drawn = data.descendants().find(|node| is(*node, "dataModelExt"))?;
    let drawn = called(package, part, drawn.attribute("relId")?)?;
    let xml = text(package, &drawn)?;
    let document = Document::parse(&xml).ok()?;
    let tree = child(document.root_element(), "spTree")?;
    let ids = brought(package, &drawn, part);
    let id = |its: &str| ids.get(its).cloned().unwrap_or_default();

    let mut shapes = String::new();
    for shape in children(tree, "sp") {
        let Some(looks) = child(shape, "spPr") else {
            continue;
        };
        let style = child(shape, "style").map(|its| copied(its, &id)).unwrap_or_default();
        *last += 1;
        let _ = write!(
            shapes,
            r#"<p:sp><p:nvSpPr><p:cNvPr id="{last}" name=""/><p:cNvSpPr/><p:nvPr/></p:nvSpPr>{}{style}</p:sp>"#,
            copied(looks, &id)
        );

        // The text has a place of its own, and is turned from the way its shape is.
        let Some((said, place)) = child(shape, "txBody").zip(child(shape, "txXfrm")) else {
            continue;
        };
        if !said.descendants().any(|node| is(node, "t")) {
            continue;
        }
        let turned = [Some(place), child(looks, "xfrm")];
        let turned: f64 = turned.into_iter().flatten().filter_map(|its| number(its, "rot")).sum();
        let [from, size] = ["off", "ext"].map(|its| child(place, its).map(|its| copied(its, &id)).unwrap_or_default());
        *last += 1;
        let _ = write!(
            shapes,
            r#"<p:sp><p:nvSpPr><p:cNvPr id="{last}" name=""/><p:cNvSpPr txBox="1"/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm rot="{turned:.0}">{from}{size}</a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:noFill/><a:ln><a:noFill/></a:ln><a:effectLst/></p:spPr>{style}{}</p:sp>"#,
            copied(said, &id)
        );
    }
    in_place_of(frame, [1.; 2], &shapes)
}
