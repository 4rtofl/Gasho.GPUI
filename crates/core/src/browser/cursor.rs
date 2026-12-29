// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The cursor of an agent that operates the browser (4rtofl/Gasho.GPUI#818): what gasho-daemon tells before each thing
//! it does, and what the cursor says of it.

use serde::Deserialize;

use crate::i18n;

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

/// What the cursor says, for the person: what the element is called, if it is, with what is said before and after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    pub before: String,
    pub name: Option<String>,
    pub after: String,
}

impl Cursor {
    pub fn words(&self) -> Option<Words> {
        let name = self.name.as_deref().unwrap_or_default();
        let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
        if name.is_empty() {
            let id = match self.action {
                Action::Click => "browser-cursor-click",
                Action::Type => "browser-cursor-type",
                Action::Key => "browser-cursor-key",
                Action::Scroll => "browser-cursor-scroll",
                Action::Navigate => "browser-cursor-navigate",
                Action::Read => "browser-cursor-read",
                Action::Console => "browser-cursor-console",
                Action::Screenshot => "browser-cursor-screenshot",
                Action::Move | Action::Unknown => return None,
            };
            return Some(Words {
                before: i18n::text(id).into(),
                name: None,
                after: String::new(),
            });
        }
        let id = match self.action {
            Action::Move => "browser-cursor-move-of",
            Action::Click => "browser-cursor-click-of",
            Action::Type => "browser-cursor-type-of",
            Action::Key => "browser-cursor-key-of",
            Action::Scroll => "browser-cursor-scroll-of",
            Action::Navigate => "browser-cursor-navigate-of",
            Action::Read => "browser-cursor-read-of",
            Action::Console => "browser-cursor-console-of",
            Action::Screenshot => "browser-cursor-screenshot-of",
            Action::Unknown => return None,
        };
        let (before, after) = i18n::around(id, "name", []);
        Some(Words {
            before,
            name: Some(name),
            after,
        })
    }
}
