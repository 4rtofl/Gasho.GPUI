// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The sessions an orchestrator hands work to, on its screen (4rtofl/Gasho.Epic#1941): their rows in its conversation
//! ([`list`]), those a turn used under its reply ([`used`]), and the conversation of one in the panel beside it
//! ([`panel`]).
//!
//! The panel's conversation is a [`Detail`] of its own ([`Subtasks::beside`]), drawn by what draws the open session's.
//! What is pressed in it acts through [`Root`], whose methods are of the open session: a handler made while the panel's
//! is drawn keeps which conversation that was ([`Conversation`]), and has it in the open one's place while it acts.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::mem;
use std::time::Duration;

use gasho_gpui::i18n;
use gasho_gpui::state::{ClientToHub, HubToClient, MachineInfo, result_lost};
use gasho_gpui::store::conversation::{self, Page};
use gasho_gpui::trial::orchestration::subtasks::{self, Stops, Tabs};
use gasho_gpui::usage::now_ms;
use gpui::{App, Context, ScrollHandle, Task, Window};
use web_time::Instant;

use super::super::{Answer, Detail, Live, MediaState, Root, SidePanel};

mod list;
mod panel;
mod used;

pub(in crate::ui) use super::super::session_tabs::subtask_tab::SubtaskTabs;
pub(in crate::ui) use list::{
    Delegated, delegated, lists_delegated, render_subtasks_over_box, state as subtask_state, subtask_list,
    subtasks_at_work, subtasks_over_box, with_delegated,
};
pub(in crate::ui) use panel::{subtask_heading, subtask_panel};
pub(in crate::ui) use used::used_subtasks;

/// What the screen keeps of the subtasks of the open session.
#[derive(Default)]
pub(in crate::ui) struct Subtasks {
    stops: Stops,
    /// The conversation of the one open in the panel ([`SidePanel::Subtask`]).
    beside: Option<Detail>,
    /// What decided which of its images were read last.
    media: MediaState,
    over_box_scroll: ScrollHandle,
    over_box_tick: Tick,
    panel_tick: Tick,
}

/// Draws the screen again once a time it shows reads otherwise.
#[derive(Default)]
struct Tick(RefCell<Option<Task<()>>>);

impl Tick {
    /// Waits for `at` (in ms since the epoch), in place of what it waited for: for nothing where it is infinite.
    fn at(&self, at: f64, cx: &Context<Root>) {
        let wait = at
            .is_finite()
            .then(|| Duration::from_millis((at - now_ms()).max(0.) as u64));
        *self.0.borrow_mut() = wait.map(|wait| {
            cx.spawn(async move |root, cx| {
                cx.background_executor().timer(wait).await;
                root.update(cx, |_, cx| cx.notify()).ok();
            })
        });
    }
}

thread_local! {
    /// The conversation in the panel ([`Detail::id`]) while it is drawn or acted on.
    static NOW: Cell<Option<u64>> = const { Cell::new(None) };
}

/// Which conversation on the screen something is of: the open session's, or the one in the panel beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::ui) struct Conversation(Option<u64>);

impl Conversation {
    /// The one drawn or acted on now.
    pub(in crate::ui) fn now() -> Self {
        Self(NOW.get())
    }

    fn of(detail: &Detail) -> Self {
        Self(Some(detail.id))
    }

    /// The one that `is` what is looked for, of an event of gasho-hub's: none is drawn or acted on meanwhile.
    pub(in crate::ui) fn find(root: &Root, is: impl Fn(&Detail) -> bool) -> Option<Self> {
        if root.detail_ref().is_some_and(&is) {
            return Some(Self(None));
        }
        root.details().find(|detail| is(detail)).map(Self::of)
    }

    pub(in crate::ui) fn in_panel(self) -> bool {
        self.0.is_some()
    }

    /// Runs `f`, in which this is the conversation of [`Conversation::now`].
    fn marked<R>(self, f: impl FnOnce() -> R) -> R {
        let before = NOW.replace(self.0);
        let result = f();
        NOW.set(before);
        result
    }

    /// Runs `f` with this conversation as the open one; not at all once it is gone from the panel. `f` leaves the
    /// screen where it is.
    pub(in crate::ui) fn on<R>(self, root: &mut Root, f: impl FnOnce(&mut Root) -> R) -> Option<R> {
        if self == Self::now() {
            return Some(f(root));
        }
        let beside = &root.live_mut()?.subtasks.beside;
        if beside.as_ref().map(|detail| detail.id) != self.0 {
            return None;
        }
        swap(root);
        let result = self.marked(|| f(root));
        swap(root);
        Some(result)
    }

    /// Its conversation, unless it is gone.
    pub(in crate::ui) fn detail(self, root: &Root) -> Option<&Detail> {
        root.details().find(|detail| self.0.is_none_or(|id| detail.id == id))
    }
}

/// Puts the conversation in the panel in the place of the open one, or back.
fn swap(root: &mut Root) {
    if let Some(live) = root.live_mut() {
        mem::swap(&mut live.detail, &mut live.subtasks.beside);
    }
}

/// `f` as `cx.listener` has it, on the conversation it is made for.
pub(in crate::ui) fn heard<E: ?Sized>(
    cx: &Context<Root>,
    f: impl Fn(&mut Root, &E, &mut Window, &mut Context<Root>) + 'static,
) -> impl Fn(&E, &mut Window, &mut App) + 'static {
    let at = Conversation::now();
    cx.listener(move |root, event: &E, window, cx| {
        at.on(root, |root| f(root, event, window, cx));
    })
}

/// The conversation in the panel.
pub(in crate::ui) fn beside(subtasks: &Subtasks) -> Option<&Detail> {
    subtasks.beside.as_ref()
}

/// The session whose conversation is in the panel, by its working server and id.
pub(in crate::ui) fn subtask_talk(subtasks: &Subtasks) -> Option<(String, String)> {
    let transcript = subtasks.beside.as_ref()?.transcript();
    Some((transcript.machine.clone(), transcript.session_id.clone()))
}

/// The subtasks on `machine` beside the tabs of their orchestrators, by the orchestrators' ids.
pub(in crate::ui) fn subtask_tabs<'a>(live: &'a Live, machine: &'a MachineInfo) -> HashMap<&'a str, Tabs<'a>> {
    let open = live.open_session().map(|(_, session)| session.session_id.as_str());
    subtasks::tabs(machine, &live.subtasks.stops, open)
}

/// The connection was lost: the answers waited for do not come.
pub(in crate::ui) fn subtasks_lost(live: &mut Live) {
    let subtasks = &mut live.subtasks;
    subtasks.stops.lost(&result_lost());
    // The images are read again as it is back.
    subtasks.media = MediaState::default();
    live.on_subtask(Live::detail_connection_lost);
}

/// A new connection: the conversation in the panel may have grown meanwhile ([`Live::snapshot_for_detail`]).
pub(in crate::ui) fn reload_subtask(live: &mut Live) {
    live.on_subtask(Live::load_again);
}

/// Takes what gasho-hub said of the conversation in the panel, or of a stop of a subtask: whether it was of those.
pub(in crate::ui) fn subtask_message(root: &mut Root, message: &HubToClient, cx: &mut Context<Root>) -> bool {
    let Some(live) = root.live_mut() else {
        return false;
    };
    if let HubToClient::CommandResult { request_id, result, .. } = message {
        let error = (!result.ok).then(|| match &result.error {
            Some(error) => error.clone(),
            None => i18n::text("conversation-subtask-not-stopped").into_owned(),
        });
        if live.subtasks.stops.answered(request_id, error) {
            cx.notify();
            return true;
        }
    }
    let Some(detail) = &live.subtasks.beside else {
        return false;
    };
    let its_own = match message {
        HubToClient::TranscriptPage {
            machine, session_id, ..
        }
        | HubToClient::TranscriptAppend {
            machine, session_id, ..
        } => detail.transcript().is_for(machine, session_id),
        HubToClient::CommandResult { request_id, .. } => {
            let answers = |a: &Answer| matches!(a, Answer::Sending { request_id: sent, .. } if sent == request_id);
            detail.answers.values().any(answers) || detail.stopping.as_ref().is_some_and(|(sent, _)| sent == request_id)
        }
        _ => false,
    };
    if !its_own {
        return false;
    }
    let at = Conversation::of(detail);
    at.on(root, |root| root.take_of_subtask(message, cx));
    cx.notify();
    true
}

/// The screen changed: the conversation in the panel is that of the subtask the panel is of, and it and the stops follow
/// what the working servers list.
pub(in crate::ui) fn follow_subtasks(root: &mut Root, cx: &mut Context<Root>) {
    let wanted = match (&root.panel, root.panel_session()) {
        (SidePanel::Subtask { session_id }, Some((machine, _))) => Some((machine.to_owned(), session_id.clone())),
        _ => None,
    };
    let Some(live) = root.live_mut() else {
        return;
    };
    live.subtasks.stops.follow(&live.machines.list);
    let is_another = subtask_talk(&live.subtasks) != wanted;
    if is_another {
        if live.put_subtask_away() {
            Root::forget_hidden_later(cx);
        }
        match &wanted {
            Some((machine, session)) => live.show_subtask(machine, session),
            None => live.sync_watch(),
        }
    }
    let Some(at) = live.subtasks.beside.as_ref().map(Conversation::of) else {
        return;
    };
    at.on(root, |root| root.follow_subtask(cx));
    if is_another {
        root.mark_open_session_read(cx);
    }
}

impl Live {
    /// Runs `f` with the conversation in the panel as the open one.
    fn on_subtask<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        mem::swap(&mut self.detail, &mut self.subtasks.beside);
        let result = f(self);
        mem::swap(&mut self.detail, &mut self.subtasks.beside);
        result
    }

    /// Opens the conversation of `session` in the panel, as it was read last if it was a moment ago.
    fn show_subtask(&mut self, machine: &str, session: &str) {
        let listed = self.machines.session(machine, session).is_some();
        let mut opened = Detail::new(machine, session, !listed);
        if let Some(kept) = self.hidden.show(machine, session, Instant::now()) {
            opened.conversation = conversation::Conversation::new(kept);
        }
        self.subtasks.beside = Some(opened);
        self.sync_watch();
        if listed {
            self.on_subtask(|live| live.load(Page::Latest));
        }
    }

    /// Keeps the conversation in the panel for a minute, as the open one is kept: whether there was one.
    fn put_subtask_away(&mut self) -> bool {
        let Some(detail) = self.subtasks.beside.take() else {
            return false;
        };
        self.hidden.hide(detail.conversation.into_transcript(), Instant::now());
        true
    }
}

impl Root {
    /// Takes `message` on the conversation in the panel, which is the open one meanwhile.
    fn take_of_subtask(&mut self, message: &HubToClient, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else {
            return;
        };
        let resent = live.resent_files(message);
        live.message_for_open_detail(message.clone());
        if let Some(detail) = &mut live.detail {
            for path in resent {
                detail.media.forget(&path);
                super::forget_cover(detail, &path);
            }
        }
        match message {
            HubToClient::CommandResult { request_id, result, .. } => {
                if result.ok {
                    Self::forget_answered(request_id.clone(), cx);
                }
            }
            _ => self.fetch_media(cx),
        }
    }

    /// The conversation in the panel, which is the open one meanwhile, follows its session.
    fn follow_subtask(&mut self, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else {
            return;
        };
        live.follow_open_session();
        let media = MediaState::of(live);
        let back = media.online && !live.subtasks.media.online;
        let gone = !media.online && live.subtasks.media.online;
        let changed = media != live.subtasks.media;
        live.subtasks.media = media;
        if gone && let Some(detail) = &live.detail {
            detail.images_go();
        }
        self.sync_forms(cx);
        if back {
            self.read_failed_media_again(cx);
        } else if changed {
            self.fetch_media(cx);
        }
    }

    /// Opens the conversation of the subtask `session` in the panel beside its orchestrator's.
    fn open_subtask(&mut self, session: &str, cx: &mut Context<Self>) {
        if let Some(machine) = self.panel_session().map(|(machine, _)| machine.to_owned()) {
            self.see_failure(&machine, session, cx);
        }
        let session_id = session.to_owned();
        self.open_panel(SidePanel::Subtask { session_id }, cx);
    }

    /// Opens the conversation of the subtask `session` in the panel beside that of `orchestrator`, which is opened first
    /// where another is: one move, which back takes back at once.
    pub(in crate::ui) fn open_beside_orchestrator(
        &mut self,
        machine: &str,
        orchestrator: &str,
        session: &str,
        cx: &mut Context<Self>,
    ) {
        let from = self.place();
        self.replacing(cx, |this, cx| {
            if this.panel_session() != Some((machine, orchestrator)) {
                this.open_session(machine, orchestrator, cx);
            }
            this.open_subtask(session, cx);
        });
        self.passed(from);
    }

    /// Opens the session of the subtask in the panel over the whole window, its conversation as it is read already.
    fn open_subtask_in_full(&mut self, machine: &str, session: &str, cx: &mut Context<Self>) {
        if let Some(live) = self.live_mut() {
            live.put_subtask_away();
        }
        self.open_session(machine, session, cx);
    }

    /// Stops what the subtask `session` does (`session.interrupt`), once until it is answered. Its conversation stays.
    fn stop_subtask(&mut self, session: &str, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else {
            return;
        };
        let Some((machine, _)) = live.open_session().filter(|(machine, _)| machine.connected) else {
            return;
        };
        if !live.subtasks.stops.can_send(&machine.id, session) {
            return;
        }
        let machine = machine.id.clone();
        let sent = self.send_command(|request_id| ClientToHub::SessionInterrupt {
            request_id,
            machine: machine.clone(),
            session_id: session.to_owned(),
        });
        if let Some(live) = self.live_mut()
            && let Some((_, session)) = live.machines.session(&machine, session)
        {
            let sent = sent.map_err(|error| error.to_string());
            live.subtasks.stops.sent(&machine, session, sent);
        }
        cx.notify();
    }
}
