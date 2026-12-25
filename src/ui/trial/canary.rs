// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Gasho Canary's side of [`super`]: the trial features the screens have, each in a module of its own.

use std::collections::BTreeMap;

use egpui::SidebarLook;
use gasho_gpui::browser::AgentState;
use gasho_gpui::config::Config;
use gasho_gpui::html;
use gasho_gpui::markdown::Inline;
use gasho_gpui::plugin::{self, PluginEntry, PluginInfo, Tone};
use gasho_gpui::state::{CommandResult, MachineInfo, SessionInfo};
use gasho_gpui::usage::LimitRow;
use gasho_gpui::worktree::grouping::Grouping;
use gpui::{AnyElement, App, Context, Div, Entity, FocusHandle, InteractiveElement, IntoElement, ScrollHandle, Window};

use super::super::anim::Slots;
use super::super::conversation_pick::{Path, TextPicks};
use super::super::dialogs::Menu;
use super::super::input::TextInput;
use super::super::markdown_view::{Md, Shown};
use super::super::parts::Parts;
use super::super::plus_menu::PlusItem;
use super::super::settings::{Page, Settings, item_look, themes};
use super::super::sidebar::{add_repo, tiles};
use super::super::{
    Detail, Live, Root, SidePanel, SidebarState, browser_panel, dialogs, dock_panel, question_bubble, reply_html,
    scheduled, slash_commands, week_pace,
};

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

/// Whether what is written in the message box was one of the commands the box does itself, `/model` and the like
/// (slash-commands, 4rtofl/Gasho.Epic#1750), now done: it is not to be sent.
pub(in crate::ui) fn take_command(root: &mut Root, window: &mut Window, cx: &mut Context<Root>) -> bool {
    slash_commands::take(root, window, cx)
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

pub(in crate::ui) const THEME_WORDS: &str = "テーマ 配色 Gasho（標準） ayu Dark VS Code Dark 2026";

/// What the card of the plugin `entry` says of it on the plugins screen, `status` making it with the note on it
/// ([`plugin::plugin_note`]): a theme's says where themes are picked, in place of which of two enabled is in use.
pub(in crate::ui) fn plugin_status(
    entry: &PluginEntry,
    plugins: &[PluginInfo],
    status: impl FnOnce(Option<&str>) -> Vec<(String, Tone)>,
) -> Vec<(String, Tone)> {
    if themes::is_theme(entry) {
        return themes::plugin_status(status(None));
    }
    let note = entry.info.and_then(|info| plugin::plugin_note(plugins, info));
    status(note.as_deref())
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

/// The button of the session's header that opens the IntegratedBrowser beside the conversation (integrated-browser,
/// 4rtofl/Gasho.Epic#1554), with a mark while `session`'s agent operates it unseen. None
/// where there is no browser for this device ([`browser_panel::offered`]).
pub(in crate::ui) fn browser_button(
    panel: &SidePanel,
    session: &SessionInfo,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    browser_panel::offered().then(|| {
        let acting = browser_operated(session).then(|| session.agent());
        browser_panel::header_button(*panel == SidePanel::Browser, acting, cx).into_any_element()
    })
}

/// [`browser_button`] beside the button that shows the header, while the header is hidden and `session`'s agent operates
/// the browser unseen: there is no other way to it.
pub(in crate::ui) fn hidden_browser_button(
    header_open: bool,
    panel: &SidePanel,
    session: Option<&SessionInfo>,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    session
        .filter(|session| !header_open && *panel != SidePanel::Browser && browser_operated(session))
        .and_then(|session| browser_button(panel, session, cx))
}

fn browser_operated(session: &SessionInfo) -> bool {
    (session.browser.as_ref()).is_some_and(|browser| browser.agent == Some(AgentState::Acting))
}

/// How wide the panel open is at the most: a page has more to show than the rest, and has what the conversation leaves.
pub(in crate::ui) fn panel_max_width(root: &Root) -> f32 {
    if root.browser_shown() || root.html_shown() {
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
pub(in crate::ui) fn panel_is_full(root: &Root) -> bool {
    root.browser_shown() && root.browser.is_full() || root.html_shown() && root.html.is_full()
}

/// Whether the panel lies over the conversation, and over what the conversation has over itself.
pub(in crate::ui) fn panel_over_conversation(root: &Root) -> bool {
    (root.browser_shown() || root.html_shown()) && root.dock_layout(root.room()).is_some_and(|dock| dock.overlay)
}

/// Whether the panel alone in a narrow window has a bar of its own in place of the top bar.
pub(in crate::ui) fn panel_has_bar(root: &Root) -> bool {
    (root.browser_shown() || root.html_shown()) && root.panel_alone()
}

/// The field of the browser's address, while it is written.
pub(in crate::ui) fn panel_field(root: &Root) -> Option<&Entity<TextInput>> {
    root.browser_field()
}

pub(in crate::ui) fn panel_keeps_focus(root: &Root, window: &Window, cx: &App) -> bool {
    root.browser_keeps_focus(window, cx) || root.html_keeps_focus(window, cx)
}

/// Whether the keys go to the browser's page, or to one in a reply.
pub(in crate::ui) fn page_focused(root: &Root, window: &Window) -> bool {
    root.page_focused(window) || root.html_page_focused(window)
}

/// Esc in the browser's bars, before it closes the panel; whether it did anything.
pub(in crate::ui) fn panel_escape(root: &mut Root, window: &mut Window, cx: &mut Context<Root>) -> bool {
    root.browser_escape(window, cx)
}

/// How much wider the panel is than it was given: the stack of the comments is beside the page.
pub(in crate::ui) fn panel_extra(root: &Root) -> f32 {
    if root.browser_shown() {
        root.browser.beside_page()
    } else {
        0.
    }
}

/// Whether a comment on a page is written and not sent, in whichever session: they are in memory alone.
#[cfg(not(target_family = "wasm"))]
pub(in crate::ui) fn comments_written(root: &Root, cx: &App) -> bool {
    root.comments_written(cx)
}

/// Whether the message `request`, sent to the session `key`, was taken (`sent`) is known now; whether it was of
/// comments on a page, which are in their stack until then.
pub(in crate::ui) fn input_answered(
    root: &mut Root,
    key: &(String, String),
    request: &str,
    sent: bool,
    cx: &mut Context<Root>,
) -> bool {
    let of_page = root.comments_answered(key, request, sent);
    if of_page {
        root.comments_changed(cx);
    }
    of_page
}

/// The message `request`, whose result was lost, is told of no more: the conversation shows it (`sent`), or one sent
/// after it.
pub(in crate::ui) fn input_settled(root: &mut Root, key: &(String, String), request: &str, sent: bool) {
    root.comments_settled(key, request, sent);
}

/// The result of the message `request` was lost with the connection.
pub(in crate::ui) fn input_lost(root: &mut Root, key: &(String, String), request: &str) {
    root.comments_lost(key, request);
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

/// Whether the replies of the open session have the cards of their HTML (html-in-reply, 4rtofl/Gasho.Epic#1787).
pub(in crate::ui) fn html_in_replies(live: &Live) -> bool {
    reply_html::shown_in(live)
}

/// The paragraph `spans` of a reply, `key` in it, with its tickets as the cards of `md.html` (html-in-reply); none where
/// it has none.
pub(in crate::ui) fn html_in(key: &str, spans: &[Inline], md: &Md, path: &Path) -> Option<Vec<Shown>> {
    if md.html.is_empty() {
        return None;
    }
    let mut cards = Vec::new();
    let parts = html::parts(spans, |ticket| {
        let (entry, html) = md.html.iter().find(|(_, html)| html.ticket == ticket)?;
        let card = reply_html::in_reply(&format!("{key}-html-{ticket}"), *entry, html, md, path)?;
        cards.push(Some(card));
        Some(cards.len() - 1)
    })?;
    let shown = parts.into_iter().filter_map(|part| match part {
        html::Part::Text(spans) => Some(Shown::Text(spans)),
        html::Part::Card(at) => cards[at].take().map(Shown::Card),
    });
    Some(shown.collect())
}

/// What the agent's `call` that goes on, its name and its input, makes, where that is HTML for its reply.
pub(in crate::ui) fn html_made(
    key: &str,
    call: (&str, &str),
    offered: bool,
    layer: Option<&Slots>,
) -> Option<AnyElement> {
    let made = offered && html::is_show_tool(call.0);
    made.then(|| reply_html::making(key, html::shown_path(call.1).as_deref(), layer))
}

/// Counts the changes the cards of `detail`'s HTML are drawn again for.
pub(in crate::ui) fn html_looks(detail: &Detail) -> u64 {
    detail.html.borrow().looks()
}

/// The conversation is drawn anew.
pub(in crate::ui) fn forget_html_drawn(detail: &Detail) {
    detail.html.borrow_mut().forget_drawn();
}

/// What is drawn over the conversation from what it laid out: the pages of the HTML in the replies.
pub(in crate::ui) fn over_conversation(parts: &Parts) -> Option<AnyElement> {
    Some(reply_html::layer(&parts.html_pages))
}
