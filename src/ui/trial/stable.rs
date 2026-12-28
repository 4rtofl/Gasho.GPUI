// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Gasho's side of [`super`]: none of the trial features.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::Arc;

use egpui::SidebarLook;
use gasho_gpui::config::{Config, Device};
use gasho_gpui::http::Agent;
use gasho_gpui::hub;
use gasho_gpui::i18n;
use gasho_gpui::launch::Orchestration;
use gasho_gpui::plugin::{self, PluginEntry, PluginInfo, Tone};
use gasho_gpui::state::{FileContent, FileImage, MachineInfo, SentFile, SessionInfo};
use gasho_gpui::usage::LimitRow;
use gasho_gpui::worktree::grouping::Grouping;
use gpui::{
    AnyElement, App, Context, Div, Entity, FocusHandle, InteractiveElement, IntoElement, Pixels, RenderImage,
    ScrollHandle, SharedString, Stateful, StatefulInteractiveElement, SvgRenderer, Window,
};

use super::super::anim::Hovered;
use super::super::dialogs::{Menu, MenuAction, Stop};
use super::super::input::TextInput;
use super::super::launcher::Drawn;
use super::super::plus_menu::PlusItem;
use super::super::settings::{Page, Settings};
use super::super::tab_stops::{KeyedExt, act};
use super::super::{Detail, Launcher, Live, MediaEntry, Root, Route, Screen, SidebarState, sidebar, tooltip};

/// The open session's 「＋」 has no items beyond 「ファイルを添付」: the box keeps its attach button.
pub(in crate::ui) fn plus_items(_live: &Live) -> Vec<PlusItem> {
    Vec::new()
}

/// No message is kept to send later (scheduled-messages): nothing over the box.
pub(in crate::ui) fn scheduled_over_box(_: &MachineInfo, _: &SessionInfo, _: &Detail) -> bool {
    false
}

pub(in crate::ui) fn scheduled_messages(
    _: &MachineInfo,
    _: &SessionInfo,
    _: &Detail,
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
pub(in crate::ui) fn repo_button(root: &Root, _: &Live, _beside: usize, cx: &Context<Root>) -> AnyElement {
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

pub(in crate::ui) fn sidebar_panel_opened_from(_: &mut SidebarState, _: &FocusHandle) -> bool {
    false
}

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

/// more-images: gpui reads every image, or says it does not.
pub(in crate::ui) fn read_image(_mime: &str, _bytes: &[u8], _: &SvgRenderer) -> Option<MediaEntry> {
    None
}

pub(in crate::ui) fn not_drawn(_mime: &str) -> Option<Cow<'static, str>> {
    None
}

/// Why an image is not drawn is on one line.
pub(in crate::ui) fn on_lines(said: Div) -> Div {
    said
}

pub(in crate::ui) fn image_note(_: &Arc<RenderImage>) -> Option<String> {
    None
}

pub(in crate::ui) fn panel_file(file: FileContent) -> FileContent {
    file
}

/// The image the file panel shows of `file`: an image not every screen draws is a file that is not text.
pub(in crate::ui) fn panel_image(file: &FileContent) -> Option<FileImage> {
    file.image.clone()
}

pub(in crate::ui) fn no_panel_image(_path: &str, _: &FileContent) -> Option<String> {
    None
}

/// A file read again is drawn again.
pub(in crate::ui) fn same_picture(_old: &FileContent, _new: &FileContent) -> bool {
    false
}

/// The image at `path`, read whole through gasho-hub's `/media/`.
pub(in crate::ui) async fn fetch_media(
    agent: &Agent,
    server: &str,
    device: &Device,
    machine: &str,
    session_id: &str,
    path: &str,
) -> Result<hub::Media, hub::Error> {
    hub::fetch_media(agent, server, device, machine, session_id, path).await
}

pub(in crate::ui) fn never_drawn(_path: &str) -> Option<MediaEntry> {
    None
}

/// An image that cannot be shown is not offered to be saved.
pub(in crate::ui) fn saved_unread(_: &SentFile) -> bool {
    false
}

pub(in crate::ui) fn not_read(_: &hub::Error) -> MediaEntry {
    MediaEntry::Failed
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

/// Every theme is drawn as a dark one, a light theme plugin too.
pub(in crate::ui) fn is_light(_values: &BTreeMap<String, String>) -> bool {
    false
}

/// 設定 › 表示 has no themes to pick from.
pub(in crate::ui) fn theme_card(_: &Page, _: &Context<Root>) -> Option<Div> {
    None
}

pub(in crate::ui) fn theme_words() -> String {
    String::new()
}

/// What the card of the plugin `entry` says of it on the plugins screen, `status` making it with the note on it.
pub(in crate::ui) fn plugin_status(
    entry: &PluginEntry,
    plugins: &[PluginInfo],
    status: impl FnOnce(Option<&str>) -> Vec<(String, Tone)>,
) -> Vec<(String, Tone)> {
    let note = entry.info.and_then(|info| plugin::plugin_note(plugins, info));
    status(note.as_deref())
}

/// What 「会話の文字の大きさ」 is of: there are no views of the plugins (no wasm-plugins).
pub(in crate::ui) fn text_size_says() -> SharedString {
    i18n::text("settings-text-size-description").into()
}

/// 設定 › 表示 has no languages to pick from (no display-language).
pub(in crate::ui) fn language_card(_: &Page, _: &Context<Root>) -> Option<Div> {
    None
}

pub(in crate::ui) fn language_words() -> String {
    String::new()
}

pub(in crate::ui) fn language_field(_: &Root) -> Option<&Entity<TextInput>> {
    None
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

/// The launch form offers no orchestration, whatever the working server takes (no orchestration)…
pub(in crate::ui) fn launch_options(_: &Live, _: &Launcher, _: &MachineInfo, _: &Drawn) -> Option<Div> {
    None
}

/// …which Tab does not come to…
pub(in crate::ui) fn launch_option_stops(_: &Live, _: &Launcher, _: &MachineInfo) -> Vec<(Stop, bool)> {
    Vec::new()
}

/// …and its launch asks for none.
pub(in crate::ui) fn launch_orchestration(_: &Live, _: &Launcher, _: &MachineInfo) -> Option<Orchestration> {
    None
}

/// The menu of a 「＋」 has only its agents and accounts (no orchestration).
pub(in crate::ui) fn launch_menu_action(_: &MachineInfo, _key: &str) -> Option<MenuAction> {
    None
}

pub(in crate::ui) fn launch_menu_item(_: &MachineInfo, _lit: bool) -> Option<Hovered<Stateful<Div>>> {
    None
}

/// The settings have no 「オーケストレーション」 (no orchestration), whatever gasho-hub keeps of it: no cards, no fields
/// and nothing dragged in them.
pub(in crate::ui) fn orchestration_summary(_: &Live) -> Option<String> {
    None
}

pub(in crate::ui) fn orchestration_cards(_: &Page, _: &Context<Root>) -> Vec<Div> {
    Vec::new()
}

pub(in crate::ui) fn orchestration_fields(_: &Settings) -> impl Iterator<Item = &Entity<TextInput>> {
    std::iter::empty()
}

pub(in crate::ui) fn release_candidate(_: &mut Root, _: &mut Context<Root>) {}

pub(in crate::ui) fn cancel_candidate_drag(_: &mut Root, _: &mut Context<Root>) -> bool {
    false
}

pub(in crate::ui) fn candidates_sorting_frame(_: &mut Root, _: &mut Window, _: &App) {}

/// No session asks who goes on for it, nor says which model its work went on from (no orchestration).
pub(in crate::ui) fn asks_handoff(_: &MachineInfo, _: &SessionInfo, _: &Detail) -> bool {
    false
}

pub(in crate::ui) fn handoff_card(
    _: &MachineInfo,
    _: &SessionInfo,
    _: &Detail,
    _tall: Pixels,
    _: &Context<Root>,
) -> Option<AnyElement> {
    None
}

pub(in crate::ui) fn rerouted(_: &MachineInfo, _: &SessionInfo, _narrow: bool, _tall: Pixels) -> Option<AnyElement> {
    None
}

/// The settings are a screen (no settings-modal), its sections in cards…
pub(in crate::ui) const SETTINGS_MODAL: bool = false;

/// …which is gone to as the others are…
pub(in crate::ui) fn go_over(_: &mut Root, _: &Route, _: &mut Context<Root>) -> bool {
    false
}

pub(in crate::ui) fn settings_shown(root: &Root) -> bool {
    matches!(&root.screen, Screen::Connected(live) if live.route == Route::Settings)
}

pub(in crate::ui) fn settings_narrow(sidebar: &SidebarState) -> bool {
    sidebar.narrow
}

/// …and never over them.
pub(in crate::ui) fn settings_modal_open(_: &Root) -> bool {
    false
}

pub(in crate::ui) fn sync_settings_modal(_: &mut Root, _: &mut Window, _: &mut Context<Root>) {}

pub(in crate::ui) fn escape_settings_modal(_: &mut Root, _: &mut Window, _: &mut Context<Root>) -> bool {
    false
}

pub(in crate::ui) fn tab_settings_modal(_: &mut Root, _back: bool, _: &mut Window, _: &mut Context<Root>) -> bool {
    false
}

pub(in crate::ui) fn settings_modal(_: &Root, _: &Live, _: &Context<Root>) -> Option<AnyElement> {
    None
}

/// Nor is there a category of all the agents' defaults: each has its own.
pub(in crate::ui) fn default_sections(_: &Page, _: &Context<Root>) -> Vec<Div> {
    Vec::new()
}

pub(in crate::ui) fn model_picker_key(_: &mut Root, _key: &str, _: &mut Window, _: &mut Context<Root>) -> bool {
    false
}
