// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! wasm-plugins in Gasho Canary on a computer: the views of plugins of plugin API 2, and the app parts that draw them.

use gasho_gpui::state::HubToClient;
use gpui::{AnyElement, Context, Pixels, Point, Window};

use super::super::{Live, Root, plugin_view};

/// The views of plugins of plugin API 2 (wasm-plugins, 4rtofl/Gasho.Epic#1177), and the app parts that draw them
/// (`ui/plugin_view.rs`).
pub(in crate::ui) use plugin_view::Views as PluginViews;

/// The plugins or the working servers changed: the app parts follow.
pub(in crate::ui) fn plugin_views_changed(root: &mut Root, cx: &mut Context<Root>) {
    root.plugin_views_changed(cx);
}

/// What gasho-hub said that is the plugins' views' (their trees, their handlers' answers, what changed of them):
/// whether it was.
pub(in crate::ui) fn plugin_view_message(root: &mut Root, message: &HubToClient, cx: &mut Context<Root>) -> bool {
    root.plugin_view_message(message, cx)
}

/// The conversation's text picked, let go of at `at`, offers what the plugins add to it there.
pub(in crate::ui) fn text_picked(root: &mut Root, at: Point<Pixels>, cx: &mut Context<Root>) {
    root.text_picked(at, cx);
}

/// A press in the conversation out of the bubble: it goes.
pub(in crate::ui) fn close_plugin_views(root: &mut Root, cx: &mut Context<Root>) {
    root.close_plugin_views(cx);
}

/// The menu of the text picked, or the view open in the bubble, over the conversation.
pub(in crate::ui) fn plugin_bubble(live: &Live, window: &Window, cx: &mut Context<Root>) -> Option<AnyElement> {
    plugin_view::bubble(live, window, cx)
}
