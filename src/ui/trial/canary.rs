// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Gasho Canary's side of [`super`]: the trial features the screens have, each in a module of its own.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::Arc;

use egpui::SidebarLook;
use gasho_gpui::config::{Config, Device, Notify};
use gasho_gpui::file_router::FileKey;
use gasho_gpui::http::Agent;
use gasho_gpui::hub;
use gasho_gpui::i18n;
use gasho_gpui::image_view::is_more_image;
use gasho_gpui::launch::Orchestration;
use gasho_gpui::media_controller::Outcome;
use gasho_gpui::plugin::{self, PluginEntry, PluginInfo, Tone};
use gasho_gpui::state::{CommandResult, FileContent, FileImage, MachineInfo, SentFile, SentFileKind, SessionInfo};
use gasho_gpui::usage::LimitRow;
use gasho_gpui::worktree::grouping::Grouping;
use gpui::{
    AnyElement, App, Context, Div, Entity, FocusHandle, InteractiveElement, IntoElement, KeyBinding, Pixels,
    RenderImage, ScrollHandle, SharedString, Stateful, Styled, SvgRenderer, Window,
};

use super::super::anim::Hovered;
use super::super::browser_panel::{self, Browser};
use super::super::conversation_pick::TextPicks;
use super::super::detail::View;
use super::super::dialogs::{Menu, MenuAction, Stop};
use super::super::dock_panel::{self, DockView};
use super::super::files_panel::{Files, encoding};
use super::super::fonts::{MonoText, mono_text};
use super::super::g2rusl;
use super::super::input::TextInput;
use super::super::launcher::{self, Drawn};
use super::super::markdown_view::{Md, Paragraph, Reply};
use super::super::pickers::Tools;
use super::super::plus_menu::PlusItem;
use super::super::reply_card::NotSent;
use super::super::settings::{
    self, Page, Settings, island, item_look, language, machines, modal, themes, worker_notices,
};
use super::super::sidebar::view::SidebarView;
use super::super::sidebar::{add_repo, tiles};
use super::super::tab_stops::Stops;
use super::super::{
    Detail, Launcher, Live, Picks, Root, Route, SidebarState, agent_tools, composer, dialogs, media::Came, more_images,
    question_bubble, rerouted as rerouted_note, scheduled, session_header as header, shortcuts, sidebar,
    slash_commands, touch, week_pace,
};

/// Where an image is among its frames (animated-images, 4rtofl/Gasho.Epic#1271, as are the four that follow): what
/// shows it, an image sent in the conversation, the buttons under one, and what lies over the images of a page.
pub(in crate::ui) use super::super::animated_image::{
    Playback, controls as frame_controls, over_the_images, played, sent as sent_frames,
};

/// The header over a session, `width` wide: one row, with the buttons of the panels (header-toolbar), or, as picked in the
/// settings, the place of the island over the conversation (header-island, as are those that follow).
pub(in crate::ui) fn session_header(
    live: &Live,
    detail: &Detail,
    view: &View<'_>,
    width: f32,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    match view.island {
        Some(spot) => header::island::place(live, spot).into_any_element(),
        None => header::render(live, detail, view, width, cx).into_any_element(),
    }
}

/// Whether the header is always there, as an island: nothing hides it.
pub(in crate::ui) fn header_stays(root: &Root) -> bool {
    root.island.on
}

/// How much of the conversation's top is under the header, in px.
pub(in crate::ui) fn header_over_conversation(root: &Root) -> f32 {
    header::island::over_conversation(root)
}

/// [`Root`] is drawn again, and lays out again where the header goes.
pub(in crate::ui) fn header_drawn(root: &Root) {
    if let Some(spot) = root.island.spot() {
        spot.forget();
    }
}

/// [`Root`] was told to be drawn again: so is the header it does not draw.
pub(in crate::ui) fn follow_header(root: &mut Root, cx: &mut Context<Root>) {
    header::island::follow(root, cx);
}

/// The header [`Root`] does not draw, over it.
pub(in crate::ui) fn header_layer(root: &Root) -> Option<AnyElement> {
    header::island::layer(root)
}

/// Whether 合掌モード is on (gassho-mode, as are the two that follow).
pub(in crate::ui) fn gassho_mode(root: &Root) -> bool {
    root.gassho.on()
}

/// Whether the easter egg that switches it is over the window: it takes the keys itself.
pub(in crate::ui) fn gassho_open(root: &Root) -> bool {
    root.gassho.open()
}

/// The easter egg, over all of the window.
pub(in crate::ui) fn gassho_layer(root: &Root) -> Option<AnyElement> {
    root.gassho.layer()
}

/// Whether the keys are in it.
pub(in crate::ui) fn header_focused(root: &Root, window: &Window, cx: &App) -> bool {
    header::island::focused(root, window, cx)
}

/// Esc in it, or in one of its lists: true where it closed something.
pub(in crate::ui) fn escape_header(root: &mut Root, window: &mut Window, cx: &mut Context<Root>) -> bool {
    root.escape_island(window, cx)
}

/// The items the trial features add to the open session's 「＋」 after 「ファイルを添付」, each where the working server
/// answers it: 「メッセージを予約」 (scheduled-messages, 4rtofl/Gasho.Epic#849) and 「アカウントを切り替え」
/// (session-account-switch, 4rtofl/Gasho.Epic#994).
pub(in crate::ui) fn plus_items(live: &Live) -> Vec<PlusItem> {
    (live
        .open_session()
        .and_then(|(machine, _)| scheduled::plus_item(machine)))
    .into_iter()
    .chain(dialogs::switch_account::plus_item(live))
    .collect()
}

/// Whether the session's messages kept to send later, or the time picked for the one written, are over the box
/// (scheduled-messages).
pub(in crate::ui) fn scheduled_over_box(machine: &MachineInfo, session: &SessionInfo, detail: &Detail) -> bool {
    scheduled::shown(machine, session, detail)
}

pub(in crate::ui) fn scheduled_messages(
    machine: &MachineInfo,
    session: &SessionInfo,
    detail: &Detail,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    scheduled::render(machine, session, detail, cx)
}

/// What the tab of the session `session_id` of `machine` holds on the page of the session `page`: the bubble
/// 「✋質問」 under it, for 5 seconds, as the session comes to wait for an answer (tab-question-bubble,
/// 4rtofl/Gasho.Epic#958).
pub(in crate::ui) fn tab_bubble(
    live: &Live,
    page: &str,
    machine: &str,
    session_id: &str,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    Some(question_bubble::in_tab(&live.question_bubbles, page, machine, session_id, cx).into_any_element())
}

/// The bindings of the keys [`take_keys`] takes.
pub(in crate::ui) fn key_bindings() -> Vec<KeyBinding> {
    shortcuts::key_bindings()
}

/// The keys of a browser and an editor over the tabs, the launch form and the settings (tab-shortcuts,
/// 4rtofl/Gasho.Epic#1097), and those that play an image (animated-images), taken before the field with the focus.
pub(in crate::ui) fn take_keys<E: InteractiveElement>(shell: E, root: &Entity<Root>, window: &Window) -> E {
    shortcuts::take_keys(shell, root, window).capture_key_down(window.listener_for(root, Root::frame_key_down))
}

/// Whether the message written is kept by gasho-daemon to send at the time picked, rather than sent at once.
pub(in crate::ui) fn sends_later(detail: &Detail) -> bool {
    detail.send_at.is_some()
}

/// Whether what is written in the message box was one of the commands the box does itself, `/model` and the like
/// (slash-commands, 4rtofl/Gasho.Epic#1750), now done: it is not to be sent.
pub(in crate::ui) fn take_command(root: &mut Root, window: &mut Window, cx: &mut Context<Root>) -> bool {
    slash_commands::take(root, window, cx)
}

/// Where the clone's screen says a repository it could not register can be (add-repo, 4rtofl/Gasho.Epic#1225, as are
/// those that follow).
pub(in crate::ui) fn register_hint() -> Cow<'static, str> {
    i18n::text("app-register-folder-in-panel")
}

/// The button beside the worktrees' title that brings a repository in: 「リポジトリを追加」, with its panel. `beside`: how
/// many buttons are at its right.
pub(in crate::ui) fn repo_button(root: &Root, live: &Live, beside: usize, cx: &Context<Root>) -> AnyElement {
    add_repo::button(root, live, beside, cx)
}

/// The filter's menu has no 「リポジトリを登録・解除…」: the panel is beside it.
pub(in crate::ui) fn registers_in_filter() -> bool {
    false
}

/// The command palette's 「リポジトリを登録・解除…」 opens the panel.
pub(in crate::ui) fn register_repos(root: &mut Root, _: &mut Window, cx: &mut Context<Root>) {
    root.show_add_repo(cx);
}

pub(in crate::ui) fn sidebar_panel_open(state: &SidebarView) -> bool {
    state.add_repo.is_open()
}

pub(in crate::ui) fn close_sidebar_panel(state: &mut SidebarView) {
    state.add_repo.close();
}

/// The panel that opened in the place of what was opened from `opener` gives the keys back there: whether it is open.
pub(in crate::ui) fn sidebar_panel_opened_from(state: &mut SidebarView, opener: &FocusHandle) -> bool {
    state.add_repo.opened_from(opener)
}

/// The field a trial feature's panel in the sidebar has.
pub(in crate::ui) fn sidebar_field(state: &SidebarView) -> Option<&Entity<TextInput>> {
    state.add_repo.field()
}

/// What the list shows with no repository in it.
pub(in crate::ui) fn no_repos(live: &Live, collapsed: bool, cx: &Context<Root>) -> Option<AnyElement> {
    add_repo::none_yet(live, collapsed, cx)
}

/// `body`, a part of the list of the repository in the folder `folder` of `machine`: lit from `top` down while that is
/// the one registered last.
pub(in crate::ui) fn lit_repo(state: &SidebarView, machine: &str, folder: Option<&str>, top: f32, body: Div) -> Div {
    add_repo::lit(state, machine, folder, top, body)
}

/// Last in the list, which scrolls in `scroll`: scrolls it to the repository lit.
pub(in crate::ui) fn lit_repo_in_view(state: &SidebarView, scroll: &ScrollHandle) -> Option<AnyElement> {
    add_repo::lit_in_view(state, scroll)
}

/// The menu of the worktree `key`'s row: it takes off the worktree's repository too where no heading's menu does.
pub(in crate::ui) fn worktree_menu(live: &Live, grouping: Grouping, key: &str) -> Menu {
    add_repo::worktree_menu(live, grouping, key)
}

/// The bar `meter` of the limit `row` in the usage details, with a line over it where a weekly limit's week is now
/// (week-pace, 4rtofl/Gasho.Epic#1223)…
pub(in crate::ui) fn limit_meter(row: &LimitRow, now: f64, meter: Div) -> Div {
    week_pace::over_meter(row, now, meter)
}

/// …and 「現在：7日中3日目」 at the right of `reset`, when it starts again.
pub(in crate::ui) fn limit_reset(row: &LimitRow, now: f64, reset: Div) -> Div {
    week_pace::beside_reset(row, now, reset)
}

/// The image `bytes`, of type `mime`, where it is an AVIF, an ICO, a TIFF or a HEIC (more-images,
/// 4rtofl/Gasho.Epic#1272, as are those that follow): none for gpui to read it.
pub(in crate::ui) fn read_image(mime: &str, bytes: &[u8], svg: &SvgRenderer) -> Option<Came> {
    more_images::read(mime, bytes, svg)
}

/// Why an image kept as one of type `mime` is not drawn.
pub(in crate::ui) fn not_drawn(mime: &str) -> Option<Cow<'static, str>> {
    more_images::not_drawn(mime)
}

/// `said`, why an image is not drawn, on as many lines as it takes in a narrow place: gpui's text is as wide as its one
/// line at the least.
pub(in crate::ui) fn on_lines(said: Div) -> Div {
    said.min_w_0()
}

/// What is said of `image` beside its size: which page it is of a TIFF that has others, and that it is drawn smaller.
pub(in crate::ui) fn image_note(image: &Arc<RenderImage>) -> Option<String> {
    more_images::note(image)
}

/// `file` as the file panel keeps it. A TIFF or a HEIC that is a text, as what Git LFS leaves in the place of one it did not
/// get, is an image that cannot be read, as a PNG that is one: gasho-daemon gives the text of these alone.
pub(in crate::ui) fn panel_file(mut file: FileContent) -> FileContent {
    if is_more_image(&file.path) {
        file.text = None;
    }
    file
}

/// The image the file panel shows of `file`, one not every screen draws too.
pub(in crate::ui) fn panel_image(file: &FileContent) -> Option<FileImage> {
    file.image.as_ref().or(file.other_image.as_ref()).cloned()
}

/// Whether [`panel_image`] gives one, whose data is not to be copied as the panel is drawn.
fn has_image(file: &FileContent) -> bool {
    file.image.is_some() || file.other_image.is_some()
}

/// Why the file panel has no image of `file`, at `path`, for what this app or its gasho-daemon does not do: one from before
/// 4rtofl/Gasho.Daemon#377 says of a TIFF and a HEIC what it says of any file that is not text.
pub(in crate::ui) fn no_panel_image(path: &str, file: &FileContent) -> Option<String> {
    const MOST: u64 = 5 * 1024 * 1024;
    if has_image(file) || !is_more_image(path) {
        return None;
    }
    if let Some(Outcome::Unsupported(mime)) = never_drawn(path) {
        return not_drawn(&mime).map(|why| i18n::text_with("images-why", [("why", why.into())]));
    }
    // It gave the text of one that is a text, which none draws.
    (file.size <= MOST && (file.binary || file.too_large)).then(|| i18n::text("images-old-daemon").into_owned())
}

/// The image at `path`, read through gasho-hub's `/media/`, as far as its format is one this app draws.
pub(in crate::ui) async fn fetch_media(
    agent: &Agent,
    server: &str,
    device: &Device,
    machine: &str,
    session_id: &str,
    path: &str,
) -> Result<hub::Media, hub::Error> {
    more_images::fetch(agent, server, device, machine, session_id, path).await
}

/// What is said of the image at `path` until it is read: this app draws none of the format it is named as.
pub(in crate::ui) fn never_drawn(path: &str) -> Option<Came> {
    more_images::never_drawn(path)
}

/// Whether the image `file` Claude sent is offered to be saved where it cannot be shown: gasho-daemon lists it as a file, or
/// it is an AVIF, which is not shown everywhere.
pub(in crate::ui) fn saved_unread(file: &SentFile) -> bool {
    file.kind == SentFileKind::File || file.path.to_ascii_lowercase().ends_with(".avif")
}

/// What is kept in the place of an image that could not be read for `error`.
pub(in crate::ui) fn not_read(error: &hub::Error) -> Came {
    more_images::not_read(error)
}

/// The encoding the file open in the files' panel is asked for in (text-encoding, 4rtofl/Gasho.Epic#1273, as are those
/// that follow)…
pub(in crate::ui) fn file_encoding(root: &Root, cx: &App) -> Option<String> {
    encoding::asked(root, cx)
}

/// …whether the open session's working server takes one…
pub(in crate::ui) fn file_encodings_taken(live: &Live) -> bool {
    encoding::taken(live)
}

/// …the one an image of a reply is asked for in…
pub(in crate::ui) fn reply_file_encoding(root: &Root, key: &FileKey, cx: &App) -> Option<String> {
    encoding::of_reply_file(root, key, cx)
}

/// …whether the file is read again, as its working server comes back, only once it says it takes one…
pub(in crate::ui) fn file_encodings_awaited(root: &Root, cx: &App) -> bool {
    encoding::awaited(root, cx)
}

/// …which it now says…
pub(in crate::ui) fn file_encodings_told(root: &mut Root, cx: &mut Context<Root>) {
    encoding::told(root, cx);
}

/// …whether the answer that came for the file is not shown…
pub(in crate::ui) fn file_answer_passed_over(
    root: &mut Root,
    file: Option<&FileContent>,
    cx: &mut Context<Root>,
) -> bool {
    encoding::passed_over(root, file, cx)
}

/// …those picked, moved from the session `from` to `to`, its ID after /clear…
pub(in crate::ui) fn move_file_encodings(files: &mut Files, machine: &str, from: &str, to: &str) {
    encoding::move_picked(files, machine, from, to);
}

/// …the one picked, forgotten as the file is made anew…
pub(in crate::ui) fn forget_file_encoding(files: &mut Files, machine: &str, session_id: &str, path: &str) {
    encoding::forget(files, machine, session_id, path);
}

/// …whether its text is not UTF-8, which is not edited…
pub(in crate::ui) fn file_view_only(files: &Files) -> bool {
    encoding::view_only(files)
}

/// …why it is not shown, where another can be picked (`offered`)…
pub(in crate::ui) fn file_unshown(files: &Files, offered: bool) -> Option<Cow<'static, str>> {
    encoding::unshown(files, offered)
}

/// …whether the keys are in the field where another is picked…
pub(in crate::ui) fn file_encoding_focused(root: &Root, window: &Window, cx: &App) -> bool {
    encoding::focused(root, window, cx)
}

/// …and that field, in the file's line, and that the file is only looked at.
pub(in crate::ui) fn file_encoding_in_line(
    files: &Files,
    offered: bool,
    online: bool,
    cx: &Context<Root>,
) -> Vec<AnyElement> {
    encoding::in_line(files, offered, online, cx)
}

/// The colors of the file the files panel shows (code-highlight, 4rtofl/Gasho.Epic#1274)…
pub(in crate::ui) use super::super::highlight::FileColors;

/// …the text `text` of a code block said to be in `lang`, in its colors…
pub(in crate::ui) fn code_text(detail: &Detail, lang: &str, text: SharedString, cx: &Context<Root>) -> MonoText {
    let colors = detail.transcript_cache.code_colors.draw(lang, &text, cx);
    mono_text(text).colored(colors)
}

/// …which the code blocks of `opened`, a session shown again, may have from before.
pub(in crate::ui) fn share_code_colors(colors: &FileColors, opened: &mut Detail) {
    opened.transcript_cache.code_colors = colors.blocks.clone();
}

/// The colors the window opens in, by the variables' names, as the settings kept them (theme-setting,
/// 4rtofl/Gasho.Epic#1255): those of the theme picked on this device, or, until one is, those drawn with last…
pub(in crate::ui) fn theme_at_start(saved: Option<&Config>) -> BTreeMap<String, String> {
    match themes::picked(saved) {
        Some(theme) => theme.values(),
        None => saved.map(|c| c.theme.clone()).unwrap_or_default(),
    }
}

/// …and those drawn with while gasho-hub has `plugins`: until a theme is picked, those of the one whose plugin is
/// enabled, as the app has them.
pub(in crate::ui) fn theme_in_use(root: &Root, plugins: &[PluginInfo]) -> BTreeMap<String, String> {
    themes::in_use(root.picked_theme, plugins).values()
}

/// The card to pick it in 設定 › 表示, which is found by these words too.
pub(in crate::ui) fn theme_card(page: &Page, cx: &Context<Root>) -> Option<Div> {
    Some(themes::card(page, cx))
}

pub(in crate::ui) fn theme_words() -> String {
    themes::words()
}

/// What the card of the plugin `entry` says of it on the plugins screen, `status` making it with the note on it
/// ([`plugin::plugin_note`]): a theme's says where themes are picked, in place of which of two enabled is in use.
pub(in crate::ui) fn plugin_status(
    entry: &PluginEntry,
    plugins: &[PluginInfo],
    status: impl FnOnce(Option<&str>) -> Vec<(String, Tone)>,
) -> Vec<(String, Tone)> {
    if themes::is_theme(entry) {
        return themes::plugin_status(entry, status(None));
    }
    let note = entry.info.and_then(|info| plugin::plugin_note(plugins, info));
    status(note.as_deref())
}

/// What 「会話の文字の大きさ」 is of: what is read in the views of the plugins too (wasm-plugins).
pub(in crate::ui) fn text_size_says() -> SharedString {
    i18n::text("settings-text-size-description-plugins").into()
}

/// The category 設定 › 言語 that picks the language the screens are in (display-language, 4rtofl/Gasho.Epic#1286,
/// #2179), what its row says under its name, what 「設定を探す」 finds it by, and its field.
pub(in crate::ui) fn language_card(page: &Page, cx: &Context<Root>) -> Option<Div> {
    Some(language::language_card(page, cx))
}

pub(in crate::ui) fn language_summary(page: &Page) -> Option<String> {
    Some(language::summary(page.language))
}

pub(in crate::ui) fn language_summary_of(root: &Root) -> Option<String> {
    Some(language::summary(&root.language))
}

pub(in crate::ui) fn language_words() -> String {
    language::words()
}

/// The card in 設定 › 表示 that makes the header an island, which is found by these words too.
pub(in crate::ui) fn island_card(page: &Page, cx: &Context<Root>) -> Option<Div> {
    Some(island::card(page, cx))
}

pub(in crate::ui) fn island_words() -> String {
    island::words()
}

/// Whether this device is told of the sessions another one started, under the kinds it is told of in 設定 › 通知
/// (worker-notices, 4rtofl/Gasho.Epic#2278), which is found by these words too.
pub(in crate::ui) fn worker_notices(notify: &Notify, settings: &Settings, cx: &Context<Root>) -> Option<AnyElement> {
    Some(worker_notices::row(notify, settings, cx))
}

pub(in crate::ui) fn worker_notices_words() -> String {
    worker_notices::words()
}

pub(in crate::ui) fn language_field<'a>(root: &'a Root, cx: &App) -> Option<&'a Entity<TextInput>> {
    language::field(root, cx)
}

/// The sidebar's items as tiles with their icon alone, while they are picked so and it is not folded to its icons
/// (sidebar-tiles, 4rtofl/Gasho.Epic#1231)…
pub(in crate::ui) fn item_tiles(
    root: &Root,
    live: &Live,
    look: &SidebarLook,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    (root.sidebar_view.read(cx).item_tiles && !look.collapsed).then(|| tiles::render(root, live, cx))
}

pub(in crate::ui) fn shows_item_tiles(root: &Root, cx: &App) -> bool {
    let place = &root.sidebar;
    root.sidebar_view.read(cx).item_tiles && (place.narrow || !place.collapsed)
}

/// …which the keys come to: the focus of each on screen, in their order…
pub(in crate::ui) fn item_tile_stops(root: &Root, cx: &App) -> Vec<FocusHandle> {
    tiles::stops(root, cx)
}

/// …whether one has the focus and keeps it, asked as the window is drawn…
pub(in crate::ui) fn item_tile_focused(root: &Root, window: &Window, cx: &App) -> bool {
    tiles::keep_focus(root, window, cx)
}

/// …and Tab among them, on the screens that do not take it into them themselves.
pub(in crate::ui) fn tab_item_tiles(root: &Root, back: bool, window: &mut Window, cx: &mut App) -> bool {
    tiles::tab(root, back, window, cx)
}

/// 設定 › サイドバー has a card to pick between them and the rows, kept on this device where the others there are
/// gasho-hub's: each card says where.
pub(in crate::ui) const ITEM_LOOK: bool = true;

pub(in crate::ui) fn item_look_card(sidebar: &SidebarView, settings: &Settings, cx: &Context<Root>) -> Option<Div> {
    Some(item_look::card(sidebar, settings, cx))
}

/// The button that opens the IntegratedBrowser (integrated-browser, 4rtofl/Gasho.Epic#1554), beside the one that shows the
/// header, while the header is hidden and the agent of the session open operates the browser unseen.
pub(in crate::ui) fn hidden_browser_button(
    root: &Root,
    live: &Live,
    stops: &Stops,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    let (_, session) = live.open_session().filter(|_| !root.header_open())?;
    header::hidden_browser(live, session, &root.panel, stops, cx)
}

/// How wide the panel open is at the most: a page has more to show than the rest, and has what the conversation leaves.
pub(in crate::ui) fn panel_max_width(root: &Root) -> f32 {
    if root.browser_shown() {
        f32::INFINITY
    } else {
        dock_panel::MAX_WIDTH
    }
}

/// The panel's width as it was kept, which the browser may have had wider than the other panels are
/// ([`panel_max_width`]).
pub(in crate::ui) fn kept_panel_width(width: f32) -> f32 {
    dock_panel::clamp_panel_width(width, f32::INFINITY, f32::INFINITY)
}

/// Whether the panel beside the conversation takes its place.
pub(in crate::ui) fn panel_is_full(root: &Root, dock: &DockView, cx: &App) -> bool {
    root.browser_shown() && dock.browser.read(cx).is_full()
}

/// Whether the panel lies over the conversation, and over what the conversation has over itself.
pub(in crate::ui) fn panel_over_conversation(root: &Root, cx: &App) -> bool {
    root.browser_shown() && root.dock_layout(root.room(), cx).is_some_and(|dock| dock.overlay)
}

/// Whether the panel alone in a narrow window has a bar of its own in place of the top bar.
pub(in crate::ui) fn panel_has_bar(root: &Root) -> bool {
    root.browser_shown() && root.panel_alone()
}

/// The field of the browser's address, while it is written.
pub(in crate::ui) fn panel_field<'a>(root: &Root, cx: &'a App) -> Option<&'a Entity<TextInput>> {
    root.browser_field(cx)
}

pub(in crate::ui) fn panel_keeps_focus(root: &Root, window: &Window, cx: &App) -> bool {
    root.browser_keeps_focus(window, cx)
}

/// Whether the keys go to the browser's page.
pub(in crate::ui) fn page_focused(root: &Root, window: &Window, cx: &App) -> bool {
    root.page_focused(window, cx)
}

/// Esc in the browser's bars, before it closes the panel; whether it did anything.
pub(in crate::ui) fn panel_escape(root: &mut Root, window: &mut Window, cx: &mut Context<Root>) -> bool {
    root.browser_escape(window, cx)
}

/// How much wider the panel is than it was given: the stack of the comments is beside the page.
pub(in crate::ui) fn panel_extra(root: &Root, dock: &DockView, cx: &App) -> f32 {
    if root.browser_shown() {
        dock.browser.read(cx).beside_page()
    } else {
        0.
    }
}

/// Whether a comment on a page is written and not sent, in whichever session: they are in memory alone.
#[cfg(not(any(target_family = "wasm", target_os = "android")))]
pub(in crate::ui) fn comments_written(root: &Root, cx: &App) -> bool {
    root.browser(cx).read(cx).comments_written(cx)
}

/// What was written is forgotten, of every session: the comments on pages too.
pub(in crate::ui) fn forget_comments(root: &Root, cx: &mut App) {
    root.browser(cx).update(cx, Browser::forget_all_comments);
}

/// Whether the message `request`, sent to the session `key`, was taken (`sent`) is known now, or it is told of no more:
/// the conversation shows it (`sent`), or one sent after it; whether it was of comments on a page, which are in their
/// stack until then.
pub(in crate::ui) fn input_answered(
    root: &Root,
    key: &(String, String),
    request: &str,
    sent: bool,
    cx: &mut App,
) -> bool {
    root.browser(cx)
        .update(cx, |browser, cx| browser.comments_answered(key, request, sent, cx))
}

/// The result of the message `request` was lost with the connection.
pub(in crate::ui) fn input_lost(root: &Root, key: &(String, String), request: &str, cx: &mut App) {
    root.browser(cx)
        .update(cx, |browser, cx| browser.comments_lost(key, request, cx));
}

/// The message of comments was refused, as `result` says.
pub(in crate::ui) fn input_refused(root: &mut Root, result: &CommandResult, cx: &mut Context<Root>) {
    root.comments_refused(result, cx);
}

/// The message `text` the person sent, `key` in the conversation, where it is of comments on a page: the elements'
/// names and the comments, in place of what the agent is told of them.
pub(in crate::ui) fn comments_sent(key: &str, text: &str, picks: &TextPicks, scale: f32) -> Option<AnyElement> {
    browser_panel::sent::render(key, text, picks, scale)
}

/// A `paragraph` of a reply with the cards its tickets are the places of (g2rusl, 4rtofl/Gasho.Epic#1460); none where
/// it has none…
pub(in crate::ui) fn reply_cards(md: &Md, reply: &Reply, paragraph: &Paragraph) -> Option<AnyElement> {
    g2rusl::reply_cards(md, reply, paragraph)
}

/// …and what became of the message the reply card or the card `card` of `session` sent: `error`, why it was not.
pub(in crate::ui) fn card_answered(
    root: &mut Root,
    session: &(String, String),
    card: &str,
    error: Option<&NotSent>,
    cx: &mut Context<Root>,
) {
    g2rusl::sent(root, session, card, error, cx);
}

/// The tools of the message box for the sessions of every agent (4rtofl/Gasho.Epic#2100): those `session` has, with what
/// is picked for its next message.
pub(in crate::ui) fn agent_tools(machine: &MachineInfo, session: &SessionInfo, picks: &Picks) -> Tools {
    agent_tools::offered(machine, session, picks)
}

/// 「オーケストレーション」 of the launch form on `machine`, over its folder, with the orchestrator's model while it is
/// on (orchestration, 4rtofl/Gasho.Epic#1735)…
pub(in crate::ui) fn launch_options(
    live: &Live,
    launcher: &Launcher,
    machine: &MachineInfo,
    drawn: &Drawn,
) -> Option<Div> {
    launcher::orchestration::render(live, launcher, machine, drawn)
}

/// …what Tab comes to of it, each with whether it can be used now…
pub(in crate::ui) fn launch_option_stops(live: &Live, launcher: &Launcher, machine: &MachineInfo) -> Vec<(Stop, bool)> {
    launcher::orchestration::stops(live, launcher, machine)
}

/// …and what the form's launch asks for of it: none while it is off.
pub(in crate::ui) fn launch_orchestration(
    live: &Live,
    launcher: &Launcher,
    machine: &MachineInfo,
) -> Option<Orchestration> {
    launcher::orchestration::asked(live, launcher, machine)
}

/// 「オーケストレーションで起動…」, the last of the menu of a 「＋」 that starts in the worktree `key` (orchestration,
/// 4rtofl/Gasho.Epic#1736): what it does, none where gasho-daemon does not take it…
pub(in crate::ui) fn launch_menu_action(machine: &MachineInfo, key: &str) -> Option<MenuAction> {
    launcher::orchestration::in_menu(machine).then(|| MenuAction::Orchestrate(key.to_owned()))
}

/// …and how it shows (`lit`: highlighted).
pub(in crate::ui) fn launch_menu_item(machine: &MachineInfo, lit: bool) -> Option<Hovered<Stateful<Div>>> {
    launcher::orchestration::in_menu(machine).then(|| launcher::orchestration::menu_item(lit))
}

/// 設定 › オーケストレーション (orchestration, 4rtofl/Gasho.Epic#1736): what its row says it is set to…
pub(in crate::ui) fn orchestration_summary(live: &Live) -> Option<String> {
    Some(settings::orchestration::summary(live))
}

/// …its cards…
pub(in crate::ui) fn orchestration_cards(page: &Page, cx: &Context<Root>) -> Vec<Div> {
    settings::orchestration::cards(page, cx)
}

/// …the fields shown in them…
pub(in crate::ui) fn orchestration_fields(settings: &Settings) -> impl Iterator<Item = &Entity<TextInput>> {
    settings.orchestration.fields()
}

/// …and a candidate of a role dragged there, once the window is left, and at Esc (whether one was dragged).
pub(in crate::ui) fn release_candidate(root: &mut Root, cx: &mut Context<Root>) {
    root.release_candidate(cx);
}

pub(in crate::ui) fn cancel_candidate_drag(root: &mut Root, cx: &mut Context<Root>) -> bool {
    root.cancel_candidate_drag(cx)
}

/// At the top of the message box of an orchestrator whose usage limit is near or reached: whether the card that asks who
/// goes on (orchestration, 4rtofl/Gasho.Epic#1737) is there…
pub(in crate::ui) fn asks_handoff(machine: &MachineInfo, session: &SessionInfo, detail: &Detail) -> bool {
    composer::handoff::shown(machine, session, detail)
}

/// …and the card, in a window `tall` high.
pub(in crate::ui) fn handoff_card(
    machine: &MachineInfo,
    session: &SessionInfo,
    detail: &Detail,
    tall: Pixels,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    composer::handoff::render(machine, session, detail, tall, cx)
}

/// Under that card, whether to trust the folders of the subtasks an orchestrator gave (orchestration,
/// 4rtofl/Gasho.Epic#2185): whether a card of one is there…
pub(in crate::ui) fn asks_trust(live: &Live, machine: &MachineInfo, session: &SessionInfo) -> bool {
    composer::trust::shown(live, machine, session)
}

/// …and the cards.
pub(in crate::ui) fn trust_cards(
    live: &Live,
    machine: &MachineInfo,
    session: &SessionInfo,
    detail: &Detail,
    cx: &Context<Root>,
) -> Vec<Div> {
    composer::trust::render(live, machine, session, detail, cx)
}

/// Under the header of a worker's session: the models its work went on from as their limits were, and why.
pub(in crate::ui) fn rerouted(
    machine: &MachineInfo,
    session: &SessionInfo,
    narrow: bool,
    tall: Pixels,
) -> Option<AnyElement> {
    rerouted_note::render(machine, session, narrow, tall)
}

/// The settings are in a dialog over the screen they are opened from (settings-modal, 4rtofl/Gasho.Epic#1143), a line
/// between their sections…
pub(in crate::ui) const SETTINGS_MODAL: bool = true;

/// …so that no screen is gone to for them (true), and going to another closes them…
pub(in crate::ui) fn go_over(root: &mut Root, route: &Route, cx: &mut Context<Root>) -> bool {
    root.go_over(route, cx)
}

pub(in crate::ui) fn settings_shown(root: &Root) -> bool {
    root.settings_modal_open()
}

/// Whether they fill the window, their categories and what those hold taking turns.
pub(in crate::ui) fn settings_narrow(sidebar: &SidebarState) -> bool {
    sidebar.narrow || touch::on()
}

/// …while they are open, the screen under them has neither the keys nor the mouse…
pub(in crate::ui) fn settings_modal_open(root: &Root) -> bool {
    root.settings_modal_open()
}

pub(in crate::ui) fn sync_settings_modal(root: &mut Root, window: &mut Window, cx: &mut Context<Root>) {
    root.sync_settings_modal(window, cx);
}

/// …Esc closing them, and Tab staying in them.
pub(in crate::ui) fn escape_settings_modal(root: &mut Root, window: &mut Window, cx: &mut Context<Root>) -> bool {
    root.escape_settings_modal(window, cx)
}

pub(in crate::ui) fn tab_settings_modal(
    root: &mut Root,
    back: bool,
    window: &mut Window,
    cx: &mut Context<Root>,
) -> bool {
    root.tab_settings_modal(back, window, cx)
}

pub(in crate::ui) fn settings_modal(root: &Root, page: &Page, cx: &Context<Root>) -> Option<AnyElement> {
    modal::render(root, page, cx)
}

/// 端末 is a category of the settings, in place of 「バージョン」, rather than a screen of the sidebar's
/// (4rtofl/Gasho.Epic#2165)…
pub(in crate::ui) const DEVICES_IN_SETTINGS: bool = true;

/// …which what led to the screen opens…
pub(in crate::ui) fn open_devices(root: &mut Root, cx: &mut Context<Root>) {
    root.go(Route::Settings, cx);
    root.show_machines(cx);
}

/// …whether it is what is shown…
pub(in crate::ui) fn machines_shown(root: &Root, cx: &App) -> bool {
    root.machines_shown(cx)
}

/// …what it holds…
pub(in crate::ui) fn machine_sections(page: &Page, cx: &Context<Root>) -> Vec<Div> {
    machines::sections(page, cx)
}

/// …and what it is found by.
pub(in crate::ui) fn devices_words() -> Cow<'static, str> {
    // The versions are in it too, which were a category of their own.
    Cow::Owned(format!(
        "{} {}",
        i18n::text("machines-words"),
        i18n::text("settings-versions")
    ))
}

/// Another category of the settings is shown, or this one again: 「端末」 begins at its list.
pub(in crate::ui) fn settings_category_picked(root: &mut Root, cx: &mut Context<Root>) {
    root.open_machine(None, cx);
    root.devices_reload(cx);
}

/// 「更新」 at 「設定」 in the sidebar, where 端末 had it.
pub(in crate::ui) fn settings_badge(live: &Live) -> Option<String> {
    sidebar::devices_badge(live)
}

/// What else is registered from the machine of the device `id`, whose registrations go with its own.
pub(in crate::ui) fn registered_beside(root: &Root, id: &str, cx: &App) -> Vec<String> {
    root.registered_beside(id, cx)
}

/// What the dialog that revokes a registration asks.
pub(in crate::ui) fn revoke_title(name: &str) -> Option<String> {
    Some(i18n::text_with("machines-unregister-title", [("name", name.into())]))
}

/// What 「端末を追加」 says over the code: what to do with it, and the address to write with it.
pub(in crate::ui) fn register_device_note(server: &str) -> Div {
    machines::device_note(server)
}

/// Among them, what the agents' new sessions start with is in one category…
pub(in crate::ui) fn default_sections(page: &Page, cx: &Context<Root>) -> Vec<Div> {
    modal::defaults::sections(page, cx)
}

/// …whose list of models takes the keys while it is open.
pub(in crate::ui) fn model_picker_key(root: &mut Root, key: &str, window: &mut Window, cx: &mut Context<Root>) -> bool {
    root.model_picker_key(key, window, cx)
}
