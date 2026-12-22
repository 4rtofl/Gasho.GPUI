// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Gasho Canary's side of [`super`]: the trial features the screens have, each in a module of its own.

use egpui::SidebarLook;
use gasho_gpui::state::{MachineInfo, SessionInfo};
use gasho_gpui::usage::LimitRow;
use gpui::{AnyElement, App, Context, Div, Entity, FocusHandle, InteractiveElement, IntoElement, Window};

use super::super::plus_menu::PlusItem;
use super::super::settings::{Settings, item_look};
use super::super::sidebar::tiles;
use super::super::{Detail, Live, Root, SidebarState, dialogs, question_bubble, scheduled, week_pace};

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

/// The bar `meter` of the limit `row` in the usage details, with a line over it where a weekly limit's week is now
/// (week-pace, 4rtofl/Gasho.Epic#1223)…
pub(in crate::ui) fn limit_meter(row: &LimitRow, now: f64, meter: Div) -> Div {
    week_pace::over_meter(row, now, meter)
}

/// …and 「現在：7日中3日目」 at the right of `reset`, when it starts again.
pub(in crate::ui) fn limit_reset(row: &LimitRow, now: f64, reset: Div) -> Div {
    week_pace::beside_reset(row, now, reset)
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
