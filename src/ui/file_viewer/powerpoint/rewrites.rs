// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What rpptx leaves out of a slide without a word, written in the pptx as something that it draws and that looks the
//! same, or nearly so: most gradients, the picture that a theme has behind its slides, a shape in the fill of that or of
//! its group, or in the looks of its place, one with a line along a part of it, a diagram, a chart, an equation, an object
//! of another app, the lines around a cell that goes over others, a bullet in a font of symbols, a link in its color, a
//! hyphen that ends no line, the height of a line that a break leaves empty, how small a raised text is, a color told in
//! another way than most are, a letter of mathematics (`powerpoint.rs`). So is what it opens no file with. What it does not
//! do with the lines of a text is done after it (`texts.rs`).

use std::cell::LazyCell;
use std::collections::BTreeMap;
use std::f64::consts::TAU;
use std::fmt::Write;
use std::ops::Range;

use oxml_drawing::color::RgbColor;
use roxmltree::{Document, Node};
use rpptx::OpcPackage;

use super::super::office::LAST_RESORT;
use super::colors::{Colors, OTHERS, plain};
use super::symbols::{Symbols, is_symbol, of_webdings};
use super::texts::Texts;
use super::xml::{
    Edits, SLIDES, alone, at, child, children, copied, edit, edited, escaped, fill_in, from_theme, has_text, is,
    last_id, number, parts_of, prefix, set, text, written_in,
};
use super::{backgrounds, charts, diagrams, equations, letters, objects, shapes, tables};

/// The parts besides the slides that tell how things on them look.
const STYLES: [&str; 3] = [".main+xml", ".theme+xml", ".tableStyles+xml"];

/// Writes all of it in `package`, and gives the texts in it that are to be put right once they are laid out.
pub(super) fn rewrite(package: &mut OpcPackage) -> Texts {
    let mut texts = Texts::default();
    from_utf_16(package);
    from_strict(package);
    percentages(package);
    for part in all(package) {
        if text(package, &part).is_some_and(|xml| xml.contains(r#"typeface="""#) || xml.contains(r#"char="""#)) {
            edit(package, &part, |_, xml, document| without_names(xml, document));
        }
        if text(package, &part).is_some_and(|xml| xml.contains(r#"lim="0""#) || xml.contains("custDash")) {
            edit(package, &part, |_, _, document| without_zeros(document));
        }
        let its = text(package, &part).filter(|xml| OTHERS.iter().any(|name| xml.contains(name)));
        if its.is_some() {
            edit(package, &part, |_, xml, document| plain(xml, document));
        }
    }
    let slides = parts_of(package, &SLIDES);
    for part in &slides {
        equations::as_text(package, part);
    }
    tables::styles(package, &slides);
    for part in &slides {
        if text(package, part).is_some_and(|xml| xml.contains("tcPr>")) {
            edit(package, part, |_, _, document| tables::without_color(document));
        }
        if text(package, part).is_some_and(|xml| xml.contains("Merge=")) {
            edit(package, part, |_, xml, document| tables::lines(xml, document));
        }
        edit(package, part, |package, _, document| {
            let mut last = last_id(document);
            let mut edits = backgrounds::behind(package, part, document);
            for frame in document.descendants().filter(|node| is(*node, "graphicFrame")) {
                let shapes = diagrams::shapes(package, part, frame, &mut last)
                    .or_else(|| charts::shapes(package, part, frame, &mut last))
                    .or_else(|| objects::picture(package, part, frame));
                // One of which there is another kind for what does not know it: rpptx would take that, or nothing.
                let choice = frame.parent().filter(|its| is(*its, "Choice"));
                let whole = choice.and_then(|its| its.parent()).unwrap_or(frame);
                edits.extend(shapes.map(|shapes| (whole.range(), shapes)));
            }
            edits
        });
    }
    for part in &slides {
        // Some apps have each by its number.
        if text(package, part).is_some_and(|xml| xml.contains("&#") || letters::has_one(&xml)) {
            edit(package, part, |_, xml, document| letters::plain(xml, document));
        }
    }
    // A text may have its style from what its part is made after, from the closest to it on, and then from the deck. Many
    // slides are made after the same.
    let decks = parts_of(package, &[".main+xml"]);
    let others = parts_of(package, &STYLES);
    let mut alike = BTreeMap::<Vec<String>, Vec<&String>>::new();
    for part in slides.iter().chain(&others) {
        let after = from_theme(package, part).into_iter().skip(1);
        let after = after.chain(decks.iter().cloned()).collect();
        alike.entry(after).or_default().push(part);
    }
    for (after, parts) in alike {
        let styles: Vec<String> = after.iter().filter_map(|its| text(package, its)).collect();
        let styles: Vec<Document> = styles.iter().filter_map(|its| Document::parse(its).ok()).collect();
        for part in parts {
            edit(package, part, |package, xml, document| {
                backgrounds::in_shapes(package, part, xml, document, &after, &styles)
            });
            edit(package, part, |_, xml, document| {
                shapes::without_places(xml, document, &styles)
            });
            edit(package, part, |package, xml, document| {
                shapes::in_places(package, part, xml, document, &after, &styles)
            });
            edit(package, part, |package, xml, document| {
                looks(package, part, xml, document, &styles)
            });
            edit(package, part, |_, xml, document| shapes::in_groups(xml, document));
            edit(package, part, |_, _, document| {
                let texts = document.descendants().filter(|node| is(*node, "t"));
                let texts = texts.filter_map(|its| its.first_child().filter(Node::is_text));
                texts.filter_map(|its| characters(its, &styles)).collect()
            });
            edit(package, part, |_, _, document| shapes::in_parts(document));
            edit(package, part, |package, xml, document| {
                texts.marked(package, part, xml, document, &styles)
            });
        }
    }
    for part in &decks {
        edit(package, part, |_, xml, document| {
            Edits::from_iter(direction(xml, document))
        });
    }
    texts
}

/// All that `package` has in XML.
fn all(package: &OpcPackage) -> Vec<String> {
    let parts = package.parts.keys().filter(|part| part.ends_with(".xml"));
    parts.cloned().collect()
}

/// What to write in `document`, the `part` of `xml` with texts that may have their style from `styles`, for it to look the
/// same.
fn looks(package: &OpcPackage, part: &str, xml: &str, document: &Document, styles: &[Document]) -> Edits {
    let colors = LazyCell::new(|| Colors::of(package, part));
    let middle = |fill: Node| colors.middle(fill);
    let mut edits = Edits::new();
    for node in document.descendants().filter(Node::is_element) {
        // rpptx has it as the one that spreads the last line of a paragraph too.
        let thai = node.attribute_node("algn").filter(|its| its.value() == "thaiDist");
        edits.extend(thai.map(|its| (its.range_value(), "just".to_owned())));
        match node.tag_name().name() {
            "gradFill" => {
                // rpptx has a text in the first color of it, and a cell in the last.
                let is_of_one = |its: &Node| ["rPr", "defRPr", "tcPr"].contains(&its.tag_name().name());
                let color = node.parent().filter(is_of_one).and_then(|_| middle(node));
                match color {
                    Some(color) => edits.push((node.range(), solid(prefix(xml, node), color))),
                    None => gradient(xml, node, &mut edits),
                }
            }
            "grpFill" if node.parent().is_some_and(|its| is(its, "spPr")) => {
                edits.push((node.range(), of_group(xml, node)));
            }
            // rpptx has a text without a fill in black.
            "noFill" if node.parent().is_some_and(|its| is(its, "rPr") || is(its, "defRPr")) => {
                let its = node.parent().map(|its| without_fill(xml, its, &middle));
                edits.extend(its.map(|its| (node.range(), its)));
            }
            "blipFill" if node.parent().is_some_and(|its| is(its, "spPr")) => {
                edits.extend(over(node).map(|its| (node.range(), taken(xml, its))));
            }
            "blipFill" if node.parent().is_some_and(|its| is(its, "fillStyleLst")) => {
                let prefix = prefix(xml, node);
                let color = format!(r#"<{prefix}solidFill><{prefix}schemeClr val="phClr"/></{prefix}solidFill>"#);
                edits.push((node.range(), color));
            }
            "buChar" => bullet(node, &mut edits),
            // One that is a picture.
            "buBlip" => edits.push((node.range(), format!(r#"<{}buChar char="•"/>"#, prefix(xml, node)))),
            // PowerPoint makes a text smaller as it is typed, and tells by how much: one that does not tell is as
            // large as it was written. rpptx would make that smaller until its place has room for it.
            "normAutofit"
                if !["fontScale", "lnSpcReduction"]
                    .iter()
                    .any(|its| node.has_attribute(*its)) =>
            {
                edits.push((node.range(), format!("<{}noAutofit/>", prefix(xml, node))));
            }
            // None of these is drawn, and rpptx draws nothing of a shape with one in the color of its style.
            "innerShdw" | "prstShdw" | "glow" | "softEdge" | "reflection" | "blur" | "fillOverlay"
                if node.parent().is_some_and(|its| is(its, "effectLst")) =>
            {
                edits.push((node.range(), String::new()));
            }
            // rpptx opens no file with what it does not know of how a slide comes and of what moves on it, which PowerPoint
            // and Google do write. None of it is drawn, and one of two kinds is of that alone.
            "timing" | "transition" | "AlternateContent" if node.parent() == Some(document.root_element()) => {
                edits.push((node.range(), String::new()));
            }
            // Nor one with any of these, each of which PowerPoint opens: a style of a table that leaves it to the table how
            // its text is, as Keynote writes, a master without a style for each kind of text, and a formula with more than
            // it takes.
            "tcTxStyle" => {
                let its = ["b", "i"].into_iter().filter_map(|its| node.attribute_node(its));
                let its = its.filter(|its| its.value() == "def");
                edits.extend(its.map(|its| (its.range(), String::new())));
            }
            "txStyles" => {
                let missing = ["titleStyle", "bodyStyle", "otherStyle"].into_iter();
                let missing = missing.filter(|its| child(node, its).is_none());
                let made: String = missing.map(|its| format!("<{}{its}/>", prefix(xml, node))).collect();
                edits.extend(written_in(xml, node, &made, |_| true).filter(|_| !made.is_empty()));
            }
            "gd" => edits.extend(formula(node)),
            // One that does not tell how large what it is drawn in is, or tells that this is nothing, is told in the size of
            // its shape. rpptx has it as many times too large as there are EMU in a point, or nowhere.
            "path" if node.parent().is_some_and(|its| is(its, "pathLst")) => {
                let shape = node.ancestors().find(|its| is(*its, "spPr"));
                let size = shape.and_then(|its| at(its, &["xfrm", "ext"]));
                for (name, of_shape) in [("w", "cx"), ("h", "cy")] {
                    let is_told = number(node, name).is_some_and(|its| its > 0.);
                    let its = size.and_then(|its| number(its, of_shape)).filter(|_| !is_told);
                    edits.extend(its.map(|its| set(xml, node, name, &format!("{:.0}", its.max(1.)))));
                }
            }
            "effectDag" => edits.push((node.range(), format!("<{}effectLst/>", prefix(xml, node)))),
            "bgRef" if node.first_element_child().is_none() => {
                let white =
                    r#"<a:schemeClr xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" val="bg1"/>"#;
                edits.extend(written_in(xml, node, white, |_| false));
            }
            // Nor of one whose style tells no color for what its theme has in that.
            "lnRef" | "fillRef" | "effectRef" if node.first_element_child().is_none() => {
                let black = format!(r#"<{}prstClr val="black"/>"#, prefix(xml, node));
                edits.extend(written_in(xml, node, &black, |_| false));
            }
            "tbl" => edits.extend(without_style(xml, node)),
            // rpptx has the names of the colors as the master does where a slide does not tell, whatever its layout does.
            "masterClrMapping" => {
                let mut layouts = styles.iter().map(|its| its.root_element());
                let own = layouts
                    .find(|its| is(*its, "sldLayout"))
                    .and_then(|its| at(its, &["clrMapOvr", "overrideClrMapping"]));
                edits.extend(own.map(|its| (node.range(), alone(&copied(its, &|id| id.to_owned())))));
            }
            "txBody" => numbers(xml, node, styles, &mut edits),
            "p" => {
                empty_lines(xml, node, &mut edits);
                first_line(xml, node, styles, &mut edits);
                edits.extend(before_line(xml, node, styles, &middle));
            }
            "rPr" => raised(xml, node, styles, &mut edits),
            "hlinkClick" => link(xml, node, &mut edits),
            "r" | "fld" => run(node, &mut edits),
            _ => {}
        }
    }
    edits
}

/// The formula of `guide` with as many after it as it takes, if there are more.
fn formula(guide: Node) -> Option<(Range<usize>, String)> {
    let its = guide.attribute_node("fmla")?;
    let parts: Vec<&str> = its.value().split_ascii_whitespace().collect();
    let many = match *parts.first()? {
        "abs" | "sqrt" | "val" => 1,
        "at2" | "cos" | "max" | "min" | "sin" | "tan" => 2,
        _ => 3,
    };
    (parts.len() > many + 1).then(|| (its.range_value(), parts[..=many].join(" ")))
}

/// Leaves out the fonts and the bullets in `document`, a part of `xml`, that are told as nothing, for which rpptx opens no
/// file. A theme does tell so that it has no font of East Asia.
fn without_names(xml: &str, document: &Document) -> Edits {
    let made = |node: Node| {
        let is_of_text = node.parent().is_some_and(|its| its.tag_name().name().ends_with("Pr"));
        match node.tag_name().name() {
            "latin" | "ea" | "cs" | "sym" | "buFont" if is_of_text && node.attribute("typeface") == Some("") => {
                Some((node.range(), String::new()))
            }
            "buChar" if node.attribute("char") == Some("") => {
                Some((node.range(), format!("<{}buNone/>", prefix(xml, node))))
            }
            _ => None,
        }
    };
    document.descendants().filter_map(made).collect()
}

/// Writes one hundredth for what the corners and the dashes of a line in `document` tell as 0, for which rpptx opens no file.
/// It draws a corner the same whatever that tells.
fn without_zeros(document: &Document) -> Edits {
    let nodes = document.descendants();
    let of_lines = nodes.filter(|node| matches!(node.tag_name().name(), "miter" | "ds"));
    let zeros = of_lines
        .flat_map(|node| node.attributes())
        .filter(|its| its.value() == "0");
    zeros.map(|its| (its.range_value(), "1000".to_owned())).collect()
}

/// Writes the parts that are in UTF-16, as some of the templates of PowerPoint have them, in UTF-8: rpptx reads that alone.
fn from_utf_16(package: &mut OpcPackage) {
    for part in all(package) {
        let Some(bytes) = package.get_part(&part) else {
            continue;
        };
        let unit: fn([u8; 2]) -> u16 = match bytes {
            [0xFF, 0xFE, ..] => u16::from_le_bytes,
            [0xFE, 0xFF, ..] => u16::from_be_bytes,
            _ => continue,
        };
        let units: Vec<u16> = bytes[2..].as_chunks::<2>().0.iter().map(|its| unit(*its)).collect();
        let xml = String::from_utf16_lossy(&units);
        // What it is in is told before the rest.
        let from = if xml.starts_with("<?xml") { xml.find("?>") } else { None };
        package.set_part(&part, xml.as_bytes()[from.map_or(0, |at| at + 2)..].to_vec());
    }
}

/// Writes a file that PowerPoint saved as 「Strict Open XML」 as it writes any other: the two differ in what they call their
/// parts and what is in them. rpptx knows none of the names.
fn from_strict(package: &mut OpcPackage) {
    const STRICT: &str = "http://purl.oclc.org/ooxml/";
    let as_any_other = |text: &str| {
        let mut parts = text.split(STRICT);
        let mut made = parts.next().unwrap_or_default().to_owned();
        for part in parts {
            let (kind, name) = part.split_once('/').unwrap_or((part, ""));
            let _ = write!(made, "http://schemas.openxmlformats.org/{kind}/2006/{name}");
        }
        made
    };
    let mut kinds = package.package_rels.items.iter().map(|its| &its.rel_type);
    if !kinds.any(|kind| kind.starts_with(STRICT)) {
        return;
    }
    let relationships = package.part_rels.values_mut().chain([&mut package.package_rels]);
    for its in relationships.flat_map(|its| &mut its.items) {
        its.rel_type = as_any_other(&its.rel_type);
    }
    for part in all(package) {
        if let Some(xml) = text(package, &part) {
            package.set_part(&part, as_any_other(&xml).into_bytes());
        }
    }
}

/// Tells each percentage in `package` as most files do, in thousandths of one: a 「Strict Open XML」 file has a sign with it,
/// and so has one of Google's where a gradient goes out from.
fn percentages(package: &mut OpcPackage) {
    /// What of a chart is told by a percentage is one in any other file too, without its sign.
    const CHART: &str = "http://schemas.openxmlformats.org/drawingml/2006/chart";
    /// Of the attributes, those with a text that may end with 「%」.
    const TEXTS: [&str; 5] = ["name", "descr", "title", "char", "formatCode"];
    for part in all(package) {
        if text(package, &part).is_none_or(|xml| !xml.contains(r#"%""#) && !xml.contains("%'")) {
            continue;
        }
        edit(package, &part, |_, _, document| {
            let nodes = document.descendants();
            let attributes = nodes.flat_map(|node| node.attributes().map(move |its| (node, its)));
            attributes
                .filter(|(_, its)| !TEXTS.contains(&its.name()))
                .filter_map(|(node, its)| {
                    let percentage: f64 = its.value().strip_suffix('%')?.parse().ok()?;
                    let is_of_chart = node.tag_name().namespace() == Some(CHART);
                    let times = if is_of_chart { 1. } else { 1000. };
                    Some((its.range_value(), format!("{:.0}", percentage * times)))
                })
                .collect()
        });
    }
}

/// The fill of `color` alone, with how much of that is there.
fn solid(prefix: &str, (color, there): (RgbColor, f64)) -> String {
    format!(
        r#"<{prefix}solidFill><{prefix}srgbClr val="{color}"><{prefix}alpha val="{there:.0}"/></{prefix}srgbClr></{prefix}solidFill>"#
    )
}

/// The fill that a text with `properties`, which tell that it has none, is drawn with: that of the line around it, or one that
/// is not seen. `middle` gives the color for a gradient.
fn without_fill(xml: &str, properties: Node, middle: &dyn Fn(Node) -> Option<(RgbColor, f64)>) -> String {
    let prefix = prefix(xml, properties);
    let around = child(properties, "ln").and_then(fill_in);
    let around = around.and_then(|its| match its.tag_name().name() {
        "solidFill" => Some(xml[its.range()].to_owned()),
        "gradFill" => Some(solid(prefix, middle(its)?)),
        _ => None,
    });
    around.unwrap_or_else(|| solid(prefix, (RgbColor::new(255, 255, 255), 0.)))
}

/// Tells that `table` has no style if it does not tell which: rpptx takes the one that new tables are to have.
fn without_style(xml: &str, table: Node) -> Option<(Range<usize>, String)> {
    let prefix = prefix(xml, table);
    let none = format!("<{prefix}tableStyleId>{{2D5ABB26-0587-4C30-8999-92F81FD0307C}}</{prefix}tableStyleId>");
    let Some(properties) = child(table, "tblPr") else {
        let at = table.first_element_child()?.range().start;
        return Some((at..at, format!("<{prefix}tblPr>{none}</{prefix}tblPr>")));
    };
    if child(properties, "tableStyleId").is_some() {
        return None;
    }
    written_in(xml, properties, &none, |name| name == "extLst")
}

/// Writes a text above or below its line, with `properties`, as small as PowerPoint has it, and as far from that as it is.
fn raised(xml: &str, properties: Node, styles: &[Document], edits: &mut Edits) {
    const SMALLER: f64 = 2. / 3.;
    let Some(by) = number(properties, "baseline").filter(|its| *its != 0.) else {
        return;
    };
    let Some(paragraph) = properties.ancestors().find(|its| is(*its, "p")) else {
        return;
    };
    let of_style = |its: Node| number(child(its, "defRPr")?, "sz");
    let size = number(properties, "sz").or_else(|| told(paragraph, styles, of_style));
    let size = (size.unwrap_or(1_800.) * SMALLER).max(100.);
    edits.push(set(xml, properties, "sz", &format!("{size:.0}")));
    // rpptx opens no slide with a text that is further from its line than it is high.
    let by = (by / SMALLER).clamp(-100_000., 100_000.);
    edits.push(set(xml, properties, "baseline", &format!("{by:.0}")));
}

/// Has the first line of `paragraph` start where PowerPoint has it: not left of its place, and not where the deck has that of
/// a text of its level in no place, if it is a title. Those have a style for the first level alone, most often.
fn first_line(xml: &str, paragraph: Node, styles: &[Document], edits: &mut Edits) {
    let Some(properties) = child(paragraph, "pPr") else {
        return;
    };
    let of = |name: &str, styles: &[Document]| told(paragraph, styles, |its| number(its, name)).unwrap_or(0.);
    let place = paragraph.ancestors().find(|its| is(*its, "sp"));
    let place = place.and_then(|its| at(its, &["nvSpPr", "nvPr", "ph"]));
    if place.is_some_and(|its| style_of(its) == "titleStyle") && properties.has_attribute("lvl") {
        let deck = styles.iter().position(|its| is(its.root_element(), "presentation"));
        let closer = &styles[..deck.unwrap_or(styles.len())];
        let margin = of("marL", closer);
        let indent = of("indent", closer).max(0. - margin);
        edits.push(set(xml, properties, "marL", &format!("{margin:.0}")));
        edits.push(set(xml, properties, "indent", &format!("{indent:.0}")));
    } else if ["marL", "indent", "lvl"]
        .iter()
        .any(|its| properties.has_attribute(*its))
    {
        let [margin, indent] = ["marL", "indent"].map(|its| of(its, styles));
        let least = 0. - margin;
        if indent < least {
            // The text after a bullet is as far from that as it is told to be.
            let (name, its) = if has_bullet(paragraph, styles) {
                ("marL", 0. - indent)
            } else {
                ("indent", least)
            };
            edits.push(set(xml, properties, name, &format!("{its:.0}")));
        }
    }
}

/// Whether there is a bullet, or a number, before `paragraph`.
fn has_bullet(paragraph: Node, styles: &[Document]) -> bool {
    let bullet = |its: Node| match its.tag_name().name() {
        "buNone" => Some(false),
        "buChar" | "buAutoNum" | "buBlip" => Some(true),
        _ => None,
    };
    told(paragraph, styles, |its| its.children().find_map(bullet)).unwrap_or(false)
}

/// Writes a text with nothing in it before the first one of `paragraph`, for its bullet to look as: rpptx has that with the
/// line under or across the first one. `middle` gives the color for a gradient.
fn before_line(
    xml: &str,
    paragraph: Node,
    styles: &[Document],
    middle: &dyn Fn(Node) -> Option<(RgbColor, f64)>,
) -> Option<(Range<usize>, String)> {
    let mut parts = paragraph.children();
    let first = parts.find(|its| is(*its, "r") || is(*its, "fld"))?;
    let properties = child(first, "rPr")?;
    let mut lines = [("u", "none"), ("strike", "noStrike"), ("baseline", "0")].into_iter();
    let has_line = lines.any(|(name, none)| properties.attribute(name).is_some_and(|its| its != none));
    if !has_line && child(properties, "hlinkClick").is_none() {
        return None;
    }
    if !has_bullet(paragraph, styles) {
        return None;
    }

    let prefix = prefix(xml, paragraph);
    let names = ["lang", "sz", "b", "i", "cap", "solidFill", "latin", "ea", "cs", "sym"];
    let [attributes, children] = kept(xml, Some(properties), &names);
    let fill = fill_in(properties).and_then(|its| match its.tag_name().name() {
        "gradFill" => Some(solid(prefix, middle(its)?)),
        "noFill" => Some(without_fill(xml, properties, middle)),
        _ => None,
    });
    let fill = fill.unwrap_or_default();
    let none = r#"u="none" strike="noStrike" baseline="0""#;
    let its = format!(
        "<{prefix}r><{prefix}rPr{attributes} {none}>{fill}{children}</{prefix}rPr><{prefix}t></{prefix}t></{prefix}r>"
    );
    let at = first.range().start;
    Some((at..at, its))
}

/// Writes the gradient `fill` without what keeps rpptx from drawing any of it.
fn gradient(xml: &str, fill: Node, edits: &mut Edits) {
    for name in ["flip", "rotWithShape"] {
        edits.extend(fill.attribute_node(name).map(|its| (its.range(), String::new())));
    }
    edits.extend(child(fill, "tileRect").map(|its| (its.range(), String::new())));

    // One that stays as it is while its shape is turned.
    let shape = fill
        .parent()
        .filter(|_| matches!(fill.attribute("rotWithShape"), Some("0" | "false")));
    let turned = shape.and_then(|its| number(child(its, "xfrm")?, "rot"));
    if let Some(turned) = turned
        && let Some(angle) = child(fill, "lin").and_then(|its| its.attribute_node("ang"))
        && let Ok(its) = angle.value().parse::<f64>()
    {
        let its = (its - turned).rem_euclid(360. * 60_000.);
        edits.push((angle.range_value(), format!("{its:.0}")));
    }

    // Where it changes at once, two colors are in one place. A PDF of rpptx has the last of those alone: it is put next to
    // the first. At either end, one of them would be seen in the half of a line that is outside of its shape alone: it is
    // left out.
    let stops = child(fill, "gsLst").into_iter().flat_map(|its| children(its, "gs"));
    let places = stops.filter_map(|stop| {
        let place = stop.attribute_node("pos")?;
        Some((place.value().parse::<u32>().ok()?, place.range_value(), stop.range()))
    });
    let mut places: Vec<_> = places.collect();
    places.sort_by_key(|(at, ..)| *at);
    for alike in places
        .chunk_by(|one, other| one.0 == other.0)
        .filter(|its| its.len() > 1)
    {
        let left_out = match alike[0].0 {
            0 => &alike[..alike.len() - 1],
            100_000.. => &alike[1..],
            at => {
                let others = alike[1..].iter();
                edits.extend(others.map(|(_, place, _)| (place.clone(), (at + 1).to_string())));
                continue;
            }
        };
        edits.extend(left_out.iter().map(|(.., stop)| (stop.clone(), String::new())));
    }

    // One that goes out from a point: rpptx has it from the middle alone. From elsewhere, it goes across the shape from
    // there.
    let Some(path) = child(fill, "path") else {
        return;
    };
    let prefix = prefix(xml, path);
    let inset = |side: &str| {
        child(path, "fillToRect")
            .and_then(|its| number(its, side))
            .unwrap_or(0.)
            / 100_000.
    };
    let [x, y] = [["l", "r"], ["t", "b"]].map(|[from, to]| (inset(from) - inset(to)) / 2.);
    let made = if x.abs().max(y.abs()) <= 0.1 {
        let is_round = path.attribute("path") == Some("circle")
            || fill.parent().and_then(|its| child(its, "prstGeom")?.attribute("prst")) == Some("ellipse");
        let kind = if is_round { "circle" } else { "rect" };
        format!(
            r#"<{prefix}path path="{kind}"><{prefix}fillToRect l="50000" t="50000" r="50000" b="50000"/></{prefix}path>"#
        )
    } else {
        let angle = (-y).atan2(-x).rem_euclid(TAU).to_degrees() * 60_000.;
        format!(r#"<{prefix}lin ang="{angle:.0}" scaled="1"/>"#)
    };
    edits.push((path.range(), made));
}

/// The fill of the shape that has `fill`, which tells that it is that of its group: rpptx does not look for that.
fn of_group(xml: &str, fill: Node) -> String {
    let mut groups = fill.ancestors().filter_map(|its| child(its, "grpSpPr"));
    let its = groups.find_map(fill_in);
    its.map_or_else(|| format!("<{}noFill/>", prefix(xml, fill)), |its| taken(xml, its))
}

/// The fill that is over `picture`, that of a shape, where the picture is a faint one: the shape is in the colors of that.
fn over<'a, 'i: 'a>(picture: Node<'a, 'i>) -> Option<Node<'a, 'i>> {
    let there = number(at(picture, &["blip", "alphaModFix"])?, "amt")?;
    if there > 50_000. {
        return None;
    }
    fill_in(at(picture.parent()?, &["effectLst", "fillOverlay"])?)
}

/// What `fill` is in another place of `xml`.
fn taken(xml: &str, fill: Node) -> String {
    let mut edits = Edits::new();
    if is(fill, "gradFill") {
        gradient(xml, fill, &mut edits);
    }
    let Range { start, end } = fill.range();
    for (range, _) in &mut edits {
        *range = range.start - start..range.end - start;
    }
    edited(&xml[start..end], edits)
}

/// Writes the character that `bullet`, one in a font of symbols, looks like.
fn bullet(bullet: Node, edits: &mut Edits) {
    let font = bullet
        .parent()
        .and_then(|its| child(its, "buFont")?.attribute_node("typeface"));
    let name = font.map(|its| its.value());
    let Some(its) = bullet.attribute_node("char") else {
        return;
    };
    let Some(character) = its.value().chars().next() else {
        return;
    };
    let symbols = name.map_or(is_symbol(character).then(Symbols::first), Symbols::of);
    let drawn = match symbols {
        Some(symbols) => symbols.drawn(character).unwrap_or('•'),
        None if name.is_some_and(|name| name.eq_ignore_ascii_case("Webdings")) => of_webdings(character),
        None => return,
    };
    edits.push((its.range_value(), escaped(drawn.encode_utf8(&mut [0; 4]))));
    edits.extend(font.map(|its| (its.range_value(), LAST_RESORT.to_owned())));
}

/// Writes what `run`, a text in a font of symbols, looks like.
fn run(run: Node, edits: &mut Edits) {
    let Some(properties) = child(run, "rPr") else {
        return;
    };
    let Some(its) = child(run, "t").and_then(|its| its.first_child()).filter(Node::is_text) else {
        return;
    };
    let said = its.text().unwrap_or_default();
    let font = |name: &str| Symbols::of(child(properties, name)?.attribute("typeface")?);
    // PowerPoint leaves the second one on what it makes an arrow of as 「-->」 is typed, and on what is typed after that.
    let is_of_symbols = |character: char| is_symbol(character) || ('\u{80}'..'\u{100}').contains(&character);
    let Some(symbols) = font("latin").or_else(|| font("sym").filter(|_| said.chars().all(is_of_symbols))) else {
        return;
    };
    let drawn: String = (said.chars()).map(|its| symbols.drawn(its).unwrap_or(its)).collect();
    edits.push((its.range(), escaped(&drawn)));
    for font in ["latin", "ea", "cs", "sym"] {
        let its = child(properties, font).and_then(|its| its.attribute_node("typeface"));
        let its = its.filter(|its| Symbols::of(its.value()).is_some());
        edits.extend(its.map(|its| (its.range_value(), LAST_RESORT.to_owned())));
    }
}

/// Writes the run that has `link` as PowerPoint draws it: in the color that the theme has for one, and with a line under it.
fn link(xml: &str, link: Node, edits: &mut Edits) {
    // A shape may have one too.
    let Some(properties) = link.parent().filter(|its| is(*its, "rPr")) else {
        return;
    };
    if !properties.has_attribute("u") {
        edits.push(set(xml, properties, "u", "sng"));
    }
    let mut colors = link.descendants().filter(|its| is(*its, "hlinkClr"));
    if colors.any(|its| its.attribute("val") == Some("tx")) {
        return;
    }
    let prefix = prefix(xml, link);
    let color = format!(r#"<{prefix}solidFill><{prefix}schemeClr val="hlink"/></{prefix}solidFill>"#);
    if let Some(its) = fill_in(properties) {
        // Of those in one place the first is written, and there may be one of this fill.
        edits.insert(0, (its.range(), color));
    } else {
        edits.extend(written_in(xml, properties, &color, |name| name != "ln"));
    }
}

/// Writes `said` with what rpptx has nothing for told in another way: 「-」 for the hyphen that ends no line, which few fonts
/// have, with U+2060 after it for that to end none either; and after a tab, how far from each other its paragraph, or one of
/// `styles`, has the stops. That is a number in the digits that no font draws, which the copy of oxml-layout reads.
fn characters(said: Node, styles: &[Document]) -> Option<(Range<usize>, String)> {
    let its = said.text().filter(|its| its.contains(['\u{2011}', '\t']))?;
    let mut its = its.replace('\u{2011}', "-\u{2060}");
    if its.contains('\t') {
        let paragraph = said.ancestors().find(|its| is(*its, "p"))?;
        let is_one = |its: &f64| (1. ..=51_206_400.).contains(its);
        let interval = told(paragraph, styles, |its| number(its, "defTabSz").filter(is_one));
        let digits = format!("{:.0}", interval.unwrap_or(914_400.));
        let digits = digits
            .chars()
            .filter_map(|its| char::from_u32(0xE_0000 + u32::from(its)));
        its = its.replace('\t', &String::from_iter(['\t'].into_iter().chain(digits)));
    }
    Some((said.range(), escaped(&its)))
}

/// The first that `its` gives of the properties that `paragraph` has: its own, those of the shape it is in, and those of
/// `styles`.
fn told<T>(paragraph: Node, styles: &[Document], its: impl Fn(Node) -> Option<T>) -> Option<T> {
    let own = child(paragraph, "pPr");
    let levels = levels(own);
    let of = |style: Option<Node>| levels.iter().find_map(|name| its(child(style?, name)?));

    let body = paragraph.parent()?;
    let shape = body.parent()?;
    let place = at(shape, &["nvSpPr", "nvPr", "ph"]);
    let of_shape = own.and_then(&its).or_else(|| of(child(body, "lstStyle")));
    of_shape.or_else(|| {
        styles.iter().find_map(|document| {
            let root = document.root_element();
            if is(root, "presentation") {
                return of(child(root, "defaultTextStyle"));
            }
            let other = place.and_then(|its| of_place(its, document));
            of(other.and_then(|other| at(other, &["txBody", "lstStyle"])))
                .or_else(|| of(at(root, &["txStyles", place.map_or("otherStyle", style_of)])))
        })
    })
}

/// What a style has for a paragraph with `properties`, by its level and for all of them.
pub(super) fn levels(properties: Option<Node>) -> [String; 2] {
    let level = properties.and_then(|its| number(its, "lvl")).unwrap_or(0.);
    [format!("lvl{:.0}pPr", level.clamp(0., 8.) + 1.), "defPPr".to_owned()]
}

/// The shape that `document`, a layout or a master, has for what is in `place`.
pub(super) fn of_place<'a, 'i>(place: Node, document: &'a Document<'i>) -> Option<Node<'a, 'i>> {
    // Those of a master are not called as those of its layouts are, and of most kinds there is one alone.
    let is_one = is(document.root_element(), "sldMaster") || kind_of(place) != "body";
    let is_called_so = |other: Node| {
        let names = other.attribute("idx").zip(place.attribute("idx"));
        is_one || names.is_none_or(|(one, its)| one == its)
    };
    let mut places = document.descendants().filter(|other| is(*other, "ph"));
    let other = places.find(|other| kind_of(*other) == kind_of(place) && is_called_so(*other))?;
    other.ancestors().find(|other| is(*other, "sp"))
}

/// What `place` is for, as far as that tells which one of a master those of its layouts are of.
pub(super) fn kind_of<'a>(place: Node<'a, '_>) -> &'a str {
    match place.attribute("type") {
        Some("title" | "ctrTitle") => "title",
        Some(its @ ("dt" | "ftr" | "sldNum")) => its,
        _ => "body",
    }
}

/// What a master calls the style of a text in `place`, one of those that a layout has for them.
fn style_of(place: Node) -> &'static str {
    match place.attribute("type") {
        Some("title" | "ctrTitle") => "titleStyle",
        Some("dt" | "ftr" | "sldNum") => "otherStyle",
        _ => "bodyStyle",
    }
}

/// Writes a space on each line of `paragraph` that a break leaves empty, in the size of that break. rpptx has such a line at
/// a height of its own, whatever the size of the text is.
fn empty_lines(xml: &str, paragraph: Node, edits: &mut Edits) {
    let parts: Vec<Node> = paragraph.children().filter(Node::is_element).collect();
    if !parts.iter().any(|its| is(*its, "br")) {
        return;
    }
    let is_drawn = |its: &Node| match its.tag_name().name() {
        "pPr" | "br" | "endParaRPr" => false,
        "r" => child(*its, "t")
            .and_then(|its| its.text())
            .is_some_and(|its| !its.is_empty()),
        _ => true,
    };
    let prefix = prefix(xml, paragraph);

    // One without any text has no bullet, and is not to have that of the spaces.
    if !parts.iter().any(is_drawn) {
        let properties = child(paragraph, "pPr");
        let [level, spacing] = kept(xml, properties, &["lvl", "lnSpc", "spcBef", "spcAft"]);
        let at = parts[0].range().start;
        edits.push((
            properties.map_or(at..at, |its| its.range()),
            format!("<{prefix}pPr{level}>{spacing}<{prefix}buNone/></{prefix}pPr>"),
        ));
    }

    // A bullet is as the first text after it, which a space can be. Nothing is under one or across it.
    let space = |properties: Option<Node>| {
        let names = ["sz", "b", "i", "solidFill", "latin", "ea", "cs", "sym"];
        let [attributes, children] = kept(xml, properties, &names);
        format!("<{prefix}r><{prefix}rPr{attributes}>{children}</{prefix}rPr><{prefix}t> </{prefix}t></{prefix}r>")
    };
    let mut is_empty = true;
    for its in &parts {
        if is(*its, "br") {
            let at = its.range().start;
            edits.extend(is_empty.then(|| (at..at, space(child(*its, "rPr")))));
            is_empty = true;
        } else if is_drawn(its) {
            is_empty = false;
        }
    }
    if is_empty {
        let end = child(paragraph, "endParaRPr");
        let at = end.map_or_else(|| parts[parts.len() - 1].range().end, |its| its.range().start);
        edits.push((at..at, space(end)));
    }
}

/// The attributes of `node` that are of `names`, and its children that are, as they are in `xml`.
pub(super) fn kept(xml: &str, node: Option<Node>, names: &[&str]) -> [String; 2] {
    let mut kept = [String::new(), String::new()];
    let Some(node) = node else {
        return kept;
    };
    for its in node.attributes().filter(|its| names.contains(&its.name())) {
        kept[0] += " ";
        kept[0] += &xml[its.range()];
    }
    for its in node.children().filter(|its| names.contains(&its.tag_name().name())) {
        kept[1] += &xml[its.range()];
    }
    kept
}

/// Tells that a text goes from left to right where nothing else tells which way it goes, as PowerPoint takes it to. rpptx
/// looks for a font for each character of a text alone that it is told that of, or that is in one of a few scripts.
fn direction(xml: &str, document: &Document) -> Option<(Range<usize>, String)> {
    const DEFAULT: &str = r#"<a:defPPr xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" rtl="0"/>"#;
    let presentation = document.root_element();
    let prefix_of = |node: Node| prefix(xml, node);
    let whole = format!(
        "<{0}defaultTextStyle>{DEFAULT}</{0}defaultTextStyle>",
        prefix_of(presentation)
    );
    let Some(style) = child(presentation, "defaultTextStyle") else {
        let end = presentation.last_child()?.range().end;
        return Some((end..end, whole));
    };
    let Some(first) = style.first_child() else {
        return Some((style.range(), whole));
    };
    match child(style, "defPPr") {
        Some(its) => (!its.has_attribute("rtl")).then(|| set(xml, its, "rtl", "0")),
        None => {
            let at = first.range().start;
            Some((at..at, DEFAULT.to_owned()))
        }
    }
}

/// Writes the numbers of the paragraphs in `body`, their own or those that `styles` give, as bullets: 「①」, say. rpptx has
/// 「1.」 for many kinds of them, counts the paragraphs without a text, which have none, and goes on from the one before where
/// another is to be the first.
fn numbers(xml: &str, body: Node, styles: &[Document], edits: &mut Edits) {
    /// The kind of a number and the first of its list, or that there is none, if `property` tells what is before a text.
    fn kind(property: Node) -> Option<Option<(String, u32)>> {
        match property.tag_name().name() {
            "buAutoNum" => {
                let first = number(property, "startAt").unwrap_or(1.).min(32_767.) as u32;
                Some(Some((property.attribute("type").unwrap_or_default().to_owned(), first)))
            }
            "buNone" | "buChar" | "buBlip" => Some(None),
            _ => None,
        }
    }
    // The kind of the last number at each level, the first of its list, and the one after it.
    let mut last = <[Option<(String, u32, u32)>; 9]>::default();
    for paragraph in children(body, "p") {
        let numbered_as = told(paragraph, styles, |its| its.children().find_map(kind)).flatten();
        if numbered_as.is_some() && !has_text(paragraph) {
            continue;
        }
        let level = child(paragraph, "pPr").and_then(|its| number(its, "lvl")).unwrap_or(0.);
        let level = (level as usize).min(last.len() - 1);
        last[level + 1..].fill(None);
        last[level] = numbered_as.map(|(kind, first)| {
            let at = last[level]
                .as_ref()
                .filter(|(of, from, _)| (of, *from) == (&kind, first))
                .map_or(first, |(_, _, next)| *next);
            edits.extend(with_bullet(xml, paragraph, &numbered(&kind, at)));
            (kind, first, at + 1)
        });
    }
}

/// Writes `bullet` in the place of the number of `paragraph`, or where it would have one.
fn with_bullet(xml: &str, paragraph: Node, bullet: &str) -> Option<(Range<usize>, String)> {
    let prefix = prefix(xml, paragraph);
    let bullet = format!(r#"<{prefix}buChar char="{bullet}"/>"#);
    let Some(properties) = child(paragraph, "pPr") else {
        let at = paragraph.first_element_child()?.range().start;
        return Some((at..at, format!("<{prefix}pPr>{bullet}</{prefix}pPr>")));
    };
    if let Some(its) = child(properties, "buAutoNum") {
        return Some((its.range(), bullet));
    }
    written_in(xml, properties, &bullet, |name| {
        ["tabLst", "defRPr", "extLst"].contains(&name)
    })
}

/// The number `at` of a list of `kind`.
fn numbered(kind: &str, at: u32) -> String {
    let ends = [
        ("ParenBoth", ["(", ")"]),
        ("ParenR", ["", ")"]),
        ("Period", ["", "."]),
        ("Plain", ["", ""]),
    ];
    let its = (ends.iter()).find_map(|(end, around)| Some((kind.strip_suffix(*end)?, *around)));
    let Some((kind, [before, after])) = its else {
        return format!("{at}.");
    };
    let one_of = |characters: &[(u32, u32, char)]| {
        let its = characters
            .iter()
            .find(|(first, last, _)| (*first..=*last).contains(&at));
        its.and_then(|(first, _, from)| char::from_u32(u32::from(*from) + at - first))
            .map_or_else(|| at.to_string(), String::from)
    };
    let number = match kind {
        "alphaLc" => letters(at),
        "alphaUc" => letters(at).to_uppercase(),
        "romanLc" => roman(at),
        "romanUc" => roman(at).to_uppercase(),
        "circleNumDb" | "circleNumWdWhite" => one_of(&[(1, 20, '①'), (21, 35, '㉑'), (36, 50, '㊱')]),
        "circleNumWdBlack" => one_of(&[(1, 10, '❶'), (11, 20, '⓫')]),
        "arabicDb" => (at.to_string().chars())
            .filter_map(|digit| char::from_u32(u32::from(digit) - u32::from('0') + u32::from('\u{FF10}')))
            .collect(),
        kind if kind.starts_with("ea1") => kanji(at),
        _ => at.to_string(),
    };
    format!("{before}{number}{after}")
}

/// 「a」 to 「z」, then 「aa」 to 「zz」.
fn letters(at: u32) -> String {
    let at = at.max(1) - 1;
    let letter = char::from(b'a' + (at % 26) as u8);
    String::from(letter).repeat(at as usize / 26 + 1)
}

fn roman(mut at: u32) -> String {
    const NUMERALS: [(u32, &str); 13] = [
        (1000, "m"),
        (900, "cm"),
        (500, "d"),
        (400, "cd"),
        (100, "c"),
        (90, "xc"),
        (50, "l"),
        (40, "xl"),
        (10, "x"),
        (9, "ix"),
        (5, "v"),
        (4, "iv"),
        (1, "i"),
    ];
    let mut made = String::new();
    for (value, numeral) in NUMERALS {
        made += &numeral.repeat((at / value) as usize);
        at %= value;
    }
    made
}

fn kanji(at: u32) -> String {
    let digit = |digit: u32| {
        "\u{4E00}\u{4E8C}\u{4E09}\u{56DB}\u{4E94}\u{516D}\u{4E03}\u{516B}\u{4E5D}"
            .chars()
            .nth((digit as usize).wrapping_sub(1))
    };
    if at >= 100 {
        return at.to_string();
    }
    let tens = digit(at / 10).filter(|_| at >= 20);
    tens.into_iter()
        .chain((at >= 10).then_some('\u{5341}'))
        .chain(digit(at % 10))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_paragraph_is_numbered_as_powerpoint_does() {
        for (kind, at, its) in [
            ("arabicPeriod", 3, "3."),
            ("arabicParenBoth", 3, "(3)"),
            ("alphaLcParenR", 2, "b)"),
            ("alphaUcParenBoth", 28, "(BB)"),
            ("romanLcParenR", 14, "xiv)"),
            ("romanUcParenBoth", 1999, "(MCMXCIX)"),
            ("circleNumDbPlain", 20, "⑳"),
            ("circleNumDbPlain", 21, "㉑"),
            ("circleNumWdBlackPlain", 11, "⓫"),
            ("arabicDbPeriod", 12, "１２."),
            ("ea1JpnChsDbPeriod", 10, "十."),
            ("ea1JpnChsDbPeriod", 21, "二十一."),
        ] {
            assert_eq!(numbered(kind, at), its, "{kind} {at}");
        }
    }

    #[test]
    fn a_number_is_counted_by_the_paragraphs_with_a_text() {
        let numbered = |how: &str, text: &str| {
            format!(r#"<p><pPr><buAutoNum type="arabicPeriod"{how}/></pPr><r><t>{text}</t></r></p>"#)
        };
        let paragraphs = [
            numbered("", "one"),
            numbered("", ""),
            numbered("", "two"),
            numbered(r#" startAt="5""#, "five"),
            numbered(r#" startAt="5""#, "six"),
            "<p><r><t>not one of them</t></r></p>".to_owned(),
            numbered("", "one"),
        ];
        let xml = format!("<txBody>{}</txBody>", paragraphs.concat());
        let document = Document::parse(&xml).unwrap();
        let mut edits = Edits::new();
        numbers(&xml, document.root_element(), &[], &mut edits);
        let bullets: Vec<&str> = edits.iter().map(|(_, bullet)| bullet.as_str()).collect();
        assert_eq!(
            bullets,
            ["1.", "2.", "5.", "6.", "1."].map(|number| format!(r#"<buChar char="{number}"/>"#))
        );
    }

    #[test]
    fn a_number_that_a_style_gives_is_where_a_bullet_is_told() {
        let paragraph = |properties: &str| format!("<p>{properties}<r><t>one</t></r></p>");
        let style = r#"<lstStyle><lvl1pPr><buAutoNum type="arabicPeriod"/></lvl1pPr></lstStyle>"#;
        let with = |properties: [&str; 6]| {
            let paragraphs = properties.map(paragraph).concat();
            format!("<sp><txBody>{style}{paragraphs}</txBody></sp>")
        };
        let xml = with([
            "",
            r#"<pPr lvl="0"/>"#,
            "<pPr><spcBef/><buFont/></pPr>",
            "<pPr><buFont/><tabLst/><defRPr/></pPr>",
            "<pPr></pPr>",
            "<pPr><buNone/></pPr>",
        ]);
        let document = Document::parse(&xml).unwrap();
        let mut edits = Edits::new();
        numbers(&xml, child(document.root_element(), "txBody").unwrap(), &[], &mut edits);
        assert_eq!(
            edited(&xml, edits),
            with([
                r#"<pPr><buChar char="1."/></pPr>"#,
                r#"<pPr lvl="0"><buChar char="2."/></pPr>"#,
                r#"<pPr><spcBef/><buFont/><buChar char="3."/></pPr>"#,
                r#"<pPr><buFont/><buChar char="4."/><tabLst/><defRPr/></pPr>"#,
                r#"<pPr><buChar char="5."/></pPr>"#,
                "<pPr><buNone/></pPr>",
            ])
        );
    }
}
