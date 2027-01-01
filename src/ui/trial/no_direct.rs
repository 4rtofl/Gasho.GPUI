// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! No direct way to gasho-daemon (4rtofl/Gasho.Epic#2164): in Gasho, and where there is no Unix socket. Every screen is
//! of a Gasho server.

use gpui::{AnyElement, Context};

use super::super::Root;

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

/// There is no way to leave, where Gasho Canary has none.
#[cfg(feature = "canary")]
pub(in crate::ui) fn register_from_direct(_: &mut Root, _: &mut Context<Root>) {}

#[cfg(feature = "canary")]
impl Root {
    /// There is none to go back to either.
    pub(in crate::ui) fn back_to_direct(&mut self, _: &mut Context<Self>) {}
}

/// The form to register with has nothing more under its button.
pub(in crate::ui) fn under_register(_: &Root, _idle: bool, _: &Context<Root>) -> Option<AnyElement> {
    None
}

/// The Gasho server alone ends a registration, which the message says.
pub(in crate::ui) fn signed_out_by_daemon(_: &mut Root, _server: &str, _: &mut Context<Root>) {}

pub(in crate::ui) fn registered_from_direct(_: &mut Root, _: &mut Context<Root>) {}
