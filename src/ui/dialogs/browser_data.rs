// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Clearing the cookies and the data a session's browser keeps, from 「その他」 of the IntegratedBrowser.

use gasho_gpui::i18n;
use gpui::{IntoElement, SharedString};

use super::Asked;

pub struct BrowserData {
    /// The session whose browser it clears: its working server and its id.
    pub(in crate::ui) of: (String, String),
    /// The session's name.
    session: String,
    /// The `browser.data.clear` not answered yet.
    pub(in crate::ui) busy: Option<Asked>,
}

impl BrowserData {
    pub fn new(of: (String, String), session: String) -> Self {
        Self {
            of,
            session,
            busy: None,
        }
    }

    /// The answer to `request_id`, if it is its: whether the dialog closes.
    pub(in crate::ui) fn answered(&mut self, request_id: &str, error: Option<String>) -> Option<bool> {
        let asked = Asked::take(&mut self.busy, request_id)?;
        let cleared = error.is_none();
        match error {
            Some(error) => asked.answer.failed(SharedString::from(error)),
            None => asked.answer.done(),
        }
        Some(cleared)
    }

    pub(in crate::ui) fn connection_lost(&mut self) {
        Asked::lose(&mut self.busy);
    }
}

/// What the dialog says under its title.
pub(super) fn body(d: &BrowserData) -> impl IntoElement + use<> {
    i18n::text_with("browser-data-note", [("session", d.session.as_str().into())])
}
