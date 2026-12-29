// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The Console of a page: what it wrote and what went wrong in it, and that as a file for the agent.

use serde::Deserialize;

use super::address;
use crate::i18n;

/// The answer to [`super::Request::ConsoleGet`]: the newest entries, the oldest of them first.
#[derive(Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Read {
    pub view: String,
    pub request_id: String,
    pub tab: String,
    #[serde(default)]
    pub entries: Vec<Entry>,
    pub error: Option<String>,
}

// Not what the page wrote, which no log keeps.
impl std::fmt::Debug for Read {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Read")
            .field("view", &self.view)
            .field("entries", &self.entries.len())
            .field("error", &self.error)
            .finish_non_exhaustive()
    }
}

#[derive(Clone, PartialEq, Deserialize)]
pub struct Entry {
    pub level: Level,
    pub text: String,
    /// Where it came from ("items.tsx:24").
    pub source: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Error,
    Warning,
    #[serde(other)]
    Info,
}

impl Level {
    fn name(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warning => "warning",
            Self::Info => "info",
        }
    }
}

/// `entries` of the page at `url` as a text: each starts a line with its level, and what follows its first line is
/// indented, so that no text of the page's passes for an entry.
pub fn text(url: &str, entries: &[Entry]) -> String {
    let mut text = i18n::text_with(
        "browser-console-of",
        [
            ("page", one_line(&address::shown(url)).into()),
            ("count", entries.len().into()),
        ],
    );
    text.push('\n');
    for entry in entries {
        text.push_str(&format!("\n[{}] ", entry.level.name()));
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
