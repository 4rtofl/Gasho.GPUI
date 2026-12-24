// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Gasho Canary's side of [`super`]: the trial features the screens have, each in a module of its own.

use egpui::SidebarLook;
use gasho_gpui::state::{HubToClient, MachineInfo, SessionInfo};
use gasho_gpui::usage::LimitRow;
use gasho_gpui::worktree::grouping::Grouping;
use gpui::{
    AnyElement, App, Context, Div, Entity, FocusHandle, InteractiveElement, IntoElement, Pixels, Point, ScrollHandle,
    Size, Window,
};

use super::super::dialogs::Menu;
use super::super::input::TextInput;
use super::super::plus_menu::PlusItem;
use super::super::settings::{Settings, item_look};
use super::super::sidebar::{add_repo, tiles};
use super::super::{
    Detail, Live, Root, SidebarState, dialogs, file_viewer as viewer, plugin_view, question_bubble, scheduled,
    week_pace,
};
use super::OpenFile;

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
pub(in crate::ui) fn scheduled_over_box(
    machine: &MachineInfo,
    session: &SessionInfo,
    detail: &Detail,
    carded: bool,
) -> bool {
    scheduled::shown(machine, session, detail, carded)
}

pub(in crate::ui) fn scheduled_messages(
    machine: &MachineInfo,
    session: &SessionInfo,
    detail: &Detail,
    carded: bool,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    scheduled::render(machine, session, detail, carded, cx)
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

/// The keys of a browser and an editor over the tabs, the launch form and the settings (tab-shortcuts,
/// 4rtofl/Gasho.Epic#1097), taken before the field with the focus.
pub(in crate::ui) fn take_keys<E: InteractiveElement>(shell: E, root: &Entity<Root>, window: &Window) -> E {
    shell.capture_key_down(window.listener_for(root, Root::shortcut_key_down))
}

/// Whether the message written is kept by gasho-daemon to send at the time picked, rather than sent at once.
pub(in crate::ui) fn sends_later(detail: &Detail) -> bool {
    detail.send_at.is_some()
}

/// Where the clone's screen says a repository it could not register can be (add-repo, 4rtofl/Gasho.Epic#1225, as are
/// those that follow).
pub(in crate::ui) const REGISTER_HINT: &str = "サイドバーの「リポジトリを追加」から、このフォルダーを登録できます。";

/// The button beside the worktrees' title that brings a repository in: 「リポジトリを追加」, with its panel. `ordered`: the
/// button that puts the order back is at its right.
pub(in crate::ui) fn repo_button(root: &Root, live: &Live, ordered: bool, cx: &Context<Root>) -> AnyElement {
    add_repo::button(root, live, ordered, cx)
}

/// The filter's menu has no 「リポジトリを登録・解除…」: the panel is beside it.
pub(in crate::ui) fn registers_in_filter() -> bool {
    false
}

/// The command palette's 「リポジトリを登録・解除…」 opens the panel.
pub(in crate::ui) fn register_repos(root: &mut Root, _: &mut Window, cx: &mut Context<Root>) {
    root.show_add_repo(cx);
}

pub(in crate::ui) fn sidebar_panel_open(state: &SidebarState) -> bool {
    state.add_repo.is_open()
}

pub(in crate::ui) fn close_sidebar_panel(state: &mut SidebarState) {
    state.add_repo.close();
}

/// The field a trial feature's panel in the sidebar has.
pub(in crate::ui) fn sidebar_field(state: &SidebarState) -> Option<&Entity<TextInput>> {
    state.add_repo.field()
}

/// What the list shows with no repository in it.
pub(in crate::ui) fn no_repos(live: &Live, collapsed: bool, cx: &Context<Root>) -> Option<AnyElement> {
    add_repo::none_yet(live, collapsed, cx)
}

/// `body`, a part of the list of the repository in the folder `folder` of `machine`: lit from `top` down while that is
/// the one registered last.
pub(in crate::ui) fn lit_repo(state: &SidebarState, machine: &str, folder: Option<&str>, top: f32, body: Div) -> Div {
    add_repo::lit(state, machine, folder, top, body)
}

/// Last in the list, which scrolls in `scroll`: scrolls it to the repository lit.
pub(in crate::ui) fn lit_repo_in_view(state: &SidebarState, scroll: &ScrollHandle) -> Option<AnyElement> {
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

/// The file at `path` on the working server, called `name`, which the person or Claude sent, opens in the Viewer
/// (file-viewer, 4rtofl/Gasho.Epic#1260).
pub(in crate::ui) fn opens_file(path: &str, name: &str) -> Option<OpenFile> {
    let (path, name) = (path.to_owned(), name.to_owned());
    Some(Box::new(move |root, cx| {
        root.open_file_viewer(path.clone(), name.clone(), None, cx);
    }))
}

pub(in crate::ui) fn viewing_file(detail: &Detail) -> bool {
    viewer::is_open(detail)
}

/// Whether the text of the file open in the Viewer has the keys, which the window then leaves to it.
pub(in crate::ui) fn file_text_focused(detail: &Detail, window: &Window) -> bool {
    viewer::text_focused(detail, window)
}

pub(in crate::ui) fn close_file(detail: &mut Detail) {
    viewer::close(detail);
}

/// A video of the Viewer goes back in it from the whole screen: whether it was over it.
pub(in crate::ui) fn leave_full_screen(root: &mut Root, window: &Window, cx: &mut Context<Root>) -> bool {
    root.leave_viewed_full_screen(window, cx)
}

/// The first pictures of the videos Claude sent (4rtofl/Gasho.Epic#1268) are read with the images it sent…
pub(in crate::ui) fn read_covers(root: &mut Root, cx: &mut Context<Root>) {
    root.read_covers(cx);
}

/// …those that could not be, once more after this…
pub(in crate::ui) fn forget_failed_covers(detail: &mut Detail) {
    viewer::forget_failed_covers(detail);
}

/// …and open them in the Viewer from the conversation, `height` high in it: none of a video that is not played, which is
/// listed with the other files.
pub(in crate::ui) fn video_card(
    detail: &Detail,
    id: &str,
    path: &str,
    height: f32,
    scale: f32,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    viewer::video_card(detail, id, path, height, scale, cx)
}

pub(in crate::ui) fn file_viewer(
    root: &Root,
    online: bool,
    window: Size<Pixels>,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    viewer::render(root, online, window, cx)
}

/// The file panel opens the file at `path` of the session's folder…
pub(in crate::ui) fn panel_file_asked(root: &mut Root, path: &str) {
    root.panel_file_asked(path);
}

/// …and has read it: the Viewer opens one the panel has nothing of to show (`shown`)…
pub(in crate::ui) fn panel_file_read(root: &mut Root, path: &str, shown: bool, cx: &mut Context<Root>) {
    root.panel_file_read(path, shown, cx);
}

/// …and opens it again, once closed, from under what the panel says of it.
pub(in crate::ui) fn panel_file_button(detail: &Detail, path: &str, cx: &Context<Root>) -> Option<AnyElement> {
    viewer::panel_file_button(detail, path, cx)
}

/// The sidebar's items as tiles with their icon alone, while they are picked so and it is not folded to its icons
/// (sidebar-tiles, 4rtofl/Gasho.Epic#1231)…
pub(in crate::ui) fn item_tiles(
    root: &Root,
    live: &Live,
    look: &SidebarLook,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    (root.sidebar.item_tiles && !look.collapsed).then(|| tiles::render(root, live, cx))
}

pub(in crate::ui) fn shows_item_tiles(sidebar: &SidebarState) -> bool {
    sidebar.item_tiles && (sidebar.narrow || !sidebar.collapsed)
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

pub(in crate::ui) fn item_look_card(sidebar: &SidebarState, settings: &Settings, cx: &Context<Root>) -> Option<Div> {
    Some(item_look::card(sidebar, settings, cx))
}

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
