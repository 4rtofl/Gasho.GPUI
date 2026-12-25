// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Gasho's side of [`super`]: none of the trial features.

use std::collections::BTreeMap;

use egpui::SidebarLook;
use gasho_gpui::config::Config;
use gasho_gpui::markdown::Inline;
use gasho_gpui::plugin::{self, PluginEntry, PluginInfo, Tone};
use gasho_gpui::state::{CommandResult, MachineInfo, SessionInfo};
use gasho_gpui::usage::LimitRow;
use gasho_gpui::worktree::grouping::Grouping;
use gpui::{
    AnyElement, App, Context, Div, Entity, FocusHandle, InteractiveElement, IntoElement, ScrollHandle,
    StatefulInteractiveElement, Window,
};

use super::super::anim::Slots;
use super::super::conversation_pick::{Path, TextPicks};
use super::super::dialogs::Menu;
use super::super::input::TextInput;
use super::super::markdown_view::{Md, Shown};
use super::super::parts::Parts;
use super::super::plus_menu::PlusItem;
use super::super::settings::{Page, Settings};
use super::super::tab_stops::{KeyedExt, act};
use super::super::{Detail, Live, Root, SidePanel, SidebarState, dock_panel, sidebar, tooltip};

/// The open session's 「＋」 has no items beyond 「ファイルを添付」: the box keeps its attach button.
pub(in crate::ui) fn plus_items(_live: &Live) -> Vec<PlusItem> {
    Vec::new()
}

/// No message is kept to send later (scheduled-messages): nothing over the box.
pub(in crate::ui) fn scheduled_over_box(_: &MachineInfo, _: &SessionInfo, _: &Detail, _carded: bool) -> bool {
    false
}

pub(in crate::ui) fn scheduled_messages(
    _: &MachineInfo,
    _: &SessionInfo,
    _: &Detail,
    _carded: bool,
    _: &Context<Root>,
) -> Option<AnyElement> {
    None
}

/// A tab holds no bubble 「✋質問」 (no tab-question-bubble): its dot alone tells the session waits.
pub(in crate::ui) fn tab_bubble(
    _: &Live,
    _page: &str,
    _machine: &str,
    _session_id: &str,
    _: &Context<Root>,
) -> Option<AnyElement> {
    None
}

/// The window's keys are the fields' and the screens' own (no tab-shortcuts).
pub(in crate::ui) fn take_keys<E: InteractiveElement>(shell: E, _: &Entity<Root>, _: &Window) -> E {
    shell
}

/// The message written is sent at once.
pub(in crate::ui) fn sends_later(_: &Detail) -> bool {
    false
}

/// The message box does no command itself (no slash-commands): each is sent, and gasho-daemon refuses it or not.
pub(in crate::ui) fn take_command(_: &mut Root, _: &mut Window, _: &mut Context<Root>) -> bool {
    false
}

/// Where the clone's screen says a repository it could not register can be.
pub(in crate::ui) const REGISTER_HINT: &str =
    "絞り込みのメニューの「リポジトリを登録・解除…」から、このフォルダーを登録できます。";

/// The button beside the worktrees' title that brings a repository in: it clones one from GitHub.
pub(in crate::ui) fn repo_button(root: &Root, _: &Live, _ordered: bool, cx: &Context<Root>) -> AnyElement {
    let state = &root.sidebar;
    sidebar::section_button("repo-clone", "book-open", false, false)
        .debug_selector(|| "repo-clone".into())
        .tooltip(tooltip::text("リポジトリを clone"))
        .on_click(cx.listener(|this, _, window, cx| {
            this.close_drawer(cx);
            this.open_clone(window, cx);
        }))
        .keyed(
            &state.stops.stop("repo-clone", cx),
            act(cx, |this, window, cx| this.open_clone(window, cx)),
        )
        .into_any_element()
}

/// The filter's menu has 「リポジトリを登録・解除…」 (no add-repo).
pub(in crate::ui) fn registers_in_filter() -> bool {
    true
}

/// The command palette's 「リポジトリを登録・解除…」 opens the dialog.
pub(in crate::ui) fn register_repos(root: &mut Root, window: &mut Window, cx: &mut Context<Root>) {
    root.open_repos(window, cx);
}

pub(in crate::ui) fn sidebar_panel_open(_: &SidebarState) -> bool {
    false
}

pub(in crate::ui) fn close_sidebar_panel(_: &mut SidebarState) {}

pub(in crate::ui) fn sidebar_field(_: &SidebarState) -> Option<&Entity<TextInput>> {
    None
}

/// The list says nothing with no repository in it.
pub(in crate::ui) fn no_repos(_: &Live, _collapsed: bool, _: &Context<Root>) -> Option<AnyElement> {
    None
}

/// No repository is lit in the list.
pub(in crate::ui) fn lit_repo(_: &SidebarState, _machine: &str, _folder: Option<&str>, _top: f32, body: Div) -> Div {
    body
}

pub(in crate::ui) fn lit_repo_in_view(_: &SidebarState, _: &ScrollHandle) -> Option<AnyElement> {
    None
}

/// The menu of the worktree `key`'s row renames and removes it alone.
pub(in crate::ui) fn worktree_menu(_: &Live, _: Grouping, key: &str) -> Menu {
    Menu::Worktree(key.to_owned())
}

/// A weekly limit's bar in the usage details is its share alone (no week-pace)…
pub(in crate::ui) fn limit_meter(_: &LimitRow, _now: f64, meter: Div) -> Div {
    meter
}

/// …and only when it starts again is under it.
pub(in crate::ui) fn limit_reset(_: &LimitRow, _now: f64, reset: Div) -> Div {
    reset
}

/// The window opens in the colors of the theme plugin enabled last (no theme-setting), whatever `gpui.json` says was
/// picked…
pub(in crate::ui) fn theme_at_start(saved: Option<&Config>) -> BTreeMap<String, String> {
    saved.map(|c| c.theme.clone()).unwrap_or_default()
}

/// …and is drawn in those of the one enabled among `plugins`.
pub(in crate::ui) fn theme_in_use(_: &Root, plugins: &[PluginInfo]) -> BTreeMap<String, String> {
    super::super::theme::of_plugins(plugins)
}

/// 設定 › 表示 has no themes to pick from.
pub(in crate::ui) fn theme_card(_: &Page, _: &Context<Root>) -> Option<Div> {
    None
}

pub(in crate::ui) const THEME_WORDS: &str = "";

/// What the card of the plugin `entry` says of it on the plugins screen, `status` making it with the note on it.
pub(in crate::ui) fn plugin_status(
    entry: &PluginEntry,
    plugins: &[PluginInfo],
    status: impl FnOnce(Option<&str>) -> Vec<(String, Tone)>,
) -> Vec<(String, Tone)> {
    let note = entry.info.and_then(|info| plugin::plugin_note(plugins, info));
    status(note.as_deref())
}

/// The sidebar's items are rows with their names (no sidebar-tiles), whatever `gpui.json` says…
pub(in crate::ui) fn item_tiles(_: &Root, _: &Live, _: &SidebarLook, _: &Context<Root>) -> Option<AnyElement> {
    None
}

pub(in crate::ui) fn shows_item_tiles(_: &SidebarState) -> bool {
    false
}

/// …which the keys do not come to…
pub(in crate::ui) fn item_tile_stops(_: &Root, _: &App) -> Vec<FocusHandle> {
    Vec::new()
}

pub(in crate::ui) fn item_tile_focused(_: &Root, _: &Window, _: &App) -> bool {
    false
}

pub(in crate::ui) fn tab_item_tiles(_: &Root, _back: bool, _: &mut Window, _: &mut App) -> bool {
    false
}

/// …and 設定 › サイドバー offers no other way to show them.
pub(in crate::ui) const ITEM_LOOK: bool = false;

pub(in crate::ui) fn item_look_card(_: &SidebarState, _: &Settings, _: &Context<Root>) -> Option<Div> {
    None
}

/// The session's header opens no browser (no integrated-browser), and no panel has one.
pub(in crate::ui) fn browser_button(_: &SidePanel, _: &SessionInfo, _: &Context<Root>) -> Option<AnyElement> {
    None
}

pub(in crate::ui) fn hidden_browser_button(
    _header_open: bool,
    _: &SidePanel,
    _: Option<&SessionInfo>,
    _: &Context<Root>,
) -> Option<AnyElement> {
    None
}

pub(in crate::ui) fn panel_max_width(_: &Root) -> f32 {
    dock_panel::MAX_WIDTH
}

/// The panel's width as it was kept, brought within what a panel takes.
pub(in crate::ui) fn kept_panel_width(width: f32) -> f32 {
    dock_panel::clamp_panel_width(width, f32::INFINITY, dock_panel::MAX_WIDTH)
}

pub(in crate::ui) fn panel_is_full(_: &Root) -> bool {
    false
}

pub(in crate::ui) fn panel_over_conversation(_: &Root) -> bool {
    false
}

pub(in crate::ui) fn panel_has_bar(_: &Root) -> bool {
    false
}

pub(in crate::ui) fn panel_field(_: &Root) -> Option<&Entity<TextInput>> {
    None
}

pub(in crate::ui) fn panel_keeps_focus(_: &Root, _: &Window, _: &App) -> bool {
    false
}

pub(in crate::ui) fn page_focused(_: &Root, _: &Window) -> bool {
    false
}

pub(in crate::ui) fn panel_escape(_: &mut Root, _: &mut Window, _: &mut Context<Root>) -> bool {
    false
}

pub(in crate::ui) fn panel_extra(_: &Root) -> f32 {
    0.
}

/// No page has comments.
pub(in crate::ui) fn comments_written(_: &Root, _: &App) -> bool {
    false
}

/// No message is of comments on a page: each is of the message box.
pub(in crate::ui) fn input_answered(
    _: &mut Root,
    _: &(String, String),
    _request: &str,
    _sent: bool,
    _: &mut Context<Root>,
) -> bool {
    false
}

pub(in crate::ui) fn input_settled(_: &mut Root, _: &(String, String), _request: &str, _sent: bool) {}

pub(in crate::ui) fn input_lost(_: &mut Root, _: &(String, String), _request: &str) {}

pub(in crate::ui) fn input_refused(_: &mut Root, _: &CommandResult, _: &mut Context<Root>) {}

/// Each message the person sent is as it is written.
pub(in crate::ui) fn comments_sent(_key: &str, _text: &str, _: &TextPicks, _scale: f32) -> Option<AnyElement> {
    None
}

/// The tickets of HTML in the replies are as they are written (no html-in-reply).
pub(in crate::ui) fn html_in_replies(_: &Live) -> bool {
    false
}

pub(in crate::ui) fn html_in(_key: &str, _: &[Inline], md: &Md, _: &Path) -> Option<Vec<Shown>> {
    debug_assert!(md.html.is_empty());
    None
}

pub(in crate::ui) fn html_made(
    _key: &str,
    _call: (&str, &str),
    _offered: bool,
    _: Option<&Slots>,
) -> Option<AnyElement> {
    None
}

pub(in crate::ui) fn html_looks(_: &Detail) -> u64 {
    0
}

pub(in crate::ui) fn forget_html_drawn(_: &Detail) {}

pub(in crate::ui) fn over_conversation(_: &Parts) -> Option<AnyElement> {
    None
}
