// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Gasho's: the settings have no 「ログ」 (no log-view), and no log is asked for.

use gasho_gpui::state::HubToClient;
use gpui::{AnyElement, App, Context, Entity, SharedString, Window};

use super::super::Root;
use super::super::input::TextInput;

pub(in crate::ui) fn logs_name() -> Option<SharedString> {
    None
}

pub(in crate::ui) fn logs_layer(_: &Root, _: &App) -> Option<AnyElement> {
    None
}

pub(in crate::ui) fn logs_message(_: &mut Root, _: &HubToClient, _: &mut Context<Root>) -> bool {
    false
}

pub(in crate::ui) fn logs_changed(_: &Root, _: &mut Context<Root>) {}

pub(in crate::ui) fn logs_connection(_: &mut Root, _: &mut Context<Root>) {}

pub(in crate::ui) fn logs_field<'a>(_: &'a Root, _: &'a App) -> Option<&'a Entity<TextInput>> {
    None
}

pub(in crate::ui) fn picked_of_logs(_: &Root, _: &Window, _: &App) -> Option<String> {
    None
}
