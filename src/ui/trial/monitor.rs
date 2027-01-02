// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Where the screens meet 設定 › モニタ (the trial feature monitor, 4rtofl/Gasho.Epic#2234): what a working server's
//! hardware does ([`monitor`]).

use gasho_gpui::i18n;
use gasho_gpui::state::HubToClient;
use gpui::{AnyElement, App, Context, SharedString};

use super::super::Root;
use super::super::settings::monitor;

/// Its name in the list of the settings.
pub(in crate::ui) fn monitor_name() -> Option<SharedString> {
    Some(i18n::text("settings-monitor").into())
}

/// What it holds, over the dialog of the settings, while it is shown.
pub(in crate::ui) fn monitor_layer(root: &Root, cx: &App) -> Option<AnyElement> {
    monitor::layer(root, cx)
}

/// Takes a message of it: whether it was one.
pub(in crate::ui) fn monitor_message(root: &mut Root, message: &HubToClient, cx: &mut Context<Root>) -> bool {
    root.monitor_message(message, cx)
}

/// The window's state changed.
pub(in crate::ui) fn monitor_changed(root: &Root, cx: &mut Context<Root>) {
    root.monitor_changed(cx);
}

/// The window came in front, or is there no longer.
pub(in crate::ui) fn sync_monitor(root: &mut Root, cx: &mut Context<Root>) {
    root.sync_monitor(cx);
}

/// The connection was lost, or is there again.
pub(in crate::ui) fn monitor_connection(root: &mut Root, cx: &mut Context<Root>) {
    root.monitor_connection(cx);
}
