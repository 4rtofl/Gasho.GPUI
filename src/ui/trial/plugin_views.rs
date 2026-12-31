// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! wasm-plugins in Gasho Canary: the views of plugins of plugin API 2 (`ui/plugin_view.rs`), and, on a computer, the app
//! parts that draw them.

use gasho_gpui::i18n;
use gasho_gpui::plugin::{PluginAt, TileSize};
use gasho_gpui::session_list::Mode;
use gasho_gpui::state::{HubToClient, MachineInfo};
use gpui::{
    AnyElement, App, Canvas, Context, Div, Entity, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent, Pixels,
    Point, ScrollHandle, SharedString, Window, div, prelude::*,
};

use super::super::dialogs;
use super::super::dock_panel::Heading;
use super::super::home::TileOrder;
use super::super::input::TextInput;
use super::super::session_tabs::{TabSort, subtask_tab};
use super::super::sidebar::TopBar;
use super::super::sidebar::items::Item;
use super::super::sidebar::plugin_list::{self, reorder};
use super::super::sidebar::sorting::SortList;
use super::super::tab_stops::act;
use super::super::theme::{RED_400, TwText, rgb};
use super::super::{Live, Root, Route, Screen, SidePanel, plugin_view, terminal};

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

/// The session `from` of `machine` goes on as `to` (`/clear`): what this device keeps of the views it had goes with it.
pub(in crate::ui) fn plugin_session_changed(
    root: &mut Root,
    machine: &str,
    from: &str,
    to: &str,
    cx: &mut Context<Root>,
) {
    root.plugin_session_changed(machine, from, to, cx);
}

/// The connection to gasho-hub ended: what the views asked of it has no answer to come.
pub(in crate::ui) fn plugin_views_lost(root: &mut Root, cx: &mut Context<Root>) {
    root.plugin_views_lost(cx);
}

/// This device is signed out: what was sent from the views and not answered may have been sent.
pub(in crate::ui) fn plugin_sends_lost(root: &mut Root, cx: &mut Context<Root>) {
    root.plugin_sends_lost(cx);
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
    root.follow_session_list(cx);
    root.follow_bubble(cx);
    root.follow_unsent(cx);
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

/// Whether a view, a control in one, or one of a notice, has the focus.
pub(in crate::ui) fn plugin_views_focused(root: &Root, window: &Window, cx: &App) -> bool {
    views(root).is_some_and(|views| views.focused(window, cx)) || root.plugin_notice_focused(window, cx)
}

/// Whether a control of a plugin notice has the focus.
pub(in crate::ui) fn plugin_notice_focused(root: &Root, window: &Window, cx: &App) -> bool {
    root.plugin_notice_focused(window, cx)
}

/// Whether any plugin notice card is currently shown.
pub(in crate::ui) fn has_plugin_notices(root: &Root) -> bool {
    root.has_plugin_notices()
}

/// Whether the person types in a view: in a text field of it, or in its terminal.
pub(in crate::ui) fn plugin_views_typed_in(root: &Root, window: &Window, cx: &App) -> bool {
    views(root).is_some_and(|views| views.typed_in(window, cx))
}

/// `shell`, around the whole window, takes the keys that press the views' buttons before what has the focus.
pub(in crate::ui) fn take_plugin_keys<E: InteractiveElement>(shell: E, root: &Entity<Root>, window: &Window) -> E {
    shell
        .capture_key_down(window.listener_for(root, Root::plugin_key_down))
        .capture_key_up(window.listener_for(root, Root::plugin_key_up))
}

/// The window is left: the key held down for a button of a view counts for nothing.
pub(in crate::ui) fn plugin_keys_let_go(root: &Root, cx: &mut Context<Root>) {
    root.plugin_keys_let_go(cx);
}

/// Whether the dialog of a view is over the screen.
pub(in crate::ui) fn plugin_dialog_open(root: &Root) -> bool {
    views(root).is_some_and(PluginViews::dialog_open)
}

/// The dialog of a view that shows gives the keys back to `opener`, which had them before what closed under it: whether
/// one shows.
pub(in crate::ui) fn plugin_dialog_opened_from(root: &Root, opener: &FocusHandle) -> bool {
    views(root).is_some_and(|views| views.dialog_opened_from(opener))
}

/// `key` while it is: whether it is the dialog's, as each is but those of what is open over that.
pub(in crate::ui) fn plugin_dialog_key(
    root: &Root,
    key: &KeyDownEvent,
    window: &mut Window,
    cx: &mut Context<Root>,
) -> bool {
    root.plugin_dialog_key(key, window, cx)
}

/// Tab (Shift+Tab `back`) goes round what is in the small window of a view that has the keys, in the bubble while it is
/// open, or in the panel that covers a narrow window: whether it did.
pub(in crate::ui) fn tab_plugin_views(root: &Root, back: bool, window: &mut Window, cx: &mut App) -> bool {
    root.tab_plugin_window(back, window, cx)
        || root.tab_bubble(back, window, cx)
        || root.tab_plugin_panel(back, window, cx)
}

/// Tab goes round what is in the small window of a view that has the keys: whether it did.
pub(in crate::ui) fn tab_plugin_window(root: &Root, back: bool, window: &mut Window, cx: &mut App) -> bool {
    root.tab_plugin_window(back, window, cx)
}

/// Esc closes the innermost of what is open in the views of a plugin's settings, in its detail: whether it did.
pub(in crate::ui) fn escape_plugin_settings(root: &Root, cx: &mut Context<Root>) -> bool {
    root.escape_plugin_settings(cx)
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
pub(in crate::ui) fn plugin_panel_bar(root: &Root, cx: &Context<Root>) -> Option<TopBar> {
    plugin_view::pages::panel_bar(root, cx)
}

/// The sidebar's items that open the plugins' pages.
pub(in crate::ui) fn plugin_page_items(live: &Live) -> Vec<Item> {
    plugin_view::pages::sidebar_items(live)
}

/// The view of the settings of the plugin whose detail is open, after why the sidebar does not show its list of the
/// sessions.
pub(in crate::ui) fn plugin_settings(live: &Live, cx: &Context<Root>) -> Option<AnyElement> {
    let detail = live.dialog(cx).and_then(plugin_view::pages::detail_in);
    let trouble = detail.and_then(|id| plugin_list_trouble(live, id));
    let settings = plugin_view::pages::settings(live, cx);
    let Some(trouble) = trouble else { return settings };
    let trouble = div()
        .debug_selector(|| "plugin-detail-list-trouble".into())
        .tw_text_xs()
        .text_color(rgb(RED_400))
        .child(trouble);
    Some(
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(trouble)
            .children(settings)
            .into_any_element(),
    )
}

/// The text fields of [`plugin_settings`].
pub(in crate::ui) fn plugin_settings_fields<'a>(
    root: &'a Root,
    cx: &'a App,
) -> impl Iterator<Item = &'a Entity<TextInput>> {
    let live = match &root.screen {
        Screen::Connected(live) => Some(live),
        _ => None,
    };
    (live.into_iter()).flat_map(|live| plugin_view::pages::settings_fields(live, cx))
}

/// A worktree has the plugins' tabs: the one open last opens again as the app starts.
pub(in crate::ui) const PLUGIN_TABS: bool = true;

/// The screen changed: the views of the panel beside a session, of the worktree's tab, of the home's tiles and of the ends
/// of the conversation follow it.
pub(in crate::ui) fn follow_plugin_places(root: &mut Root, cx: &mut Context<Root>) {
    root.follow_plugin_places(cx);
    root.follow_home_tiles(cx);
    root.follow_conversation_ends(cx);
    root.follow_added(cx);
    root.tell_plugin_views_where(cx);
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

/// The plugin's panel open beside the session that goes on beside another, `session_id` of `machine`.
pub(in crate::ui) fn panel_carried_to(root: &Root, machine: &str, session_id: &str) -> Option<SidePanel> {
    root.plugin_panel_carried_to(machine, session_id)
}

/// The plugins' tabs of the open worktree, after `before` others in the row.
pub(in crate::ui) fn plugin_tabs(live: &Live, sort: &TabSort, before: usize, cx: &Context<Root>) -> Vec<AnyElement> {
    plugin_view::tabs(live, sort, before, cx)
}

/// The panel `at` beside the session, or, `alone`, in its place; and its heading.
pub(in crate::ui) fn plugin_panel(root: &Root, at: &PluginAt, alone: bool, cx: &Context<Root>) -> AnyElement {
    plugin_view::panel(root, at, alone, cx)
}

pub(in crate::ui) fn plugin_panel_heading(root: &Root, at: &PluginAt, cx: &App) -> Heading {
    plugin_view::heading(root, at, true, cx)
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

/// What the plugins put at the end of the latest reply's card, set `apart` from what is before it: none while there is
/// nothing in it.
pub(in crate::ui) fn reply_card_end(ends: &ConversationEnds, apart: impl FnOnce(Div) -> Div, cx: &App) -> Option<Div> {
    ends.of_reply(apart, cx)
}

/// What the plugins put at the end of the conversation, as [`reply_card_end`].
pub(in crate::ui) fn conversation_end(
    ends: &ConversationEnds,
    apart: impl FnOnce(Div) -> Div,
    cx: &App,
) -> Option<Div> {
    ends.of_conversation(apart, cx)
}

/// Goes after the latest page, that of `turn` (none while another shows): its end stays in sight as those grow.
pub(in crate::ui) fn follow_page_ends(
    ends: &ConversationEnds,
    turn: Option<String>,
    scroll: &ScrollHandle,
) -> Option<Canvas<()>> {
    Some(ends.follow_page(turn, scroll))
}

/// The sidebar's sessions in the categories of a plugin, in place of the worktrees (4rtofl/Gasho.GPUI#845,
/// `ui/sidebar/plugin_list.rs`): its title, its rows, the id of the open one's, the items of its lists, and folding a
/// category. None (false) while the worktrees are listed.
pub(in crate::ui) use super::super::sidebar::plugin_list::{
    active_id as plugin_row_id, rows as plugin_list_rows, session_from, sort_ids as plugin_list_ids,
    title as plugin_list_title, toggle_fold as fold_plugin_category,
};

/// Where the page of a session goes once it is removed: by the plugin's list, or by the tabs while the worktrees are
/// listed.
pub(in crate::ui) fn route_after_removal(root: &Root, machine: &str, session_id: &str, cx: &App) -> Option<Route> {
    plugin_list::route_after_removal(root, machine, session_id, cx)
        .or_else(|| subtask_tab::route_after_removal(root, machine, session_id, cx))
}

/// Puts the items of a list of the plugin's in the order `next`: given back while the worktrees are listed.
pub(in crate::ui) fn reorder_plugin_list(
    root: &mut Root,
    list: &SortList,
    next: Vec<String>,
    cx: &mut Context<Root>,
) -> Option<Vec<String>> {
    if plugin_list_ids(root, list, cx).is_none() {
        return Some(next);
    }
    reorder(root, list, next, cx);
    None
}

/// The plugin's categories stay in the order they show (`on`), or go to their latest.
pub(in crate::ui) fn hold_plugin_list(root: &mut Root, on: bool, cx: &App) {
    root.hold_session_list(on, cx);
}

/// Another number for each list of the sessions that shows; none while the worktrees are listed.
pub(in crate::ui) fn plugin_list_made(root: &Root, live: &Live, cx: &App) -> Option<u64> {
    match root.session_list_mode(live, cx) {
        Mode::Gasho { .. } => None,
        Mode::Pending { .. } => Some(0),
        Mode::Plugin { .. } => root.session_list(live, cx).map(|shown| shown.made),
    }
}

/// Under the worktrees' title: the plugin whose list they are in place of, which could not be shown.
pub(in crate::ui) fn plugin_list_notice(root: &Root, live: &Live, cx: &App) -> Option<SharedString> {
    let Mode::Gasho { failed, .. } = root.session_list_mode(live, cx) else {
        return None;
    };
    let notice = |name: String| i18n::text_with("sidebar-list-not-shown", [("plugin", name.into())]);
    failed.map(|name| notice(name).into())
}

/// Why the sidebar does not show the list of the sessions of `plugin`, for its detail.
pub(in crate::ui) fn plugin_list_trouble(live: &Live, plugin: &str) -> Option<String> {
    let why = live.plugin_views.list.trouble(&live.machines.plugins, plugin)?;
    Some(i18n::text_with("sidebar-list-trouble", [("why", why.into())]))
}

/// Whether the tabs over a session leave out the sessions, which the sidebar lists.
pub(in crate::ui) fn hides_session_tabs(live: &Live) -> bool {
    live.plugin_views.list.hides_tabs()
}

/// What the page of a worktree without a session says to do: start one with the tabs' 「＋」, or here while the tabs have
/// none.
pub(in crate::ui) fn no_session(
    live: &Live,
    machine: Option<&MachineInfo>,
    tabs: &TabSort,
    cx: &Context<Root>,
) -> Vec<AnyElement> {
    if !hides_session_tabs(live) {
        return vec![i18n::text(super::NO_SESSION).into_any_element()];
    }
    let usable = !live.tab_launching() && machine.is_some_and(|m| m.connected && m.can_launch);
    let button = dialogs::primary("worktree-launch", i18n::text("tabs-launch"), usable);
    let launch = usable.then(|| act(cx, |this: &mut Root, _, cx| this.launch_in_worktree(cx)));
    vec![
        i18n::text("app-worktree-empty-without-tabs").into_any_element(),
        div()
            .flex()
            .child(tabs.stops.stop("worktree-launch", cx).button(button, launch))
            .into_any_element(),
    ]
}
