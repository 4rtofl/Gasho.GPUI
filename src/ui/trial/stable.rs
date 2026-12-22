// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Gasho's side of [`super`]: none of the trial features.

use egpui::SidebarLook;
use gasho_gpui::state::{MachineInfo, SessionInfo};
use gasho_gpui::usage::LimitRow;
use gpui::{AnyElement, App, Context, Div, Entity, FocusHandle, InteractiveElement, Window};

use super::super::plus_menu::PlusItem;
use super::super::settings::Settings;
use super::super::{Detail, Live, Root, SidebarState};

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

/// A weekly limit's bar in the usage details is its share alone (no week-pace)…
pub(in crate::ui) fn limit_meter(_: &LimitRow, _now: f64, meter: Div) -> Div {
    meter
}

/// …and only when it starts again is under it.
pub(in crate::ui) fn limit_reset(_: &LimitRow, _now: f64, reset: Div) -> Div {
    reset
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
