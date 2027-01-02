// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Where the screens meet 設定 › ログ (the trial feature log-view, 4rtofl/Gasho.Epic#2233): the run logs of a gasho-daemon,
//! of gasho-hub and of a gasho-senju ([`logs`]).

use gasho_gpui::i18n;
use gasho_gpui::state::HubToClient;
use gpui::{AnyElement, App, Context, Entity, SharedString, Window};

use super::super::Root;
use super::super::input::TextInput;
use super::super::settings::logs;

/// Its name in the list of the settings.
pub(in crate::ui) fn logs_name() -> Option<SharedString> {
    Some(i18n::text("settings-logs").into())
}

/// What it holds, over the dialog of the settings, while it is shown.
pub(in crate::ui) fn logs_layer(root: &Root, cx: &App) -> Option<AnyElement> {
    logs::layer(root, cx)
}

/// Takes a message of it: whether it was one.
pub(in crate::ui) fn logs_message(root: &mut Root, message: &HubToClient, cx: &mut Context<Root>) -> bool {
    root.logs_message(message, cx)
}

/// The window's state changed.
pub(in crate::ui) fn logs_changed(root: &Root, cx: &mut Context<Root>) {
    root.logs_changed(cx);
}

/// The connection was lost, or is there again.
pub(in crate::ui) fn logs_connection(root: &mut Root, cx: &mut Context<Root>) {
    root.logs_connection(cx);
}

/// The field that looks for words in them, while they are shown.
pub(in crate::ui) fn logs_field<'a>(root: &'a Root, cx: &'a App) -> Option<&'a Entity<TextInput>> {
    logs::field(root, cx)
}

/// What is picked of them, for Ctrl+C.
pub(in crate::ui) fn picked_of_logs(root: &Root, window: &Window, cx: &App) -> Option<String> {
    logs::picked_text(root, window, cx)
}
