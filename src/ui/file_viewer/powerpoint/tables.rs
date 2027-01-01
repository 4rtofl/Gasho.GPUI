// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The tables on a slide, where rpptx has them in another way than PowerPoint does: the lines around a cell that goes over
//! others, those that tell no color, and the style of their texts.

use std::collections::BTreeSet;

use roxmltree::{Document, Node};
use rpptx::OpcPackage;

use super::rewrites::levels;
use super::xml::{
    Edits, NAMESPACES, alone, at, child, children, copied, edit, fill_in, from_theme, is, is_on, number, parts_of,
    prefix, set, text, written_in,
};

/// The lines of a cell, in the order that they are told.
const LINES: [&str; 4] = ["lnL", "lnR", "lnT", "lnB"];

fn its_own(id: &str) -> String {
    id.to_owned()
}

/// Takes the lines that tell no color out of the cells of `document`. They have that of the style of the table, and rpptx has
/// what is told of a line in a cell in place of all that the style does.
pub(super) fn without_color(document: &Document) -> Edits {
    let cells = document.descendants().filter(|its| is(*its, "tcPr"));
    let lines = cells.flat_map(|its| its.children().filter(|its| LINES.contains(&its.tag_name().name())));
    lines
        .filter(|its| fill_in(*its).is_none())
        .map(|its| (its.range(), String::new()))
        .collect()
}

/// Gives the cells of `document`, a part of `xml`, that another goes over the lines of that one. The edges of that one are
/// drawn with the lines of each cell there, and most files tell them in the first alone.
pub(super) fn lines(xml: &str, document: &Document) -> Edits {
    let mut edits = Edits::new();
    let mut given = BTreeSet::new();
    let is_over = |name: &str, its: Option<&Node>| its.is_some_and(|its| is_on(its.attribute(name)));
    for table in document.descendants().filter(|its| is(*its, "tbl")) {
        let rows: Vec<Vec<Node>> = children(table, "tr").map(|row| children(row, "tc").collect()).collect();
        for (down, row) in rows.iter().enumerate() {
            for (along, cell) in row.iter().enumerate() {
                // One that another goes over may tell how many it would go over itself.
                if is_over("hMerge", Some(cell)) || is_over("vMerge", Some(cell)) {
                    continue;
                }
                let its = child(*cell, "tcPr");
                let lines = LINES.map(|name| child(its?, name));
                if lines.iter().all(Option::is_none) {
                    continue;
                }
                let most = |name: &str| number(*cell, name).map_or(0, |its| its as usize).saturating_sub(1);
                let beside = row[along + 1..].iter().take(most("gridSpan"));
                let beside = beside.take_while(|its| is_over("hMerge", Some(*its))).count();
                let below = rows[down + 1..].iter().take(most("rowSpan"));
                let below = below.take_while(|row| is_over("vMerge", row.get(along))).count();
                for row in &rows[down..=down + below] {
                    let others = row.iter().skip(along).take(beside + 1);
                    for other in others.filter(|its| *its != cell) {
                        // rpptx opens no file with the same line twice in a cell.
                        if given.insert(other.range().start) {
                            edits.extend(with_lines(xml, *other, lines));
                        }
                    }
                }
            }
        }
    }
    edits
}

/// Writes those of `lines` in `cell` that it does not have.
fn with_lines(xml: &str, cell: Node, lines: [Option<Node>; 4]) -> Edits {
    let its = child(cell, "tcPr").filter(|its| its.first_element_child().is_some());
    let missing = lines.into_iter().enumerate().filter_map(|(at, line)| {
        let is_there = its.is_some_and(|its| child(its, LINES[at]).is_some());
        Some((at, alone(&copied(line.filter(|_| !is_there)?, &its_own))))
    });
    if let Some(its) = its {
        let written = missing.filter_map(|(at, line)| written_in(xml, its, &line, |name| !LINES[..at].contains(&name)));
        return written.collect();
    }
    let lines: String = missing.map(|(_, line)| line).collect();
    let made = match child(cell, "tcPr") {
        Some(its) => written_in(xml, its, &lines, |_| false),
        None => {
            let prefix = prefix(xml, cell);
            let made = format!("<{prefix}tcPr>{lines}</{prefix}tcPr>");
            written_in(xml, cell, &made, |name| name == "extLst")
        }
    };
    made.into_iter().collect()
}

/// Has the texts of the shapes on `slides` in the style that the deck tells, and those of the tables in the one that their
/// master does for all other text: rpptx has both in that of the master.
pub(super) fn styles(package: &mut OpcPackage, slides: &BTreeSet<String>) {
    let deck = parts_of(package, &[".main+xml"]);
    let Some(deck) = deck.first().and_then(|its| text(package, its)) else {
        return;
    };
    let Ok(deck) = Document::parse(&deck) else {
        return;
    };
    let Some(of_deck) = child(deck.root_element(), "defaultTextStyle") else {
        return;
    };
    let whole = |style: Node| -> String { style.children().map(|its| copied(its, &its_own)).collect() };
    let made = whole(of_deck);
    for master in parts_of(package, &[".slideMaster+xml"]) {
        let Some(xml) = text(package, &master) else {
            continue;
        };
        let Ok(document) = Document::parse(&xml) else {
            continue;
        };
        let of_master = at(document.root_element(), &["txStyles", "otherStyle"]);
        let Some(of_master) = of_master.filter(|its| whole(*its) != made) else {
            continue;
        };
        for part in slides {
            let has_one = text(package, part).is_some_and(|its| its.contains("tbl>"));
            if has_one && from_theme(package, part).contains(&master) {
                edit(package, part, |_, xml, document| {
                    let cells = document.descendants().filter(|its| is(*its, "tc"));
                    let texts = cells.filter_map(|its| child(its, "txBody"));
                    let has_own = |its: &Node| child(*its, "lstStyle").is_some_and(|its| its.has_children());
                    let texts = texts.filter(|its| !has_own(its));
                    let paragraphs = texts.flat_map(|its| children(its, "p"));
                    paragraphs
                        .flat_map(|its| in_style(xml, its, [of_master, of_deck]))
                        .collect()
                });
            }
        }
        edit(package, &master, |_, _, document| {
            let its = at(document.root_element(), &["txStyles", "otherStyle"]);
            let made = format!("<p:otherStyle {NAMESPACES}>{made}</p:otherStyle>");
            its.map(|its| (its.range(), made)).into_iter().collect()
        });
    }
}

/// Writes in `paragraph`, a part of `xml`, what the first of two styles has for it and the other does not: how large its text
/// is, and where that is. What color it is in and the like is told by the style of the table, which goes before both.
fn in_style(xml: &str, paragraph: Node, styles: [Node; 2]) -> Edits {
    let prefix = prefix(xml, paragraph);
    let own = child(paragraph, "pPr");
    let levels = levels(own);
    let differs = |its: &dyn Fn(Node) -> Option<String>| {
        let told = |style: Node| levels.iter().find_map(|name| its(child(style, name)?));
        let [first, other] = styles.map(told);
        first.filter(|first| other.as_ref() != Some(first))
    };
    let size = |its: Node| child(its, "defRPr")?.attribute("sz").map(str::to_owned);
    let missing = ["algn", "marL", "marR", "indent"].into_iter();
    let missing = missing.filter(|name| own.is_none_or(|its| !its.has_attribute(*name)));
    let told: Vec<(&str, String)> = missing
        .filter_map(|name| Some((name, differs(&|its| its.attribute(name).map(str::to_owned))?)))
        .collect();
    let size = differs(&size).filter(|_| own.and_then(size).is_none());

    let mut edits = Edits::new();
    let mut before = String::new();
    if let Some(own) = own {
        edits.extend(told.iter().map(|(name, value)| set(xml, own, name, value)));
    } else if !told.is_empty() {
        let told: String = told
            .iter()
            .map(|(name, value)| format!(r#" {name}="{value}""#))
            .collect();
        before = format!("<{prefix}pPr{told}/>");
    }
    let mut after = String::new();
    if let Some(size) = size {
        let runs = paragraph
            .children()
            .filter(|its| ["r", "fld", "br"].contains(&its.tag_name().name()));
        for run in runs {
            match child(run, "rPr") {
                Some(its) if its.has_attribute("sz") => {}
                Some(its) => edits.push(set(xml, its, "sz", &size)),
                None => edits.extend(written_in(xml, run, &format!(r#"<{prefix}rPr sz="{size}"/>"#), |_| {
                    true
                })),
            }
        }
        // How high a line without a text is goes by this.
        match child(paragraph, "endParaRPr") {
            Some(its) if its.has_attribute("sz") => {}
            Some(its) => edits.push(set(xml, its, "sz", &size)),
            None => after = format!(r#"<{prefix}endParaRPr sz="{size}"/>"#),
        }
    }
    if paragraph.first_element_child().is_none() {
        before += &after;
        after.clear();
    }
    if !before.is_empty() {
        edits.extend(written_in(xml, paragraph, &before, |_| true));
    }
    if !after.is_empty() {
        edits.extend(written_in(xml, paragraph, &after, |_| false));
    }
    edits
}
