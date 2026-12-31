// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「#番号 のリポジトリを文脈から推定する」 in 設定 › 表示 (4rtofl/Gasho.Epic#2117, 4rtofl/Gasho.GPUI#1166,
//! Gasho Canary's alone): whether bare `#number` references are resolved from conversation context with Claude Code's
//! Haiku. Kept on this device, on by default.

use gasho_gpui::config::Config;
use gasho_gpui::i18n;
use gpui::{Context, Div, SharedString, prelude::*};

use super::super::Root;
use super::super::tab_stops::{BUTTON_KEYS, act, pressable};
use super::super::theme::switch;
use super::super::tooltip;
use super::{Page, error, headed, notes};

#[cfg(all(test, target_os = "linux"))]
mod tests;

/// What names the card and its switch.
const KEY: &str = "github-ref-context";

/// Current state of the context-resolution toggle and its last save error.
pub(in crate::ui) struct State {
    pub(in crate::ui) on: bool,
    pub(in crate::ui) error: Option<SharedString>,
}

impl State {
    pub(in crate::ui) fn new(on: bool) -> Self {
        Self { on, error: None }
    }
}

/// Whether context resolution is enabled, as the settings kept it (on by default).
pub(in crate::ui) fn chosen(saved: Option<&Config>) -> bool {
    saved.is_none_or(Config::github_ref_context_enabled)
}

/// What 「設定を探す」 finds the card by, besides the words of 「表示」.
pub(in crate::ui) fn words() -> String {
    format!(
        "{} {}",
        i18n::text("settings-github-ref-context"),
        i18n::text("settings-github-ref-context-description")
    )
}

pub(in crate::ui) fn card(page: &Page, cx: &Context<Root>) -> Div {
    let on = page.ref_context.on;
    let name = i18n::text("settings-github-ref-context");
    let switch = pressable(
        switch(KEY, on, true)
            .debug_selector(|| KEY.into())
            .tooltip(tooltip::text(name.clone())),
        &page.settings.stops.get(KEY, cx),
        BUTTON_KEYS,
        Some(act(cx, move |this, _, cx| this.set_github_ref_context(!on, cx))),
    );
    headed(
        KEY.to_owned(),
        (Some("git-pull-request"), name.into()),
        Some(i18n::text("settings-github-ref-context-description").into()),
        Some(switch),
        notes(error(page.ref_context.error.as_ref())),
        page.settings,
        cx,
    )
}

impl Root {
    /// Toggles context-based `#number` repository inference and persists the choice on this device.
    pub(in crate::ui) fn set_github_ref_context(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.task.is_some() {
            return;
        }
        self.ref_context.on = on;
        if let Some(detail) = self.detail_mut() {
            detail.ref_context = on;
        }
        self.ref_context.error = self
            .save_config(|saved| saved.github_ref_context = Some(on))
            .err()
            .map(|e| i18n::text_with("settings-github-ref-context-not-saved", [("error", e.into())]).into());
        if on {
            self.resolve_github_refs(cx);
        }
        self.conversation_shows(cx);
        cx.notify();
    }
}
