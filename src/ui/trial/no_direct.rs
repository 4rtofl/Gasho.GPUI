// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! No direct way to gasho-daemon (4rtofl/Gasho.Epic#2164): in Gasho, and where there is no Unix socket. Every screen is
//! of a Gasho server.

use gpui::{AnyElement, Context};

use super::super::devices::Devices;
use super::super::{Root, anim::Slots};

/// Nothing is kept of it.
#[derive(Default)]
pub(in crate::ui) struct LeftDirect {
    _none: (),
}

impl LeftDirect {
    pub(in crate::ui) fn server(&self) -> Option<&str> {
        None
    }
}

/// The 端末 screen has the Gasho server's card.
pub(in crate::ui) fn direct_card(_: &Root, _: &Devices, _: &Slots, _: &Context<Root>) -> Option<AnyElement> {
    None
}

/// The form to register with has nothing more under its button.
pub(in crate::ui) fn under_register(_: &Root, _idle: bool, _: &Context<Root>) -> Option<AnyElement> {
    None
}

/// The Gasho server alone ends a registration, which the message says.
pub(in crate::ui) fn signed_out_by_daemon(_: &mut Root, _server: &str, _: &mut Context<Root>) {}

pub(in crate::ui) fn registered_from_direct(_: &mut Root, _: &mut Context<Root>) {}
