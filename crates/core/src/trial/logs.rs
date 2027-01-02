// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The run logs read from the settings (the trial feature log-view, 4rtofl/Gasho.Epic#2233): whose can be read, what of
//! it is asked for, and how far it was read. Nothing of it is written in the app's own run log.

use std::borrow::Cow;
use std::ops::Range;

use gasho_log::{Level, line_text};

pub use gasho_gpui_protocol::logs::{LogGet, LogLevel, LogLine, LogPage, LogRefusal, LogTarget};

use crate::calendar::iso_date;
use crate::i18n;
use crate::schedule::{Clock, day_of, start_of_day};
use crate::state::Machines;
use crate::trial::machines::{DAEMON, Part, SENJU};

/// How many lines are asked for at once.
pub const PAGE: u32 = 200;
/// How long the words looked for can be, in characters.
pub const MOST_WORDS: usize = 200;
/// A log is kept for so many days before today.
pub const DAYS: i64 = 30;
/// After how many pages with no line in them, each asked for by itself, the person is asked whether to go on.
const EMPTY_PAGES: u32 = 8;
const SECOND_MS: i64 = 1000;

/// One whose log there is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    pub part: Part,
    pub name: String,
    pub standing: Standing,
}

/// Whether a log can be read now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    Ready,
    Offline,
    /// It does not say that its log can be read: it, or the gasho-hub between, is an older one.
    Outdated,
}

impl Standing {
    fn of(connected: bool, can: bool) -> Self {
        match (connected, can) {
            (false, _) => Self::Offline,
            (true, false) => Self::Outdated,
            (true, true) => Self::Ready,
        }
    }
}

/// Those whose logs there are: each gasho-daemon, gasho-hub, and each gasho-senju; none until gasho-hub told of them.
/// `online`: whether gasho-hub answers; `direct`: this app is connected to the one gasho-daemon itself, with no gasho-hub
/// between.
pub fn sources(machines: &Machines, online: bool, direct: bool) -> Vec<Source> {
    let named = |name: &str, program: &str| i18n::dotted([name, program]);
    let mut all: Vec<Source> = (machines.list.iter())
        .map(|m| Source {
            part: Part::Daemon(m.id.clone()),
            name: named(&m.name, DAEMON),
            standing: Standing::of(online && m.connected, m.can_read_logs),
        })
        .collect();
    if direct || (all.is_empty() && machines.server.is_none()) {
        return all;
    }
    all.push(Source {
        part: Part::Hub,
        name: i18n::text("setup-relay").into_owned(),
        standing: Standing::of(
            online,
            machines.server.as_ref().is_some_and(|server| server.can_read_logs),
        ),
    });
    all.extend(machines.senju.iter().flatten().map(|s| Source {
        part: Part::Senju(s.id.clone()),
        name: named(&s.name, SENJU),
        standing: Standing::of(online && s.connected, s.can_read_logs),
    }));
    all
}

/// The program whose log that of `part` is, as it is called at a terminal.
fn program(part: &Part) -> &'static str {
    match part {
        Part::Daemon(_) => "gasho-daemon",
        Part::Senju(_) => "gasho-senju",
        Part::Hub => "gasho-hub",
    }
}

/// What prints the log of `part` at a terminal of its machine.
pub fn command(part: &Part) -> String {
    format!("{} logs", program(part))
}

/// What is to be updated for the log of `part` to be read: its program, and the gasho-hub between, where there is one.
pub fn programs(part: &Part, direct: bool) -> Vec<Cow<'static, str>> {
    let own = (*part != Part::Hub).then(|| program(part).into());
    let between = (!direct).then(|| i18n::text("setup-relay"));
    own.into_iter().chain(between).collect()
}

/// What of a log is shown.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Filters {
    /// Lines that matter as much as this or more; none for all.
    pub level: Option<LogLevel>,
    words: String,
    /// The days it is shown from and to, both in it, as days since 1970-01-01 where the app runs.
    since: Option<i64>,
    until: Option<i64>,
}

impl Filters {
    pub fn words(&self) -> &str {
        &self.words
    }

    /// Lines with `words` in them, as typed.
    pub fn set_words(&mut self, words: &str) {
        self.words = words.trim().chars().take(MOST_WORDS).collect();
    }

    pub fn since(&self) -> Option<i64> {
        self.since
    }

    pub fn until(&self) -> Option<i64> {
        self.until
    }

    /// From `day` on. The last day is not before it.
    pub fn set_since(&mut self, day: Option<i64>) {
        self.since = day;
        self.until = self.until.map(|until| day.map_or(until, |day| until.max(day)));
    }

    /// Up to `day`. The first day is not after it.
    pub fn set_until(&mut self, day: Option<i64>) {
        self.until = day;
        self.since = self.since.map(|since| day.map_or(since, |day| since.min(day)));
    }

    /// Whether some lines are left out.
    pub fn any(&self) -> bool {
        *self != Self::default()
    }

    /// Asks for the page of the log of `part` after `cursor`, or the newest.
    pub fn ask(&self, part: &Part, request_id: String, cursor: Option<&str>, clock: Clock) -> LogGet {
        let (target, machine, device) = match part {
            Part::Daemon(id) => (LogTarget::Daemon, Some(id.clone()), None),
            Part::Senju(id) => (LogTarget::Senju, None, Some(id.clone())),
            Part::Hub => (LogTarget::Hub, None, None),
        };
        LogGet {
            request_id,
            target,
            machine,
            device,
            cursor: cursor.map(str::to_owned),
            since: self.since.map(|day| start_of_day(day, clock)),
            until: self.until.map(|day| start_of_day(day + 1, clock)),
            level: self.level,
            text: Some(self.words.clone()).filter(|words| !words.is_empty()),
            limit: PAGE,
        }
    }
}

/// The days to pick from at `now`, as [`Filters`] has them: today, and those before it that a log is kept for.
pub fn days(now: i64, clock: Clock) -> Vec<i64> {
    let today = day_of(now, clock);
    (0..=DAYS).map(|before| today - before).collect()
}

/// How far a log was read.
#[derive(Debug, Default)]
pub struct Reading {
    lines: Vec<LogLine>,
    skipped: u64,
    cursor: Option<String>,
    at: At,
    /// How many pages in a row had no line, since a line came or the person went on.
    empty: u32,
}

/// What comes next of a log being read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum At {
    /// A page is to be asked for: the newest, or the one after what was read.
    #[default]
    Wanted,
    /// It is asked for by this id.
    Asked(String),
    /// There are older lines, for once the end of what was read comes into view.
    More,
    /// There may be older lines, but none came in [`EMPTY_PAGES`]: for once the person goes on.
    Searched,
    /// There are no older lines.
    End,
    Failed(Failure),
}

/// Why a page did not come.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    Offline,
    Outdated,
    /// The log is not kept.
    Off,
    Unreadable,
    NoAnswer,
}

impl Failure {
    /// Why `page` has no lines; none where it was read.
    fn of(page: &LogPage) -> Option<Self> {
        Some(match page.reason {
            Some(LogRefusal::Offline) => Self::Offline,
            Some(LogRefusal::Unsupported) => Self::Outdated,
            Some(LogRefusal::Off) => Self::Off,
            Some(LogRefusal::Timeout) => Self::NoAnswer,
            Some(LogRefusal::Invalid | LogRefusal::Unreadable) => Self::Unreadable,
            None if page.error.is_some() => Self::Unreadable,
            None => return None,
        })
    }
}

impl Reading {
    /// The lines read, the newest first.
    pub fn lines(&self) -> &[LogLine] {
        &self.lines
    }

    /// How many lines could not be read by the one asked.
    pub fn skipped(&self) -> u64 {
        self.skipped
    }

    pub fn at(&self) -> &At {
        &self.at
    }

    /// What the page to be asked for is asked for by; none for the newest.
    pub fn cursor(&self) -> Option<&str> {
        self.cursor.as_deref()
    }

    /// The page wanted is asked for by `id`.
    pub fn asked(&mut self, id: String) {
        self.at = At::Asked(id);
    }

    /// Takes `page`, where it is the one waited for: how many lines it brought. Any other, as one asked for before what
    /// is shown was changed, is passed over.
    pub fn take(&mut self, page: &LogPage) -> Option<usize> {
        if self.at != At::Asked(page.request_id.clone()) {
            return None;
        }
        if let Some(why) = Failure::of(page) {
            self.at = At::Failed(why);
            return Some(0);
        }
        if page.cursor.is_some() && page.cursor == self.cursor {
            // It goes no further: going on from there would ask for the same page without an end.
            self.at = At::Failed(Failure::Unreadable);
            return Some(0);
        }
        self.skipped += page.skipped;
        self.lines.extend_from_slice(&page.lines);
        self.cursor.clone_from(&page.cursor);
        self.at = if self.cursor.is_none() {
            At::End
        } else if !page.lines.is_empty() {
            self.empty = 0;
            At::More
        } else if self.empty < EMPTY_PAGES {
            self.empty += 1;
            At::Wanted
        } else {
            At::Searched
        };
        Some(page.lines.len())
    }

    /// Goes on to older lines, or tries again what failed: whether there is anything to go on to.
    pub fn go_on(&mut self) -> bool {
        let goes = matches!(self.at, At::More | At::Searched | At::Failed(_));
        if goes {
            self.at = At::Wanted;
            self.empty = 0;
        }
        goes
    }

    /// The one asked is gone: what was asked for, or did not come, is to be asked for again once it is back.
    pub fn cut_off(&mut self) {
        if matches!(self.at, At::Asked(_) | At::Failed(_)) {
            self.at = At::Wanted;
        }
    }

    /// No answer came to what was asked for by `id`: whether that was still waited for.
    pub fn give_up(&mut self, id: &str) -> bool {
        let waited = matches!(&self.at, At::Asked(asked) if asked == id);
        if waited {
            self.at = At::Failed(Failure::NoAnswer);
        }
        waited
    }
}

/// `line` as the command writes it, 「2027-01-02 12:04:05.678 warn hub: …」, and where its level is in that.
pub fn written(line: &LogLine, clock: Clock) -> (String, Range<usize>) {
    let level = match line.level {
        LogLevel::Error => Level::Error,
        LogLevel::Warn => Level::Warn,
        LogLevel::Info => Level::Info,
        LogLevel::Debug => Level::Debug,
    };
    let source = line.source.as_deref().unwrap_or_default();
    let mut text = line_text(line.at, clock(line.at) * SECOND_MS, level, source, &line.text);
    let from = text.match_indices(' ').nth(1).map_or(0, |(space, _)| space + 1);
    let level = from..from + level.as_str().len();
    if source.is_empty() {
        // The colon after the part of the program that wrote it, which is not told.
        text.replace_range(level.end + 1..level.end + 3, "");
    }
    (text, level)
}

/// `lines`, the newest first, as the command prints them: the oldest first.
pub fn exported(lines: &[LogLine], clock: Clock) -> String {
    (lines.iter().rev()).map(|line| written(line, clock).0 + "\n").collect()
}

/// What the file `part`'s lines are written in at `now` is first called.
pub fn file_name(part: &Part, now: i64, clock: Clock) -> String {
    format!("{}-{}.log", program(part), iso_date(day_of(now, clock)))
}
