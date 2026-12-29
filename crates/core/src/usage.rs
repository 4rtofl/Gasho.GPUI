// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The numbers the session screen's footer and its usage details show, as gasho-web's `lib/plan-usage.ts` and
//! `components/memory-meters.tsx` work them out, and the relative times of the screen.

use crate::i18n::{self, dates, plain};
use crate::state::{
    ANTIGRAVITY, AntigravityUsage, CLAUDE, CODEX, CodexLimits, DbWriteFailure, MachineInfo, MachineMemory,
    MachineUsage, PlanLimits, PlanUsage, PlanUsageWindow, SessionInfo, UsageWindow,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Normal,
    Warn,
    Danger,
}

/// How a share in use is colored: from 70% a warning, from 90% a danger.
pub fn tone(percent: f64) -> Tone {
    if percent >= 90. {
        Tone::Danger
    } else if percent >= 70. {
        Tone::Warn
    } else {
        Tone::Normal
    }
}

/// A share as it is shown: whole, within 0-100.
pub fn clamp_percent(percent: f64) -> u32 {
    percent.floor().clamp(0., 100.) as u32
}

/// Tokens in a few characters ("64k", "1.2M").
pub fn short_tokens(n: u64) -> String {
    let trim = |v: f64| {
        if v >= 100. {
            format!("{}", v.round())
        } else {
            let s = format!("{v:.1}");
            s.strip_suffix(".0").map_or(s.clone(), str::to_owned)
        }
    };
    match n {
        1_000_000.. => format!("{}M", trim(n as f64 / 1_000_000.)),
        1000.. => format!("{}k", trim(n as f64 / 1000.)),
        _ => n.to_string(),
    }
}

/// The share of the memory in use, whole, within 0-100.
pub fn memory_percent(memory: &MachineMemory) -> u32 {
    if memory.total <= 0. {
        return 0;
    }
    (memory.used / memory.total * 100.).round().clamp(0., 100.) as u32
}

/// "17.0 / 32.0 GB".
pub fn memory_amount(memory: &MachineMemory) -> String {
    const GB: f64 = 1024. * 1024. * 1024.;
    format!("{:.1} / {:.1} GB", memory.used / GB, memory.total / GB)
}

/// The memory's level: from 80% a caution, from 90% a warning, as gasho-web's meters color it.
pub fn memory_tone(percent: u32) -> Tone {
    if percent >= 90 {
        Tone::Danger
    } else if percent >= 80 {
        Tone::Warn
    } else {
        Tone::Normal
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LimitKind {
    FiveHour,
    SevenDay,
    SevenDaySonnet,
    Model,
    /// A window of the plan Codex uses that is not 5 hours: named by its length.
    Window,
}

/// A limit of the plan, as the footer and the details show it (gasho-web's `LimitRow`).
#[derive(Debug, Clone, PartialEq)]
pub struct LimitRow {
    pub kind: LimitKind,
    /// The details' name of it ("週の上限（Fable）").
    pub label: String,
    /// The model's name, for a model's weekly limit.
    pub model: Option<String>,
    /// The length of its window as the footer names it ("30日"), for a limit of Codex.
    pub span: Option<String>,
    /// Its window is a week long.
    pub weekly: bool,
    /// The group of Antigravity's models it is of, when the footer names it (it shows more than one group).
    pub group: Option<String>,
    pub percent: f64,
    pub resets_at: Option<f64>,
    /// When it was read from Claude.ai, for a row older than the rest ([`LimitsView::Shown`]).
    pub at: Option<f64>,
}

impl LimitRow {
    /// The footer's name of it (gasho-web's `shortLabel`): "5時間", "週", "Fable 週", "30日", and on a phone "5h", "週",
    /// "Fable", "30日"; one of a group of Antigravity's models it names ("Gemini Models 5時間").
    pub fn short_label(&self, phone: bool) -> String {
        match &self.group {
            Some(group) => format!("{group} {}", self.limit_name(phone)),
            None => self.limit_name(phone),
        }
    }

    fn limit_name(&self, phone: bool) -> String {
        let model = self.model.as_deref().unwrap_or_default();
        match self.kind {
            LimitKind::FiveHour if phone => "5h".into(),
            LimitKind::FiveHour => i18n::text("usage-five-hours").into(),
            LimitKind::SevenDay => i18n::text("usage-week").into(),
            LimitKind::SevenDaySonnet if phone => "Sonnet".into(),
            LimitKind::SevenDaySonnet => i18n::text_with("usage-model-week", [("model", "Sonnet".into())]),
            LimitKind::Model if phone => model.into(),
            LimitKind::Model => i18n::text_with("usage-model-week", [("model", model.into())]),
            LimitKind::Window => (self.span.clone()).unwrap_or_else(|| i18n::text("usage-limit").into()),
        }
    }

    /// The share to show: none once its window has been reset, when the share read before no longer holds (gasho-web's
    /// `shownPercent`).
    pub fn shown_percent(&self, now: f64) -> Option<u32> {
        self.resets_at
            .is_none_or(|at| at > now)
            .then(|| clamp_percent(self.percent))
    }
}

/// Where the limits shown come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LimitSource {
    /// Read from Claude.ai with get_usage.
    Usage,
    /// Reported through the status line, with a session's reply.
    StatusLine,
}

/// The limits to show (gasho-web's `LimitsView`).
#[derive(Debug, Clone, PartialEq)]
pub enum LimitsView {
    /// No Claude.ai plan, so no limits.
    NoPlan,
    /// As of `at`, from `source`; the rows read from Claude.ai before then have their own time.
    Shown {
        source: LimitSource,
        at: f64,
        rows: Vec<LimitRow>,
    },
}

impl LimitsView {
    pub fn rows(&self) -> &[LimitRow] {
        match self {
            Self::NoPlan => &[],
            Self::Shown { rows, .. } => rows,
        }
    }
}

/// The limits to show, from what was read from Claude.ai (`read`) or what the latest reply of a session reported
/// (`reported`), whichever is newer: the status line has no limits of single models, so those read before stay, with
/// when they were read. `None` while neither tells anything.
pub fn limits_view(read: Option<&PlanUsage>, reported: Option<&PlanLimits>) -> Option<LimitsView> {
    // Not available to get_usage: no plan, or a login whose token may not read the usage (setup-token), whose replies
    // still bring the limits to the status line.
    let usage = read.filter(|u| u.available);
    let line = reported.filter(|r| usage.is_none_or(|u| u.at < r.at));
    let (source, at) = match (line, usage) {
        (Some(line), _) => (LimitSource::StatusLine, line.at),
        (None, Some(usage)) => (LimitSource::Usage, usage.at),
        (None, None) => return read.map(|_| LimitsView::NoPlan),
    };
    // What was read is older than the rest while the status line is newer.
    let older = line.and(usage).map(|u| u.at);
    let from_line = |w: Option<&UsageWindow>| {
        w.map(|w| PlanUsageWindow {
            percent: w.percent,
            resets_at: (w.resets_at > 0.).then_some(w.resets_at),
        })
    };
    let mut rows = Vec::new();
    let mut add = |kind, label: String, model: Option<&str>, window: Option<PlanUsageWindow>, from_usage: bool| {
        if let Some(w) = window {
            rows.push(LimitRow {
                kind,
                label,
                model: model.map(str::to_owned),
                span: None,
                weekly: kind != LimitKind::FiveHour,
                group: None,
                percent: w.percent,
                resets_at: w.resets_at,
                at: older.filter(|_| from_usage),
            });
        }
    };
    let five_hour = line.and_then(|l| from_line(l.five_hour.as_ref()));
    let seven_day = line.and_then(|l| from_line(l.seven_day.as_ref()));
    let (five_read, seven_read) = (five_hour.is_none(), seven_day.is_none());
    add(
        LimitKind::FiveHour,
        i18n::text("usage-five-hour-limit").into(),
        None,
        five_hour.or_else(|| usage.and_then(|u| u.five_hour.clone())),
        five_read,
    );
    add(
        LimitKind::SevenDay,
        i18n::text("usage-week-limit-all").into(),
        None,
        seven_day.or_else(|| usage.and_then(|u| u.seven_day.clone())),
        seven_read,
    );
    add(
        LimitKind::SevenDaySonnet,
        i18n::text_with("usage-week-limit-of", [("name", "Sonnet".into())]),
        None,
        usage.and_then(|u| u.seven_day_sonnet.clone()),
        true,
    );
    for m in usage.map_or(&[][..], |u| u.models.as_slice()) {
        add(
            LimitKind::Model,
            i18n::text_with("usage-week-limit-of", [("name", m.name.as_str().into())]),
            Some(m.name.as_str()),
            Some(PlanUsageWindow {
                percent: m.percent,
                resets_at: m.resets_at,
            }),
            true,
        );
    }
    Some(LimitsView::Shown { source, at, rows })
}

/// Whether the session shows the limits of a Claude.ai plan: one of Claude Code, unless it runs with an API connection
/// (4rtofl/Gasho.Epic#715), which has none.
pub fn on_claude_plan(machine: &MachineInfo, session: &SessionInfo) -> bool {
    session.agent() == CLAUDE
        && !machine
            .session_account(session)
            .filter(|_| machine.can_pick(CLAUDE))
            .is_some_and(|a| a.api.is_some())
}

/// The limits the session shows: those of the plan its own agent uses (Claude.ai's for Claude Code, ChatGPT's for
/// Codex), with its own account. A session never shows another agent's, nor another account's.
pub fn session_limit_rows(machine: &MachineInfo, session: &SessionInfo, read: Option<&PlanUsage>) -> Vec<LimitRow> {
    if on_claude_plan(machine, session) {
        return limits_view(read, latest_reported(machine, session)).map_or_else(Vec::new, |v| v.rows().to_vec());
    }
    match session.agent() {
        CODEX => codex_limit_rows(session.codex_limits.as_ref()),
        _ => vec![],
    }
}

/// The usage of an account of the agent in a line, as its row in the account list and the launch's account picker
/// show it ("5時間 12% · 週 40%"): Claude.ai's 5-hour and weekly limits, Codex's windows. `None` when none is known, or
/// each has been reset by `now` (ms) since it was read, as gasho-web's `accountUsageLine` (`shownPercent`) leaves out.
pub fn account_usage_line(known: Option<&MachineUsage>, agent: &str, now: f64) -> Option<String> {
    let known = known?;
    let rows = match agent {
        CLAUDE => limits_view(known.usage.as_ref(), None)?
            .rows()
            .iter()
            .filter(|r| matches!(r.kind, LimitKind::FiveHour | LimitKind::SevenDay))
            .cloned()
            .collect(),
        CODEX => codex_limit_rows(known.codex.as_ref()),
        _ => vec![],
    };
    let rows: Vec<_> = rows.iter().filter(|r| r.resets_at.is_none_or(|at| at > now)).collect();
    (!rows.is_empty()).then(|| {
        i18n::in_a_row(rows.iter().map(|r| {
            let percent = format!("{}%", clamp_percent(r.percent));
            format!("{} {}", r.short_label(false), i18n::apart(&percent))
        }))
    })
}

/// The limits of an account of Antigravity (gasho-web's `antigravityRows`): the 5-hour and weekly ones of each group of
/// models, named with the group as agy names it. With `model` (the name of the session's model), those of its group
/// only; all, each named in the footer too, when no group has it.
pub fn antigravity_rows(usage: Option<&AntigravityUsage>, model: Option<&str>) -> Vec<LimitRow> {
    let groups = usage.map_or(&[][..], |u| u.groups.as_slice());
    let own: Vec<_> = groups
        .iter()
        .filter(|g| model.is_some_and(|m| g.models.iter().any(|n| n == m)))
        .collect();
    let named = own.is_empty() && groups.len() > 1;
    let shown = if own.is_empty() { groups.iter().collect() } else { own };
    shown
        .into_iter()
        .flat_map(|g| {
            [
                (LimitKind::FiveHour, "usage-five-hour-limit-of", &g.five_hour),
                (LimitKind::SevenDay, "usage-week-limit-of", &g.weekly),
            ]
            .into_iter()
            .filter_map(|(kind, label, w)| {
                let w = w.as_ref()?;
                Some(LimitRow {
                    kind,
                    label: i18n::text_with(label, [("name", g.name.as_str().into())]),
                    model: None,
                    span: None,
                    weekly: kind == LimitKind::SevenDay,
                    group: named.then(|| g.name.clone()),
                    percent: w.percent,
                    resets_at: w.resets_at,
                    at: None,
                })
            })
        })
        .collect()
}

/// An account of Antigravity's usage, a line for each group of models (gasho-web's `antigravityUsageLines`): "Gemini
/// Models 5時間 12% · 週 40%". None when agy told no group (not logged in), or the limits of each have been reset by
/// `now` since.
pub fn antigravity_usage_lines(known: Option<&MachineUsage>, now: f64) -> Vec<String> {
    let groups = known
        .and_then(|k| k.antigravity.as_ref())
        .map_or(&[][..], |u| u.groups.as_slice());
    groups
        .iter()
        .filter_map(|g| {
            let one = AntigravityUsage {
                at: 0.,
                groups: vec![g.clone()],
            };
            let parts: Vec<_> = antigravity_rows(Some(&one), None)
                .iter()
                .filter_map(|r| {
                    let percent = format!("{}%", r.shown_percent(now)?);
                    Some(format!("{} {}", r.short_label(false), i18n::apart(&percent)))
                })
                .collect();
            (!parts.is_empty()).then(|| format!("{} {}", i18n::starting(&g.name), i18n::in_a_row(parts)))
        })
        .collect()
}

/// The name of the model a session of Antigravity runs on, as agy names it (as its groups of models name it too).
pub fn agy_model_name<'a>(machine: &'a MachineInfo, session: &'a SessionInfo) -> Option<&'a str> {
    let id = session.model.as_deref()?;
    let listed = machine
        .agents
        .get(ANTIGRAVITY)
        .and_then(|a| a.models.iter().find(|m| m.id == id));
    Some(listed.map_or(id, |m| m.name.as_str()))
}

/// The minutes of a week.
const WEEK: u64 = 10_080;

/// A window's length in the footer's words: "5時間", "週", "30日".
pub fn span_name(minutes: f64) -> String {
    let minutes = minutes.round() as u64;
    match minutes {
        WEEK => i18n::text("usage-week").into(),
        m if m > 0 && m % 1440 == 0 => i18n::text_with("usage-span-days", [("count", plain(m / 1440))]),
        m if m > 0 && m % 60 == 0 => i18n::text_with("usage-span-hours", [("count", plain(m / 60))]),
        m => i18n::text_with("usage-span-minutes", [("count", plain(m))]),
    }
}

/// What the limit of a window of `minutes` is called, of `name` (a model, or a group of them) where it is of that alone:
/// 「週の上限」, 「週の上限（Fable）」.
pub fn window_limit_name(minutes: f64, name: Option<&str>) -> String {
    let week = minutes.round() as u64 == WEEK;
    let span = || ("span", span_name(minutes).into());
    match name {
        None if week => i18n::text("usage-week-limit").into(),
        None => i18n::text_with("usage-span-limit", [span()]),
        Some(name) if week => i18n::text_with("usage-week-limit-of", [("name", name.into())]),
        Some(name) => i18n::text_with("usage-span-limit-of", [span(), ("name", name.into())]),
    }
}

/// The limits of the plan Codex uses (`SessionInfo::codex_limits`), named by the length of their windows: the plans
/// differ in them (the free plan has a single one of 30 days, the paid ones of 5 hours and a week).
pub fn codex_limit_rows(limits: Option<&CodexLimits>) -> Vec<LimitRow> {
    let Some(limits) = limits else {
        return vec![];
    };
    [&limits.primary, &limits.secondary]
        .into_iter()
        .flatten()
        .map(|w| {
            let span = w.minutes.map(span_name);
            let weekly = w.minutes.is_some_and(|minutes| minutes.round() as u64 == WEEK);
            LimitRow {
                kind: if w.minutes == Some(300.) {
                    LimitKind::FiveHour
                } else {
                    LimitKind::Window
                },
                label: match &span {
                    None => i18n::text("usage-plan-limit").into(),
                    Some(_) if weekly => i18n::text("usage-week-limit").into(),
                    Some(span) => i18n::text_with("usage-span-limit", [("span", span.as_str().into())]),
                },
                model: None,
                span,
                weekly,
                group: None,
                percent: w.percent,
                resets_at: w.resets_at,
                at: None,
            }
        })
        .collect()
}

/// Codex's plan as ChatGPT names it ("Plus"); Codex's own word for a plan not known here, none for "unknown".
pub fn codex_plan_name(plan: Option<&str>) -> Option<String> {
    let plan = plan.filter(|p| !p.is_empty() && *p != "unknown")?;
    Some(
        match plan {
            "free" => "Free",
            "go" => "Go",
            "plus" => "Plus",
            "pro" => "Pro",
            "prolite" => "Pro Lite",
            "team" => "Team",
            "business" => "Business",
            "enterprise" => "Enterprise",
            "edu" => "Edu",
            other => other,
        }
        .into(),
    )
}

/// The limits the footer shows, with their shares: all but Sonnet's week (gasho-web's `footerRows`), and none whose
/// window has been reset since.
pub fn footer_rows(rows: &[LimitRow], now: f64) -> Vec<(&LimitRow, u32)> {
    rows.iter()
        .filter(|r| r.kind != LimitKind::SevenDaySonnet)
        .filter_map(|r| Some((r, r.shown_percent(now)?)))
        .collect()
}

/// The latest limits a session of the machine reported that runs with the same account as `session`: those are the
/// account's.
pub fn latest_reported<'a>(machine: &'a MachineInfo, session: &SessionInfo) -> Option<&'a PlanLimits> {
    let account = machine.account_of(session);
    machine
        .sessions
        .iter()
        .filter(|s| s.agent() == session.agent() && machine.account_of(s) == account)
        .filter_map(|s| s.limits.as_ref())
        .max_by(|a, b| a.at.total_cmp(&b.at))
}

/// How long ago `at` (ms since the epoch) was, as the screen says it: gasho-web's `relativeTime` ("たった今", "2 分前",
/// "3 時間前", and past a day the days of the calendar here: "昨日", "一昨日", "5 日前").
pub fn relative_time(at: f64, now: f64) -> String {
    relative_time_in(at, now, crate::local_time::offset_seconds((now / 1000.) as i64))
}

/// [`relative_time`] with the days of the calendar `offset` seconds east of UTC.
pub fn relative_time_in(at: f64, now: f64, offset: i64) -> String {
    let ago = now - at;
    let (count, [past, future]) = match ago.abs() {
        a if a < 45_000. => return i18n::text("time-just-now").into(),
        a if a < HOUR_MS => (half_up(ago / MINUTE_MS), ["time-minutes-ago", "time-minutes-later"]),
        a if a < DAY_MS => (half_up(ago / HOUR_MS), ["time-hours-ago", "time-hours-later"]),
        _ => {
            let days = day_number(now, offset) - day_number(at, offset);
            match days {
                0 => return i18n::text("time-today").into(),
                1 => return i18n::text("time-yesterday").into(),
                2 => return i18n::text("time-two-days-ago").into(),
                -1 => return i18n::text("time-tomorrow").into(),
                -2 => return i18n::text("time-in-two-days").into(),
                _ => (days, ["time-days-ago", "time-days-later"]),
            }
        }
    };
    let id = if count >= 0 { past } else { future };
    i18n::text_with(id, [("count", plain(count.abs()))])
}

const MINUTE_MS: f64 = 60_000.;
const HOUR_MS: f64 = 3_600_000.;
const DAY_MS: f64 = 86_400_000.;

/// `x` rounded, a half away from now: `Math.round` of the time to come, which is negative for one passed.
fn half_up(x: f64) -> i64 {
    if x >= 0. {
        (x + 0.5).floor() as i64
    } else {
        -((-x + 0.5).floor() as i64)
    }
}

/// The date of `at` `offset` seconds east of UTC, as a count of days.
fn day_number(at: f64, offset: i64) -> i64 {
    ((at + offset as f64 * 1000.) / DAY_MS).floor() as i64
}

/// When [`relative_time`] of `at` first reads otherwise after `now`.
pub fn relative_time_changes(at: f64, now: f64) -> f64 {
    relative_time_changes_in(at, now, crate::local_time::offset_seconds((now / 1000.) as i64))
}

/// [`relative_time_changes`] with the days of the calendar `offset` seconds east of UTC.
pub fn relative_time_changes_in(at: f64, now: f64, offset: i64) -> f64 {
    let ago = now - at;
    if ago < -45_000. {
        // A time still to come, from a clock ahead of this one: looked at again each second until it is near.
        return now + 1000.;
    }
    if ago < 45_000. {
        return at + 45_000.;
    }
    let next = |step: f64, until: f64| {
        let shown = (ago / step + 0.5).floor();
        (at + (shown + 0.5) * step).min(at + until)
    };
    if ago < HOUR_MS {
        return next(MINUTE_MS, HOUR_MS);
    }
    if ago < DAY_MS {
        return next(HOUR_MS, DAY_MS);
    }
    // The next midnight here.
    (day_number(now, offset) + 1) as f64 * DAY_MS - offset as f64 * 1000.
}

/// How long ago `since` was, for something still going on (gasho-web's `elapsedTime`: "40秒", "12分", "1時間5分",
/// "2日").
pub fn elapsed_time(since: f64, now: f64) -> String {
    let seconds = ((now - since) / 1000.).max(0.).floor() as u64;
    if seconds < 60 {
        return i18n::text_with("time-seconds", [("count", plain(seconds))]);
    }
    let minutes = seconds / 60;
    if minutes < 60 {
        return i18n::text_with("time-minutes", [("count", plain(minutes))]);
    }
    let hours = minutes / 60;
    match (hours, minutes % 60) {
        (24.., _) => i18n::text_with("time-days", [("count", plain(hours / 24))]),
        (_, 0) => i18n::text_with("time-hours", [("count", plain(hours))]),
        (_, m) => i18n::text_with("time-hours-minutes", [("hours", plain(hours)), ("minutes", plain(m))]),
    }
}

/// When [`elapsed_time`] since `since` first reads otherwise after `now`.
pub fn elapsed_time_changes(since: f64, now: f64) -> f64 {
    let seconds = ((now - since) / 1000.).max(0.).floor();
    let step = match seconds as u64 {
        0..60 => 1.,
        60..86_400 => 60.,
        _ => 86_400.,
    };
    since + ((seconds / step).floor() + 1.) * step * 1000.
}

/// What the 端末 screen says while gasho-hub cannot write to its database (hub.db): since when, what is lost, what to check.
pub fn db_write_warning(failure: &DbWriteFailure, now: f64) -> String {
    i18n::text_with(
        "usage-db-not-written",
        [
            ("since", elapsed_time(failure.since, now).into()),
            ("last", relative_time(failure.at, now).into()),
            ("error", failure.error.as_str().into()),
        ],
    )
}

/// When a limit starts again, here (gasho-web's `resetLabel`): "17:00 にリセット" today, "11月18日（水）17:00 にリセット"
/// after; or that it has.
pub fn reset_label(resets_at: f64, now: f64) -> String {
    reset_label_in(
        resets_at,
        now,
        crate::local_time::offset_seconds((resets_at / 1000.) as i64),
    )
}

/// [`reset_label`] in the time `offset` seconds east of UTC.
pub fn reset_label_in(resets_at: f64, now: f64, offset: i64) -> String {
    if resets_at <= now {
        return i18n::text("usage-reset-done").into();
    }
    let (day, minute) = local_minute(to_minute(resets_at), offset);
    let time = format!("{}:{:02}", minute / 60, minute % 60);
    if day == local_minute(now, offset).0 {
        return i18n::text_with("usage-reset-at", [("time", time.into())]);
    }
    let (_, month, date) = crate::dashboard::civil_from_days(day);
    // 1970-01-01 was a Thursday.
    let weekday = dates::weekday((day + 4).rem_euclid(7) as usize);
    i18n::text_with(
        "usage-reset-on",
        [
            ("date", dates::month_day(month, date).into()),
            ("weekday", weekday.into()),
            ("time", time.into()),
        ],
    )
}

/// The footer's short word on a reset (gasho-web's `shortReset`): how long until it for the 5-hour limit ("2h00m 後"),
/// the day of it for the others ("11/29 まで"; the time, "17:00 まで", when it is today).
pub fn short_reset(kind: LimitKind, resets_at: f64, now: f64) -> String {
    short_reset_in(
        kind,
        resets_at,
        now,
        crate::local_time::offset_seconds((resets_at / 1000.) as i64),
    )
}

/// [`short_reset`] in the time `offset` seconds east of UTC.
pub fn short_reset_in(kind: LimitKind, resets_at: f64, now: f64, offset: i64) -> String {
    if kind == LimitKind::FiveHour {
        let minutes = ((resets_at - now) / MINUTE_MS).round().max(0.) as i64;
        let time = format!("{}h{:02}m", minutes / 60, minutes % 60);
        return i18n::text_with("usage-reset-in", [("time", time.into())]);
    }
    let (day, minute) = local_minute(to_minute(resets_at), offset);
    let until = if day == local_minute(now, offset).0 {
        format!("{}:{:02}", minute / 60, minute % 60)
    } else {
        let (_, month, date) = crate::dashboard::civil_from_days(day);
        format!("{month}/{date}")
    };
    i18n::text_with("usage-reset-until", [("time", until.into())])
}

/// A reset time to the nearest minute (gasho-web's `toMinute`): Claude.ai gives one limit 13:59:59.7 and the next
/// 14:00:00, which are the same.
fn to_minute(at: f64) -> f64 {
    (at / MINUTE_MS).round() * MINUTE_MS
}

/// The day (since 1970-01-01) and the minute of it of `at`, `offset` seconds east of UTC.
fn local_minute(at: f64, offset: i64) -> (i64, i64) {
    let minutes = (at / MINUTE_MS).floor() as i64 + offset.div_euclid(60);
    (minutes.div_euclid(1440), minutes.rem_euclid(1440))
}

/// An ISO 8601 time in UTC or with an offset ("2026-01-02T03:04:05.678Z"), as ms since the epoch.
pub fn parse_iso(ts: &str) -> Option<f64> {
    let (date, rest) = ts.split_once('T')?;
    let mut ymd = date.split('-').map(|p| p.parse::<i64>().ok());
    let (y, mo, d) = (ymd.next()??, ymd.next()??, ymd.next()??);
    let (time, offset) = match rest.find(['Z', '+', '-']) {
        Some(at) => (&rest[..at], &rest[at..]),
        None => (rest, "Z"),
    };
    let mut hms = time.split(':');
    let h: i64 = hms.next()?.parse().ok()?;
    let mi: i64 = hms.next()?.parse().ok()?;
    let s: f64 = hms.next().unwrap_or("0").parse().ok()?;
    let offset_minutes = match offset {
        "Z" | "" => 0,
        o => {
            let sign = if o.starts_with('-') { -1 } else { 1 };
            let o = o[1..].replace(':', "");
            let hours = o.len().min(2);
            let (oh, om) = (o.get(..hours)?, o.get(hours..)?);
            let om = if om.is_empty() { 0 } else { om.parse::<i64>().ok()? };
            sign * (oh.parse::<i64>().ok()? * 60 + om)
        }
    };
    // Days from the civil date (Howard Hinnant's algorithm).
    let y = if mo <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (mo + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let minutes = days * 1440 + h * 60 + mi - offset_minutes;
    Some(minutes as f64 * 60_000. + s * 1000.)
}

/// `at` (ms since the epoch) as an ISO 8601 time in UTC, as JavaScript's `toISOString` writes it:
/// "2026-01-02T03:04:05.500Z".
pub fn iso_time(at: f64) -> String {
    let ms = at.floor() as i64;
    let (days, ms) = (ms.div_euclid(86_400_000), ms.rem_euclid(86_400_000));
    // The civil date of the days (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{:03}Z",
        ms / 3_600_000,
        ms / 60_000 % 60,
        ms / 1000 % 60,
        ms % 1000
    )
}

/// Now, in ms since the epoch.
pub fn now_ms() -> f64 {
    web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map_or(0., |d| d.as_millis() as f64)
}
