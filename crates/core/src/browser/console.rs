// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The Console of a page: what it wrote and what went wrong in it, and that as a file for the agent.

pub use gasho_gpui_protocol::browser::console::*;

use super::address;
use crate::not_shown;

/// What the agent is told `level` as.
fn name(level: Level) -> &'static str {
    match level {
        Level::Error => "error",
        Level::Warning => "warning",
        Level::Info => "info",
    }
}

/// `entries` of the page at `url` as a text: each starts a line with its level, and what follows its first line is
/// indented, so that no text of the page's passes for an entry.
pub fn text(url: &str, entries: &[Entry]) -> String {
    let page = one_line(&address::shown(url));
    // The agent is told in the same words whichever language the screens are in.
    let mut text = not_shown!(format!("{page} の Console（{} 件）\n", entries.len()));
    for entry in entries {
        text.push_str(&format!("\n[{}] ", name(entry.level)));
        for (i, line) in entry.text.lines().enumerate() {
            if i > 0 {
                text.push_str("\n    ");
            }
            text.push_str(&one_line(line));
        }
        if let Some(source) = &entry.source {
            text.push_str(&format!("\n    ({})", one_line(source)));
        }
    }
    text.push('\n');
    text
}

fn one_line(text: &str) -> String {
    text.chars()
        .map(|c| {
            if super::breaks_a_line(c) || c.is_control() && c != '\t' {
                ' '
            } else {
                c
            }
        })
        .collect()
}
