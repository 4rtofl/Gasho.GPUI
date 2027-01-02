// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Gasho's side of [`super`]: none of the trial features.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::Arc;

use egpui::SidebarLook;
use gasho_gpui::config::{Config, Device, Notify};
use gasho_gpui::file_router::FileKey;
use gasho_gpui::http::Agent;
use gasho_gpui::hub;
use gasho_gpui::i18n;
use gasho_gpui::launch::Orchestration;
use gasho_gpui::media_controller::Outcome;
use gasho_gpui::plugin::{self, PluginEntry, PluginInfo, Tone};
use gasho_gpui::state::{CommandResult, FileContent, FileImage, MachineInfo, SentFile, SessionInfo};
use gasho_gpui::usage::LimitRow;
use gasho_gpui::worktree::grouping::Grouping;
use gpui::{
    AnyElement, App, Context, Div, Entity, FocusHandle, Img, InteractiveElement, IntoElement, KeyBinding, Pixels,
    RenderImage, Rgba, ScrollHandle, SharedString, Stateful, StatefulInteractiveElement, SvgRenderer, Window,
};

use super::super::anim::{Hovered, Slots};
use super::super::conversation_pick::TextPicks;
use super::super::detail::View;
use super::super::dialogs::{Menu, MenuAction, Stop};
use super::super::dock_panel::{self, DockView};
use super::super::files_panel::Files;
use super::super::fonts::{MonoText, mono_text};
use super::super::input::TextInput;
use super::super::launcher::Drawn;
use super::super::markdown_view::{Md, Paragraph, Reply};
use super::super::media::Came;
use super::super::pick_text::PickText;
use super::super::pickers::Tools;
use super::super::plus_menu::PlusItem;
use super::super::reply_card::NotSent;
use super::super::settings::{Page, Settings};
use super::super::sidebar::view::SidebarView;
use super::super::tab_stops::{self, KeyedExt, Stops, act};
use super::super::{Detail, Launcher, Live, Picks, Root, Route, Screen, SidebarState, session_tabs, sidebar, tooltip};

/// The header over a session, as gasho-web's.
pub(in crate::ui) fn session_header(
    live: &Live,
    detail: &Detail,
    view: &View<'_>,
    _width: f32,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    session_tabs::render_header(live, detail, view, cx)
}

/// The header is a row that can be hidden, never over the conversation, nor apart from [`Root`] (no header-island).
pub(in crate::ui) fn header_stays(_: &Root) -> bool {
    false
}

pub(in crate::ui) fn header_over_conversation(_: &Root) -> f32 {
    0.
}

pub(in crate::ui) fn header_drawn(_: &Root) {}

pub(in crate::ui) fn follow_header(_: &mut Root, _: &mut Context<Root>) {}

pub(in crate::ui) fn header_layer(_: &Root) -> Option<AnyElement> {
    None
}

/// 合掌モード is not there, whatever the settings have of it, nor what switches it (no gassho-mode).
pub(in crate::ui) fn gassho_mode(_: &Root) -> bool {
    false
}

pub(in crate::ui) fn gassho_open(_: &Root) -> bool {
    false
}

pub(in crate::ui) fn gassho_layer(_: &Root) -> Option<AnyElement> {
    None
}

pub(in crate::ui) fn header_focused(_: &Root, _: &Window, _: &App) -> bool {
    false
}

pub(in crate::ui) fn escape_header(_: &mut Root, _: &mut Window, _: &mut Context<Root>) -> bool {
    false
}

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

/// No keys are bound but those of both apps.
pub(in crate::ui) fn key_bindings() -> Vec<KeyBinding> {
    Vec::new()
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
pub(in crate::ui) fn register_hint() -> Cow<'static, str> {
    i18n::text("app-register-folder-in-menu")
}

/// The button beside the worktrees' title that brings a repository in: it clones one from GitHub.
pub(in crate::ui) fn repo_button(root: &Root, _: &Live, _beside: usize, cx: &Context<Root>) -> AnyElement {
    let state = root.sidebar_view.read(cx);
    sidebar::section_button("repo-clone", "book-open", false, false)
        .debug_selector(|| "repo-clone".into())
        .tooltip(tooltip::text(i18n::text("sidebar-clone")))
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

pub(in crate::ui) fn sidebar_panel_open(_: &SidebarView) -> bool {
    false
}

pub(in crate::ui) fn close_sidebar_panel(_: &mut SidebarView) {}

pub(in crate::ui) fn sidebar_panel_opened_from(_: &mut SidebarView, _: &FocusHandle) -> bool {
    false
}

pub(in crate::ui) fn sidebar_field(_: &SidebarView) -> Option<&Entity<TextInput>> {
    None
}

/// The list says nothing with no repository in it.
pub(in crate::ui) fn no_repos(_: &Live, _collapsed: bool, _: &Context<Root>) -> Option<AnyElement> {
    None
}

/// No repository is lit in the list.
pub(in crate::ui) fn lit_repo(_: &SidebarView, _machine: &str, _folder: Option<&str>, _top: f32, body: Div) -> Div {
    body
}

pub(in crate::ui) fn lit_repo_in_view(_: &SidebarView, _: &ScrollHandle) -> Option<AnyElement> {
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
pub(in crate::ui) fn read_image(_mime: &str, _bytes: &[u8], _: &SvgRenderer) -> Option<Came> {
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

pub(in crate::ui) fn never_drawn(_path: &str) -> Option<Came> {
    None
}

/// An image that cannot be shown is not offered to be saved.
pub(in crate::ui) fn saved_unread(_: &SentFile) -> bool {
    false
}

pub(in crate::ui) fn not_read(_: &hub::Error) -> Came {
    Outcome::Failed
}

/// An image of several frames stands at its first (no animated-images).
#[derive(Default)]
pub(in crate::ui) struct Playback {}

/// The slot of an image Claude sent shows it itself.
pub(in crate::ui) fn sent_frames(
    _: &Detail,
    _id: &str,
    _path: &str,
    _: &Arc<RenderImage>,
    _cell: bool,
    _: Option<&Slots>,
    _: &Context<Root>,
) -> Option<AnyElement> {
    None
}

pub(in crate::ui) fn played(_: &Playback, _: &Arc<RenderImage>, still: Img) -> AnyElement {
    still.into_any_element()
}

pub(in crate::ui) fn frame_controls(
    _: &Playback,
    _: &Arc<RenderImage>,
    _color: Rgba,
    _ring: Rgba,
    _on_viewer: bool,
    _stop: impl Fn(&'static str) -> tab_stops::Stop,
    _: &Context<Root>,
) -> Option<AnyElement> {
    None
}

/// No image is played over the page.
pub(in crate::ui) fn over_the_images(
    draw: impl Fn() -> AnyElement + 'static,
    _: Option<&Slots>,
    _: &Context<Root>,
) -> AnyElement {
    draw()
}

/// A file is asked for in no encoding (no text-encoding): one that is not UTF-8 is told to be binary…
pub(in crate::ui) fn file_encoding(_: &Root, _: &App) -> Option<String> {
    None
}

/// …wherever it is…
pub(in crate::ui) fn file_encodings_taken(_: &Live) -> bool {
    false
}

/// …an image of a reply neither…
pub(in crate::ui) fn reply_file_encoding(_: &Root, _: &FileKey, _: &App) -> Option<String> {
    None
}

/// …nor is one waited for…
pub(in crate::ui) fn file_encodings_awaited(_: &Root, _: &App) -> bool {
    false
}

pub(in crate::ui) fn file_encodings_told(_: &mut Root, _: &mut Context<Root>) {}

/// …so every answer is shown…
pub(in crate::ui) fn file_answer_passed_over(_: &mut Root, _: Option<&FileContent>, _: &mut Context<Root>) -> bool {
    false
}

/// …or picked…
pub(in crate::ui) fn move_file_encodings(_: &mut Files, _machine: &str, _from: &str, _to: &str) {}

pub(in crate::ui) fn forget_file_encoding(_: &mut Files, _machine: &str, _session_id: &str, _path: &str) {}

/// …so any text shown is UTF-8…
pub(in crate::ui) fn file_view_only(_: &Files) -> bool {
    false
}

/// …what is not is not shown, for the reason every file has…
pub(in crate::ui) fn file_unshown(_: &Files, _offered: bool) -> Option<Cow<'static, str>> {
    None
}

/// …no field takes the keys…
pub(in crate::ui) fn file_encoding_focused(_: &Root, _: &Window, _: &App) -> bool {
    false
}

/// …and the file's line has nothing of it.
pub(in crate::ui) fn file_encoding_in_line(
    _: &Files,
    _offered: bool,
    _online: bool,
    _: &Context<Root>,
) -> Vec<AnyElement> {
    Vec::new()
}

/// The file the files panel shows is in one color (no code-highlight)…
#[derive(Default)]
pub(in crate::ui) struct FileColors;

impl FileColors {
    pub(in crate::ui) fn draw(&self, _path: &str, _: &SharedString, _: &Context<Root>) {}

    pub(in crate::ui) fn lines_from(&self, _first: usize, drawn: PickText) -> PickText {
        drawn
    }

    pub(in crate::ui) fn pause(&self) {}
}

/// …as is a code block.
pub(in crate::ui) fn code_text(_: &Detail, _lang: &str, text: SharedString, _: &Context<Root>) -> MonoText {
    mono_text(text)
}

pub(in crate::ui) fn share_code_colors(_: &FileColors, _: &mut Detail) {}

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

/// The settings have no 「言語」 category (no display-language).
pub(in crate::ui) fn language_card(_: &Page, _: &Context<Root>) -> Option<Div> {
    None
}

pub(in crate::ui) fn language_summary(_: &Page) -> Option<String> {
    None
}

pub(in crate::ui) fn language_summary_of(_: &Root) -> Option<String> {
    None
}

pub(in crate::ui) fn language_words() -> String {
    String::new()
}

/// …nor whether the header is an island (no header-island).
pub(in crate::ui) fn island_card(_: &Page, _: &Context<Root>) -> Option<Div> {
    None
}

pub(in crate::ui) fn island_words() -> String {
    String::new()
}

/// …nor whether this device is told of the sessions another one started (no worker-notices): it is.
pub(in crate::ui) fn worker_notices(_: &Notify, _: &Settings, _: &Context<Root>) -> Option<AnyElement> {
    None
}

pub(in crate::ui) fn worker_notices_words() -> String {
    String::new()
}

pub(in crate::ui) fn language_field<'a>(_: &'a Root, _: &App) -> Option<&'a Entity<TextInput>> {
    None
}

/// The sidebar's items are rows with their names (no sidebar-tiles), whatever `gpui.json` says…
pub(in crate::ui) fn item_tiles(_: &Root, _: &Live, _: &SidebarLook, _: &Context<Root>) -> Option<AnyElement> {
    None
}

pub(in crate::ui) fn shows_item_tiles(_: &Root, _: &App) -> bool {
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

pub(in crate::ui) fn item_look_card(_: &SidebarView, _: &Settings, _: &Context<Root>) -> Option<Div> {
    None
}

/// The session's header opens no browser (no integrated-browser).
pub(in crate::ui) fn hidden_browser_button(_: &Root, _: &Live, _: &Stops, _: &Context<Root>) -> Option<AnyElement> {
    None
}

/// No panel has a browser (no integrated-browser).
pub(in crate::ui) fn panel_max_width(_: &Root) -> f32 {
    dock_panel::MAX_WIDTH
}

/// The panel's width as it was kept, brought within what a panel takes.
pub(in crate::ui) fn kept_panel_width(width: f32) -> f32 {
    dock_panel::clamp_panel_width(width, f32::INFINITY, dock_panel::MAX_WIDTH)
}

pub(in crate::ui) fn panel_is_full(_: &Root, _: &DockView, _: &App) -> bool {
    false
}

pub(in crate::ui) fn panel_over_conversation(_: &Root, _: &App) -> bool {
    false
}

pub(in crate::ui) fn panel_has_bar(_: &Root) -> bool {
    false
}

pub(in crate::ui) fn panel_field<'a>(_: &Root, _: &'a App) -> Option<&'a Entity<TextInput>> {
    None
}

pub(in crate::ui) fn panel_keeps_focus(_: &Root, _: &Window, _: &App) -> bool {
    false
}

pub(in crate::ui) fn page_focused(_: &Root, _: &Window, _: &App) -> bool {
    false
}

pub(in crate::ui) fn panel_escape(_: &mut Root, _: &mut Window, _: &mut Context<Root>) -> bool {
    false
}

pub(in crate::ui) fn panel_extra(_: &Root, _: &DockView, _: &App) -> f32 {
    0.
}

/// No page has comments.
pub(in crate::ui) fn comments_written(_: &Root, _: &App) -> bool {
    false
}

pub(in crate::ui) fn forget_comments(_: &Root, _: &mut App) {}

/// No message is of comments on a page: each is of the message box.
pub(in crate::ui) fn input_answered(_: &Root, _: &(String, String), _request: &str, _sent: bool, _: &mut App) -> bool {
    false
}

pub(in crate::ui) fn input_lost(_: &Root, _: &(String, String), _request: &str, _: &mut App) {}

pub(in crate::ui) fn input_refused(_: &mut Root, _: &CommandResult, _: &mut Context<Root>) {}

/// Each message the person sent is as it is written.
pub(in crate::ui) fn comments_sent(_key: &str, _text: &str, _: &TextPicks, _scale: f32) -> Option<AnyElement> {
    None
}

/// A reply's paragraphs are its words alone (no g2rusl): a ticket is the line it is written as…
pub(in crate::ui) fn reply_cards(_: &Md, _: &Reply, _: &Paragraph) -> Option<AnyElement> {
    None
}

/// …and no message is a card's.
pub(in crate::ui) fn card_answered(
    _: &mut Root,
    _session: &(String, String),
    _card: &str,
    _error: Option<&NotSent>,
    _: &mut Context<Root>,
) {
}

/// The message box has none of the tools of every agent, whatever the session's takes.
pub(in crate::ui) fn agent_tools(_: &MachineInfo, _: &SessionInfo, _: &Picks) -> Tools {
    Tools::default()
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

/// …nor whether to trust a folder.
pub(in crate::ui) fn asks_trust(_: &Live, _: &MachineInfo, _: &SessionInfo) -> bool {
    false
}

pub(in crate::ui) fn trust_cards(
    _: &Live,
    _: &MachineInfo,
    _: &SessionInfo,
    _: &Detail,
    _: &Context<Root>,
) -> Vec<Div> {
    Vec::new()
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

pub(in crate::ui) fn settings_modal(_: &Root, _: &Page, _: &Context<Root>) -> Option<AnyElement> {
    None
}

/// 端末 is a screen of the sidebar's, and 「バージョン」 is in the settings.
pub(in crate::ui) const DEVICES_IN_SETTINGS: bool = false;

pub(in crate::ui) fn open_devices(root: &mut Root, cx: &mut Context<Root>) {
    root.go(Route::Devices, cx);
}

pub(in crate::ui) fn machines_shown(_: &Root, _: &App) -> bool {
    false
}

pub(in crate::ui) fn machine_sections(_: &Page, _: &Context<Root>) -> Vec<Div> {
    vec![]
}

pub(in crate::ui) fn devices_words() -> Cow<'static, str> {
    Cow::Borrowed("")
}

pub(in crate::ui) fn settings_category_picked(_: &mut Root, _: &mut Context<Root>) {}

pub(in crate::ui) fn settings_badge(_: &Live) -> Option<String> {
    None
}

pub(in crate::ui) fn registered_beside(_: &Root, _id: &str, _: &App) -> Vec<String> {
    vec![]
}

pub(in crate::ui) fn revoke_title(_name: &str) -> Option<String> {
    None
}

pub(in crate::ui) fn register_device_note(_server: &str) -> Div {
    gpui::div()
}

/// Nor is there a category of all the agents' defaults: each has its own.
pub(in crate::ui) fn default_sections(_: &Page, _: &Context<Root>) -> Vec<Div> {
    Vec::new()
}

pub(in crate::ui) fn model_picker_key(_: &mut Root, _key: &str, _: &mut Window, _: &mut Context<Root>) -> bool {
    false
}
