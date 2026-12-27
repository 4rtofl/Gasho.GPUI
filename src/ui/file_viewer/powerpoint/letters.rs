// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The letters of mathematics that are characters of their own, 「𝑥」 say, as the plain ones in bold or in italics. Few fonts
//! have any of them. PowerPoint has its equations in them, and so has a text that is put there from one.

use icu_normalizer::ComposingNormalizerBorrowed;
use roxmltree::{Document, Node};

use super::xml::{A, Edits, NAMESPACES, child, copied, escaped, is};

/// Whether `character` is one, and which it is: in bold, and in italics.
fn look(character: char) -> Option<[bool; 2]> {
    let at = u32::from(character);
    let of = |first: u32, many: u32| (at - first) / many;
    Some(match at {
        // 「ℎ」, and those without a dot.
        0x210E | 0x1D6A4 | 0x1D6A5 => [false, true],
        0x1D400..=0x1D6A3 => {
            let alphabet = of(0x1D400, 52);
            [
                matches!(alphabet, 0 | 2 | 4 | 7 | 9 | 11),
                matches!(alphabet, 1 | 2 | 10 | 11),
            ]
        }
        // The Greek ones.
        0x1D6A8..=0x1D7CB => {
            let alphabet = of(0x1D6A8, 58);
            [alphabet != 1, matches!(alphabet, 1 | 2 | 4)]
        }
        0x1D7CE..=0x1D7FF => [matches!(of(0x1D7CE, 10), 0 | 3), false],
        _ => return None,
    })
}

/// Whether there are any in `text`.
pub(super) fn has_one(text: &str) -> bool {
    text.chars().any(|its| look(its).is_some())
}

/// What to write for the runs of the texts in `document` that have any.
pub(super) fn plain(document: &Document) -> Edits {
    let runs = document.descendants();
    // One of an equation in a picture's place is called so too.
    let runs = runs.filter(|its| is(*its, "r") && its.tag_name().namespace() == Some(A));
    runs.filter_map(|run| {
        let said = child(run, "t")?.text().filter(|its| has_one(its))?;
        Some((run.range(), as_runs(child(run, "rPr"), said)))
    })
    .collect()
}

/// `said`, a text with `properties`, as one run for each part of it that is in one look.
fn as_runs(properties: Option<Node>, said: &str) -> String {
    let its_own = |id: &str| id.to_owned();
    let (mut attributes, mut children) = (String::new(), String::new());
    if let Some(its) = properties {
        for its in its.attributes().filter(|its| its.namespace().is_none()) {
            if !["b", "i"].contains(&its.name()) {
                attributes += &format!(r#" {}="{}""#, its.name(), escaped(its.value()));
            }
        }
        children = its.children().map(|its| copied(its, &its_own)).collect();
    }

    let mut parts = Vec::<([bool; 2], String)>::new();
    for character in said.chars() {
        let its = character.to_string();
        let (look, its) = match look(character) {
            Some(look) => (
                look,
                ComposingNormalizerBorrowed::new_nfkc().normalize(&its).into_owned(),
            ),
            // What is above a letter is with it.
            None if ('\u{300}'..='\u{36F}').contains(&character) => {
                (parts.last().map(|(look, _)| *look).unwrap_or_default(), its)
            }
            None => ([false; 2], its),
        };
        match parts.last_mut() {
            Some((last, said)) if *last == look => *said += &its,
            _ => parts.push((look, its)),
        }
    }

    let run = |(look, said): ([bool; 2], String)| {
        let mut attributes = attributes.clone();
        for (name, is_so) in ["b", "i"].into_iter().zip(look) {
            let own = properties.and_then(|its| its.attribute(name));
            if let Some(value) = if is_so { Some("1") } else { own } {
                attributes += &format!(r#" {name}="{value}""#);
            }
        }
        let said = escaped(&said);
        format!("<a:r {NAMESPACES}><a:rPr{attributes}>{children}</a:rPr><a:t>{said}</a:t></a:r>")
    };
    parts.into_iter().map(run).collect()
}
