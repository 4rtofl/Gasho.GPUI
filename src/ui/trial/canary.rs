// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Gasho Canary's side of [`super`]: the trial features the screens have, each in a module of its own.

use std::collections::BTreeMap;

use gasho_gpui::config::Config;
use gasho_gpui::plugin::{self, PluginEntry, PluginInfo, Tone};
use gasho_gpui::state::{MachineInfo, SessionInfo};
use gasho_gpui::usage::LimitRow;
use gpui::{AnyElement, Context, Div, Entity, InteractiveElement, IntoElement, Window};

use super::super::plus_menu::PlusItem;
use super::super::settings::{Page, themes};
use super::super::{Detail, Live, Root, dialogs, question_bubble, scheduled, week_pace};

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
