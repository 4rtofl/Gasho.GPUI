// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! No server setup in Gasho: a device registered nowhere opens on the screen to register at, as ever.

use gasho_gpui::state::HubToClient;
use gpui::{AnyElement, AnyView, App, Context};

use super::super::Root;

/// Nothing is kept of a setup.
#[derive(Default)]
pub(in crate::ui) struct ServerSetup {
    _none: (),
}

impl ServerSetup {
    fn is_shown(&self) -> bool {
        false
    }
}

pub(in crate::ui) fn open_server_setup(_: &mut Root, _: &mut Context<Root>) {}

pub(in crate::ui) fn server_setup_signed_out(_: &mut Root, _: &mut Context<Root>) {}

pub(in crate::ui) fn server_setup_shown(root: &Root) -> bool {
    root.setup.is_shown()
}

pub(in crate::ui) fn server_setup_view(_: &Root) -> Option<AnyView> {
    None
}

pub(in crate::ui) fn server_setup_back(_: &Root, _: &Context<Root>) -> Option<AnyElement> {
    None
}

pub(in crate::ui) fn server_setup_change(_: &mut Root, _: &mut Context<Root>) -> bool {
    false
}

pub(in crate::ui) fn server_setup_message(_: &mut Root, _: &HubToClient, _: &mut Context<Root>) -> bool {
    false
}

pub(in crate::ui) fn server_setup_lost(_: &Root, _: &mut Context<Root>) {}

pub(in crate::ui) fn server_setup_follow(_: &mut Root, _: &mut Context<Root>) {}

pub(in crate::ui) fn setup_over_view(_: &Root) -> Option<AnyView> {
    None
}

pub(in crate::ui) fn setup_over_asks(_: &Root, _: &App) -> bool {
    false
}
