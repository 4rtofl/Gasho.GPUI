// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! A card of an agent's reply, a turn to a card (4rtofl/Gasho.Epic#361), as
//! gasho-web's `ReplyCard` and `TurnCard` (`components/transcript.tsx`) draw it in easyui's AIResponse
//! (`components/ui/ai-response.tsx`): a header with the agent's mark, its name, the session's model and how the
//! turn goes; the rows of its answer; and buttons to copy the answer and to send the message again.
//!
//! A turn the agent works on, or one it said it waits to go on after, shows what it does in the conversation itself in
//! place of a card ([`working`], 4rtofl/Gasho.Epic#548); the card of a turn done has the agent's mark and no activity,
//! and the latest one the work that runs on in the background.
//!
//! What a card keeps of its own (gasho-web's state of each `ReplyCard`) is kept here by the card's key, for the session
//! open ([`Cards`]): which of its steps are open, whether it is sending its message again, and why that failed.

mod waiting;
mod working;

pub(super) use working::task_words;
#[cfg(feature = "canary")]
pub(super) use working::{list_heading, row_button};

use crate::ui::theme::{AMBER_TEXT, EMERALD_TEXT, alpha, rgb};
use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::time::Duration;

use egpui::ai_response::{AIResponse, AIResponseActions, AIResponseHeader, AIResponseStatus};
use gasho_gpui::i18n;
use gasho_gpui::markdown::js_space;
use gasho_gpui::reply_turns::{self, ReplyStatus, Step as TurnStep};
use gasho_gpui::state::{
    BackgroundTask, CLAUDE, ClientToHub, CommandResult, MachineInfo, SessionAwaiting, SessionInfo, SessionStatus,
    TranscriptBlock, TranscriptEntry, TurnTitle, agent_speaker, not_connected,
};
use gasho_gpui::transcript_group::{Call, CallState, Item, is_shell_input};
use gasho_gpui::turns;
use gasho_gpui::usage::now_ms;
use gasho_gpui::work_steps::{self, StepCall, WorkStep};
use gpui::{
    Animation, AnyElement, App, Bounds, ContentMask, Context, FontWeight, Hsla, Pixels, ScrollHandle, SharedString,
    TextRun, Transformation, Window, canvas, div, point, prelude::*, px, size,
};
use web_time::Instant;

use super::agent_activity::{self, Part, Status, Title};
use super::anim::{self, Motion, Slots, mix_oklab, motion_reduced};
use super::clock::Clock;
use super::conversation_pick::{Kind, TextPicks};
use super::detail::{self, CallShown, Files, Layout, chat_px, place, tool_summary};
use super::icons::icon;
use super::session_tabs::agent_mark_sized;
use super::stepper::StepperState;
use super::tab_stops::act;
use super::theme::*;
use super::tooltip;
use super::{Detail, Live, Pending, PendingState, Root, Screen, trial};

/// The window's width from which Tailwind's `sm:` holds.
pub(super) const WIDE: f32 = 640.;

/// How long a message sent again is waited for (`sendCommand`'s `160_000`).
const RESEND_WAIT: Duration = Duration::from_secs(160);

/// Why a message sent again is taken not to have been sent.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum NotSent {
    /// No answer came in [`RESEND_WAIT`]: it may have been sent all the same.
    NoAnswer,
    /// Nor before the connection to gasho-hub was lost.
    Lost,
    /// As gasho-hub says it.
    Said(String),
}

impl NotSent {
    fn text(&self) -> Cow<'_, str> {
        match self {
            Self::NoAnswer => i18n::text("common-no-reply"),
            Self::Lost => i18n::text("turns-reply-maybe-sent"),
            Self::Said(error) => error.into(),
        }
    }
}

/// What the cards of the open session say of it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct CardsOf {
    /// The session's model, named in the cards' headers (`modelLabel`).
    pub(super) model: Option<SharedString>,
    /// Who answers (`AGENT_SPEAKER`).
    pub(super) speaker: SharedString,
    /// The session's working server is connected: the latest card sends its message again (`onRegenerate`).
    pub(super) can_send: bool,
    /// The agent that answers, whose mark the cards' headers show.
    pub(super) agent: SharedString,
    /// What the latest turn shows of the session. What the agent does, in a turn in which it wrote its steps with
    /// set_steps, is those steps on the Stepper (`ReplyCards`' `steps`).
    pub(super) live: LiveTurn,
}

/// What the latest turn shows of the session (`LiveTurnInfo`): what the
/// agent waits for, and the work running in the background, which can be stopped from there.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct LiveTurn {
    /// The session waits for an answer: the activity of its turn at work says 確認待ち, and nothing of it turns.
    pub(super) asking: bool,
    pub(super) awaiting: Option<SessionAwaiting>,
    pub(super) background: Vec<BackgroundTask>,
    /// The session's working server is connected: the work in the background can be stopped.
    pub(super) connected: bool,
    /// The stop on its way: of a task by its id, or of all of them.
    pub(super) stopping: Option<Option<String>>,
    /// What the last stop said, and whether it failed.
    pub(super) stop_said: Option<(SharedString, bool)>,
    /// The session the work in the background is stopped in (its working server and id): a post's at its work, or none
    /// for the open session.
    pub(super) session: Option<(String, String)>,
    /// The sessions it handed work to (the trial feature orchestration): of none for a post's.
    pub(super) delegated: trial::Delegated,
}

/// Whether the conversation shows the work the open session runs in the background, in its latest turn
/// (`useBackgroundInConversation`): the list over the message box is not shown then,
/// so that the same work does not show in two places. `paged`: the conversation shows a turn at a time, the latest one
/// on its page.
pub(super) fn background_in_conversation(live: &Live, paged: bool) -> bool {
    let shown = || {
        if paged {
            live.latest_page_in_card()
        } else {
            (live.detail.as_ref()).is_some_and(|detail| detail::latest_turn_shown(detail, Layout::of(live)))
        }
    };
    live.open_session()
        .is_some_and(|(_, session)| !session.background.is_empty() || trial::subtasks_at_work(live) > 0)
        && cards_of(live).is_some()
        && shown()
}

/// The model a card says `session` runs: "Opus 5.5 CVP" while it runs in the Cyber Verification Program on an Opus, a
/// Sonnet or a Mythos (the Beta feature cvp-model-label).
pub(super) fn model_of(session: &SessionInfo) -> Option<SharedString> {
    let name = reply_turns::model_label(session.model.as_deref())?;
    let cvp = reply_turns::session_cvp(session, gasho_gpui::trial::CVP_MODEL_LABEL);
    Some(reply_turns::cvp_model_label(name, cvp).into())
}

/// What the cards of the open session say.
pub(super) fn cards_of(live: &Live) -> Option<CardsOf> {
    let (machine, session) = live.open_session()?;
    let detail = live.detail.as_ref()?;
    Some(CardsOf {
        model: model_of(session),
        speaker: SharedString::from(agent_speaker(session.agent()).to_owned()),
        can_send: machine.connected,
        agent: SharedString::from(session.agent().to_owned()),
        live: LiveTurn {
            asking: session.status == SessionStatus::Waiting,
            awaiting: session.awaiting.clone(),
            background: session.background.clone(),
            connected: machine.connected,
            stopping: detail.stopping.as_ref().map(|(_, task)| task.clone()),
            stop_said: detail.stop_said.clone(),
            session: None,
            delegated: trial::delegated(live),
        },
    })
}

/// What the card of a post says of the session `session` it is at work in (gasho-web's `RunPost`'s `cards`): Claude
/// answers, with the session's model; the work it runs in the background is stopped in it, from the screen of the
/// conversation open (`detail`).
pub(super) fn cards_of_post(machine: &MachineInfo, session: &SessionInfo, detail: &Detail) -> CardsOf {
    CardsOf {
        model: model_of(session),
        speaker: SharedString::from(agent_speaker(CLAUDE).to_owned()),
        can_send: false,
        agent: SharedString::from(CLAUDE),
        live: LiveTurn {
            asking: session.status == SessionStatus::Waiting,
            awaiting: session.awaiting.clone(),
            background: session.background.clone(),
            connected: machine.connected,
            stopping: detail.stopping.as_ref().map(|(_, task)| task.clone()),
            stop_said: detail.stop_said.clone(),
            session: Some((machine.id.clone(), session.session_id.clone())),
            delegated: trial::Delegated::default(),
        },
    }
}

/// What a card keeps of its own, by its key.
#[derive(Debug, Default)]
struct CardState {
    /// Its steps open, by their keys, and when the others were last closed.
    steps_open: HashSet<String>,
    steps_closed: HashMap<String, Instant>,
    /// Its message is sent again, until it is answered.
    sending: bool,
    /// Why its message could not be sent again.
    error: Option<String>,
    /// While the agent works on its turn: the steps before the latest show (「ほか N 件の作業」 was pressed), and what it
    /// wrote while it waits is open.
    peek_all: bool,
    told_open: bool,
    /// While the agent works on its turn, the Stepper of the steps it wrote.
    stepper: StepperState,
    /// While the agent waits, the line over the card opened the list of the steps beside it (where the pages' box is
    /// narrow).
    steps_line_open: bool,
}

/// What the cards of the session open keep of their own, by their keys.
#[derive(Debug, Default)]
pub(super) struct Cards {
    /// Taken as the cards are drawn: a card's activity opens and closes with its turn's generation as it is drawn.
    states: RefCell<HashMap<String, CardState>>,
    /// Goes up with each change a press or an answer makes: the conversation is drawn again for it.
    version: u64,
}

impl Cards {
    pub(super) fn version(&self) -> u64 {
        self.version
    }

    /// Whether the card `key` is as it is at first: nothing in it was opened or closed, and nothing is sent from it.
    pub(super) fn untouched(&self, key: &str) -> bool {
        (self.states.borrow().get(key)).is_none_or(|state| {
            state.steps_open.is_empty()
                && state.steps_closed.is_empty()
                && !state.sending
                && state.error.is_none()
                && !state.peek_all
                && !state.told_open
                && !state.steps_line_open
        })
    }

    /// The card `key`'s state, changed by `change`, which the conversation is drawn again for.
    fn change<T>(&mut self, key: &str, change: impl FnOnce(&mut CardState) -> T) -> T {
        self.version += 1;
        change(self.states.get_mut().entry(key.to_owned()).or_default())
    }
}

/// How long the timeline and a step's parts take to close: they are drawn until then.
fn closing_time() -> Duration {
    agent_activity::SPRING.settle_time(1.) + Duration::from_millis(50)
}

/// A turn of the conversation, or a page's, for its card.
pub(super) struct Turn<'a> {
    /// What its card is known by: the number of its first entry in the whole conversation (a page's: `page-` and its
    /// turn's index).
    pub(super) key: String,
    /// What it is made of, the entries, and the number of the first of those in the whole conversation.
    pub(super) of: Of<'a>,
    pub(super) entries: &'a [TranscriptEntry],
    pub(super) start: u64,
    /// The message it answers.
    pub(super) prompt: Option<&'a TranscriptEntry>,
    /// It is the latest turn, and the session is at its work (`working`): it is being generated.
    pub(super) latest: bool,
    pub(super) at_work: bool,
    /// What the header says in place of the status's own words, and at its right (a page's state, and when it ended).
    pub(super) label: Option<Cow<'static, str>>,
    pub(super) timestamp: Option<String>,
    /// The heading under the header (a page's).
    pub(super) title: Option<&'a TurnTitle>,
    /// The steps it goes on with from the turns before it (the latest turn's).
    pub(super) carried: Option<Vec<WorkStep<WorkCall<'a>>>>,
    /// The steps its card shows beside it while the agent waits to go on (the latest page's, [`Turn::waiting_steps`]).
    pub(super) waiting: Option<Vec<WorkStep<WorkCall<'a>>>>,
}

/// A tool call as the steps of the agent's work take it: its tool, its input, and how
/// it went in the conversation loaded.
#[derive(Clone, Copy, Debug)]
pub(super) struct WorkCall<'a> {
    pub(super) name: &'a str,
    pub(super) input: &'a str,
    pub(super) summary: Option<&'a str>,
    pub(super) state: CallState,
}

impl<'a> WorkCall<'a> {
    pub(super) fn of(call: &Call, entries: &'a [TranscriptEntry], at_work: bool) -> Self {
        let shown = call_of(call, entries);
        Self {
            name: shown.name,
            input: shown.input,
            summary: shown.summary,
            state: call.state(at_work),
        }
    }

    /// A call of a turn before the latest, as its result says among `results` (whether it is an error, by the id of the
    /// call); without one, it has stopped.
    fn carried(call: &Call, entries: &'a [TranscriptEntry], results: &HashMap<&str, bool>) -> Self {
        let shown = call_of(call, entries);
        let state = match shown.id.and_then(|id| results.get(id)) {
            Some(true) => CallState::Error,
            Some(false) => CallState::Success,
            None => CallState::Stopped,
        };
        Self {
            name: shown.name,
            input: shown.input,
            summary: shown.summary,
            state,
        }
    }
}

impl StepCall for WorkCall<'_> {
    fn name(&self) -> &str {
        self.name
    }

    fn input(&self) -> &str {
        self.input
    }

    fn refused(&self) -> bool {
        self.state == CallState::Error
    }
}

/// How many turns before the latest one its steps are carried from, at most (a chain of waits; `CARRIED_TURNS`,
/// `CARRIED_PAGES`).
pub(super) const CARRIED: usize = 8;

/// The steps the latest turn goes on with (`carriedInto`): those of the turns before it,
/// oldest first (each its steps and the entries they index), when the one just before waited with steps not done.
/// Their calls are as their results among `results` say (the entries of the turns before and of the latest one, where
/// a call's result may come in a later page than the call, gasho-web's `toolResultsOf` with `before`,
/// 4rtofl/Gasho.Epic#1005); one without its result has stopped, as it is not one of the latest turn's.
pub(super) fn carried<'a>(
    turns: impl IntoIterator<Item = (Vec<TurnStep>, &'a [TranscriptEntry])>,
    results: &[&[TranscriptEntry]],
) -> Option<Vec<WorkStep<WorkCall<'a>>>> {
    let results: HashMap<&str, bool> = (results.iter().copied().flatten())
        .flat_map(|entry| entry.blocks.iter())
        .filter_map(|block| match block {
            TranscriptBlock::ToolResult {
                tool_use_id: Some(id),
                is_error,
                ..
            } => Some((id.as_str(), *is_error)),
            _ => None,
        })
        .collect();
    let calls: Vec<Vec<WorkCall<'a>>> = turns
        .into_iter()
        .map(|(steps, entries)| {
            (steps.iter())
                .filter_map(|step| match step {
                    TurnStep::Call(call) => Some(WorkCall::carried(call, entries, &results)),
                    TurnStep::Said(_) => None,
                })
                .collect()
        })
        .collect();
    work_steps::carried_into(calls.iter().map(Vec::as_slice))
}

/// What a card's turn is made of.
pub(super) enum Of<'a> {
    /// A turn of the conversation: its items, which index `entries`.
    Items(&'a [Item]),
    /// A page (`PageReplyCard`): `entries` whole, but `answers` (Claude's answers before a Stop hook kept it going),
    /// which its body shows whole once it is done.
    Page { answers: &'a [usize] },
}

impl<'a> Turn<'a> {
    fn generating(&self) -> bool {
        self.latest && self.at_work
    }

    /// How the turn goes (`TurnCardOf`'s and `PageReplyCard`'s `replyStatus`).
    fn status(&self) -> ReplyStatus {
        match self.of {
            Of::Items(items) => {
                reply_turns::reply_status(reply_turns::turn_entries(items, self.entries), self.generating())
            }
            Of::Page { .. } => reply_turns::reply_status(self.entries, self.generating()),
        }
    }

    /// Its steps (`replySteps`, `pageSteps`). `trailing`: Claude's texts after its last call too (while it works). A
    /// page's answers are steps only then.
    fn steps(&self, trailing: bool) -> Vec<TurnStep> {
        match self.of {
            Of::Items(items) => reply_turns::reply_steps(items, self.entries, trailing),
            Of::Page { answers } => {
                reply_turns::page_steps(self.entries, if trailing { &[] } else { answers }, trailing)
            }
        }
    }

    #[cfg(feature = "canary")]
    fn has_subtask_calls(&self, include_collect: bool) -> bool {
        use gasho_gpui::trial::orchestration::subtasks;
        let matches_name = |name: &str| {
            name == "call_mcp_tool"
                || subtasks::is_delegate(name, None)
                || (include_collect && subtasks::is_collect(name, None))
        };
        let entry_has = |entry: &TranscriptEntry| {
            entry.blocks.iter().any(|block| match block {
                TranscriptBlock::ToolUse { name, .. } => matches_name(name),
                _ => false,
            })
        };
        match self.of {
            Of::Items(items) => items.iter().any(|item| match item {
                Item::Entry { entry, .. } => entry_has(&self.entries[*entry]),
                Item::ToolRun {
                    calls,
                    is_sidechain: false,
                    ..
                } => calls.iter().any(|call| {
                    let shown = call_of(call, self.entries);
                    matches_name(shown.name)
                }),
                _ => false,
            }),
            Of::Page { .. } => self.entries.iter().any(entry_has),
        }
    }

    /// Results of non-error `orchestration_delegate` calls in this turn.
    #[cfg(feature = "canary")]
    pub(super) fn delegated_answers(&self) -> Vec<&'a str> {
        use gasho_gpui::trial::orchestration::subtasks;
        if !self.has_subtask_calls(false) {
            return Vec::new();
        }
        let mut out = Vec::new();
        for step in self.steps(true) {
            let TurnStep::Call(call) = step else {
                continue;
            };
            if call.is_error {
                continue;
            }
            let shown = call_of(&call, self.entries);
            if !subtasks::is_delegate(shown.name, shown.summary) {
                continue;
            }
            if let Some(at) = call.result
                && let TranscriptBlock::ToolResult { content, .. } = &self.entries[at.entry].blocks[at.block]
            {
                out.push(content.as_str());
            }
        }
        out
    }

    /// Results of non-error `orchestration_delegate` and `orchestration_collect` calls in a single `steps(true)` pass.
    #[cfg(feature = "canary")]
    pub(super) fn subtask_answers(&self) -> (Vec<&'a str>, Vec<&'a str>) {
        use gasho_gpui::trial::orchestration::subtasks;
        if !self.has_subtask_calls(true) {
            return (Vec::new(), Vec::new());
        }
        let mut handed_out = Vec::new();
        let mut taken = Vec::new();
        for step in self.steps(true) {
            let TurnStep::Call(call) = step else {
                continue;
            };
            if call.is_error {
                continue;
            }
            let shown = call_of(&call, self.entries);
            let delegate = subtasks::is_delegate(shown.name, shown.summary);
            let collect = !delegate && subtasks::is_collect(shown.name, shown.summary);
            if !delegate && !collect {
                continue;
            }
            if let Some(at) = call.result
                && let TranscriptBlock::ToolResult { content, .. } = &self.entries[at.entry].blocks[at.block]
            {
                if delegate {
                    handed_out.push(content.as_str());
                } else {
                    taken.push(content.as_str());
                }
            }
        }
        (handed_out, taken)
    }

    /// Whether it shows what the agent does in place of its card (`showsWorking`): while the agent works on it, or once
    /// it is over but the agent said it waits to go on, unless its card shows the steps beside it then
    /// ([`Self::waiting`]). A turn stopped or failed shows its card.
    pub(super) fn shows_working(&self, cards: &CardsOf) -> bool {
        match self.status() {
            ReplyStatus::Generating => true,
            ReplyStatus::Complete => self.latest && cards.live.awaiting.is_some() && self.waiting.is_none(),
            ReplyStatus::Cancelled | ReplyStatus::Error => false,
        }
    }

    /// The steps a page's card shows beside it once the turn is over while the agent waits to go on (`waitsWithSteps`,
    /// `waitingSteps`, 4rtofl/Gasho.Epic#734): those of the page's calls over the steps it goes on with
    /// ([`Self::carried`]), when some are not done. None for a turn of the conversation shown whole.
    pub(super) fn waiting_steps(&self, cards: &CardsOf) -> Option<Vec<WorkStep<WorkCall<'a>>>> {
        let waits = matches!(self.of, Of::Page { .. })
            && self.latest
            && cards.live.awaiting.is_some()
            && self.status() == ReplyStatus::Complete;
        if !waits {
            return None;
        }
        let calls: Vec<WorkCall<'a>> = (reply_turns::page_steps(self.entries, &[], true).iter())
            .filter_map(|step| match step {
                TurnStep::Call(call) => Some(WorkCall::of(call, self.entries, self.at_work)),
                TurnStep::Said(_) => None,
            })
            .collect();
        work_steps::waiting_steps(&calls, self.carried.as_deref())
    }
    /// The entries it copies Claude's texts of (`entriesOf`, a page's entries), by their numbers in the whole
    /// conversation.
    fn numbers(&self) -> Vec<u64> {
        match self.of {
            Of::Items(items) => items
                .iter()
                .filter_map(|item| match item {
                    Item::Entry { entry, .. } => Some(self.start + *entry as u64),
                    _ => None,
                })
                .collect(),
            Of::Page { .. } => (self.start..).take(self.entries.len()).collect(),
        }
    }
}

/// What a card is drawn with besides its turn.
pub(super) struct Drawn<'a> {
    pub(super) cards: &'a CardsOf,
    pub(super) state: &'a Cards,
    /// The window is at least 640px wide (`sm:`).
    pub(super) wide: bool,
    pub(super) layer: Option<&'a Slots>,
    pub(super) scale: f32,
    /// The time it is drawn at, for how long the work in the background has run.
    pub(super) clock: &'a Clock,
    /// The session open, and how its rows are drawn: for what the agent wrote while it waits.
    pub(super) detail: &'a Detail,
    pub(super) files: Files,
    /// The pages' box, by which the steps beside a page's card are laid out (none for the conversation shown whole).
    pub(super) pages: Option<PagesBox<'a>>,
    /// What the plugins put at the end of the latest reply's card (none for a card out of the session open).
    pub(super) ends: Option<&'a super::trial::ConversationEnds>,
}

impl Drawn<'_> {
    /// What the plugins put at the end of `turn`'s card: of the latest alone, while there is something in it.
    fn end_of(&self, turn: &Turn<'_>, cx: &Context<Root>) -> Option<gpui::Div> {
        let apart = |end: gpui::Div| end.mt_2().pt_3().border_t_1().border_color(border_60());
        super::trial::reply_card_end(self.ends.filter(|_| turn.latest)?, apart, cx)
    }
}

/// The box the pages scroll in (gasho-web's `@container/chat`): how wide it is decides where the steps beside a card
/// are, and they stick to its top.
#[derive(Clone, Copy)]
pub(super) struct PagesBox<'a> {
    pub(super) scroll: &'a ScrollHandle,
    /// How far it goes on under the message box (`--under-chat-box`).
    pub(super) under: f32,
}

/// A turn's card (`TurnCard`): its header, `body` (the rows of its answer), and its buttons; what the agent does in
/// place of it while it works ([`Turn::shows_working`]).
pub(super) fn render(turn: &Turn<'_>, body: Vec<AnyElement>, drawn: &Drawn<'_>, cx: &Context<Root>) -> AnyElement {
    let body = trial::with_delegated(turn, body, drawn, cx);
    if turn.shows_working(drawn.cards) {
        return working::render(turn, body, &drawn.cards.live, drawn, cx);
    }
    let status = turn.status();
    let key = &turn.key;
    let (sending, error) = {
        let mut states = drawn.state.states.borrow_mut();
        let state = states.entry(key.clone()).or_default();
        (state.sending, state.error.clone())
    };
    let shown = if sending { ReplyStatus::Generating } else { status };
    let prompt = (turn.latest && drawn.cards.can_send && status != ReplyStatus::Generating)
        .then(|| turn.prompt.and_then(reply_turns::prompt_text))
        .flatten();
    let scale = drawn.scale;
    // While the agent waits with steps not done, the steps beside the card (`CardWithSteps`), and its header says since
    // when it works and not when the turn ended.
    let waiting = (turn.waiting.as_deref()).zip(drawn.cards.live.awaiting.as_ref());
    // `statusLabel ?? STATUS_LABELS[status]`.
    let label: SharedString = match waiting {
        Some((_, awaiting)) => waiting::label(awaiting, drawn.clock).into(),
        None => (turn.label.clone()).unwrap_or_else(|| status_label(shown)).into(),
    };
    let ai_status = match shown {
        ReplyStatus::Generating => AIResponseStatus::Generating,
        ReplyStatus::Complete => AIResponseStatus::Complete,
        ReplyStatus::Error => AIResponseStatus::Error,
        ReplyStatus::Cancelled => AIResponseStatus::Cancelled,
    };
    let mut header = AIResponseHeader::new()
        .title(drawn.cards.speaker.clone())
        .state(state(turn, shown, label, drawn, cx));
    if let Some(at) = turn.timestamp.clone().filter(|_| waiting.is_none()) {
        header = header.timestamp(at).timestamp_always(true);
    }
    // `icon ?? <Orb />`: the agent's mark (`size-[18px]`). An agent this app has no mark for has none.
    let header = match agent_mark_sized(
        SharedString::from(format!("reply-agent-{key}")),
        &drawn.cards.agent,
        ORB,
    ) {
        Some(mark) => header.icon(mark.debug_selector(|| "reply-agent".into())),
        None => header.without_icon(),
    };

    let numbers = turn.numbers();
    let root = cx.entity();
    let at = trial::Conversation::now();
    let mut card = AIResponse::new(SharedString::from(format!("reply-card-{key}")))
        .status(ai_status)
        .model_name(drawn.cards.model.clone().unwrap_or_default())
        .animated(!motion_reduced(cx))
        .copy_text_with(move |cx| {
            at.detail(root.read(cx))
                .map_or_else(String::new, |detail| detail.reply_text(&numbers))
        })
        .selectors(|s| {
            s.root = Some("reply-card".into());
            s.title = Some("reply-card-speaker".into());
            s.model = Some("reply-card-model".into());
            s.timestamp = Some("reply-card-time".into());
            s.copy = Some("reply-copy".into());
            s.regenerate = Some("reply-regenerate".into());
        })
        .colors(|c| {
            c.background = SURFACE().into();
            c.text = alpha(FOREGROUND(), 0xe6).into();
            c.strong = FOREGROUND().into();
            c.muted = MUTED_FG().into();
            // `ring-1 ring-border`.
            c.ring = border().into();
            c.shadow = Vec::new();
            c.copied = rgb(EMERALD_TEXT).into();
            c.button_hover_background = SURFACE_HOVER().into();
            c.button_text = MUTED_FG().into();
            c.button_hover_text = FOREGROUND().into();
            c.button_active_text = FOREGROUND().into();
            c.focus_ring = RING().into();
        })
        .metrics(move |m| {
            m.radius = CARD_RADIUS;
            m.padding = 24.;
            m.padding_narrow = 16.;
            m.wide_from = WIDE;
            m.line_height = None;
            m.title_size = 13. * scale;
            m.title_tracking = 0.;
            m.badge_size = 12. * scale;
            m.badge_gpui_text = true;
            m.state_size = 12. * scale;
            m.button_radius = Some(RADIUS_LG);
        })
        .child(header);
    if let Some(title) = turn.title {
        card = card.child(heading(key, title, &drawn.detail.text_picks, scale).into_any_element());
    }
    if !body.is_empty() {
        card = card.child(
            div()
                .debug_selector(|| "reply-card-body".into())
                .mt_3()
                .flex()
                .flex_col()
                .gap_4()
                .children(body)
                .into_any_element(),
        );
    }
    // The work that runs on once the turn is done, in the latest card (`still`).
    let still = (turn.latest && status != ReplyStatus::Generating)
        .then(|| {
            let title = i18n::text("turns-background-still");
            working::background_list(&turn.key, &drawn.cards.live, title, drawn, cx)
        })
        .flatten();
    if let Some(list) = still {
        card = card.child(div().mt_3().child(list).into_any_element());
    }

    let stops = &drawn.detail.stops;
    let copy_stop = stops.stop(format!("reply-copy-{key}"), cx);
    let regenerate_stop = stops.stop(format!("reply-regenerate-{key}"), cx);
    let layer = drawn.layer.cloned();
    let spinner_id = SharedString::from(format!("reply-retry-{key}"));
    card = card.child(
        AIResponseActions::new()
            .feedback(false)
            .focus_outline(false)
            .copy_focus_handle(&copy_stop.focus)
            .copy_scroll_handle(copy_stop.scroll())
            .copy_tooltip(tooltip::text(i18n::text("common-copy")))
            .copy_icon(|copied, side, press, color| {
                // Drawn whole and shrunk by a transformation, as `pressed_icon` does: drawn smaller, its lines would
                // be thinner.
                icon(if copied { "code-check" } else { "code-copy" }, f32::from(side), color)
                    .with_transformation(Transformation::scale(size(press, press)))
                    .into_any_element()
            })
            .regenerate_focus_handle(&regenerate_stop.focus)
            .regenerate_scroll_handle(regenerate_stop.scroll())
            .regenerate_tooltip(tooltip::text(i18n::text("turns-reply-regenerate")))
            .regenerate_icon(move |busy, side, press, color| {
                if busy {
                    // egpui dims the button as a whole while it is busy, which is the `alpha(MUTED_FG(), 0x4d)` the
                    // spinner was drawn in.
                    place(
                        anim::spinner(spinner_id.clone(), "reply-retry", f32::from(side), color),
                        layer.as_ref(),
                    )
                } else {
                    icon("reply-retry", f32::from(side), color)
                        .with_transformation(Transformation::scale(size(press, press)))
                        .into_any_element()
                }
            }),
    );
    if let Some(text) = prompt {
        let card_key = key.clone();
        card = card.on_regenerate(act(cx, move |this, _, cx| this.regenerate(&card_key, text.clone(), cx)));
    }
    // Why the message could not be sent again, under the buttons.
    if let Some(error) = error {
        card = card.child(
            div()
                .debug_selector(|| "reply-card-error".into())
                .mt_1()
                .tw_text_xs_by(scale)
                .text_color(DESTRUCTIVE())
                .child(i18n::text_with(
                    "turns-reply-not-regenerated",
                    [("error", error.into())],
                ))
                .into_any_element(),
        );
    }
    if let Some(end) = drawn.end_of(turn, cx) {
        card = card.child(end.into_any_element());
    }
    match waiting {
        Some((steps, awaiting)) => waiting::card_with_steps(turn, steps, awaiting, card.into_any_element(), drawn, cx),
        None => card.into_any_element(),
    }
}

/// `rounded-[20px]`.
const CARD_RADIUS: f32 = 20.;

/// The steps of a turn from the `from`th on, as its activity shows them: what they show open is made only while they are
/// open or closing.
fn activity_steps(
    turn: &Turn<'_>,
    steps: &[TurnStep],
    statuses: &[Status],
    from: usize,
    state: &CardState,
) -> Vec<agent_activity::Step> {
    steps
        .iter()
        .zip(statuses)
        .skip(from)
        .map(|(step, &status)| {
            let key = step_key(step, turn.start);
            let open = state.steps_open.contains(&key);
            let parts = (open || state.steps_closed.contains_key(&key)).then(|| step_parts(step, turn.entries));
            agent_activity::Step {
                status,
                title: step_title(step, turn.entries),
                open,
                parts,
                key,
            }
        })
        .collect()
}

/// What a step is known by: the number of its block's entry in the whole conversation, and the block's index.
fn step_key(step: &TurnStep, start: u64) -> String {
    let at = match step {
        TurnStep::Said(at) => *at,
        TurnStep::Call(call) => call.at,
    };
    format!("{}-{}", start + at.entry as u64, at.block)
}

/// How a step went (`activityOf`): what the agent said on the way is done; a call is as its result says.
fn step_status(step: &TurnStep, at_work: bool) -> Status {
    match step {
        TurnStep::Said(_) => Status::Success,
        TurnStep::Call(call) => match call.state(at_work) {
            CallState::Running => Status::Running,
            CallState::Success => Status::Success,
            CallState::Error => Status::Error,
            CallState::Stopped => Status::Cancelled,
        },
    }
}

/// The text of the block at a step said.
fn said_text<'a>(step: &TurnStep, entries: &'a [TranscriptEntry]) -> &'a str {
    match step {
        TurnStep::Said(at) => match &entries[at.entry].blocks[at.block] {
            TranscriptBlock::Text { text, .. } => text,
            _ => "",
        },
        TurnStep::Call(_) => "",
    }
}

/// The first line of a text, for a step's title (`firstLine`): its leading `#`s and the spaces after them left out.
fn first_line(text: &str) -> &str {
    let line = text.trim_matches(js_space).split('\n').next().unwrap_or("");
    match line.trim_start_matches('#') {
        rest if rest.len() < line.len() => rest.trim_start_matches(js_space),
        _ => line,
    }
}

/// A call's id, its tool and its input, as the conversation has them.
#[derive(Default)]
struct CallOf<'a> {
    id: Option<&'a str>,
    name: &'a str,
    input: &'a str,
    summary: Option<&'a str>,
}

fn call_of<'a>(call: &Call, entries: &'a [TranscriptEntry]) -> CallOf<'a> {
    match &entries[call.at.entry].blocks[call.at.block] {
        TranscriptBlock::ToolUse {
            id,
            name,
            input,
            summary,
            ..
        } => CallOf {
            id: id.as_deref(),
            name,
            input,
            summary: summary.as_deref(),
        },
        _ => CallOf::default(),
    }
}

/// What a step says on its line: the first line of what was said, a skill and its arguments, or a tool and what it
/// worked on.
fn step_title(step: &TurnStep, entries: &[TranscriptEntry]) -> Title {
    match step {
        TurnStep::Said(_) => Title::Said(first_line(said_text(step, entries)).to_owned()),
        TurnStep::Call(call) => {
            let call = call_of(call, entries);
            if let Some(said) = turns::plan_line(call.name) {
                return Title::Said(said.into());
            }
            match turns::skill_line(call.name, call.input) {
                Some(line) => Title::Skill(line),
                None => Title::Call {
                    name: call.name.to_owned(),
                    summary: call
                        .summary
                        .map_or_else(|| tool_summary(call.input).into_owned(), str::to_owned),
                },
            }
        }
    }
}

/// What a step shows open (`details`): what was said on the way; or a call's input and its result, a skill's arguments
/// and that it began (`callParts` with `skills`).
fn step_parts(step: &TurnStep, entries: &[TranscriptEntry]) -> Vec<Part> {
    match step {
        TurnStep::Said(_) => vec![Part {
            label: i18n::text("turns-step-said").into(),
            text: said_text(step, entries).to_owned(),
            error: false,
        }],
        TurnStep::Call(call) => (CallShown::of(call, entries, true).parts().into_iter())
            .map(|part| Part {
                label: part.label,
                text: part.text.into_owned(),
                error: part.error,
            })
            .collect(),
    }
}

/// What the header says of how the turn goes, at its right before the time: the pulse and the shimmer while it is
/// generated, or its state in words (`label`).
fn state(
    turn: &Turn<'_>,
    status: ReplyStatus,
    label: SharedString,
    drawn: &Drawn<'_>,
    cx: &Context<Root>,
) -> AnyElement {
    let key = turn.key.as_str();
    let reduced = motion_reduced(cx);
    let words = match status {
        ReplyStatus::Generating => div()
            .flex()
            .items_center()
            .gap(px(6.))
            .child(place(
                // `animate-pulse`, which goes on where the OS asks for less motion.
                anim::pulse(SharedString::from(format!("reply-pulse-{key}")), 1., || {
                    div().size(px(6.)).rounded_full().bg(rgb(EMERALD))
                }),
                drawn.layer,
            ))
            .child(shimmer(
                SharedString::from(format!("reply-shimmer-{key}")),
                label,
                reduced,
                drawn.layer,
            )),
        ReplyStatus::Error => div().text_color(DESTRUCTIVE()).child(label),
        ReplyStatus::Cancelled => div().text_color(rgb(AMBER_TEXT)).child(label),
        ReplyStatus::Complete => div().child(label),
    };
    words.debug_selector(|| "reply-card-status".into()).into_any_element()
}

/// What the header says of how the turn goes (`STATUS_LABELS`).
/// A page's heading in its card (`CardHeading`, `mt-2.5 text-[18px] leading-snug font-semibold`): ✦ before a heading
/// Haiku made (`mr-1.5 text-[0.7em]`).
fn heading(key: &str, title: &TurnTitle, picks: &TextPicks, scale: f32) -> impl IntoElement + use<> {
    div()
        .debug_selector(|| "reply-card-heading".into())
        .mt(px(10.))
        .flex()
        .items_baseline()
        .gap(px(6.))
        .text_size(chat_px(18., scale))
        .line_height(gpui::relative(1.375))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(FOREGROUND())
        .when(title.by == "haiku", |b| {
            b.child(
                div()
                    .id(SharedString::from(format!("reply-haiku-{key}")))
                    .flex_none()
                    .text_size(chat_px(18. * 0.7, scale))
                    .text_color(MUTED_FG())
                    .tooltip(tooltip::text(i18n::text("turns-reply-haiku")))
                    .child("✦"),
            )
        })
        .child(
            div()
                .min_w_0()
                .child(picks.text_in(Kind::Block, format!("reply-heading-{key}"), title.text.clone())),
        )
}

fn status_label(status: ReplyStatus) -> Cow<'static, str> {
    i18n::text(match status {
        ReplyStatus::Generating => "turns-reply-generating",
        ReplyStatus::Complete => "turns-reply-complete",
        ReplyStatus::Error => "turns-reply-error",
        ReplyStatus::Cancelled => "turns-reply-cancelled",
    })
}

/// The orb's size (`h-[18px] w-[18px]`).
const ORB: f32 = 18.;

/// How lit the shimmer of the status is `x` of its width across it, its gradient (`linear-gradient(90deg, muted 35%,
/// foreground 50%, muted 65%)`, `background-size: 250% 100%`, repeated) at `position` (`background-position`'s x,
/// from 120% to -120%): 0 in the muted color, 1 at the light's middle.
fn shimmer_lit(position: f32, x: f32) -> f32 {
    // The gradient is 2.5 widths wide, its light at the middle of it; `position` puts it 1.5 widths × it to the left.
    let middle = 1.25 - 1.5 * position;
    let nearest = middle + 2.5 * ((x - middle) / 2.5).round();
    (1. - (x - nearest).abs() / 0.375).max(0.)
}

/// Where the shimmer's gradient is, `delta` of the way through its round (`backgroundPosition: ["120% 0", "-120% 0"]`
/// over 1.8s, linear).
fn shimmer_position(delta: f32) -> f32 {
    1.2 - 2.4 * delta
}

/// A round of the shimmer.
const SHIMMER_ROUND: Duration = Duration::from_millis(1800);

/// `Shimmer`: `label` in the muted color, with the light of the text's color running over it. Where the OS asks for
/// less motion, still where it starts (`background-position: 0% 0%`).
fn shimmer(id: SharedString, label: SharedString, reduced: bool, layer: Option<&Slots>) -> AnyElement {
    let draw = move |position: f32| {
        let word = label.clone();
        div()
            .relative()
            .flex_none()
            .child(div().invisible().child(word.clone()))
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, (), window, cx| paint_shimmer(&word, bounds, position, window, cx),
                )
                .absolute()
                .inset_0(),
            )
            .into_any_element()
    };
    if reduced {
        return draw(0.);
    }
    place(
        Motion::new(id, Animation::new(SHIMMER_ROUND).repeat(), move |delta| {
            draw(shimmer_position(delta))
        }),
        layer,
    )
}

/// Paints `word`, laid out at `bounds`, with its gradient at `position`: gpui paints a run of text in one color, so the
/// light is painted a pixel wide strip at a time, each in its color, and the muted color around it in one strip each.
fn paint_shimmer(word: &SharedString, bounds: Bounds<Pixels>, position: f32, window: &mut Window, cx: &mut App) {
    let style = window.text_style();
    let rem = window.rem_size();
    let font_size = style.font_size.to_pixels(rem);
    let line_height = style.line_height_in_pixels(rem);
    let clip = window.content_mask().bounds;
    let width = f32::from(bounds.size.width);
    if width <= 0. {
        return;
    }
    let color = |x: f32| mix_oklab(MUTED_FG().into(), FOREGROUND().into(), shimmer_lit(position, x));
    let paint = |from: Pixels, to: Pixels, color: Hsla, window: &mut Window, cx: &mut App| {
        if to <= from {
            return;
        }
        let run = TextRun {
            color,
            ..style.to_run(word.len())
        };
        let line = window.text_system().shape_line(word.clone(), font_size, &[run], None);
        let strip = Bounds::from_corners(point(from, clip.top()), point(to, clip.bottom()));
        window
            .with_content_mask(Some(ContentMask { bounds: strip }), |window| {
                line.paint(bounds.origin, line_height, gpui::TextAlign::Left, None, window, cx)
            })
            .ok();
    };
    let mut x = bounds.left();
    let mut dim_from = None;
    while x < bounds.right() {
        let next = (x + px(1.)).min(bounds.right());
        let lit = shimmer_lit(position, f32::from((x + next) / 2. - bounds.left()) / width);
        if lit > 0. {
            if let Some(from) = dim_from.take() {
                paint(from, x, color(0.), window, cx);
            }
            paint(
                x,
                next,
                color(f32::from((x + next) / 2. - bounds.left()) / width),
                window,
                cx,
            );
        } else if dim_from.is_none() {
            dim_from = Some(x);
        }
        x = next;
    }
    if let Some(from) = dim_from {
        paint(from, bounds.right(), color(0.), window, cx);
    }
}

impl Detail {
    /// The Markdown of the agent's texts in the entries `numbers` (`replyMarkdown`), which a card's copy button copies.
    fn reply_text(&self, numbers: &[u64]) -> String {
        let transcript = self.transcript();
        let entries = numbers
            .iter()
            .filter_map(|n| n.checked_sub(transcript.start))
            .filter_map(|at| transcript.entries.get(at as usize));
        reply_turns::reply_markdown(entries)
    }
}

impl Root {
    /// Opens or closes a step of the activity of the card `key`.
    pub(super) fn toggle_step(&mut self, key: &str, step: &str, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        if let Some(detail) = self.detail_mut() {
            detail.reply_cards.change(key, |state| {
                if !state.steps_open.remove(step) {
                    state.steps_open.insert(step.to_owned());
                } else {
                    state.steps_closed.insert(step.to_owned(), now);
                }
            });
        }
        self.conversation_shows(cx);
    }

    /// Opens or closes the calls of the step `step` of the Stepper in the turn `key`.
    pub(super) fn toggle_work_step(&mut self, key: &str, step: &str, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        if let Some(detail) = self.detail_mut() {
            detail.reply_cards.change(key, |state| state.stepper.toggle(step, now));
        }
        self.conversation_shows(cx);
    }

    /// Shows or takes away the steps before the latest of what the agent does in the turn `key` (「ほか N 件の作業」,
    /// 「たたむ」).
    pub(super) fn toggle_peek(&mut self, key: &str, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut() {
            detail.reply_cards.change(key, |state| state.peek_all = !state.peek_all);
        }
        self.conversation_shows(cx);
    }

    /// Opens or folds what the agent wrote while it waits, in the turn `key`.
    pub(super) fn toggle_told(&mut self, key: &str, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut() {
            detail
                .reply_cards
                .change(key, |state| state.told_open = !state.told_open);
        }
        self.conversation_shows(cx);
    }

    /// Opens or closes the list of the steps under the line over the card `key` while the agent waits.
    pub(super) fn toggle_steps_line(&mut self, key: &str, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut() {
            detail
                .reply_cards
                .change(key, |state| state.steps_line_open = !state.steps_line_open);
        }
        self.conversation_shows(cx);
    }

    /// Sends `text` to the open session again for the card `key` (`resend`): as a message sent from here, which the
    /// conversation shows until it records it; why it could not be sent is said under the card's buttons.
    pub(super) fn regenerate(&mut self, key: &str, text: String, cx: &mut Context<Self>) {
        let request_id = self.request_id();
        let gassho = super::trial::gassho_mode(self);
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let Some(detail) = &live.detail else {
            return;
        };
        let session = (
            detail.transcript().machine.clone(),
            detail.transcript().session_id.clone(),
        );
        let after = detail.transcript().start + detail.transcript().entries.len() as u64;
        // On the pages, it begins a turn, shown at once as the newest page (gasho-web's `onRegenerate(text, true)`).
        let page = live.shown_turns().is_some();
        if detail
            .reply_cards
            .states
            .borrow()
            .get(key)
            .is_some_and(|state| state.sending)
        {
            return;
        }
        let gassho_mode = live.gassho_mode_for(&session.0, &session.1, gassho);
        let (machine, session_id, input, id) = (session.0.clone(), session.1.clone(), text.clone(), request_id.clone());
        let sent = live.send_with(move || ClientToHub::SessionInput {
            request_id: id,
            machine,
            session_id,
            text: input,
            model: None,
            effort: None,
            ultracode: None,
            fast: None,
            plan: None,
            goal: None,
            orchestration: None,
            simplify: None,
            gassho_mode,
            agent_model: None,
            agent_effort: None,
            files: None,
            via: None,
        });
        let Some(detail) = &mut live.detail else {
            return;
        };
        if sent.is_err() {
            detail
                .reply_cards
                .change(key, |state| state.error = Some(not_connected().into()));
            cx.notify();
            return;
        }
        detail.reply_cards.change(key, |state| {
            state.error = None;
            state.sending = true;
        });
        self.resends
            .insert(request_id.clone(), (session.clone(), key.to_owned()));
        self.pending_inputs.entry(session).or_default().push(Pending {
            text,
            files: Vec::new(),
            state: PendingState::Sending,
            request_id: request_id.clone(),
            after,
            while_working: false,
            sent_at: None,
            page,
            at: now_ms(),
        });
        // `sendCommand`'s timeout: no answer by then, and the card says so.
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(RESEND_WAIT).await;
            this.update(cx, |this, cx| this.resend_failed(&request_id, NotSent::NoAnswer, cx))
                .ok();
        })
        .detach();
        cx.notify();
    }

    /// What became of a message sent again by `request_id`: once typed into the session or kept waiting, it is shown
    /// as such until the conversation records it; otherwise its card says why it was not sent.
    pub(super) fn resend_result(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        if !self.resends.contains_key(request_id) {
            return;
        }
        if !result.ok {
            let error = (result.error.clone()).unwrap_or_else(|| i18n::text("turns-reply-not-sent").into_owned());
            self.resend_failed(request_id, NotSent::Said(error), cx);
            return;
        }
        let Some((session, card)) = self.resends.remove(request_id) else {
            return;
        };
        self.change_card(&session, &card, |state| state.sending = false);
        trial::card_answered(self, &session, &card, None, cx);
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let session_busy = live
            .machines
            .session(&session.0, &session.1)
            .is_some_and(|(_, s)| s.status == SessionStatus::Busy);
        if let Some(pending) = self
            .pending_inputs
            .get_mut(&session)
            .and_then(|list| list.iter_mut().find(|p| p.request_id == request_id))
        {
            let shell = is_shell_input(&pending.text);
            // As one sent from the message box: it goes [`super::SENT_GRACE`] after, by the wall clock.
            pending.settle(result.queued, shell, session_busy, Instant::now());
        }
        self.schedule_pending_cleanup(cx);
        cx.notify();
    }

    /// The messages sent again and not answered once the connection to gasho-hub was lost: whether they were typed in
    /// is not known (`unknown`), and their cards say so.
    pub(super) fn resends_lost(&mut self, cx: &mut Context<Self>) {
        let lost: Vec<String> = self.resends.keys().cloned().collect();
        for request_id in lost {
            self.resend_failed(&request_id, NotSent::Lost, cx);
        }
    }

    /// A message sent again by `request_id` was not sent, for `why`: it is no longer shown, and its card says so.
    fn resend_failed(&mut self, request_id: &str, why: NotSent, cx: &mut Context<Self>) {
        let Some((session, card)) = self.resends.remove(request_id) else {
            return;
        };
        self.change_card(&session, &card, |state| {
            state.sending = false;
            state.error = Some(why.text().into_owned());
        });
        trial::card_answered(self, &session, &card, Some(&why), cx);
        if let Some(list) = self.pending_inputs.get_mut(&session) {
            list.retain(|p| p.request_id != request_id);
            if list.is_empty() {
                self.pending_inputs.remove(&session);
            }
        }
        cx.notify();
    }

    /// The card `card` of `session`'s conversation changed by `change`, while it is open: a card shown again starts
    /// anew, as gasho-web's does.
    fn change_card(&mut self, session: &(String, String), card: &str, change: impl FnOnce(&mut CardState)) {
        if let Some(detail) = self
            .detail_mut()
            .filter(|detail| detail.transcript().is_for(&session.0, &session.1))
        {
            detail.reply_cards.change(card, change);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shimmer_s_light_crosses_the_word_from_its_left_as_the_gradient_moves() {
        // At 120%, the light's middle is 0.55 of the width before the word: none of it is lit.
        assert_eq!(shimmer_position(0.), 1.2);
        assert_eq!(shimmer_lit(1.2, 0.), 0.);
        assert_eq!(shimmer_lit(1.2, 1.), 0.);
        // Its middle is at the word's middle a quarter of the way through (1.25 - 1.5 × 0.5 = 0.5).
        assert!((shimmer_lit(0.5, 0.5) - 1.).abs() < 1e-6);
        assert!((shimmer_lit(0.5, 0.5 + 0.1875) - 0.5).abs() < 1e-6);
        // The gradient repeats every 2.5 widths: at -120%, the light of the next one is at 0.55 + … = 3.05 - 2.5.
        assert!((shimmer_lit(-1.2, 0.55) - 1.).abs() < 1e-6);
        // Still, at 0%, the word's right end is a third lit.
        assert!((shimmer_lit(0., 1.) - 1. / 3.).abs() < 1e-6);
        assert_eq!(shimmer_lit(0., 0.8), 0.);
    }

    fn entries(json: serde_json::Value) -> Vec<TranscriptEntry> {
        serde_json::from_value(json).expect("the entries")
    }

    /// The labels and texts of what each step of `entries` shows open.
    fn parts_of(entries: &[TranscriptEntry]) -> Vec<Vec<(String, String, bool)>> {
        let items = gasho_gpui::transcript_group::group(entries);
        reply_turns::reply_steps(&items, entries, true)
            .iter()
            .map(|step| {
                step_parts(step, entries)
                    .into_iter()
                    .map(|part| (part.label, part.text, part.error))
                    .collect()
            })
            .collect()
    }

    // gasho-web's `activityOf` and `callParts(…, true)`.
    #[test]
    fn a_step_shows_open_what_was_said_a_call_s_input_and_result_and_a_skill_s_arguments() {
        let entries = entries(serde_json::json!([
            {"uuid": "a1", "role": "assistant", "blocks": [
                {"type": "text", "text": "確かめます"},
                {"type": "tool_use", "id": "t1", "name": "Bash", "input": "{\"command\":\"ls\"}"},
                {"type": "tool_use", "id": "t2", "name": "Skill", "input": "{\"skill\":\"pr-draft\",\"args\":\"\"}"},
                {"type": "tool_use", "id": "t3", "name": "Read", "input": "{}"}
            ]},
            {"uuid": "r1", "role": "user", "blocks": [
                {"type": "tool_result", "toolUseId": "t1", "content": ""},
                {"type": "tool_result", "toolUseId": "t2", "content": "Launching skill: pr-draft"}
            ]}
        ]));
        let own = |label: &str, text: &str| (label.to_owned(), text.to_owned(), false);
        assert_eq!(
            parts_of(&entries),
            [
                vec![own("途中の発言", "確かめます")],
                vec![
                    own("入力", "{\n  \"command\": \"ls\"\n}"),
                    own("結果（0 文字）", "（出力なし）")
                ],
                vec![own("引数", "（なし）"), own("結果", "pr-draft を始めました")],
                vec![own("入力", "{}"), own("結果", "（まだありません）")],
            ]
        );
        let failed = entries_with_error();
        assert_eq!(
            parts_of(&failed)[0][1],
            ("エラー（2 文字）".to_owned(), "失敗".to_owned(), true)
        );
    }

    fn entries_with_error() -> Vec<TranscriptEntry> {
        entries(serde_json::json!([
            {"uuid": "a1", "role": "assistant", "blocks": [
                {"type": "tool_use", "id": "t1", "name": "Skill", "input": "{\"skill\":\"pr-draft\"}"}
            ]},
            {"uuid": "r1", "role": "user", "blocks": [
                {"type": "tool_result", "toolUseId": "t1", "content": "失敗", "isError": true}
            ]}
        ]))
    }

    // gasho-web's `SPRING_PHYSICS`, the shimmer's `transition`, `rounded-[20px]` and `sendCommand`'s timeout.
    #[test]
    fn the_cards_move_and_wait_by_gasho_web_s_values() {
        assert_eq!(agent_activity::SPRING, gasho_gpui::motion::Spring::new(300., 32., 0.6));
        assert_eq!(SHIMMER_ROUND, Duration::from_millis(1800));
        assert_eq!(CARD_RADIUS, 20.);
        assert_eq!(RESEND_WAIT, Duration::from_secs(160));
        assert_eq!(WIDE, 640.);
    }

    #[test]
    fn the_header_says_how_the_turn_goes_in_gasho_web_s_words() {
        assert_eq!(
            [
                ReplyStatus::Generating,
                ReplyStatus::Complete,
                ReplyStatus::Error,
                ReplyStatus::Cancelled
            ]
            .map(status_label),
            ["生成中", "完了", "エラー", "中断"]
        );
    }

    #[test]
    fn a_step_s_title_is_the_first_line_of_what_was_said_without_its_heading_marks() {
        assert_eq!(first_line("  ## 調べる\n本文"), "調べる");
        assert_eq!(first_line("確かめます。\n次"), "確かめます。");
        assert_eq!(first_line("#タグ"), "タグ");
    }

    // 4rtofl/Gasho.Epic#1751, 完了の条件 5: a plan is a long Markdown text, whose JSON says nothing on a line.
    #[test]
    fn a_plan_s_step_says_that_it_was_put_forward_and_not_its_input() {
        let input = serde_json::json!({"plan": "# 計画\n\n1. 直す"}).to_string();
        for summary in [None, Some("# 計画")] {
            let entries = entries(serde_json::json!([
                {"uuid": "a1", "role": "assistant", "blocks": [
                    {"type": "tool_use", "id": "t1", "name": "ExitPlanMode", "input": input, "summary": summary}
                ]}
            ]));
            let items = gasho_gpui::transcript_group::group(&entries);
            let steps = reply_turns::reply_steps(&items, &entries, true);
            let [step] = steps.as_slice() else {
                panic!("one step");
            };
            assert!(matches!(step_title(step, &entries), Title::Said(said) if said == "計画を出した"));
            assert_eq!(step_parts(step, &entries)[0].label, "入力", "open, as any call");
        }
    }

    // gasho-web's `toolResultsOf(entries, generating, before)` (4rtofl/Gasho.Epic#1005): the calls the latest page goes
    // on with from the page before are as their results say, wherever those came, there or on the latest page; one
    // without its result has stopped, though the latest page is at work and nothing was written after it on its page.
    #[test]
    fn the_calls_carried_from_the_page_before_are_as_their_results_say_wherever_those_came() {
        let call = |uuid: &str, id: &str, name: &str, input: String| {
            serde_json::json!({"uuid": uuid, "role": "assistant", "blocks": [
                {"type": "tool_use", "id": id, "name": name, "input": input}
            ]})
        };
        let bash = |uuid: &str, id: &str, command: &str| {
            call(uuid, id, "Bash", serde_json::json!({ "command": command }).to_string())
        };
        let set_steps = |uuid: &str, id: &str, now: usize| {
            let status = |i: usize| match i.cmp(&now) {
                std::cmp::Ordering::Less => "completed",
                std::cmp::Ordering::Equal => "in_progress",
                std::cmp::Ordering::Greater => "pending",
            };
            let steps = serde_json::json!({"steps": [
                {"title": "PR を出す", "status": status(0)},
                {"title": "CI を待つ", "status": status(1)}
            ]});
            call(uuid, id, "mcp__gasho__set_steps", steps.to_string())
        };
        let result = |uuid: &str, id: &str, error: bool| {
            serde_json::json!({"uuid": uuid, "role": "user", "blocks": [
                {"type": "tool_result", "toolUseId": id, "content": "x", "isError": error}
            ]})
        };
        let before = entries(serde_json::json!([
            {"uuid": "e0", "role": "user", "blocks": [{"type": "text", "text": "出して"}]},
            set_steps("e1", "s1", 0),
            result("e2", "s1", false),
            bash("e3", "c1", "gh pr create"),
            result("e4", "c1", true),
            // Its result comes on the latest page.
            bash("e5", "c2", "gh pr create --draft"),
            set_steps("e6", "s2", 1),
            result("e7", "s2", false),
            // It never gets its result.
            bash("e8", "c3", "gh run watch"),
            bash("e9", "w1", "gasho-daemon session wait --for CI --then 報告"),
            result("e10", "w1", false)
        ]));
        let page = entries(serde_json::json!([
            {"uuid": "p0", "role": "user", "blocks": [{"type": "text", "text": "CI が終わりました"}]},
            result("p1", "c2", false),
            bash("p2", "c4", "gh run view")
        ]));
        let steps = carried(
            [(reply_turns::page_steps(&before, &[], true), &before[..])],
            &[&before[..], &page[..]],
        )
        .expect("the steps of the page before, not all done");
        let states: Vec<(&str, Vec<CallState>)> = (steps.iter())
            .map(|step| (step.title.as_str(), step.calls.iter().map(|call| call.state).collect()))
            .collect();
        assert_eq!(
            states,
            [
                ("PR を出す", vec![CallState::Error, CallState::Success]),
                ("CI を待つ", vec![CallState::Stopped]),
            ]
        );
    }

    // gasho-web's `waitingLabel`: while the agent waits with steps not done, the card's header says since when it
    // works, from the time of day it said it waits.
    #[test]
    fn while_the_agent_waits_with_steps_the_card_s_header_says_since_when_it_works() {
        let clock = Clock::new(now_ms());
        let at = 1_797_131_040_000.;
        let awaiting = SessionAwaiting {
            waits_for: "CI".into(),
            then: "報告".into(),
            at,
        };
        assert_eq!(
            waiting::label(&awaiting, &clock),
            format!("作業中 · {} から", clock.time_of_day(at))
        );
    }
}

#[cfg(all(test, target_os = "linux"))]
mod window_tests {
    use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, size};
    use serde_json::{Value, json};

    use super::super::parts::window_for_test;
    use super::super::tests::root_for_test;
    use super::*;

    /// The session s1 of m1, `status`, on Opus 5.5.
    fn session(status: &str) -> Value {
        json!({"sessionId": "s1", "cwd": "/repo", "status": status, "model": "Opus 5.5 (default)"})
    }

    /// A question answered after a tool call: its turn, and the message after it, unanswered (`next`).
    fn conversation(next: bool) -> Value {
        let mut entries = vec![
            json!({"uuid": "u1", "role": "user", "blocks": [{"type": "text", "text": "最初の質問"}]}),
            json!({"uuid": "a1", "role": "assistant", "blocks": [
                {"type": "text", "text": "調べます。"},
                {"type": "tool_use", "id": "t1", "name": "Bash", "input": "{\"command\":\"ls\"}"}
            ]}),
            json!({"uuid": "r1", "role": "user", "blocks": [
                {"type": "tool_result", "toolUseId": "t1", "content": "a.txt"}
            ]}),
            json!({"uuid": "a2", "role": "assistant", "blocks": [{"type": "text", "text": "答えです。"}]}),
        ];
        if next {
            entries.push(json!({"uuid": "u2", "role": "user", "blocks": [{"type": "text", "text": "次の質問"}]}));
        }
        Value::Array(entries)
    }

    /// The open session `status` on a working server connected, with `entries`.
    fn set(root: &mut Root, status: &str, entries: Value) {
        set_with(root, session(status), entries);
    }

    /// The open session `session` (s1) on a working server connected, with `entries`.
    pub(super) fn set_with(root: &mut Root, session: Value, entries: Value) {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = serde_json::from_value(json!([{
            "id": "m1", "name": "box", "connected": true, "sessions": [session]
        }]))
        .expect("a machine");
        let mut transcript = live.detail.as_mut().expect("the session is open").transcript_mut();
        transcript.loaded = true;
        transcript.entries = serde_json::from_value(entries).expect("the entries");
        transcript.revision += 1;
    }

    fn window<'a>(
        app: &'a mut TestAppContext,
        width: f32,
        status: &str,
        entries: Value,
    ) -> (Entity<Root>, &'a mut VisualTestContext) {
        let (root, cx) = window_for_test(app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            set(&mut root, status, entries);
            root
        });
        cx.simulate_resize(size(px(width), px(900.)));
        redraw(&root, cx);
        (root, cx)
    }

    /// The conversation drawn anew: gpui keeps an element's `debug_bounds` from where it last drew it.
    pub(super) fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
        root.update(cx, |root, cx| {
            root.redraw_conversation(cx);
            cx.notify();
        });
        cx.run_until_parked();
    }

    fn change(root: &Entity<Root>, cx: &mut VisualTestContext, status: &str, entries: Value) {
        root.update(cx, |root, _| set(root, status, entries));
        redraw(root, cx);
    }

    pub(super) fn click(cx: &mut VisualTestContext, selector: &'static str) {
        let at = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is drawn"))
            .center();
        cx.simulate_click(at, Modifiers::none());
    }

    /// The ids of the parts the conversation laid out to move over its layer.
    pub(super) fn moving(root: &Entity<Root>, cx: &mut VisualTestContext) -> Vec<String> {
        root.read_with(cx, |root, cx| root.parts.over_conversation.read(cx).laid_out_ids())
    }

    fn card_error(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<String> {
        root.read_with(cx, |root, _| {
            let detail = root.detail_ref().expect("the session is open");
            let states = detail.reply_cards.states.borrow();
            states.get("0").and_then(|state| state.error.clone())
        })
    }

    // gasho-web's `TurnRows`: what Claude did after a message is in a card under it; done, the card has no activity.
    #[test]
    fn a_turn_is_in_a_card_under_its_message() {
        let mut app = TestAppContext::single();
        let (_, cx) = window(&mut app, 1400., "idle", conversation(false));
        let card = cx.debug_bounds("reply-card").expect("the card");
        let question = cx.debug_bounds("user-bubble").expect("the first message");
        assert!(card.top() > question.bottom(), "under its message");
        assert!(cx.debug_bounds("reply-card-model").is_some(), "the model in its header");
        assert!(cx.debug_bounds("activity").is_none());
    }

    // gasho-web's `AIResponse` (`p-4 sm:p-6`, with `p-3.5 sm:p-4` before them in its CSS) and its buttons
    // (`h-8 min-w-8 max-sm:h-10 max-sm:min-w-10`): the card's padding and its buttons are larger in a narrow window.
    #[test]
    fn the_card_s_padding_is_24px_from_640px_wide_16px_below_and_its_buttons_32px_and_40px() {
        for (width, padding, button) in [(1400., 24., 32.), (600., 16., 40.)] {
            let mut app = TestAppContext::single();
            let (_, cx) = window(&mut app, width, "idle", conversation(false));
            let card = cx.debug_bounds("reply-card").expect("the card");
            let speaker = cx.debug_bounds("reply-card-speaker").expect("its title");
            // The agent's mark, 18px, and the gap of 10px before the title.
            assert_eq!(speaker.left() - card.left(), px(padding + 18. + 10.), "{width}px");
            let copy = cx.debug_bounds("reply-copy").expect("its copy button");
            assert_eq!(copy.size, size(px(button), px(button)), "{width}px");
            assert_eq!(card.bottom() - copy.bottom(), px(padding), "{width}px");
            // `-ml-2`: the buttons start 8px left of the text.
            assert_eq!(copy.left() - card.left(), px(padding - 8.), "{width}px");
        }
    }

    // `useCopy`: the reply's Markdown, Claude's texts a blank line apart.
    #[test]
    fn the_copy_button_copies_claude_s_texts_of_the_turn() {
        let mut app = TestAppContext::single();
        let (_, cx) = window(&mut app, 1400., "idle", conversation(true));
        click(cx, "reply-copy");
        assert_eq!(
            cx.read_from_clipboard().and_then(|item| item.text()).as_deref(),
            Some("調べます。\n\n答えです。")
        );
    }

    // Only the latest card sends its message again, and not while it is generated.
    #[test]
    fn only_the_latest_card_done_has_a_button_to_send_its_message_again() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., "busy", conversation(false));
        assert!(cx.debug_bounds("reply-regenerate").is_none(), "while it is generated");
        change(&root, cx, "idle", conversation(false));
        assert!(cx.debug_bounds("reply-regenerate").is_some());
        // A message after it: the card is no longer the latest.
        change(&root, cx, "idle", conversation(true));
        assert!(cx.debug_bounds("reply-regenerate").is_none());
    }

    // `resend` with no connection to gasho-hub: the card says so under its buttons.
    #[test]
    fn a_message_that_cannot_be_sent_again_is_said_under_the_card_s_buttons() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., "idle", conversation(false));
        click(cx, "reply-regenerate");
        redraw(&root, cx);
        assert_eq!(
            card_error(&root, cx).as_deref(),
            Some("Gasho サーバーにつながっていません。")
        );
        assert!(cx.debug_bounds("reply-card-error").is_some());
        let pending = root.read_with(cx, |root, _| root.pending_inputs.len());
        assert_eq!(pending, 0, "nothing shown as sent");
    }

    /// The card "0" sending its message again by `r1`, shown as sent meanwhile.
    fn resending(root: &Entity<Root>, cx: &mut VisualTestContext) {
        root.update(cx, |root, _| {
            root.detail_mut()
                .expect("the session is open")
                .reply_cards
                .change("0", |state| state.sending = true);
            root.resends
                .insert("r1".into(), (("m1".into(), "s1".into()), "0".into()));
            root.pending_inputs.insert(
                ("m1".into(), "s1".into()),
                vec![Pending {
                    text: "最初の質問".into(),
                    files: vec![],
                    state: PendingState::Sending,
                    request_id: "r1".into(),
                    after: 4,
                    while_working: false,
                    sent_at: None,
                    page: false,
                    at: 0.,
                }],
            );
        });
    }

    fn pending_state(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<PendingState> {
        root.read_with(cx, |root, _| {
            root.pending_inputs
                .get(&("m1".to_owned(), "s1".to_owned()))
                .and_then(|list| list.first())
                .map(|p| p.state)
        })
    }

    // `resend`'s answers: kept waiting or typed in, it shows as such; refused, the card says why; unknown once the
    // connection was lost.
    #[test]
    fn what_became_of_a_message_sent_again_is_shown_or_said_under_its_card() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., "idle", conversation(false));
        let answer = |json: Value| -> CommandResult { serde_json::from_value(json).expect("a result") };

        resending(&root, cx);
        root.update(cx, |root, cx| {
            root.resend_result("r1", &answer(json!({"ok": true, "queued": true})), cx)
        });
        assert_eq!(pending_state(&root, cx), Some(PendingState::Queued));
        assert_eq!(card_error(&root, cx), None);

        resending(&root, cx);
        root.update(cx, |root, cx| {
            root.resend_result("r1", &answer(json!({"ok": false, "error": "忙しい"})), cx)
        });
        assert_eq!(pending_state(&root, cx), None);
        assert_eq!(card_error(&root, cx).as_deref(), Some("忙しい"));

        resending(&root, cx);
        root.update(cx, |root, cx| {
            root.resend_result("r1", &answer(json!({"ok": false})), cx)
        });
        assert_eq!(card_error(&root, cx).as_deref(), Some("送れませんでした。"));

        resending(&root, cx);
        root.update(cx, |root, cx| root.resends_lost(cx));
        assert_eq!(pending_state(&root, cx), None);
        assert_eq!(
            card_error(&root, cx).as_deref(),
            Some("送れたかどうか分かりません。会話に出ていなければ、もう一度押してください。")
        );
    }

    // As gasho-web's `resend`, which settles the message in its session's list however the card fares: answered while
    // another session is open, the message is shown as sent in its own.
    #[test]
    fn a_message_sent_again_is_settled_in_its_session_while_another_is_open() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., "idle", conversation(false));
        resending(&root, cx);
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.detail = Some(super::super::Detail::new("m1", "s2", false));
            let ok: CommandResult = serde_json::from_value(json!({"ok": true})).expect("a result");
            root.resend_result("r1", &ok, cx);
        });
        assert_eq!(pending_state(&root, cx), Some(PendingState::Sent));
        assert!(root.read_with(cx, |root, _| root.resends.is_empty()));
    }

    // A card's `Link` has its `title`, which shows once the pointer rests on the link, and goes as it leaves.
    #[test]
    fn a_link_in_a_card_says_where_it_goes_once_the_pointer_rests_on_it() {
        let mut app = TestAppContext::single();
        let entries = json!([
            {"uuid": "u1", "role": "user", "blocks": [{"type": "text", "text": "どこ？"}]},
            {"uuid": "a1", "role": "assistant", "blocks": [{"type": "text", "text": "[文書](https://example.com/a)"}]}
        ]);
        let (_, cx) = window(&mut app, 1400., "idle", entries);
        let body = cx.debug_bounds("reply-card-body").expect("the body is drawn");
        let rest_at = |cx: &mut VisualTestContext, at| {
            cx.simulate_mouse_move(at, None, Modifiers::none());
            cx.executor().advance_clock(TITLE_WAIT);
            cx.run_until_parked();
            cx.debug_bounds("tooltip").is_some()
        };
        let link = point(body.left() + px(8.), body.top() + px(8.));
        assert!(
            !rest_at(cx, point(body.right() - px(4.), body.top() + px(8.))),
            "after the link"
        );
        cx.simulate_mouse_move(link, None, Modifiers::none());
        cx.executor().advance_clock(TITLE_WAIT / 2);
        cx.run_until_parked();
        assert!(
            cx.debug_bounds("tooltip").is_none(),
            "not before the pointer has rested"
        );
        assert!(rest_at(cx, link), "over the link");
        cx.simulate_mouse_move(point(px(1.), px(1.)), None, Modifiers::none());
        cx.run_until_parked();
        assert!(cx.debug_bounds("tooltip").is_none(), "gone once the pointer leaves");
    }

    /// Longer than a `title` waits for the pointer to rest.
    const TITLE_WAIT: Duration = Duration::from_millis(600);

    // `sendCommand`'s timeout: no answer in 160 seconds, and the card says so.
    #[test]
    fn a_message_sent_again_unanswered_for_160_seconds_is_said_to_have_had_no_answer() {
        use std::{net::TcpListener, sync::mpsc, thread};

        let listener = TcpListener::bind("127.0.0.1:0").expect("a port");
        let addr = listener.local_addr().expect("its address");
        let (sent_tx, sent_rx) = mpsc::channel();
        let server = thread::spawn(move || {
            let (stream, _) = listener.accept().expect("the app connects");
            stream.set_read_timeout(Some(Duration::from_secs(5))).ok();
            let mut socket = tungstenite::accept(stream).expect("a WebSocket");
            while let Ok(tungstenite::Message::Text(text)) = socket.read() {
                sent_tx.send(serde_json::from_str::<Value>(&text).expect("JSON")).ok();
            }
        });
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., "idle", conversation(false));
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            let (connected_tx, connected_rx) = mpsc::channel();
            let client = gasho_gpui::ws::Client::start(
                &format!("http://{addr}"),
                &root.connection.connected_for_test().device,
                gasho_gpui::ws::Options::default(),
                move |event| {
                    if event == gasho_gpui::ws::Event::Connected {
                        connected_tx.send(()).ok();
                    }
                },
            )
            .expect("a client");
            connected_rx.recv_timeout(Duration::from_secs(5)).expect("connected");
            live.ws = Some((client, cx.spawn(async |_, _| {})));
        });
        click(cx, "reply-regenerate");
        let input = std::iter::from_fn(|| sent_rx.recv_timeout(Duration::from_secs(5)).ok())
            .find(|message| message["type"] == "session.input")
            .expect("the message sent again");
        assert_eq!(
            (&input["machine"], &input["sessionId"], &input["text"]),
            (&json!("m1"), &json!("s1"), &json!("最初の質問"))
        );
        assert_eq!(pending_state(&root, cx), Some(PendingState::Sending));

        cx.executor().advance_clock(RESEND_WAIT - Duration::from_secs(1));
        cx.run_until_parked();
        assert_eq!(card_error(&root, cx), None);
        cx.executor().advance_clock(Duration::from_secs(1));
        cx.run_until_parked();
        assert_eq!(card_error(&root, cx).as_deref(), Some("応答がありませんでした。"));
        assert_eq!(pending_state(&root, cx), None);
        root.update(cx, |root, _| {
            if let Screen::Connected(live) = &mut root.screen {
                live.ws = None;
            }
        });
        server.join().ok();
    }
}
