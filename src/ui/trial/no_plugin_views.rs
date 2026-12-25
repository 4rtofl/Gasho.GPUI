// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! No wasm-plugins, in Gasho.

use gasho_gpui::state::HubToClient;
use gpui::{App, Context, Empty, Entity, FocusHandle, InteractiveElement, KeyDownEvent, Pixels, Point, Window};

use super::super::input::TextInput;
use super::super::{Root, terminal};

/// No plugin's view of plugin API 2 is drawn, and no app part runs (no wasm-plugins): nothing is kept for them.
#[derive(Default)]
pub(in crate::ui) struct PluginViews {
    _none: (),
}

impl PluginViews {
    /// No app part waits for an answer of gasho-hub's.
    pub(in crate::ui) fn answer(&self, _: &HubToClient) -> bool {
        false
    }

    /// Nothing is written in a view.
    #[cfg(not(target_family = "wasm"))]
    pub(in crate::ui) fn written(&self, _: &App) -> bool {
        false
    }
}

/// The plugins or the working servers changed: no view nor app part follows them.
pub(in crate::ui) fn plugin_views_changed(_: &mut Root, _: &mut Context<Root>) {}

/// No view waits for an answer of gasho-hub's.
pub(in crate::ui) fn plugin_views_lost(_: &mut Root, _: &mut Context<Root>) {}

pub(in crate::ui) fn plugin_views_connected(_: &mut Root, _: &mut Context<Root>) {}

/// What gasho-hub says of plugins' views is none of this app's, which asks for none: it goes on its way.
pub(in crate::ui) fn plugin_view_message(_: &mut Root, _: &HubToClient, _: &mut Context<Root>) -> bool {
    false
}

/// No view shows a conversation: what gasho-hub says of one goes on its way.
pub(in crate::ui) fn plugin_talk_message(_: &mut Root, _: &HubToClient, _: &mut Context<Root>) -> bool {
    false
}

pub(in crate::ui) fn plugin_talks(_: &PluginViews) -> Vec<(String, String)> {
    Vec::new()
}

/// No view has a terminal.
pub(in crate::ui) fn plugin_terminals(_: &Root) -> impl Iterator<Item = (&Entity<terminal::Panel>, &FocusHandle)> {
    std::iter::empty()
}

/// The conversation's text picked offers no plugin's view.
pub(in crate::ui) fn text_picked(_: &mut Root, _: Point<Pixels>, _: &mut Context<Root>) {}

/// A press in the conversation is the conversation's.
pub(in crate::ui) fn press_beside_plugin_views(_: &mut Root, _: usize, _: &mut Context<Root>) -> bool {
    false
}

pub(in crate::ui) fn follow_plugin_views(_: &Root, _: &mut Context<Root>) {}

/// Nothing over [`Root`].
pub(in crate::ui) fn plugin_layer(_: &Root) -> Option<Empty> {
    None
}

/// No view, and no field nor focus of one.
pub(in crate::ui) fn plugin_view_fields(_: &Root) -> impl Iterator<Item = &Entity<TextInput>> {
    std::iter::empty()
}

pub(in crate::ui) fn plugin_picked_text(_: &Root, _: &App) -> Option<String> {
    None
}

pub(in crate::ui) fn plugin_views_focused(_: &Root, _: &Window, _: &App) -> bool {
    false
}

pub(in crate::ui) fn take_plugin_keys<E: InteractiveElement>(shell: E, _: &Entity<Root>, _: &Window) -> E {
    shell
}

pub(in crate::ui) fn plugin_keys_let_go(_: &Root, _: &mut Context<Root>) {}

pub(in crate::ui) fn plugin_dialog_open(_: &Root) -> bool {
    false
}

pub(in crate::ui) fn plugin_dialog_key(_: &Root, _: &KeyDownEvent, _: &mut Window, _: &mut Context<Root>) -> bool {
    false
}

pub(in crate::ui) fn tab_plugin_views(_: &Root, _: bool, _: &mut Window, _: &mut App) -> bool {
    false
}

pub(in crate::ui) fn tab_plugin_window(_: &Root, _: bool, _: &mut Window, _: &mut App) -> bool {
    false
}

pub(in crate::ui) fn escape_plugin_settings(_: &Root, _: &mut Context<Root>) -> bool {
    false
}

pub(in crate::ui) fn escape_plugin_views(_: &mut Root, _: &Window, _: &mut Context<Root>) -> bool {
    false
}

pub(in crate::ui) fn plugin_view_focus_lost(_: &Root, _: &mut Window, _: &mut Context<Root>) -> bool {
    false
}

pub(in crate::ui) fn reveal_in_plugin_views(_: &Root, _: &Window, _: &App) {}
