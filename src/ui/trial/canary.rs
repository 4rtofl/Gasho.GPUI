// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Gasho Canary's side of [`super`]: the trial features the screens have, each in a module of its own.

use gasho_gpui::state::{HubToClient, MachineInfo, SessionInfo};
use gpui::{AnyElement, Context, Entity, InteractiveElement, IntoElement, Pixels, Point, Window};

use super::super::plus_menu::PlusItem;
use super::super::{Detail, Live, Root, dialogs, plugin_view, question_bubble, scheduled};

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

/// The views of plugins of plugin API 2 (wasm-plugins, 4rtofl/Gasho.Epic#1177), and the app parts that draw them
/// (`ui/plugin_view.rs`).
pub(in crate::ui) use plugin_view::Views as PluginViews;

/// The plugins or the working servers changed: the app parts follow.
pub(in crate::ui) fn plugin_views_changed(root: &mut Root, cx: &mut Context<Root>) {
    root.plugin_views_changed(cx);
}

/// What gasho-hub said that is the plugins' views' (their trees, their handlers' answers, and the answers to their app
/// parts' calls): whether it was.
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
