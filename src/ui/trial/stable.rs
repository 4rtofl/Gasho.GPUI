// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Gasho's side of [`super`]: none of the trial features.

use gasho_gpui::state::{MachineInfo, SessionInfo};
use gpui::{AnyElement, Context, Entity, InteractiveElement, Window};

use super::super::plus_menu::PlusItem;
use super::super::{Detail, Live, Root};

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
