// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Gasho's side of [`super`]: none of the trial features.

use gasho_gpui::state::{MachineInfo, SessionInfo};
use gasho_gpui::usage::LimitRow;
use gpui::{AnyElement, Context, Div, Entity, InteractiveElement, Pixels, Size, Window};

use super::super::plus_menu::PlusItem;
use super::super::{Detail, Live, Root};
use super::OpenFile;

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

/// Only an image opens over the whole window (no file-viewer): the chip of another file does what it did…
pub(in crate::ui) fn opens_file(_path: &str, _name: &str) -> Option<OpenFile> {
    None
}

pub(in crate::ui) fn viewing_file(_: &Detail) -> bool {
    false
}

pub(in crate::ui) fn close_file(_: &mut Detail) {}

pub(in crate::ui) fn file_viewer(
    _: &Root,
    _online: bool,
    _window: Size<Pixels>,
    _: &Context<Root>,
) -> Option<AnyElement> {
    None
}

/// …and the file panel says why it does not show one, and no more.
pub(in crate::ui) fn panel_file_asked(_: &mut Root, _path: &str) {}

pub(in crate::ui) fn panel_file_read(_: &mut Root, _path: &str, _shown: bool, _: &mut Context<Root>) {}

pub(in crate::ui) fn panel_file_button(_: &Detail, _path: &str, _: &Context<Root>) -> Option<AnyElement> {
    None
}
