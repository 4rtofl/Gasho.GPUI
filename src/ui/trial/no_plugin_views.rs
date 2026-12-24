// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! No wasm-plugins: in Gasho, and in Gasho Canary on the web, where there is no wasmtime to run an app part with.

use gasho_gpui::state::HubToClient;
use gpui::{AnyElement, Context, Pixels, Point, Window};

use super::super::{Live, Root};

/// No plugin's view of plugin API 2 is drawn, and no app part runs (no wasm-plugins): nothing is kept for them.
#[derive(Default)]
pub(in crate::ui) struct PluginViews {
    _none: (),
}

impl PluginViews {
    /// No app part waits for an answer of gasho-hub's.
    pub(in crate::ui) fn answer(&self, _: &HubToClient) -> bool {
        false
    }

    pub(in crate::ui) fn connection_lost(&self) {}

    /// Nothing is written in a view.
    #[cfg(not(target_family = "wasm"))]
    pub(in crate::ui) fn written(&self, _: &gpui::App) -> bool {
        false
    }
}

/// The plugins or the working servers changed: no app part follows them.
pub(in crate::ui) fn plugin_views_changed(_: &mut Root, _: &mut Context<Root>) {}

/// What gasho-hub says of plugins' views is none of this app's, which asks for none: it goes on its way.
pub(in crate::ui) fn plugin_view_message(_: &mut Root, _: &HubToClient, _: &mut Context<Root>) -> bool {
    false
}

/// The conversation's text picked offers no plugin's view.
pub(in crate::ui) fn text_picked(_: &mut Root, _: Point<Pixels>, _: &mut Context<Root>) {}

pub(in crate::ui) fn close_plugin_views(_: &mut Root, _: &mut Context<Root>) {}

/// Nothing over the conversation.
pub(in crate::ui) fn plugin_bubble(_: &Live, _: &Window, _: &mut Context<Root>) -> Option<AnyElement> {
    None
}
