// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The conversation of a view (`transcript`) and its message box (`message-input`): of one session, the first the view
//! names ([`gasho_gpui::plugin_tree::Tree::talk`]). What is read of it, and what is being written, are the view's own,
//! apart from those of the session's screen, which may be open on the same session. Of a long conversation only what is
//! in view is drawn; the page before what was read is read as its top comes into view.

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use gasho_gpui::attachment::{MessagePart, message_parts};
use gasho_gpui::i18n;
use gasho_gpui::model;
use gasho_gpui::pending::{PendingRef, match_recorded};
use gasho_gpui::plugin_tree::SessionRef;
use gasho_gpui::state::{
    ClientToHub, CommandResult, HubToClient, MachineInfo, SessionInfo, SessionStatus, Transcript, TranscriptBlock,
    TranscriptEntry, TranscriptRole,
};
use gasho_gpui::transcript_group::{self, Call, Item, Part as Shown};
use gasho_gpui::worktree::shown_status;
use gpui::{
    AnyElement, App, Div, Entity, FollowMode, FontWeight, ListAlignment, ListState, SharedString, div, list, point,
    prelude::*, px, relative,
};

use super::super::anim::HoverColorsExt;
use super::super::composer::bubble::Said;
use super::super::detail::{COLUMN, CallShown, FoldPart, UnsentView, fold_text, image_mark, offline_said, tool_label};
use super::super::icons::icon;
use super::super::input::TextInput;
use super::super::pickers::{self, Pick, Pickers};
use super::super::scrollbar::{ListScroll, list_scrollbars};
use super::super::theme::*;
use super::super::{Live, PAGE};
use super::choices::{Choice, Opens};
use super::entries::found;
use super::inputs::EVEN;
use super::layout::filling;
use super::{Act, ButtonStyle, Drawing, NodeId, field_stop, framed, marked_button};

/// How high a conversation is (gasho-web's `h-96`).
const HEIGHT: f32 = 384.;
/// How far past what is in view its rows are made.
const AHEAD: f32 = 200.;
/// How long a message the session has taken stays in the conversation without being recorded in it, once the session is
/// idle: a command of the agent's own is never recorded.
const TAKEN: f64 = 5_000.;
/// Why a second conversation of a view is not shown, by its id.
const ONLY_ONE: &str = "plugins-view-one-talk";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Asked {
    Latest,
    /// The page before what was read.
    Older,
}

/// A message sent from the box, which the conversation does not have yet.
struct Sent {
    n: u64,
    text: String,
    /// How many entries the conversation had as it was sent.
    after: u64,
    /// When it was sent (ms since the epoch).
    at: f64,
    /// When the session took it (ms since the epoch).
    taken: Option<f64>,
}

#[derive(Clone, Copy, PartialEq)]
enum Row {
    /// The page before what was read is asked for, or why it could not be read.
    Older,
    /// One of the items of the entries.
    Item(usize),
    /// One of the messages sent.
    Sent(usize),
    /// What the session is at.
    State(SessionStatus),
    /// Its working server is offline: nothing more is read until that connects.
    Offline,
}

/// The conversation of a view, as read, and what is sent from its message box.
pub(in crate::ui) struct Talk {
    /// What tells it from another, of the same session too: what is sent from it keeps this, for its answer.
    pub(in crate::ui) mark: Rc<()>,
    pub(in crate::ui) session: SessionRef,
    /// The view has its `transcript`: its entries are read.
    pub(in crate::ui) reads: bool,
    /// What is being written, in a view with its `message-input`.
    pub(in crate::ui) input: Option<Entity<TextInput>>,
    /// The session took a message that the view's part is not told of yet.
    pub(in crate::ui) untold: bool,
    /// What is said of the messages to its session that may not have been sent, from it or from elsewhere.
    pub(in crate::ui) unsent: Option<UnsentView>,
    transcript: Transcript,
    asked: Option<Asked>,
    /// The session can be read: its working server is connected and has it.
    online: bool,
    /// The name of its working server while that is offline, as laid out last.
    offline: Option<SharedString>,
    items: Rc<[Item]>,
    /// The [`Transcript::revision`] `items` are of.
    items_of: u64,
    rows: Vec<Row>,
    /// What the rows are known by, for the list to stay where it is scrolled to as others come.
    ids: Vec<(u8, u64)>,
    list: ListState,
    /// The calls shown whole, by their keys.
    open: HashSet<String>,
    sent: Vec<Sent>,
    sends: u64,
    /// What came of what was sent last, and whether it failed.
    pub(super) said: Option<(String, bool)>,
    /// What the bubble over the box says, or said last, as it goes.
    pub(super) last_said: RefCell<Option<Said>>,
    /// Whether its working server was connected and what its session was at, as told last.
    seen: Option<(bool, SessionStatus)>,
}

impl Talk {
    pub(in crate::ui) fn new(session: SessionRef) -> Self {
        let list = ListState::new(0, ListAlignment::Bottom, px(AHEAD));
        list.set_follow_mode(FollowMode::Tail);
        Self {
            mark: Rc::new(()),
            transcript: Transcript::new(&session.machine, &session.session_id),
            session,
            reads: false,
            input: None,
            untold: false,
            unsent: None,
            asked: None,
            online: false,
            offline: None,
            items: Rc::new([]),
            items_of: 0,
            rows: Vec::new(),
            ids: Vec::new(),
            list,
            open: HashSet::new(),
            sent: Vec::new(),
            sends: 0,
            said: None,
            last_said: RefCell::default(),
            seen: None,
        }
    }

    /// Its session goes on as `session`, whose conversation is another (`/clear`): what is being written and what is on
    /// its way stay.
    pub(in crate::ui) fn goes_on_as(&mut self, session: SessionRef) {
        self.transcript = Transcript::new(&session.machine, &session.session_id);
        self.session = session;
        self.asked = None;
        // Read anew, as one that comes.
        self.online = false;
        self.items = Rc::new([]);
        self.items_of = 0;
        self.open.clear();
        for sent in &mut self.sent {
            sent.after = 0;
        }
    }

    /// The session can be read (`online`), or not: what to ask gasho-hub for then.
    pub(in crate::ui) fn follow(&mut self, online: bool) -> Option<ClientToHub> {
        let came = online && !self.online;
        self.online = online;
        if !online {
            self.asked = None;
        }
        let unread = !self.transcript.loaded && self.transcript.error.is_none();
        (online && self.reads && self.asked.is_none() && (came || unread)).then(|| self.ask(Asked::Latest))
    }

    fn ask(&mut self, page: Asked) -> ClientToHub {
        self.asked = Some(page);
        self.transcript.error = None;
        ClientToHub::TranscriptGet {
            machine: self.session.machine.clone(),
            session_id: self.session.session_id.clone(),
            before: (page == Asked::Older).then_some(self.transcript.start),
            limit: PAGE,
            turns: false,
        }
    }

    /// The top of what was read is in view, or 「もう一度」 is pressed: what to ask gasho-hub for.
    pub(in crate::ui) fn read_on(&mut self) -> Option<ClientToHub> {
        let page = match self.transcript.loaded {
            true if self.transcript.start == 0 => return None,
            true => Asked::Older,
            false => Asked::Latest,
        };
        (self.online && self.asked.is_none()).then(|| self.ask(page))
    }

    /// What was read of it.
    pub(in crate::ui) fn transcript(&self) -> &Transcript {
        &self.transcript
    }

    /// Whether it waits for a page.
    pub(in crate::ui) fn waits(&self) -> bool {
        self.asked.is_some()
    }

    /// Takes the page or the entries `message` tells of its session. A page is one it asked for when no one else asked
    /// for one of the session (`alone`), or when it is of the part of the conversation it asked for.
    pub(in crate::ui) fn take(&mut self, message: &HubToClient, alone: bool) {
        match message {
            HubToClient::TranscriptPage {
                machine,
                session_id,
                entries,
                start,
                total,
                error,
                ..
            } => {
                let Some(asked) = self.asked else { return };
                let older = asked == Asked::Older;
                if !alone && !page_of(message, older, self.transcript.start) {
                    return;
                }
                self.asked = None;
                let (entries, error) = (entries.clone(), error.as_deref());
                (self.transcript).apply_page(machine, session_id, entries, *start, *total, error, older);
            }
            HubToClient::TranscriptAppend {
                machine,
                session_id,
                entries,
            } if self.reads => {
                (self.transcript).apply_append(machine, session_id, entries.clone());
            }
            _ => {}
        }
    }

    /// The person has a call shown whole, or not.
    pub(in crate::ui) fn toggle(&mut self, call: String) {
        if !self.open.remove(&call) {
            self.open.insert(call);
        }
    }

    /// `text` is sent at `at`: its number.
    pub(in crate::ui) fn send(&mut self, text: String, at: f64) -> u64 {
        self.sends += 1;
        self.said = None;
        self.sent.push(Sent {
            n: self.sends,
            text,
            after: self.transcript.total,
            at,
            taken: None,
        });
        // What the person sent is brought into view.
        self.list.set_follow_mode(FollowMode::Tail);
        self.sends
    }

    /// The message `n` was answered at `now`: its text, for it to be back in the box, when it was not taken.
    pub(in crate::ui) fn answered(&mut self, n: u64, result: &CommandResult, now: f64) -> Option<String> {
        let at = self.sent.iter().position(|sent| sent.n == n)?;
        if result.ok {
            self.sent[at].taken = Some(now);
            if let Some(warning) = &result.warning {
                self.said = Some((warning.clone(), false));
            }
            return None;
        }
        self.said = Some((not_sent(result), true));
        Some(self.sent.remove(at).text)
    }

    /// The connection ended before the message `n` was answered: it is one of those that may not have been sent
    /// ([`Self::unsent`]).
    pub(in crate::ui) fn unanswered(&mut self, n: u64) {
        self.sent.retain(|sent| sent.n != n);
    }

    pub(in crate::ui) fn say(&mut self, words: String, failed: bool) {
        self.said = Some((words, failed));
    }

    /// What came of what was sent last was seen, or is closed: it is no longer said.
    pub(in crate::ui) fn say_no_more(&mut self) {
        self.said = None;
    }

    /// Its session goes on: what the last message came with is no longer said. Why one was not sent is, until it is read.
    pub(in crate::ui) fn goes_on(&mut self) {
        self.said.take_if(|(_, failed)| !*failed);
    }

    /// Its working server is `connected` or not, and its session at `status`.
    pub(in crate::ui) fn sees(&mut self, connected: bool, status: SessionStatus) {
        let now = (connected, status);
        if self.seen.replace(now).is_some_and(|before| before != now) {
            self.goes_on();
        }
    }

    /// Whether the conversation has each of the messages sent.
    fn recorded(&self) -> Vec<bool> {
        let sent: Vec<_> = (self.sent.iter())
            .map(|sent| PendingRef {
                text: &sent.text,
                files: &[],
                after: sent.after,
            })
            .collect();
        match_recorded(&sent, &self.transcript.entries, self.transcript.start)
    }

    /// When the last of the messages sent that the conversation has by now was sent, of those still shown as sent.
    pub(in crate::ui) fn delivered(&self) -> Option<f64> {
        (self.sent.iter().zip(self.recorded()))
            .filter_map(|(sent, recorded)| recorded.then_some(sent.at))
            .reduce(f64::max)
    }

    /// The messages sent and not recorded yet, and whether each was taken; and what came of what was sent last.
    #[cfg(all(test, target_os = "linux"))]
    pub(in crate::ui) fn sent_for_test(&self) -> (Vec<(String, bool)>, Option<String>) {
        let sent = (self.sent.iter())
            .map(|sent| (sent.text.clone(), sent.taken.is_some()))
            .collect();
        (sent, self.said.as_ref().map(|(words, _)| words.clone()))
    }

    /// Its rows are as high as they are drawn next, where the list is scrolled to as far along the row there.
    pub(super) fn remeasure(&self) {
        self.list.remeasure();
    }

    /// How high all of it is, as far as its rows were measured.
    #[cfg(all(test, target_os = "linux"))]
    pub(in crate::ui) fn height_for_test(&self) -> f32 {
        Scrolled(self.list.clone()).height()
    }

    /// Lays its rows out for the session at `status`, with `waiting` messages waiting for it, at `now`; `offline`: the name
    /// of its working server while that is.
    fn lay(&mut self, status: SessionStatus, waiting: u32, offline: Option<SharedString>, now: f64) {
        self.offline = offline;
        if self.items_of != self.transcript.revision {
            self.items_of = self.transcript.revision;
            self.items = transcript_group::group(&self.transcript.entries).into();
        }
        let mut recorded = self.recorded().into_iter();
        let idle = status == SessionStatus::Idle && waiting == 0;
        self.sent.retain(|sent| {
            let recorded = recorded.next().unwrap_or(false);
            let over = idle && sent.taken.is_some_and(|taken| now - taken > TAKEN);
            !recorded && !over
        });
        let unread = !self.transcript.loaded || self.transcript.start > 0;
        // What is not read waits for the working server, which the last row says.
        let older = unread && (self.offline.is_none() || self.transcript.error.is_some());
        let rows: Vec<Row> = (older.then_some(Row::Older).into_iter())
            .chain((0..self.items.len()).map(Row::Item))
            .chain((0..self.sent.len()).map(Row::Sent))
            .chain(matches!(status, SessionStatus::Busy | SessionStatus::Waiting).then_some(Row::State(status)))
            .chain(self.offline.is_some().then_some(Row::Offline))
            .collect();
        let ids: Vec<(u8, u64)> = (rows.iter())
            .map(|row| match row {
                Row::Older => (0, 0),
                Row::Item(i) => (1, self.transcript.start + self.items[*i].entry() as u64),
                Row::Sent(i) => (2, self.sent[*i].n),
                Row::State(_) => (3, 0),
                Row::Offline => (4, 0),
            })
            .collect();
        if ids != self.ids {
            let same = |(a, b): &(&(u8, u64), &(u8, u64))| a == b;
            let shorter = ids.len().min(self.ids.len());
            let before = ids.iter().zip(&self.ids).take_while(same).count();
            let after = (ids.iter().rev().zip(self.ids.iter().rev()))
                .take_while(same)
                .count()
                .min(shorter - before);
            self.list
                .splice(before..self.ids.len() - after, ids.len() - after - before);
        }
        self.rows = rows;
        self.ids = ids;
    }
}

/// `what`, in the middle of a line, as wide as it and at most as the conversation of a session's screen.
fn in_column(what: Div) -> Div {
    what.flex_1().min_w_0().max_w(px(COLUMN))
}

/// Why a message was not taken.
pub(in crate::ui) fn not_sent(result: &CommandResult) -> String {
    result
        .error
        .clone()
        .unwrap_or_else(|| i18n::text("app-not-sent").into())
}

/// Whether the page `message` is the one asked for: the `older` one, before the entry `start`, or the latest.
pub(in crate::ui) fn page_of(message: &HubToClient, older: bool, before: u64) -> bool {
    let HubToClient::TranscriptPage {
        entries,
        start,
        total,
        error,
        ..
    } = message
    else {
        return false;
    };
    let end = start + entries.len() as u64;
    error.is_some() || if older { end <= before } else { end >= *total }
}

/// The session `of`, if a view may show its conversation, or why it may not.
pub(in crate::ui) fn talkable<'a>(
    live: &'a Live,
    of: &SessionRef,
) -> Result<(&'a MachineInfo, &'a SessionInfo), String> {
    let (machine, session) = found(live, of)?;
    if session.managed {
        Ok((machine, session))
    } else {
        Err(i18n::text("plugins-view-not-managed").into())
    }
}

/// Why the plugin `id` may not send to a session, when it may not.
pub(in crate::ui) fn may_not_send(live: &Live, id: &str) -> Option<String> {
    let info = live.machines.plugins.iter().find(|info| info.id == id);
    let may = info.is_some_and(|info| info.manifest.asks().iter().any(|asked| asked == "session.input"));
    (!may).then(|| {
        let name = info.map_or(id, |info| info.name());
        i18n::text_with("plugins-view-may-not-send", [("plugin", name.into())])
    })
}

struct Scrolled(ListState);

impl ListScroll for Scrolled {
    fn height(&self) -> f32 {
        f32::from(self.0.max_offset_for_scrollbar().y + self.0.viewport_bounds().size.height)
    }

    fn scrolled(&self) -> f32 {
        -f32::from(self.0.scroll_px_offset_for_scrollbar().y)
    }

    fn scroll_to(&self, to: f32) {
        self.0.set_offset_from_scrollbar(point(px(0.), px(-to)));
    }
}

/// `words`, `scale` times their standard size ([`Drawing::scale`]).
fn note(words: impl Into<SharedString>, scale: f32) -> Div {
    div().tw_text_xs_by(scale).text_color(MUTED_FG()).child(words.into())
}

/// What the person said, in a bubble on the right.
fn bubble(children: impl IntoIterator<Item = AnyElement>, scale: f32) -> Div {
    div().w_full().pl(relative(0.15)).flex().flex_col().items_end().child(
        div()
            .max_w_full()
            .flex()
            .flex_col()
            .gap(px(8.))
            .px(px(14.))
            .py(px(10.))
            .rounded(px(16.))
            .rounded_br(px(6.))
            .bg(alpha(PRIMARY(), 0x1a))
            .tw_text_sm_by(scale)
            .children(children),
    )
}

/// The name of the file at `path`.
fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

fn files(names: impl IntoIterator<Item = String>, scale: f32) -> Div {
    let names: Vec<_> = names.into_iter().collect();
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .child(icon("paperclip", 14., MUTED_FG()))
        .child(note(i18n::listed(names), scale).min_w_0())
}

impl Drawing {
    /// A box that says why what goes there is not shown.
    pub(super) fn not_shown(&self, why: impl Into<SharedString>) -> AnyElement {
        framed().w_full().child(note(why, self.scale)).into_any_element()
    }

    /// The session `named` by the parts of the view's conversation, by the id it goes on under (`/clear`): they name it by
    /// the old one until the view is drawn anew, which waits while its part is away.
    fn talks_with(&self, named: &SessionRef) -> SessionRef {
        let talk = self.kept.talk.borrow();
        talk.as_ref().map_or(named, |talk| &talk.session).clone()
    }

    /// The conversation of the node `id`.
    pub(super) fn transcript(self: &Rc<Self>, id: NodeId, session: &SessionRef, cx: &App) -> AnyElement {
        if self.tree.talk().is_none_or(|talk| talk.transcript != Some(id)) {
            return self.not_shown(i18n::text(ONLY_ONE));
        }
        let Some(live) = self.live(cx) else {
            return div().into_any_element();
        };
        let (machine, session) = match talkable(live, &self.talks_with(session)) {
            Ok(found) => found,
            Err(why) => return self.not_shown(why),
        };
        let mut talk = self.kept.talk.borrow_mut();
        let Some(talk) = talk.as_mut() else {
            return div().into_any_element();
        };
        let offline = (!machine.connected).then(|| machine.name.clone().into());
        talk.lay(shown_status(session), session.pending_inputs, offline, self.now);
        let tall = self.tall(id);
        if talk.transcript.loaded && talk.rows.is_empty() {
            return filling(framed(), tall)
                .w_full()
                .when(!tall, |b| b.h(px(HEIGHT)))
                .flex()
                .items_center()
                .justify_center()
                .child(note(i18n::text("conversation-empty"), self.scale))
                .into_any_element();
        }
        let of = self.clone();
        let rows = list(talk.list.clone(), move |i, _, cx| of.talk_row(id, i, cx)).size_full();
        let frame = div().size_full().child(rows);
        filling(div().id(self.id("transcript", id)), tall)
            .w_full()
            .when(!tall, |b| b.h(px(HEIGHT)))
            .rounded(px(RADIUS_LG))
            .border_1()
            .border_color(border())
            .overflow_hidden()
            // What is around it does not scroll with it.
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .child(list_scrollbars(
                self.id("transcript-bar", id),
                frame,
                Scrolled(talk.list.clone()),
            ))
            .into_any_element()
    }

    fn talk_row(self: &Rc<Self>, id: NodeId, i: usize, cx: &mut App) -> AnyElement {
        let talk = self.kept.talk.borrow();
        let Some((talk, row)) = (talk.as_ref()).and_then(|talk| Some((talk, *talk.rows.get(i)?))) else {
            return div().into_any_element();
        };
        let drawn = match row {
            Row::Older => match &talk.transcript.error {
                Some(why) => {
                    let again = div()
                        .id(self.id("read-again", id))
                        .cursor_pointer()
                        .underline()
                        .child(i18n::text("common-retry"));
                    note(
                        i18n::text_with("plugins-view-talk-unread", [("why", why.into())]),
                        self.scale,
                    )
                    .flex()
                    .flex_wrap()
                    .gap(px(8.))
                    .child(self.changes(again, ("again", id), || Act::ReadOn, cx))
                    .into_any_element()
                }
                None => {
                    if talk.transcript.loaded && talk.asked.is_none() && talk.online {
                        let act = self.act.clone();
                        cx.defer(move |cx| act(Act::ReadOn, cx));
                    }
                    note(i18n::text("common-loading"), self.scale).into_any_element()
                }
            },
            Row::Item(item) => self.talk_item(id, talk, &talk.items[item], cx),
            Row::Sent(at) => {
                let text = div().min_w_0().child(talk.sent[at].text.clone());
                bubble([text.into_any_element()], self.scale)
                    .opacity(0.6)
                    .into_any_element()
            }
            Row::State(status) => {
                let waits = status == SessionStatus::Waiting;
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(state_dot(
                        self.id("talk-state", id),
                        AMBER,
                        8.,
                        Ping::Pinging,
                        Some(&self.kept.moving),
                    ))
                    .child(note(
                        i18n::text(if waits {
                            "plugins-view-talk-waits"
                        } else {
                            "plugins-view-talk-works"
                        }),
                        self.scale,
                    ))
                    .into_any_element()
            }
            Row::Offline => {
                note(offline_said(talk.offline.as_deref().unwrap_or_default()), self.scale).into_any_element()
            }
        };
        let drawn = in_column(div().child(drawn)).debug_selector(move || format!("talk-row-{i}"));
        div()
            .w_full()
            .flex()
            .justify_center()
            .px(px(12.))
            .pb(px(12.))
            .when(i == 0, |row| row.pt(px(12.)))
            .child(drawn)
            .into_any_element()
    }

    fn talk_item(self: &Rc<Self>, id: NodeId, talk: &Talk, item: &Item, cx: &App) -> AnyElement {
        let entries = &talk.transcript.entries;
        match item {
            Item::Entry { entry, parts } => self.talk_entry(id, talk, *entry, parts, cx),
            Item::ToolRun { calls, error_count, .. } => {
                let key = talk.key(calls.first().map_or(0, |call| call.at.entry), "run");
                let open = talk.open.contains(&key);
                let latest = calls.last().map(|call| CallShown::of(call, entries, false));
                let title = div()
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .gap(px(8.))
                    .child(div().flex_none().child(i18n::text_with(
                        "conversation-tools",
                        [("count", i18n::plain(calls.len()))],
                    )))
                    .when_some(latest.filter(|_| !open), |title, latest| {
                        title.children(tool_label(&latest.name, &latest.summary))
                    })
                    .when(*error_count > 0, |title| {
                        title.child(
                            div()
                                .ml_auto()
                                .flex_none()
                                .text_color(DESTRUCTIVE())
                                .child(i18n::text_with(
                                    "conversation-tools-failed",
                                    [("count", i18n::plain(*error_count))],
                                )),
                        )
                    });
                let inside = open.then(|| {
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .children(calls.iter().map(|call| self.talk_call(id, talk, call, cx)))
                });
                self.talk_fold(id, key, title, inside, cx)
            }
            Item::Shell { entry, command, output } => {
                let printed = output
                    .as_ref()
                    .map(|output| format!("{}{}", output.stdout, output.stderr));
                let key = talk.key(*entry, "shell");
                let command = command.clone().unwrap_or_default();
                let text = div().font_family(MONO).min_w_0().child(format!("! {command}"));
                let printed = printed
                    .filter(|text| !text.trim().is_empty())
                    .map(|text| self.talk_text(id, &key, &text).into_any_element());
                bubble([text.into_any_element()].into_iter().chain(printed), self.scale).into_any_element()
            }
            Item::Compaction { .. } => {
                let line = || div().h(px(1.)).flex_1().bg(border());
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(line())
                    .child(note(i18n::text("conversation-summarized"), self.scale))
                    .child(line())
                    .into_any_element()
            }
        }
    }

    fn talk_entry(self: &Rc<Self>, id: NodeId, talk: &Talk, at: usize, parts: &[Shown], cx: &App) -> AnyElement {
        let entries = &talk.transcript.entries;
        let entry = &entries[at];
        if entry.unreadable {
            return note(i18n::text("conversation-unreadable"), self.scale).into_any_element();
        }
        if entry.interrupted {
            return note(i18n::text("conversation-interrupted"), self.scale)
                .text_color(rgb(AMBER_400))
                .into_any_element();
        }
        let system = entry.role == TranscriptRole::System;
        let shown = parts.iter().map(|part| match part {
            Shown::Said(block) => match &entry.blocks[*block] {
                TranscriptBlock::Text { text, .. } if system => div().min_w_0().child(text.clone()).into_any_element(),
                TranscriptBlock::Text { text, .. } if entry.role == TranscriptRole::Assistant => {
                    self.said(id, &talk.key(at, block), text, cx)
                }
                TranscriptBlock::Text { text, .. } => {
                    let parts = message_parts(text).into_iter().enumerate().map(|(i, part)| match part {
                        MessagePart::Text(text) => self.said(id, &talk.key(at, format!("{block}.{i}")), &text, cx),
                        MessagePart::Files(sent) => {
                            files(sent.iter().map(|file| file.name.to_owned()), self.scale).into_any_element()
                        }
                    });
                    div()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(8.))
                        .children(parts)
                        .into_any_element()
                }
                _ => image_mark(self.scale).into_any_element(),
            },
            Shown::Call(call) => self.talk_call(id, talk, call, cx),
            Shown::Sent { block, .. } => match &entry.blocks[*block] {
                TranscriptBlock::ToolUse { sent: Some(sent), .. } => div()
                    .flex()
                    .flex_col()
                    .gap(px(4.))
                    .child(files(
                        sent.files.iter().map(|file| file_name(&file.path).to_owned()),
                        self.scale,
                    ))
                    .children(sent.caption.clone())
                    .into_any_element(),
                _ => div().into_any_element(),
            },
            Shown::Result(block) => match &entry.blocks[*block] {
                TranscriptBlock::ToolResult { content, is_error, .. } => {
                    let key = talk.key(at, block);
                    let part = FoldPart::result(content, *is_error);
                    let title = div()
                        .min_w_0()
                        .truncate()
                        .when(*is_error, |title| title.text_color(DESTRUCTIVE()))
                        .child(part.label.clone());
                    let inside = (talk.open.contains(&key)).then(|| self.talk_text(id, &key, &part.text));
                    self.talk_fold(id, key, title, inside, cx)
                }
                _ => div().into_any_element(),
            },
        });
        let shown: Vec<_> = shown.collect();
        if by_person(entry) {
            return bubble(shown, self.scale).into_any_element();
        }
        div()
            .min_w_0()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(8.))
            .tw_text_sm_by(self.scale)
            .when(system, |said| {
                said.tw_text_xs_by(self.scale).italic().text_color(MUTED_FG())
            })
            .children(shown)
            .into_any_element()
    }

    /// `text`, kept by `key`, as an agent's reply draws it.
    fn said(&self, id: NodeId, key: &str, text: &str, cx: &App) -> AnyElement {
        let node = self.tree.state_key(id);
        let blocks = (self.kept).blocks_of((node.to_owned(), key.to_owned()), text, &self.act, cx);
        let key = format!("{node}-{key}");
        self.blocks_of(id, &key, &blocks, cx)
    }

    /// A tool call: what it worked on, on a line that opens on its input and its result.
    fn talk_call(self: &Rc<Self>, id: NodeId, talk: &Talk, call: &Call, cx: &App) -> AnyElement {
        let shown = CallShown::of(call, &talk.transcript.entries, false);
        let key = talk.key(call.at.entry, call.at.block);
        let title = div()
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .gap(px(8.))
            .children(tool_label(&shown.name, &shown.summary))
            .when(shown.is_error(), |title| {
                title.child(
                    div()
                        .ml_auto()
                        .flex_none()
                        .text_color(DESTRUCTIVE())
                        .child(i18n::text("conversation-tool-failed")),
                )
            });
        let inside = talk.open.contains(&key).then(|| {
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .children(shown.parts().iter().enumerate().map(|(i, part)| {
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.))
                        .child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .when(part.error, |label| label.text_color(DESTRUCTIVE()))
                                .child(part.label.clone()),
                        )
                        .child(self.talk_text(id, &format!("{key}.{i}"), &part.text))
                }))
        });
        self.talk_fold(id, key, title, inside, cx)
    }

    /// The text of a call, scrolled on its own.
    fn talk_text(&self, id: NodeId, key: &str, text: &str) -> Div {
        let name = self.id(&format!("talk-text-{key}"), id).to_string();
        div()
            .min_w_0()
            .child(fold_text(name, text, &self.kept.picks, self.scale))
    }

    /// A line that opens on `inside`, kept open by `key`.
    fn talk_fold(self: &Rc<Self>, id: NodeId, key: String, title: Div, inside: Option<Div>, cx: &App) -> AnyElement {
        let line = div()
            .id(self.id(&format!("fold-{key}"), id))
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(10.))
            .py(px(6.))
            .cursor_pointer()
            .hover_now(|line| line.text_color(FOREGROUND()))
            .child(icon(
                if inside.is_some() {
                    "chevron-down"
                } else {
                    "chevron-right"
                },
                14.,
                MUTED_FG(),
            ))
            .child(icon("wrench", 14., MUTED_FG()))
            .child(title);
        let what = format!("fold:{key}");
        div()
            .min_w_0()
            .w_full()
            .flex()
            .flex_col()
            .rounded(px(RADIUS_MD))
            .border_1()
            .border_color(border())
            .tw_text_xs_by(self.scale)
            .text_color(MUTED_FG())
            .child(self.changes(line, (what.as_str(), id), move || Act::OpenFold(key.clone()), cx))
            .children(inside.map(|inside| {
                div()
                    .min_w_0()
                    .p(px(10.))
                    .border_t_1()
                    .border_color(border())
                    .child(inside)
            }))
            .into_any_element()
    }

    /// The message box of the node `id`, as the session's own: Enter sends, and while the session works and nothing is
    /// written, its button stops it. With `pickers`, it has the buttons of the model and the effort level.
    pub(super) fn message_input(
        self: &Rc<Self>,
        id: NodeId,
        session: &SessionRef,
        pickers: bool,
        cx: &App,
    ) -> AnyElement {
        if self.tree.talk().is_none_or(|talk| talk.input != Some(id)) {
            return self.not_shown(i18n::text(ONLY_ONE));
        }
        let Some(live) = self.live(cx) else {
            return div().into_any_element();
        };
        let of = &self.talks_with(session);
        let (machine, session) = match talkable(live, of) {
            Ok(found) => found,
            Err(why) => return self.not_shown(why),
        };
        if let Some(why) = may_not_send(live, &self.plugin) {
            return self.not_shown(why);
        }
        let pickers = (self.root.as_ref()).filter(|_| pickers).and_then(|root| {
            let picks = root.read(cx).plugin_picks(of);
            pickers::pickers(
                machine,
                session,
                &picks,
                self.now,
                pickers::catalog_of(machine, session),
            )
        });
        let talk = self.kept.talk.borrow();
        let Some((talk, input)) = talk.as_ref().and_then(|talk| Some((talk, talk.input.clone()?))) else {
            return div().into_any_element();
        };
        let empty = input.read(cx).text().trim().is_empty();
        let stops = empty && shown_status(session) == SessionStatus::Busy;
        let usable = machine.connected && (stops || !empty);
        let button = div()
            .id(self.id("send", id))
            .debug_selector(|| "plugin-view-send".into())
            .flex_none()
            .size(px(32.))
            .mr(px(6.))
            .mb(px(4.))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(PRIMARY())
            .when_else(usable, |b| b.cursor_pointer(), |b| b.opacity(0.5))
            .child(icon(if stops { "square" } else { "arrow-up" }, 16., PRIMARY_FG()));
        let act = usable.then_some(move || if stops { Act::Interrupt } else { Act::Send });
        let button = self.keyed(button, ("send", id), super::BUTTON_KEYS, act, cx);
        let stop = self.kept.stops.stop(field_stop(self.tree.state_key(id)), cx);
        // It goes with the box, whose text keeps its size.
        let note = |words: String| note(words, 1.);
        // The conversation beside it says it, where there is one.
        let said_beside = self.tree.talk().is_some_and(|talk| talk.transcript.is_some());
        let line = match (machine.connected, session.pending_inputs) {
            (false, _) => (!said_beside).then(|| note(i18n::text("common-working-server-offline").into_owned())),
            (true, 0) => pickers.as_ref().and_then(|pickers| pickers.note.clone()).map(note),
            (true, waiting) => Some(note(i18n::text_with(
                "composer-waiting-to-send",
                [("count", i18n::plain(waiting))],
            ))),
        };
        let frame = div()
            .w_full()
            .flex()
            .rounded(px(RADIUS_XL))
            .border_1()
            .border_color(border())
            .bg(BACKGROUND());
        let message_box = match pickers {
            Some(pickers) => frame
                .flex_col()
                .child(stop.drawn(div().id(self.id("field", id))).w_full().child(input))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .pl(px(6.))
                        .children(self.pickers(id, &pickers, machine.connected, cx))
                        .child(div().flex_1())
                        .child(button),
                )
                .into_any_element(),
            None => stop
                .drawn(frame.id(self.id("field", id)))
                .items_end()
                .child(div().flex_1().min_w_0().child(input))
                .child(button)
                .into_any_element(),
        };
        let shown = in_column(div())
            .flex()
            .flex_col()
            .gap(px(6.))
            // The bubble has the gap under it itself, while it is there.
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(self.said_over(id, talk, cx))
                    .child(message_box),
            )
            .children(line);
        div()
            .min_w_0()
            .w_full()
            .flex()
            .justify_center()
            .child(shown)
            .into_any_element()
    }

    /// The buttons of the model and the effort level of the message box `id`, each with its list, which says what that of
    /// the app's own box does.
    fn pickers(self: &Rc<Self>, id: NodeId, pickers: &Pickers, usable: bool, cx: &App) -> Vec<AnyElement> {
        let mut buttons = Vec::new();
        if !pickers.models.is_empty() {
            let item = |choice: &model::Choice| {
                let line = Choice::Item {
                    label: choice.name.clone(),
                    hint: choice.note.clone(),
                    default: choice.default,
                    icon: None,
                    check: None,
                    danger: false,
                    enabled: true,
                    picked: choice.id == pickers.model,
                };
                (line, Some(pickers.pick_model(&choice.id)))
            };
            // The others are under the upper ones here, not in their place.
            let upper = pickers.models.iter().filter(|choice| choice.id != pickers::MORE);
            let others =
                (!pickers.more.is_empty()).then(|| (Choice::Heading(i18n::text("composer-model-others").into()), None));
            let lines = (upper.map(item))
                .chain(others)
                .chain(pickers.more.iter().map(item))
                .collect();
            let name = pickers.choice(&pickers.model).map(|choice| choice.name.clone());
            let label = name.unwrap_or_else(|| pickers.model.clone());
            buttons.push(self.picker_button(id, "model", (label, pickers.model_pending), lines, usable, cx));
        }
        if let Some(efforts) = &pickers.efforts {
            let lines = (efforts.levels.iter())
                .map(|level| {
                    let line = Choice::Item {
                        label: level.name.clone(),
                        hint: None,
                        default: false,
                        icon: None,
                        check: None,
                        danger: false,
                        enabled: true,
                        picked: Some(&level.id) == efforts.value.as_ref(),
                    };
                    (line, Some(pickers.pick_effort(level.id.clone())))
                })
                .collect();
            let level = efforts
                .levels
                .iter()
                .find(|level| Some(&level.id) == efforts.value.as_ref());
            let label = level.map_or_else(|| "effort".to_owned(), |level| level.name.clone());
            buttons.push(self.picker_button(id, "effort", (label, efforts.pending()), lines, usable, cx));
        }
        buttons
    }

    /// The button `what` of the message box `id`, called `label`, with a dot while what it says is `pending`: it opens
    /// `lines`, each with what it picks.
    fn picker_button(
        self: &Rc<Self>,
        id: NodeId,
        what: &'static str,
        (label, pending): (String, bool),
        lines: Vec<(Choice, Option<Pick>)>,
        usable: bool,
        cx: &App,
    ) -> AnyElement {
        let button = marked_button(self.id(what, id), String::new(), None, ButtonStyle::Ghost, usable)
            .min_h(px(EVEN))
            .child(div().min_w_0().truncate().child(label))
            .when(pending, |button| {
                button.child(div().flex_none().size(px(6.)).rounded_full().bg(PRIMARY()))
            })
            .child(icon("chevron-down", 14., MUTED_FG()));
        let (choices, picks): (Vec<_>, Vec<_>) = lines.into_iter().unzip();
        let opens = Opens {
            what,
            control: id,
            node: id,
            part: what,
            choices,
            at_end: false,
            wide: false,
            usable,
        };
        let pick = move |at: usize| (picks.get(at).cloned().flatten()).map_or(Act::CloseList, Act::Switch);
        self.opens(button, opens, pick, cx)
    }
}

impl Talk {
    /// What the part `which` of the entry `at` is kept by, however many entries are read before it.
    fn key(&self, at: usize, which: impl std::fmt::Display) -> String {
        format!("{}.{which}", self.transcript.start + at as u64)
    }
}

/// Whether the person said `entry`: the results of the agent's calls are the user's too, in the conversation.
fn by_person(entry: &TranscriptEntry) -> bool {
    let results = (entry.blocks.iter()).all(|block| matches!(block, TranscriptBlock::ToolResult { .. }));
    entry.role == TranscriptRole::User && !entry.is_sidechain && !results
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn talk() -> Talk {
        let mut talk = Talk::new(SessionRef {
            machine: "m".into(),
            session_id: "s".into(),
        });
        talk.reads = true;
        talk
    }

    fn page(start: usize, count: usize, total: usize) -> HubToClient {
        let entries: Vec<_> = (start..start + count)
            .map(|n| json!({"uuid": format!("e{n}"), "role": "assistant", "blocks": [{"type": "text", "text": "x"}]}))
            .collect();
        serde_json::from_value(json!({"type": "transcript.page", "machine": "m", "sessionId": "s",
            "entries": entries, "start": start, "total": total}))
        .unwrap()
    }

    fn before(asked: Option<ClientToHub>) -> Option<Option<u64>> {
        match asked? {
            ClientToHub::TranscriptGet { before, .. } => Some(before),
            _ => None,
        }
    }

    #[test]
    fn it_is_read_as_its_working_server_connects_and_again_after_it_was_away() {
        let mut talk = talk();
        assert_eq!(before(talk.follow(false)), None);
        assert_eq!(before(talk.follow(true)), Some(None));
        assert_eq!(before(talk.follow(true)), None, "one at a time");
        talk.take(&page(3, 2, 5), true);
        assert_eq!(before(talk.follow(true)), None);
        assert_eq!(before(talk.read_on()), Some(Some(3)));
        talk.take(&page(0, 3, 5), true);
        assert_eq!((talk.transcript.entries.len(), before(talk.read_on())), (5, None));
        talk.follow(false);
        assert_eq!(before(talk.follow(true)), Some(None));
    }

    #[test]
    fn a_page_another_screen_asked_for_is_not_taken_for_its_own() {
        let mut talk = talk();
        talk.follow(true);
        talk.take(&page(3, 2, 5), false);
        talk.read_on();
        // The latest, which the session's screen asked for.
        talk.take(&page(3, 2, 5), false);
        assert!(talk.waits());
        talk.take(&page(1, 2, 5), false);
        assert_eq!((talk.waits(), talk.transcript.start), (false, 1));
    }

    #[test]
    fn a_message_sent_shows_until_it_is_recorded() {
        let mut talk = talk();
        talk.follow(true);
        talk.take(&page(0, 1, 1), true);
        let n = talk.send("進めて".into(), 0.);
        let sent = |talk: &mut Talk, now: f64| {
            talk.lay(SessionStatus::Idle, 0, None, now);
            talk.rows.iter().filter(|row| matches!(row, Row::Sent(_))).count()
        };
        assert_eq!(sent(&mut talk, 0.), 1);
        let ok: CommandResult = serde_json::from_value(json!({"ok": true})).unwrap();
        assert_eq!(talk.answered(n, &ok, 0.), None);
        assert_eq!(sent(&mut talk, 1.), 1);
        let said = json!({"type": "transcript.append", "machine": "m", "sessionId": "s", "entries": [
            {"uuid": "u", "role": "user", "blocks": [{"type": "text", "text": "進めて"}]}]});
        talk.take(&serde_json::from_value(said).unwrap(), true);
        assert_eq!(sent(&mut talk, 2.), 0);

        let n = talk.send("/clear".into(), 0.);
        talk.answered(n, &ok, 10.);
        assert_eq!(sent(&mut talk, 20.), 1);
        assert_eq!(sent(&mut talk, 10. + TAKEN + 1.), 0, "a command is never recorded");
        let n = talk.send("だめ".into(), 0.);
        let refused: CommandResult = serde_json::from_value(json!({"ok": false, "error": "e"})).unwrap();
        assert_eq!(talk.answered(n, &refused, 0.).as_deref(), Some("だめ"));
        assert_eq!(talk.said, Some(("e".into(), true)));
    }
}
