// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「ヘッダーを Dynamic Island にする」 in 設定 › 表示 (the trial feature header-island, 4rtofl/Gasho.GPUI#1071, Gasho Canary's
//! alone): whether the header over a session is an island over the conversation
//! ([`session_header::island`](super::super::session_header::island)), or its row. It is kept on this device, off at
//! first.

use gasho_gpui::config::Config;
use gasho_gpui::i18n;
use gpui::{Context, Div, prelude::*};

use super::super::Root;
use super::super::tab_stops::{BUTTON_KEYS, act, pressable};
use super::super::theme::switch;
use super::super::tooltip;
use super::{Page, error, headed, notes};

#[cfg(all(test, target_os = "linux"))]
mod tests;

/// What names the card and its switch.
const KEY: &str = "island-header";

/// Whether the header is an island, as the settings kept it.
pub(in crate::ui) fn chosen(saved: Option<&Config>) -> bool {
    saved.is_some_and(|saved| saved.island_header)
}

/// What 「設定を探す」 finds the card by, besides the words of 「表示」.
pub(in crate::ui) fn words() -> String {
    i18n::text("settings-island-header").into()
}

pub(in crate::ui) fn card(page: &Page, cx: &Context<Root>) -> Div {
    let on = page.island.on;
    let name = i18n::text("settings-island-header");
    let switch = pressable(
        switch(KEY, on, true)
            .debug_selector(|| KEY.into())
            .tooltip(tooltip::text(name.clone())),
        &page.settings.stops.get(KEY, cx),
        BUTTON_KEYS,
        Some(act(cx, move |this, _, cx| this.set_island_header(!on, cx))),
    );
    headed(
        KEY.to_owned(),
        (Some("panel-top-open"), name.into()),
        Some(i18n::text("settings-island-header-description").into()),
        Some(switch),
        notes(error(page.island.error.as_ref())),
        page.settings,
        cx,
    )
}

impl Root {
    /// Has the header be an island, or its row, at once, and keeps it for the next run.
    pub(in crate::ui) fn set_island_header(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.task.is_some() {
            return;
        }
        self.island.on = on;
        self.island.fold();
        self.island.error = self
            .save_config(|saved| saved.island_header = on)
            .err()
            .map(|e| i18n::text_with("settings-island-header-not-saved", [("error", e.into())]).into());
        cx.notify();
    }
}
