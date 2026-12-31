// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The tab of a subtask open over the whole window, in Gasho Canary (4rtofl/Gasho.Epic#2072): right after its
//! orchestrator's ([`tab_before`]), and so dragged along with it, never by itself, nor kept in the order of the tabs.

use gasho_gpui::state::{MachineInfo, SessionInfo};
use gpui::{AnyElement, App, Div, Stateful, div, prelude::*};

use super::super::anim::Hovered;
use super::super::{Root, Route, Screen};
use super::{TabSort, lifted, tab_before, tab_lists};

/// `tab`, and right after it the tab `subtask` of the subtask whose orchestrator's it is: one item of the row, `is_lifted`
/// while it is dragged.
pub(in crate::ui) fn with_subtask_tab(
    tab: Hovered<Stateful<Div>>,
    subtask: Option<Hovered<Stateful<Div>>>,
    is_lifted: bool,
) -> AnyElement {
    let Some(subtask) = subtask else {
        return tab.when(is_lifted, lifted).into_any_element();
    };
    div()
        .relative()
        .flex_none()
        .flex()
        .items_center()
        .gap_1()
        .child(tab)
        .child(subtask)
        .when(is_lifted, lifted)
        .into_any_element()
}

/// The tabs that show while `session` is open, by session id, from left to right.
pub(super) fn shown(machine: &MachineInfo, session: &SessionInfo, sort: &TabSort) -> Vec<String> {
    let (_, _, lists) = tab_lists(machine, session, sort);
    let mut tabs = lists.flat();
    if let Some(before) = tab_before(machine, session)
        && let Some(at) = tabs.iter().position(|id| *id == before.session_id)
    {
        tabs.insert(at + 1, session.session_id.clone());
    }
    tabs
}

/// Where the page of a session goes once it is removed: to its orchestrator's from a subtask whose tab is after that
/// one's, else to the tab after it as they show, else to the one before it. None when it is alone.
pub(in crate::ui) fn route_after_removal(root: &Root, machine: &str, session_id: &str, cx: &App) -> Option<Route> {
    let Screen::Connected(live) = &root.screen else {
        return None;
    };
    let (machine, session) = live.machines.session(machine, session_id)?;
    let next = if let Some(orchestrator) = tab_before(machine, session) {
        orchestrator.session_id.clone()
    } else {
        let tabs = shown(machine, session, root.tabs(cx));
        let at = tabs.iter().position(|id| id == session_id)?;
        tabs.get(at + 1).or_else(|| tabs.get(at.checked_sub(1)?))?.clone()
    };
    Some(Route::Session {
        machine: machine.id.clone(),
        session_id: next,
    })
}
