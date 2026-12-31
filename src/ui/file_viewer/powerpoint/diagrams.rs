// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The diagrams on a slide, which PowerPoint calls SmartArt. rpptx lays few kinds of them out, and draws a frame alone in
//! the place of any other. PowerPoint leaves in the file the shapes that it drew each with: those are put on the slide, with
//! what it tells elsewhere of the color of their text and of what is behind them.

use std::fmt::Write;

use roxmltree::{Document, Node};
use rpptx::OpcPackage;

use super::xml::{R, at, brought, called, child, children, copied, fill_in, in_place_of, is, number, text};

/// The shapes of the diagram that `frame` on the slide `part` has, if it has one. `last` is the last id that something on
/// the slide has.
pub(super) fn shapes(package: &mut OpcPackage, part: &str, frame: Node, last: &mut u32) -> Option<String> {
    let parts = at(frame, &["graphic", "graphicData", "relIds"])?;
    let model = called(package, part, parts.attribute((R, "dm"))?)?;
    let data = text(package, &model)?;
    let data = Document::parse(&data).ok()?;
    let colors = parts.attribute((R, "cs")).and_then(|its| called(package, part, its));
    let colors = colors.and_then(|its| text(package, &its));
    let colors = colors.as_deref().and_then(|its| Document::parse(its).ok());
    let drawn = data.descendants().find(|node| is(*node, "dataModelExt"))?;
    let drawn = called(package, part, drawn.attribute("relId")?)?;
    let xml = text(package, &drawn)?;
    let document = Document::parse(&xml).ok()?;
    let tree = child(document.root_element(), "spTree")?;
    let ids = brought(package, &drawn, part);
    let id = |its: &str| ids.get(its).cloned().unwrap_or_default();

    let mut shapes = behind(package, part, &model, &data, frame, last).unwrap_or_default();
    for shape in children(tree, "sp") {
        let Some(looks) = child(shape, "spPr") else {
            continue;
        };
        let style = child(shape, "style").map(|its| copied(its, &id)).unwrap_or_default();
        let color = colors.as_ref().and_then(|its| color_of_text(shape, &data, its));
        let style = color.and_then(|its| with_color(&style, &its)).unwrap_or(style);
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

/// A shape as large as `frame` with the fill and the line that the diagram of `data`, the part `model`, has as a whole.
fn behind(
    package: &mut OpcPackage,
    part: &str,
    model: &str,
    data: &Document,
    frame: Node,
    last: &mut u32,
) -> Option<String> {
    let root = data.root_element();
    let fill = child(root, "bg").and_then(fill_in);
    let line = at(root, &["whole", "ln"]);
    if fill.is_none() && line.is_none() {
        return None;
    }
    let ids = brought(package, model, part);
    let made = |its: Option<Node>, none: &str| {
        let its = its.map(|its| copied(its, &|id| ids.get(id).cloned().unwrap_or_default()));
        its.unwrap_or_else(|| none.to_owned())
    };
    let [fill, line] = [made(fill, "<a:noFill/>"), made(line, "<a:ln><a:noFill/></a:ln>")];
    let size = copied(at(frame, &["xfrm", "ext"])?, &|id| id.to_owned());
    *last += 1;
    Some(format!(
        r#"<p:sp><p:nvSpPr><p:cNvPr id="{last}" name=""/><p:cNvSpPr/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x="0" y="0"/>{size}</a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom>{fill}{line}</p:spPr></p:sp>"#
    ))
}

/// The color that `colors` has for the text of `shape`, by what `data` calls that. What the shapes themselves have is the
/// color of their style: white, also on what `colors` has white.
fn color_of_text(shape: Node, data: &Document, colors: &Document) -> Option<String> {
    let its = shape.attribute("modelId")?;
    let mut points = data.descendants().filter(|its| is(*its, "pt"));
    let point = child(points.find(|other| other.attribute("modelId") == Some(its))?, "prSet")?;
    // One with a style that was chosen for it alone has the color of that.
    if child(point, "style").is_some() {
        return None;
    }
    let label = point.attribute("presStyleLbl")?;
    let mut labels = children(colors.root_element(), "styleLbl");
    let label = labels.find(|its| its.attribute("name") == Some(label))?;
    let its: Vec<Node> = child(label, "txFillClrLst")?
        .children()
        .filter(Node::is_element)
        .collect();
    let at = number(point, "presStyleIdx").unwrap_or(0.) as usize;
    let color = its.get(at % its.len().max(1))?;
    Some(copied(*color, &|id| id.to_owned()))
}

/// `style`, one that is [`copied`], with `color` as that of a text.
fn with_color(style: &str, color: &str) -> Option<String> {
    let from = style.find("<a:fontRef")?;
    let from = from + style[from..].find('>')? + 1;
    let to = from + style[from..].find("</a:fontRef>")?;
    Some(format!("{}{color}{}", &style[..from], &style[to..]))
}
