//! A card of an agent's reply, a turn to a card (the Beta feature ai-response-cards, 4rtofl/Gasho.Epic#361), as
//! gasho-web's `ReplyCard` and `TurnCard` (`components/transcript.tsx`) draw it in easyui's AIResponse
//! (`components/ui/ai-response.tsx`): a header with a turning orb, the agent's name, the session's model and how the
//! turn goes; what the agent did in the turn ([`super::agent_activity`]); the rows of its answer; and buttons to copy
//! the answer and to send the message again.
//!
//! With the Beta feature activity-while-working (4rtofl/Gasho.Epic#548), a turn the agent works on, or one it said it
//! waits to go on after, shows what it does in the conversation itself in place of a card ([`working`]); the card of a
//! turn done has the agent's mark in place of the orb and no activity, and the latest one the work that runs on in the
//! background.
//!
//! What a card keeps of its own (gasho-web's state of each `ReplyCard`) is kept here by the card's key, for the session
//! open ([`Cards`]): whether its activity is open, which of its steps are, whether it is sending its message again,
//! and why that failed.

mod working;

pub(super) use working::task_words;

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use gasho_gpui::markdown::js_space;
use gasho_gpui::motion::{Tween, ease};
use gasho_gpui::reply_turns::{self, ReplyStatus, Step as TurnStep};
use gasho_gpui::state::{
    ACTIVITY_WHILE_WORKING, AI_RESPONSE_CARDS, BackgroundTask, ClientToHub, CommandResult, SessionAwaiting,
    SessionStatus, TranscriptBlock, TranscriptEntry, TurnTitle, WORK_STEPS, agent_speaker,
};
use gasho_gpui::transcript_group::{Call, CallState, Item, is_shell_input};
use gasho_gpui::turns;
use gasho_gpui::usage::now_ms;
use gasho_gpui::work_steps::{self, StepCall, WorkStep};
use gpui::{
    Animation, AnyElement, App, Bounds, ContentMask, Context, Corners, FontWeight, Hsla, PathBuilder, Pixels,
    SharedString, TextRun, Window, canvas, div, point, prelude::*, px, rgb, rgba,
};

use super::agent_activity::{self, Activity, Look, Part, Status, Title};
use super::anim::{self, HoverColorsExt, Motion, PressExt, Slots, mix_oklab, motion_reduced, pressed_icon};
use super::clock::Clock;
use super::detail::{self, Files, Layout, chat_px, place, pretty, result_label, tool_summary};
use super::icons::icon;
use super::markdown_view::COPIED_FOR;
use super::session_tabs::agent_mark_sized;
use super::stepper::StepperState;
use super::theme::*;
use super::tooltip;
use super::{Detail, Live, Pending, PendingState, Root, Screen};

/// The window's width from which Tailwind's `sm:` holds.
pub(super) const WIDE: f32 = 640.;

/// How many of a turn's latest steps its activity shows at first (`STEPS_SHOWN`).
const STEPS_SHOWN: usize = 40;

/// How long a message sent again is waited for (`sendCommand`'s `160_000`).
const RESEND_WAIT: Duration = Duration::from_secs(160);

/// What the cards of the open session say of it: shown only while the Beta feature ai-response-cards is on.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct CardsOf {
    /// The session's model, named in the cards' headers (`modelLabel`).
    pub(super) model: Option<SharedString>,
    /// Who answers (`AGENT_SPEAKER`).
    pub(super) speaker: SharedString,
    /// The session's working server is connected: the latest card sends its message again (`onRegenerate`).
    pub(super) can_send: bool,
    /// The agent that answers, whose mark the cards' headers show while the Beta feature activity-while-working is on.
    pub(super) agent: SharedString,
    /// What the latest turn shows of the session, while the Beta feature activity-while-working is on too.
    pub(super) live: Option<LiveTurn>,
    /// With it, the Beta feature work-steps: what the agent does, in a turn in which it wrote its steps with set_steps,
    /// is those steps on the Stepper (`ReplyCards`' `steps`).
    pub(super) steps: bool,
}

/// What the latest turn shows of the session with the Beta feature activity-while-working (`LiveTurnInfo`): what the
/// agent waits for, and the work running in the background, which can be stopped from there.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct LiveTurn {
    pub(super) awaiting: Option<SessionAwaiting>,
    pub(super) background: Vec<BackgroundTask>,
    /// The session's working server is connected: the work in the background can be stopped.
    pub(super) connected: bool,
    /// The stop on its way: of a task by its id, or of all of them.
    pub(super) stopping: Option<Option<String>>,
    /// What the last stop said, and whether it failed.
    pub(super) stop_said: Option<(SharedString, bool)>,
}

/// Whether the conversation shows the work the open session runs in the background, in its latest turn (the Beta
/// feature activity-while-working, `useBackgroundInConversation`): the list over the message box is not shown then,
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
    live.machines.beta_enabled(ACTIVITY_WHILE_WORKING)
        && live
            .open_session()
            .is_some_and(|(_, session)| !session.background.is_empty())
        && cards_of(live).is_some()
        && shown()
}

/// What the cards of the open session say, while the Beta feature ai-response-cards is on.
pub(super) fn cards_of(live: &Live) -> Option<CardsOf> {
    if !live.machines.beta_enabled(AI_RESPONSE_CARDS) {
        return None;
    }
    let (machine, session) = live.open_session()?;
    let detail = live.detail.as_ref()?;
    Some(CardsOf {
        model: reply_turns::model_label(session.model.as_deref()).map(Into::into),
        speaker: SharedString::from(agent_speaker(session.agent()).to_owned()),
        can_send: machine.connected,
        agent: SharedString::from(session.agent().to_owned()),
        live: live.machines.beta_enabled(ACTIVITY_WHILE_WORKING).then(|| LiveTurn {
            awaiting: session.awaiting.clone(),
            background: session.background.clone(),
            connected: machine.connected,
            stopping: detail.stopping.as_ref().map(|(_, task)| task.clone()),
            stop_said: detail.stop_said.clone(),
        }),
        steps: live.machines.beta_enabled(ACTIVITY_WHILE_WORKING) && live.machines.beta_enabled(WORK_STEPS),
    })
}

/// How the orb of a card's header turns: still; turning since then, while its turn is generated; or going back from
/// where it was to where it stands still, since then, once it is no longer.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Spin {
    #[default]
    Still,
    Turning(Instant),
    Settling {
        from: f32,
        at: Instant,
    },
}

/// What a card keeps of its own, by its key.
#[derive(Debug, Default)]
struct CardState {
    /// Its turn was being generated when it was last drawn: its activity opens as one starts and closes as it ends.
    generating: bool,
    /// Its activity's timeline shows.
    open: bool,
    /// When its timeline was last closed: it is drawn while it closes.
    closed_at: Option<Instant>,
    /// Its steps open, by their keys, and when the others were last closed.
    steps_open: HashSet<String>,
    steps_closed: HashMap<String, Instant>,
    /// Its earlier steps are shown (「前の N 件を見る」 was pressed).
    earlier: bool,
    /// Its message is sent again, until it is answered.
    sending: bool,
    /// Why its message could not be sent again.
    error: Option<String>,
    spin: Spin,
    /// While the agent works on its turn: the steps before the latest show (「ほか N 件の作業」 was pressed), and what it
    /// wrote while it waits is open.
    peek_all: bool,
    told_open: bool,
    /// While the agent works on its turn, the Stepper of the steps it wrote.
    stepper: StepperState,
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

fn closing(closed_at: Option<&Instant>, now: Instant) -> bool {
    closed_at.is_some_and(|at| now.saturating_duration_since(*at) < closing_time())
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
    pub(super) label: Option<&'static str>,
    pub(super) timestamp: Option<String>,
    /// The heading under the header (a page's).
    pub(super) title: Option<&'a TurnTitle>,
    /// The steps it goes on with from the turns before it, with the Beta feature work-steps (the latest turn's).
    pub(super) carried: Option<Vec<WorkStep<WorkCall<'a>>>>,
}

/// A tool call as the steps of the agent's work take it (the Beta feature work-steps): its tool, its input, and how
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

/// The steps the latest turn goes on with (the Beta feature work-steps, `carriedInto`): those of the turns before it,
/// oldest first (each its steps and the entries they index), when the one just before waited with steps not done.
pub(super) fn carried<'a>(
    turns: impl IntoIterator<Item = (Vec<TurnStep>, &'a [TranscriptEntry])>,
    at_work: bool,
) -> Option<Vec<WorkStep<WorkCall<'a>>>> {
    let calls: Vec<Vec<WorkCall<'a>>> = turns
        .into_iter()
        .map(|(steps, entries)| {
            (steps.iter())
                .filter_map(|step| match step {
                    TurnStep::Call(call) => Some(WorkCall::of(call, entries, at_work)),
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

impl Turn<'_> {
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

    /// Whether it shows what the agent does in place of its card (`showsWorking`, with the Beta feature
    /// activity-while-working): while the agent works on it, or once it is over but the agent said it waits to go on.
    /// A turn stopped or failed shows its card.
    pub(super) fn shows_working(&self, cards: &CardsOf) -> bool {
        let Some(live) = &cards.live else {
            return false;
        };
        match self.status() {
            ReplyStatus::Generating => true,
            ReplyStatus::Complete => self.latest && live.awaiting.is_some(),
            ReplyStatus::Cancelled | ReplyStatus::Error => false,
        }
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
    /// The code block or the reply copied last, by its key, while its button says so.
    pub(super) copied: Option<&'a str>,
    /// The window is at least 640px wide (`sm:`).
    pub(super) wide: bool,
    pub(super) layer: Option<&'a Slots>,
    pub(super) scale: f32,
    /// The time it is drawn at, for how long the work in the background has run.
    pub(super) clock: &'a Clock,
    /// The session open, and how its rows are drawn: for what the agent wrote while it waits.
    pub(super) detail: &'a Detail,
    pub(super) files: Files,
}

/// A turn's card (`TurnCard`): its header, its activity, `body` (the rows of its answer), and its buttons. With the Beta
/// feature activity-while-working, what the agent does in place of it while it works ([`Turn::shows_working`]).
pub(super) fn render(turn: &Turn<'_>, body: Vec<AnyElement>, drawn: &Drawn<'_>, cx: &Context<Root>) -> AnyElement {
    if let Some(live) = &drawn.cards.live
        && turn.shows_working(drawn.cards)
    {
        return working::render(turn, body, live, drawn, cx);
    }
    let now = cx.background_executor().now();
    let generating = turn.generating();
    let status = turn.status();
    let key = &turn.key;
    let (sending, error, spin, activity) = {
        let mut states = drawn.state.states.borrow_mut();
        let state = states.entry(key.clone()).or_insert_with(|| CardState {
            generating,
            open: generating,
            ..CardState::default()
        });
        // `if (was !== generating) setOpen(generating)`.
        if state.generating != generating {
            state.generating = generating;
            if state.open && !generating {
                state.closed_at = Some(now);
            }
            state.open = generating;
        }
        let sending = state.sending;
        let busy = generating || sending;
        state.spin = match (state.spin, busy) {
            (Spin::Turning(since), true) => Spin::Turning(since),
            (_, true) => Spin::Turning(now),
            (Spin::Turning(since), false) => Spin::Settling {
                from: orb_turned(now.saturating_duration_since(since)),
                at: now,
            },
            (spin, false) => spin,
        };
        // `!cards.activity && <TurnActivity>`.
        let activity = drawn
            .cards
            .live
            .is_none()
            .then(|| activity_of(turn, state, generating, drawn, now))
            .flatten();
        (sending, state.error.clone(), state.spin, activity)
    };
    let shown = if sending { ReplyStatus::Generating } else { status };
    let prompt = (turn.latest && drawn.cards.can_send && status != ReplyStatus::Generating)
        .then(|| turn.prompt.and_then(reply_turns::prompt_text))
        .flatten();
    let padding = if drawn.wide { 24. } else { 16. };
    div()
        .debug_selector(|| "reply-card".into())
        .relative()
        .w_full()
        .flex()
        .flex_col()
        .p(px(padding))
        .rounded(px(CARD_RADIUS))
        .bg(rgb(SURFACE))
        .text_color(alpha(FOREGROUND, 0xe6))
        // `ring-1 ring-border`: a line outside it, which takes no room.
        .child(
            div()
                .absolute()
                .top(px(-1.))
                .left(px(-1.))
                .right(px(-1.))
                .bottom(px(-1.))
                .rounded(px(CARD_RADIUS + 1.))
                .border_1()
                .border_color(border()),
        )
        .child(header(turn, shown, spin, now, drawn, cx))
        .children(turn.title.map(|title| heading(key, title, drawn.scale)))
        .children(activity.map(|activity| div().mt_3().child(agent_activity::render(activity, drawn.layer, cx))))
        .when(!body.is_empty(), |card| {
            card.child(
                div()
                    .debug_selector(|| "reply-card-body".into())
                    .mt_3()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .children(body),
            )
        })
        // The work that runs on once the turn is done, in the latest card (`still`).
        .children(
            (drawn.cards.live.as_ref())
                .filter(|_| turn.latest && status != ReplyStatus::Generating)
                .and_then(|live| working::background_list(&turn.key, live, "動き続けているもの", drawn, cx))
                .map(|list| div().mt_3().child(list)),
        )
        .child(actions(turn, shown, prompt, drawn, cx))
        .children(error.map(|error| {
            div()
                .debug_selector(|| "reply-card-error".into())
                .mt_1()
                .tw_text_xs_by(drawn.scale)
                .text_color(rgb(DESTRUCTIVE))
                .child(format!("再生成できませんでした：{error}"))
        }))
        .into_any_element()
}

/// `rounded-[20px]`.
const CARD_RADIUS: f32 = 20.;

/// A turn's activity (`TurnActivity`): none for a turn done with no step.
fn activity_of(
    turn: &Turn<'_>,
    state: &mut CardState,
    generating: bool,
    drawn: &Drawn<'_>,
    now: Instant,
) -> Option<Activity> {
    // A page's while Claude works: all of them, its answer not shown yet (`pageSteps(entries, generating)`).
    let steps = turn.steps(matches!(turn.of, Of::Page { .. }) && generating);
    if steps.is_empty() && !generating {
        return None;
    }
    let drawn_open = state.open || closing(state.closed_at.as_ref(), now);
    state
        .steps_closed
        .retain(|_, at| now.saturating_duration_since(*at) < closing_time());
    let statuses: Vec<Status> = steps.iter().map(|step| step_status(step, turn.at_work)).collect();
    let hidden = if state.earlier {
        0
    } else {
        steps.len().saturating_sub(STEPS_SHOWN)
    };
    // What the steps say is made only while the timeline is drawn.
    let shown = if drawn_open {
        activity_steps(turn, &steps, &statuses, hidden, state)
    } else {
        Vec::new()
    };
    Some(Activity {
        look: Look::Framed,
        key: turn.key.clone(),
        steps: shown,
        total: steps.len(),
        all: if drawn_open {
            steps.iter().map(|step| step_key(step, turn.start)).collect()
        } else {
            Vec::new()
        },
        done: statuses.iter().filter(|&&s| s == Status::Success).count(),
        errors: statuses.iter().filter(|&&s| s == Status::Error).count(),
        running: generating,
        open: state.open,
        drawn: drawn_open,
        hidden,
        wide: drawn.wide,
        scale: drawn.scale,
    })
}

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
            TranscriptBlock::Text { text } => text,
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

/// A call's tool, its input and its result, as the conversation has them.
struct CallOf<'a> {
    name: &'a str,
    input: &'a str,
    summary: Option<&'a str>,
    result: Option<(&'a str, bool)>,
}

fn call_of<'a>(call: &Call, entries: &'a [TranscriptEntry]) -> CallOf<'a> {
    let result = call.result.and_then(|at| match &entries[at.entry].blocks[at.block] {
        TranscriptBlock::ToolResult { content, is_error, .. } => Some((content.as_str(), *is_error)),
        _ => None,
    });
    match &entries[call.at.entry].blocks[call.at.block] {
        TranscriptBlock::ToolUse {
            name, input, summary, ..
        } => CallOf {
            name,
            input,
            summary: summary.as_deref(),
            result,
        },
        _ => CallOf {
            name: "",
            input: "",
            summary: None,
            result,
        },
    }
}

/// What a step says on its line: the first line of what was said, a skill and its arguments, or a tool and what it
/// worked on.
fn step_title(step: &TurnStep, entries: &[TranscriptEntry]) -> Title {
    match step {
        TurnStep::Said(_) => Title::Said(first_line(said_text(step, entries)).to_owned()),
        TurnStep::Call(call) => {
            let call = call_of(call, entries);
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
    let part = |label: &str, text: &str| Part {
        label: label.to_owned(),
        text: text.to_owned(),
        error: false,
    };
    let call = match step {
        TurnStep::Said(_) => return vec![part("途中の発言", said_text(step, entries))],
        TurnStep::Call(call) => call_of(call, entries),
    };
    let or_none = |text: &str| {
        if text.is_empty() {
            "（出力なし）".to_owned()
        } else {
            text.to_owned()
        }
    };
    let result = |shown: &dyn Fn(&str) -> (String, String)| match call.result {
        None => part("結果", "（まだありません）"),
        Some((content, true)) => Part {
            label: result_label(content, true),
            text: or_none(content),
            error: true,
        },
        Some((content, false)) => {
            let (label, text) = shown(content);
            Part {
                label,
                text,
                error: false,
            }
        }
    };
    if call.name == turns::SKILL_TOOL
        && let Some((_, args)) = turns::skill_call(call.input)
    {
        return vec![
            part("引数", if args.is_empty() { "（なし）" } else { &args }),
            result(&|content| ("結果".to_owned(), or_none(&turns::skill_result_text(content)))),
        ];
    }
    vec![
        part("入力", &pretty(call.input)),
        result(&|content| (result_label(content, false), or_none(content))),
    ]
}

/// The header (`AIResponseHeader`): the orb, who answers and the model; how the turn goes.
fn header(
    turn: &Turn<'_>,
    status: ReplyStatus,
    spin: Spin,
    now: Instant,
    drawn: &Drawn<'_>,
    cx: &Context<Root>,
) -> AnyElement {
    let key = turn.key.as_str();
    let scale = drawn.scale;
    let busy = status == ReplyStatus::Generating;
    let reduced = motion_reduced(cx);
    // `statusLabel ?? STATUS_LABELS[status]`.
    let label = turn.label.unwrap_or_else(|| status_label(status));
    let state = div()
        .debug_selector(|| "reply-card-status".into())
        .flex()
        .flex_none()
        .items_center()
        .gap_3()
        .text_size(chat_px(12., scale))
        .text_color(rgb(MUTED_FG))
        .child(match status {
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
            ReplyStatus::Error => div().text_color(rgb(DESTRUCTIVE)).child(label),
            ReplyStatus::Cancelled => div().text_color(rgb(AMBER)).child(label),
            ReplyStatus::Complete => div().child(label),
        })
        .children(turn.timestamp.clone().map(|at| {
            div()
                .debug_selector(|| "reply-card-time".into())
                .whitespace_nowrap()
                .tabular_nums()
                .child(at)
        }));
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .child(
            div()
                .flex()
                .min_w_0()
                .items_center()
                .gap(px(10.))
                // `icon ?? <Orb />`: the agent's mark (`size-[18px]`) with the Beta feature activity-while-working.
                // An agent this app has no mark for has none.
                .children(match drawn.cards.live {
                    Some(_) => agent_mark_sized(
                        SharedString::from(format!("reply-agent-{key}")),
                        &drawn.cards.agent,
                        ORB,
                    )
                    .map(|mark| mark.debug_selector(|| "reply-agent".into()).into_any_element()),
                    None => Some(orb(key, busy, spin, now, reduced, drawn.layer)),
                })
                .child(
                    div()
                        .debug_selector(|| "reply-card-speaker".into())
                        .min_w_0()
                        .truncate()
                        .text_size(chat_px(13., scale))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(FOREGROUND))
                        .child(drawn.cards.speaker.clone()),
                )
                .children(drawn.cards.model.clone().map(|model| {
                    div()
                        .debug_selector(|| "reply-card-model".into())
                        .min_w_0()
                        .truncate()
                        .text_size(chat_px(12., scale))
                        .text_color(rgb(MUTED_FG))
                        .child(model)
                })),
        )
        .child(state)
        .into_any_element()
}

/// What the header says of how the turn goes (`STATUS_LABELS`).
/// A page's heading in its card (`CardHeading`, `mt-2.5 text-[18px] leading-snug font-semibold`): ✦ before a heading
/// Haiku made (`mr-1.5 text-[0.7em]`).
fn heading(key: &str, title: &TurnTitle, scale: f32) -> impl IntoElement + use<> {
    div()
        .debug_selector(|| "reply-card-heading".into())
        .mt(px(10.))
        .flex()
        .items_baseline()
        .gap(px(6.))
        .text_size(chat_px(18., scale))
        .line_height(gpui::relative(1.375))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(FOREGROUND))
        .when(title.by == "haiku", |b| {
            b.child(
                div()
                    .id(SharedString::from(format!("reply-haiku-{key}")))
                    .flex_none()
                    .text_size(chat_px(18. * 0.7, scale))
                    .text_color(rgb(MUTED_FG))
                    .tooltip(tooltip::text("Haiku が付けた見出し"))
                    .child("✦"),
            )
        })
        .child(div().min_w_0().child(title.text.clone()))
}

fn status_label(status: ReplyStatus) -> &'static str {
    match status {
        ReplyStatus::Generating => "生成中",
        ReplyStatus::Complete => "完了",
        ReplyStatus::Error => "エラー",
        ReplyStatus::Cancelled => "中断",
    }
}

/// The orb's size (`h-[18px] w-[18px]`).
const ORB: f32 = 18.;
/// Its gradient (`conic-gradient(from 200deg, #c7d2fe, #fbcfe8, #fde68a, #a7f3d0, #c7d2fe)`).
const ORB_COLORS: [u32; 5] = [0xc7d2fe, 0xfbcfe8, 0xfde68a, 0xa7f3d0, 0xc7d2fe];
const ORB_FROM: f32 = 200.;
/// A turn of it while its turn is generated (`{ repeat: Infinity, duration: 7, ease: "linear" }`).
const ORB_ROUND: Duration = Duration::from_secs(7);
/// How it goes back to where it stands still (`{ duration: 0.3 }`: a rotation, which framer-motion eases in and out).
const ORB_SETTLE: Tween = Tween::new(300, ease::FRAMER_EASE_IN_OUT);
/// How many wedges of one color each its gradient is painted in.
const ORB_WEDGES: usize = 72;

/// How far the orb has turned, in degrees, `since` it started turning.
fn orb_turned(since: Duration) -> f32 {
    (since.as_secs_f32() / ORB_ROUND.as_secs_f32()).fract() * 360.
}

/// The orb's color `degrees` clockwise from its top, as CSS's conic gradient has it: straight across sRGB between its
/// colors, which are evenly apart from 200° on.
fn orb_color(degrees: f32) -> Hsla {
    let along = ((degrees - ORB_FROM) / 360.).rem_euclid(1.) * 4.;
    let i = (along as usize).min(3);
    let (from, to) = (rgb(ORB_COLORS[i]), rgb(ORB_COLORS[i + 1]));
    let t = along - i as f32;
    gpui::Rgba {
        r: from.r + (to.r - from.r) * t,
        g: from.g + (to.g - from.g) * t,
        b: from.b + (to.b - from.b) * t,
        a: 1.,
    }
    .into()
}

/// Paints the orb at `bounds`, turned `degrees` clockwise (`Orb`): its gradient in wedges, each a little over the next
/// so that no seam shows between them, the drop shadow under it, which turns with it (`0 1px 4px
/// rgba(120,120,160,0.35)`), and the white line inside its edge (`inset 0 0 0 1px rgba(255,255,255,0.45)`).
fn paint_orb(bounds: Bounds<Pixels>, degrees: f32, window: &mut Window) {
    let center = bounds.center();
    let radius = f32::from(bounds.size.width) / 2.;
    let turned = degrees.to_radians();
    let shadow = css_shadow(-turned.sin(), turned.cos(), 4., 0., rgba(0x7878a059));
    window.paint_drop_shadows(bounds, Corners::all(px(radius)), &[shadow]);
    let step = 360. / ORB_WEDGES as f32;
    let at = |degrees: f32| {
        let (sin, cos) = degrees.to_radians().sin_cos();
        point(center.x + px(radius * sin), center.y - px(radius * cos))
    };
    for i in 0..ORB_WEDGES {
        let from = i as f32 * step;
        let mut path = PathBuilder::fill();
        path.add_polygon(&[center, at(from), at(from + step * 0.5), at(from + step * 1.5)], true);
        if let Ok(path) = path.build() {
            window.paint_path(path, orb_color(from + step / 2. - degrees));
        }
    }
    window.paint_quad(gpui::outline(bounds, rgba(0xffffff73), gpui::BorderStyle::Solid).corner_radii(px(radius)));
}

/// How far the orb is turned, in degrees, `gone` after it began to go back from `from` to where it stands still.
fn orb_settling(from: f32, gone: Duration) -> f32 {
    from * (1.
        - ORB_SETTLE
            .ease
            .at(gone.as_secs_f32() / ORB_SETTLE.duration.as_secs_f32()))
}

/// The orb, turned as `degrees` says at the time it is painted: by gpui's clock, it turns on from where it was however
/// often it is drawn, and wherever it went while out of sight.
fn orb_at(degrees: impl Fn(Instant) -> f32 + 'static) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, (), window, cx| paint_orb(bounds, degrees(cx.background_executor().now()), window),
    )
    .flex_none()
    .size(px(ORB))
    .into_any_element()
}

/// The orb: turning while its turn is generated, unless the OS asks for less motion; going back to where it stands
/// still once it is no longer. Its motions only ask for the frames it is painted in.
fn orb(key: &str, busy: bool, spin: Spin, now: Instant, reduced: bool, layer: Option<&Slots>) -> AnyElement {
    match spin {
        Spin::Turning(since) if busy && !reduced => place(
            Motion::new(
                SharedString::from(format!("reply-orb-{key}")),
                Animation::new(ORB_ROUND).repeat(),
                move |_| orb_at(move |now| orb_turned(now.saturating_duration_since(since))),
            ),
            layer,
        ),
        Spin::Settling { from, at } if !busy && !reduced && now.saturating_duration_since(at) < ORB_SETTLE.duration => {
            place(
                Motion::new(
                    SharedString::from(format!("reply-orb-settle-{key}")),
                    Animation::new(ORB_SETTLE.duration),
                    move |_| orb_at(move |now| orb_settling(from, now.saturating_duration_since(at))),
                ),
                layer,
            )
        }
        _ => orb_at(|_| 0.),
    }
}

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
fn shimmer(id: SharedString, label: &'static str, reduced: bool, layer: Option<&Slots>) -> AnyElement {
    let draw = move |position: f32| {
        let word = SharedString::from(label);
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
    let color = |x: f32| mix_oklab(rgb(MUTED_FG).into(), rgb(FOREGROUND).into(), shimmer_lit(position, x));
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

/// The buttons under the card (`AIResponseActions`): copy, and send the message again (only the latest card's, and not
/// while its turn is generated).
fn actions(
    turn: &Turn<'_>,
    status: ReplyStatus,
    prompt: Option<String>,
    drawn: &Drawn<'_>,
    cx: &Context<Root>,
) -> AnyElement {
    let key = turn.key.clone();
    let copied_key = format!("reply-{key}");
    let copied = drawn.copied == Some(copied_key.as_str());
    let busy = status == ReplyStatus::Generating;
    let size = if drawn.wide { 32. } else { 40. };
    let button = |id: String| {
        div()
            .id(SharedString::from(id))
            .h(px(size))
            .min_w(px(size))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(RADIUS_LG))
    };
    let numbers = turn.numbers();
    let copy = button(format!("reply-copy-{key}"))
        .debug_selector(|| "reply-copy".into())
        .cursor_pointer()
        .tooltip(tooltip::text("コピー"))
        .on_click(cx.listener(move |this, _, _, cx| this.copy_reply(&copied_key, &numbers, cx)))
        // `iconBtn`'s `active:scale-[0.94]`, over its `duration-150`.
        .press(0.94, Tween::TRANSITION)
        .hover_along(move |b, along| {
            let color = if copied {
                rgb(EMERALD).into()
            } else {
                mix_oklab(rgb(MUTED_FG).into(), rgb(FOREGROUND).into(), along)
            };
            b.bg(mix_oklab(Hsla::transparent_black(), rgb(SURFACE_HOVER).into(), along))
                .child(pressed_icon(icon(
                    if copied { "code-check" } else { "code-copy" },
                    15.,
                    color,
                )))
        });
    let regenerate = prompt.map(|text| {
        let card = key.clone();
        let spinner = (busy).then(|| {
            place(
                anim::spinner(
                    SharedString::from(format!("reply-retry-{key}")),
                    "reply-retry",
                    15.,
                    alpha(MUTED_FG, 0x4d),
                ),
                drawn.layer,
            )
        });
        button(format!("reply-regenerate-{key}"))
            .debug_selector(|| "reply-regenerate".into())
            .tooltip(tooltip::text("再生成"))
            .when(!busy, |b| {
                b.cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| this.regenerate(&card, text.clone(), cx)))
            })
            // Not while it is disabled (`disabled:pointer-events-none`).
            .press(if busy { 1. } else { 0.94 }, Tween::TRANSITION)
            .hover_along(move |b, along| {
                if busy {
                    return b.children(spinner);
                }
                let color = mix_oklab(rgb(MUTED_FG).into(), rgb(FOREGROUND).into(), along);
                b.bg(mix_oklab(Hsla::transparent_black(), rgb(SURFACE_HOVER).into(), along))
                    .child(pressed_icon(icon("reply-retry", 15., color)))
            })
    });
    div()
        .ml(px(-8.))
        .pt_3()
        .flex()
        .items_center()
        .gap(px(2.))
        .child(copy)
        .children(regenerate)
        .into_any_element()
}

impl Root {
    /// Opens or closes the timeline of the activity of the card `key`.
    pub(super) fn toggle_activity(&mut self, key: &str, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        if let Some(detail) = self.detail_mut() {
            detail.reply_cards.change(key, |state| {
                state.open = !state.open;
                if !state.open {
                    state.closed_at = Some(now);
                }
            });
        }
        cx.notify();
    }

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
        cx.notify();
    }

    /// Opens all the steps of the activity of the card `key` (`expandAll`).
    pub(super) fn open_steps(&mut self, key: &str, steps: &[String], cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut() {
            detail
                .reply_cards
                .change(key, |state| state.steps_open = steps.iter().cloned().collect());
        }
        cx.notify();
    }

    /// Closes all the steps of the activity of the card `key` (`collapseAll`).
    pub(super) fn close_steps(&mut self, key: &str, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        if let Some(detail) = self.detail_mut() {
            detail.reply_cards.change(key, |state| {
                for step in state.steps_open.drain() {
                    state.steps_closed.insert(step, now);
                }
            });
        }
        cx.notify();
    }

    /// Opens or closes the calls of the step `step` of the Stepper in the turn `key` (the Beta feature work-steps).
    pub(super) fn toggle_work_step(&mut self, key: &str, step: &str, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        if let Some(detail) = self.detail_mut() {
            detail.reply_cards.change(key, |state| state.stepper.toggle(step, now));
        }
        cx.notify();
    }

    /// Shows or takes away the steps before the latest of what the agent does in the turn `key` (「ほか N 件の作業」,
    /// 「たたむ」).
    pub(super) fn toggle_peek(&mut self, key: &str, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut() {
            detail.reply_cards.change(key, |state| state.peek_all = !state.peek_all);
        }
        cx.notify();
    }

    /// Opens or folds what the agent wrote while it waits, in the turn `key`.
    pub(super) fn toggle_told(&mut self, key: &str, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut() {
            detail
                .reply_cards
                .change(key, |state| state.told_open = !state.told_open);
        }
        cx.notify();
    }

    /// Shows the earlier steps of the activity of the card `key`.
    pub(super) fn show_earlier_steps(&mut self, key: &str, cx: &mut Context<Self>) {
        if let Some(detail) = self.detail_mut() {
            detail.reply_cards.change(key, |state| state.earlier = true);
        }
        cx.notify();
    }

    /// Copies the Markdown of the agent's texts in the entries `numbers` (`replyMarkdown`), and has the button of the
    /// card `key` say so.
    fn copy_reply(&mut self, key: &str, numbers: &[u64], cx: &mut Context<Self>) {
        let Some(detail) = self.detail_ref() else {
            return;
        };
        let transcript = &detail.transcript;
        let entries = numbers
            .iter()
            .filter_map(|n| n.checked_sub(transcript.start))
            .filter_map(|at| transcript.entries.get(at as usize));
        let text = reply_turns::reply_markdown(entries);
        self.copy_code(key, &text, COPIED_FOR, cx);
    }

    /// Sends `text` to the open session again for the card `key` (`resend`): as a message sent from here, which the
    /// conversation shows until it records it; why it could not be sent is said under the card's buttons.
    fn regenerate(&mut self, key: &str, text: String, cx: &mut Context<Self>) {
        let request_id = self.request_id();
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let Some(detail) = &live.detail else {
            return;
        };
        let session = (detail.transcript.machine.clone(), detail.transcript.session_id.clone());
        let after = detail.transcript.start + detail.transcript.entries.len() as u64;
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
        let (machine, session_id, input, id) = (session.0.clone(), session.1.clone(), text.clone(), request_id.clone());
        let sent = live.send_with(move || ClientToHub::SessionInput {
            request_id: id,
            machine,
            session_id,
            text: input,
            model: None,
            effort: None,
            ultracode: None,
            agent_model: None,
            agent_effort: None,
            files: None,
        });
        let Some(detail) = &mut live.detail else {
            return;
        };
        if sent.is_err() {
            detail.reply_cards.change(key, |state| {
                state.error = Some("Gasho サーバーにつながっていません。".to_owned())
            });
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
            this.update(cx, |this, cx| {
                this.resend_failed(&request_id, "応答がありませんでした。", cx)
            })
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
            let error = result.error.as_deref().unwrap_or("送れませんでした。");
            self.resend_failed(request_id, error, cx);
            return;
        }
        let Some((session, card)) = self.resends.remove(request_id) else {
            return;
        };
        self.change_card(&session, &card, |state| state.sending = false);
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
            self.resend_failed(
                &request_id,
                "送れたかどうか分かりません。会話に出ていなければ、もう一度押してください。",
                cx,
            );
        }
    }

    /// A message sent again by `request_id` was not sent, for `error`: it is no longer shown, and its card says why.
    fn resend_failed(&mut self, request_id: &str, error: &str, cx: &mut Context<Self>) {
        let Some((session, card)) = self.resends.remove(request_id) else {
            return;
        };
        self.change_card(&session, &card, |state| {
            state.sending = false;
            state.error = Some(error.to_owned());
        });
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
            .filter(|detail| detail.transcript.is_for(&session.0, &session.1))
        {
            detail.reply_cards.change(card, change);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_orb_s_gradient_starts_at_200_degrees_and_goes_round_its_colors_evenly() {
        let hex = |c: Hsla| {
            let c = gpui::Rgba::from(c);
            ((c.r * 255.).round() as u32) << 16 | ((c.g * 255.).round() as u32) << 8 | (c.b * 255.).round() as u32
        };
        assert_eq!(hex(orb_color(200.)), 0xc7d2fe);
        assert_eq!(hex(orb_color(290.)), 0xfbcfe8);
        assert_eq!(hex(orb_color(20.)), 0xfde68a);
        assert_eq!(hex(orb_color(110.)), 0xa7f3d0);
        assert_eq!(hex(orb_color(199.999)), 0xc7d2fe);
        // Halfway from #c7d2fe to #fbcfe8, straight across sRGB.
        assert_eq!(hex(orb_color(245.)), 0xe1d1f3);
    }

    // `{ duration: 0.3 }`, by framer-motion's easeInOut: halfway back at half its time.
    #[test]
    fn the_orb_goes_back_to_where_it_stands_still_in_300ms() {
        assert_eq!(orb_settling(120., Duration::ZERO), 120.);
        assert!((orb_settling(120., Duration::from_millis(150)) - 60.).abs() < 1e-3);
        assert_eq!(orb_settling(120., Duration::from_millis(300)), 0.);
    }

    #[test]
    fn the_orb_turns_once_in_seven_seconds() {
        assert_eq!(orb_turned(Duration::ZERO), 0.);
        assert!((orb_turned(Duration::from_millis(1750)) - 90.).abs() < 1e-3);
        assert!((orb_turned(Duration::from_millis(7000 + 3500)) - 180.).abs() < 1e-3);
    }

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

    // gasho-web's `SPRING_PHYSICS`, `STEPS_SHOWN`, the orb's and the shimmer's `transition`, `rounded-[20px]` and
    // `sendCommand`'s timeout.
    #[test]
    fn the_cards_move_and_wait_by_gasho_web_s_values() {
        assert_eq!(agent_activity::SPRING, gasho_gpui::motion::Spring::new(300., 32., 0.6));
        assert_eq!(STEPS_SHOWN, 40);
        assert_eq!(ORB_ROUND, Duration::from_secs(7));
        assert_eq!(ORB_SETTLE, Tween::new(300, ease::FRAMER_EASE_IN_OUT));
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

    /// The open session `status` on a working server connected, with `entries`, the cards on (`cards`).
    fn set(root: &mut Root, status: &str, entries: Value, cards: bool) {
        let features: &[&str] = if cards { &[AI_RESPONSE_CARDS] } else { &[] };
        set_with(root, session(status), entries, features);
    }

    /// The open session `session` (s1) on a working server connected, with `entries`, the Beta features `features` on.
    pub(super) fn set_with(root: &mut Root, session: Value, entries: Value, features: &[&str]) {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = serde_json::from_value(json!([{
            "id": "m1", "name": "box", "connected": true, "sessions": [session]
        }]))
        .expect("a machine");
        let features: Vec<Value> = features
            .iter()
            .map(|id| {
                json!({
                    "id": id, "name": "", "description": "", "epic": "4rtofl/Gasho.Epic#361",
                    "status": "trial", "default": true, "requires": {}, "on": true, "chosen": false, "enabled": true,
                    "missing": []
                })
            })
            .collect();
        live.machines.beta = serde_json::from_value(json!({"channel": "beta", "features": features})).ok();
        let transcript = &mut live.detail.as_mut().expect("the session is open").transcript;
        transcript.loaded = true;
        transcript.entries = serde_json::from_value(entries).expect("the entries");
        transcript.revision += 1;
    }

    fn window<'a>(
        app: &'a mut TestAppContext,
        width: f32,
        status: &str,
        entries: Value,
        cards: bool,
    ) -> (Entity<Root>, &'a mut VisualTestContext) {
        let (root, cx) = window_for_test(app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            set(&mut root, status, entries, cards);
            root
        });
        cx.simulate_resize(size(px(width), px(900.)));
        redraw(&root, cx);
        (root, cx)
    }

    /// The conversation drawn anew: gpui keeps an element's `debug_bounds` from where it last drew it.
    pub(super) fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
        root.update(cx, |root, cx| {
            root.parts.conversation.update(cx, |_, cx| cx.notify());
            cx.notify();
        });
        cx.run_until_parked();
    }

    fn change(root: &Entity<Root>, cx: &mut VisualTestContext, status: &str, entries: Value) {
        root.update(cx, |root, _| set(root, status, entries, true));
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

    // gasho-web's `TurnRows`: with the Beta feature ai-response-cards, what Claude did after a message is in a card
    // under it; without it, the rows as they were.
    #[test]
    fn with_the_beta_feature_a_turn_is_in_a_card_under_its_message_and_without_it_in_rows() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., "idle", conversation(true), false);
        assert!(cx.debug_bounds("reply-card").is_none());
        assert!(cx.debug_bounds("user-row").is_some());

        root.update(cx, |root, _| set(root, "idle", conversation(false), true));
        redraw(&root, cx);
        let card = cx.debug_bounds("reply-card").expect("the card");
        let question = cx.debug_bounds("user-bubble").expect("the first message");
        assert!(card.top() > question.bottom(), "under its message");
        assert!(cx.debug_bounds("reply-card-model").is_some(), "the model in its header");
        // Done, its activity closed: what it did is under its header, closed.
        assert!(cx.debug_bounds("activity-toggle").is_some());
        assert!(cx.debug_bounds("activity-step").is_none());
    }

    // gasho-web's `AIResponse` (`p-4 sm:p-6`, with `p-3.5 sm:p-4` before them in its CSS) and its buttons
    // (`h-8 min-w-8 max-sm:h-10 max-sm:min-w-10`): the card's padding and its buttons are larger in a narrow window.
    #[test]
    fn the_card_s_padding_is_24px_from_640px_wide_16px_below_and_its_buttons_32px_and_40px() {
        for (width, padding, button) in [(1400., 24., 32.), (600., 16., 40.)] {
            let mut app = TestAppContext::single();
            let (_, cx) = window(&mut app, width, "idle", conversation(false), true);
            let card = cx.debug_bounds("reply-card").expect("the card");
            let speaker = cx.debug_bounds("reply-card-speaker").expect("its title");
            // The orb, 18px, and the gap of 10px before the title.
            assert_eq!(speaker.left() - card.left(), px(padding + 18. + 10.), "{width}px");
            let copy = cx.debug_bounds("reply-copy").expect("its copy button");
            assert_eq!(copy.size, size(px(button), px(button)), "{width}px");
            assert_eq!(card.bottom() - copy.bottom(), px(padding), "{width}px");
            // `-ml-2`: the buttons start 8px left of the text.
            assert_eq!(copy.left() - card.left(), px(padding - 8.), "{width}px");
            // The activity's header: `px-3 py-2` inside its 1px border, its button `min-h-8`.
            let activity = cx.debug_bounds("activity").expect("its activity");
            let toggle = cx.debug_bounds("activity-toggle").expect("its header's button");
            assert_eq!(activity.left() - card.left(), px(padding), "{width}px");
            assert_eq!(toggle.left() - activity.left(), px(13.), "{width}px");
            assert_eq!(toggle.top() - activity.top(), px(9.), "{width}px");
            assert_eq!(toggle.size.height, px(32.), "{width}px");
        }
    }

    // gasho-web's `TurnActivity`: open while Claude works on the turn, closed once it is done, and open again on a
    // press; a step opens on its parts.
    #[test]
    fn the_activity_is_open_while_the_turn_is_generated_closes_as_it_ends_and_opens_on_a_press() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., "busy", conversation(false), true);
        assert!(cx.debug_bounds("activity-step").is_some(), "open while it is generated");

        change(&root, cx, "idle", conversation(false));
        cx.executor().advance_clock(closing_time());
        redraw(&root, cx);
        assert!(cx.debug_bounds("activity-step").is_none(), "closed once done");

        click(cx, "activity-toggle");
        cx.executor().advance_clock(closing_time());
        redraw(&root, cx);
        assert!(cx.debug_bounds("activity-step").is_some(), "open on a press");
        assert!(cx.debug_bounds("activity-parts").is_none());
        click(cx, "activity-step");
        cx.executor().advance_clock(closing_time());
        redraw(&root, cx);
        assert!(cx.debug_bounds("activity-parts").is_some(), "a step open on its parts");
    }

    // The orb, the status's shimmer and the pulsing dots go on moving while the turn is generated: in the layer over
    // the conversation, whose frames do not draw the conversation again.
    #[test]
    fn what_moves_in_a_card_moves_over_the_conversation_while_its_turn_is_generated() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., "busy", conversation(false), true);
        let ids = moving(&root, cx);
        for id in ["reply-orb-0", "reply-shimmer-0", "reply-pulse-0", "activity-running-0"] {
            assert!(ids.iter().any(|laid| laid == id), "{id} in {ids:?}");
        }

        change(&root, cx, "idle", conversation(false));
        let ids = moving(&root, cx);
        assert_eq!(
            ids,
            ["reply-orb-settle-0"],
            "the orb goes back to where it stands still"
        );
        cx.executor().advance_clock(ORB_SETTLE.duration);
        redraw(&root, cx);
        assert!(moving(&root, cx).is_empty());
    }

    #[test]
    fn where_the_os_asks_for_less_motion_the_orb_and_the_shimmer_stand_still_and_the_dot_still_pulses() {
        let mut app = TestAppContext::single();
        app.update(|cx| anim::set_motion_reduced(cx, true));
        let (root, cx) = window(&mut app, 1400., "busy", conversation(false), true);
        let ids = moving(&root, cx);
        assert!(
            !ids.iter()
                .any(|id| id.starts_with("reply-orb") || id.starts_with("reply-shimmer")),
            "{ids:?}"
        );
        assert!(ids.iter().any(|id| id == "reply-pulse-0"), "{ids:?}");
    }

    // `useCopy`: the reply's Markdown, Claude's texts a blank line apart, and the button says so for 1.8 seconds.
    #[test]
    fn the_copy_button_copies_claude_s_texts_of_the_turn() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., "idle", conversation(true), true);
        click(cx, "reply-copy");
        assert_eq!(
            cx.read_from_clipboard().and_then(|item| item.text()).as_deref(),
            Some("調べます。\n\n答えです。")
        );
        let copied = root.read_with(cx, |root, _| root.detail_ref().and_then(|d| d.copied.clone()));
        assert_eq!(copied.as_deref(), Some("reply-0"));
    }

    // Only the latest card sends its message again, and not while it is generated.
    #[test]
    fn only_the_latest_card_done_has_a_button_to_send_its_message_again() {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, 1400., "busy", conversation(false), true);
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
        let (root, cx) = window(&mut app, 1400., "idle", conversation(false), true);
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
        let (root, cx) = window(&mut app, 1400., "idle", conversation(false), true);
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
        let (root, cx) = window(&mut app, 1400., "idle", conversation(false), true);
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
        let (_, cx) = window(&mut app, 1400., "idle", entries, true);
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
        let (root, cx) = window(&mut app, 1400., "idle", conversation(false), true);
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            let (connected_tx, connected_rx) = mpsc::channel();
            let client = gasho_gpui::ws::Client::start(
                &format!("http://{addr}"),
                &live.connected.device,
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
