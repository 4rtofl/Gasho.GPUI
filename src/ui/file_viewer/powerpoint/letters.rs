// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The letters of mathematics that are characters of their own, 「𝑥」 say, as the plain ones in bold or in italics. Few fonts
//! have any of them. PowerPoint has its equations in them, and so has a text that is put there from one.

use icu_normalizer::ComposingNormalizerBorrowed;
use roxmltree::Document;

use super::xml::{A, Edits, child, edited, escaped, is, prefix, set};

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

/// What to write for the runs of the texts in `document`, of `xml`, that have any.
pub(super) fn plain(xml: &str, document: &Document) -> Edits {
    let runs = document.descendants();
    // One of an equation in a picture's place is called so too.
    let runs = runs.filter(|its| is(*its, "r") && its.tag_name().namespace() == Some(A));
    runs.filter_map(|run| {
        let text = child(run, "t")?;
        let said = text
            .first_child()
            .filter(|its| its.is_text() && its.next_sibling().is_none())?;
        let parts = parts(said.text().filter(|its| has_one(its))?);

        let properties = child(run, "rPr");
        let as_run = |(look, its): ([bool; 2], String)| {
            let mut edits = vec![(said.range(), escaped(&its))];
            let looks = ["b", "i"].into_iter().zip(look).filter(|(_, is_so)| *is_so);
            if let Some(properties) = properties {
                edits.extend(looks.map(|(name, _)| set(xml, properties, name, "1")));
            } else {
                let looks: String = looks.map(|(name, _)| format!(r#" {name}="1""#)).collect();
                let at = text.range().start;
                edits.push((at..at, format!("<{}rPr{looks}/>", prefix(xml, run))));
            }
            let start = run.range().start;
            for (range, _) in &mut edits {
                *range = range.start - start..range.end - start;
            }
            edited(&xml[run.range()], edits)
        };
        Some((run.range(), parts.into_iter().map(as_run).collect()))
    })
    .collect()
}

/// The plain one of `character`.
fn letter(character: char) -> String {
    // 「𝜖」 and 「𝜀」 are not the same in an equation, but in what NFKC makes of them.
    let at = u32::from(character).wrapping_sub(0x1D6A8);
    let other = match at % 58 {
        _ if at >= 5 * 58 => None,
        52 => Some('ϵ'),
        53 => Some('ϑ'),
        54 => Some('ϰ'),
        55 => Some('ϕ'),
        56 => Some('ϱ'),
        57 => Some('ϖ'),
        _ => None,
    };
    let its = character.to_string();
    other.map_or_else(
        || ComposingNormalizerBorrowed::new_nfkc().normalize(&its).into_owned(),
        |its| its.to_string(),
    )
}

/// `said` in the plain letters, each part of it that is in one look with which that is.
fn parts(said: &str) -> Vec<([bool; 2], String)> {
    let mut parts = Vec::<([bool; 2], String)>::new();
    for character in said.chars() {
        let its = character.to_string();
        let (look, its) = match look(character) {
            Some(look) => (look, letter(character)),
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
    parts
}
