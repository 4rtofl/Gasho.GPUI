// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Gasho's side of [`super`]: none of the trial features.

use gasho_gpui::state::{HubToClient, MachineInfo, SessionInfo};
use gpui::{AnyElement, Context, Entity, InteractiveElement, Pixels, Point, Window};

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

/// No plugin's view of plugin API 2 is drawn, and no app part runs (no wasm-plugins): nothing is kept for them.
#[derive(Default)]
pub(in crate::ui) struct PluginViews;

impl PluginViews {
    /// No app part waits for an answer of gasho-hub's.
    pub(in crate::ui) fn answer(&self, _: &HubToClient) -> bool {
        false
    }

    pub(in crate::ui) fn connection_lost(&self) {}
}

/// The plugins or the working servers changed: no app part follows them.
pub(in crate::ui) fn plugin_views_changed(_: &mut Root, _: &mut Context<Root>) {}

/// What gasho-hub says of plugins' views is none of this app's, which asks for none: it goes on its way.
pub(in crate::ui) fn plugin_view_message(_: &mut Root, _: &HubToClient, _: &mut Context<Root>) -> bool {
    false
}

/// The conversation's text picked offers no plugin's view.
pub(in crate::ui) fn text_picked(_: &mut Root, _: Point<Pixels>, _: &mut Context<Root>) {}

pub(in crate::ui) fn close_plugin_views(_: &mut Root, _: &mut Context<Root>) {}

/// Nothing over the conversation.
pub(in crate::ui) fn plugin_bubble(_: &Live, _: &Window, _: &mut Context<Root>) -> Option<AnyElement> {
    None
}
