// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! wasm-plugins in Gasho Canary: the views of plugins of plugin API 2 (`ui/plugin_view.rs`), and, on a computer, the app
//! parts that draw them.

use gasho_gpui::state::HubToClient;
use gpui::{AnyElement, App, Context, Entity, IntoElement, Pixels, Point, Window};

use super::super::input::TextInput;
use super::super::sidebar::items::Item;
use super::super::{Live, Root, Screen, plugin_view};

/// The views of plugins of plugin API 2 (wasm-plugins, 4rtofl/Gasho.Epic#1177), and the app parts that draw them
/// (`ui/plugin_view.rs`).
pub(in crate::ui) use plugin_view::Views as PluginViews;

fn views(root: &Root) -> Option<&PluginViews> {
    match &root.screen {
        Screen::Connected(live) => Some(&live.plugin_views),
        _ => None,
    }
}

/// The plugins or the working servers changed: the views, and the app parts, follow.
pub(in crate::ui) fn plugin_views_changed(root: &mut Root, cx: &mut Context<Root>) {
    root.plugin_views_changed(cx);
}

/// The connection to gasho-hub ended: what the views asked of it has no answer to come.
pub(in crate::ui) fn plugin_views_lost(root: &mut Root, cx: &mut Context<Root>) {
    root.plugin_views_lost(cx);
}

/// The connection came back: the views open are asked for again.
pub(in crate::ui) fn plugin_views_connected(root: &mut Root, cx: &mut Context<Root>) {
    root.plugin_views_connected(cx);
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
    root.close_bubble(cx);
}

/// [`Root`] is being drawn again: the views follow what it shows.
pub(in crate::ui) fn follow_plugin_views(root: &Root, cx: &mut Context<Root>) {
    if let Some(views) = views(root) {
        views.forget_rooms(cx);
    }
    root.follow_bubble(cx);
    root.follow_plugin_pages(cx);
}

/// What draws the views, over [`Root`].
pub(in crate::ui) fn plugin_layer(root: &Root) -> Option<impl IntoElement + use<>> {
    views(root)?.layer()
}

/// The text fields of the views.
pub(in crate::ui) fn plugin_view_fields(root: &Root) -> impl Iterator<Item = &Entity<TextInput>> {
    views(root).into_iter().flat_map(|views| views.fields())
}

/// Whether a view, or a control in one, has the focus.
pub(in crate::ui) fn plugin_views_focused(root: &Root, window: &Window, cx: &App) -> bool {
    views(root).is_some_and(|views| views.focused(window, cx))
}

/// Tab (Shift+Tab `back`) goes round what is in the bubble while it is open: whether it did.
pub(in crate::ui) fn tab_plugin_views(root: &Root, back: bool, window: &mut Window, cx: &mut App) -> bool {
    root.tab_bubble(back, window, cx)
}

/// Esc closes the list open in a view, or the bubble: whether it did.
pub(in crate::ui) fn escape_plugin_views(root: &mut Root, window: &Window, cx: &mut Context<Root>) -> bool {
    root.escape_plugin_views(window, cx)
}

/// What had the focus is no longer drawn: whether it was a view's, and the view took it.
pub(in crate::ui) fn plugin_view_focus_lost(root: &Root, window: &mut Window, cx: &mut Context<Root>) -> bool {
    root.plugin_focus_lost(window, cx)
}

/// Brings the control of a view with the focus into view.
pub(in crate::ui) fn reveal_in_plugin_views(root: &Root, window: &Window, cx: &App) {
    root.reveal_in_plugin_view(window, cx);
}

/// The plugin's page open, with the panel beside it, `width` wide.
pub(in crate::ui) fn plugin_page(root: &Root, width: f32, window: &Window, cx: &Context<Root>) -> AnyElement {
    plugin_view::pages::render(root, width, window, cx)
}

/// The heading of the panel that takes the place of a plugin's page in a narrow window, for the top bar.
pub(in crate::ui) fn plugin_panel_bar(root: &Root, cx: &Context<Root>) -> Option<AnyElement> {
    plugin_view::pages::panel_bar(root, cx)
}

/// The sidebar's items that open the plugins' pages.
pub(in crate::ui) fn plugin_page_items(live: &Live) -> Vec<Item> {
    plugin_view::pages::sidebar_items(live)
}

/// The view of the settings of the plugin whose detail is open.
pub(in crate::ui) fn plugin_settings(live: &Live, cx: &Context<Root>) -> Option<AnyElement> {
    plugin_view::pages::settings(live, cx)
}

/// The text fields of [`plugin_settings`].
pub(in crate::ui) fn plugin_settings_fields(root: &Root) -> impl Iterator<Item = &Entity<TextInput>> {
    let live = match &root.screen {
        Screen::Connected(live) => Some(live),
        _ => None,
    };
    (live.into_iter()).flat_map(|live| plugin_view::pages::settings_fields(live))
}
