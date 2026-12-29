// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The HTML of a page as it was put in the reply, read a part at a time, and as it is shown: a page's own text, which
//! may be written to be read as something else.

use std::ops::Range;

use serde::Deserialize;

/// The most characters a row has: a page is often a line of a whole program.
const ROW: usize = 200;

/// A part of the source: `next` is where the next starts.
#[derive(Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Source {
    pub view: String,
    pub request_id: String,
    pub page: String,
    pub offset: u64,
    #[serde(default)]
    pub text: String,
    pub next: Option<u64>,
    pub error: Option<String>,
}

// Not the text, which no log keeps.
impl std::fmt::Debug for Source {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Source")
            .field("view", &self.view)
            .field("offset", &self.offset)
            .field("text", &self.text.len())
            .field("error", &self.error)
            .finish_non_exhaustive()
    }
}

/// The rows `text` is shown in: its lines, a long one cut in several.
pub fn rows(text: &str) -> Vec<Range<usize>> {
    let mut rows = Vec::new();
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        let end = at + line.trim_end_matches(['\n', '\r']).len();
        let mut start = at;
        while let Some((cut, _)) = text[start..end].char_indices().nth(ROW) {
            rows.push(start..start + cut);
            start += cut;
        }
        rows.push(start..end);
        at += line.len();
    }
    rows
}

/// A row as it is shown: the characters that turn the direction of what follows are written out, for the text to be in
/// the order it is in the file.
pub fn shown(row: &str) -> String {
    let mut shown = String::with_capacity(row.len());
    for c in row.chars() {
        match c {
            '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' => {
                shown.push_str(&format!("[U+{:04X}]", c as u32));
            }
            '\t' => shown.push_str("    "),
            c if c.is_control() => shown.push(' '),
            c => shown.push(c),
        }
    }
    shown
}
