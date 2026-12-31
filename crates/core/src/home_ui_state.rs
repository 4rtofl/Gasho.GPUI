// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the home screen shows, in what order and in which words ([`HomeUiState`]), worked out from the state of the
//! app and the time without drawing it: `src/ui/home.rs` only draws it, in its colors and sizes. The counts it is
//! worked out from are `dashboard`'s, which the screen keeps between frames. The words are in the language the screens
//! are in (`i18n`).

use std::borrow::Cow;
use std::cell::Cell;
use std::collections::{HashMap, HashSet};

use crate::bulk_update::daemon_update_to;
use crate::calendar::day_and_minute;
use crate::dashboard::{
    MemoryMeter, OperationRow, SCREEN_OPERATIONS_ICON, StateCount, StatusSummary, TokenTrend, Trend, compact,
    heatmap_note, memory_meter, operation_icon, operation_text, recent_operations, session_label, session_tokens_title,
    share, token_day_of, tokens_period, usage_total,
};
use crate::i18n::{self, plain};
use crate::local_time::clock_time;
use crate::notify;
use crate::plugin::TileSize;
use crate::reply_turns::{cvp_model_label, cvp_tip, model_cvp, session_cvp};
use crate::state::{GashoNotification, MachineHookEvent, MachineInfo, Machines, SessionInfo, TokenDay};
use crate::usage::{relative_time_changes_in, relative_time_in};
use crate::worktree::basename;

const HOUR: f64 = 3_600_000.;
/// Sessions shown before 「すべて表示」.
pub const SESSIONS_SHOWN: usize = 9;
pub const OPERATIONS_SHOWN: usize = 6;
/// The sessions the breakdown of the tokens lists.
const BREAKDOWN_SESSIONS: usize = 5;

pub const HEATMAP: &str = "token-heatmap";

/// Gasho's own tiles, in their first order.
pub const TILE_IDS: [&str; 12] = [
    "busy",
    "waiting",
    "idle",
    "sent",
    "sessions",
    "notifications",
    "tokens",
    "token-breakdown",
    HEATMAP,
    "operations",
    "machines",
    "memory",
];

/// The tiles of `defaults` in the order `saved`, in which one that is no tile now is passed over.
pub fn arrange_tiles<'a>(defaults: &[&'a str], saved: &[String]) -> Vec<&'a str> {
    let mut order = Vec::with_capacity(defaults.len());
    for id in saved {
        if let Some(&id) = defaults.iter().find(|&&known| known == id)
            && !order.contains(&id)
        {
            order.push(id);
        }
    }
    // A new tile follows its default predecessor even if that predecessor has been moved.
    for (index, &id) in defaults.iter().enumerate() {
        if !order.contains(&id) {
            let to = index.checked_sub(1).map_or(0, |previous| {
                order.iter().position(|&id| id == defaults[previous]).unwrap() + 1
            });
            order.insert(to, id);
        }
    }
    order
}

/// The columns of the grid: as many as hold 210 each with the gaps between them, two at the least.
pub fn columns(width: f32) -> u16 {
    match width {
        w if w < 662. => 2,
        w if w < 888. => 3,
        w if w < 1114. => 4,
        _ => 5,
    }
}

/// The columns a tile takes, by its size.
pub fn span(size: TileSize, columns: u16) -> u16 {
    match (size, columns) {
        (TileSize::Stat, _) => 1,
        (TileSize::Small, 2) => 2,
        (TileSize::Small, _) => 1,
        (TileSize::Medium, _) => 2,
        (TileSize::Large, 2 | 3) => 2,
        (TileSize::Large, c) => c - 1,
    }
}

/// The session cards beside each other in a tile whose inside is `width` wide.
pub fn cards_per_row(width: f32) -> u16 {
    match width {
        w if w >= 896. => 3,
        w if w >= 512. => 2,
        _ => 1,
    }
}

/// The trial features that change what the home shows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HomeFeatures {
    /// senju: the operations of screens are listed.
    pub screens: bool,
    /// prompt-tools: a card says its session uses Fast.
    pub fast: bool,
    /// cvp-model-label: a card's model has 「CVP」 after it.
    pub cvp: bool,
}

/// What the home is worked out from.
#[derive(Debug, Clone)]
pub struct HomeInput<'a, R> {
    pub machines: &'a Machines,
    /// The list of the working servers could not be read, and none has come.
    pub list_unknown: bool,
    /// The sessions shown, in their order ([`crate::dashboard::home_order`]).
    pub sessions: R,
    /// Of `sessions` ([`crate::dashboard::summary_of`]).
    pub summary: &'a StatusSummary,
    /// The instructions sent ([`crate::dashboard::sent_trend`]).
    pub sent: &'a Trend,
    /// The tokens `sessions` used ([`crate::dashboard::token_trend_of`]).
    pub tokens: &'a TokenTrend,
    /// In ms since the epoch.
    pub now: f64,
    /// Of the local time, in seconds east of UTC.
    pub offset: i64,
    /// Every card is shown.
    pub all_sessions: bool,
    /// The rows of screen operations that are open, by their [`ScreenCalls::key`].
    pub open_screens: &'a HashSet<String>,
    pub features: HomeFeatures,
}

/// What the home shows.
#[derive(Debug, Clone, PartialEq)]
pub struct HomeUiState<'a> {
    /// The line under the title.
    pub counts: String,
    /// Whether `counts` is known: its line is kept empty until then.
    pub counts_known: bool,
    /// The sessions online: what [`Self::states`] are shares of.
    pub online: usize,
    /// Working, waiting and idle.
    pub states: [StateTile<'a>; 3],
    pub sent: TrendTile<'a>,
    pub sessions: SessionsTile<'a>,
    /// Those not read, newest first.
    pub notifications: Vec<NotificationCard<'a>>,
    pub tokens: TrendTile<'a>,
    /// None while no tokens were used.
    pub breakdown: Option<Breakdown<'a>>,
    pub heatmap: Heatmap<'a>,
    /// The latest first.
    pub operations: Vec<OperationLine>,
    pub servers: Listed<ServerLine<'a>>,
    pub memory: Listed<MemoryLine<'a>>,
    /// When the earliest relative time shown on the home first reads otherwise (`f64::INFINITY` if none).
    pub redraw_at: f64,
}

/// Why a tile has nothing to list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Nothing {
    /// The list could not be read.
    Unread,
    /// There is nothing, as these words say.
    None(Cow<'static, str>),
}

/// A tile's lines, or why there are none.
#[derive(Debug, Clone, PartialEq)]
pub enum Listed<T> {
    Nothing(Nothing),
    Lines(Vec<T>),
}

/// The states of the sessions a number tile each counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Busy,
    Waiting,
    Idle,
}

/// How many sessions are in a state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StateTile<'a> {
    pub state: State,
    pub id: &'static str,
    pub label: Cow<'static, str>,
    pub icon: &'static str,
    pub count: usize,
    pub names: &'a str,
    /// The number asks for attention.
    pub asks: bool,
}

impl<'a> StateTile<'a> {
    pub fn new(state: State, of: &'a StateCount) -> Self {
        let (id, label, icon) = match state {
            State::Busy => ("busy", "home-busy", "zap"),
            State::Waiting => ("waiting", "home-waiting", "hand"),
            State::Idle => ("idle", "home-idle", "moon"),
        };
        Self {
            state,
            id,
            label: i18n::text(label),
            icon,
            count: of.count,
            names: &of.names,
            asks: state == State::Waiting && of.count > 0,
        }
    }
}

/// A number of the last 24 hours with its steps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrendTile<'a> {
    pub total: u64,
    pub steps: &'a [u64],
    /// The time each step is of.
    pub labels: Vec<String>,
    pub previous: Option<u64>,
    /// The line under the number.
    pub period: Cow<'static, str>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SessionsTile<'a> {
    Nothing(Nothing),
    Cards {
        cards: Vec<SessionCard<'a>>,
        /// The button showing every card or fewer, while there are more than [`SESSIONS_SHOWN`].
        toggle: Option<String>,
    },
}

/// A session's card. The badge of its state is drawn from `machine` and `session`.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionCard<'a> {
    pub machine: &'a MachineInfo,
    pub session: &'a SessionInfo,
    /// How long ago it was active.
    pub active: String,
    pub label: String,
    /// Its repository or folder, its branch and its working server.
    pub place: String,
    pub chips: Vec<Chip>,
    pub tokens: Option<CardTokens>,
    pub cost: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chip {
    pub kind: ChipKind,
    pub label: String,
    /// What the pointer resting on it says.
    pub tip: Option<String>,
}

/// What a chip is of, which its color tells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChipKind {
    Model,
    Effort,
    Ultracode,
    Fast,
    PendingInputs,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardTokens {
    pub amount: String,
    /// What the pointer resting on them says.
    pub tip: Cow<'static, str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotificationCard<'a> {
    pub id: &'a str,
    pub kind: NotificationKind,
    pub title: String,
    pub body: String,
    pub time: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationKind {
    Done,
    /// A permission to answer, or an error.
    Attention,
    Info,
}

/// The last day's tokens by kind and by session.
#[derive(Debug, Clone, PartialEq)]
pub struct Breakdown<'a> {
    /// Input, output, written to the cache and read from it.
    pub kinds: [TokenKind; 4],
    /// The sessions that used the most, the most first.
    pub sessions: Vec<SessionBar<'a>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TokenKind {
    pub name: Cow<'static, str>,
    /// Of the whole, 0 to 1.
    pub part: f32,
    pub amount: String,
    pub share: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SessionBar<'a> {
    pub label: &'a str,
    pub amount: String,
    /// Of the most a session used, 0 to 1.
    pub fill: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Heatmap<'a> {
    /// Why there is none yet.
    None(Cow<'static, str>),
    Days {
        /// By machine id.
        days: &'a HashMap<String, Vec<TokenDay>>,
        /// Today.
        end: String,
        /// How the days are told.
        note: Cow<'static, str>,
    },
}

/// A session an operation opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionPlace {
    pub machine: String,
    pub session_id: String,
}

/// An operation, or a session's screen operations in a row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationLine {
    pub icon: &'static str,
    pub text: String,
    /// Where and when.
    pub under: String,
    /// The session the line opens, or each of its `calls`.
    pub opens: Option<SessionPlace>,
    pub calls: Option<ScreenCalls>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScreenCalls {
    /// What the row is kept open by: its first call, which stays as later ones join it.
    pub key: String,
    /// The calls listed under the row, the latest first, while it is open.
    pub open: Option<Vec<CallLine>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallLine {
    pub icon: &'static str,
    pub text: String,
    pub time: String,
}

/// A working server and how it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerLine<'a> {
    pub name: &'a str,
    pub connected: bool,
    pub facts: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryLine<'a> {
    pub machine: &'a str,
    pub name: &'a str,
    pub memory: MemoryState,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MemoryState {
    Known(MemoryMeter),
    /// The words in its place.
    Unknown(Cow<'static, str>),
}

impl<'a> HomeUiState<'a> {
    pub fn new<'m: 'a, R>(input: HomeInput<'a, R>) -> Self
    where
        R: ExactSizeIterator<Item = (&'m MachineInfo, &'m SessionInfo)>,
    {
        let HomeInput {
            machines,
            list_unknown,
            sessions,
            summary,
            sent,
            tokens,
            now,
            offset,
            all_sessions,
            open_screens,
            features,
        } = input;
        let time = Time {
            now,
            offset,
            changes: Cell::new(f64::INFINITY),
        };
        let none = |says| {
            if list_unknown {
                Nothing::Unread
            } else {
                Nothing::None(i18n::text(says))
            }
        };
        Self {
            counts: i18n::dotted([
                i18n::text_with("home-server-count", [("count", plain(machines.list.len()))]),
                i18n::text_with("home-session-count", [("count", plain(sessions.len()))]),
            ]),
            counts_known: !list_unknown,
            online: summary.online,
            states: [
                StateTile::new(State::Busy, &summary.busy),
                StateTile::new(State::Waiting, &summary.waiting),
                StateTile::new(State::Idle, &summary.idle),
            ],
            sent: TrendTile {
                total: sent.total,
                steps: &sent.steps,
                labels: time.sent_labels(sent.steps.len()),
                previous: sent.previous,
                period: i18n::text("home-last-day"),
            },
            sessions: if sessions.len() == 0 {
                SessionsTile::Nothing(none(if machines.received {
                    "home-sessions-none"
                } else {
                    "home-sessions-loading"
                }))
            } else {
                let count = sessions.len();
                SessionsTile::Cards {
                    cards: sessions
                        .take(if all_sessions { count } else { SESSIONS_SHOWN })
                        .map(|(machine, session)| session_card(machine, session, &time, features))
                        .collect(),
                    toggle: (count > SESSIONS_SHOWN).then(|| {
                        if all_sessions {
                            i18n::text("home-show-less").into()
                        } else {
                            i18n::text_with("home-show-all", [("count", plain(count))])
                        }
                    }),
                }
            },
            notifications: unread_notifications(machines)
                .map(|n| notification_card(n, &time))
                .collect(),
            tokens: TrendTile {
                total: tokens.total,
                steps: &tokens.steps,
                labels: time.token_labels(tokens.steps.len()),
                previous: tokens.previous,
                period: tokens_period(&machines.list),
            },
            breakdown: (tokens.total > 0).then(|| breakdown(tokens)),
            heatmap: heatmap(machines, now),
            operations: recent_operations(&machines.operations, OPERATIONS_SHOWN, features.screens)
                .iter()
                .map(|row| operation_line(machines, row, open_screens, &time))
                .collect(),
            servers: if machines.list.is_empty() {
                Listed::Nothing(none(NO_SERVERS))
            } else {
                Listed::Lines(machines.list.iter().map(|m| server_line(machines, m, &time)).collect())
            },
            memory: if machines.list.is_empty() {
                Listed::Nothing(none(NO_SERVERS))
            } else {
                Listed::Lines(machines.list.iter().map(|m| memory_line(machines, m)).collect())
            },
            redraw_at: time.changes.get(),
        }
    }
}

const NO_SERVERS: &str = "home-machines-none";

/// The time the home is shown at.
struct Time {
    now: f64,
    offset: i64,
    changes: Cell<f64>,
}

impl Time {
    fn ago(&self, at: f64) -> String {
        let next = relative_time_changes_in(at, self.now, self.offset);
        self.changes.set(self.changes.get().min(next));
        relative_time_in(at, self.now, self.offset)
    }

    /// Each 2 hours of the last 24, to the minute.
    fn sent_labels(&self, steps: usize) -> Vec<String> {
        let from = self.now - 24. * HOUR;
        let at = |i: usize| clock_time(from + i as f64 * 2. * HOUR, self.offset);
        (0..steps)
            .map(|i| i18n::text_with("home-time-range", [("from", at(i).into()), ("to", at(i + 1).into())]))
            .collect()
    }

    /// Each 2 hours from the hour 23 hours before this one.
    fn token_labels(&self, steps: usize) -> Vec<String> {
        let from = (self.now / HOUR).floor() * HOUR - 23. * HOUR;
        let at = |i: usize| local_hour(from + i as f64 * 2. * HOUR, self.offset);
        (0..steps)
            .map(|i| i18n::text_with("home-hour-range", [("from", plain(at(i))), ("to", plain(at(i + 1)))]))
            .collect()
    }
}

/// The hour of the day of `at`, `offset` seconds east of UTC (`getHours`).
fn local_hour(at: f64, offset: i64) -> i64 {
    day_and_minute(at, offset).1 / 60
}

fn effort_name(effort: &str) -> Option<&'static str> {
    Some(match effort {
        "low" => "Low",
        "medium" => "Medium",
        "high" => "High",
        "xhigh" => "xHigh",
        "max" => "Max",
        _ => return None,
    })
}

fn session_card<'a>(
    machine: &'a MachineInfo,
    session: &'a SessionInfo,
    time: &Time,
    features: HomeFeatures,
) -> SessionCard<'a> {
    let repo = session.github.as_ref().map_or_else(
        || basename(&session.cwd).to_owned(),
        |g| format!("{}/{}", g.owner, g.name),
    );
    let branch = session
        .git_branch
        .clone()
        .filter(|b| !(b == "HEAD" && session.github.is_none()));
    let chip = |kind, label: String| Chip { kind, label, tip: None };
    let model = session.model.as_deref().map(|model| {
        let model = model.trim_end_matches(" (default)");
        let cvp = model_cvp(model, session_cvp(session, features.cvp));
        Chip {
            kind: ChipKind::Model,
            label: cvp_model_label(model, cvp),
            tip: cvp.map(cvp_tip),
        }
    });
    let effort = session.effort.as_deref().and_then(effort_name);
    let chips = [
        model,
        effort.map(|effort| chip(ChipKind::Effort, effort.into())),
        session.ultracode.then(|| chip(ChipKind::Ultracode, "Ultracode".into())),
        (features.fast && session.fast).then(|| chip(ChipKind::Fast, "Fast".into())),
        (session.pending_inputs > 0).then(|| {
            chip(
                ChipKind::PendingInputs,
                i18n::text_with("home-queued", [("count", plain(session.pending_inputs))]),
            )
        }),
    ];
    let tokens = session.tokens.as_ref().map(usage_total).filter(|t| *t > 0);
    SessionCard {
        machine,
        session,
        active: session
            .last_activity_at
            .map_or_else(|| "-".to_owned(), |at| time.ago(at)),
        label: session_label(session),
        place: i18n::in_a_row([Some(repo), branch, Some(machine.name.clone())].into_iter().flatten()),
        chips: chips.into_iter().flatten().collect(),
        tokens: tokens.map(|t| CardTokens {
            amount: i18n::text_with("home-session-tokens", [("total", compact(t).into())]),
            tip: session_tokens_title(session),
        }),
        cost: (session.cost_usd)
            .map(|cost| i18n::text_with("home-cost", [("cost", i18n::decimal(&format!("{cost:.2}")).into())])),
    }
}

/// The unread notifications the home shows, newest first: those of a working server no longer registered too, as
/// gasho-web shows them.
pub fn unread_notifications(machines: &Machines) -> impl Iterator<Item = &GashoNotification> {
    machines.home_notifications().filter(|n| !n.read)
}

/// `text` with each run of white space, line breaks too, as one space (`white-space: normal`).
pub fn collapse_spaces(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn notification_card<'a>(n: &'a GashoNotification, time: &Time) -> NotificationCard<'a> {
    NotificationCard {
        id: &n.id,
        kind: match n.kind.as_str() {
            "done" => NotificationKind::Done,
            "permission" | "error" => NotificationKind::Attention,
            _ => NotificationKind::Info,
        },
        title: notify::title_of(n),
        // As the browser lays out a paragraph: its line breaks and runs of spaces are one space, so that two lines
        // are cut of the whole.
        body: n.body.as_deref().map(collapse_spaces).unwrap_or_default(),
        time: time.ago(n.at),
    }
}

/// Of `tokens` of which some were used.
fn breakdown(tokens: &TokenTrend) -> Breakdown<'_> {
    let kind = |name, n: u64| TokenKind {
        name: i18n::text(name),
        part: n as f32 / tokens.total as f32,
        amount: compact(n),
        share: share(n, tokens.total),
    };
    let max = tokens.by_session.first().map_or(0, |t| t.total);
    Breakdown {
        kinds: [
            kind("home-tokens-input", tokens.by_kind.input),
            kind("home-tokens-output", tokens.by_kind.output),
            kind("home-tokens-cache-write", tokens.by_kind.cache_write),
            kind("home-tokens-cache-read", tokens.by_kind.cache_read),
        ],
        sessions: tokens
            .top(BREAKDOWN_SESSIONS)
            .iter()
            .map(|t| SessionBar {
                label: &t.label,
                amount: compact(t.total),
                fill: if max > 0 {
                    (t.total as f32 / max as f32).max(0.02)
                } else {
                    0.
                },
            })
            .collect(),
    }
}

fn heatmap(machines: &Machines, now: f64) -> Heatmap<'_> {
    let Some(days) = &machines.token_days else {
        return Heatmap::None(i18n::text("home-heatmap-loading"));
    };
    if days.values().flatten().all(|day| day.1 == 0) {
        return Heatmap::None(i18n::text(if machines.token_days_reported {
            "home-heatmap-none"
        } else {
            "home-heatmap-outdated"
        }));
    }
    Heatmap::Days {
        days,
        end: token_day_of(now),
        note: heatmap_note(&machines.list),
    }
}

/// Where an operation was asked for, and the session it opens while that is listed.
fn operation_place(machines: &Machines, e: &MachineHookEvent) -> (String, Option<SessionPlace>) {
    let machine = machines.list.iter().find(|m| m.id == e.machine);
    let session = machine.and_then(|m| m.sessions.iter().find(|s| s.session_id == e.session_id));
    let place = match session {
        Some(s) => session_label(s),
        None if e.session_id.is_empty() || e.event == "Gasho:session.remove" => match machine {
            Some(m) => m.name.clone(),
            None if e.event.starts_with("Gasho:plugin.") => i18n::text("home-operation-of-plugin").into(),
            None => String::new(),
        },
        None => i18n::text("home-operation-of-ended").into(),
    };
    let opens = machine.zip(session).map(|(m, s)| SessionPlace {
        machine: m.id.clone(),
        session_id: s.session_id.clone(),
    });
    (place, opens)
}

fn operation_line(machines: &Machines, row: &OperationRow, open: &HashSet<String>, time: &Time) -> OperationLine {
    let latest = row.latest();
    let (place, opens) = operation_place(machines, latest);
    let calls = match row {
        OperationRow::One(_) => None,
        OperationRow::Screen(calls) => {
            let first = calls[calls.len() - 1];
            let key = format!("{}/{}/{}", first.machine, first.session_id, first.at);
            let open = open.contains(&key).then(|| {
                calls
                    .iter()
                    .map(|e| CallLine {
                        icon: operation_icon(&e.event).unwrap_or(SCREEN_OPERATIONS_ICON),
                        text: operation_text(e),
                        time: time.ago(e.at),
                    })
                    .collect()
            });
            Some(ScreenCalls { key, open })
        }
    };
    OperationLine {
        icon: row.icon(),
        text: row.text(),
        under: format!("{place} · {}", time.ago(latest.at)),
        opens,
        calls,
    }
}

fn server_line<'a>(machines: &Machines, m: &'a MachineInfo, time: &Time) -> ServerLine<'a> {
    let facts = if m.connected {
        let shown = m.sessions.iter().filter(|s| s.managed && m.lists(s)).count();
        let facts = i18n::dotted(
            [
                i18n::text("common-connected").into_owned(),
                i18n::text_with("home-machine-sessions", [("count", plain(shown))]),
            ]
            .into_iter()
            .chain(m.daemon_version.as_ref().map(|v| format!("gasho-daemon {v}"))),
        );
        if daemon_update_to(m, machines.latest.as_ref()).is_some() {
            i18n::text_with("home-machine-can-update", [("facts", facts.into())])
        } else {
            facts
        }
    } else {
        let when = m.last_seen.map_or_else(|| "-".to_owned(), |at| time.ago(at));
        i18n::text_with("home-machine-offline", [("when", when.into())])
    };
    ServerLine {
        name: &m.name,
        connected: m.connected,
        facts,
    }
}

fn memory_line<'a>(machines: &Machines, m: &'a MachineInfo) -> MemoryLine<'a> {
    let memory = match machines.memory.get(&m.id) {
        _ if !m.connected => MemoryState::Unknown(i18n::text("common-offline")),
        Some(memory) => MemoryState::Known(memory_meter(memory)),
        None => MemoryState::Unknown(i18n::text("home-memory-unsupported")),
    };
    MemoryLine {
        machine: &m.id,
        name: &m.name,
        memory,
    }
}
