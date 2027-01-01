// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The shapes that rpptx does not draw as a slide has them (`rewrites.rs`): those whose looks are told where their
//! layout has a place for them, those in a place that it does not have, those with parts that have a fill or a line
//! alone, those with nothing to draw, pictures with a fill behind them, texts alone in a group of another size, the
//! ends of lines, dashes with round ends, and what goes around itself.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::ops::Range;

use oxml_drawing::geometry::{CT_PresetGeometry2D, EvaluatedPathCommand};
use oxml_layout::{FillRule, GroupElement, LineCap, Path, PathCommand, Point, PositionedElement, Stroke};
use roxmltree::{Document, Node};
use rpptx::OpcPackage;
use rpptx_layout::{ResolvedGeometry, ResolvedLineEnd, ResolvedLineEndKind, ResolvedLineEndSize, ResolvedShape};

use super::rewrites::{kind_of, of_place};
use super::xml::{
    A, Edits, NAMESPACES, alone, at, brought, child, children, copied, fill_in, has_text, is, is_on, is_on_side,
    last_id, number, one_of, scale_of, set, written_in,
};

/// What a shape may have of its looks, in their order: its form, its fill, its line and its shadow.
const LOOKS: [&[&str]; 4] = [
    &["custGeom", "prstGeom"],
    &["noFill", "solidFill", "gradFill", "blipFill", "pattFill", "grpFill"],
    &["ln"],
    &["effectLst", "effectDag"],
];

/// Gives each shape of `document`, a slide of `xml`, whose place rpptx does not find in the layout where that or the master
/// has it and how its text is there, with both of them in `styles`. PowerPoint leaves such a shape on a slide whose layout is
/// changed, and one of a kind that there is one of may have another number. rpptx has nothing of these from either.
pub(super) fn without_places(xml: &str, document: &Document, styles: &[Document]) -> Edits {
    /// What of a text rpptx has from its place.
    const OF_TEXT: [&str; 8] = [
        "lIns",
        "tIns",
        "rIns",
        "bIns",
        "anchor",
        "wrap",
        "vert",
        "spcFirstLastPara",
    ];
    let mut edits = Edits::new();
    let of = |name: &str| styles.iter().find(|its| is(its.root_element(), name));
    let Some((layout, master)) = of("sldLayout").zip(of("sldMaster")) else {
        return edits;
    };
    let is_found = |place: Node| {
        let mut places = layout.descendants().filter(|its| is(*its, "ph"));
        places.any(|other| match (other.attribute("idx"), place.attribute("idx")) {
            (Some(other), Some(its)) => other == its,
            _ => kind_of(other) == kind_of(place),
        })
    };
    let as_it_is = |its: Node| alone(&copied(its, &|id| id.to_owned()));
    let is_slide = is(document.root_element(), "sld");
    for shape in document.descendants().filter(|its| is_slide && is(*its, "sp")) {
        let place = at(shape, &["nvSpPr", "nvPr", "ph"]);
        let Some(place) = place.filter(|its| has_text(shape) && !is_found(*its)) else {
            continue;
        };
        let others = [layout, master].map(|its| of_place(place, its));
        let of_others = |names: &[&str]| {
            others
                .into_iter()
                .flatten()
                .filter_map(|its| at(its, names))
                .collect::<Vec<_>>()
        };
        if at(shape, &["spPr", "xfrm"]).is_none()
            && let Some((own, its)) = child(shape, "spPr").zip(of_others(&["spPr", "xfrm"]).first())
        {
            edits.extend(written_in(xml, own, &as_it_is(*its), |_| true));
        }
        if let Some(own) = at(shape, &["txBody", "bodyPr"]) {
            let its = of_others(&["txBody", "bodyPr"]);
            let missing = OF_TEXT.into_iter().filter(|name| !own.has_attribute(*name));
            let missing = missing.filter_map(|name| Some((name, its.iter().find_map(|its| its.attribute(name))?)));
            edits.extend(missing.map(|(name, its)| set(xml, own, name, its)));
        }
        let own = at(shape, &["txBody", "lstStyle"]);
        if let Some(own) = own.filter(|its| its.first_element_child().is_none()) {
            let mut levels = BTreeMap::new();
            for its in of_others(&["txBody", "lstStyle"]) {
                for level in its.children().filter(Node::is_element) {
                    levels.entry(level.tag_name().name()).or_insert(level);
                }
            }
            let levels: String = levels.into_values().map(as_it_is).collect();
            edits.extend(written_in(xml, own, &levels, |_| false).filter(|_| !levels.is_empty()));
        }
    }
    edits
}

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

/// Whether `shape` has a fill, and whether it has a line.
fn paints(shape: Node) -> [bool; 2] {
    let properties = child(shape, "spPr");
    let line = properties.and_then(|its| child(its, "ln"));
    [(properties, "fillRef"), (line, "lnRef")].map(|(its, of_style)| match its.and_then(fill_in) {
        Some(fill) => !is(fill, "noFill"),
        None => at(shape, &["style", of_style])
            .and_then(|its| number(its, "idx"))
            .is_some_and(|its| its > 0.),
    })
}

/// What to write in `document`, of `xml`, for what is in a group that is not as large as what is in it to be as PowerPoint
/// has it there.
pub(super) fn in_groups(xml: &str, document: &Document) -> Edits {
    let mut edits = Edits::new();
    for shape in document.descendants().filter(Node::is_element) {
        let kind = shape.tag_name().name();
        if !["sp", "pic", "cxnSp"].contains(&kind) {
            continue;
        }
        let scale @ [across, down] = scale_of(shape);
        if scale.iter().all(|its| (its - 1.).abs() < 1e-4) {
            continue;
        }
        let Some(properties) = child(shape, "spPr") else {
            continue;
        };
        if across > 0. && down > 0. && (across / down - 1.).abs() > 1e-4 {
            edits.extend(on_its_side(xml, properties, down / across).into_iter().flatten());
        }
        // rpptx has a text that nothing else is drawn with larger or smaller by as much as its group, but not one in a
        // fill, which may be one that is not seen.
        if kind == "sp" && has_text(shape) && !paints(shape).contains(&true) {
            let fill = format!(
                r#"<a:solidFill xmlns:a="{A}"><a:srgbClr val="FFFFFF"><a:alpha val="0"/></a:srgbClr></a:solidFill>"#
            );
            let is_before = |name: &str| name == "xfrm" || LOOKS[0].contains(&name);
            edits.extend(match fill_in(properties) {
                Some(none) => Some((none.range(), fill)),
                None => written_in(xml, properties, &fill, |name| !is_before(name)),
            });
        }
    }
    edits
}

/// The place of the shape with `properties` in a group that makes what is in it `more` times as high as it makes it wide, if
/// it lies on its side: as wide as it is seen is as high as it says. rpptx looks at what it says alone.
fn on_its_side(xml: &str, properties: Node, more: f64) -> Option<[(Range<usize>, String); 4]> {
    let place = child(properties, "xfrm").filter(|its| is_on_side(*its))?;
    let [from, size] = [child(place, "off")?, child(place, "ext")?];
    let told = |node: Node, name: &str, value: f64| set(xml, node, name, &format!("{value:.0}"));
    let [width, height] = [number(size, "cx")?, number(size, "cy")?];
    let [x, y] = [number(from, "x")?, number(from, "y")?];
    let [across, down] = [width * more, height / more];
    Some([
        told(from, "x", x + (width - across) / 2.),
        told(from, "y", y + (height - down) / 2.),
        told(size, "cx", across),
        told(size, "cy", down),
    ])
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
/// in all of its parts. One with nothing to draw is left out, which rpptx has a black line around, a picture has a shape
/// behind it with the fill of its own, and a line that goes around corners has none.
pub(super) fn in_parts(document: &Document) -> Edits {
    let mut last = last_id(document);
    let is_slide = is(document.root_element(), "sld");
    let mut edits = Edits::new();
    for shape in document.descendants().filter(Node::is_element) {
        let mut names = ["nvSpPr", "nvPicPr"].into_iter();
        // A place for something is not drawn where it is made, and those made of it would be.
        if !is_slide && names.any(|its| at(shape, &[its, "nvPr", "ph"]).is_some()) {
            continue;
        }
        if is(shape, "pic") {
            let at = shape.range().start;
            edits.extend(behind(shape, &mut last).map(|its| (at..at, its)));
        } else if is(shape, "cxnSp") {
            edits.extend(fill_of_line(shape).map(|its| (its.range(), format!(r#"<a:noFill xmlns:a="{A}"/>"#))));
        } else if is(shape, "sp") {
            let its = if has_nothing(shape) {
                Some(String::new())
            } else {
                shapes_of(shape, &mut last)
            };
            edits.extend(its.map(|its| (shape.range(), its)));
        }
    }
    edits
}

/// The fill of `line`, if rpptx would have it between that and a straight one.
fn fill_of_line<'a, 'i: 'a>(line: Node<'a, 'i>) -> Option<Node<'a, 'i>> {
    let properties = child(line, "spPr")?;
    let form = child(properties, "prstGeom")?.attribute("prst")?;
    let is_bent = form.starts_with("bentConnector") || form.starts_with("curvedConnector");
    fill_in(properties).filter(|its| is_bent && !is(*its, "noFill"))
}

/// Whether `shape` tells of nothing to draw, as python-pptx leaves a place for a picture that has none.
fn has_nothing(shape: Node) -> bool {
    let has_form = child(shape, "spPr").is_some_and(|its| one_of(its, LOOKS[0]).is_some());
    !has_form && child(shape, "txBody").is_none() && !paints(shape).contains(&true)
}

/// A shape with the fill that `picture` has for where nothing is in it.
fn behind(picture: Node, last: &mut u32) -> Option<String> {
    let as_it_is = |its: Node| copied(its, &|id| id.to_owned());
    // There may be one in something else too, which that is shown as.
    picture.parent().filter(|its| is(*its, "spTree") || is(*its, "grpSp"))?;
    if is_on(at(picture, &["nvPicPr", "cNvPr"])?.attribute("hidden")) {
        return None;
    }
    let properties = child(picture, "spPr")?;
    let fill = as_it_is(fill_in(properties).filter(|its| !is(*its, "noFill"))?);
    let place = as_it_is(child(properties, "xfrm")?);
    let form = one_of(properties, LOOKS[0]).map(as_it_is);
    let form = form.unwrap_or_else(|| r#"<a:prstGeom prst="rect"><a:avLst/></a:prstGeom>"#.to_owned());
    let name = next(last);
    Some(format!(
        "<p:sp {NAMESPACES}>{name}<p:spPr>{place}{form}{fill}<a:ln><a:noFill/></a:ln></p:spPr></p:sp>"
    ))
}

/// What the shape after the one with the id `last` is called.
fn next(last: &mut u32) -> String {
    *last += 1;
    format!(r#"<p:nvSpPr><p:cNvPr id="{last}" name=""/><p:cNvSpPr/><p:nvPr/></p:nvSpPr>"#)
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
    let mut drawn: Vec<(Part, String)> = parts
        .chunk_by(|(one, _), (other, _)| one == other)
        .map(|alike| {
            let paths: String = alike.iter().map(|(_, path)| path.as_str()).collect();
            (alike[0].0, paths)
        })
        .filter(|((fill, line), _)| (has_fill && fill.is_some()) || (has_line && *line))
        .collect();
    // All that is filled has one shadow, which is that of the first. It is not seen, but where what is over it can be seen
    // through.
    let filled = drawn.iter().filter(|((fill, _), _)| has_fill && fill.is_some());
    let filled: Vec<&str> = filled.map(|(_, paths)| paths.as_str()).collect();
    let mut its = fill_in(properties).into_iter().flat_map(|its| its.descendants());
    let is_thin = its.any(|its| ["alpha", "alphaModFix", "blip"].contains(&its.tag_name().name()));
    if filled.len() > 1 && !is_thin {
        let filled = filled.concat();
        drawn.insert(0, (FILL, filled));
    }

    let mut made = String::new();
    for (at, ((fill, has_line), paths)) in drawn.iter().enumerate() {
        // Its text is on all of them, and its shadow under them.
        let is_last = at + 1 == drawn.len();
        let name = if is_last { as_it_is(named) } else { next(last) };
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
    // One along a line has no such parts.
    if size.0 <= 0. || size.1 <= 0. {
        return None;
    }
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
    let first = at(geometry, &["pathLst", "path"])?;
    // The place of the text is told in what the first one is measured in.
    let measure = |path: Node| ["w", "h"].map(|name| path.attribute(name).map(str::to_owned));
    let [width, height] = ["w", "h"].map(|name| {
        let its = first.attribute(name);
        its.map_or_else(String::new, |its| format!(r#" {name}="{its}""#))
    });
    let start = format!(r#"<a:path{width}{height}><a:moveTo><a:pt x="0" y="0"/></a:moveTo></a:path>"#);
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
            let its = as_it_is(path);
            let its = if measure(path) == measure(first) {
                its
            } else {
                format!("{start}{its}")
            };
            ((fill, has_line), its)
        })
        .collect();
    let before = geometry.children().filter(|its| !is(*its, "pathLst")).map(as_it_is);
    let is_whole = paths.iter().all(|(its, _)| *its == WHOLE);
    (!is_whole).then(|| (before.collect(), paths))
}

/// How large the place of its text is in `shape`, which is as large as `width` and `height`.
pub(super) fn of_text(shape: Node, [width, height]: [f64; 2]) -> [f64; 2] {
    let properties = child(shape, "spPr");
    let of_name = || {
        let its = copied(child(properties?, "prstGeom")?, &|id| id.to_owned());
        let its = CT_PresetGeometry2D::from_xml(its.as_bytes()).ok()?;
        let its = its.evaluate((width, height)).ok()??.text_rectangle?;
        Some([its.right - its.left, its.bottom - its.top])
    };
    // One that `in_parts` has written tells it so.
    let of_file = || {
        let geometry = child(properties?, "custGeom")?;
        let (place, path) = (child(geometry, "rect")?, at(geometry, &["pathLst", "path"])?);
        let across = (number(place, "r")? - number(place, "l")?) / number(path, "w")?;
        let down = (number(place, "b")? - number(place, "t")?) / number(path, "h")?;
        Some([across * width, down * height])
    };
    let its = of_name().or_else(of_file);
    its.filter(|its| its.iter().all(|its| its.is_finite()))
        .unwrap_or([width, height])
}

/// Has the line of `shape`, which is drawn as `elements`, and what it goes around as PowerPoint does. rpptx has ends on one
/// that goes around too, and by how wide the line is however thin that is.
pub(super) fn put_right(shape: &ResolvedShape, elements: &mut Vec<PositionedElement>) {
    /// The width that those of a thinner line are for.
    const LEAST: f64 = 2.;
    let is_one = matches!(&shape.geometry, ResolvedGeometry::Custom { paths, .. } if paths.len() == 1);
    for its in elements.iter_mut() {
        // What is around a part of it twice is around none of it.
        match its {
            PositionedElement::Path(its) => {
                its.path.fill_rule = FillRule::EvenOdd;
                its.stroke.iter_mut().for_each(shorten);
            }
            // The picture that it is filled with, which is in a group of its own if it can be seen through.
            PositionedElement::Group(GroupElement { clip, children, .. }) if is_one => {
                let in_it = children.iter_mut().filter_map(|its| match its {
                    PositionedElement::Group(its) => its.clip.as_mut(),
                    _ => None,
                });
                for clip in clip.iter_mut().chain(in_it) {
                    clip.fill_rule = FillRule::EvenOdd;
                }
            }
            _ => {}
        }
    }

    let has_ends = shape.head_end.is_some() || shape.tail_end.is_some();
    let Some(line) = shape.line.as_ref().filter(|_| has_ends) else {
        return;
    };
    let (paths, goes_around) = match &shape.geometry {
        ResolvedGeometry::Custom { paths, .. } => {
            // One with a start alone draws nothing.
            let is_closed = |its: &Path| {
                let last = its.commands.last();
                matches!(last, None | Some(PathCommand::Close | PathCommand::MoveTo(_)))
            };
            (paths.len(), paths.iter().all(is_closed))
        }
        _ => (1, true),
    };
    let mut at = 0;
    let mut ends = [shape.head_end, shape.tail_end].into_iter().flatten();
    elements.retain_mut(|its| {
        let PositionedElement::Path(its) = its else {
            return true;
        };
        at += 1;
        // They are after what it is drawn with.
        if at <= paths {
            return true;
        }
        if line.width > 0. && line.width < LEAST {
            enlarge(&mut its.path, LEAST / line.width);
        }
        if ends.next().is_some_and(|its| is_round(&its)) {
            center(&mut its.path);
        }
        !goes_around
    });
    if goes_around {
        return;
    }

    let lines = elements.iter_mut().filter_map(|its| match its {
        PositionedElement::Path(its) => Some(&mut its.path),
        _ => None,
    });
    let mut lines: Vec<&mut Path> = lines.take(paths).collect();
    if let Some((end, path)) = shape.head_end.as_ref().zip(lines.first_mut()) {
        pull(path, within(end, line), false);
    }
    if let Some((end, path)) = shape.tail_end.as_ref().zip(lines.last_mut()) {
        pull(path, within(end, line), true);
    }
}

/// Whether the middle of `end` is where its line ends.
fn is_round(end: &ResolvedLineEnd) -> bool {
    matches!(end.kind, ResolvedLineEndKind::Diamond | ResolvedLineEndKind::Oval)
}

/// How far from the tip of `end` it is as wide as `line`, which would be seen on both sides of it from there on.
fn within(end: &ResolvedLineEnd, line: &Stroke) -> f64 {
    let times = |size: ResolvedLineEndSize| match size {
        ResolvedLineEndSize::Small => 2.,
        ResolvedLineEndSize::Medium => 3.,
        ResolvedLineEndSize::Large => 5.,
    };
    let far = line.width * times(end.length) / times(end.width);
    let far = match end.kind {
        ResolvedLineEndKind::Diamond | ResolvedLineEndKind::Oval => return 0.,
        // No farther than to where its arms part.
        ResolvedLineEndKind::Arrow => far.min(line.width),
        ResolvedLineEndKind::Triangle | ResolvedLineEndKind::Stealth => far,
    };
    let of_line = if line.cap == LineCap::Butt { 0. } else { line.width / 2. };
    far + of_line
}

/// Has the line `path` go that much less far, `by`, at its end if it `is_end`, or at its start.
fn pull(path: &mut Path, by: f64, is_end: bool) {
    let toward = |tip: Point, its: Point| {
        let [x, y] = [its.x - tip.x, its.y - tip.y];
        let long = x.hypot(y);
        let share = if long > 0. { (by / long).min(1.) } else { 0. };
        [x * share, y * share]
    };
    match path.commands.as_mut_slice() {
        [PathCommand::MoveTo(tip), PathCommand::LineTo(next), ..] if !is_end => {
            let by = toward(*tip, *next);
            move_by(tip, by);
        }
        [PathCommand::MoveTo(tip), PathCommand::CurveTo { c1, .. }, ..] if !is_end => {
            let by = toward(*tip, *c1);
            for its in [tip, c1] {
                move_by(its, by);
            }
        }
        [
            ..,
            PathCommand::MoveTo(before) | PathCommand::LineTo(before) | PathCommand::CurveTo { to: before, .. },
            PathCommand::LineTo(tip),
        ] if is_end => {
            let by = toward(*tip, *before);
            move_by(tip, by);
        }
        [.., PathCommand::CurveTo { c2, to, .. }] if is_end => {
            let by = toward(*to, *c2);
            for its in [c2, to] {
                move_by(its, by);
            }
        }
        _ => {}
    }
}

/// Has the middle of `path`, a round end of a line or one with four corners, where its tip is.
fn center(path: &mut Path) {
    if let [
        PathCommand::MoveTo(tip),
        _,
        PathCommand::LineTo(back) | PathCommand::CurveTo { to: back, .. },
        ..,
    ] = path.commands.as_slice()
    {
        let by = [(tip.x - back.x) / 2., (tip.y - back.y) / 2.];
        for command in &mut path.commands {
            each_point(command, |its| move_by(its, by));
        }
    }
}

fn move_by(point: &mut Point, [x, y]: [f64; 2]) {
    point.x += x;
    point.y += y;
}

fn each_point(command: &mut PathCommand, change: impl Fn(&mut Point)) {
    match command {
        PathCommand::MoveTo(to) | PathCommand::LineTo(to) => change(to),
        PathCommand::CurveTo { c1, c2, to } => [c1, c2, to].into_iter().for_each(change),
        PathCommand::Close => {}
    }
}

/// Makes the dashes of `line` as much shorter as its round or square ends make each of them longer: PowerPoint has those in
/// its dashes, and the gaps between them would be filled.
fn shorten(line: &mut Stroke) {
    if line.cap == LineCap::Butt {
        return;
    }
    for [dash, gap] in line.dash.iter_mut().flat_map(|its| its.as_chunks_mut::<2>().0) {
        // One with no length may go without its ends.
        let by = *dash - (*dash - line.width).max(line.width / 100.);
        *dash -= by;
        *gap += by;
    }
}

/// Makes the end of a line that `path` draws that many `times` as large, from its tip.
fn enlarge(path: &mut Path, times: f64) {
    let Some(&PathCommand::MoveTo(tip)) = path.commands.first() else {
        return;
    };
    let enlarge = |point: &mut Point| {
        point.x = tip.x + (point.x - tip.x) * times;
        point.y = tip.y + (point.y - tip.y) * times;
    };
    // One of two arms: they are as wide as the line is.
    if let [
        _,
        PathCommand::LineTo(one),
        PathCommand::LineTo(in_one),
        PathCommand::LineTo(_),
        PathCommand::LineTo(in_other),
        PathCommand::LineTo(other),
        PathCommand::Close,
    ] = path.commands.as_mut_slice()
    {
        for (outer, inner) in [(one, in_one), (other, in_other)] {
            let was = *outer;
            enlarge(outer);
            inner.x += outer.x - was.x;
            inner.y += outer.y - was.y;
        }
        return;
    }
    for command in &mut path.commands {
        each_point(command, enlarge);
    }
}
