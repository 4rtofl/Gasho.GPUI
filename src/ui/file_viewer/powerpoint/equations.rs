// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The equations on a slide, as text on the line that they are on. rpptx leaves out each that is in a text; and of a shape
//! that is there for what knows equations alone, as pandoc writes one, it leaves out all.

use icu_normalizer::ComposingNormalizerBorrowed;
use roxmltree::Node;
use rpptx::OpcPackage;

use super::rewrites::kept;
use super::xml::{A, Edits, alone, at, child, copied, edit, escaped, has_text, is, set, text};

/// What an equation in a text is in.
const A14: &str = "http://schemas.microsoft.com/office/drawing/2010/main";
/// How far from the line what is above it and what is below it are, in thousandths of a percent.
const ABOVE: i32 = 30_000;
const BELOW: i32 = -25_000;

/// What is on a line, and how far each part of that is from it.
type Line = Vec<(i32, String)>;

/// Writes those of `part` as text, and the shapes that rpptx would leave out as any other.
pub(super) fn as_text(package: &mut OpcPackage, part: &str) {
    let has_one = |xml: String| xml.contains("AlternateContent") || xml.contains("oMath");
    if !text(package, part).is_some_and(has_one) {
        return;
    }
    edit(package, part, |_, xml, document| {
        let paragraphs = document.descendants().filter(|its| is(*its, "p"));
        paragraphs.flat_map(|its| in_paragraph(xml, its)).collect()
    });
    edit(package, part, |_, _, document| {
        let all = document.descendants().filter(|its| is(*its, "AlternateContent"));
        all.filter_map(|its| Some((its.range(), only_shapes(its)?))).collect()
    });
}

fn its_own(id: &str) -> String {
    id.to_owned()
}

/// The shapes of `content`, if it has nothing for what does not know what is in them, or a table: what that has for one is
/// with a picture as the fill of each cell with an equation, which rpptx leaves out.
fn only_shapes(content: Node) -> Option<String> {
    let is_on_slide = content
        .parent()
        .is_some_and(|its| is(its, "spTree") || is(its, "grpSp"));
    let other = child(content, "Fallback").and_then(|its| its.first_element_child());
    let choice = child(content, "Choice")?;
    let is_table = |its: &Node| is(*its, "graphicFrame") && its.descendants().any(|its| is(its, "tbl"));
    if !is_on_slide || other.is_some() && !choice.children().any(|its| is_table(&its)) {
        return None;
    }
    let is_shape = |its: &Node| ["sp", "grpSp", "cxnSp", "pic"].contains(&its.tag_name().name());
    let shapes = choice.children().filter(|its| is_shape(its) || is_table(its));
    let shapes: String = shapes.map(|its| alone(&copied(its, &its_own))).collect();
    (!shapes.is_empty()).then_some(shapes)
}

/// What to write for the equations in `paragraph`, a part of `xml`.
fn in_paragraph(xml: &str, paragraph: Node) -> Edits {
    let is_equation = |its: &Node| is(*its, "m") && its.tag_name().namespace() == Some(A14);
    let mut edits = Edits::new();
    let mut way = None;
    for its in paragraph.children() {
        let choice = child(its, "Choice").filter(|_| is(its, "AlternateContent"));
        let equation = choice.map_or(Some(its), |its| its.first_element_child());
        let Some(equation) = equation.filter(is_equation) else {
            continue;
        };
        // Some have the same in letters alone for what does not know one.
        let made = match child(its, "Fallback").filter(|its| has_text(*its)) {
            Some(other) => other.children().map(|its| alone(&copied(its, &its_own))).collect(),
            None => runs(xml, equation),
        };
        edits.push((its.range(), made));
        way = way.or_else(|| way_of(equation));
    }
    if let Some(way) = way {
        match child(paragraph, "pPr") {
            Some(its) => edits.push(set(xml, its, "algn", way)),
            // It is before all else in a paragraph. An edit of its own there would be one in what is written for the
            // equation, which is left out.
            None if paragraph
                .first_element_child()
                .is_some_and(|its| its.range() == edits[0].0) =>
            {
                edits[0]
                    .1
                    .insert_str(0, &format!(r#"<a:pPr xmlns:a="{A}" algn="{way}"/>"#));
            }
            None => {}
        }
    }
    edits
}

/// Where `equation` is in its line, if it has that for itself.
fn way_of(equation: Node) -> Option<&'static str> {
    let its = child(equation, "oMathPara")?;
    Some(match at(its, &["oMathParaPr", "jc"]).and_then(value) {
        Some("left") => "l",
        Some("right") => "r",
        _ => "ctr",
    })
}

/// The runs of a text that `equation` is written as.
fn runs(xml: &str, equation: Node) -> String {
    let mut looks = equation.descendants().filter(|its| is(*its, "rPr"));
    let looks = looks.find(|its| its.tag_name().namespace() == Some(A));
    let [attributes, fill] = kept(xml, looks, &["sz", "solidFill"]);
    let mut line = Line::new();
    for its in equation.children() {
        write(its, 0, &mut line);
    }
    let run = |(by, said): (i32, String)| {
        let said = escaped(&said);
        format!(r#"<a:r xmlns:a="{A}"><a:rPr{attributes} baseline="{by}">{fill}</a:rPr><a:t>{said}</a:t></a:r>"#)
    };
    line.into_iter().map(run).collect()
}

fn say(line: &mut Line, by: i32, said: &str) {
    match line.last_mut() {
        _ if said.is_empty() => {}
        Some((last, its)) if *last == by => its.push_str(said),
        _ => line.push((by, said.to_owned())),
    }
}

/// Writes `node`, a part of an equation, at the end of `line`, `by` from it.
fn write(node: Node, by: i32, line: &mut Line) {
    let part = |name: &str, by: i32, line: &mut Line| {
        if let Some(its) = child(node, name) {
            write(its, by, line);
        }
    };
    let told = |name: &str| {
        let mut properties = node.children().filter(|its| its.tag_name().name().ends_with("Pr"));
        properties.find_map(|its| child(its, name)).and_then(value)
    };
    let in_order = |names: &[&str], between: &str, line: &mut Line| {
        let parts = node.children().filter(|its| names.contains(&its.tag_name().name()));
        for (at, its) in parts.enumerate() {
            if at > 0 {
                say(line, by, between);
            }
            write(its, by, line);
        }
    };
    match node.tag_name().name() {
        "t" => {
            for its in node.text().unwrap_or_default().chars() {
                match its {
                    // PowerPoint has a slanted 「x」 as a character of its own, which few fonts have.
                    'ℎ' | '\u{1D400}'..='\u{1D7FF}' => {
                        let its = its.to_string();
                        say(line, by, &ComposingNormalizerBorrowed::new_nfkc().normalize(&its));
                    }
                    _ => say(line, by, its.encode_utf8(&mut [0; 4])),
                }
            }
        }
        "f" => {
            // 「1021/2」 is not a hundred and two and a half.
            let is_beside = |its: Option<char>| its.is_some_and(char::is_alphanumeric);
            if is_beside(
                line.last()
                    .filter(|its| its.0 == by)
                    .and_then(|its| its.1.chars().last()),
            ) {
                say(line, by, " ");
            }
            as_one(child(node, "num"), by, line);
            say(line, by, if told("type") == Some("noBar") { " " } else { "/" });
            as_one(child(node, "den"), by, line);
            let after = node
                .next_sibling_element()
                .into_iter()
                .flat_map(|its| its.descendants());
            let mut after = after.filter(|its| is(*its, "t")).filter_map(|its| its.text());
            if is_beside(after.next().and_then(|its| its.chars().next())) {
                say(line, by, " ");
            }
        }
        "sSup" | "sSub" | "sSubSup" => {
            part("e", by, line);
            part("sub", BELOW, line);
            part("sup", ABOVE, line);
        }
        "sPre" => {
            part("sub", BELOW, line);
            part("sup", ABOVE, line);
            part("e", by, line);
        }
        "rad" => {
            part("deg", ABOVE, line);
            say(line, by, "√");
            as_one(child(node, "e"), by, line);
        }
        "nary" => {
            say(line, by, told("chr").unwrap_or("∫"));
            part("sub", BELOW, line);
            part("sup", ABOVE, line);
            part("e", by, line);
        }
        "limLow" | "limUpp" => {
            part("e", by, line);
            part("lim", if is(node, "limLow") { BELOW } else { ABOVE }, line);
        }
        "func" => {
            part("fName", by, line);
            say(line, by, " ");
            part("e", by, line);
        }
        "d" => {
            say(line, by, told("begChr").unwrap_or("("));
            in_order(&["e"], told("sepChr").unwrap_or("|"), line);
            say(line, by, told("endChr").unwrap_or(")"));
        }
        "acc" | "bar" => {
            part("e", by, line);
            let above = if is(node, "bar") { "\u{304}" } else { "\u{302}" };
            let above = told("chr").unwrap_or(above).replace(['‾', '¯', '\u{305}'], "\u{304}");
            // Few fonts have any other, and one is above the last character alone.
            let is_common = above.chars().all(|its| ('\u{300}'..='\u{308}').contains(&its));
            let said = node
                .descendants()
                .filter(|its| is(*its, "t"))
                .filter_map(|its| its.text());
            if is_common && said.flat_map(str::chars).count() == 1 {
                say(line, by, &above);
            }
        }
        "eqArr" | "m" => in_order(&["e", "mr"], ", ", line),
        "mr" => in_order(&["e"], " ", line),
        name if name.ends_with("Pr") => {}
        _ => {
            for its in node.children() {
                write(its, by, line);
            }
        }
    }
}

/// Writes `node` as [`write`] does, in brackets if it is of more than a number or a letter.
fn as_one(node: Option<Node>, by: i32, line: &mut Line) {
    let mut its = Line::new();
    if let Some(node) = node {
        write(node, by, &mut its);
    }
    let is_one = |said: &str| said.chars().count() <= 1 || said.chars().all(|its| its.is_ascii_digit());
    let is_plain = matches!(&its[..], [] | [_]) && its.iter().all(|(_, said)| is_one(said));
    let [open, close] = if is_plain { ["", ""] } else { ["(", ")"] };
    say(line, by, open);
    for (by, said) in its {
        say(line, by, &said);
    }
    say(line, by, close);
}

/// The `val` of `node`, which in an equation is in the namespace of that.
fn value<'a>(node: Node<'a, '_>) -> Option<&'a str> {
    node.attributes().find(|its| its.name() == "val").map(|its| its.value())
}
