// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! No updates of the app by itself (`update_band.rs`) in a page nor on Android: the program is the page's, which the app
//! that shows it brings (docs/web-host.md), or the one of the app of Android that holds this library
//! (docs/android-host.md).

use gpui::{Context, Empty};

use super::Root;
use super::tab_stops::Stops;

/// No update was put in, and none did not go through.
pub enum Back {}

#[derive(Default)]
pub(super) struct Updates {
    /// Of a band that is not drawn: none has the keys.
    pub(super) stops: Stops,
}

impl Updates {
    pub(super) fn of_this_build(_: Option<Back>) -> Self {
        Self::default()
    }
}

impl Root {
    /// Nothing is looked for.
    pub(super) fn watch_updates(&mut self, _: &mut Context<Self>) {}

    /// No band.
    pub(super) fn render_update(&self, _: &Context<Self>) -> Option<Empty> {
        None
    }
}
