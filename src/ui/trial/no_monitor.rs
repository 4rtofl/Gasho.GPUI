// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Gasho's: the settings have no 「モニタ」 (no monitor), and gasho-hub is told of none.

use gasho_gpui::state::HubToClient;
use gpui::{AnyElement, App, Context, SharedString};

use super::super::Root;

pub(in crate::ui) fn monitor_name() -> Option<SharedString> {
    None
}

pub(in crate::ui) fn monitor_layer(_: &Root, _: &App) -> Option<AnyElement> {
    None
}

pub(in crate::ui) fn monitor_message(_: &mut Root, _: &HubToClient, _: &mut Context<Root>) -> bool {
    false
}

pub(in crate::ui) fn monitor_changed(_: &Root, _: &mut Context<Root>) {}

pub(in crate::ui) fn sync_monitor(_: &mut Root, _: &mut Context<Root>) {}

pub(in crate::ui) fn monitor_connection(_: &mut Root, _: &mut Context<Root>) {}
