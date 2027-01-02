// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The Console of a page: what it wrote and what went wrong in it.

use serde::Deserialize;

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
