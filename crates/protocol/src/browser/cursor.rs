// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The cursor of an agent that operates the browser (4rtofl/Gasho.GPUI#818): what gasho-daemon tells before each thing
//! it does.

use serde::Deserialize;

/// What an agent is about to do in the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Move,
    Click,
    Type,
    Key,
    Scroll,
    Navigate,
    Read,
    Console,
    Screenshot,
    #[serde(other)]
    Unknown,
}

/// What the agent does next in `tab`, told before it does.
#[derive(Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Cursor {
    pub view: String,
    pub tab: String,
    pub action: Action,
    /// How long until it does, in ms: the cursor is there by then.
    #[serde(default)]
    pub in_ms: u64,
    /// Where, in the page; none, for what has no place.
    pub x: Option<f32>,
    pub y: Option<f32>,
    /// What the element there is called.
    pub name: Option<String>,
}

// Not what the page says, which no log keeps.
impl std::fmt::Debug for Cursor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Cursor")
            .field("tab", &self.tab)
            .field("action", &self.action)
            .field("in_ms", &self.in_ms)
            .finish_non_exhaustive()
    }
}
