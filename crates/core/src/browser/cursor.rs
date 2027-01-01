// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the cursor of an agent that operates the browser says of what it does (4rtofl/Gasho.GPUI#818).

pub use gasho_gpui_protocol::browser::cursor::*;

use crate::i18n;

/// What the cursor says, for the person: what the element is called, if it is, with what is said before and after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    pub before: String,
    pub name: Option<String>,
    pub after: String,
}

pub fn words(cursor: &Cursor) -> Option<Words> {
    let name = cursor.name.as_deref().unwrap_or_default();
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() {
        let id = match cursor.action {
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
    let id = match cursor.action {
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
