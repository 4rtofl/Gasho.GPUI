// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What a view holds of the app's own: terminals, a conversation with its message box, the sessions and worktrees its
//! rows open, and what is carried on its boards. The view keeps them by its tree's nodes ([`PluginView::hold`]) and says
//! what to do for them ([`Errand`]); [`Root`], which has the connection, does it, and tells them what gasho-hub says.

use std::collections::HashMap;
use std::rc::Rc;

use gasho_gpui::attachment::{AttachmentQueue, validate_send};
use gasho_gpui::i18n;
use gasho_gpui::plugin::PluginInfo;
use gasho_gpui::plugin_tree::{Dropped, NodeId, Part, SessionRef, Tree, ViewState};
use gasho_gpui::state::{ClientToHub, CommandResult, HubToClient, not_connected};
use gasho_gpui::store::conversation::Page;
use gpui::{App, AppContext, Context, Entity, FocusHandle, Window};

use super::super::input::{InputEvent, Placeholder, TextInput};
use super::super::pickers::{self, Pick, Switches};
use super::super::plugin_tree_view::{
    By, Carried, Kept, Shell, Talk, Way, carried_on, may_not_send, not_sent, page_of, talkable,
};
use super::super::{Link, Picks, Root, Screen, over_limit, terminal};
use super::view::Said;
use super::{PluginView, Views, plugin};

/// What a view has [`Root`] do.
#[derive(Clone)]
pub(super) enum Errand {
    /// Asks gasho-hub for a page of its conversation.
    Read(ClientToHub),
    /// Sends the message from the conversation, its session switched to what was picked for it with `switches`.
    Send {
        from: Sender,
        message: Message,
        switches: bool,
    },
    /// What the session is switched to with the next message picked.
    Switch(SessionRef, Pick),
    /// Stops the session of the conversation.
    Interrupt(Sender),
    /// Of the messages to the session that may not have been sent, puts the oldest back in the view's message box, or
    /// forgets all.
    PutBack(SessionRef),
    ForgetUnsent(SessionRef),
    OpenSession(SessionRef),
    /// Opens the worktree of this key.
    OpenWorktree(String),
}

/// A message sent from a view.
#[derive(Clone)]
pub(super) struct Message {
    /// Its number in its conversation.
    n: u64,
    pub(super) text: String,
    /// How many entries the conversation had when it was sent.
    pub(super) after: u64,
    /// When it was sent (ms).
    pub(super) at: f64,
}

/// The conversation of a view something is sent from. The view may show another by the time it is answered, of another
/// session or of the same one again: the answer is not that one's.
#[derive(Clone)]
pub(super) struct Sender {
    /// Its [`Talk::mark`].
    talk: Rc<()>,
    session: SessionRef,
}

impl Sender {
    fn of(talk: &Talk) -> Self {
        Self {
            talk: talk.mark.clone(),
            session: talk.session.clone(),
        }
    }

    /// The conversation, if it is still the one kept.
    fn among<'a>(&self, kept: &'a mut Option<Talk>) -> Option<&'a mut Talk> {
        kept.as_mut().filter(|talk| Rc::ptr_eq(&talk.mark, &self.talk))
    }
}

/// What was sent to a session from a view, and is not answered yet.
struct FromView {
    /// The view, and its plugin.
    instance: String,
    plugin: String,
    from: Sender,
    /// None for the session stopped.
    message: Option<Message>,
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
                let (app, plugin, keys) = (
                    (self.root.clone(), &self.terminals),
                    self.key.plugin.clone(),
                    focus.clone(),
                );
                let panel = cx.new(|cx| terminal::Panel::new(app, plugin, None, Some(of), keys, cx));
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

    /// The session `of`, which its part names, by the id it goes on under.
    pub(super) fn session_now(&self, of: &SessionRef) -> SessionRef {
        let now = self.cleared.get(&(of.machine.clone(), of.session_id.clone()));
        SessionRef {
            machine: of.machine.clone(),
            session_id: now.unwrap_or(&of.session_id).clone(),
        }
    }

    /// The session `from` goes on as `to` (`/clear`): so does its conversation here, with what is being written to it and
    /// what is on its way. Whether that shows.
    fn session_cleared(&mut self, from: &SessionRef, to: &SessionRef, cx: &mut Context<Self>) -> bool {
        for ((machine, _), now) in &mut self.cleared {
            if *machine == from.machine && *now == from.session_id {
                now.clone_from(&to.session_id);
            }
        }
        let of = (from.machine.clone(), from.session_id.clone());
        self.cleared.insert(of, to.session_id.clone());
        let input = {
            let mut kept = self.kept.talk.borrow_mut();
            let Some(talk) = kept.as_mut() else { return false };
            if talk.session == *from {
                talk.goes_on_as(to.clone());
                cx.notify();
                return true;
            }
            talk.input.clone().filter(|_| talk.session == *to)
        };
        // Its part drew the view for the new id first: what was being written is back in the box.
        if let Some(input) = input.filter(|input| input.read(cx).text().is_empty())
            && let Some(text) = self.writing.take(to)
        {
            input.update(cx, |input, cx| input.set_text(&text, cx));
        }
        false
    }

    fn hold_talk(&mut self, tree: &Tree, cx: &mut Context<Self>) {
        let mut wanted = tree.talk();
        if let Some(wanted) = &mut wanted {
            wanted.session = self.session_now(&wanted.session);
        }
        let mut kept = self.kept.talk.take();
        let input = wanted.as_ref().and_then(|wanted| wanted.input);
        let goes_on = |talk: &Talk| wanted.as_ref().is_some_and(|wanted| wanted.session == talk.session);
        if let Some(talk) = &mut kept
            && (input.is_none() || !goes_on(&*talk))
            && let Some(input) = talk.input.take()
        {
            // What was being written to the session waits for a view to have its box again.
            self.writing.put(&talk.session, input.read(cx).text());
        }
        let Some(wanted) = &wanted else { return };
        let mut talk = (kept.filter(goes_on)).unwrap_or_else(|| Talk::new(wanted.session.clone()));
        talk.reads = wanted.transcript.is_some();
        if let Some(Part::MessageInput { placeholder, .. }) = input.map(|id| &tree.nodes[id].part) {
            let placeholder = (placeholder.clone()).map_or(Placeholder::Text("composer-chat-placeholder"), Into::into);
            match &talk.input {
                Some(input) => input.update(cx, |input, cx| input.set_placeholder(placeholder, cx)),
                None => {
                    let draft = self.writing.take(&talk.session).unwrap_or_default();
                    let input = cx.new(|cx| TextInput::new(true, &draft, placeholder, cx).prompt().pass_tab());
                    self.box_said = Some(cx.subscribe(&input, |view, _, event: &InputEvent, cx| match event {
                        InputEvent::Submit => view.send_message(cx),
                        InputEvent::Edited => view.box_rewritten(cx),
                        _ => cx.notify(),
                    }));
                    talk.input = Some(input);
                }
            }
        }
        self.kept.talk.replace(Some(talk));
    }

    /// It closes: what was being written in its message box waits for another view to have a box of the session.
    pub(super) fn leave_writing(&self, cx: &App) {
        if let Some(talk) = self.kept.talk.borrow_mut().as_mut()
            && let Some(input) = talk.input.take()
        {
            self.writing.put(&talk.session, input.read(cx).text());
        }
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

    /// The session of its conversation `from` took a message of its box: its part is told, unless it shows another by now.
    fn message_taken(&mut self, from: &Sender, cx: &mut Context<Self>) {
        match from.among(&mut self.kept.talk.borrow_mut()) {
            Some(talk) => talk.untold = true,
            None => return,
        }
        self.tell_taken(cx);
    }

    /// Its part is told of the messages taken that it was not told of: once for all of them, and after it answered to what
    /// it was told of those before.
    pub(super) fn tell_taken(&mut self, cx: &mut Context<Self>) {
        let session = (self.kept.talk.borrow().as_ref())
            .filter(|talk| talk.untold)
            .map(|talk| talk.session.clone());
        let (Some(session), Some(tree)) = (session, self.tree.clone()) else {
            return;
        };
        let talk = tree.talk().filter(|talk| self.session_now(&talk.session) == session);
        if let Some(id) = talk.and_then(|talk| talk.input)
            && let Part::MessageInput {
                on_sent: Some(action), ..
            } = &tree.nodes[id].part
            && !self.press_plain(&tree, id, action, cx)
        {
            return;
        }
        if let Some(talk) = self.kept.talk.borrow_mut().as_mut() {
            talk.untold = false;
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
            if let Err(why) = validate_send(&text, &AttachmentQueue::default(), true) {
                talk.say(why.into(), true);
            }
            return;
        }
        let text = text.trim().to_owned();
        let at = gasho_gpui::usage::now_ms();
        let message = Message {
            n: talk.send(text.clone(), at),
            text,
            after: talk.transcript().total,
            at,
        };
        let from = Sender::of(talk);
        drop(kept);
        input.update(cx, |input, cx| input.set_text("", cx));
        let switches = self.has_pickers();
        cx.emit(Said::Errand(Errand::Send {
            from,
            message,
            switches,
        }));
    }

    pub(super) fn interrupt(&mut self, cx: &mut Context<Self>) {
        let from = self.kept.talk.borrow().as_ref().map(Sender::of);
        if let Some(from) = from {
            cx.emit(Said::Errand(Errand::Interrupt(from)));
        }
    }

    /// Has `errand` done to the messages that may not have been sent to the session of its conversation.
    pub(super) fn of_unsent(&mut self, errand: fn(SessionRef) -> Errand, cx: &mut Context<Self>) {
        let session = (self.kept.talk.borrow().as_ref()).map(|talk| talk.session.clone());
        if let Some(session) = session {
            cx.emit(Said::Errand(errand(session)));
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

    /// The `message` sent from its conversation `from` (none: the session stopped from it) was answered. Why, where it
    /// was not taken and nothing in the view says so.
    fn message_said(
        &mut self,
        from: &Sender,
        message: Option<&Message>,
        result: &CommandResult,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        let now = gasho_gpui::usage::now_ms();
        cx.notify();
        let mut kept = self.kept.talk.borrow_mut();
        let talk = from.among(&mut kept);
        let goes_on = talk.is_some();
        let Some(Message { n, text, .. }) = message else {
            if let Some(talk) = talk.filter(|_| !result.ok) {
                let why = result
                    .error
                    .clone()
                    .unwrap_or_else(|| i18n::text("app-task-not-stopped").into());
                talk.say(why, true);
            }
            return None;
        };
        match talk {
            // It is taken, or the conversation has it.
            Some(talk) => {
                talk.answered(*n, result, now)?;
            }
            None if result.ok => return None,
            None => {}
        }
        // What was not taken is in the box of its session again, unless something else is being written there.
        let shown = kept.as_mut().filter(|talk| talk.session == from.session);
        if let Some(talk) = shown
            && let Some(input) = talk.input.clone()
        {
            if !input.read(cx).text().is_empty() {
                return (!goes_on).then(|| not_sent(result));
            }
            talk.say(not_sent(result), true);
            drop(kept);
            input.update(cx, |input, cx| input.set_text(text, cx));
            return None;
        }
        // Or it waits for a view to have that box again.
        drop(kept);
        self.writing.put_back(&from.session, text);
        Some(not_sent(result))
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
    /// `text`, sent to the session `of` from a view closed since, was not taken: it is in the message box of that
    /// session a view shows by now, unless something else is being written there; or it waits for one.
    fn put_back(&self, of: &SessionRef, text: &str, cx: &mut App) {
        let boxes: Vec<_> = (self.all())
            .filter_map(|view| {
                let talk = view.read(cx).kept.talk.borrow();
                let talk = talk.as_ref().filter(|talk| talk.session == *of)?;
                talk.input.clone()
            })
            .collect();
        if boxes.iter().any(|input| !input.read(cx).text().is_empty()) {
            return;
        }
        match boxes.first() {
            Some(input) => input.update(cx, |input, cx| input.set_text(text, cx)),
            None => self.writing.put_back(of, text),
        }
    }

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

    /// The session `from` of `machine` goes on as `to` (`/clear`): so do the views' conversations with it.
    pub(super) fn plugin_talks_cleared(&mut self, machine: &str, from: &str, to: &str, cx: &mut Context<Self>) {
        let of = |id: &str| SessionRef {
            machine: machine.to_owned(),
            session_id: id.to_owned(),
        };
        let (from, to) = (of(from), of(to));
        let Some(live) = self.live_mut() else { return };
        for sent in live.plugin_views.sends.0.values_mut() {
            if sent.from.session == from {
                sent.from.session = to.clone();
                if let Some(message) = &mut sent.message {
                    // Looked for in the new conversation from its first entry.
                    message.after = 0;
                }
            }
        }
        live.plugin_views.writing.goes_on(&from, &to);
        let views: Vec<_> = live.plugin_views.all().cloned().collect();
        for view in views {
            if view.update(cx, |view, cx| view.session_cleared(&from, &to, cx)) {
                let (instance, held) = {
                    let view = view.read(cx);
                    (view.instance.clone(), view.held())
                };
                self.plugin_view_holds(&instance, held, cx);
            }
        }
    }

    /// The view that held `held` is closed.
    pub(super) fn plugin_view_let_go(&mut self, held: Held, cx: &mut Context<Self>) {
        self.leave_shells(held.shells.into_iter().map(|(panel, _)| panel), cx);
        if let (Some(_), Some(live)) = (held.talk, self.live_mut()) {
            live.sync_watch();
        }
    }

    fn leave_shells(&self, shells: impl IntoIterator<Item = Entity<terminal::Panel>>, cx: &mut App) {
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
                let of = talkable(live, &talk.session).ok();
                if let Some((machine, session)) = of {
                    talk.sees(machine.connected, session.status);
                }
                let online = hub && of.is_some_and(|(machine, _)| machine.connected);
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
        self.tell_unsent(cx);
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

    /// The connection to gasho-hub ended: what was sent from the views has no answer to come, and may have been sent.
    pub(in crate::ui) fn plugin_sends_lost(&mut self, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        let mut lost = Vec::new();
        for (request_id, sent) in std::mem::take(&mut live.plugin_views.sends.0) {
            let Some(message) = sent.message else { continue };
            if let Some(view) = live.plugin_views.get(&sent.instance) {
                view.update(cx, |view, cx| {
                    if let Some(talk) = sent.from.among(&mut view.kept.talk.borrow_mut()) {
                        talk.unanswered(message.n);
                    }
                    cx.notify();
                });
            }
            lost.push((sent.from.session, request_id, message));
        }
        for view in live.plugin_views.all() {
            view.read(cx).lose_talk();
        }
        if !lost.is_empty() {
            lost.sort_by(|(.., a), (.., b)| a.at.total_cmp(&b.at).then(a.n.cmp(&b.n)));
            self.keep_unsent(lost, cx);
        }
    }

    pub(super) fn plugin_errand(&mut self, view: &Entity<PluginView>, errand: Errand, cx: &mut Context<Self>) {
        match errand {
            Errand::OpenSession(of) => self.open_asked_session(&of, cx),
            Errand::OpenWorktree(key) => {
                // One gone since its row was drawn does not open.
                let there = (self.live_mut())
                    .is_some_and(|live| live.machines.list.worktrees().iter().any(|entry| entry.key == key));
                if there {
                    self.open_worktree(&key, cx);
                    self.leave_plugin_detail(cx);
                }
            }
            Errand::Read(ask) => {
                if self.live_mut().is_none_or(|live| live.send(&ask).is_err()) {
                    view.read(cx).lose_talk();
                }
            }
            Errand::Switch(session, pick) => {
                self.change_picks(&session, cx, |picks| pick.keep(picks));
                cx.notify();
                let Some(live) = self.live_mut() else { return };
                for view in live.plugin_views.all() {
                    if view.read(cx).embeds {
                        view.update(cx, |_, cx| cx.notify());
                    }
                }
            }
            Errand::PutBack(session) => self.put_back_in_view(view, &session, cx),
            Errand::ForgetUnsent(session) => self.forget_unsent(&session, cx),
            Errand::Send {
                from,
                message,
                switches,
            } => {
                let via = Some(view.read(cx).key.plugin.clone());
                let picks = if switches {
                    self.plugin_picks(&from.session, cx)
                } else {
                    Picks::default()
                };
                let switches = self
                    .live_mut()
                    .and_then(|live| (live.machines).session(&from.session.machine, &from.session.session_id))
                    .map_or_else(Switches::default, |(machine, session)| {
                        pickers::switches(machine, session, &picks)
                    });
                let text = message.text.clone();
                let gassho = crate::ui::trial::gassho_mode(self);
                let gassho_mode = (self.live_mut())
                    .and_then(|live| live.gassho_mode_for(&from.session.machine, &from.session.session_id, gassho));
                self.send_from_view(
                    view,
                    from,
                    Some(message),
                    picks,
                    cx,
                    |request_id, machine, session_id| ClientToHub::SessionInput {
                        request_id,
                        machine,
                        session_id,
                        text,
                        model: switches.model,
                        effort: switches.effort,
                        ultracode: None,
                        fast: None,
                        plan: None,
                        goal: None,
                        orchestration: None,
                        simplify: None,
                        gassho_mode,
                        agent_model: switches.own.model,
                        agent_effort: switches.own.effort,
                        files: None,
                        via,
                    },
                );
            }
            Errand::Interrupt(from) => {
                self.send_from_view(
                    view,
                    from,
                    None,
                    Picks::default(),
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
    pub(in crate::ui) fn plugin_picks(&self, of: &SessionRef, cx: &App) -> Picks {
        let open = (self.detail_ref()).filter(|detail| detail.transcript().is_for(&of.machine, &of.session_id));
        let picks = match open {
            Some(detail) => Some(&detail.picks),
            None => self
                .composer
                .read(cx)
                .kept_picks
                .get(&(of.machine.clone(), of.session_id.clone())),
        };
        picks.cloned().unwrap_or_default()
    }

    /// Changes [`Root::plugin_picks`].
    fn change_picks(&mut self, of: &SessionRef, cx: &mut App, change: impl FnOnce(&mut Picks)) {
        if let Screen::Connected(live) = &mut self.screen
            && let Some(detail) = &mut live.detail
            && detail.transcript().is_for(&of.machine, &of.session_id)
        {
            return change(&mut detail.picks);
        }
        let key = (of.machine.clone(), of.session_id.clone());
        self.update_composer(cx, |composer| change(composer.kept_picks.entry(key).or_default()));
    }

    /// Sends what `make` makes to the session of `from`, the conversation of `view`, as its `message`, with `picks`
    /// picked, where its plugin may: or the view says why it was not.
    fn send_from_view(
        &mut self,
        view: &Entity<PluginView>,
        from: Sender,
        message: Option<Message>,
        picks: Picks,
        cx: &mut Context<Self>,
        make: impl FnOnce(String, String, String) -> ClientToHub,
    ) {
        let request_id = format!("talk-{}", self.request_id());
        let Some(live) = self.live_mut() else { return };
        let (instance, plugin) = {
            let view = view.read(cx);
            (view.instance.clone(), view.key.plugin.clone())
        };
        let session = &from.session;
        let refused = match (may_not_send(live, &plugin), talkable(live, session)) {
            (Some(why), _) | (None, Err(why)) => Some(why),
            (None, Ok((machine, _))) if !machine.connected => Some(i18n::text("common-working-server-offline").into()),
            _ if !matches!(live.link, Link::Online) => Some(not_connected().into()),
            _ => None,
        };
        let refused = refused.or_else(|| {
            let wire = make(request_id.clone(), session.machine.clone(), session.session_id.clone());
            live.send(&wire).err().map(|error| error.to_string())
        });
        let sent = FromView {
            instance,
            plugin,
            from,
            message,
            picks,
        };
        match refused {
            None => {
                live.plugin_views.sends.0.insert(request_id, sent);
            }
            Some(why) => {
                let result = CommandResult {
                    ok: false,
                    error: Some(why),
                    ..CommandResult::default()
                };
                self.plugin_send_said(&sent, &result, cx);
            }
        }
    }

    /// What was `sent` was answered: its view takes it. A notice says why it was not taken, where the view does not.
    fn plugin_send_said(&mut self, sent: &FromView, result: &CommandResult, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else { return };
        let why = match live.plugin_views.get(&sent.instance) {
            Some(view) => view.update(cx, |view, cx| {
                let why = view.message_said(&sent.from, sent.message.as_ref(), result, cx);
                if result.ok && sent.message.is_some() {
                    view.message_taken(&sent.from, cx);
                }
                why
            }),
            // The view is closed: the message is back in the box of its session as if it were not.
            None => (sent.message.as_ref()).filter(|_| !result.ok).map(|message| {
                live.plugin_views.put_back(&sent.from.session, &message.text, cx);
                not_sent(result)
            }),
        };
        if let Some(why) = why {
            let name = plugin(live, &sent.plugin).map_or(sent.plugin.as_str(), PluginInfo::name);
            let words = i18n::text_with("plugins-says", [("plugin", name.into()), ("why", why.into())]);
            self.plugin_toast(words, cx);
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
                if result.ok && !result.unapplied.is_empty() {
                    self.change_picks(&sent.from.session, cx, |picks| {
                        picks.not_switched(&sent.picks, &result.unapplied)
                    });
                }
                self.plugin_send_said(&sent, result, cx);
                return true;
            }
            HubToClient::TranscriptPage {
                machine, session_id, ..
            }
            | HubToClient::TranscriptAppend {
                machine, session_id, ..
            } => (machine, session_id),
            // It changes no working server, and the row of the session says it.
            HubToClient::Event { event } if event.event == "StopFailure" => {
                self.embeds_changed(cx);
                return false;
            }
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
            .filter(|detail| detail.transcript().is_for(machine, session_id))
            .and_then(|detail| Some((detail.awaited()? == Page::Older, detail.transcript().start)));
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
        let theirs = page && !open_takes && !live.at_work.takes(message);
        self.settle_unsent(cx);
        theirs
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
