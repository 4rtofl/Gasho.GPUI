// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What rpptx leaves out of a slide without a word, written in the pptx as something that it draws and that looks the
//! same, or nearly so: most gradients, the picture that a theme has behind its slides, a diagram, a chart, a bullet in a
//! font of symbols, the letters beside an emoji (`powerpoint.rs`).

use std::f64::consts::TAU;
use std::fmt::Write;
use std::ops::Range;

use roxmltree::{Document, Node};
use rpptx::OpcPackage;

use super::super::office::LAST_RESORT;
use super::colors::Colors;
use super::symbols::{Symbols, is_symbol, of_webdings};
use super::xml::{
    Edits, IMAGE, NAMESPACES, R, SLIDES, at, called, child, children, copied, edit, escaped, from_theme, is, number,
    parts_of, prefix, text,
};
use super::{charts, diagrams};

/// The parts besides the slides that tell how things on them look.
const STYLES: [&str; 3] = [".main+xml", ".theme+xml", ".tableStyles+xml"];

/// Writes all of it in `package`.
pub(super) fn rewrite(package: &mut OpcPackage) {
    from_strict(package);
    let slides = parts_of(package, &SLIDES);
    for part in &slides {
        edit(package, part, |package, _, document| {
            let ids = document.descendants().filter(|node| is(*node, "cNvPr"));
            let mut last = ids.filter_map(|node| number(node, "id")).fold(0., f64::max) as u32;
            let mut edits = behind(package, part, document);
            for frame in document.descendants().filter(|node| is(*node, "graphicFrame")) {
                let shapes = diagrams::shapes(package, part, frame, &mut last)
                    .or_else(|| charts::shapes(package, part, frame, &mut last));
                // One of which there is another kind for what does not know it: rpptx would take that, or nothing.
                let choice = frame.parent().filter(|its| is(*its, "Choice"));
                let whole = choice.and_then(|its| its.parent()).unwrap_or(frame);
                edits.extend(shapes.map(|shapes| (whole.range(), shapes)));
            }
            edits
        });
    }
    for part in slides.iter().chain(&parts_of(package, &STYLES)) {
        edit(package, part, |_, xml, document| {
            let mut edits = Edits::new();
            for node in document.descendants().filter(Node::is_element) {
                match node.tag_name().name() {
                    "gradFill" => gradient(xml, node, &mut edits),
                    "blipFill" if node.parent().is_some_and(|its| is(its, "fillStyleLst")) => {
                        let prefix = prefix(xml, node);
                        let color =
                            format!(r#"<{prefix}solidFill><{prefix}schemeClr val="phClr"/></{prefix}solidFill>"#);
                        edits.push((node.range(), color));
                    }
                    "buChar" => bullet(node, &mut edits),
                    // One that is a picture.
                    "buBlip" => edits.push((node.range(), format!(r#"<{}buChar char="•"/>"#, prefix(xml, node)))),
                    "txBody" => numbers(xml, node, &mut edits),
                    "r" | "fld" => run(node, &mut edits),
                    _ => {}
                }
            }
            edits
        });
    }
    for part in &slides {
        edit(package, part, |_, xml, document| {
            let runs = document.descendants().filter(|node| is(*node, "r"));
            runs.filter_map(|run| apart(xml, run)).collect()
        });
    }
}

/// Writes a file that PowerPoint saved as 「Strict Open XML」 as it writes any other: the two differ in what they call their
/// parts and what is in them, and in how a percentage is told. rpptx knows none of the names.
fn from_strict(package: &mut OpcPackage) {
    const STRICT: &str = "http://purl.oclc.org/ooxml/";
    /// What of a chart is told by a percentage is one in any other file too, without its sign.
    const CHART: &str = "http://purl.oclc.org/ooxml/drawingml/chart";
    /// Of the attributes, those with a text that may end with 「%」.
    const TEXTS: [&str; 5] = ["name", "descr", "title", "char", "formatCode"];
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
    let parts: Vec<String> = (package.parts.keys())
        .filter(|part| part.ends_with(".xml"))
        .cloned()
        .collect();
    for part in parts {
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
        if let Some(xml) = text(package, &part) {
            package.set_part(&part, as_any_other(&xml).into_bytes());
        }
    }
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

/// `run` as more than one, for the symbols in its text to be apart from what is beside them. rpptx has one font for a run,
/// and takes another for all of it where that does not have one of its characters: the letters beside an emoji would be in
/// another font than the rest of the text, or a box each.
fn apart(xml: &str, run: Node) -> Option<(Range<usize>, String)> {
    let its = child(run, "t")?.first_child().filter(Node::is_text)?;
    let said = its.text()?;
    let is_east_asian = |character: char| {
        matches!(
            character,
            '\u{1100}'..='\u{11FF}'
                | '\u{2E80}'..='\u{D7FF}'
                | '\u{F900}'..='\u{FAFF}'
                | '\u{FF00}'..='\u{FFEF}'
                | '\u{20000}'..='\u{3FFFF}'
        )
    };
    let is_east_asian = said.chars().any(is_east_asian);
    let is_symbol = |character: char| match character {
        '\u{2300}'..='\u{23FF}' | '\u{25FB}'..='\u{25FE}' | '\u{2600}'..='\u{27BF}' => true,
        '\u{2B00}'..='\u{2BFF}' | '\u{1F000}'..='\u{1FBFF}' => true,
        // The arrows, ① and the like, which any font of East Asia has, as wide as its other characters.
        '\u{2190}'..='\u{25FF}' => !is_east_asian,
        _ => false,
    };
    // Where each begins, and whether it is of symbols.
    let mut parts: Vec<(usize, bool)> = Vec::new();
    let mut characters = said.char_indices().peekable();
    let mut before = None;
    while let Some((at, character)) = characters.next() {
        // One emoji can be of more characters: 「1」, U+FE0F and U+20E3, say, or two joined by U+200D.
        let goes_on = before == Some('\u{200D}')
            || matches!(character, '\u{300}'..='\u{36F}' | '\u{200D}' | '\u{20E3}' | '\u{FE00}'..='\u{FE0F}')
            || matches!(character, '\u{1F3FB}'..='\u{1F3FF}' | '\u{E0000}'..='\u{E0FFF}');
        let is_emoji = matches!(characters.peek(), Some((_, '\u{FE0F}' | '\u{20E3}')));
        let is_symbol = is_emoji || is_symbol(character);
        if parts.last().is_none_or(|(_, last)| !goes_on && *last != is_symbol) {
            parts.push((at, is_symbol));
        }
        before = Some(character);
    }
    if parts.len() < 2 {
        return None;
    }
    let (whole, text) = (run.range(), its.range());
    let (head, tail) = (&xml[whole.start..text.start], &xml[text.end..whole.end]);
    let ends = parts.iter().skip(1).map(|(at, _)| *at).chain([said.len()]);
    let runs = (parts.iter().zip(ends)).map(|((from, _), to)| format!("{head}{}{tail}", escaped(&said[*from..to])));
    Some((whole, runs.collect()))
}

/// Writes the numbers of the paragraphs in `body` as bullets: 「①」, say. rpptx has 「1.」 for many kinds of them, counts the
/// paragraphs without a text, which have none, and goes on from the one before where another is to be the first.
fn numbers(xml: &str, body: Node, edits: &mut Edits) {
    // The kind of the last number at each level, the first of its list, and the one after it.
    let mut last: [Option<(&str, u32, u32)>; 9] = [None; 9];
    for paragraph in children(body, "p") {
        let properties = child(paragraph, "pPr");
        let own = properties.and_then(|its| child(its, "buAutoNum"));
        let has_text = |its: Node| is(its, "t") && its.text().is_some_and(|its| !its.is_empty());
        if own.is_some() && !paragraph.descendants().any(has_text) {
            continue;
        }
        let level = properties.and_then(|its| number(its, "lvl")).unwrap_or(0.);
        let level = (level as usize).min(last.len() - 1);
        last[level + 1..].fill(None);
        last[level] = own.map(|its| {
            let kind = its.attribute("type").unwrap_or_default();
            let first = number(its, "startAt").unwrap_or(1.).min(32_767.) as u32;
            let at = last[level]
                .filter(|(of, from, _)| (*of, *from) == (kind, first))
                .map_or(first, |(_, _, next)| next);
            let number = format!(r#"<{}buChar char="{}"/>"#, prefix(xml, its), numbered(kind, at));
            edits.push((its.range(), number));
            (kind, first, at + 1)
        });
    }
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
            .filter_map(|digit| char::from_u32(u32::from(digit) - u32::from('0') + u32::from('０')))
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
    let digit = |digit: u32| "一二三四五六七八九".chars().nth((digit as usize).wrapping_sub(1));
    if at >= 100 {
        return at.to_string();
    }
    let tens = digit(at / 10).filter(|_| at >= 20);
    tens.into_iter()
        .chain((at >= 10).then_some('十'))
        .chain(digit(at % 10))
        .collect()
}

/// The picture that the theme has behind the slide `part`, as one of its own: rpptx does not look for those of a theme.
fn behind(package: &mut OpcPackage, part: &str, document: &Document) -> Edits {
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
        numbers(&xml, document.root_element(), &mut edits);
        let bullets: Vec<&str> = edits.iter().map(|(_, bullet)| bullet.as_str()).collect();
        assert_eq!(
            bullets,
            ["1.", "2.", "5.", "6.", "1."].map(|number| format!(r#"<buChar char="{number}"/>"#))
        );
    }
}
