// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! No updates of the app by itself (`app_update.rs`) in a page nor on Android: the program is the page's, which the app
//! that shows it brings (docs/web-host.md), or the one of the app of Android that holds this library
//! (docs/android-host.md).

use gpui::Context;

use super::Root;
use super::devices::AppUpdate;
use super::tab_stops::Stops;

/// No update was put in, and none did not go through.
pub enum Back {}

#[derive(Default)]
pub(super) struct Updates;

impl Updates {
    pub(super) fn of_this_build(_: Option<Back>) -> Self {
        Self
    }

    /// None is known of.
    pub(super) fn newer(&self) -> bool {
        false
    }
}

impl Root {
    /// Nothing is looked for.
    pub(super) fn watch_updates(&mut self, _: &mut Context<Self>) {}

    /// The card has this app's version only.
    pub(super) fn app_update(&self, _: &Stops, _: &Context<Self>) -> AppUpdate {
        AppUpdate::default()
    }

    /// None is offered, and so none is asked for.
    pub(super) fn start_update(&mut self, _: &mut Context<Self>) {}
}
