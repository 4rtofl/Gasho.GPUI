//! 「すべて更新」 of the 端末 screen, as gasho-web's `update-all` has it: the working servers whose gasho-daemon can be
//! updated now, one after another, each once its update is done, and the Gasho server last (its restart drops this
//! app's connection, which the app makes again by itself). A failure does not stop the rest.

use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

use crate::state::{LatestVersions, MachineInfo, Machines, ServerInfo};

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
            name: format!("「{}」の gasho-daemon", m.name),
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
            name: "Gasho サーバー".into(),
            version,
            back: false,
        });
    daemons.chain(hub).collect()
}

/// What the dialog that asks first says each of `targets` does and what waits on it.
pub fn describe(machines: &Machines, targets: &[UpdateTarget]) -> String {
    let mut lines: Vec<String> = targets
        .iter()
        .map(|target| match &target.machine {
            Some(id) => {
                let machine = machines.list.iter().find(|m| m.id == *id);
                let from = machine.and_then(|m| m.daemon_version.as_deref());
                let mut line = match from {
                    Some(from) => format!("・{}：{from} → {}", target.name, target.version),
                    None => format!("・{}：{}", target.name, target.version),
                };
                let inputs: u32 = machine.map_or(0, |m| m.sessions.iter().map(|s| s.pending_inputs).sum());
                let requests = machine.map_or(0, |m| {
                    m.sessions
                        .iter()
                        .flat_map(|s| &s.permission_requests)
                        .filter(|r| !r.id.starts_with("question:"))
                        .count()
                });
                if inputs > 0 {
                    line.push_str(&format!(
                        "\n　送るのを待っている入力が {inputs} 件あります。送り終えてから切り替えます（5 分たっても残っていれば、更新をやめます）。"
                    ));
                }
                if requests > 0 {
                    line.push_str(&format!(
                        "\n　権限の確認を待っているものが {requests} 件あります。動かし直したあとは Gasho から答えられなくなります。"
                    ));
                }
                line
            }
            None => {
                let from = machines.server.as_ref().map(|s| s.version.as_str()).unwrap_or_default();
                format!("・{}：{from} → {}（最後に更新します）", target.name, target.version)
            }
        })
        .collect();
    lines.push(String::new());
    lines.push(
        "working server は 1 台ずつ、新しいバージョンを取り込み、起動できることを確かめてから切り替えます。1 台の更新が終わってから、次に進みます。うまくいかなかったものは何も変えずに、残りを続けます。"
            .into(),
    );
    lines.push(
        "セッションは止まりません。動かし直すあいだ（10 秒ほど）は、その working server の様子が届きません。".into(),
    );
    if targets.iter().any(|t| t.machine.is_none()) {
        lines.push(
            "Gasho サーバーは、working server の更新がすべて終わってから更新します。起動し直すあいだ、Gasho との接続が切れます。"
                .into(),
        );
    }
    lines.push("この画面を離れると、そのとき更新しているもののあとは更新しません。".into());
    lines.join("\n")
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

struct Running {
    target: UpdateTarget,
    /// Whether the command was sent.
    sent: bool,
    /// The `requestId` of the command, until it is answered.
    request: Option<String>,
    failed_before: Option<f64>,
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

    /// Leaves the rest: the screen was left.
    pub fn cancel(&mut self) {
        self.queue.clear();
        self.running = None;
    }

    /// Whether nothing is left to do.
    pub fn is_finished(&self) -> bool {
        self.queue.is_empty() && self.running.is_none()
    }

    /// Takes the next target off the queue once none is being updated, to send its command; skips those updated or
    /// gone meanwhile.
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
                None => None,
            };
            self.running = Some(Running {
                target: target.clone(),
                sent: false,
                request: None,
                failed_before,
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
        } else if running.target.machine.is_none() {
            // gasho-hub restarts: nothing to wait for, and the connection is made again by itself.
            self.running = None;
        }
        true
    }

    /// Looks at what the working server says of the update being waited for, and at how long it takes.
    pub fn observe(&mut self, machines: &Machines, now: Instant) {
        let Some(running) = &mut self.running else {
            return;
        };
        let Some(id) = running.target.machine.clone() else {
            return;
        };
        if running.request.is_some() || !running.sent {
            return;
        }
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
                    let why = format!("{version} への更新が 10 分たっても終わらないので、待たずに次に進みました。");
                    self.fail(why);
                }
            }
            // "Failed": the row says why, as for an update of its own.
            Outcome::Done | Outcome::Failed | Outcome::Gone => self.running = None,
        }
    }

    fn fail_to_start(&mut self, error: &str) {
        if let Some(running) = self.running.take() {
            let why = format!("{} への更新を始められませんでした。{error}", running.target.version);
            self.failures.insert(running.target.machine, why);
        }
    }

    fn fail(&mut self, why: String) {
        if let Some(running) = self.running.take() {
            self.failures.insert(running.target.machine, why);
        }
    }
}
