// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! wasm-plugins in Gasho Canary: the views of plugins of plugin API 2 (`ui/plugin_view.rs`), and, on a computer, the app
//! parts that draw them.

use gasho_gpui::plugin::{PluginAt, TileSize};
use gasho_gpui::state::{HubToClient, MachineInfo};
use gpui::{AnyElement, App, Context, Div, Entity, FocusHandle, IntoElement, Pixels, Point, Window};

use super::super::dock_panel::Heading;
use super::super::home::TileOrder;
use super::super::input::TextInput;
use super::super::session_tabs::TabSort;
use super::super::sidebar::items::Item;
use super::super::tab_stops::Stops;
use super::super::{Live, Root, Screen, SidePanel, plugin_view, terminal};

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

/// The text picked in a view with the mouse.
pub(in crate::ui) fn plugin_picked_text(root: &Root, cx: &App) -> Option<String> {
    views(root)?.picked_text(cx)
}

/// Whether a view, or a control in one, has the focus.
pub(in crate::ui) fn plugin_views_focused(root: &Root, window: &Window, cx: &App) -> bool {
    views(root).is_some_and(|views| views.focused(window, cx))
}

/// Tab (Shift+Tab `back`) goes round what is in the bubble while it is open, or in the panel that covers a narrow window:
/// whether it did.
pub(in crate::ui) fn tab_plugin_views(root: &Root, back: bool, window: &mut Window, cx: &mut App) -> bool {
    root.tab_bubble(back, window, cx) || root.tab_plugin_panel(back, window, cx)
}

/// Esc closes the list open in a view, the bubble, or the panel with the keys: whether it did.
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

/// A worktree has the plugins' tabs: the one open last opens again as the app starts.
pub(in crate::ui) const PLUGIN_TABS: bool = true;

/// The screen changed: the views of the panel beside a session, of the worktree's tab, of the home's tiles and of the ends
/// of the conversation follow it.
pub(in crate::ui) fn follow_plugin_places(root: &mut Root, cx: &mut Context<Root>) {
    root.follow_plugin_places(cx);
    root.follow_home_tiles(cx);
    root.follow_conversation_ends(cx);
}

/// [`Root`] is being drawn: the keys go to the plugin's panel just opened.
pub(in crate::ui) fn focus_plugin_panel(root: &mut Root, window: &mut Window, cx: &mut Context<Root>) {
    root.focus_plugin_panel(window, cx);
    root.focus_plugin_detail(window, cx);
}

/// The question open over the detail of a plugin closes: whether there was one, which that is open again after.
pub(in crate::ui) fn back_to_plugin_detail(root: &mut Root, cx: &mut Context<Root>) -> bool {
    root.back_to_plugin_detail(cx)
}

/// The plugin's panel open beside the session that goes on beside another of the working server `machine`.
pub(in crate::ui) fn panel_carried_to(root: &Root, machine: &str) -> Option<SidePanel> {
    root.plugin_panel_carried_to(machine)
}

/// The buttons over a session of `machine` that open the plugins' panels; `panel` is the one open.
pub(in crate::ui) fn plugin_buttons(
    live: &Live,
    machine: &MachineInfo,
    panel: &SidePanel,
    stops: &Stops,
    cx: &Context<Root>,
) -> Vec<AnyElement> {
    plugin_view::buttons(live, machine, panel, stops, cx)
}

/// The plugins' tabs of the open worktree, after `before` others in the row.
pub(in crate::ui) fn plugin_tabs(live: &Live, sort: &TabSort, before: usize, cx: &Context<Root>) -> Vec<AnyElement> {
    plugin_view::tabs(live, sort, before, cx)
}

/// The panel `at` beside the session, or, `alone`, in its place; and its heading.
pub(in crate::ui) fn plugin_panel(root: &Root, at: &PluginAt, alone: bool, cx: &Context<Root>) -> AnyElement {
    plugin_view::panel(root, at, alone, cx)
}

pub(in crate::ui) fn plugin_panel_heading(root: &Root, at: &PluginAt) -> Heading {
    plugin_view::heading(root, at)
}

/// The page of the worktree `path` of `machine` on a plugin's tab.
pub(in crate::ui) fn plugin_tab_page(
    root: &Root,
    live: &Live,
    machine: &str,
    path: &str,
    cx: &Context<Root>,
) -> AnyElement {
    plugin_view::tab_page(root, live, machine, path, cx)
}

/// The home's tiles in the order saved, and what to save of one (`ui/plugin_view/tiles.rs`).
pub(in crate::ui) use plugin_view::tiles::{saved_tiles, tiles_to_save};

/// The plugins' tiles of the home: the size, the id and the tile of each.
pub(in crate::ui) fn plugin_tiles(
    live: &Live,
    order: &TileOrder,
    cx: &Context<Root>,
) -> Vec<(TileSize, &'static str, AnyElement)> {
    plugin_view::tiles::plugin_tiles(live, order, cx)
}

/// Whether the tile `id` of the home is two rows high.
pub(in crate::ui) fn tall_home_tile(live: &Live, id: &str) -> bool {
    plugin_view::tiles::tall_home_tile(live, id)
}

/// Tab from a control in a plugin's tile, or back from the tile's handle: whether that is all it does.
pub(in crate::ui) fn tab_in_home_tile(root: &Root, back: bool, window: &mut Window, cx: &mut App) -> bool {
    root.tab_in_home_tile(back, window, cx)
}

/// Tab came to a tile's `handle` from before it: whether it goes to what is in the tile instead.
pub(in crate::ui) fn enter_home_tile(root: &Root, handle: &FocusHandle, window: &mut Window, cx: &mut App) -> bool {
    root.enter_home_tile(handle, window, cx)
}

/// The views at the ends of the latest reply and of the open session's conversation, for what draws those.
pub(in crate::ui) use plugin_view::ends::ConversationEnds;

pub(in crate::ui) fn conversation_ends(root: &Root) -> ConversationEnds {
    views(root).map(PluginViews::conversation_ends).unwrap_or_default()
}

/// What the plugins put at the end of the latest reply's card: none while there is nothing in it.
pub(in crate::ui) fn reply_card_end(ends: &ConversationEnds, cx: &App) -> Option<Div> {
    ends.of_reply(cx)
}

/// What the plugins put at the end of the conversation, as [`reply_card_end`].
pub(in crate::ui) fn conversation_end(ends: &ConversationEnds, cx: &App) -> Option<Div> {
    ends.of_conversation(cx)
}
