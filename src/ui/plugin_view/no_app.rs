// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! No app parts on the web, which has no wasmtime, nor on Android: a view goes to the next of its parts, and none is
//! ever asked here.

use gasho_gpui::i18n;
use gasho_gpui::plugin_host::Now;
use gasho_gpui::plugin_views::ViewOpen;
use gasho_gpui::state::HubToClient;
use gpui::{App, Context, Entity};
use serde_json::Value;

use super::super::Root;
use super::view::PluginView;

/// Why no app part runs, by its id.
const NOT_HERE: &str = "plugins-part-not-here";

#[derive(Default)]
pub(super) struct Apps;

impl Apps {
    pub(super) fn answer(&self, _: &HubToClient) -> bool {
        false
    }

    pub(super) fn connection_lost(&self) {}

    pub(super) fn refreshed(&self, _plugin: &str) {}

    pub(super) fn close(&self, _plugin: &str, _instance: &str) {}
}

impl Root {
    pub(super) fn app_parts_changed(&mut self, _: &mut Context<Self>) -> Vec<String> {
        Vec::new()
    }

    pub(super) fn app_part_ended(&self, _: &Entity<PluginView>, _: &App) -> bool {
        false
    }

    pub(super) fn render_app_part(
        &mut self,
        _plugin: &str,
        _instance: &str,
        _n: u64,
        _open: &ViewOpen,
        _told: Option<(Now, Vec<String>)>,
        _: &mut Context<Self>,
    ) -> Result<(), String> {
        Err(i18n::text(NOT_HERE).into())
    }

    pub(super) fn app_part_event(
        &mut self,
        _plugin: &str,
        instance: &str,
        n: u64,
        _event: Value,
        cx: &mut Context<Self>,
    ) {
        self.plugin_event_said(instance, n, Err(i18n::text(NOT_HERE).into()), cx);
    }
}
