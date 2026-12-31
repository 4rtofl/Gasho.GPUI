// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Asking the person before a part of a plugin's view does what it does (the trial feature wasm-plugins, Gasho Canary's
//! alone): a button, an item of a menu or a form's button with `confirm` (WIT `parts-2.confirmation`), as gasho-web's
//! `Question` asks, so that the same part asks the same in both: its label over the text, and 「やめる」 beside a button
//! that says the label again, or what the `confirm` has it say. The view does it only when the person says yes, only
//! while it is still open, and as what was asked about is then.

use std::time::Duration;

use gasho_gpui::i18n;
use gasho_gpui::plugin_tree::{Confirm, MenuEntry, Part, Press, Submit};
use gasho_gpui_ui_kit::confirm::ConfirmText;
use gpui::{App, FocusHandle, SharedString, div, prelude::*};
use web_time::Instant;

use super::super::theme::*;

/// How long a question takes no yes from when it shows (gasho-web's `GUARD_MS`): a press meant for what was there before
/// it is no answer.
const SHUT: Duration = Duration::from_millis(500);

/// What a yes has the view do.
#[derive(Clone, PartialEq)]
pub enum PluginAsks {
    /// This press of the node, or of an item of the menu it is.
    Press(Press),
    /// The form sent by this one of its buttons.
    Submit(Submit),
}

impl PluginAsks {
    /// Whether `part` still does it.
    pub fn is_of(&self, part: &Part) -> bool {
        match (self, part) {
            (Self::Press(asked), Part::Menu { entries, .. }) => entries
                .iter()
                .any(|entry| matches!(entry, MenuEntry::Item(item) if item.press == *asked)),
            (Self::Press(asked), Part::Button { press, .. }) => press == asked,
            (Self::Submit(asked), Part::Form { submits, .. }) => submits.contains(asked),
            _ => false,
        }
    }
}

#[derive(Clone)]
pub struct PluginButtonAsk {
    /// The view the part is of (its `instance`).
    pub instance: String,
    /// What the part is kept by there.
    pub of: String,
    pub asks: PluginAsks,
    pub confirm: Confirm,
    /// What the part is called: the heading, and the button that says yes unless the `confirm` names it.
    pub label: String,
    /// The part is `danger`: so is the button that says yes.
    pub danger: bool,
    /// When it was asked.
    pub since: Instant,
    /// The plugin's detail it was asked in, which it is over and gives way to again.
    pub over: Option<OverDetail>,
}

/// The detail of a plugin, open under a question of the view of its settings.
#[derive(Clone)]
pub struct OverDetail {
    pub plugin: String,
    /// What has the focus back as the detail closes.
    pub opener: Option<FocusHandle>,
}

impl PluginButtonAsk {
    /// Until when it takes no yes.
    pub fn shut_until(&self) -> Instant {
        self.since + SHUT
    }

    /// Whether it takes no yes yet.
    pub fn is_shut(&self, cx: &App) -> bool {
        cx.background_executor().now() < self.shut_until()
    }
}

/// What it asks, and its button. It closes as the person says yes: nothing is said of it being done.
pub(super) fn text(d: &PluginButtonAsk) -> ConfirmText {
    let named = |name: &str, or: &str| {
        if name.is_empty() {
            or.to_owned()
        } else {
            name.to_owned()
        }
    };
    let yes = SharedString::from(named(
        d.confirm.button.as_deref().unwrap_or_default(),
        &named(&d.label, &i18n::text("dialogs-plugin-button-yes")),
    ));
    ConfirmText {
        title: named(&d.label, &i18n::text("dialogs-plugin-button-title")).into(),
        working: yes.clone(),
        confirm: yes,
    }
}

/// What it says under its title. `whitespace-pre-wrap`: gpui draws each line of a text on a line of its own, and wraps
/// them.
pub(super) fn body(d: &PluginButtonAsk) -> impl IntoElement + use<> {
    let detail = d.confirm.detail.clone();
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(div().text_color(FOREGROUND()).child(d.confirm.text.clone()))
        .children(detail.map(|detail| div().text_color(MUTED_FG()).child(detail)))
}
