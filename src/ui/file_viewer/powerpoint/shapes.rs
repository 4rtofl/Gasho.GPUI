// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The shapes that rpptx does not draw as a slide has them (`rewrites.rs`): those whose looks are told where their layout has
//! a place for them, and those with parts that have a fill or a line alone.

use std::fmt::Write;

use oxml_drawing::geometry::{CT_PresetGeometry2D, EvaluatedPathCommand};
use roxmltree::{Document, Node};
use rpptx::OpcPackage;

use super::rewrites::of_place;
use super::xml::{
    Edits, NAMESPACES, alone, at, brought, child, children, copied, fill_in, has_text, is, is_on, number, written_in,
};

/// What a shape may have of its looks, in their order: its form, its fill, its line and its shadow.
const LOOKS: [&[&str]; 4] = [
    &["custGeom", "prstGeom"],
    &["noFill", "solidFill", "gradFill", "blipFill", "pattFill", "grpFill"],
    &["ln"],
    &["effectLst", "effectDag"],
];

/// Gives the shapes of `document`, the slide `part` of `xml`, the looks that they have none of but that the places they are
/// in have in what the slide is made after: `after`, with `styles` in them. rpptx looks there for where they are, and for how
/// their text is.
pub(super) fn in_places(
    package: &mut OpcPackage,
    part: &str,
    xml: &str,
    document: &Document,
    after: &[String],
    styles: &[Document],
) -> Edits {
    let mut edits = Edits::new();
    if !is(document.root_element(), "sld") {
        return edits;
    }
    for shape in document.descendants().filter(Node::is_element) {
        let place = ["nvSpPr", "nvPicPr"].map(|its| at(shape, &[its, "nvPr", "ph"]));
        let place = place.into_iter().flatten().next();
        let Some((place, properties)) = place.zip(child(shape, "spPr")) else {
            continue;
        };
        // One with nothing in it is not drawn.
        let is_picture = is(shape, "pic");
        if !is_picture && !has_text(shape) {
            continue;
        }
        let has_style = child(shape, "style").is_some();
        let mut made: Vec<(usize, String)> = Vec::new();
        for (kind, names) in LOOKS.iter().enumerate() {
            let is_filled = kind == 1 && (is_picture || is_on(shape.attribute("useBgFill")));
            if one_of(properties, names).is_some() || is_filled || (kind > 0 && has_style) {
                continue;
            }
            let mut places = after.iter().zip(styles).filter_map(|(from, other)| {
                let properties = child(of_place(place, other)?, "spPr")?;
                Some((from, one_of(properties, names)?))
            });
            // It is that already without another form.
            let its = places.next().filter(|(_, its)| its.attribute("prst") != Some("rect"));
            let Some((from, its)) = its else {
                continue;
            };
            let ids = if is(its, "blipFill") {
                brought(package, from, part)
            } else {
                Default::default()
            };
            made.push((
                kind,
                alone(&copied(its, &|id| ids.get(id).cloned().unwrap_or_default())),
            ));
        }
        if properties.first_element_child().is_none() {
            let all: String = made.into_iter().map(|(_, its)| its).collect();
            edits.extend(written_in(xml, properties, &all, |_| false).filter(|_| !all.is_empty()));
            continue;
        }
        for (kind, its) in made {
            let is_before = |name: &str| name == "xfrm" || LOOKS[..kind].iter().any(|names| names.contains(&name));
            edits.extend(written_in(xml, properties, &its, |name| !is_before(name)));
        }
    }
    edits
}

/// The first child of `node` that is called one of `names`.
fn one_of<'a, 'i: 'a>(node: Node<'a, 'i>, names: &[&str]) -> Option<Node<'a, 'i>> {
    node.children().find(|its| names.contains(&its.tag_name().name()))
}

/// Whether `shape` has a fill, and whether it has a line.
pub(super) fn paints(shape: Node) -> [bool; 2] {
    let properties = child(shape, "spPr");
    let line = properties.and_then(|its| child(its, "ln"));
    [(properties, "fillRef"), (line, "lnRef")].map(|(its, of_style)| match its.and_then(fill_in) {
        Some(fill) => !is(fill, "noFill"),
        None => at(shape, &["style", of_style])
            .and_then(|its| number(its, "idx"))
            .is_some_and(|its| its > 0.),
    })
}

/// How a part of a shape is drawn: by how many hundredths its fill is lighter than that of the shape, if it has one, and
/// whether the line of the shape is around it.
type Part = (Option<i32>, bool);

const WHOLE: Part = (Some(0), true);
const FILL: Part = (Some(0), false);
const LINE: Part = (None, true);
const DARK: Part = (Some(-20), false);
const DARKER: Part = (Some(-40), false);
const LIGHT: Part = (Some(20), false);
const LIGHTER: Part = (Some(40), false);

/// The parts of the shapes that have a name and are not drawn as a whole, as presetShapeDefinitions.xml of ECMA-376 has them.
static PARTS: [(&[Part], &str); 16] = [
    (
        &[FILL, LINE],
        "arc bracePair bracketPair callout1 callout2 callout3 leftBrace leftBracket rightBrace rightBracket",
    ),
    (&[LINE, FILL], "chartPlus chartStar chartX"),
    (&[WHOLE, LINE], "borderCallout1 borderCallout2 borderCallout3 cloud"),
    (
        &[FILL, LINE, LINE],
        "accentCallout1 accentCallout2 accentCallout3 flowChartInternalStorage flowChartMagneticDisk \
         flowChartMagneticDrum flowChartOfflineStorage flowChartOr flowChartPredefinedProcess flowChartSort \
         flowChartSummingJunction",
    ),
    (
        &[WHOLE, LINE, LINE],
        "accentBorderCallout1 accentBorderCallout2 accentBorderCallout3",
    ),
    (&[WHOLE, WHOLE, WHOLE, WHOLE, LINE], "cloudCallout"),
    (&[FILL, LINE, (None, false)], "flowChartMultidocument"),
    (&[FILL, (Some(-20), true), LINE, LINE], "smileyFace"),
    (
        &[FILL, DARK, LINE],
        "curvedDownArrow curvedLeftArrow curvedRightArrow curvedUpArrow ellipseRibbon ellipseRibbon2 foldedCorner \
         horizontalScroll leftRightRibbon ribbon ribbon2 verticalScroll",
    ),
    (&[FILL, LIGHTER, LINE], "can"),
    (&[FILL, DARK, LIGHT, LINE], "cube"),
    (&[FILL, LIGHT, DARK, LIGHTER, DARKER, LINE], "bevel"),
    (
        &[FILL, DARKER, LINE, LINE],
        "actionButtonBackPrevious actionButtonBeginning actionButtonEnd actionButtonForwardNext actionButtonHelp \
         actionButtonMovie actionButtonReturn actionButtonSound",
    ),
    (
        &[FILL, DARK, DARKER, LINE, LINE],
        "actionButtonDocument actionButtonHome",
    ),
    (&[FILL, DARKER, LIGHTER, LINE, LINE], "actionButtonInformation"),
    (
        &[LINE],
        "bentConnector2 bentConnector3 bentConnector4 bentConnector5 curvedConnector2 curvedConnector3 \
         curvedConnector4 curvedConnector5 straightConnector1",
    ),
];

/// Writes each shape of `document` that has such parts as a shape for each of them: rpptx has the fill and the line of a shape
/// in all of its parts.
pub(super) fn in_parts(document: &Document) -> Edits {
    let ids = document.descendants().filter(|node| is(*node, "cNvPr"));
    let mut last = ids.filter_map(|node| number(node, "id")).fold(0., f64::max) as u32;
    let is_slide = is(document.root_element(), "sld");
    let shapes = document.descendants().filter(|node| is(*node, "sp"));
    // A place for something is not drawn where it is made, and those made of it would be.
    let is_drawn = |shape: &Node| is_slide || at(*shape, &["nvSpPr", "nvPr", "ph"]).is_none();
    shapes
        .filter(is_drawn)
        .filter_map(|shape| Some((shape.range(), shapes_of(shape, &mut last)?)))
        .collect()
}

/// The shapes that `shape` is written as. `last` is the last id that something on its slide has.
fn shapes_of(shape: Node, last: &mut u32) -> Option<String> {
    let as_it_is = |its: Node| copied(its, &|id| id.to_owned());
    let named = child(shape, "nvSpPr")?;
    if is_on(child(named, "cNvPr")?.attribute("hidden")) {
        return None;
    }
    let properties = child(shape, "spPr")?;
    let place = child(properties, "xfrm")?;
    let (before, parts) = if let Some(its) = child(properties, "prstGeom") {
        of_name(its, child(place, "ext")?)?
    } else {
        of_file(child(properties, "custGeom")?)?
    };
    let [has_fill, has_line] = paints(shape);
    let drawn: Vec<(Part, String)> = parts
        .chunk_by(|(one, _), (other, _)| one == other)
        .map(|alike| {
            let paths: String = alike.iter().map(|(_, path)| path.as_str()).collect();
            (alike[0].0, paths)
        })
        .filter(|((fill, line), _)| (has_fill && fill.is_some()) || (has_line && *line))
        .collect();

    let mut made = String::new();
    for (at, ((fill, has_line), paths)) in drawn.iter().enumerate() {
        // Its text is on all of them, and its shadow under them.
        let is_last = at + 1 == drawn.len();
        let name = if is_last {
            as_it_is(named)
        } else {
            *last += 1;
            format!(r#"<p:nvSpPr><p:cNvPr id="{last}" name=""/><p:cNvSpPr/><p:nvPr/></p:nvSpPr>"#)
        };
        let lighter = |parent: Node| lighter(parent, fill.unwrap_or(0));
        let of_shape = |name: &str| child(properties, name).map(as_it_is).unwrap_or_default();
        let look = match fill {
            Some(_) => fill_in(properties).map(lighter).unwrap_or_default(),
            None => "<a:noFill/>".to_owned(),
        };
        let line = if *has_line {
            of_shape("ln")
        } else {
            "<a:ln><a:noFill/></a:ln>".to_owned()
        };
        let shadow = if at == 0 {
            of_shape("effectLst")
        } else {
            "<a:effectLst/>".to_owned()
        };
        let style = child(shape, "style").map(|style| {
            let its = style.children();
            let its = its.map(|its| {
                if is(its, "fillRef") {
                    lighter(its)
                } else {
                    as_it_is(its)
                }
            });
            format!("<p:style>{}</p:style>", its.collect::<String>())
        });
        let text = child(shape, "txBody").filter(|_| is_last).map(as_it_is);
        let _ = write!(
            made,
            "<p:sp {NAMESPACES}>{name}<p:spPr>{}<a:custGeom>{before}<a:pathLst>{paths}</a:pathLst></a:custGeom>{look}{line}{shadow}</p:spPr>{}{}</p:sp>",
            as_it_is(place),
            style.unwrap_or_default(),
            text.unwrap_or_default(),
        );
    }
    (!made.is_empty()).then_some(made)
}

/// `parent`, which has a color in it, with that lighter by as many hundredths.
fn lighter(parent: Node, by: i32) -> String {
    let made = copied(parent, &|id| id.to_owned());
    let has_one = by != 0 && !is(parent, "pattFill");
    let color = parent.first_element_child().filter(|_| has_one);
    let end = color.map(|its| format!("</a:{}>", its.tag_name().name()));
    let Some(end) = end.filter(|end| end.ends_with("Clr>")).and_then(|end| made.rfind(&end)) else {
        return made;
    };
    let mut change = format!(r#"<a:lumMod val="{}"/>"#, (100 - by.abs()) * 1000);
    if by > 0 {
        let _ = write!(change, r#"<a:lumOff val="{}"/>"#, by * 1000);
    }
    let (before, after) = made.split_at(end);
    [before, &change, after].concat()
}

/// What is before the paths of a form, and those, each with how it is drawn.
type Form = (String, Vec<(Part, String)>);

/// That of the shape as large as `size` which has the name in `geometry`, if it is not drawn as a whole.
fn of_name(geometry: Node, size: Node) -> Option<Form> {
    let name = geometry.attribute("prst")?;
    let (looks, _) = PARTS
        .iter()
        .find(|(_, names)| names.split_whitespace().any(|its| its == name))?;
    let size = (number(size, "cx")?, number(size, "cy")?);
    let geometry = copied(geometry, &|id| id.to_owned());
    let its = CT_PresetGeometry2D::from_xml(geometry.as_bytes()).ok()?;
    let its = its.evaluate(size).ok()??;
    let text = its.text_rectangle.map(|its| {
        let [left, top, right, bottom] = [its.left, its.top, its.right, its.bottom];
        format!(r#"<a:rect l="{left:.0}" t="{top:.0}" r="{right:.0}" b="{bottom:.0}"/>"#)
    });
    let paths = its.paths.iter().map(|its| path(its, size));
    let before = format!("<a:avLst/><a:gdLst/>{}", text.unwrap_or_default());
    (its.paths.len() == looks.len()).then(|| (before, looks.iter().copied().zip(paths).collect()))
}

/// The path that `commands` make in a shape as large as `width` and `height`.
fn path(commands: &[EvaluatedPathCommand], (width, height): (f64, f64)) -> String {
    let mut made = format!(r#"<a:path w="{width:.0}" h="{height:.0}">"#);
    let point = |x: &f64, y: &f64| format!(r#"<a:pt x="{x:.0}" y="{y:.0}"/>"#);
    for command in commands {
        made += &match command {
            EvaluatedPathCommand::MoveTo { x, y } => format!("<a:moveTo>{}</a:moveTo>", point(x, y)),
            EvaluatedPathCommand::LineTo { x, y } => format!("<a:lnTo>{}</a:lnTo>", point(x, y)),
            EvaluatedPathCommand::CubicTo { x1, y1, x2, y2, x, y } => {
                let points = [point(x1, y1), point(x2, y2), point(x, y)].concat();
                format!("<a:cubicBezTo>{points}</a:cubicBezTo>")
            }
            EvaluatedPathCommand::Close => "<a:close/>".to_owned(),
        };
    }
    made + "</a:path>"
}

/// That of `geometry`, which is drawn in the file, if a part of it tells that it has no fill, another one or no line.
fn of_file(geometry: Node) -> Option<Form> {
    let as_it_is = |its: Node| copied(its, &|id| id.to_owned());
    let paths: Vec<(Part, String)> = children(child(geometry, "pathLst")?, "path")
        .map(|path| {
            let fill = match path.attribute("fill") {
                Some("none") => None,
                Some("darken") => DARKER.0,
                Some("darkenLess") => DARK.0,
                Some("lighten") => LIGHTER.0,
                Some("lightenLess") => LIGHT.0,
                _ => FILL.0,
            };
            let has_line = !matches!(path.attribute("stroke"), Some("0" | "false"));
            ((fill, has_line), as_it_is(path))
        })
        .collect();
    let before = geometry.children().filter(|its| !is(*its, "pathLst")).map(as_it_is);
    let is_whole = paths.iter().all(|(its, _)| *its == WHOLE);
    (!is_whole).then(|| (before.collect(), paths))
}
