// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「worker・子の通知」 under the kinds of 「この端末に通知する」 in 設定 › 通知 (the trial feature worker-notices,
//! 4rtofl/Gasho.Epic#2278, Gasho Canary's alone): whether this device is told that a session another one started ended
//! its turn or waits for input ([`gasho_gpui::trial::can_be_muted`]).

use gasho_gpui::config::Notify;
use gasho_gpui::i18n;
use gpui::{AnyElement, Context};

use super::super::Root;
use super::super::tab_stops::act;
use super::{Settings, kind_row};

/// What 「設定を探す」 finds it by, besides the words of 「通知」.
pub(in crate::ui) fn words() -> String {
    i18n::text("settings-notify-workers").into()
}

pub(in crate::ui) fn row(notify: &Notify, settings: &Settings, cx: &Context<Root>) -> AnyElement {
    let muted = notify.workers_muted;
    kind_row(
        0,
        "notify-workers",
        "settings-notify-workers",
        "settings-notify-workers-note",
        !muted,
        true,
        settings,
        Some(act(cx, move |this, _, cx| {
            this.set_notify(|notify| notify.workers_muted = !muted, cx)
        })),
        cx,
    )
}
