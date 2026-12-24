// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! wasm-plugins in Gasho Canary: the views of plugins of plugin API 2 (`ui/plugin_view.rs`), and, on a computer, the app
//! parts that draw them.

use gasho_gpui::state::HubToClient;
use gpui::{App, Context, Entity, FocusHandle, IntoElement, Pixels, Point, Window};

use super::super::input::TextInput;
use super::super::{Root, Screen, plugin_view, terminal};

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

/// Takes what gasho-hub said of a conversation a view shows, or of what was sent from its message box: whether it is of
/// no one else.
pub(in crate::ui) fn plugin_talk_message(root: &mut Root, message: &HubToClient, cx: &mut Context<Root>) -> bool {
    root.plugin_talk_message(message, cx)
}

/// The sessions whose conversations the views show, by their working server and id.
pub(in crate::ui) fn plugin_talks(views: &PluginViews) -> Vec<(String, String)> {
    views.talks()
}

/// The terminals in the views, and their focus.
pub(in crate::ui) fn plugin_terminals(root: &Root) -> impl Iterator<Item = (&Entity<terminal::Panel>, &FocusHandle)> {
    views(root).into_iter().flat_map(|views| views.terminals())
}

/// The conversation's text picked, let go of at `at`, offers what the plugins add to it there.
pub(in crate::ui) fn text_picked(root: &mut Root, at: Point<Pixels>, cx: &mut Context<Root>) {
    root.text_picked(at, cx);
}

/// A press in the conversation, the `clicks`th in a row, out of the bubble: it goes, unless the press is the rest of
/// those in it, which the conversation is to leave alone (whether it is).
pub(in crate::ui) fn press_beside_plugin_views(root: &mut Root, clicks: usize, cx: &mut Context<Root>) -> bool {
    root.press_beside_bubble(clicks, cx)
}

/// [`Root`] is being drawn again: the views follow what it shows.
pub(in crate::ui) fn follow_plugin_views(root: &Root, cx: &mut Context<Root>) {
    if let Some(views) = views(root) {
        views.forget_rooms(cx);
    }
    root.follow_bubble(cx);
}

/// What draws the views, over [`Root`].
pub(in crate::ui) fn plugin_layer(root: &Root) -> Option<impl IntoElement + use<>> {
    views(root)?.layer()
}

/// The text fields of the views.
pub(in crate::ui) fn plugin_view_fields(root: &Root) -> impl Iterator<Item = &Entity<TextInput>> {
    views(root).into_iter().flat_map(|views| views.fields())
}

/// The text picked in a view with the mouse.
pub(in crate::ui) fn plugin_picked_text(root: &Root, cx: &App) -> Option<String> {
    views(root)?.picked_text(cx)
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
