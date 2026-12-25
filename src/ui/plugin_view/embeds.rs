// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What a view holds of the app's own: terminals, a conversation with its message box, the sessions and worktrees its
//! rows open, and what is carried on its boards. The view keeps them by its tree's nodes ([`PluginView::hold`]) and says
//! what to do for them ([`Errand`]); [`Root`], which has the connection, does it, and tells them what gasho-hub says.

use std::collections::HashMap;
use std::rc::Rc;

use gasho_gpui::plugin_tree::{Dropped, NodeId, Part, SessionRef, Tree, ViewState};
use gasho_gpui::state::{ClientToHub, CommandResult, HubToClient, NOT_CONNECTED};
use gpui::{App, AppContext, Context, Entity, FocusHandle, Window};

use super::super::input::{InputEvent, TextInput};
use super::super::pickers::{self, Pick, Switches};
use super::super::plugin_tree_view::{
    By, Carried, Kept, Shell, Talk, Way, carried_on, may_not_send, page_of, talkable,
};
use super::super::{Link, Loading, MAX_INPUT, Picks, Root, Screen, over_limit, terminal};
use super::view::Said;
use super::{PluginView, Views};

/// What a view has [`Root`] do.
#[derive(Clone)]
pub(super) enum Errand {
    /// Asks gasho-hub for a page of its conversation.
    Read(ClientToHub),
    /// Sends the message of this number to the session, switched to what was picked for it with `switches`.
    Send {
        session: SessionRef,
        n: u64,
        text: String,
        switches: bool,
    },
    /// What the session is switched to with the next message picked.
    Switch(SessionRef, Pick),
    Interrupt(SessionRef),
    OpenSession(SessionRef),
    /// Opens the worktree of this key.
    OpenWorktree(String),
}

/// What was sent to a session from a view, and is not answered yet.
struct FromView {
    /// The view.
    instance: String,
    /// The number of the message; none for the session stopped.
    n: Option<u64>,
    session: SessionRef,
    /// What was picked as it was sent.
    picks: Picks,
}

/// What was sent to sessions from the views, and is not answered yet, by its request.
#[derive(Default)]
pub(super) struct Sends(HashMap<String, FromView>);

/// What a view holds that [`Root`] is told of: its terminals, and the session of its conversation.
#[derive(Default)]
pub(super) struct Held {
    shells: Vec<(Entity<terminal::Panel>, FocusHandle)>,
    talk: Option<(String, String)>,
}

/// The terminals that came to a view and went from it with its trees, whose keys are not looked after yet.
#[derive(Default)]
pub(super) struct Turnover {
    /// The nodes of those that came, which are not drawn yet.
    came: Vec<String>,
    /// Those that went, by their nodes. One that has the keys has them until they are given on: they do not go to the
    /// message box, whose text goes to the agent.
    went: Vec<(String, FocusHandle)>,
}

impl Turnover {
    /// Whether a terminal that went still has the keys.
    pub(super) fn focused(&self, window: &Window) -> bool {
        self.went.iter().any(|(_, focus)| focus.is_focused(window))
    }
}

/// The keys of its terminals.
impl PluginView {
    /// The keys of its terminals, by their nodes, and of those that went.
    pub(super) fn terminal_keys(&self) -> Vec<(String, FocusHandle)> {
        let shells = self.kept.shells.borrow();
        let now = shells.iter().map(|(key, shell)| (key.clone(), shell.focus.clone()));
        now.chain(self.turnover.went.iter().cloned()).collect()
    }

    /// It takes the place of a view whose terminals had `keys`, which closes: they went from it.
    pub(super) fn follows_terminals(&mut self, keys: Vec<(String, FocusHandle)>) {
        self.turnover.went.extend(keys);
    }

    /// It is being drawn: once it is, the terminals that came with its tree have the keys, if they are theirs.
    pub(super) fn follow_terminals(&self, window: &Window, cx: &mut Context<Self>) {
        if self.turnover.came.is_empty() && self.turnover.went.is_empty() {
            return;
        }
        let view = cx.weak_entity();
        window.defer(cx, move |window, cx| {
            let Some(view) = view.upgrade() else { return };
            let (to, came) = view.read(cx).terminal_to_type_in(window, cx);
            // What went has the keys until they are given on.
            let went = view.update(cx, |view, _| {
                std::mem::replace(&mut view.turnover, Turnover { came, went: vec![] })
            });
            if let Some(to) = to {
                window.focus(&to, cx);
            }
            drop(went);
        });
    }

    /// Where the keys go as its terminals came and went: to the one in the place of the one that had them, or to the
    /// first that came, if that one or the view itself had them; to the view while there is none. With the terminals
    /// that came and are not drawn yet.
    fn terminal_to_type_in(&self, window: &Window, cx: &App) -> (Option<FocusHandle>, Vec<String>) {
        let Turnover { came, went } = &self.turnover;
        let had = went
            .iter()
            .find(|(_, focus)| focus.is_focused(window))
            .map(|(key, _)| key);
        let shells = self.kept.shells.borrow();
        let (drawn, waiting): (Vec<_>, Vec<_>) = (came.iter())
            .filter_map(|key| Some((key, shells.get(key)?.focus.clone())))
            .partition(|(_, focus)| {
                [&self.focus, &self.dialog_focus]
                    .iter()
                    .any(|at| at.contains(focus, window))
            });
        let waiting = waiting.into_iter().map(|(key, _)| key.clone()).collect();
        if had.is_none() && !self.focus.is_focused(window) {
            return (None, waiting);
        }
        let mut there = drawn.iter().filter(|(key, _)| self.may_focus(key, cx));
        let to = (there.clone().find(|(key, _)| Some(*key) == had)).or_else(|| there.next());
        let to = to.map(|(_, focus)| focus.clone());
        (to.or_else(|| had.map(|_| self.focus.clone())), waiting)
    }
}

impl PluginView {
    /// Holds what `tree`, its new one, has of the app's own: what it had already goes on.
    pub(super) fn hold(&mut self, tree: &Tree, cx: &mut Context<Self>) {
        let mut before = self.kept.shells.take();
        let mut shells = HashMap::new();
        for (id, node) in tree.nodes.iter().enumerate() {
            let Part::Terminal { session, .. } = &node.part else {
                continue;
            };
            let key = tree.state_key(id).to_owned();
            let kept = before.remove(&key).and_then(|shell| {
                if shell.session == *session {
                    return Some(shell);
                }
                self.turnover.went.push((key.clone(), shell.focus));
                None
            });
            let shell = kept.unwrap_or_else(|| {
                self.turnover.came.push(key.clone());
                let focus = cx.focus_handle().tab_stop(true);
                let of = (session.machine.clone(), session.session_id.clone());
                let (root, plugin, keys) = (self.root.clone(), self.key.plugin.clone(), focus.clone());
                let panel = cx.new(|_| terminal::Panel::new(root, plugin, None, Some(of), keys));
                let node = key.clone();
                let said = cx.subscribe(&panel, move |view, _, _: &terminal::ShellEnded, cx| {
                    view.shell_ended(&node, cx);
                });
                Shell {
                    session: session.clone(),
                    panel,
                    focus,
                    _said: Rc::new(said),
                }
            });
            shells.insert(key, shell);
        }
        (self.turnover.went).extend(before.into_iter().map(|(key, shell)| (key, shell.focus)));
        self.kept.shells.replace(shells);
        let carried = self
            .kept
            .carried
            .take()
            .and_then(|carried| self.carried_in(tree, carried));
        self.kept.carried.replace(carried);
        self.hold_talk(tree, cx);
        self.embeds = tree.nodes.iter().any(|node| {
            matches!(
                node.part,
                Part::Terminal { .. }
                    | Part::Transcript(_)
                    | Part::MessageInput { .. }
                    | Part::SessionItem(_)
                    | Part::WorktreeItem(_)
            )
        });
    }

    fn hold_talk(&mut self, tree: &Tree, cx: &mut Context<Self>) {
        let wanted = tree.talk();
        let mut kept = self.kept.talk.take();
        let input = wanted.as_ref().and_then(|wanted| wanted.input);
        let goes_on = |talk: &Talk| wanted.as_ref().is_some_and(|wanted| wanted.session == talk.session);
        if let Some(talk) = &mut kept
            && (input.is_none() || !goes_on(&*talk))
            && let Some(input) = talk.input.take()
        {
            // What was being written to the session waits for the view to have its box again.
            let text = input.read(cx).text().to_owned();
            self.drafts.retain(|(of, _)| *of != talk.session);
            if !text.is_empty() {
                self.drafts.push((talk.session.clone(), text));
            }
        }
        let Some(wanted) = &wanted else { return };
        let mut talk = (kept.filter(goes_on)).unwrap_or_else(|| Talk::new(wanted.session.clone()));
        talk.reads = wanted.transcript.is_some();
        if let Some(Part::MessageInput { placeholder, .. }) = input.map(|id| &tree.nodes[id].part) {
            let placeholder = placeholder.clone().unwrap_or_else(|| "メッセージを入力…".into());
            match &talk.input {
                Some(input) => input.update(cx, |input, cx| input.set_placeholder(placeholder, cx)),
                None => {
                    let draft = (self.drafts.iter())
                        .find(|(of, _)| *of == talk.session)
                        .map_or("", |(_, text)| text.as_str());
                    let input = cx.new(|cx| TextInput::new(true, draft, placeholder, cx).prompt().pass_tab());
                    self.box_said = Some(cx.subscribe(&input, |view, _, event: &InputEvent, cx| match event {
                        InputEvent::Submit => view.send_message(cx),
                        _ => cx.notify(),
                    }));
                    talk.input = Some(input);
                }
            }
        }
        self.kept.talk.replace(Some(talk));
    }

    /// The box of its conversation, by its node.
    pub(super) fn message_box(&self, tree: &Tree) -> Option<(String, Entity<TextInput>)> {
        let id = tree.talk()?.input?;
        let input = self.kept.talk.borrow().as_ref()?.input.clone()?;
        Some((tree.state_key(id).to_owned(), input))
    }

    pub(super) fn held(&self) -> Held {
        let shells = self.kept.shells.borrow();
        let talk = self.kept.talk.borrow();
        Held {
            shells: (shells.values())
                .map(|shell| (shell.panel.clone(), shell.focus.clone()))
                .collect(),
            talk: (talk.as_ref())
                .filter(|talk| talk.reads)
                .map(|talk| (talk.session.machine.clone(), talk.session.session_id.clone())),
        }
    }

    /// The shell of the terminal kept by `key` ended: its part is told.
    fn shell_ended(&mut self, key: &str, cx: &mut Context<Self>) {
        let Some(tree) = self.tree.clone() else { return };
        let Some(id) = tree.node_of(key) else { return };
        if let Part::Terminal {
            on_exit: Some(action), ..
        } = &tree.nodes[id].part
        {
            self.press_plain(&tree, id, action, cx);
        }
    }

    /// `session` took a message of its box: its part is told.
    fn message_taken(&mut self, session: &SessionRef, cx: &mut Context<Self>) {
        let Some(tree) = self.tree.clone() else { return };
        let talk = tree.talk().filter(|talk| talk.session == *session);
        let Some(id) = talk.and_then(|talk| talk.input) else {
            return;
        };
        if let Part::MessageInput {
            on_sent: Some(action), ..
        } = &tree.nodes[id].part
        {
            self.press_plain(&tree, id, action, cx);
        }
    }

    /// Whether its message box has the buttons of the model and the effort level.
    fn has_pickers(&self) -> bool {
        (self.tree.as_ref()).is_some_and(|tree| {
            let input = tree.talk().and_then(|talk| talk.input);
            input.is_some_and(|id| matches!(tree.nodes[id].part, Part::MessageInput { pickers: true, .. }))
        })
    }

    /// Sends what is written in its message box, which is empty then.
    pub(super) fn send_message(&mut self, cx: &mut Context<Self>) {
        let mut kept = self.kept.talk.borrow_mut();
        let Some((talk, input)) = kept.as_mut().and_then(|talk| {
            let input = talk.input.clone()?;
            Some((talk, input))
        }) else {
            return;
        };
        let (text, composing) = {
            let input = input.read(cx);
            (input.text().to_owned(), input.is_composing())
        };
        if composing || text.trim().is_empty() {
            return;
        }
        cx.notify();
        if over_limit(&text) {
            talk.say(format!("長すぎて送れません（{MAX_INPUT} 文字まで）。"), true);
            return;
        }
        let text = text.trim().to_owned();
        let n = talk.send(text.clone());
        let session = talk.session.clone();
        drop(kept);
        input.update(cx, |input, cx| input.set_text("", cx));
        let switches = self.has_pickers();
        cx.emit(Said::Errand(Errand::Send {
            session,
            n,
            text,
            switches,
        }));
    }

    pub(super) fn interrupt(&mut self, cx: &mut Context<Self>) {
        let session = self.kept.talk.borrow().as_ref().map(|talk| talk.session.clone());
        if let Some(session) = session {
            cx.emit(Said::Errand(Errand::Interrupt(session)));
        }
    }

    /// More of its conversation is to be read.
    pub(super) fn read_on(&mut self, cx: &mut Context<Self>) {
        let ask = self.kept.talk.borrow_mut().as_mut().and_then(Talk::read_on);
        if let Some(ask) = ask {
            cx.emit(Said::Errand(Errand::Read(ask)));
            cx.notify();
        }
    }

    /// The message `n` of its box (none: the session stopped from it) was answered.
    fn message_said(&mut self, n: Option<u64>, result: &CommandResult, cx: &mut Context<Self>) {
        let now = gasho_gpui::usage::now_ms();
        let mut kept = self.kept.talk.borrow_mut();
        let Some(talk) = kept.as_mut() else { return };
        cx.notify();
        let Some(n) = n else {
            if !result.ok {
                let why = result.error.clone().unwrap_or_else(|| "止められませんでした。".into());
                talk.say(why, true);
            }
            return;
        };
        let back = talk.answered(n, result, now);
        let input = talk.input.clone();
        drop(kept);
        // What was not taken is in the box again, unless something else is being written.
        if let (Some(text), Some(input)) = (back, input)
            && input.read(cx).text().is_empty()
        {
            input.update(cx, |input, cx| input.set_text(&text, cx));
        }
    }

    pub(super) fn dropped(&mut self, tree: &Tree, id: NodeId, dropped: &Dropped, cx: &mut Context<Self>) {
        if let Some(event) = ViewState::drop_event(tree, id, dropped) {
            self.press(tree.state_key(id), event, cx);
        }
    }

    /// The card `card` dragged is at the place `index` of the column `column` of the board `id`; or, with none, no
    /// longer over that column.
    pub(super) fn card_over(
        &mut self,
        tree: &Tree,
        id: NodeId,
        card: String,
        (column, index): (usize, Option<usize>),
        cx: &mut Context<Self>,
    ) {
        let mut carried = self.kept.carried.borrow_mut();
        let now = match index {
            Some(index) => Some(Carried {
                board: tree.state_key(id).to_owned(),
                card,
                to: (column, index),
                by: By::Pointer,
            }),
            None if carried.as_ref().is_some_and(|carried| carried.to.0 == column) => None,
            None => return,
        };
        if *carried != now {
            *carried = now;
            cx.notify();
        }
    }

    /// `carried` on the board of `tree`, which takes the place of the tree it is carried on: still over its column. None
    /// once it was put down, or without its board, itself or that column there as before.
    fn carried_in(&self, tree: &Tree, carried: Carried) -> Option<Carried> {
        if carried.by == By::Done {
            return None;
        }
        let (at, index) = carried.to;
        let column = |tree: &Tree| match &tree.nodes[tree.node_of(&carried.board)?].part {
            Part::Board {
                columns,
                on_move: Some(_),
            } => Some(columns.get(at)?.id.clone()),
            _ => None,
        };
        if column(self.tree.as_deref()?)? != column(tree)? {
            return None;
        }
        let id = tree.node_of(&carried.board)?;
        tree.card_at(id, &carried.card)?;
        // The card itself is among those there.
        let others = tree.cards_with(id, &carried.card, carried.to)[at].len() - 1;
        Some(Carried {
            to: (at, index.min(others)),
            ..carried
        })
    }

    pub(super) fn lift_card(&mut self, tree: &Tree, id: NodeId, card: String, cx: &mut Context<Self>) {
        if let Some(to) = tree.card_at(id, &card) {
            self.kept.carried.replace(Some(Carried {
                board: tree.state_key(id).to_owned(),
                card,
                to,
                by: By::Keys,
            }));
            cx.notify();
        }
    }

    pub(super) fn carry_card(&mut self, tree: &Tree, id: NodeId, way: Way, cx: &mut Context<Self>) {
        if let Some(carried) = self.kept.carried.borrow_mut().as_mut() {
            carried.to = carried_on(tree, id, &carried.card, carried.to, way);
            self.show_column(tree, id, carried.to.0);
            cx.notify();
        }
    }

    /// The card `card` of the board `id` goes on by one place at once, unless it is at the end that way.
    pub(super) fn shift_card(&mut self, tree: &Tree, id: NodeId, card: String, way: Way, cx: &mut Context<Self>) {
        // Not while the move before it is not answered.
        let Some(at) = (tree.card_at(id, &card)).filter(|_| !self.waits(tree.state_key(id))) else {
            return;
        };
        let to = carried_on(tree, id, &card, at, way);
        if to == at {
            return;
        }
        self.kept.carried.replace(Some(Carried {
            board: tree.state_key(id).to_owned(),
            card,
            to,
            by: By::Keys,
        }));
        self.show_column(tree, id, to.0);
        self.put_card(tree, id, cx);
    }

    /// Scrolls the board `id` to its column `column`.
    fn show_column(&self, tree: &Tree, id: NodeId, column: usize) {
        self.kept.scroll_of(tree.state_key(id), 0).scroll_to_item(column);
    }

    /// The card carried is put down where it is: its part is told, unless it is where it was.
    pub(super) fn put_card(&mut self, tree: &Tree, id: NodeId, cx: &mut Context<Self>) {
        let Some(carried) = self.kept.carried.take() else {
            return;
        };
        cx.notify();
        let (Some(from), Some(Part::Board { columns, .. })) = (
            tree.card_at(id, &carried.card),
            tree.nodes.get(id).map(|node| &node.part),
        ) else {
            return;
        };
        if from == carried.to || self.waits(tree.state_key(id)) {
            return;
        }
        let (to, index) = carried.to;
        let event = ViewState::move_event(
            tree,
            id,
            &carried.card,
            &columns[from.0].id,
            &columns[to].id,
            index as u32,
        );
        if let Some(event) = event {
            self.kept.carried.replace(Some(Carried {
                by: By::Done,
                ..carried
            }));
            self.press(tree.state_key(id), event, cx);
        }
    }
}

impl Picks {
    /// [`Picks::unapplied`], of an agent that lists its own models too.
    fn not_switched(&mut self, sent: &Picks, fields: &[String]) {
        self.unapplied(sent, fields);
        let failed = |field: &str| fields.iter().any(|other| other == field);
        if failed("model") && self.agent_model == sent.agent_model {
            self.agent_model = None;
        }
        if failed("effort") && self.agent_effort == sent.agent_effort {
            self.agent_effort = None;
        }
    }
}

/// Lets go of the card lifted by the keys, which Esc has back: whether one was.
pub(super) fn let_go(kept: &Kept, tree: Option<&Tree>) -> bool {
    let lifted = kept.carried.borrow_mut().take_if(|carried| carried.by == By::Keys);
    let Some(lifted) = lifted else { return false };
    let at = tree.and_then(|tree| tree.card_at(tree.node_of(&lifted.board)?, &lifted.card));
    if let Some((column, _)) = at {
        kept.scroll_of(&lifted.board, 0).scroll_to_item(column);
    }
    true
}

impl Views {
    /// The terminals in the views, and their focus.
    pub(in crate::ui) fn terminals(&self) -> impl Iterator<Item = (&Entity<terminal::Panel>, &FocusHandle)> {
        (self.open.values())
            .flat_map(|held| &held.embeds.shells)
            .map(|(panel, focus)| (panel, focus))
    }

    /// The sessions whose conversations the views show, each once.
    pub(in crate::ui) fn talks(&self) -> Vec<(String, String)> {
        let mut talks: Vec<_> = (self.open.values())
            .filter_map(|held| held.embeds.talk.clone())
            .collect();
        talks.sort();
        talks.dedup();
        talks
    }
}

impl Root {
    /// The view `instance` holds what `now` says from now on: the terminals it has no longer are left, and its
    /// conversation is read.
    pub(super) fn plugin_view_holds(&mut self, instance: &str, now: Held, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        let Some(held) = live.plugin_views.open.get_mut(instance) else {
            return;
        };
        let before = std::mem::replace(&mut held.embeds, now);
        let left: Vec<_> = (before.shells.into_iter())
            .map(|(panel, _)| panel)
            .filter(|panel| !held.embeds.shells.iter().any(|(kept, _)| kept == panel))
            .collect();
        self.leave_shells(left, cx);
        self.sync_talks(cx);
    }

    /// The view that held `held` is closed.
    pub(super) fn plugin_view_let_go(&mut self, held: Held, cx: &mut Context<Self>) {
        self.leave_shells(held.shells.into_iter().map(|(panel, _)| panel), cx);
        if let (Some(_), Some(live)) = (held.talk, self.live_mut()) {
            live.sync_watch();
        }
    }

    fn leave_shells(&self, shells: impl IntoIterator<Item = Entity<terminal::Panel>>, cx: &App) {
        for panel in shells {
            self.leave_terminal(&panel, cx);
        }
    }

    /// The views' conversations are watched, and read where they are not: as they come into a view, and as their
    /// working server, or gasho-hub, is back.
    pub(super) fn sync_talks(&mut self, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        let hub = matches!(live.link, Link::Online);
        let mut asks = Vec::new();
        for view in live.plugin_views.all() {
            let ask = {
                let mut talk = view.read(cx).kept.talk.borrow_mut();
                let Some(talk) = talk.as_mut() else { continue };
                let online = hub && talkable(live, &talk.session).is_ok_and(|(machine, _)| machine.connected);
                talk.follow(online)
            };
            asks.extend(ask.map(|ask| (view.clone(), ask)));
        }
        // Watched before it is read, so that nothing recorded in between is missed.
        live.sync_watch();
        for (view, ask) in asks {
            if live.send(&ask).is_err() {
                view.read(cx).lose_talk();
            }
            view.update(cx, |_, cx| cx.notify());
        }
    }

    /// The plugins or the working servers changed: the views that show sessions and worktrees are drawn again.
    pub(super) fn embeds_changed(&mut self, cx: &mut Context<Self>) {
        self.sync_talks(cx);
        let Some(live) = self.live_mut() else { return };
        for view in live.plugin_views.all() {
            if view.read(cx).embeds {
                view.update(cx, |_, cx| cx.notify());
            }
        }
    }

    /// The connection to gasho-hub ended: what was sent from the views has no answer to come.
    pub(super) fn plugin_sends_lost(&mut self, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        for sent in std::mem::take(&mut live.plugin_views.sends.0).into_values() {
            if let (Some(view), Some(n)) = (live.plugin_views.get(&sent.instance), sent.n) {
                view.update(cx, |view, cx| {
                    if let Some(talk) = view.kept.talk.borrow_mut().as_mut() {
                        talk.unanswered(n);
                    }
                    cx.notify();
                });
            }
        }
        for view in live.plugin_views.all() {
            view.read(cx).lose_talk();
        }
    }

    pub(super) fn plugin_errand(&mut self, view: &Entity<PluginView>, errand: Errand, cx: &mut Context<Self>) {
        match errand {
            Errand::OpenSession(of) => self.open_session(&of.machine, &of.session_id, cx),
            Errand::OpenWorktree(key) => self.open_worktree(&key, cx),
            Errand::Read(ask) => {
                if self.live_mut().is_none_or(|live| live.send(&ask).is_err()) {
                    view.read(cx).lose_talk();
                }
            }
            Errand::Switch(session, pick) => {
                pick.keep(self.picks_of(&session));
                cx.notify();
                let Some(live) = self.live_mut() else { return };
                for view in live.plugin_views.all() {
                    if view.read(cx).embeds {
                        view.update(cx, |_, cx| cx.notify());
                    }
                }
            }
            Errand::Send {
                session,
                n,
                text,
                switches,
            } => {
                let via = Some(view.read(cx).key.plugin.clone());
                let picks = if switches {
                    self.plugin_picks(&session)
                } else {
                    Picks::default()
                };
                let switches = self
                    .live_mut()
                    .and_then(|live| live.machines.session(&session.machine, &session.session_id))
                    .map_or_else(Switches::default, |(machine, session)| {
                        pickers::switches(machine, session, &picks)
                    });
                let from = (session, Some(n), picks);
                self.send_from_view(view, from, cx, |request_id, machine, session_id| {
                    ClientToHub::SessionInput {
                        request_id,
                        machine,
                        session_id,
                        text,
                        model: switches.model,
                        effort: switches.effort,
                        ultracode: None,
                        fast: None,
                        agent_model: switches.own.model,
                        agent_effort: switches.own.effort,
                        files: None,
                        via,
                    }
                });
            }
            Errand::Interrupt(session) => {
                self.send_from_view(
                    view,
                    (session, None, Picks::default()),
                    cx,
                    |request_id, machine, session_id| ClientToHub::SessionInterrupt {
                        request_id,
                        machine,
                        session_id,
                    },
                );
            }
        }
    }

    /// What was picked for the next message to the session `of`, on its own screen or in a view.
    pub(in crate::ui) fn plugin_picks(&self, of: &SessionRef) -> Picks {
        let open = (self.detail_ref()).filter(|detail| detail.transcript.is_for(&of.machine, &of.session_id));
        let picks = match open {
            Some(detail) => Some(&detail.picks),
            None => self.kept_picks.get(&(of.machine.clone(), of.session_id.clone())),
        };
        picks.cloned().unwrap_or_default()
    }

    /// [`Root::plugin_picks`], to pick among.
    fn picks_of(&mut self, of: &SessionRef) -> &mut Picks {
        if let Screen::Connected(live) = &mut self.screen
            && let Some(detail) = &mut live.detail
            && detail.transcript.is_for(&of.machine, &of.session_id)
        {
            return &mut detail.picks;
        }
        let key = (of.machine.clone(), of.session_id.clone());
        self.kept_picks.entry(key).or_default()
    }

    /// Sends what `make` makes to `session` from the message box of `view`, as its message `n`, with `picks` picked,
    /// where its plugin may: or the view says why it was not.
    fn send_from_view(
        &mut self,
        view: &Entity<PluginView>,
        (session, n, picks): (SessionRef, Option<u64>, Picks),
        cx: &mut Context<Self>,
        make: impl FnOnce(String, String, String) -> ClientToHub,
    ) {
        let request_id = format!("talk-{}", self.request_id());
        let Some(live) = self.live_mut() else { return };
        let (instance, plugin) = {
            let view = view.read(cx);
            (view.instance.clone(), view.key.plugin.clone())
        };
        let refused = match (may_not_send(live, &plugin), talkable(live, &session)) {
            (Some(why), _) | (None, Err(why)) => Some(why),
            (None, Ok((machine, _))) if !machine.connected => Some("working server がオフラインです。".into()),
            _ if !matches!(live.link, Link::Online) => Some(NOT_CONNECTED.into()),
            _ => None,
        };
        let refused = refused.or_else(|| {
            let message = make(request_id.clone(), session.machine.clone(), session.session_id.clone());
            live.send(&message).err().map(|error| error.to_string())
        });
        match refused {
            None => {
                let sent = FromView {
                    instance,
                    n,
                    session,
                    picks,
                };
                live.plugin_views.sends.0.insert(request_id, sent);
            }
            Some(why) => {
                let result = CommandResult {
                    ok: false,
                    error: Some(why),
                    ..CommandResult::default()
                };
                view.update(cx, |view, cx| view.message_said(n, &result, cx));
            }
        }
    }

    /// Takes what gasho-hub said of a conversation a view shows, or of what was sent from its message box: whether it is
    /// of no one else.
    pub(in crate::ui) fn plugin_talk_message(&mut self, message: &HubToClient, cx: &mut Context<Self>) -> bool {
        if self.plugin_input_said(message, cx) {
            return true;
        }
        let Some(live) = self.live_mut() else { return false };
        let (machine, session_id) = match message {
            HubToClient::CommandResult { request_id, result, .. } => {
                let Some(sent) = live.plugin_views.sends.0.remove(request_id) else {
                    return false;
                };
                let view = live.plugin_views.get(&sent.instance).cloned();
                if result.ok && !result.unapplied.is_empty() {
                    self.picks_of(&sent.session)
                        .not_switched(&sent.picks, &result.unapplied);
                }
                if let Some(view) = view {
                    view.update(cx, |view, cx| {
                        view.message_said(sent.n, result, cx);
                        if result.ok && sent.n.is_some() {
                            view.message_taken(&sent.session, cx);
                        }
                    });
                }
                return true;
            }
            HubToClient::TranscriptPage {
                machine, session_id, ..
            }
            | HubToClient::TranscriptAppend {
                machine, session_id, ..
            } => (machine, session_id),
            _ => return false,
        };
        let views: Vec<_> = (live.plugin_views.open.values())
            .filter(|held| (held.embeds.talk.as_ref()).is_some_and(|(m, s)| m == machine && s == session_id))
            .map(|held| held.view.clone())
            .collect();
        if views.is_empty() {
            return false;
        }
        // The session's own screen may have asked for a page of it too: each takes the one it asked for.
        let page = matches!(message, HubToClient::TranscriptPage { .. });
        let open = (live.detail.as_ref())
            .filter(|detail| detail.transcript.is_for(machine, session_id))
            .and_then(|detail| Some((detail.loading? == Loading::Older, detail.transcript.start)));
        let waiting = (views.iter()).filter(|view| view.read(cx).waits_for_page()).count();
        let alone = waiting + usize::from(open.is_some()) <= 1;
        for view in &views {
            view.update(cx, |view, cx| {
                if let Some(talk) = view.kept.talk.borrow_mut().as_mut() {
                    talk.take(message, alone);
                }
                cx.notify();
            });
        }
        let open_takes = open.is_some_and(|(older, start)| alone || page_of(message, older, start));
        page && !open_takes && !live.at_work.takes(message)
    }
}

impl PluginView {
    fn waits_for_page(&self) -> bool {
        self.kept.talk.borrow().as_ref().is_some_and(Talk::waits)
    }

    /// Nothing comes of what its conversation asked for.
    fn lose_talk(&self) {
        if let Some(talk) = self.kept.talk.borrow_mut().as_mut() {
            talk.follow(false);
        }
    }
}
