// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Gasho Canary's side of [`super`]: the trial features the screens have, each in a module of its own.

use gasho_gpui::state::{MachineInfo, SessionInfo};
use gasho_gpui::usage::LimitRow;
use gpui::{AnyElement, Context, Div, Entity, InteractiveElement, IntoElement, Pixels, Size, Window};

use super::super::plus_menu::PlusItem;
use super::super::{Detail, Live, Root, dialogs, file_viewer as viewer, question_bubble, scheduled, week_pace};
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

pub(in crate::ui) fn close_file(detail: &mut Detail) {
    viewer::close(detail);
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
