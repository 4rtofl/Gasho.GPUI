// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「すべて更新」 of the 端末 screen in Gasho Canary (4rtofl/Gasho.Epic#1979): the Gasho server, the working servers'
//! gasho-daemons, the Senjus' gasho-senjus and this app, all updated at once, where [`crate::bulk_update`] updates the
//! first two one after another. What is updated ([`targets`]), what the sentence at the top says of it
//! ([`summary`]), and a run ([`Run`]): every command is sent at its start, each target is followed by what the Gasho
//! server tells of it, and this app, downloaded meanwhile, is opened again only once the rest are done. How one
//! update is done (taken in, checked, switched, put back) is as before.

use std::time::Duration;

use web_time::Instant;

use crate::bulk_update::{self, WAIT, version_key};
use crate::devices_cards::{Summary, SummaryMark};
use crate::i18n;
use crate::state::{
    LatestVersions, MachineInfo, Machines, SenjuInfo, ServerInfo, UpdateFailure, UpdateProgress, UpdateRollback,
};

/// How long the start of an update is waited for, once its command is sent: its answer, or a sign of it in what the
/// Gasho server tells (as the 端末 screen gives up on a command not answered).
pub const ANSWER_WAIT: Duration = Duration::from_secs(20);

/// How long the answer to a Senju's command is waited for: the Gasho server itself waits a minute for the gasho-senju
/// to say it began, and answers that it did not.
pub const SENJU_ANSWER_WAIT: Duration = Duration::from_secs(75);

/// This app, as the screen names it.
pub const APP_NAME: &str = "GPUI";

/// What a target is.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Kind {
    /// The Gasho server (gasho-hub).
    Hub,
    /// A working server's gasho-daemon, by the working server's id.
    Daemon(String),
    /// A Senju's gasho-senju, by its device's id.
    Senju(String),
    /// This app.
    App,
}

/// One to update: what it is, its name, and the versions it goes from (where known) and to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub kind: Kind,
    pub name: String,
    pub from: Option<String>,
    pub to: String,
}

/// The version a Senju's gasho-senju can be updated to now, if any: of one connected that says it can be updated
/// ([`SenjuInfo::update`]), where the Gasho server tells the latest ([`LatestVersions::senju`]).
pub fn senju_update_to(senju: &SenjuInfo, latest: Option<&LatestVersions>) -> Option<String> {
    let to = latest?.senju.as_deref()?;
    let update = senju.update.as_ref()?;
    if !senju.connected || !update.can_update || update.progress.is_some() {
        return None;
    }
    (senju.version.as_deref())
        .is_none_or(|v| version_key(to) > version_key(v))
        .then(|| to.to_owned())
}

/// The Senjus 「すべて更新」 updates now, as the Gasho server lists them. One that went back by itself from that very
/// version is left to its own card, as a working server is.
pub fn senju_targets(machines: &Machines) -> Vec<Target> {
    let latest = machines.latest.as_ref();
    (machines.senju.iter().flatten())
        .filter_map(|senju| {
            let to = senju_update_to(senju, latest)?;
            let rolled_back = (senju.update.as_ref()?.rolled_back.as_ref()).is_some_and(|r| r.from == to);
            (!rolled_back).then(|| Target {
                kind: Kind::Senju(senju.id.clone()),
                name: senju.name.clone(),
                from: senju.version.clone(),
                to,
            })
        })
        .collect()
}

/// What 「すべて更新」 updates now, as its dialog and its panel list them: the Gasho server, the working servers, the
/// Senjus, then this app, when a version of it can be put in (`app`: the versions it goes from and to).
pub fn targets(machines: &Machines, app: Option<(&str, &str)>) -> Vec<Target> {
    let earlier = bulk_update::targets(machines);
    let hub = earlier.iter().filter(|t| t.machine.is_none()).map(|t| Target {
        kind: Kind::Hub,
        name: i18n::text("together-hub-name").into_owned(),
        from: machines.server.as_ref().map(|s| s.version.clone()),
        to: t.version.clone(),
    });
    let daemons = earlier.iter().filter_map(|t| {
        let id = t.machine.as_ref()?;
        let machine = machines.list.iter().find(|m| m.id == *id);
        Some(Target {
            kind: Kind::Daemon(id.clone()),
            name: t.name.clone(),
            from: machine.and_then(|m| m.daemon_version.clone()),
            to: t.version.clone(),
        })
    });
    let app = app.map(|(from, to)| Target {
        kind: Kind::App,
        name: APP_NAME.into(),
        from: Some(from.to_owned()),
        to: to.to_owned(),
    });
    hub.chain(daemons).chain(senju_targets(machines)).chain(app).collect()
}

/// Whether the words after `name` follow it with no space between: not after Latin letters or digits (「GPUI を」).
pub fn follows_closely(name: &str) -> bool {
    !name.ends_with(|c: char| c.is_ascii_alphanumeric() || c == '.' || c == ')')
}

/// The highest of the versions; the first of those as high.
fn highest<'a>(versions: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    versions.reduce(|high, v| if version_key(v) > version_key(high) { v } else { high })
}

/// The highest version the targets go to.
pub fn highest_to(targets: &[Target]) -> &str {
    highest(targets.iter().map(|t| t.to.as_str())).unwrap_or_default()
}

/// The targets as the sentence at the top names them together: 「Gasho サーバー・working server 2 台・Senju 1 台・GPUI」.
pub fn names(targets: &[Target]) -> String {
    let count = |of: fn(&Kind) -> bool| targets.iter().filter(|t| of(&t.kind)).count();
    let daemons = count(|kind| matches!(kind, Kind::Daemon(_)));
    let senju = count(|kind| matches!(kind, Kind::Senju(_)));
    let mut names = vec![];
    if count(|kind| *kind == Kind::Hub) > 0 {
        names.push(i18n::text("together-hub-name").into_owned());
    }
    if daemons > 0 {
        names.push(i18n::text_with("together-names-daemons", [("count", daemons.into())]));
    }
    if senju > 0 {
        names.push(i18n::text_with("together-names-senju", [("count", senju.into())]));
    }
    if count(|kind| *kind == Kind::App) > 0 {
        names.push(APP_NAME.to_owned());
    }
    names.join(&i18n::text("together-names-separator"))
}

/// The sentence at the top with all of `targets` in it, from the one [`crate::devices_cards::summarize`] says of the
/// Gasho server and the working servers (`base`): it offers 「すべて更新」 whenever there is a target, and where it
/// tells of versions out, it names all that can be updated. `manual`: some are updated by a command on their
/// machine, which the sentence then says, as before.
pub fn summary(base: Summary, targets: &[Target], manual: bool) -> Summary {
    if targets.is_empty() {
        return base;
    }
    match base.mark {
        // An update runs, the latest versions are looked up, or the Gasho server cannot be reached.
        SummaryMark::Busy | SummaryMark::Off => base,
        // What went wrong stays said; 「すべて更新」 is offered beside it where 「今すぐ調べる」 is.
        SummaryMark::Warn => Summary {
            update: base.update || base.check,
            ..base
        },
        SummaryMark::Up | SummaryMark::Latest | SummaryMark::Done => {
            let names = names(targets);
            let can = if follows_closely(&names) {
                i18n::text_with("together-summary-can-close", [("names", names.into())])
            } else {
                i18n::text_with("together-summary-can", [("names", names.into())])
            };
            let by_command = base.sub.filter(|_| manual && base.mark == SummaryMark::Up);
            Summary {
                mark: SummaryMark::Up,
                title: i18n::text_with("together-summary-out", [("version", highest_to(targets).into())]),
                sub: Some(by_command.unwrap_or(can)),
                bar: None,
                update: true,
                check: true,
            }
        }
    }
}

/// Where one target's update stands in a run.
#[derive(Debug, Clone, PartialEq)]
pub enum Stand {
    /// Under way: what its step is, as the panel says it, and how far it is (0 to 1).
    Running {
        label: String,
        done: f64,
    },
    /// This app, downloaded and checked: it waits for the rest, to be opened again last.
    Ready,
    Done,
    /// Why it was not updated.
    Failed(String),
}

/// Where this app's own update stands, as the screen tells a run of it.
#[derive(Debug, Clone, PartialEq)]
pub enum AppStand {
    /// How much of the new version is downloaded (0 to 1).
    Downloading(f64),
    Checking,
    /// Downloaded and checked: it is put in once the person or the run says so.
    Ready,
    /// Handing over to the process that replaces the app.
    Leaving,
    /// Why it was not updated.
    Failed(String),
}

/// How a run ended, once nothing of it is under way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    /// All were updated, and this app was none of them.
    Done,
    /// All the rest were updated, and this app is ready to be opened again.
    AppReady,
    /// `count` were not updated; `app_ready`: this app is ready to be opened again all the same.
    Failed { count: usize, app_ready: bool },
}

struct Row {
    target: Target,
    stand: Stand,
    /// Whether its command was sent.
    sent: bool,
    /// The `requestId` of its command, until it is answered.
    request: Option<String>,
    /// Whether the update is known to have begun: its command was answered so, or the Gasho server tells of it.
    started: bool,
    /// The connection was lost before its command was answered: the answer is not coming.
    lost: bool,
    /// Since when its start is waited for.
    waits_since: Option<Instant>,
    /// When the failure and the going back it showed before the run were: those are not this run's.
    before: (Option<f64>, Option<f64>),
    since: Instant,
    /// The run itself gave up on it (not started, not answered, too long): the Gasho server tells nothing of why.
    gave_up: bool,
}

/// A run of 「すべて更新」, or of one card's update: every target at once.
pub struct Run {
    rows: Vec<Row>,
}

/// The steps of gasho-daemon's update in their order.
const DAEMON_STEPS: [&str; 5] = ["install", "check", "wait", "restart", "trial"];
/// The steps of the Gasho server's update.
const HUB_STEPS: [&str; 5] = ["install", "check", "drain", "restart", "trial"];
/// The steps of gasho-senju's update.
const SENJU_STEPS: [&str; 2] = ["install", "restart"];

/// What a step is, as the panel says it.
fn step_label(kind: &Kind, step: &str) -> String {
    let id = match (kind, step) {
        (_, "install") => "together-step-install",
        (Kind::Hub, "check") => "together-step-check-hub",
        (_, "check") => "together-step-check",
        (_, "wait") => "together-step-wait",
        (_, "drain") => "together-step-drain",
        (Kind::Hub, "restart") => "together-step-restart-hub",
        (_, "restart") => "together-step-restart",
        (_, "trial") => "together-step-trial",
        _ => "together-step-other",
    };
    i18n::text(id).into_owned()
}

/// An update at `step`: its label, and its place among the steps of its kind over their number. A step this app does
/// not know of, from a newer program, is only said to be under way, from the start.
fn at_step(kind: &Kind, step: &str) -> Stand {
    let steps: &[&str] = match kind {
        Kind::Hub => &HUB_STEPS,
        Kind::Daemon(_) => &DAEMON_STEPS,
        Kind::Senju(_) | Kind::App => &SENJU_STEPS,
    };
    let done = (steps.iter().position(|known| *known == step)).map_or(0., |at| at as f64 / steps.len() as f64);
    Stand::Running {
        label: step_label(kind, step),
        done,
    }
}

/// What is said of an update that failed and changed nothing.
pub fn failed_text(failed: &UpdateFailure) -> String {
    if failed.error.trim().is_empty() {
        i18n::text_with("together-failed-plain", [("version", failed.version.as_str().into())])
    } else {
        i18n::text_with(
            "together-failed",
            [
                ("version", failed.version.as_str().into()),
                ("error", failed.error.as_str().into()),
            ],
        )
    }
}

/// What is said of a new version that did not start and was put back.
pub fn rolled_back_text(rolled_back: &UpdateRollback) -> String {
    i18n::text_with(
        "together-rolled-back",
        [
            ("from", rolled_back.from.as_str().into()),
            ("to", rolled_back.to.as_str().into()),
        ],
    )
}

/// What a program tells of its update, the same of the three.
struct Told<'a> {
    /// Whether it answers now.
    connected: bool,
    /// The version it runs.
    running: Option<&'a str>,
    progress: Option<&'a UpdateProgress>,
    failed: Option<&'a UpdateFailure>,
    rolled_back: Option<&'a UpdateRollback>,
}

impl Row {
    fn fail_to_start(&mut self, error: &str) {
        self.request = None;
        self.gave_up = true;
        let said = i18n::text_with(
            "together-not-started",
            [("version", self.target.to.as_str().into()), ("error", error.into())],
        );
        self.stand = Stand::Failed(said.trim_end().to_owned());
    }

    fn running(&self) -> bool {
        matches!(self.stand, Stand::Running { .. })
    }

    /// Follows what the program tells of its update to the target's version: failed or gone back in this run, under
    /// way at a step, or done once it answers as that version with no update under way (past its trial).
    fn follow(&mut self, told: &Told) {
        let to = self.target.to.as_str();
        if let Some(failed) = (told.failed).filter(|f| f.version == to && Some(f.at) != self.before.0) {
            self.stand = Stand::Failed(failed_text(failed));
            return;
        }
        if let Some(rolled_back) = (told.rolled_back).filter(|r| r.from == to && Some(r.at) != self.before.1) {
            self.stand = Stand::Failed(rolled_back_text(rolled_back));
            return;
        }
        match told.progress {
            Some(progress) => {
                if progress.version == to {
                    self.started = true;
                }
                self.stand = at_step(&self.target.kind, &progress.step);
            }
            None if told.connected && told.running == Some(to) => {
                self.started = true;
                self.stand = Stand::Done;
            }
            None => {}
        }
    }
}

impl Run {
    /// A run of `targets`, started `now`: what each showed of an earlier failure is not this run's.
    pub fn new(targets: Vec<Target>, machines: &Machines, now: Instant) -> Self {
        let at = |failed: Option<&UpdateFailure>, rolled_back: Option<&UpdateRollback>| {
            (failed.map(|f| f.at), rolled_back.map(|r| r.at))
        };
        let rows = targets
            .into_iter()
            .map(|target| {
                let before = match &target.kind {
                    Kind::Hub => (machines.server.as_ref().and_then(|s| s.update.as_ref()))
                        .map_or((None, None), |u| at(u.failed.as_ref(), u.rolled_back.as_ref())),
                    Kind::Daemon(id) => (machines.list.iter().find(|m| m.id == *id))
                        .and_then(|m| m.update.as_ref())
                        .map_or((None, None), |u| at(u.failed.as_ref(), u.rolled_back.as_ref())),
                    Kind::Senju(id) => (machines.senju.iter().flatten().find(|s| s.id == *id))
                        .and_then(|s| s.update.as_ref())
                        .map_or((None, None), |u| at(u.failed.as_ref(), u.rolled_back.as_ref())),
                    Kind::App => (None, None),
                };
                Row {
                    stand: Stand::Running {
                        label: i18n::text("together-step-starting").into_owned(),
                        done: 0.,
                    },
                    sent: target.kind == Kind::App,
                    request: None,
                    started: target.kind == Kind::App,
                    lost: false,
                    waits_since: None,
                    before,
                    since: now,
                    gave_up: false,
                    target,
                }
            })
            .collect();
        Self { rows }
    }

    fn row(&mut self, kind: &Kind) -> Option<&mut Row> {
        self.rows.iter_mut().find(|row| row.target.kind == *kind)
    }

    /// The targets whose commands are still to be sent: all but this app, which the screen downloads itself.
    pub fn to_send(&self) -> Vec<Target> {
        (self.rows.iter().filter(|row| !row.sent && row.running()))
            .map(|row| row.target.clone())
            .collect()
    }

    /// The command of `kind` was sent as `request_id`.
    pub fn sent(&mut self, kind: &Kind, request_id: String, now: Instant) {
        if let Some(row) = self.row(kind) {
            row.sent = true;
            row.request = Some(request_id);
            row.waits_since = Some(now);
        }
    }

    /// The command of `kind` could not be sent, or this app's download could not be started.
    pub fn send_failed(&mut self, kind: &Kind, error: &str) {
        if let Some(row) = self.row(kind) {
            row.sent = true;
            row.fail_to_start(error);
        }
    }

    /// The answer to a command: the target it was of and whether its update began, or none when it is not one of this
    /// run's.
    pub fn answered(&mut self, request_id: &str, ok: bool, error: Option<&str>) -> Option<(Kind, bool)> {
        let row = (self.rows.iter_mut()).find(|row| row.request.as_deref() == Some(request_id))?;
        row.request = None;
        if ok {
            row.started = true;
        } else if row.running() {
            row.fail_to_start(error.unwrap_or_default());
        }
        Some((row.target.kind.clone(), ok))
    }

    /// The connection was lost: the answers to the commands sent are not coming, as gasho-hub answers on the
    /// connection they came on. Their updates may have begun all the same: they are followed on, once this app is
    /// connected again.
    pub fn connection_lost(&mut self) {
        for row in self.rows.iter_mut().filter(|row| row.request.is_some()) {
            row.request = None;
            row.lost = true;
            row.waits_since = None;
        }
    }

    /// Looks at what the Gasho server tells of each target (while this app is `online` to it), at this app's own
    /// update (`app`), and at how long each takes: one that does not start in [`ANSWER_WAIT`] ([`SENJU_ANSWER_WAIT`] for a Senju), or is not done in
    /// [`WAIT`], is given up, so that the run always ends.
    pub fn observe(&mut self, machines: &Machines, online: bool, app: Option<&AppStand>, now: Instant) {
        for row in self.rows.iter_mut().filter(|row| row.sent) {
            if !matches!(row.stand, Stand::Running { .. } | Stand::Ready) {
                continue;
            }
            match row.target.kind.clone() {
                Kind::App => {
                    match app {
                        Some(AppStand::Downloading(done)) => {
                            let percent = (done.clamp(0., 1.) * 100.).round();
                            row.stand = Stand::Running {
                                label: i18n::text_with(
                                    "together-step-download",
                                    [
                                        ("version", row.target.to.as_str().into()),
                                        ("percent", i18n::plain(percent)),
                                    ],
                                ),
                                // The download is most of it; checking it is the rest.
                                done: done.clamp(0., 1.) * 0.8,
                            };
                        }
                        Some(AppStand::Checking) => {
                            row.stand = Stand::Running {
                                label: i18n::text_with(
                                    "together-step-checking",
                                    [("version", row.target.to.as_str().into())],
                                ),
                                done: 0.8,
                            };
                        }
                        Some(AppStand::Ready | AppStand::Leaving) => row.stand = Stand::Ready,
                        Some(AppStand::Failed(why)) => row.stand = Stand::Failed(why.clone()),
                        None => {}
                    }
                    if row.stand == Stand::Ready {
                        continue;
                    }
                }
                Kind::Hub if online => {
                    if let Some(server) = machines.server.as_ref() {
                        follow_hub(row, server);
                    }
                }
                Kind::Hub => {}
                Kind::Daemon(id) if online => match machines.list.iter().find(|m| m.id == id) {
                    Some(machine) => follow_daemon(row, machine),
                    None => gone(row),
                },
                Kind::Senju(id) if online => {
                    // No list: a Gasho server that does not tell of the Senjus yet, as it starts again.
                    if let Some(list) = machines.senju.as_ref() {
                        match list.iter().find(|s| s.id == id) {
                            Some(senju) => follow_senju(row, senju),
                            None => gone(row),
                        }
                    }
                }
                Kind::Daemon(_) | Kind::Senju(_) => {}
            }
            if !row.running() {
                continue;
            }
            if online && !row.started && (row.request.is_some() || row.lost) {
                let since = *row.waits_since.get_or_insert(now);
                let wait = match row.target.kind {
                    Kind::Senju(_) if !row.lost => SENJU_ANSWER_WAIT,
                    _ => ANSWER_WAIT,
                };
                if now.saturating_duration_since(since) >= wait {
                    let why = if row.lost {
                        crate::state::result_lost().into_owned()
                    } else {
                        i18n::text("together-not-answered").into_owned()
                    };
                    row.fail_to_start(&why);
                    continue;
                }
            }
            if now.saturating_duration_since(row.since) >= WAIT {
                row.request = None;
                row.gave_up = true;
                row.stand = Stand::Failed(i18n::text_with(
                    "together-timed-out",
                    [("version", row.target.to.as_str().into())],
                ));
            }
        }
    }

    /// The targets in their order, each with where it stands.
    pub fn rows(&self) -> impl Iterator<Item = (&Target, &Stand)> {
        self.rows.iter().map(|row| (&row.target, &row.stand))
    }

    /// The targets of the run.
    pub fn targets(&self) -> Vec<Target> {
        self.rows.iter().map(|row| row.target.clone()).collect()
    }

    /// Whether this app is one of the targets.
    pub fn has_app(&self) -> bool {
        self.rows.iter().any(|row| row.target.kind == Kind::App)
    }

    /// How many are no longer under way, of how many: this app counts once it is ready.
    pub fn finished(&self) -> (usize, usize) {
        (self.rows.iter().filter(|row| !row.running()).count(), self.rows.len())
    }

    /// How the run ended: none while any is under way.
    pub fn end(&self) -> Option<End> {
        if self.rows.iter().any(Row::running) {
            return None;
        }
        let count = (self.rows.iter())
            .filter(|row| matches!(row.stand, Stand::Failed(_)))
            .count();
        let app_ready = self.rows.iter().any(|row| row.stand == Stand::Ready);
        Some(if count > 0 {
            End::Failed { count, app_ready }
        } else if app_ready {
            End::AppReady
        } else {
            End::Done
        })
    }

    /// Those the run itself gave up on, each with why: what their cards say once the panel is closed, as the Gasho
    /// server tells nothing of it. What a program tells of its own failure, its card says as before.
    pub fn gave_up(&self) -> Vec<(Kind, String)> {
        (self.rows.iter().filter(|row| row.gave_up))
            .filter_map(|row| match &row.stand {
                Stand::Failed(why) => Some((row.target.kind.clone(), why.clone())),
                _ => None,
            })
            .collect()
    }
}

/// It is not registered any more.
fn gone(row: &mut Row) {
    row.gave_up = true;
    row.stand = Stand::Failed(i18n::text("together-gone").into_owned());
}

fn follow_hub(row: &mut Row, server: &ServerInfo) {
    let update = server.update.as_ref();
    row.follow(&Told {
        connected: update.is_some(),
        running: Some(server.version.as_str()),
        progress: update.and_then(|u| u.progress.as_ref()),
        failed: update.and_then(|u| u.failed.as_ref()),
        rolled_back: update.and_then(|u| u.rolled_back.as_ref()),
    });
}

fn follow_daemon(row: &mut Row, machine: &MachineInfo) {
    let update = machine.update.as_ref();
    row.follow(&Told {
        connected: machine.connected,
        running: machine.daemon_version.as_deref(),
        progress: update.and_then(|u| u.progress.as_ref()),
        // What it told before it went away is not of now.
        failed: update.and_then(|u| u.failed.as_ref()).filter(|_| machine.connected),
        rolled_back: (update.and_then(|u| u.rolled_back.as_ref())).filter(|_| machine.connected),
    });
}

fn follow_senju(row: &mut Row, senju: &SenjuInfo) {
    let update = senju.update.as_ref();
    row.follow(&Told {
        connected: senju.connected,
        running: senju.version.as_deref(),
        progress: update.and_then(|u| u.progress.as_ref()),
        failed: update.and_then(|u| u.failed.as_ref()).filter(|_| senju.connected),
        rolled_back: (update.and_then(|u| u.rolled_back.as_ref())).filter(|_| senju.connected),
    });
}
