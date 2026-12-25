// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「すべて更新」 of the 端末 screen, as gasho-web's `update-all` has it: the working servers whose gasho-daemon can be
//! updated now, one after another, each once its update is done, and the Gasho server last (its restart drops this
//! app's connection, which the app makes again by itself, and the run waits until it is past its trial). A failure
//! does not stop the rest.

use std::borrow::Cow;
use std::collections::{HashMap, VecDeque};
use std::time::Duration;

use web_time::Instant;

use crate::i18n;
use crate::state::{LatestVersions, MachineInfo, Machines, ServerInfo, result_lost};

/// How long to wait for one working server's update before going on to the next.
pub const WAIT: Duration = Duration::from_secs(10 * 60);

/// The numbers of "x.y.z" (a missing or non-numeric part is 0), to compare versions by.
pub fn version_key(version: &str) -> [u64; 3] {
    let mut parts = version.trim_start_matches('v').split('.');
    std::array::from_fn(|_| {
        parts
            .next()
            .and_then(|part| {
                let end = part.find(|ch: char| !ch.is_ascii_digit()).unwrap_or(part.len());
                part[..end].parse::<u64>().ok()
            })
            .unwrap_or_default()
    })
}

/// A gasho-hub (`machine` none) or a working server's gasho-daemon to update, or to put back to an older version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateTarget {
    pub machine: Option<String>,
    pub name: String,
    pub version: String,
    pub back: bool,
}

/// The version a working server's gasho-daemon can be updated to now, if any.
pub fn daemon_update_to(machine: &MachineInfo, latest: Option<&LatestVersions>) -> Option<String> {
    let to = latest?.daemon.as_deref()?;
    let update = machine.update.as_ref()?;
    if !machine.connected || !update.can_update || update.progress.as_ref().is_some_and(|p| p.step != "trial") {
        return None;
    }
    // A TypeScript gasho-daemon (0.x) cannot update itself to 1.x: it is installed again.
    let current = machine.daemon_version.as_deref();
    if version_key(to)[0] >= 1 && current.is_some_and(|v| version_key(v)[0] == 0) {
        return None;
    }
    current
        .is_none_or(|v| version_key(to) > version_key(v))
        .then(|| to.to_owned())
}

/// The version gasho-hub can be updated to now, if any.
pub fn hub_update_to(server: Option<&ServerInfo>, latest: Option<&LatestVersions>) -> Option<String> {
    let to = latest?.hub.as_deref()?;
    let server = server?;
    let update = server.update.as_ref()?;
    if !update.can_update || update.progress.as_ref().is_some_and(|p| p.step != "trial") {
        return None;
    }
    (version_key(to) > version_key(&server.version)).then(|| to.to_owned())
}

/// What 「すべて更新」 updates now, in the order it does: the working servers (as the list has them), then gasho-hub.
/// One that went back by itself from that very version (it did not start) is left to its own row.
pub fn targets(machines: &Machines) -> Vec<UpdateTarget> {
    let latest = machines.latest.as_ref();
    let daemons = machines.list.iter().filter_map(|m| {
        let to = daemon_update_to(m, latest)?;
        let rolled_back = m.update.as_ref()?.rolled_back.as_ref().is_some_and(|r| r.from == to);
        (!rolled_back).then(|| UpdateTarget {
            machine: Some(m.id.clone()),
            name: m.name.clone(),
            version: to,
            back: false,
        })
    });
    let server = machines.server.as_ref();
    let hub = hub_update_to(server, latest)
        .filter(|to| {
            server
                .and_then(|s| s.update.as_ref())
                .and_then(|u| u.rolled_back.as_ref())
                .is_none_or(|r| r.from != *to)
        })
        .map(|version| UpdateTarget {
            machine: None,
            name: i18n::text("common-gasho-server").into(),
            version,
            back: false,
        });
    daemons.chain(hub).collect()
}

/// What waits on a working server that an update would affect (gasho-web's `pendingWork`): inputs still to send, and
/// permission requests. A question read from the session's screen ("question:…") is read again after the restart; a
/// permission request held through Claude Code's hook is not.
pub fn pending_work(machine: &MachineInfo) -> (u32, usize) {
    let inputs = machine.sessions.iter().map(|s| s.pending_inputs).sum();
    let requests = (machine.sessions.iter())
        .flat_map(|s| &s.permission_requests)
        .filter(|r| !r.id.starts_with("question:"))
        .count();
    (inputs, requests)
}

/// Whether `version` is of a Rust program (1.x and later); 0.x were TypeScript, released in 4rtofl/Gasho.Legacy.
fn is_rust(version: &str) -> bool {
    version_key(version)[0] >= 1
}

/// The changes between two versions of gasho-daemon (`hub` false) or of the Gasho server, on GitHub (gasho-web's
/// `releaseChangesUrl`): each release is tagged <program>-v<version>, the TypeScript ones (0.x) in 4rtofl/Gasho.Legacy
/// and the Rust ones in the program's own repository. Between a TypeScript and a Rust version, the newer one's release.
pub fn changes_url(hub: bool, from: &str, to: &str) -> String {
    let (program, rust) = if hub {
        ("hub", "4rtofl/Gasho.Hub")
    } else {
        ("daemon", "4rtofl/Gasho.Daemon")
    };
    let repository = |v: &str| if is_rust(v) { rust } else { "4rtofl/Gasho.Legacy" };
    let tag = |v: &str| format!("{program}-v{v}");
    if is_rust(from) != is_rust(to) {
        let newer = if version_key(from) > version_key(to) { from } else { to };
        return format!("https://github.com/{}/releases/tag/{}", repository(newer), tag(newer));
    }
    format!(
        "https://github.com/{}/compare/{}...{}",
        repository(to),
        tag(from),
        tag(to)
    )
}

/// The changes between two versions of this app, Gasho or Gasho Canary, on GitHub.
pub fn app_changes_url(from: &str, to: &str) -> String {
    let tag = crate::edition::RELEASE_TAG;
    format!("https://github.com/4rtofl/Gasho.GPUI/compare/{tag}{from}...{tag}{to}")
}

/// A trial's length as the screen says it: in minutes when whole ones, else in seconds (gasho-web's `trialLength`).
pub fn trial_length(ms: f64) -> String {
    if ms % 60_000. == 0. {
        i18n::text_with("devices-minutes", [("count", i18n::plain(ms / 60_000.))])
    } else {
        i18n::text_with("devices-seconds", [("count", i18n::plain((ms / 1000.).round()))])
    }
}

/// What a working server's row says while its new gasho-daemon is on trial (gasho-web's `trialLabel`).
pub fn trial_label(trial_ms: Option<f64>) -> String {
    match trial_ms {
        Some(ms) => i18n::text_with("devices-trial-for", [("length", trial_length(ms).into())]),
        None => i18n::text("devices-trial").into(),
    }
}

/// A line of 「すべて更新」's dialog: what it updates, from and to which version, and what waits on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateItem {
    pub name: String,
    pub from: Option<String>,
    pub to: String,
    /// Inputs still to send, and permission requests (a working server's).
    pub inputs: u32,
    pub requests: usize,
    /// Its changes on GitHub, where the version it goes from is known.
    pub changes: Option<String>,
}

/// What 「すべて更新」's dialog lists, in the order it updates them (gasho-web's `ConfirmAll`).
pub fn items(machines: &Machines, targets: &[UpdateTarget]) -> Vec<UpdateItem> {
    targets
        .iter()
        .map(|target| match &target.machine {
            Some(id) => {
                let machine = machines.list.iter().find(|m| m.id == *id);
                let from = machine.and_then(|m| m.daemon_version.clone());
                let (inputs, requests) = machine.map(pending_work).unwrap_or_default();
                UpdateItem {
                    name: target.name.clone(),
                    changes: from.as_deref().map(|from| changes_url(false, from, &target.version)),
                    from,
                    to: target.version.clone(),
                    inputs,
                    requests,
                }
            }
            None => {
                let from = machines.server.as_ref().map(|s| s.version.clone());
                UpdateItem {
                    name: target.name.clone(),
                    changes: from.as_deref().map(|from| changes_url(true, from, &target.version)),
                    from,
                    to: target.version.clone(),
                    inputs: 0,
                    requests: 0,
                }
            }
        })
        .collect()
}

/// What 「すべて更新」's dialog asks of the `items` it lists: with the version they go to, where it is one for all.
pub fn all_title(items: &[UpdateItem]) -> String {
    let count = items.len();
    match items.split_first() {
        Some((first, rest)) if rest.iter().all(|item| item.to == first.to) => i18n::text_with(
            "devices-update-all-title-to",
            [("count", count.into()), ("version", first.to.as_str().into())],
        ),
        _ => i18n::text_with("devices-update-all-title", [("count", count.into())]),
    }
}

/// What 「すべて更新」's dialog says under the list.
pub fn all_note() -> Cow<'static, str> {
    i18n::text("devices-update-all-note")
}

/// Where a working server's update stands, as 「すべて更新」 waits for it before the next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Running,
    /// Running the new version (on trial or past it).
    Done,
    /// It failed without changing anything: the row says why.
    Failed,
    /// The working server is no longer registered.
    Gone,
}

/// `failed_before` is the time of the failure the row showed before the update was started; `seen` is whether its
/// progress has been seen (the answer to `daemon.update` may come before the working server says it started).
pub fn update_outcome(machine: Option<&MachineInfo>, version: &str, failed_before: Option<f64>, seen: bool) -> Outcome {
    let Some(machine) = machine else {
        return Outcome::Gone;
    };
    if !machine.connected {
        return Outcome::Running;
    }
    let update = machine.update.as_ref();
    if update
        .and_then(|u| u.failed.as_ref())
        .is_some_and(|f| f.version == version && Some(f.at) != failed_before)
    {
        return Outcome::Failed;
    }
    if update
        .and_then(|u| u.progress.as_ref())
        .is_some_and(|p| p.step != "trial")
    {
        return Outcome::Running;
    }
    if seen || machine.daemon_version.as_deref() == Some(version) {
        Outcome::Done
    } else {
        Outcome::Running
    }
}

/// Where the Gasho server's update stands, as 「すべて更新」 waits for it (gasho-web's `hubUpdateOutcome`): running
/// while this app is not connected to it and while the update runs, its trial included; done once it runs `version`
/// past its trial; failed when it failed or went back by itself. `before` is the times of the failure and of the going
/// back its row showed when the update was started.
pub fn hub_outcome(
    server: Option<&ServerInfo>,
    online: bool,
    version: &str,
    before: (Option<f64>, Option<f64>),
) -> Outcome {
    let Some((server, update)) = server.and_then(|s| Some((s, s.update.as_ref()?))).filter(|_| online) else {
        return Outcome::Running;
    };
    if update
        .failed
        .as_ref()
        .is_some_and(|f| f.version == version && Some(f.at) != before.0)
    {
        return Outcome::Failed;
    }
    if (update.rolled_back.as_ref()).is_some_and(|r| r.from == version && Some(r.at) != before.1) {
        return Outcome::Failed;
    }
    if update.progress.is_some() {
        return Outcome::Running;
    }
    if server.version == version {
        Outcome::Done
    } else {
        Outcome::Running
    }
}

struct Running {
    target: UpdateTarget,
    /// Whether the command was sent.
    sent: bool,
    /// The `requestId` of the command, until it is answered.
    request: Option<String>,
    failed_before: Option<f64>,
    /// The Gasho server's: the times of its failure and of its going back when it was started.
    hub_before: (Option<f64>, Option<f64>),
    seen: bool,
    since: Instant,
}

/// A run of 「すべて更新」: what is left, the one being updated, and what failed.
pub struct UpdateAll {
    queue: VecDeque<UpdateTarget>,
    total: usize,
    running: Option<Running>,
    /// Why a target's update did not go, by machine (none: gasho-hub).
    pub failures: HashMap<Option<String>, String>,
}

impl UpdateAll {
    pub fn new(targets: Vec<UpdateTarget>) -> Self {
        Self {
            total: targets.len(),
            queue: targets.into(),
            running: None,
            failures: HashMap::new(),
        }
    }

    /// The one being updated: its place in the run (from 1), how many the run updates, and its name.
    pub fn progress(&self) -> Option<(usize, usize, &str)> {
        let running = self.running.as_ref()?;
        Some((self.total - self.queue.len(), self.total, running.target.name.as_str()))
    }

    /// The target being updated now.
    pub fn running(&self) -> Option<&UpdateTarget> {
        self.running.as_ref().map(|r| &r.target)
    }

    /// Whether `machine`'s target (none: gasho-hub's) is still in the queue, to be updated after the one now (the mark
    /// of gasho-web's `waiting`).
    pub fn waits(&self, machine: Option<&str>) -> bool {
        self.queue.iter().any(|t| t.machine.as_deref() == machine)
    }

    /// Leaves the rest and forgets what failed: the screen was left (gasho-web keeps both in it).
    pub fn cancel(&mut self) {
        self.queue.clear();
        self.running = None;
        self.failures.clear();
    }

    /// Whether nothing is left to do.
    pub fn is_finished(&self) -> bool {
        self.queue.is_empty() && self.running.is_none()
    }

    /// Takes the next target off the queue once none is being updated, to send its command; skips those updated or
    /// gone meanwhile, the Gasho server's too (gasho-web's `updateHub`).
    pub fn begin_next(&mut self, machines: &Machines, now: Instant) -> Option<UpdateTarget> {
        if self.running.is_some() {
            return None;
        }
        while let Some(target) = self.queue.pop_front() {
            let failed_before = match &target.machine {
                Some(id) => {
                    let Some(machine) = machines.list.iter().find(|m| m.id == *id) else {
                        continue;
                    };
                    if daemon_update_to(machine, machines.latest.as_ref()).is_none() {
                        continue;
                    }
                    machine.update.as_ref().and_then(|u| u.failed.as_ref()).map(|f| f.at)
                }
                None if hub_update_to(machines.server.as_ref(), machines.latest.as_ref()).is_none() => continue,
                None => None,
            };
            let hub = machines.server.as_ref().and_then(|s| s.update.as_ref());
            let hub_before = (
                hub.and_then(|u| u.failed.as_ref()).map(|f| f.at),
                hub.and_then(|u| u.rolled_back.as_ref()).map(|r| r.at),
            );
            self.running = Some(Running {
                target: target.clone(),
                sent: false,
                request: None,
                failed_before,
                hub_before,
                seen: false,
                since: now,
            });
            return Some(target);
        }
        None
    }

    /// The command could not be sent.
    pub fn send_failed(&mut self, error: &str) {
        self.fail_to_start(error);
    }

    /// The command was sent as `request_id`.
    pub fn sent(&mut self, request_id: String) {
        if let Some(running) = &mut self.running {
            running.request = Some(request_id);
            running.sent = true;
        }
    }

    /// The answer to the command. `false` when it is not the one being waited for.
    pub fn answered(&mut self, request_id: &str, ok: bool, error: Option<&str>) -> bool {
        let Some(running) = &mut self.running else {
            return false;
        };
        if running.request.as_deref() != Some(request_id) {
            return false;
        }
        running.request = None;
        if !ok {
            self.fail_to_start(error.unwrap_or_default());
        }
        true
    }

    /// The connection was lost: the answer to the command sent is not coming, as gasho-hub answers on the connection it
    /// came on (gasho-web's `endWaits`). The update waited for is waited for on, and the rest go on once this app is
    /// connected again.
    pub fn connection_lost(&mut self) {
        if self.running.as_ref().is_some_and(|r| r.request.is_some()) {
            self.fail_to_start(&result_lost());
        }
    }

    /// Whether it waits for the Gasho server's update to be done, which drops this app's connection as it restarts:
    /// the run goes on once the app is connected again.
    pub fn waits_for_hub(&self) -> bool {
        self.running
            .as_ref()
            .is_some_and(|r| r.target.machine.is_none() && r.sent && r.request.is_none())
    }

    /// Looks at what the working server (or the Gasho server, while this app is `online` to it) says of the update
    /// being waited for, and at how long it takes.
    pub fn observe(&mut self, machines: &Machines, online: bool, now: Instant) {
        let Some(running) = &mut self.running else {
            return;
        };
        if running.request.is_some() || !running.sent {
            return;
        }
        let Some(id) = running.target.machine.clone() else {
            let version = running.target.version.clone();
            match hub_outcome(machines.server.as_ref(), online, &version, running.hub_before) {
                Outcome::Running => {
                    if now.saturating_duration_since(running.since) >= WAIT {
                        self.give_up();
                    }
                }
                Outcome::Done | Outcome::Failed | Outcome::Gone => self.running = None,
            }
            return;
        };
        let machine = machines.list.iter().find(|m| m.id == id);
        let version = running.target.version.clone();
        if machine
            .and_then(|m| m.update.as_ref())
            .and_then(|u| u.progress.as_ref())
            .is_some_and(|p| p.version == version && p.step != "trial")
        {
            running.seen = true;
        }
        match update_outcome(machine, &version, running.failed_before, running.seen) {
            Outcome::Running => {
                if now.saturating_duration_since(running.since) >= WAIT {
                    self.give_up();
                }
            }
            // "Failed": the row says why, as for an update of its own.
            Outcome::Done | Outcome::Failed | Outcome::Gone => self.running = None,
        }
    }

    fn fail_to_start(&mut self, error: &str) {
        if let Some(running) = self.running.take() {
            let version = running.target.version.as_str().into();
            let why = i18n::text_with("devices-not-started", [("version", version), ("why", error.into())]);
            self.failures.insert(running.target.machine, why);
        }
    }

    /// The update waited for took longer than [`WAIT`].
    fn give_up(&mut self) {
        if let Some(running) = self.running.take() {
            let version = running.target.version.as_str().into();
            let why = i18n::text_with("devices-gave-up", [("version", version)]);
            self.failures.insert(running.target.machine, why);
        }
    }
}
