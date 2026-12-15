// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the home screen's tiles show, worked out from the machines as gasho-web's `views/home.tsx`,
//! `components/memory-meters.tsx`, `components/ui/activity-heatmap.tsx` and `lib/token-days.ts` work it out: the
//! sessions by state, the instructions sent and the tokens used in the last 24 hours, a year of tokens per day, the
//! latest operations and the memory of each working server.

use std::collections::HashMap;

use crate::state::{
    CODEX, MachineHookEvent, MachineInfo, MachineMemory, SessionInfo, SessionStatus, TokenDay, TokenUsage,
};
use crate::worktree::{basename, shown_status};

const HOUR: f64 = 3_600_000.;
const DAY_MS: f64 = 86_400_000.;
/// Japan Standard Time, which the days of `token.days` are of.
const JST: f64 = 9. * HOUR;

/// The sessions the home screen shows: those started from Gasho, waiting first, then working, then idle (offline last),
/// the latest activity first within each.
pub fn home_sessions(machines: &[MachineInfo]) -> Vec<(&MachineInfo, &SessionInfo)> {
    home_order(machines)
        .into_iter()
        .map(|(m, s)| (&machines[m], &machines[m].sessions[s]))
        .collect()
}

/// Positions of [`home_sessions`] for the home screen to keep while the list stays unchanged.
pub fn home_order(machines: &[MachineInfo]) -> Vec<(usize, usize)> {
    let order = |m: &MachineInfo, s: &SessionInfo| match (m.connected, shown_status(s)) {
        (true, SessionStatus::Waiting) => 0,
        (true, SessionStatus::Busy) => 1,
        (true, SessionStatus::Idle) => 2,
        _ => 3,
    };
    let mut rows: Vec<_> = machines
        .iter()
        .enumerate()
        .flat_map(|(m, machine)| {
            machine
                .sessions
                .iter()
                .enumerate()
                .filter(|(_, s)| s.managed && machine.lists(s))
                .map(move |(s, _)| (m, s))
        })
        .collect();
    rows.sort_by(|&(am, a), &(bm, b)| {
        let (am, bm) = (&machines[am], &machines[bm]);
        let (a, b) = (&am.sessions[a], &bm.sessions[b]);
        order(am, a).cmp(&order(bm, b)).then_with(|| {
            let at = |s: &SessionInfo| s.last_activity_at.unwrap_or(0.);
            at(b).total_cmp(&at(a))
        })
    });
    rows
}

/// The name a session goes by on the home screen: the name given to one started from Gasho, else its title.
pub fn session_label(s: &SessionInfo) -> String {
    let given = |v: &Option<String>| v.as_deref().filter(|v| !v.is_empty()).map(str::to_owned);
    if s.managed
        && let Some(name) = given(&s.name)
    {
        return name;
    }
    given(&s.title)
        .or_else(|| given(&s.name))
        .or_else(|| Some(basename(&s.cwd).to_owned()).filter(|b| !b.is_empty()))
        .unwrap_or_else(|| s.session_id.chars().take(8).collect())
}

/// How many sessions are in a state, and which.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StateCount {
    pub count: usize,
    /// "なし", one or two names, or two and how many more.
    pub names: String,
}

/// The sessions of the working servers online by state, out of `online` sessions.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StatusSummary {
    pub online: usize,
    /// Working: busy, or idle with work running in the background.
    pub busy: StateCount,
    pub waiting: StateCount,
    pub idle: StateCount,
}

pub fn status_summary(machines: &[MachineInfo]) -> StatusSummary {
    summary_of(home_sessions(machines))
}

/// The counts and the first two names of each state, in home screen order.
pub fn summary_of<'a>(rows: impl IntoIterator<Item = (&'a MachineInfo, &'a SessionInfo)>) -> StatusSummary {
    let mut summary = StatusSummary::default();
    for (machine, session) in rows {
        if !machine.connected {
            continue;
        }
        summary.online += 1;
        let count = match shown_status(session) {
            SessionStatus::Busy => &mut summary.busy,
            SessionStatus::Waiting => &mut summary.waiting,
            SessionStatus::Idle => &mut summary.idle,
            SessionStatus::Unknown => continue,
        };
        count.count += 1;
        match count.count {
            1 => count.names = session_label(session),
            2 => {
                count.names.push('、');
                count.names.push_str(&session_label(session));
            }
            _ => {}
        }
    }
    for state in [&mut summary.busy, &mut summary.waiting, &mut summary.idle] {
        match state.count {
            0 => state.names = "なし".into(),
            1 | 2 => {}
            n => state.names.push_str(&format!(" ほか {} 件", n - 2)),
        }
    }
    summary
}

/// A count over the last 24 hours, in twelve 2-hour steps, and over the 24 hours before when that is known.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Trend {
    pub total: u64,
    pub steps: Vec<u64>,
    pub previous: Option<u64>,
}

/// The instructions sent from Gasho in the last 24 hours before `now` (ms since the epoch): their times as gasho-hub
/// told them (`sent_at`), or, from an older gasho-hub that tells none, those of the `Gasho:session.input` operations.
/// The 24 hours before are known when fewer times than the most kept are on hand, or the oldest is older than 48 hours.
pub fn sent_trend(operations: &[MachineHookEvent], sent_at: Option<&[f64]>, now: f64) -> Trend {
    let from_operations: Vec<f64>;
    let sent = match sent_at {
        Some(times) => times,
        None => {
            from_operations = operations
                .iter()
                .filter(|e| e.event == crate::state::SENT_EVENT)
                .map(|e| e.at)
                .collect();
            &from_operations
        }
    };
    let start = now - 24. * HOUR;
    let steps: Vec<u64> = (0..12)
        .map(|i| {
            let from = start + i as f64 * 2. * HOUR;
            sent.iter().filter(|&&at| at >= from && at < from + 2. * HOUR).count() as u64
        })
        .collect();
    let (kept, oldest) = match sent_at {
        Some(times) => (times.len(), times.first().copied()),
        None => (operations.len(), operations.first().map(|e| e.at)),
    };
    let covered = kept < crate::state::MAX_OPERATIONS || oldest.unwrap_or(now) <= now - 48. * HOUR;
    let previous = covered.then(|| sent.iter().filter(|&&at| at >= now - 48. * HOUR && at < start).count() as u64);
    Trend {
        total: steps.iter().sum(),
        steps,
        previous,
    }
}

pub fn usage_total(u: &TokenUsage) -> u64 {
    u.input + u.output + u.cache_write + u.cache_read
}

/// A session's tokens of the last 24 hours.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionTokens {
    pub machine: String,
    pub session_id: String,
    pub label: String,
    pub total: u64,
}

/// The tokens the shown sessions used in the last 24 hours (the current hour and the 23 before it).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TokenTrend {
    pub total: u64,
    /// Twelve 2-hour steps, oldest first.
    pub steps: Vec<u64>,
    pub by_kind: TokenUsage,
    /// The most first.
    pub by_session: Vec<SessionTokens>,
    /// The 24 hours before, when any tokens were used then.
    pub previous: Option<u64>,
}

impl TokenTrend {
    /// The `n` sessions that used the most.
    pub fn top(&self, n: usize) -> &[SessionTokens] {
        &self.by_session[..self.by_session.len().min(n)]
    }
}

pub fn token_trend(rows: &[(&MachineInfo, &SessionInfo)], now: f64) -> TokenTrend {
    token_trend_of(rows.iter().copied(), now)
}

pub fn token_trend_of<'a>(rows: impl IntoIterator<Item = (&'a MachineInfo, &'a SessionInfo)>, now: f64) -> TokenTrend {
    let hour_now = (now / HOUR).floor() * HOUR;
    let start = hour_now - 23. * HOUR;
    let mut steps = vec![0u64; 12];
    let mut by_kind = TokenUsage::default();
    let mut by_session = Vec::new();
    let mut previous = 0;
    for (machine, s) in rows {
        let mut mine = 0;
        for (hour, u) in &s.token_hours {
            let n = usage_total(u);
            if *hour >= start && *hour <= hour_now {
                let i = (((hour - start) / (2. * HOUR)).floor() as usize).min(11);
                steps[i] += n;
                by_kind.input += u.input;
                by_kind.output += u.output;
                by_kind.cache_write += u.cache_write;
                by_kind.cache_read += u.cache_read;
                mine += n;
            } else if *hour >= start - 24. * HOUR && *hour < start {
                previous += n;
            }
        }
        if mine > 0 {
            by_session.push(SessionTokens {
                machine: machine.id.clone(),
                session_id: s.session_id.clone(),
                label: session_label(s),
                total: mine,
            });
        }
    }
    // Stable: sessions that used as much keep the order they are shown in.
    by_session.sort_by_key(|s| std::cmp::Reverse(s.total));
    TokenTrend {
        total: usage_total(&by_kind),
        steps,
        by_kind,
        by_session,
        previous: (previous > 0).then_some(previous),
    }
}

/// Whether the tokens counted may hold Codex's too: Codex can be started on a working server (gasho-web's
/// `countsCodex`). The days do not say which agent they are of, so the words say both.
pub fn counts_codex(machines: &[MachineInfo]) -> bool {
    machines.iter().any(|m| m.offers(CODEX))
}

/// What the tokens tile's total holds, under it.
pub fn tokens_period(machines: &[MachineInfo]) -> &'static str {
    if counts_codex(machines) {
        "過去24時間（Claude Code と Codex）"
    } else {
        "過去24時間（サブエージェントを含む）"
    }
}

/// The note under the heatmap, on how its days are told and what they hold.
pub fn heatmap_note(machines: &[MachineInfo]) -> &'static str {
    if counts_codex(machines) {
        "日本時間で1日を区切っています。Claude Code はサブエージェントを含み、Codex はサブエージェントを除きます。"
    } else {
        "日本時間で1日を区切っています（サブエージェントを含む）。"
    }
}

/// What a session card's count of tokens holds, as its tooltip tells.
pub fn session_tokens_title(s: &SessionInfo) -> &'static str {
    if s.agent() == CODEX {
        "このセッションでこれまでに使ったトークン（サブエージェントを除く）"
    } else {
        "このセッションでこれまでに使ったトークン（サブエージェントを含む）"
    }
}

/// A number at a glance, as `Intl.NumberFormat("ja-JP", { notation: "compact", maximumFractionDigits: 1 })` writes it
/// from ten thousand on: 1,847 / 7.6万 / 14万 / 1.2億.
pub fn compact(n: u64) -> String {
    if n < 10_000 {
        return grouped(n);
    }
    const UNITS: [(f64, &str); 3] = [(1e4, "万"), (1e8, "億"), (1e12, "兆")];
    let mut at = UNITS.iter().rposition(|(size, _)| n as f64 >= *size).unwrap_or(0);
    let mut tenths = (n as f64 / UNITS[at].0 * 10.).round();
    // 9999.96万 rounds to the next unit's 1.
    if tenths >= 100_000. && at + 1 < UNITS.len() {
        at += 1;
        tenths = (n as f64 / UNITS[at].0 * 10.).round();
    }
    let whole = (tenths / 10.).floor() as u64;
    let fraction = tenths as u64 % 10;
    let whole = grouped(whole);
    if fraction == 0 {
        format!("{whole}{}", UNITS[at].1)
    } else {
        format!("{whole}.{fraction}{}", UNITS[at].1)
    }
}

/// 1847 → "1,847".
pub fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// A share in percent with one decimal; one too small for that is not shown as 0.
pub fn share(part: u64, whole: u64) -> String {
    let pct = if whole > 0 {
        part as f64 / whole as f64 * 100.
    } else {
        0.
    };
    if pct > 0. && pct < 0.1 {
        return "0.1% 未満".into();
    }
    let rounded = (pct * 10.).round() / 10.;
    if rounded.fract() == 0. {
        format!("{rounded:.0}%")
    } else {
        format!("{rounded:.1}%")
    }
}

/// Days since 1970-01-01 of a date (Howard Hinnant's `days_from_civil`).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The date of a number of days since 1970-01-01.
pub(crate) fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { yoe + era * 400 + 1 } else { yoe + era * 400 }, m, d)
}

/// "2026-12-08" as days since 1970-01-01.
pub fn day_number(date: &str) -> Option<i64> {
    let mut parts = date.get(..10)?.split('-');
    let (y, m, d) = (parts.next()?, parts.next()?, parts.next()?);
    let [y, m, d] = [y, m, d].map(|p| p.parse::<i64>().ok());
    Some(days_from_civil(y?, m?, d?))
}

fn date_of(day: i64) -> String {
    let (y, m, d) = civil_from_days(day);
    format!("{y:04}-{m:02}-{d:02}")
}

/// The day (YYYY-MM-DD, Japan Standard Time) a moment (ms since the epoch) falls on.
pub fn token_day_of(at: f64) -> String {
    date_of(((at + JST) / DAY_MS).floor() as i64)
}

/// 0 for Sunday.
fn weekday(day: i64) -> i64 {
    (day + 4).rem_euclid(7)
}

/// A day of the heatmap: its column (week) and row (weekday, Sunday first).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeatCell {
    pub column: usize,
    pub row: usize,
    pub date: String,
    pub value: u64,
    /// 0 for none, then 1 to 4 by the quarter of the days with any that it is in.
    pub level: u8,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Heatmap {
    pub columns: usize,
    /// Column by column, Sunday first, up to the last day.
    pub cells: Vec<HeatCell>,
    pub total: u64,
    /// The day that had the most, when any had some.
    pub best: Option<(String, u64)>,
    /// Where a month starts, by column, with its name ("3月").
    pub months: Vec<(usize, String)>,
}

/// The tokens per day of all working servers together in `columns` weeks up to `end` (YYYY-MM-DD), the last column
/// ending with it.
pub fn heatmap(days: &HashMap<String, Vec<TokenDay>>, end: &str, columns: usize) -> Heatmap {
    let mut values: HashMap<i64, u64> = HashMap::new();
    for TokenDay(date, tokens) in days.values().flatten() {
        if let Some(day) = day_number(date) {
            *values.entry(day).or_default() += tokens;
        }
    }
    let Some(end_day) = day_number(end) else {
        return Heatmap::default();
    };
    let first = end_day - weekday(end_day) - (columns as i64 - 1) * 7;
    let mut cells = Vec::new();
    for column in 0..columns {
        for row in 0..7 {
            let day = first + (column * 7 + row) as i64;
            if day <= end_day {
                cells.push(HeatCell {
                    column,
                    row,
                    date: date_of(day),
                    value: values.get(&day).copied().unwrap_or(0),
                    level: 0,
                });
            }
        }
    }
    let mut used: Vec<u64> = cells.iter().map(|c| c.value).filter(|&v| v > 0).collect();
    used.sort_unstable();
    let quantile = |p: f64| {
        used.get(((p * used.len() as f64).floor() as usize).min(used.len().saturating_sub(1)))
            .copied()
            .unwrap_or(0)
    };
    let (t1, t2, t3) = (quantile(0.25), quantile(0.5), quantile(0.75));
    for cell in &mut cells {
        cell.level = match cell.value {
            0 => 0,
            v if v <= t1 => 1,
            v if v <= t2 => 2,
            v if v <= t3 => 3,
            _ => 4,
        };
    }
    let mut best: Option<&HeatCell> = None;
    for cell in &cells {
        if best.is_none_or(|b| cell.value > b.value) {
            best = Some(cell);
        }
    }
    let month = |day: i64| civil_from_days(day).1;
    let mut months = Vec::new();
    let (mut previous, mut last_labelled) = (-1, -9_i64);
    for column in 0..columns {
        let m = month(first + column as i64 * 7);
        if m == previous {
            continue;
        }
        let labelled = if previous == -1 {
            columns > 6 && month(first + 14) == m
        } else {
            column as i64 - last_labelled >= 3 && column + 2 <= columns
        };
        if labelled {
            months.push((column, format!("{m}月")));
            last_labelled = column as i64;
        }
        previous = m;
    }
    Heatmap {
        columns,
        total: cells.iter().map(|c| c.value).sum(),
        best: best.filter(|b| b.value > 0).map(|b| (b.date.clone(), b.value)),
        cells,
        months,
    }
}

/// How far a working server's memory is used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryLevel {
    Normal,
    /// 80% and over.
    Caution,
    /// 90% and over.
    Warning,
}

impl MemoryLevel {
    /// What is written beside the percent, besides its color.
    pub fn word(self) -> Option<&'static str> {
        match self {
            Self::Normal => None,
            Self::Caution => Some("注意"),
            Self::Warning => Some("警告"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryMeter {
    /// The share in use, in whole percents, 0 to 100.
    pub percent: u32,
    /// Of the percent shown, so that the color never disagrees with the number beside it.
    pub level: MemoryLevel,
    /// "9.9 / 16.0 GB"
    pub amount: String,
}

pub fn memory_meter(memory: &MachineMemory) -> MemoryMeter {
    const GB: f64 = 1024. * 1024. * 1024.;
    let percent = if memory.total > 0. {
        (memory.used / memory.total * 100.).round().clamp(0., 100.) as u32
    } else {
        0
    };
    let level = match percent {
        90.. => MemoryLevel::Warning,
        80.. => MemoryLevel::Caution,
        _ => MemoryLevel::Normal,
    };
    MemoryMeter {
        percent,
        level,
        amount: format!("{:.1} / {:.1} GB", memory.used / GB, memory.total / GB),
    }
}

/// What a session waits for, on its card.
pub fn waiting_text(s: &SessionInfo) -> String {
    match s.permission_requests.last().map(|r| r.tool_name.as_str()) {
        Some("AskUserQuestion") => return "質問への回答を待っています".into(),
        Some("ExitPlanMode") => return "計画の承認を待っています".into(),
        _ => {}
    }
    match s.waiting_for.as_deref() {
        Some("permission prompt") => "権限の確認".into(),
        Some("input needed") => "回答待ち".into(),
        Some(other) if !other.is_empty() => other.into(),
        _ => "確認を待っています".into(),
    }
}

/// The operations the home screen lists, by the event gasho-hub records, with the icon each shows.
pub const OPERATION_ICONS: &[(&str, &str)] = &[
    ("Gasho:session.launch", "rocket"),
    ("Gasho:session.input", "send"),
    ("Gasho:session.interrupt", "square"),
    ("Gasho:session.stopTask", "circle-stop"),
    ("Gasho:session.rename", "pencil"),
    ("Gasho:session.fork", "git-fork"),
    ("Gasho:session.remove", "trash-2"),
    ("Gasho:session.end", "power"),
    ("Gasho:permission.answer", "shield-check"),
    ("Gasho:folder.create", "folder-plus"),
    ("Gasho:repo.clone", "folder-down"),
    ("Gasho:repo.register", "folder-git-2"),
    ("Gasho:repo.unregister", "folder-minus"),
    ("Gasho:file.write", "file-pen"),
    ("Gasho:worktree.remove", "folder-x"),
    ("Gasho:plugin.call", "puzzle"),
    ("Gasho:plugin.enable", "puzzle"),
    ("Gasho:plugin.machines", "puzzle"),
    ("Gasho:plugin.setting", "puzzle"),
    ("Gasho:plugin.install", "puzzle"),
    ("Gasho:plugin.update", "puzzle"),
    ("Gasho:plugin.remove", "puzzle"),
    ("Gasho:daemon.update", "circle-arrow-up"),
    ("Gasho:terminal.open", "square-terminal"),
    ("Gasho:terminal.close", "square-terminal"),
    ("Gasho:terminal.end", "square-terminal"),
];

/// The calls of a session's screen tools gasho-daemon records (`Gasho:screen.<command>`, the Beta feature
/// [`SENJU`](crate::state::SENJU)), with the icon each shows.
pub const SCREEN_OPERATION_ICONS: &[(&str, &str)] = &[
    ("Gasho:screen.screenshot", "camera"),
    ("Gasho:screen.zoom", "zoom-in"),
    ("Gasho:screen.click", "mouse-pointer-click"),
    ("Gasho:screen.type_text", "keyboard"),
    ("Gasho:screen.key", "command"),
    ("Gasho:screen.scroll", "mouse"),
    ("Gasho:screen.move", "mouse-pointer-2"),
    ("Gasho:screen.drag", "grab"),
    ("Gasho:screen.devices", "monitor-smartphone"),
    ("Gasho:screen.wait", "hourglass"),
];

/// The icon of the row of a session's screen operations in a row.
pub const SCREEN_OPERATIONS_ICON: &str = "monitor";

/// The icon of an operation the home screen lists; `None` for one it does not. The screen operations are among them.
pub fn operation_icon(event: &str) -> Option<&'static str> {
    OPERATION_ICONS
        .iter()
        .chain(SCREEN_OPERATION_ICONS)
        .find(|(e, _)| *e == event)
        .map(|(_, icon)| *icon)
}

/// Whether an operation is a call of a screen tool.
pub fn is_screen_operation(event: &str) -> bool {
    SCREEN_OPERATION_ICONS.iter().any(|(e, _)| *e == event)
}

/// A row of the home screen's operations.
#[derive(Debug, Clone, PartialEq)]
pub enum OperationRow<'a> {
    One(&'a MachineHookEvent),
    /// Two or more screen operations of one session with no other operation listed between them, the latest first.
    Screen(Vec<&'a MachineHookEvent>),
}

impl<'a> OperationRow<'a> {
    /// The latest operation of the row: its session, and its time.
    pub fn latest(&self) -> &'a MachineHookEvent {
        match self {
            Self::One(e) => e,
            Self::Screen(calls) => calls[0],
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            Self::One(e) => operation_icon(&e.event).unwrap_or("send"),
            Self::Screen(_) => SCREEN_OPERATIONS_ICON,
        }
    }

    pub fn text(&self) -> String {
        match self {
            Self::One(e) => operation_text(e),
            Self::Screen(calls) => screen_operations_text(calls),
        }
    }
}

/// The latest `n` rows of the operations the home screen lists, the latest first. With `screens` (the Beta feature
/// senju enabled), the screen operations are listed too, those of a session in a row as one row.
pub fn recent_operations(operations: &[MachineHookEvent], n: usize, screens: bool) -> Vec<OperationRow<'_>> {
    let mut rows: Vec<OperationRow> = Vec::new();
    let listed = operations.iter().rev().filter(|e| {
        if is_screen_operation(&e.event) {
            screens
        } else {
            operation_icon(&e.event).is_some()
        }
    });
    for e in listed {
        if is_screen_operation(&e.event)
            && let Some(last) = rows.last_mut()
        {
            let latest = last.latest();
            let joined =
                is_screen_operation(&latest.event) && latest.machine == e.machine && latest.session_id == e.session_id;
            if joined {
                match last {
                    OperationRow::One(one) => *last = OperationRow::Screen(vec![one, e]),
                    OperationRow::Screen(calls) => calls.push(e),
                }
                continue;
            }
        }
        if rows.len() == n {
            break;
        }
        rows.push(OperationRow::One(e));
    }
    rows
}

/// The Senju a screen operation used, by its name: before the first ": " of its summary. None for a command that
/// uses none (`devices`, `wait`).
pub fn screen_device(e: &MachineHookEvent) -> Option<&str> {
    if matches!(e.event.as_str(), "Gasho:screen.devices" | "Gasho:screen.wait") {
        return None;
    }
    let summary = e.summary.as_deref()?;
    summary.split_once(": ").map(|(name, _)| name).filter(|n| !n.is_empty())
}

/// 「画面の操作 N 回・<the latest call's Senju>」, with 「ほか」 where the calls used more Senjus than it.
pub fn screen_operations_text(calls: &[&MachineHookEvent]) -> String {
    let count = format!("画面の操作 {} 回", calls.len());
    let mut devices = calls.iter().filter_map(|e| screen_device(e));
    let Some(latest) = devices.next() else {
        return count;
    };
    if devices.any(|d| d != latest) {
        format!("{count}・{latest} ほか")
    } else {
        format!("{count}・{latest}")
    }
}

/// The last part of a folder's path, or the path.
fn last_folder(path: &str) -> &str {
    path.split('/').rfind(|p| !p.is_empty()).unwrap_or(path)
}

/// `text` without the ` [mark]`s at its end that `is_mark` takes.
fn strip_marks(mut text: &str, is_mark: impl Fn(&str) -> bool) -> &str {
    loop {
        let trimmed = text.trim_end();
        let Some(open) = trimmed.strip_suffix(']').and_then(|t| t.rfind('[')) else {
            return trimmed;
        };
        if !is_mark(&trimmed[open + 1..trimmed.len() - 1]) {
            return trimmed;
        }
        text = &trimmed[..open];
    }
}

/// One operation in words: the instruction's text, or what was done. The device that asked is left out.
pub fn operation_text(e: &MachineHookEvent) -> String {
    let raw = e.summary.as_deref().unwrap_or("");
    // A call of a screen tool: its summary as gasho-daemon wrote it.
    if is_screen_operation(&e.event) {
        return match raw.trim() {
            "" => "画面の操作".into(),
            summary => summary.to_owned(),
        };
    }
    // " (by device)" at the end.
    let summary = match raw.rfind(" (by ") {
        Some(at) if raw.trim_end().ends_with(')') => raw[..at].trim_end(),
        _ => raw.trim_end(),
    };
    let event = e.event.as_str();
    match event {
        "Gasho:plugin.enable" => {
            let on = summary.ends_with("[on]");
            let name = strip_marks(summary, |m| m == "on" || m == "off");
            format!("プラグインを{}にした：{name}", if on { "有効" } else { "無効" })
        }
        "Gasho:plugin.machines" => format!("プラグインを動かす working server を変更：{summary}"),
        "Gasho:plugin.setting" => {
            let name = summary.split(" = ").next().unwrap_or(summary);
            format!("プラグインの設定を変更：{name}")
        }
        "Gasho:plugin.install" => format!("プラグインを追加：{summary}"),
        "Gasho:plugin.update" => format!("プラグインを更新：{summary}"),
        "Gasho:plugin.remove" => format!("プラグインを外した：{}", strip_marks(summary, |m| m == "link")),
        "Gasho:plugin.call" => summary.to_owned(),
        "Gasho:daemon.update" => format!("gasho-daemon を更新：{summary}"),
        // A plugin's terminal (plugin API 1.22): "Name：folder".
        "Gasho:terminal.open" | "Gasho:terminal.close" | "Gasho:terminal.end" => {
            let what = match event {
                "Gasho:terminal.open" => "ターミナルを開いた",
                "Gasho:terminal.close" => "ターミナルを閉じた",
                _ => "ターミナルを終了",
            };
            match summary.split('：').next().unwrap_or("") {
                "" => what.to_owned(),
                plugin => format!("{what}：{plugin}"),
            }
        }
        "Gasho:session.launch" | "Gasho:folder.create" => {
            let dir = strip_marks(summary, |m| m == "trust");
            let what = if event == "Gasho:folder.create" {
                "フォルダーを作成"
            } else if dir == summary {
                "起動"
            } else {
                "信頼して起動"
            };
            format!("{what}：{}", last_folder(dir))
        }
        "Gasho:repo.clone" => format!("clone：{}", summary.split(" → ").next().unwrap_or(summary)),
        "Gasho:repo.register" => format!("リポジトリを登録：{}", last_folder(summary)),
        "Gasho:repo.unregister" => format!("リポジトリを解除：{}", last_folder(summary)),
        "Gasho:file.write" => {
            let file = strip_marks(summary, |m| {
                m == "new"
                    || m.strip_suffix("KB")
                        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
            });
            let made = summary[file.len()..].contains("[new]");
            let name = file.rsplit('/').next().unwrap_or(file);
            format!(
                "{}：{name}",
                if made {
                    "ファイルを作成"
                } else {
                    "ファイルを保存"
                }
            )
        }
        "Gasho:session.interrupt" => "作業を止めた".into(),
        "Gasho:session.stopTask" => {
            let title = strip_marks(summary, |m| {
                ["all", "shell", "monitor", "agent", "workflow"].contains(&m)
            });
            if title.is_empty() {
                "バックグラウンドのタスクをすべて止めた".into()
            } else {
                format!("バックグラウンドのタスクを止めた：{title}")
            }
        }
        "Gasho:session.rename" if !summary.is_empty() => format!("名前を変更：{summary}"),
        "Gasho:session.rename" => "名前を変えた".into(),
        "Gasho:session.fork" if !summary.is_empty() => format!("フォーク：{summary}"),
        "Gasho:session.fork" => "フォークした".into(),
        "Gasho:session.remove" if !summary.is_empty() => format!("削除：{summary}"),
        "Gasho:session.remove" => "セッションを削除した".into(),
        "Gasho:session.end" => format!("Gasho の外の会話を終了：{summary}"),
        "Gasho:worktree.remove" => {
            let dir = strip_marks(summary, |m| {
                m == "force" || ["branch: ", "sessions: ", "via: "].iter().any(|p| m.starts_with(p))
            });
            let force = if summary[dir.len()..].contains("[force]") {
                "（変更を捨てて）"
            } else {
                ""
            };
            format!("worktree を削除{force}：{}", last_folder(dir))
        }
        "Gasho:permission.answer" => answer_text(summary),
        _ => {
            // An instruction: its text without the marks of what was switched or sent with it.
            let mut text = String::new();
            let mut files = 0;
            let mut rest = summary;
            while let Some(open) = rest.find('[') {
                let mark = &rest[open + 1..];
                let kind = ["model: ", "effort: ", "ultracode: ", "fast: ", "file: ", "via: "]
                    .iter()
                    .find(|k| mark.starts_with(**k));
                match (kind, mark.find(']')) {
                    (Some(kind), Some(close)) => {
                        files += usize::from(*kind == "file: ");
                        text.push_str(rest[..open].trim_end());
                        rest = &mark[close + 1..];
                    }
                    _ => {
                        text.push_str(&rest[..=open]);
                        rest = mark;
                    }
                }
            }
            text.push_str(rest);
            let text = text.trim();
            if !text.is_empty() {
                text.to_owned()
            } else if files > 0 {
                format!("ファイルを {files} 件送った")
            } else {
                "指示を送った".into()
            }
        }
    }
}

/// "[allow] Bash npm test", "[answer] Color → Blue", "[approve] title", … in words.
fn answer_text(summary: &str) -> String {
    let parsed = summary.strip_prefix('[').and_then(|s| s.split_once(']'));
    let (kind, rest) = match parsed {
        Some((kind, rest)) => (kind, rest.trim_start()),
        None => ("", ""),
    };
    let mut what = match kind {
        "allow" => "許可",
        "always" => "今後も許可",
        "deny" => "拒否",
        "answer" => "質問に回答",
        "approve" => "計画を承認",
        "revise" => "計画の修正を依頼",
        _ => "権限の確認に回答",
    };
    let mut rest = if what == "権限の確認に回答" { "" } else { rest };
    if kind == "deny" {
        for (tool, stopped) in [
            ("AskUserQuestion", "質問に答えずに止めた"),
            ("ExitPlanMode", "計画を承認せずに止めた"),
        ] {
            if let Some(after) = rest.strip_prefix(tool)
                && (after.is_empty() || after.starts_with(char::is_whitespace))
            {
                what = stopped;
                rest = after.trim_start();
            }
        }
    }
    if rest.is_empty() {
        what.to_owned()
    } else {
        format!("{what}：{rest}")
    }
}
