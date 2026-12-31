// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! No subtasks beside their orchestrator, in Gasho: the sessions it handed work to are sessions as any other.

use std::hash::Hasher;

use gasho_gpui::state::{HubToClient, MachineInfo, SessionInfo};
use gpui::{AnyElement, App, Context, Div, Empty, IntoElement, Stateful, Window, prelude::*};

use super::super::anim::{Hovered, Slots};
use super::super::dock_panel::Heading;
use super::super::reply_card::{CardsOf, Drawn, Turn};
use super::super::session_tabs::{Press, TabSort};
use super::super::{Detail, Live, Root, session_tabs};

/// Nothing is kept of them.
#[derive(Default)]
pub(in crate::ui) struct Subtasks {
    _none: (),
}

/// The one conversation on the screen: the open session's.
#[derive(Clone, Copy)]
pub(in crate::ui) struct Conversation;

impl Conversation {
    pub(in crate::ui) fn now() -> Self {
        Self
    }

    /// The one that `is` what is looked for.
    pub(in crate::ui) fn find(root: &Root, is: impl Fn(&Detail) -> bool) -> Option<Self> {
        root.detail_ref().is_some_and(is).then_some(Self)
    }

    pub(in crate::ui) fn in_panel(self) -> bool {
        false
    }

    pub(in crate::ui) fn on<R>(self, root: &mut Root, f: impl FnOnce(&mut Root) -> R) -> Option<R> {
        Some(f(root))
    }

    pub(in crate::ui) fn detail(self, root: &Root) -> Option<&Detail> {
        root.detail_ref()
    }
}

/// `cx.listener`: what is pressed is of the open session.
pub(in crate::ui) fn heard<E: ?Sized>(
    cx: &Context<Root>,
    f: impl Fn(&mut Root, &E, &mut Window, &mut Context<Root>) + 'static,
) -> impl Fn(&E, &mut Window, &mut App) + 'static {
    cx.listener(f)
}

/// No conversation is in the panel.
pub(in crate::ui) fn beside(_: &Subtasks) -> Option<&Detail> {
    None
}

pub(in crate::ui) fn subtask_talk(_: &Subtasks) -> Option<(String, String)> {
    None
}

pub(in crate::ui) fn subtasks_lost(_: &mut Live) {}

pub(in crate::ui) fn reload_subtask(_: &mut Live) {}

/// What gasho-hub says goes on its way.
pub(in crate::ui) fn subtask_message(_: &mut Root, _: &HubToClient, _: &mut Context<Root>) -> bool {
    false
}

pub(in crate::ui) fn follow_subtasks(_: &mut Root, _: &mut Context<Root>) {}

/// A subtask's panel, which nothing opens here.
pub(in crate::ui) fn subtask_heading(_: &Live, _: &MachineInfo, session: &SessionInfo, _: &Context<Root>) -> Heading {
    Heading {
        title: session.session_id.clone().into(),
        subtitle: None,
        actions: Vec::new(),
        own: None,
    }
}

pub(in crate::ui) fn subtask_panel(
    _: &Root,
    _: &Live,
    _: (&MachineInfo, &SessionInfo),
    _alone: bool,
    _: &Slots,
    _: &Context<Root>,
) -> AnyElement {
    Empty.into_any_element()
}

/// No tab has any of them beside it: each session has its own.
pub(in crate::ui) struct SubtaskTabs;

impl SubtaskTabs {
    pub(in crate::ui) fn of(_: &Live, _: &MachineInfo) -> Self {
        Self
    }

    pub(in crate::ui) fn hash_after(&self, _orchestrator: &str, _: &mut impl Hasher) {}

    /// Each tab is an item of its row by itself, `is_lifted` while it is dragged.
    pub(in crate::ui) fn after(
        &self,
        _orchestrator: &str,
        tab: Hovered<Stateful<Div>>,
        is_lifted: bool,
        _: &TabSort,
        _draw: impl Fn(&SessionInfo, Press) -> Hovered<Stateful<Div>>,
        _: &Context<Root>,
    ) -> AnyElement {
        tab.when(is_lifted, session_tabs::lifted).into_any_element()
    }
}

/// The conversation tells nothing of them, nor does the message box.
#[derive(Clone, Debug, Default, PartialEq)]
pub(in crate::ui) struct Delegated {
    _none: (),
}

pub(in crate::ui) fn delegated(_: &Live) -> Delegated {
    Delegated::default()
}

pub(in crate::ui) fn subtasks_at_work(_: &Live) -> usize {
    0
}

pub(in crate::ui) fn subtask_list(_key: &str, _: &Drawn<'_>, _: &Context<Root>) -> Option<AnyElement> {
    None
}

pub(in crate::ui) fn subtasks_over_box(_: &Live, _offers: bool) -> bool {
    false
}

pub(in crate::ui) fn render_subtasks_over_box(
    _: &Live,
    _offers: bool,
    _: &Slots,
    _: &Context<Root>,
) -> Option<AnyElement> {
    None
}

pub(in crate::ui) fn with_delegated(
    _: &Turn<'_>,
    body: Vec<AnyElement>,
    _: &Drawn<'_>,
    _: &Context<Root>,
) -> Vec<AnyElement> {
    body
}

/// …and it lists none.
pub(in crate::ui) fn lists_delegated(_: &Turn<'_>, _: &CardsOf) -> bool {
    false
}

/// No reply lists them under it.
pub(in crate::ui) fn used_subtasks(_: &Turn<'_>, _: &Drawn<'_>, _: &Context<Root>) -> Option<AnyElement> {
    None
}
