// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The cards of the 端末 screen (4rtofl/Gasho.Epic#337), as gasho-web's `lib/devices-cards.ts` has them: where each
//! part (the Gasho server, each working server's gasho-daemon) stands with its updates, the sentence at the top that
//! says it of all of them at once, the mark at the right of each card, and the notes a card shows only when something
//! is to be done about it (failed, went back by itself, not updatable from Gasho, not answering, not logged in).
//! This app's own update (src/ui/app_update.rs) is told of in the sentence alone here.

use crate::bulk_update::version_key;
use crate::state::{
    ANTIGRAVITY, ANTIGRAVITY_HUB_VERSION, AntigravityAbsence, CLAUDE, CODEX, LatestVersions, MachineInfo, OTHER_AGENTS,
    ServerInfo, UpdateFailure, UpdateInfo, UpdateProgress, UpdateRollback, agent_login_command, agent_name,
    agent_status_label,
};
use crate::usage::{elapsed_time, relative_time};

/// The clock the cards' texts are read by. The screen implements it so that it is drawn again once a time shown reads
/// otherwise.
pub trait Times {
    /// Now, in ms since the epoch.
    fn now(&self) -> f64;
    /// How long ago `at` was ([`relative_time`]).
    fn ago(&self, at: f64) -> String;
    /// How long something has gone on since `since` ([`elapsed_time`]).
    fn elapsed(&self, since: f64) -> String;
    /// Whether `at` has come (now >= at); the screen also notes `at` as a time to draw again.
    fn reached(&self, at: f64) -> bool;
}

/// Plain times at `now` (ms since the epoch), for tests and callers that need no redraw.
pub struct At(pub f64);

impl Times for At {
    fn now(&self) -> f64 {
        self.0
    }

    fn ago(&self, at: f64) -> String {
        relative_time(at, self.0)
    }

    fn elapsed(&self, since: f64) -> String {
        elapsed_time(since, self.0)
    }

    fn reached(&self, at: f64) -> bool {
        self.0 >= at
    }
}

/// How long an update's restart may take before a card says to look at the log (gasho-web's `RESTART_SLOW_MS` and
/// `HUB_RESTART_SLOW_MS`, the same).
pub const RESTART_SLOW_MS: f64 = 2. * 60_000.;

/// The command that installs the latest gasho-daemon as a service (gasho-web's `INSTALL_COMMAND`): for one too old to
/// say whether it can be updated from Gasho, and for a TypeScript one (0.x), which cannot update itself to 1.x.
pub const DAEMON_INSTALL: &str = "curl -fsSL https://gasho.4rtofl.org/daemon/install.sh | sh";

/// What makes the Gasho server updatable from Gasho, when it was started otherwise (gasho-web's
/// `HUB_INSTALL_COMMAND`).
pub const HUB_INSTALL: &str = "npx @4rtofl/gasho-hub@latest service install";

/// The version of Codex that Gasho was checked with (gasho-web's `CODEX_CHECKED_VERSION`).
pub const CODEX_CHECKED_VERSION: &str = "0.170.0";

/// The command that registers a working server with the code `code`, run on it (gasho-web's `pairCommand`). `server`
/// is the Gasho server's origin.
pub fn pair_command(server: &str, code: &str) -> String {
    format!("{DAEMON_INSTALL} -s -- --server {server} --code {code}")
}

/// The steps of gasho-daemon's update in their order, as the screen says them (gasho-web's `STEP_LABEL`).
const STEP_LABEL: [(&str, &str); 5] = [
    ("install", "新しいバージョンを取り込んでいます"),
    ("check", "起動できるか確かめています"),
    ("wait", "送るのを待っている入力を、送り終えるまで待っています"),
    ("restart", "切り替えて、動かし直しています"),
    ("trial", "新しいバージョンを確かめています"),
];

/// The steps of the Gasho server's update, as [`STEP_LABEL`] (gasho-web's `HUB_STEP_LABEL`).
const HUB_STEP_LABEL: [(&str, &str); 5] = [
    ("install", "新しいバージョンを取り込んでいます"),
    ("check", "起動できるか、データベースを開けるかを確かめています"),
    ("drain", "処理中の命令が終わるのを待っています"),
    ("restart", "切り替えて、起動し直しています"),
    (
        "trial",
        "新しいバージョンを確かめています（1分ほど。起動できなければ、自動で前のバージョンに戻ります）",
    ),
];

/// An update under way, before its trial: its step as the screen says it, and how far it is (0 to 1).
#[derive(Debug, Clone, PartialEq)]
pub struct Updating {
    pub version: String,
    pub label: &'static str,
    pub done: f64,
}

/// How a part was not updated (gasho-web's `notUpdated.how`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Missed {
    /// Its update failed, changing nothing.
    Failed,
    /// Its new version did not start, and it went back by itself.
    RolledBack,
    /// 「すべて更新」 gave up on it.
    Run,
}

/// The version a part could not be updated to and still does not run, and how (gasho-web's `notUpdated`).
#[derive(Debug, Clone, PartialEq)]
pub struct NotUpdated {
    pub version: Option<String>,
    pub how: Missed,
}

/// Where a part stands with its updates, as the sentence at the top and its card's mark tell of it (gasho-web's
/// `Part`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Part {
    /// The working server's id; None for the Gasho server (as [`crate::bulk_update::UpdateTarget::machine`]).
    pub machine: Option<String>,
    /// As the sentence at the top names it: 「Gasho サーバー」 or the working server's.
    pub name: String,
    /// The version 「すべて更新」 updates it to.
    pub to: Option<String>,
    pub updating: Option<Updating>,
    /// It does not answer after its update's restart for longer than RESTART_SLOW_MS (Web lost === "restart").
    pub lost: bool,
    /// Its new version runs, on trial: one that stops goes back by itself. The screen tells of it as updated
    /// (`updated`); only 「すべて更新」, which waits for the Gasho server's trial, still says it is under way.
    pub trial: bool,
    pub not_updated: Option<NotUpdated>,
    /// A newer version is published, which a command on its machine installs, not Gasho.
    pub manual: Option<String>,
    /// The version it runs now that this app updated it to, or that is on trial.
    pub updated: Option<String>,
}

/// What the screen knows of a part besides its state (the `o` of gasho-web's `machinePart` and `hubPart`).
pub struct PartOf<'a> {
    pub latest: Option<&'a LatestVersions>,
    /// What 「すべて更新」 would update it to.
    pub to: Option<String>,
    /// The version this app updated it to.
    pub started: Option<&'a str>,
    /// Why 「すべて更新」 gave up on it.
    pub failure: Option<&'a str>,
}

/// A step's label, and how far an update is at it (gasho-web's `doneAt`): its place among the steps over their number.
/// One this app does not know of, from a newer program, is said only to be under way, from the start.
fn step_at(labels: &[(&str, &'static str)], step: &str) -> (&'static str, f64) {
    labels
        .iter()
        .position(|(key, _)| *key == step)
        .map_or(("処理中です", 0.), |i| {
            (labels[i].1, i as f64 / labels.len() as f64)
        })
}

/// Whether `version` is newer than the one running: the update to it is still to be done (gasho-web's `stillNewer`).
fn still_newer(version: &str, running: Option<&str>) -> bool {
    running.is_none_or(|running| version_key(version) > version_key(running))
}

/// Whether a part 「すべて更新」 gave up on is still left behind (gasho-web's `behind`): not once it runs the version
/// this app updated it to, with none newer to update it to (the run stops waiting after a while, and the update may be
/// done later).
fn behind(o: &PartOf, running: Option<&str>) -> bool {
    o.to.is_some() || o.started != running
}

/// The latest gasho-daemon, a Rust one (1.x and later), when the working server runs a TypeScript one (0.x): that updates
/// itself from npm, which has no 1.x, and is installed again with [`DAEMON_INSTALL`] (gasho-web's `needsReinstall`).
fn reinstall_to<'a>(m: &MachineInfo, latest: Option<&'a LatestVersions>) -> Option<&'a str> {
    let to = latest?.daemon.as_deref()?;
    let running = m.daemon_version.as_deref()?;
    (version_key(to)[0] >= 1 && version_key(running)[0] == 0).then_some(to)
}

/// Its update under way, from its progress: on trial while it answers, else under way while it answers or restarts,
/// and lost when it has not answered for too long after its restart.
fn follow(
    part: &mut Part,
    progress: Option<&UpdateProgress>,
    connected: bool,
    labels: &[(&str, &'static str)],
    t: &impl Times,
) {
    let Some(progress) = progress else {
        return;
    };
    if progress.step == "trial" && connected {
        part.trial = true;
    } else if connected || progress.step == "restart" {
        let (label, done) = step_at(labels, &progress.step);
        part.updating = Some(Updating {
            version: progress.version.clone(),
            label,
            done,
        });
        // Past RESTART_SLOW_MS, not at it, as gasho-web's `now - at > RESTART_SLOW_MS`.
        part.lost = !connected && t.reached((progress.at + RESTART_SLOW_MS).next_up());
    }
}

/// The version it could not be updated to and still does not run: 「すべて更新」 gave up on it, its update failed, or
/// it went back by itself.
fn not_updated(o: &PartOf, update: Option<&UpdateInfo>, running: Option<&str>) -> Option<NotUpdated> {
    if o.failure.is_some() && behind(o, running) {
        return Some(NotUpdated {
            version: o.to.clone(),
            how: Missed::Run,
        });
    }
    let update = update?;
    if let Some(failed) = (update.failed.as_ref()).filter(|f| still_newer(&f.version, running)) {
        return Some(NotUpdated {
            version: Some(failed.version.clone()),
            how: Missed::Failed,
        });
    }
    (update.rolled_back.as_ref())
        .filter(|r| still_newer(&r.from, running))
        .map(|r| NotUpdated {
            version: Some(r.from.clone()),
            how: Missed::RolledBack,
        })
}

/// The version it runs that this app updated it to, or that is on trial.
fn updated_to(
    part: &Part,
    progress: Option<&UpdateProgress>,
    started: Option<&str>,
    running: Option<&str>,
) -> Option<String> {
    let updated = if part.trial {
        progress.map(|p| p.version.as_str())
    } else {
        started
    };
    updated
        .filter(|v| Some(*v) == running && part.updating.is_none())
        .map(str::to_owned)
}

/// A working server's gasho-daemon (gasho-web's `machinePart`).
pub fn machine_part(m: &MachineInfo, o: &PartOf, t: &impl Times) -> Part {
    let update = m.update.as_ref();
    let progress = update.and_then(|u| u.progress.as_ref());
    let running = m.daemon_version.as_deref();
    let mut part = Part {
        machine: Some(m.id.clone()),
        name: m.name.clone(),
        to: o.to.clone(),
        ..Part::default()
    };
    follow(&mut part, progress, m.connected, &STEP_LABEL, t);
    if m.connected && part.updating.is_none() {
        part.not_updated = not_updated(o, update, running);
        let newer = (o.latest.and_then(|l| l.daemon.as_deref()))
            .filter(|to| running.is_some_and(|running| version_key(to) > version_key(running)));
        if update.is_none_or(|u| !u.can_update) || reinstall_to(m, o.latest).is_some() {
            part.manual = newer.map(str::to_owned);
        }
    }
    part.updated = updated_to(&part, progress, o.started, running);
    part
}

/// The Gasho server, as [`machine_part`] (gasho-web's `hubPart`). While it cannot be reached, it tells no version
/// 「すべて更新」 would take it to (gasho-web's `hubTo`).
pub fn hub_part(server: Option<&ServerInfo>, connected: bool, o: &PartOf, t: &impl Times) -> Part {
    let update = server.and_then(|s| s.update.as_ref());
    let progress = update.and_then(|u| u.progress.as_ref());
    let running = server.map(|s| s.version.as_str());
    let mut part = Part {
        machine: None,
        name: "Gasho サーバー".into(),
        to: o.to.clone().filter(|_| connected),
        ..Part::default()
    };
    follow(&mut part, progress, connected, &HUB_STEP_LABEL, t);
    if let Some(update) = update.filter(|_| connected && part.updating.is_none()) {
        part.not_updated = not_updated(o, Some(update), running);
        // gasho-web's `hubNewerPublished`.
        let newer = (o.latest.and_then(|l| l.hub.as_deref()))
            .filter(|to| running.is_some_and(|running| version_key(to) > version_key(running)));
        if !update.can_update {
            part.manual = newer.map(str::to_owned);
        }
    }
    part.updated = updated_to(&part, progress, o.started, running);
    part
}

/// The mark at the right of a card (gasho-web's `Mark`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mark {
    /// An update runs: 「更新しています」.
    Busy,
    /// 「すべて更新」 updates it after the one it updates now.
    Waiting,
    /// The version 「すべて更新」 updates it to.
    To(String),
    Done,
    /// It went back by itself.
    Warn,
    Failed,
}

/// A card's mark (gasho-web's `markOf`). `waiting`: 「すべて更新」 updates it after the one it updates now.
pub fn mark_of(part: &Part, waiting: bool) -> Option<Mark> {
    if part.updating.is_some() || part.lost {
        return Some(Mark::Busy);
    }
    if waiting {
        return Some(Mark::Waiting);
    }
    if let Some(not_updated) = &part.not_updated {
        return Some(if not_updated.how == Missed::RolledBack {
            Mark::Warn
        } else {
            Mark::Failed
        });
    }
    if let Some(to) = &part.to {
        return Some(Mark::To(to.clone()));
    }
    part.updated.as_ref().map(|_| Mark::Done)
}

/// The mark of the sentence at the top (gasho-web's `Summary.mark`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SummaryMark {
    Latest,
    Done,
    Up,
    Busy,
    Warn,
    Off,
}

/// The sentence at the top of the screen: what it says, its mark, and what it offers (gasho-web's `Summary`).
#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub mark: SummaryMark,
    pub title: String,
    pub sub: Option<String>,
    /// How far the updates under way are (0 to 1): a bar under the sentence.
    pub bar: Option<f64>,
    /// It offers 「すべて更新」, and the changes.
    pub update: bool,
    /// It offers 「今すぐ調べる」.
    pub check: bool,
}

/// 「すべて更新」's run: the one it updates now, its place from 1 of `total` (gasho-web's `RunState`).
pub struct Run<'a> {
    /// As [`Part::machine`].
    pub machine: Option<&'a str>,
    pub name: &'a str,
    pub index: usize,
    pub total: usize,
}

/// An agent not logged in on a working server (gasho-web's `LoginProblem`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginProblem {
    pub agent: &'static str,
    /// The working server's name.
    pub machine: String,
}

/// What the sentence at the top is said of (the `o` of gasho-web's `summarize`).
pub struct SummaryOf<'a> {
    pub parts: &'a [Part],
    pub run: Option<Run<'a>>,
    /// Whether this app is connected to the Gasho server.
    pub connected: bool,
    pub latest: Option<&'a LatestVersions>,
    pub logins: &'a [LoginProblem],
    /// The Gasho server cannot write its database.
    pub db_failing: bool,
    /// The Gasho server's version.
    pub version: Option<&'a str>,
    /// This app, unless it is the latest. It is none of `parts`: 「すべて更新」 does not update it, as that would end the
    /// app before the rest.
    pub app: Option<&'a Part>,
}

/// `name` and the words after it, with a space between when the name ends in Latin letters or digits (「Web を」).
fn then(name: &str, words: &str) -> String {
    if name.ends_with(|c: char| c.is_ascii_alphanumeric() || c == '.' || c == ')') {
        format!("{name} {words}")
    } else {
        format!("{name}{words}")
    }
}

/// The highest of the versions; the first of those as high.
fn highest<'a>(versions: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    versions.reduce(|high, v| if version_key(v) > version_key(high) { v } else { high })
}

/// The parts as the sentence names them together: 「Gasho サーバー・working server 2 台」 (gasho-web's `namesOf`).
pub fn names_of(parts: &[Part]) -> String {
    names(parts.iter())
}

fn names<'a>(parts: impl Iterator<Item = &'a Part> + Clone) -> String {
    let machines = parts.clone().filter(|p| p.machine.is_some()).count();
    (parts.filter(|p| p.machine.is_none()).map(|p| p.name.clone()))
        .chain((machines > 0).then(|| format!("working server {machines} 台")))
        .collect::<Vec<_>>()
        .join("・")
}

fn says(mark: SummaryMark, title: impl Into<String>, sub: Option<String>, update: bool, check: bool) -> Summary {
    Summary {
        mark,
        title: title.into(),
        sub,
        bar: None,
        update,
        check,
    }
}

/// The sentence at the top, of everything at once, the first of these that holds (gasho-web's `summarize`):
/// 「すべて更新」 runs; a part does not answer after its restart; an update runs; the Gasho server cannot be reached; a
/// part could not be updated; an agent is not logged in; the Gasho server cannot write its database; the latest
/// versions are being looked up; there are updates; ones to install by a command; a newer version of this app is out;
/// some were updated (by this app, or on trial); and else whether all are the latest.
pub fn summarize(o: &SummaryOf, t: &impl Times) -> Summary {
    use SummaryMark::{Busy, Done, Latest, Off, Up, Warn};
    let parts = o.parts;
    if let Some(run) = &o.run {
        let part = parts.iter().find(|p| p.machine.as_deref() == run.machine);
        let (done, label) = match part {
            Some(Part { updating: Some(u), .. }) => (u.done, Some(u.label)),
            Some(Part { trial: true, .. }) => (0.9, Some("新しいバージョンを確かめています")),
            _ => (0., None),
        };
        let sub = label.map_or_else(|| run.name.to_owned(), |label| format!("{}：{label}", run.name));
        return Summary {
            bar: Some((run.index as f64 - 1. + done) / run.total as f64),
            ..says(
                Busy,
                format!("更新しています（{}/{}）", run.index, run.total),
                Some(sub),
                false,
                false,
            )
        };
    }
    if let Some(lost) = parts.iter().find(|p| p.lost) {
        let restarted = if lost.machine.is_some() {
            "動かし直してから2分以上たちました"
        } else {
            "起動し直してから2分以上たちました"
        };
        return says(
            Warn,
            then(&lost.name, "につながりません"),
            Some(restarted.into()),
            false,
            false,
        );
    }
    if let Some((part, u)) = parts.iter().find_map(|p| Some((p, p.updating.as_ref()?))) {
        return Summary {
            bar: Some(u.done),
            ..says(
                Busy,
                format!("{} に更新しています", u.version),
                Some(format!("{}：{}", part.name, u.label)),
                false,
                false,
            )
        };
    }
    if !o.connected {
        let sub = "つながり直すと、今の状態を出します";
        return says(
            Off,
            "Gasho サーバーにつながっていません",
            Some(sub.into()),
            false,
            false,
        );
    }
    let update = parts.iter().any(|p| p.to.is_some());
    let not_updated: Vec<&NotUpdated> = (parts.iter().chain(o.app))
        .filter_map(|p| p.not_updated.as_ref())
        .collect();
    if !not_updated.is_empty() {
        let title = highest(not_updated.iter().filter_map(|n| n.version.as_deref())).map_or_else(
            || "更新できなかったものがあります".to_owned(),
            |v| format!("{v} にできなかったものがあります"),
        );
        let sub = format!("{} つは前のバージョンのままです", not_updated.len());
        return says(Warn, title, Some(sub), update, true);
    }
    if let Some(first) = o.logins.first() {
        let name = agent_name(first.agent);
        let sub = format!("{} で {name} を使えません", first.machine);
        return says(Warn, format!("{name} にログインしていません"), Some(sub), update, true);
    }
    if o.db_failing {
        let sub = "そのあいだのイベント・通知・操作の記録は残りません";
        return says(
            Warn,
            "Gasho サーバーがデータベースに書き込めていません",
            Some(sub.into()),
            update,
            true,
        );
    }
    if o.latest.is_some_and(|l| l.checking) {
        return says(Busy, "最新のバージョンを調べています", None, false, true);
    }
    let manual = parts.iter().filter(|p| p.manual.is_some());
    let manual_sub = (manual.clone().next().is_some())
        .then(|| then(&names(manual.clone()), "は、そのマシンでコマンドを実行して更新します"));
    if update {
        let updatable = parts.iter().filter(|p| p.to.is_some());
        let to = highest(updatable.clone().filter_map(|p| p.to.as_deref())).unwrap_or_default();
        let sub = manual_sub.unwrap_or_else(|| then(&names(updatable), "を更新できます"));
        return says(Up, format!("{to} が出ています"), Some(sub), true, true);
    }
    if let Some(to) = highest(manual.filter_map(|p| p.manual.as_deref())) {
        return says(Up, format!("{to} が出ています"), manual_sub, false, true);
    }
    if let Some((app, to)) = o.app.and_then(|app| Some((app, app.to.as_deref()?))) {
        let sub = then(&app.name, "を更新できます");
        return says(Up, format!("{to} が出ています"), Some(sub), false, true);
    }
    let updated = parts.iter().filter(|p| p.updated.is_some());
    if let Some(to) = highest(updated.clone().filter_map(|p| p.updated.as_deref())) {
        return says(Done, format!("{to} に更新しました"), Some(names(updated)), false, true);
    }
    let Some(latest) = o.latest else {
        return says(
            Latest,
            "この Gasho サーバーは、最新のバージョンを調べていません",
            None,
            false,
            false,
        );
    };
    if let Some(error) = &latest.error {
        return says(
            Warn,
            "最新のバージョンを調べられませんでした",
            Some(error.clone()),
            false,
            true,
        );
    }
    if latest.daemon.is_none() && latest.hub.is_none() {
        return says(
            Latest,
            "最新のバージョンは、まだわかりません",
            latest.hub_error.clone(),
            false,
            true,
        );
    }
    // gasho-web's `relativeTime` says "-" of no time.
    let ago = latest.checked_at.map_or_else(|| "-".to_owned(), |at| t.ago(at));
    let checked = format!("{ago}に調べました");
    let sub = latest.hub_error.clone().unwrap_or_else(|| {
        (o.version.filter(|v| !v.is_empty()).into_iter())
            .chain([checked.as_str()])
            .collect::<Vec<_>>()
            .join("・")
    });
    says(Latest, "すべて最新です", Some(sub), false, true)
}

/// How a card's note looks (gasho-web's `CardNote.tone`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Muted,
    Warn,
    Error,
}

/// A note on a card: what went wrong or is to be done, its details (an error), and the command to run (gasho-web's
/// `CardNote`).
#[derive(Debug, Clone, PartialEq)]
pub struct CardNote {
    pub tone: Tone,
    pub text: String,
    pub detail: Option<String>,
    pub command: Option<String>,
}

fn note(tone: Tone, text: impl Into<String>, detail: Option<String>, command: Option<String>) -> CardNote {
    CardNote {
        tone,
        text: text.into(),
        detail,
        command,
    }
}

fn failed_note(f: &UpdateFailure, t: &impl Times) -> CardNote {
    let text = format!(
        "{} への更新に失敗しました（{}）。何も変えていません。",
        f.version,
        t.ago(f.at)
    );
    note(Tone::Error, text, Some(f.error.clone()).filter(|e| !e.is_empty()), None)
}

fn rolled_back_note(r: &UpdateRollback, t: &impl Times) -> CardNote {
    let text = format!(
        "{} が起動しなかったので、{} に自動で戻しました（{}）。",
        r.from,
        r.to,
        t.ago(r.at)
    );
    note(Tone::Warn, text, r.error.clone().filter(|e| !e.is_empty()), None)
}

/// Whether an update runs, before its trial.
fn is_busy(update: Option<&UpdateInfo>) -> bool {
    (update.and_then(|u| u.progress.as_ref())).is_some_and(|p| p.step != "trial")
}

/// What a working server's card says: only when it does not answer, cannot be updated from Gasho, failed or went back
/// by itself (gasho-web's `machineNotes`). `lost`: its [`Part::lost`]; `failure`: why 「すべて更新」 gave up on it.
pub fn machine_notes(
    m: &MachineInfo,
    latest: Option<&LatestVersions>,
    lost: bool,
    failure: Option<&str>,
    t: &impl Times,
) -> Vec<CardNote> {
    let update = m.update.as_ref();
    let mut notes = vec![];
    if lost {
        notes.push(note(
            Tone::Warn,
            "動かし直してから2分以上たっても、つながりません。working server のログを見てください。",
            Some("Ubuntu：journalctl --user -u gasho-daemon、Mac：~/Library/Logs/gasho-daemon.log".into()),
            None,
        ));
    }
    let busy = is_busy(update);
    if m.connected && !busy {
        let reinstall = |text: String| note(Tone::Muted, text, None, Some(DAEMON_INSTALL.into()));
        match (update, reinstall_to(m, latest)) {
            (None, _) => notes.push(reinstall(
                "このバージョンは Gasho から更新できません。一度このコマンドで更新すると、次から Gasho で更新できます。"
                    .into(),
            )),
            (Some(_), Some(to)) => notes.push(reinstall(format!(
                "このバージョンは Gasho から {to} に更新できません。一度このコマンドで更新すると、次から Gasho で更新できます。"
            ))),
            (Some(u), None) if !u.can_update => notes.push(note(
                Tone::Muted,
                u.reason.as_deref().unwrap_or("Gasho からは更新できません。"),
                None,
                u.command.clone(),
            )),
            (Some(_), None) => {}
        }
    }
    if let Some(update) = update.filter(|_| m.connected) {
        if let Some(rolled_back) = &update.rolled_back {
            notes.push(rolled_back_note(rolled_back, t));
        }
        if let Some(failed) = update.failed.as_ref().filter(|_| !busy) {
            notes.push(failed_note(failed, t));
        }
    }
    if let Some(failure) = failure {
        notes.push(note(Tone::Error, failure, None, None));
    }
    notes
}

/// What the Gasho server's card says, as [`machine_notes`]; and when it cannot write its database (gasho-web's
/// `hubNotes`). `connected`: whether this app is connected to it.
pub fn hub_notes(
    server: Option<&ServerInfo>,
    connected: bool,
    lost: bool,
    failure: Option<&str>,
    t: &impl Times,
) -> Vec<CardNote> {
    let update = server.and_then(|s| s.update.as_ref());
    let mut notes = vec![];
    if lost {
        notes.push(note(
            Tone::Warn,
            "起動し直してから2分以上たっても、つながりません。Gasho サーバーのマシンでログを見てください。",
            Some("Ubuntu：journalctl --user -u gasho-hub、Mac：~/Library/Logs/gasho-hub.log".into()),
            None,
        ));
    }
    if !connected {
        return notes;
    }
    let busy = is_busy(update);
    if server.is_none() {
        notes.push(note(
            Tone::Muted,
            "このバージョンは Gasho から更新できません。一度このコマンドを実行すると、次から Gasho で更新できます。",
            None,
            Some(HUB_INSTALL.into()),
        ));
    } else if update.is_none_or(|u| !u.can_update) && !busy {
        notes.push(note(
            Tone::Muted,
            (update.and_then(|u| u.reason.as_deref())).unwrap_or("Gasho からは更新できません。"),
            None,
            update.and_then(|u| u.command.clone()),
        ));
    }
    if let Some(rolled_back) = update.and_then(|u| u.rolled_back.as_ref()) {
        notes.push(rolled_back_note(rolled_back, t));
    }
    if let Some(failed) = update.and_then(|u| u.failed.as_ref()).filter(|_| !busy) {
        notes.push(failed_note(failed, t));
    }
    if let Some(f) = server.and_then(|s| s.db_write_failed.as_ref()) {
        let text = format!(
            "データベース（hub.db）に書き込めていません（{}前から。最後の失敗は{}）。画面の更新と操作は続きますが、そのあいだのイベント・通知・操作の記録は残りません。Gasho サーバーのマシンのディスクの空きと、hub.db に書き込めるかを確かめてください。",
            t.elapsed(f.since),
            t.ago(f.at)
        );
        notes.push(note(
            Tone::Error,
            text,
            Some(f.error.clone()).filter(|e| !e.is_empty()),
            None,
        ));
    }
    if let Some(failure) = failure {
        notes.push(note(Tone::Error, failure, None, None));
    }
    notes
}

/// Whether an agent can be used (gasho-web's `AgentLine.state`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentState {
    Ok,
    /// It cannot be, or is older than Gasho was checked with.
    Problem,
    /// It is not there.
    Absent,
}

/// A line of a working server's card for an agent: its version, and a short note and a command only when it has a
/// problem (gasho-web's `AgentLine`).
#[derive(Debug, Clone, PartialEq)]
pub struct AgentLine {
    pub agent: &'static str,
    pub name: &'static str,
    pub version: Option<String>,
    pub state: AgentState,
    pub note: Option<String>,
    /// What to run on the working server to log in.
    pub command: Option<&'static str>,
}

/// The agents of a connected working server, a line each (gasho-web's `agentLines`): Claude Code, Codex and
/// Antigravity, then why Antigravity is not there. `hub_version`: the Gasho server's.
pub fn agent_lines(m: &MachineInfo, hub_version: Option<&str>) -> Vec<AgentLine> {
    if !m.connected {
        return vec![];
    }
    let mut lines: Vec<AgentLine> = std::iter::once(CLAUDE)
        .chain(OTHER_AGENTS)
        .filter_map(|agent| {
            let info = m.agents.get(agent)?;
            let mut line = AgentLine {
                agent,
                name: agent_name(agent),
                version: info.version.clone(),
                state: AgentState::Ok,
                note: None,
                command: None,
            };
            // gasho-web's `codexOutdated`: an unknown version is not said to be older.
            let outdated =
                (info.version.as_deref()).is_some_and(|v| version_key(v) < version_key(CODEX_CHECKED_VERSION));
            if info.status != "available" {
                line.state = AgentState::Problem;
                line.note = Some(agent_status_label(&info.status).into());
                if info.status == "loginRequired" {
                    line.command = agent_login_command(agent);
                }
            } else if agent == CODEX && outdated {
                line.state = AgentState::Problem;
                line.note = Some(format!("Gasho で確かめた {CODEX_CHECKED_VERSION} より古い版"));
            }
            Some(line)
        })
        .collect();
    if let Some(absence) = m.antigravity_absence(hub_version) {
        let note = match absence {
            AntigravityAbsence::Agy => "agy が見つかりません（PATH に置くか、GASHO_AGY_BIN で指します）".to_owned(),
            AntigravityAbsence::Hub => format!("Gasho サーバーを {ANTIGRAVITY_HUB_VERSION} 以降に更新すると使えます"),
        };
        lines.push(AgentLine {
            agent: ANTIGRAVITY,
            name: agent_name(ANTIGRAVITY),
            version: None,
            state: AgentState::Absent,
            note: Some(note),
            command: None,
        });
    }
    lines
}

/// The agents not logged in on the connected working servers, as the sentence at the top tells of the first
/// (gasho-web's `loginProblems`).
pub fn login_problems(machines: &[MachineInfo]) -> Vec<LoginProblem> {
    (machines.iter().filter(|m| m.connected))
        .flat_map(|m| {
            std::iter::once(CLAUDE)
                .chain(OTHER_AGENTS)
                .filter(move |agent| m.agents.get(*agent).is_some_and(|a| a.status == "loginRequired"))
                .map(move |agent| LoginProblem {
                    agent,
                    machine: m.name.clone(),
                })
        })
        .collect()
}
