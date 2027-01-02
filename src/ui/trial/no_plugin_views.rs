// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! No wasm-plugins, in Gasho.

use egpui::SidebarLook;
use gasho_gpui::i18n;
use gasho_gpui::plugin::{PluginAt, TileSize};
use gasho_gpui::state::{HubToClient, MachineInfo, SessionInfo};
use gpui::{
    AnyElement, App, Canvas, Context, Div, Empty, Entity, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent,
    Pixels, Point, ScrollHandle, SharedString, Window,
};

use super::super::dock_panel::Heading;
use super::super::home::TileOrder;
use super::super::input::TextInput;
use super::super::session_tabs::TabSort;
use super::super::sidebar::TopBar;
use super::super::sidebar::items::Item;
use super::super::sidebar::sorting::SortList;
use super::super::tab_stops::Stops;
use super::super::{Live, Root, Route, SidePanel, terminal};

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

    /// Nothing is written in a view.
    #[cfg(not(any(target_family = "wasm", target_os = "android")))]
    pub(in crate::ui) fn written(&self, _: &App) -> bool {
        false
    }
}

/// The plugins or the working servers changed: no view nor app part follows them.
pub(in crate::ui) fn plugin_views_changed(_: &mut Root, _: &mut Context<Root>) {}

/// Nothing is kept of the views a session had.
pub(in crate::ui) fn plugin_session_changed(
    _: &mut Root,
    _machine: &str,
    _from: &str,
    _to: &str,
    _: &mut Context<Root>,
) {
}

/// No view waits for an answer of gasho-hub's.
pub(in crate::ui) fn plugin_views_lost(_: &mut Root, _: &mut Context<Root>) {}

/// Nothing is sent from a view.
pub(in crate::ui) fn plugin_sends_lost(_: &mut Root, _: &mut Context<Root>) {}

pub(in crate::ui) fn plugin_views_connected(_: &mut Root, _: &mut Context<Root>) {}

/// What gasho-hub says of plugins' views is none of this app's, which asks for none: it goes on its way.
pub(in crate::ui) fn plugin_view_message(_: &mut Root, _: &HubToClient, _: &mut Context<Root>) -> bool {
    false
}

/// No view shows a conversation: what gasho-hub says of one goes on its way.
pub(in crate::ui) fn plugin_talk_message(_: &mut Root, _: &HubToClient, _: &mut Context<Root>) -> bool {
    false
}

pub(in crate::ui) fn plugin_talks(_: &PluginViews) -> Vec<(String, String)> {
    Vec::new()
}

/// No view has a terminal.
pub(in crate::ui) fn plugin_terminals(_: &Root) -> impl Iterator<Item = (&Entity<terminal::Panel>, &FocusHandle)> {
    std::iter::empty()
}

/// The conversation's text picked offers no plugin's view.
pub(in crate::ui) fn text_picked(_: &mut Root, _: Point<Pixels>, _: &mut Context<Root>) {}

/// A press in the conversation is the conversation's.
pub(in crate::ui) fn press_beside_plugin_views(_: &mut Root, _: usize, _: &mut Context<Root>) -> bool {
    false
}

pub(in crate::ui) fn follow_plugin_views(_: &Root, _: &mut Context<Root>) {}

/// Nothing over [`Root`].
pub(in crate::ui) fn plugin_layer(_: &Root) -> Option<Empty> {
    None
}

/// No view, and no field nor focus of one.
pub(in crate::ui) fn plugin_view_fields(_: &Root) -> impl Iterator<Item = &Entity<TextInput>> {
    std::iter::empty()
}

pub(in crate::ui) fn plugin_picked_text(_: &Root, _: &App) -> Option<String> {
    None
}

pub(in crate::ui) fn plugin_views_focused(_: &Root, _: &Window, _: &App) -> bool {
    false
}

pub(in crate::ui) fn plugin_notice_focused(_: &Root, _: &Window, _: &App) -> bool {
    false
}

pub(in crate::ui) fn has_plugin_notices(_: &Root) -> bool {
    false
}

pub(in crate::ui) fn plugin_views_typed_in(_: &Root, _: &Window, _: &App) -> bool {
    false
}

pub(in crate::ui) fn take_plugin_keys<E: InteractiveElement>(shell: E, _: &Entity<Root>, _: &Window) -> E {
    shell
}

pub(in crate::ui) fn plugin_keys_let_go(_: &Root, _: &mut Context<Root>) {}

pub(in crate::ui) fn plugin_dialog_open(_: &Root) -> bool {
    false
}

pub(in crate::ui) fn plugin_dialog_opened_from(_: &Root, _: &FocusHandle) -> bool {
    false
}

pub(in crate::ui) fn plugin_dialog_key(_: &Root, _: &KeyDownEvent, _: &mut Window, _: &mut Context<Root>) -> bool {
    false
}

pub(in crate::ui) fn tab_plugin_views(_: &Root, _: bool, _: &mut Window, _: &mut App) -> bool {
    false
}

pub(in crate::ui) fn tab_plugin_window(_: &Root, _: bool, _: &mut Window, _: &mut App) -> bool {
    false
}

pub(in crate::ui) fn escape_plugin_settings(_: &Root, _: &mut Context<Root>) -> bool {
    false
}

pub(in crate::ui) fn escape_plugin_views(_: &mut Root, _: &Window, _: &mut Context<Root>) -> bool {
    false
}

pub(in crate::ui) fn plugin_view_focus_lost(_: &Root, _: &mut Window, _: &mut Context<Root>) -> bool {
    false
}

pub(in crate::ui) fn reveal_in_plugin_views(_: &Root, _: &Window, _: &App) {}

/// No page of a plugin's: no panel beside one, no item in the sidebar, and no view of a plugin's settings.
pub(in crate::ui) fn plugin_panel_bar(_: &Root, _: &Context<Root>) -> Option<TopBar> {
    None
}

pub(in crate::ui) fn plugin_page_items(_: &Live) -> Vec<Item> {
    Vec::new()
}

pub(in crate::ui) fn plugin_settings(_: &Live, _: &Context<Root>) -> Option<AnyElement> {
    None
}

pub(in crate::ui) fn plugin_settings_fields<'a>(
    _: &'a Root,
    _: &'a App,
) -> impl Iterator<Item = &'a Entity<TextInput>> {
    std::iter::empty()
}

/// A worktree has no plugin's tab: one kept open in it by Gasho Canary is let go.
pub(in crate::ui) const PLUGIN_TABS: bool = false;

pub(in crate::ui) fn follow_plugin_places(_: &mut Root, _: &mut Context<Root>) {}

pub(in crate::ui) fn focus_plugin_panel(_: &mut Root, _: &mut Window, _: &mut Context<Root>) {}

/// No question is over the detail of a plugin.
pub(in crate::ui) fn back_to_plugin_detail(_: &mut Root, _: &mut Context<Root>) -> bool {
    false
}

/// No panel goes on beside another session.
pub(in crate::ui) fn panel_carried_to(_: &Root, _: &str, _: &str) -> Option<SidePanel> {
    None
}

/// No button over a session, and no tab of a worktree, is a plugin's.
pub(in crate::ui) fn plugin_buttons(
    _: &Live,
    _: &MachineInfo,
    _: &SessionInfo,
    _: &SidePanel,
    _: &Stops,
    _: &Context<Root>,
) -> Vec<(f64, AnyElement)> {
    Vec::new()
}

pub(in crate::ui) fn plugin_tabs(_: &Live, _: &TabSort, _before: usize, _: &Context<Root>) -> Vec<AnyElement> {
    Vec::new()
}

/// A plugin's panel and tab, which nothing opens here.
pub(in crate::ui) fn plugin_panel(_: &Root, _: &PluginAt, _alone: bool, _: &Context<Root>) -> AnyElement {
    Empty.into_any_element()
}

pub(in crate::ui) fn plugin_panel_heading(_: &Root, at: &PluginAt, _: &App) -> Heading {
    Heading {
        title: at.plugin.clone().into(),
        subtitle: None,
        actions: Vec::new(),
        own: None,
    }
}

pub(in crate::ui) fn plugin_tab_page(_: &Root, _: &Live, _: &str, _: &str, _: &Context<Root>) -> AnyElement {
    Empty.into_any_element()
}

/// The home's tiles are Gasho's own: saved in their order, unless it is the first one.
pub(in crate::ui) fn saved_tiles(saved: &[String]) -> Vec<String> {
    saved.to_vec()
}

pub(in crate::ui) fn tiles_to_save(order: &[&'static str], defaults: &[&'static str], _: &[String]) -> Vec<String> {
    if order == defaults {
        return Vec::new();
    }
    order.iter().map(|&id| id.to_owned()).collect()
}

pub(in crate::ui) fn plugin_tiles(
    _: &Live,
    _: &TileOrder,
    _: &Context<Root>,
) -> Vec<(TileSize, &'static str, AnyElement)> {
    Vec::new()
}

pub(in crate::ui) fn tall_home_tile(_: &Live, _: &str) -> bool {
    false
}

pub(in crate::ui) fn tab_in_home_tile(_: &Root, _back: bool, _: &mut Window, _: &mut App) -> bool {
    false
}

pub(in crate::ui) fn enter_home_tile(_: &Root, _: &FocusHandle, _: &mut Window, _: &mut App) -> bool {
    false
}

/// Nothing at the end of a reply or of the conversation.
#[derive(Default)]
pub(in crate::ui) struct ConversationEnds;

pub(in crate::ui) fn conversation_ends(_: &Root) -> ConversationEnds {
    ConversationEnds
}

pub(in crate::ui) fn reply_card_end(_: &ConversationEnds, _: impl FnOnce(Div) -> Div, _: &App) -> Option<Div> {
    None
}

pub(in crate::ui) fn conversation_end(_: &ConversationEnds, _: impl FnOnce(Div) -> Div, _: &App) -> Option<Div> {
    None
}

pub(in crate::ui) fn follow_page_ends(_: &ConversationEnds, _: Option<String>, _: &ScrollHandle) -> Option<Canvas<()>> {
    None
}

/// The sidebar lists the worktrees, and no plugin's categories of the sessions in their place.
pub(in crate::ui) fn plugin_list_title(_: &Root, _: &Live, _: &SidebarLook, _: &Context<Root>) -> Option<AnyElement> {
    None
}

pub(in crate::ui) fn plugin_list_rows(
    _: &Root,
    _: &Live,
    _: &str,
    _: &SidebarLook,
    _: &Context<Root>,
) -> Option<AnyElement> {
    None
}

pub(in crate::ui) fn plugin_row_id(_: &Root, _: &Live, _: &App) -> Option<SharedString> {
    None
}

pub(in crate::ui) fn plugin_list_ids(_: &Root, _: &SortList, _: &App) -> Option<Vec<String>> {
    None
}

pub(in crate::ui) fn reorder_plugin_list(
    _: &mut Root,
    _: &SortList,
    next: Vec<String>,
    _: &mut Context<Root>,
) -> Option<Vec<String>> {
    Some(next)
}

pub(in crate::ui) fn fold_plugin_category(_: &mut Root, _: &str, _: &mut Context<Root>) -> bool {
    false
}

pub(in crate::ui) fn hold_plugin_list(_: &mut Root, _on: bool, _: &App) {}

pub(in crate::ui) fn plugin_list_made(_: &Root, _: &Live, _: &App) -> Option<u64> {
    None
}

pub(in crate::ui) fn plugin_list_notice(_: &Root, _: &Live, _: &App) -> Option<SharedString> {
    None
}

pub(in crate::ui) fn session_from(_: &Root, _: &Live, _step: isize, _: &App) -> Option<Option<(String, String)>> {
    None
}

/// A session removed goes to the tab beside it.
pub(in crate::ui) fn route_after_removal(_: &Root, _machine: &str, _session_id: &str, _: &App) -> Option<Route> {
    None
}

/// The tabs over a session are those of all the sessions of its worktree, with the 「＋」 that starts one there.
pub(in crate::ui) fn hides_session_tabs(_: &Live) -> bool {
    false
}

pub(in crate::ui) fn no_session(_: &Live, _: Option<&MachineInfo>, _: &TabSort, _: &Context<Root>) -> Vec<AnyElement> {
    vec![i18n::text(super::NO_SESSION).into_any_element()]
}
