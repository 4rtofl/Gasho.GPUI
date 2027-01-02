// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The list and the transcript the screen shows from what `/ws/client` tells of the machines and their sessions, whose
//! messages are gasho-gpui-protocol's.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

pub use gasho_gpui_protocol::messages::*;
use serde::Deserialize;
use web_time::Instant;

use crate::i18n;
use crate::image_view::is_more_image;
use crate::plugin::{PluginCatalog, PluginInfo};
use crate::version::version_key;
use crate::worktree::{self, WorktreeEntry};

/// What was asked for while the app was not connected, so that nothing was sent (gasho-web's `sendCommand`).
pub fn not_connected() -> Cow<'static, str> {
    i18n::text("common-not-connected")
}

/// What was sent on a connection lost before its answer came (gasho-web's `endWaits`). It may have been done all the
/// same, so no one is told to send it again.
pub fn result_lost() -> Cow<'static, str> {
    i18n::text("common-result-lost")
}

/// The `features` this app says: only the sessions that changed, rather than the whole machine, and, in Gasho Canary
/// only, what its trial features take.
pub use crate::trial::FEATURES;

/// The agents besides Claude Code, which every gasho-daemon starts, in the order the screen offers them: Qwen Code
/// among them in Gasho Canary only ([`crate::trial::OTHER_AGENTS`]).
pub use crate::trial::OTHER_AGENTS;

/// The first gasho-daemon that knows Antigravity (4rtofl/Gasho.Daemon#130): an older one never lists it.
pub const ANTIGRAVITY_DAEMON_VERSION: &str = "1.23.2";

/// The first Gasho server that relays Antigravity (4rtofl/Gasho.Hub#101): an older one leaves it out of what a working
/// server has, so that it looks as if agy were not found there.
pub const ANTIGRAVITY_HUB_VERSION: &str = "1.27.2";

/// What the agent is called as the one who works and answers in a session ("Claude からの質問").
pub fn agent_speaker(agent: &str) -> &str {
    match agent {
        CLAUDE => "Claude",
        QWEN => "Qwen",
        other => agent_name(other),
    }
}

/// What the screen calls an agent.
pub fn agent_name(agent: &str) -> &str {
    match agent {
        CLAUDE => "Claude Code",
        CODEX => "Codex",
        ANTIGRAVITY => "Antigravity",
        QWEN => "Qwen Code",
        other => other,
    }
}

/// What to run on the working server to log in to the agent. Qwen Code's asks for the model to use (/auth).
pub fn agent_login_command(agent: &str) -> Option<&'static str> {
    match agent {
        CLAUDE => Some("claude auth login"),
        CODEX => Some("codex login"),
        ANTIGRAVITY => Some("agy acp --login"),
        QWEN => Some("qwen"),
        _ => None,
    }
}

/// What the screen says of an agent's `AgentInfo::status`.
pub fn agent_status_label(status: &str) -> Cow<'static, str> {
    i18n::text(match status {
        "available" => "app-agent-available",
        "loginRequired" => "app-agent-logged-out",
        _ => "app-agent-unknown",
    })
}

/// Why a working server whose gasho-daemon knows Antigravity has none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AntigravityAbsence {
    /// gasho-daemon did not find agy.
    Agy,
    /// The Gasho server is too old to relay Antigravity: whether agy is there cannot be told.
    Hub,
}

/// A line of the 端末 screen about an agent on a working server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentStateLine {
    /// The agent's name, with its version when known.
    pub agent: String,
    /// Whether it can be used, or why it is not there.
    pub state: String,
    /// What to run on the working server to log in, when the agent needs it.
    pub login: Option<&'static str>,
}

/// What of a file Claude sent asks more than what gasho-daemon tells: the images this app shows.
pub trait SentImage {
    /// Whether it is shown as an image. gasho-daemon lists as files those not every screen draws.
    fn is_image(&self) -> bool;
}

impl SentImage for SentFile {
    fn is_image(&self) -> bool {
        match self.kind {
            SentFileKind::Image => true,
            SentFileKind::Video => false,
            SentFileKind::File => is_more_image(&self.path),
        }
    }
}

/// What of a working server's agents asks more than what it tells: which this app offers, the versions, the texts.
pub trait MachineAgents {
    /// Why it has no Antigravity though its gasho-daemon knows it (an older one lists none, which is told apart by its
    /// version). None where it has Antigravity, or while the Gasho server's version is not known.
    fn antigravity_absence(&self, hub_version: Option<&str>) -> Option<AntigravityAbsence>;

    /// What the 端末 screen says of its agents: each one's version and whether it can be used, with the login it needs,
    /// then why Antigravity is not there. Nothing while it is offline.
    fn agent_states(&self, hub_version: Option<&str>) -> Vec<AgentStateLine>;

    /// Whether the agent can be picked as the default here: it is installed, and its gasho-daemon starts it. Claude
    /// Code always is.
    /// Gasho offers no Qwen Code (the trial feature qwen-code, [`crate::trial::offers_agent`]).
    fn offers(&self, agent: &str) -> bool;

    /// Whether the agent is offered here and logged in.
    fn usable(&self, agent: &str) -> bool;
}

impl MachineAgents for MachineInfo {
    fn antigravity_absence(&self, hub_version: Option<&str>) -> Option<AntigravityAbsence> {
        let hub_version = hub_version.filter(|v| !v.is_empty())?;
        if self.agents.contains_key(ANTIGRAVITY) {
            return None;
        }
        let daemon = self.daemon_version.as_deref()?;
        if version_key(daemon) < version_key(ANTIGRAVITY_DAEMON_VERSION) {
            return None;
        }
        Some(if version_key(hub_version) >= version_key(ANTIGRAVITY_HUB_VERSION) {
            AntigravityAbsence::Agy
        } else {
            AntigravityAbsence::Hub
        })
    }

    fn agent_states(&self, hub_version: Option<&str>) -> Vec<AgentStateLine> {
        if !self.connected {
            return vec![];
        }
        let mut lines: Vec<AgentStateLine> = std::iter::once(CLAUDE)
            .chain(OTHER_AGENTS)
            .filter_map(|agent| {
                let info = self.agents.get(agent)?;
                let name = agent_name(agent);
                let label = info
                    .version
                    .as_deref()
                    .map_or_else(|| name.to_owned(), |v| format!("{name} {v}"));
                Some(AgentStateLine {
                    agent: label,
                    state: agent_status_label(&info.status).into(),
                    login: (info.status == "loginRequired")
                        .then(|| agent_login_command(agent))
                        .flatten(),
                })
            })
            .collect();
        if let Some(why) = self.antigravity_absence(hub_version) {
            let reason = match why {
                AntigravityAbsence::Agy => i18n::text("app-agy-missing").into(),
                AntigravityAbsence::Hub => {
                    i18n::text_with("app-agy-hub-outdated", [("version", ANTIGRAVITY_HUB_VERSION.into())])
                }
            };
            lines.push(AgentStateLine {
                agent: agent_name(ANTIGRAVITY).to_owned(),
                state: reason,
                login: None,
            });
        }
        lines
    }

    fn offers(&self, agent: &str) -> bool {
        agent == CLAUDE || (crate::trial::offers_agent(agent) && self.agents.get(agent).is_some_and(|a| a.can_launch))
    }

    fn usable(&self, agent: &str) -> bool {
        self.offers(agent) && (agent == CLAUDE || self.agents.get(agent).is_some_and(|a| a.status == "available"))
    }
}

/// The machines as the messages so far leave them, with what gasho-hub tells besides them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Machines {
    pub list: MachineList,
    /// Whether a `snapshot` has come: until then, no machines says nothing yet.
    pub received: bool,
    pub notifications: Vec<GashoNotification>,
    /// By machine id.
    pub memory: HashMap<String, MachineMemory>,
    /// By machine id: the default Claude Code account's.
    pub usage: HashMap<String, MachineUsage>,
    /// By machine id, agent and account (`None`: the agent's default), as `machine.usage` with them tells.
    pub account_usage: HashMap<(String, String, Option<String>), MachineUsage>,
    pub server: Option<ServerInfo>,
    pub latest: Option<LatestVersions>,
    /// The most recent hook events, oldest first, as in gasho-web.
    pub events: Vec<MachineHookEvent>,
    /// What gasho-hub was asked to do (the events named "Gasho:…"), oldest first, at most [`MAX_OPERATIONS`]. Only
    /// the latest few from a gasho-hub that tells [`Self::sent`].
    pub operations: Vec<MachineHookEvent>,
    /// The times of the instructions sent from Gasho (`Gasho:session.input`), oldest first, at most
    /// [`MAX_OPERATIONS`]: as gasho-hub told them (`sentAt`) and since. Absent from an older gasho-hub, whose
    /// `operations` hold them.
    pub sent: Option<Vec<f64>>,
    /// The machine and the id of each session whose last turn ended in an error ([`Self::stopped_by_error`]), as its
    /// hooks tell it: kept as they come, since [`Self::events`] holds only the latest of all the sessions together.
    failures: HashMap<(String, String), TurnFailure>,
    seen_failures: HashMap<(String, String), f64>,
    /// The ids of the notifications of a request not read yet whose session was seen waiting for an answer since they
    /// came ([`Self::request_settled`]): kept as the messages come, since several are taken before anyone looks.
    seen_waiting: HashSet<String>,
    /// The working servers to send `machine.get` for: a `machine.sessions` could not be applied to them. Taken by
    /// [`Machines::take_stale`].
    stale: Vec<String>,
    /// The working servers asked for again, until `machine` or a snapshot brings them: asked once.
    asked_again: HashSet<String>,
    /// What the working servers are asked of the worktrees kept, by what [`Self::apply`] takes in.
    pub checks: worktree::Checks,
    /// The tokens per day by machine id, once `token.days` has come.
    pub token_days: Option<HashMap<String, Vec<TokenDay>>>,
    /// Whether a working server has told its days.
    pub token_days_reported: bool,
    /// The plugins installed on gasho-hub.
    pub plugins: Vec<PluginInfo>,
    /// The catalog of plugins, as gasho-hub last read it.
    pub catalog: Option<PluginCatalog>,
    /// The Senjus, as gasho-hub last told them (the trial feature senju): absent while it is disabled, and from an
    /// older gasho-hub.
    pub senju: Option<Vec<SenjuInfo>>,
}

/// The working servers, with a version that is new each time they may have changed (each time they are reached to be
/// changed), so that what is worked out of them can be kept until then.
#[derive(Debug)]
pub struct MachineList {
    machines: Vec<MachineInfo>,
    /// The worktrees the sidebar keeps once their sessions are gone, listed with the others.
    kept: worktree::Kept,
    version: u64,
    worktrees: OnceLock<Arc<Vec<WorktreeEntry>>>,
}

/// One for all the lists: a list put in the place of another never takes its version.
static NEXT_VERSION: AtomicU64 = AtomicU64::new(1);

impl MachineList {
    /// The same while the list stays as it is: two lists with the same version hold the same.
    pub fn version(&self) -> u64 {
        self.version
    }

    /// [`worktree::worktrees_with`] of the list and of what is kept, worked out once for each version.
    pub fn worktrees(&self) -> &[WorktreeEntry] {
        self.shared_worktrees()
    }

    /// The same list for views that outlive this borrow.
    pub fn shared_worktrees(&self) -> &Arc<Vec<WorktreeEntry>> {
        self.worktrees
            .get_or_init(|| Arc::new(worktree::worktrees_with(&self.machines, &self.kept)))
    }

    /// What the sidebar keeps of the worktrees.
    pub fn kept(&self) -> &worktree::Kept {
        &self.kept
    }

    /// Lists the worktrees `kept` with the others: a new version when that changes them.
    pub fn keep(&mut self, kept: worktree::Kept) {
        if kept != self.kept {
            self.kept = kept;
            self.version = NEXT_VERSION.fetch_add(1, Ordering::Relaxed);
            self.worktrees = OnceLock::new();
        }
    }
}

impl<'de> Deserialize<'de> for MachineList {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Vec::deserialize(deserializer).map(Self::from)
    }
}

impl From<Vec<MachineInfo>> for MachineList {
    fn from(machines: Vec<MachineInfo>) -> Self {
        Self {
            machines,
            kept: worktree::Kept::default(),
            version: NEXT_VERSION.fetch_add(1, Ordering::Relaxed),
            worktrees: OnceLock::new(),
        }
    }
}

impl Default for MachineList {
    fn default() -> Self {
        Vec::new().into()
    }
}

impl Clone for MachineList {
    fn clone(&self) -> Self {
        Self {
            machines: self.machines.clone(),
            kept: self.kept.clone(),
            version: self.version,
            worktrees: self.worktrees.clone(),
        }
    }
}

impl PartialEq for MachineList {
    fn eq(&self, other: &Self) -> bool {
        self.machines == other.machines
    }
}

impl PartialEq<Vec<MachineInfo>> for MachineList {
    fn eq(&self, other: &Vec<MachineInfo>) -> bool {
        self.machines == *other
    }
}

impl Deref for MachineList {
    type Target = Vec<MachineInfo>;

    fn deref(&self) -> &Vec<MachineInfo> {
        &self.machines
    }
}

impl DerefMut for MachineList {
    fn deref_mut(&mut self) -> &mut Vec<MachineInfo> {
        self.version = NEXT_VERSION.fetch_add(1, Ordering::Relaxed);
        self.worktrees = OnceLock::new();
        &mut self.machines
    }
}

impl<'a> IntoIterator for &'a MachineList {
    type Item = &'a MachineInfo;
    type IntoIter = std::slice::Iter<'a, MachineInfo>;

    fn into_iter(self) -> Self::IntoIter {
        self.machines.iter()
    }
}

/// What a hook event says of its session's last turn: that it ended in an error, or that it did not or another began.
fn failed_turn(event: &str) -> Option<bool> {
    match event {
        "StopFailure" => Some(true),
        "UserPromptSubmit" | "Stop" => Some(false),
        _ => None,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TurnFailure {
    pub at: f64,
    pub reason: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SidebarFailure {
    pub machine_id: String,
    pub session_id: String,
    pub name: String,
    pub at: f64,
    pub reason: Option<String>,
}

fn finite_at(at: f64) -> f64 {
    if at.is_finite() { at } else { 0.0 }
}

fn normalize_reason(text: Option<&str>) -> Option<String> {
    text.map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned)
}

pub fn living_parent_id<'a>(machine: &'a MachineInfo, session: &SessionInfo) -> Option<&'a str> {
    let parent = session
        .launched_by
        .as_ref()
        .filter(|p| p.session_id != session.session_id)?;
    machine
        .sessions
        .iter()
        .find(|s| {
            s.session_id != session.session_id
                && (s.session_id == parent.session_id || s.previous_session_ids.contains(&parent.session_id))
        })
        .map(|s| s.session_id.as_str())
}

pub fn has_living_parent(machine: &MachineInfo, session: &SessionInfo) -> bool {
    living_parent_id(machine, session).is_some()
}

/// [`Machines::failures`] of what a snapshot brings: by the latest that tells of a turn, of the events and, where the
/// event is not among the latest any more, of the notifications gasho-hub made of them.
fn failures(
    notifications: &[GashoNotification],
    events: &[MachineHookEvent],
) -> HashMap<(String, String), TurnFailure> {
    let notified = notifications.iter().filter_map(|n| {
        let failed = match n.kind.as_str() {
            "error" => true,
            "done" | "permission" => false,
            _ => return None,
        };
        Some((finite_at(n.at), 0, &n.machine, &n.session_id, failed, n.body.as_deref()))
    });
    let hooks = events.iter().filter_map(|e| {
        Some((
            finite_at(e.at),
            1,
            &e.machine,
            &e.session_id,
            failed_turn(&e.event)?,
            e.summary.as_deref(),
        ))
    });
    let mut told: Vec<_> = notified.chain(hooks).collect();
    told.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut failures: HashMap<_, TurnFailure> = HashMap::new();
    for (at, _, machine, session_id, failed, text) in told {
        let session = (machine.clone(), session_id.clone());
        if failed {
            let mut failure = TurnFailure {
                at,
                reason: normalize_reason(text),
            };
            if failure.reason.is_none()
                && let Some(prev) = failures.get_mut(&session)
                && prev.at.total_cmp(&at).is_eq()
            {
                failure.reason = prev.reason.take();
            }
            failures.insert(session, failure);
        } else {
            failures.remove(&session);
        }
    }
    failures
}

/// The most operations kept, as gasho-web keeps them.
pub const MAX_OPERATIONS: usize = 2000;
/// The most hook events kept, as gasho-web keeps them.
pub const MAX_EVENTS: usize = 300;
/// The most notifications kept, as gasho-web keeps them: gasho-hub sends the latest 100 with the snapshot.
pub const MAX_NOTIFICATIONS: usize = 200;

/// The event gasho-hub records for an instruction sent from Gasho.
pub const SENT_EVENT: &str = "Gasho:session.input";

fn is_operation(event: &MachineHookEvent) -> bool {
    event.event.starts_with("Gasho:")
}

impl Machines {
    /// What gasho-hub knows of the usage of an account of the agent on the machine (`None`: its default).
    pub fn usage_of(&self, machine: &str, agent: &str, account: Option<&str>) -> Option<&MachineUsage> {
        let key = |account: Option<&str>| (machine.to_owned(), agent.to_owned(), account.map(str::to_owned));
        if let Some(known) = self.account_usage.get(&key(account)) {
            return Some(known);
        }
        // The default account's, also as told without naming it.
        let default = self
            .list
            .iter()
            .find(|m| m.id == machine)
            .and_then(|m| m.agent_accounts(agent))
            .and_then(|a| a.accounts.iter().find(|a| a.is_default))
            .map(|a| a.id.as_str());
        if account.is_some() && account != default {
            return None;
        }
        let account = account.or(default);
        self.account_usage
            .get(&key(None))
            .or_else(|| (agent == CLAUDE).then(|| self.usage.get(machine)).flatten())
            .filter(|known| {
                known
                    .usage
                    .as_ref()
                    .and_then(|u| u.account.as_deref())
                    .is_none_or(|read| account.is_none_or(|id| id == read))
            })
    }

    /// The connection to gasho-hub is lost, or begins anew: the list stays until the next snapshot, and what was asked
    /// has no answer to use.
    pub fn connection_lost(&mut self) {
        self.checks = worktree::Checks::default();
    }

    /// Takes `message` in, when it tells of the machines or what gasho-hub tells besides them: the others are given
    /// back, to be read by what they are for.
    pub fn apply(&mut self, message: HubToClient) -> Option<HubToClient> {
        if let HubToClient::CommandResult {
            machine,
            request_id,
            result,
        } = &message
            && self.checks.answered(machine, request_id, result)
        {
            return None;
        }
        let version = self.list.version();
        match message {
            HubToClient::Snapshot {
                machines,
                notifications,
                events,
                operations,
                memory,
                usage,
                server,
                latest,
                sent_at,
                plugins,
                catalog,
                senju,
                ..
            } => {
                self.senju = senju;
                self.list.clear();
                for machine in machines {
                    self.upsert(machine);
                }
                self.received = true;
                self.notifications = notifications;
                self.memory = memory;
                self.usage = usage;
                self.account_usage.clear();
                self.server = server.map(|s| *s);
                self.latest = latest.map(|l| *l);
                self.plugins = plugins;
                self.catalog = catalog.map(|c| *c);
                // An older gasho-hub tells its operations among the events.
                self.operations = if operations.is_empty() {
                    events.iter().filter(|e| is_operation(e)).cloned().collect()
                } else {
                    operations
                };
                self.trim_operations();
                self.failures = failures(&self.notifications, &events);
                self.seen_failures
                    .retain(|k, seen_at| self.failures.get(k).is_some_and(|f| seen_at.total_cmp(&f.at).is_ge()));
                let mut events = events;
                events.drain(..events.len().saturating_sub(MAX_EVENTS));
                self.events = events;
                self.sent = sent_at;
                self.trim_sent();
                self.asked_again.clear();
                self.checks = worktree::Checks::begin();
            }
            HubToClient::Senju { devices } => self.senju = Some(devices),
            HubToClient::Machine { machine } => {
                self.asked_again.remove(&machine.id);
                self.upsert(*machine);
                // By name, as the snapshot lists them: one registered or renamed takes its place at once.
                self.list.sort_by(|a, b| crate::worktree::by_name(&a.name, &b.name));
            }
            HubToClient::MachineSessions {
                machine,
                seq,
                ids,
                sessions,
            } => self.apply_sessions(&machine, seq, &ids, sessions),
            HubToClient::MachineRemoved { id } => {
                self.list.retain(|m| m.id != id);
                self.failures.retain(|(machine, _), _| machine != &id);
                self.seen_failures.retain(|(machine, _), _| machine != &id);
                self.memory.remove(&id);
                self.usage.remove(&id);
                self.account_usage.retain(|(machine, ..), _| *machine != id);
                if let Some(days) = &mut self.token_days {
                    days.remove(&id);
                }
            }
            HubToClient::WorktreeRemoved { machine } => self.checks.removed(&machine),
            HubToClient::MachineMemory { machine, memory } => match memory {
                Some(memory) => _ = self.memory.insert(machine, memory),
                None => _ = self.memory.remove(&machine),
            },
            HubToClient::MachineUsage {
                machine,
                usage,
                agent: None,
                account: None,
            } => match usage {
                Some(usage) => _ = self.usage.insert(machine, usage),
                None => _ = self.usage.remove(&machine),
            },
            HubToClient::MachineUsage {
                machine,
                usage,
                agent,
                account,
            } => {
                let key = (machine, agent_of(agent.as_deref()).to_owned(), account);
                match usage {
                    Some(usage) => _ = self.account_usage.insert(key, usage),
                    None => _ = self.account_usage.remove(&key),
                }
            }
            HubToClient::Notification { notification } => {
                if notification.kind == "error"
                    && let Some(failure) = self
                        .failures
                        .get_mut(&(notification.machine.clone(), notification.session_id.clone()))
                    && failure.reason.is_none()
                    && failure.at.total_cmp(&finite_at(notification.at)).is_eq()
                {
                    failure.reason = normalize_reason(notification.body.as_deref());
                }
                match self.notifications.iter_mut().find(|n| n.id == notification.id) {
                    Some(known) => *known = notification,
                    None => {
                        self.notifications.insert(0, notification);
                        self.trim_notifications();
                    }
                }
            }
            HubToClient::NotificationRead { ids } => {
                for n in &mut self.notifications {
                    if ids.contains(&n.id) {
                        n.read = true;
                    }
                }
            }
            HubToClient::Server { server } => self.server = Some(server),
            HubToClient::Latest { latest } => self.latest = Some(latest),
            HubToClient::Plugins { plugins } => self.plugins = plugins,
            HubToClient::PluginCatalog { catalog } => self.catalog = Some(catalog),
            HubToClient::Event { event } => {
                if is_operation(&event) {
                    if event.event == SENT_EVENT
                        && let Some(sent) = &mut self.sent
                    {
                        sent.push(event.at);
                        self.trim_sent();
                    }
                    self.operations.push(event.clone());
                    self.trim_operations();
                }
                if let Some(failed) = failed_turn(&event.event) {
                    let key = (event.machine.clone(), event.session_id.clone());
                    self.seen_failures.remove(&key);
                    if failed {
                        let at = finite_at(event.at);
                        let reason = normalize_reason(event.summary.as_deref()).or_else(|| {
                            self.notifications
                                .iter()
                                .find(|n| {
                                    n.kind == "error"
                                        && n.machine == event.machine
                                        && n.session_id == event.session_id
                                        && finite_at(n.at).total_cmp(&at).is_eq()
                                })
                                .and_then(|n| normalize_reason(n.body.as_deref()))
                        });
                        self.failures.insert(key, TurnFailure { at, reason });
                    } else {
                        self.failures.remove(&key);
                    }
                }
                self.events.push(event);
                let over = self.events.len().saturating_sub(MAX_EVENTS);
                self.events.drain(..over);
            }
            HubToClient::TokenDays { days, reported } => {
                self.token_days = Some(days);
                self.token_days_reported = reported;
            }
            // Only once the whole year has come: the changed days alone would read as all there is.
            HubToClient::TokenDaysUpdate { machine, days } => {
                if let Some(known) = &mut self.token_days {
                    let mine = known.entry(machine).or_default();
                    for day in days {
                        match mine.iter_mut().find(|d| d.0 == day.0) {
                            Some(d) => d.1 = day.1,
                            None => mine.push(day),
                        }
                    }
                    mine.sort_by(|a, b| a.0.cmp(&b.0));
                    self.token_days_reported = true;
                }
            }
            HubToClient::Pong
            | HubToClient::TerminalOpened { .. }
            | HubToClient::TerminalOutput { .. }
            | HubToClient::TerminalExit { .. }
            | HubToClient::GitGraph { .. }
            | HubToClient::Dir { .. }
            | HubToClient::File { .. }
            | HubToClient::TranscriptPage { .. }
            | HubToClient::TranscriptTurn { .. }
            | HubToClient::TranscriptAppend { .. }
            | HubToClient::CommandResult { .. }
            | HubToClient::ServerResult { .. }
            | HubToClient::PluginResult { .. }
            | HubToClient::PluginResponse { .. }
            | HubToClient::PluginViewTree { .. }
            | HubToClient::PluginViewResult { .. }
            | HubToClient::PluginViewInvalidate { .. }
            | HubToClient::PluginViewScreen { .. }
            | HubToClient::PluginViewRefresh { .. }
            | HubToClient::AutomationRun { .. }
            | HubToClient::SetupTool { .. }
            | HubToClient::Unrecognized => return Some(message),
            #[cfg(feature = "canary")]
            HubToClient::BrowserOpened(_)
            | HubToClient::BrowserState(_)
            | HubToClient::BrowserFrame(_)
            | HubToClient::BrowserFocus(_)
            | HubToClient::BrowserCursor(_)
            | HubToClient::BrowserSelect(_)
            | HubToClient::BrowserClosed(_)
            | HubToClient::BrowserRefused(_)
            | HubToClient::BrowserSelection(_)
            | HubToClient::BrowserElement(_)
            | HubToClient::BrowserConsole(_)
            | HubToClient::BrowserPorts(_)
            | HubToClient::BrowserDataCleared(_)
            | HubToClient::MachineMonitor { .. } => return Some(message),
        }
        if self.list.version() != version {
            self.checks.follow(&self.list, self.list.kept(), &self.asked_again);
        }
        self.see_waiting();
        None
    }

    /// Brings [`Self::seen_waiting`] up to what the last message left.
    fn see_waiting(&mut self) {
        let waiting = |n: &&GashoNotification| {
            !n.read
                && n.kind == "permission"
                && (self.seen_waiting.contains(&n.id)
                    || (self.session_told_of(n)).is_some_and(|(_, session)| crate::session_ui_state::asking(session)))
        };
        self.seen_waiting = (self.notifications.iter().filter(waiting))
            .map(|n| n.id.clone())
            .collect();
    }

    /// Whether an error stopped the session, on `machine`: it is at rest, and its last turn ended in one. gasho-daemon
    /// tells only that it is idle.
    pub fn stopped_by_error(&self, machine: &MachineInfo, session: &SessionInfo) -> bool {
        machine.connected
            && session.hibernation.as_deref() != Some("resuming")
            && worktree::shown_status(session) == SessionStatus::Idle
            && self.last_turn_failed(&machine.id, &session.session_id)
    }

    /// Whether the last turn of the session `session_id` of `machine` ended in an error, whatever it does now.
    pub fn last_turn_failed(&self, machine: &str, session_id: &str) -> bool {
        // Mostly none did.
        self.failure_of(machine, session_id).is_some()
    }

    /// The sessions [`Self::last_turn_failed`] is true of: what is worked out of it is kept while they are the same.
    pub fn failures(&self) -> &HashMap<(String, String), TurnFailure> {
        &self.failures
    }

    pub fn failure_of(&self, machine: &str, session_id: &str) -> Option<&TurnFailure> {
        if self.failures.is_empty() {
            return None;
        }
        self.failures.get(&(machine.to_owned(), session_id.to_owned()))
    }

    pub fn seen_failures(&self) -> &HashMap<(String, String), f64> {
        &self.seen_failures
    }

    pub fn mark_failure_seen(&mut self, machine: &str, session_id: &str) -> bool {
        let key = (machine.to_owned(), session_id.to_owned());
        let Some(failure) = self.failures.get(&key) else {
            return false;
        };
        self.seen_failures
            .insert(key, failure.at)
            .is_none_or(|old| !old.total_cmp(&failure.at).is_eq())
    }

    pub fn is_failure_seen(&self, machine: &str, session_id: &str, at: f64) -> bool {
        self.seen_failures
            .get(&(machine.to_owned(), session_id.to_owned()))
            .is_some_and(|seen| seen.total_cmp(&at).is_ge())
    }

    pub fn sidebar_failure(&self, machine: &MachineInfo, session: &SessionInfo) -> Option<&TurnFailure> {
        if !self.stopped_by_error(machine, session) || has_living_parent(machine, session) {
            return None;
        }
        self.failure_of(&machine.id, &session.session_id)
            .filter(|f| !self.is_failure_seen(&machine.id, &session.session_id, f.at))
    }

    fn sidebar_sessions<'a>(
        &'a self,
        entry: &'a WorktreeEntry,
    ) -> impl Iterator<Item = (&'a SessionInfo, &'a TurnFailure)> {
        entry.sessions.iter().filter_map(move |s| {
            if !entry.connected || !self.last_turn_failed(&entry.machine_id, &s.session_id) {
                return None;
            }
            let (machine, session) = self.session(&entry.machine_id, &s.session_id)?;
            Some((session, self.sidebar_failure(machine, session)?))
        })
    }

    pub fn sidebar_failures_in(&self, entry: &WorktreeEntry) -> Vec<SidebarFailure> {
        let mut failures: Vec<_> = self
            .sidebar_sessions(entry)
            .map(|(session, failure)| SidebarFailure {
                machine_id: entry.machine_id.clone(),
                session_id: session.session_id.clone(),
                name: display_name(session),
                at: failure.at,
                reason: failure.reason.clone(),
            })
            .collect();
        failures.sort_by(|a, b| b.at.total_cmp(&a.at).then_with(|| a.session_id.cmp(&b.session_id)));
        failures
    }

    pub fn has_sidebar_failure_in(&self, entry: &WorktreeEntry) -> bool {
        self.sidebar_sessions(entry).next().is_some()
    }

    /// The working servers a `machine.get` is to ask for, once each until its answer comes.
    pub fn take_stale(&mut self) -> Vec<String> {
        std::mem::take(&mut self.stale)
    }

    /// Takes what `machine.sessions` says changed, when it is the next one of the machine's list: the sessions that
    /// did not change stay as they were. Otherwise the whole machine is asked for again.
    fn apply_sessions(&mut self, machine: &str, seq: u64, ids: &[String], sessions: Vec<SessionInfo>) {
        let known = self.list.iter().position(|m| m.id == machine);
        let previous = known.and_then(|i| self.list[i].sessions_seq);
        if previous.is_some_and(|s| seq <= s) {
            return;
        }
        let rebuilt = known.and_then(|i| {
            if previous? + 1 != seq {
                return None;
            }
            let m = &mut self.list[i];
            update_sessions(&mut m.sessions, ids, sessions)?;
            m.sessions_seq = Some(seq);
            Some(())
        });
        if rebuilt.is_none() && self.asked_again.insert(machine.to_owned()) {
            self.stale.push(machine.to_owned());
            self.checks.missed(machine);
        }
    }

    fn trim_sent(&mut self) {
        if let Some(sent) = &mut self.sent {
            let over = sent.len().saturating_sub(MAX_OPERATIONS);
            sent.drain(..over);
        }
    }

    fn trim_operations(&mut self) {
        let over = self.operations.len().saturating_sub(MAX_OPERATIONS);
        self.operations.drain(..over);
    }

    /// Forgets the oldest notification beyond [`MAX_NOTIFICATIONS`].
    fn trim_notifications(&mut self) {
        if self.notifications.len() > MAX_NOTIFICATIONS
            && let Some((oldest, _)) = self
                .notifications
                .iter()
                .enumerate()
                .min_by(|(_, a), (_, b)| a.at.total_cmp(&b.at))
        {
            self.notifications.remove(oldest);
        }
    }

    /// Whether the sessions say which agent runs them: once an agent besides Claude Code (Codex, Antigravity) can be
    /// used somewhere.
    pub fn shows_agents(&self) -> bool {
        self.list
            .iter()
            .any(|m| OTHER_AGENTS.iter().any(|agent| m.usable(agent)))
    }

    /// The notifications to show: those of a session with a profile (a chat) are left out. One of a session this app
    /// does not know (it ended) is kept.
    pub fn listed_notifications(&self) -> impl Iterator<Item = &GashoNotification> {
        self.notifications.iter().filter(|n| self.notification_is_listed(n))
    }

    /// Whether `notification` is shown: not of a session with a profile.
    pub fn notification_is_listed(&self, notification: &GashoNotification) -> bool {
        self.session(&notification.machine, &notification.session_id)
            .is_none_or(|(m, s)| m.lists(s))
    }

    /// Whether `notification` is of a kind the home shows (`ServerInfo::home_notification_kinds`; none: all).
    pub fn home_kind(&self, notification: &GashoNotification) -> bool {
        let kinds = self.server.as_ref().and_then(|s| s.home_notification_kinds.as_deref());
        kinds.is_none_or(|kinds| kinds.contains(&notification.kind))
    }

    /// Whether `notification` is for the orchestrator of its session alone: that a subtask the tabs leave out
    /// ([`crate::trial::in_tabs`]) ended its turn or waits for input. What it asks, and an error that stopped it, are
    /// for people too.
    pub fn for_orchestrator_alone(&self, notification: &GashoNotification) -> bool {
        matches!(notification.kind.as_str(), "done" | "idle")
            && (self.session_told_of(notification))
                .is_some_and(|(machine, session)| !crate::trial::in_tabs(machine, session))
    }

    /// Whether `notification` is of what a session launched by another asked its person, and that session waits for no
    /// answer any more, wherever it was given.
    ///
    /// That it does not wait now is not enough: gasho-daemon tells the notification before it tells that the session
    /// waits. So it has been seen waiting since the notification came, or was active after it, by the clock of its
    /// gasho-daemon, which both times are of.
    pub fn request_settled(&self, notification: &GashoNotification) -> bool {
        notification.kind == "permission"
            && self.session_told_of(notification).is_some_and(|(_, session)| {
                session.launched_by.is_some()
                    && matches!(session.status, SessionStatus::Busy | SessionStatus::Idle)
                    && session.permission_requests.is_empty()
                    && (self.seen_waiting.contains(&notification.id)
                        || session.last_activity_at.is_some_and(|at| at > notification.at))
            })
    }

    /// The session `notification` tells of, with its working server. One told before /clear has the id the session had
    /// then.
    pub(crate) fn session_told_of(&self, notification: &GashoNotification) -> Option<(&MachineInfo, &SessionInfo)> {
        let machine = self.list.iter().find(|m| m.id == notification.machine)?;
        let id = &notification.session_id;
        let session = (machine.sessions.iter().find(|s| s.session_id == *id))
            .or_else(|| machine.sessions.iter().find(|s| s.previous_session_ids.contains(id)))?;
        Some((machine, session))
    }

    /// The notifications the home lists (gasho-web's `notificationShown`): those of a kind it shows, but of a session
    /// known to have been started elsewhere than Gasho (not [`SessionInfo::managed`]). One of a session it does not
    /// know (it ended, or its working server is gone) is kept, and so is one of a chat Gasho started. Those for an
    /// orchestrator alone ([`Self::for_orchestrator_alone`]) are left out.
    pub fn home_notifications(&self) -> impl Iterator<Item = &GashoNotification> {
        self.notifications.iter().filter(|n| {
            self.home_kind(n)
                && self.session(&n.machine, &n.session_id).is_none_or(|(_, s)| s.managed)
                && !self.for_orchestrator_alone(n)
        })
    }

    /// The notifications the home lists not read yet.
    pub fn unread(&self) -> usize {
        self.home_notifications().filter(|n| !n.read).count()
    }

    /// How many sessions with a profile (chats) of the connected working servers wait for an answer: what no list or
    /// notification tells.
    pub fn waiting_profile_sessions(&self) -> usize {
        self.list
            .iter()
            .filter(|m| m.connected)
            .flat_map(|m| m.sessions.iter().map(move |s| (m, s)))
            .filter(|(m, s)| !m.lists(s) && (s.status == SessionStatus::Waiting || !s.permission_requests.is_empty()))
            .count()
    }

    pub fn session(&self, machine: &str, session_id: &str) -> Option<(&MachineInfo, &SessionInfo)> {
        let machine = self.list.iter().find(|m| m.id == machine)?;
        let session = machine.sessions.iter().find(|s| s.session_id == session_id)?;
        Some((machine, session))
    }

    /// Replaces the machine with the same id where it is, or adds it at the end.
    fn upsert(&mut self, machine: MachineInfo) {
        match self.list.iter_mut().find(|m| m.id == machine.id) {
            Some(known) => *known = machine,
            None => self.list.push(machine),
        }
    }
}

/// Applies a delta only once every requested session is known. The first change for an id wins.
fn update_sessions(current: &mut Vec<SessionInfo>, ids: &[String], changes: Vec<SessionInfo>) -> Option<()> {
    let destinations = if ids.iter().eq(current.iter().map(|s| &s.session_id)) {
        if changes.len() <= 1 {
            if let Some(change) = changes.into_iter().next()
                && let Some(slot) = current.iter_mut().find(|s| s.session_id == change.session_id)
            {
                *slot = change;
            }
            return Some(());
        }
        let mut changed = HashMap::with_capacity(changes.len());
        for (i, change) in changes.iter().enumerate() {
            changed.entry(change.session_id.as_str()).or_insert(i);
        }
        let mut destinations = vec![None; changes.len()];
        for (i, id) in ids.iter().enumerate() {
            if let Some(index) = changed.remove(id.as_str()) {
                destinations[index] = Some(i);
                if changed.is_empty() {
                    break;
                }
            }
        }
        destinations
    } else {
        reorder_sessions(current, ids, &changes)?
    };
    for (change, index) in changes.into_iter().zip(destinations) {
        if let Some(i) = index {
            current[i] = change;
        }
    }
    Some(())
}

fn reorder_sessions(
    current: &mut Vec<SessionInfo>,
    ids: &[String],
    changes: &[SessionInfo],
) -> Option<Vec<Option<usize>>> {
    let mut missing = HashMap::with_capacity(ids.len());
    for id in ids {
        let next = missing.len();
        missing.entry(id.as_str()).or_insert(next);
    }
    let len = missing.len();
    let mut destination = |s: &SessionInfo| missing.remove(s.session_id.as_str());
    let changed: Vec<_> = changes.iter().map(&mut destination).collect();
    let mut kept: Vec<_> = current.iter().map(destination).collect();
    if !missing.is_empty() {
        return None;
    }

    // Swapping indices along with their sessions avoids a second full list, even for a rotation.
    current.resize_with(len.max(current.len()), SessionInfo::default);
    kept.resize(current.len(), None);
    for i in 0..kept.len() {
        while let Some(j) = kept[i] {
            if i == j {
                break;
            }
            current.swap(i, j);
            kept.swap(i, j);
        }
    }
    current.truncate(len);
    if current.capacity() / 2 > len {
        current.shrink_to_fit();
    }
    Some(changed)
}

/// The name to list a session by, as gasho-web's `sessionLabel`: the `name` given to one Gasho started, else its
/// `title`, its `name`, the last folder of its `cwd`, or the head of its ID.
pub fn display_name(session: &SessionInfo) -> String {
    let given = |v: &Option<String>| v.as_deref().map(str::trim).filter(|v| !v.is_empty()).map(str::to_owned);
    given(&session.name)
        .filter(|_| session.managed)
        .or_else(|| given(&session.title))
        .or_else(|| given(&session.name))
        .or_else(|| {
            session
                .cwd
                .trim_end_matches(['/', '\\'])
                .rsplit(['/', '\\'])
                .next()
                .filter(|folder| !folder.trim().is_empty())
                .map(str::to_owned)
        })
        .or_else(|| Some(session.cwd.trim().to_owned()).filter(|cwd| !cwd.is_empty()))
        .unwrap_or_else(|| session.session_id.chars().take(8).collect())
}

/// The transcript of the session the screen has open, as the pages and appends so far leave it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Transcript {
    pub machine: String,
    pub session_id: String,
    /// Changed only by the `apply_` methods, which keep [`Self::shows`] in step with it.
    pub entries: Vec<TranscriptEntry>,
    /// The index of `entries[0]` among all entries: above 0, there are older ones to ask for.
    pub start: u64,
    pub total: u64,
    /// Whether a page has come, so that no entries says the transcript is empty.
    pub loaded: bool,
    /// The last page's error. The entries shown before it stay.
    pub error: Option<String>,
    /// All the turns of the conversation, oldest first: from the latest page read
    /// with them, and as `transcript.turn` tells them since.
    pub turns: Option<Vec<TranscriptTurn>>,
    /// The latest page was asked for with its turns: a conversation that comes without them has none.
    pub asked_turns: bool,
    /// Goes up each time [`Self::apply_page`] takes a page or [`Self::apply_append`] adds entries, so that what is drawn
    /// from the entries is made again only then.
    pub revision: u64,
    /// The `uuid`s of `entries`, kept with them by the `apply_` methods, so that an append is not checked against all
    /// of them again.
    seen: HashSet<String>,
}

impl Transcript {
    pub fn new(machine: &str, session_id: &str) -> Self {
        Self {
            machine: machine.into(),
            session_id: session_id.into(),
            ..Self::default()
        }
    }

    pub fn is_for(&self, machine: &str, session_id: &str) -> bool {
        self.machine == machine && self.session_id == session_id
    }

    /// Takes a page: the last entries (`prepend == false`), which replace those shown, or older ones, which go
    /// before them. `false` when the page is of another session.
    #[allow(clippy::too_many_arguments)]
    pub fn apply_page(
        &mut self,
        machine: &str,
        session_id: &str,
        entries: Vec<TranscriptEntry>,
        start: u64,
        total: u64,
        error: Option<&str>,
        prepend: bool,
    ) -> bool {
        if !self.is_for(machine, session_id) {
            return false;
        }
        if let Some(error) = error {
            self.error = Some(error.into());
            return true;
        }
        self.error = None;
        self.revision += 1;
        if prepend && self.loaded {
            let seen = &mut self.seen;
            let mut older: Vec<TranscriptEntry> = entries.into_iter().filter(|e| unseen(seen, e)).collect();
            older.append(&mut self.entries);
            self.entries = older;
            self.start = self.start.min(start);
            self.total = total;
        } else {
            let mut seen = HashSet::new();
            let last_ts = entries.last().and_then(|e| e.ts.clone());
            let mut last: Vec<TranscriptEntry> = entries.into_iter().filter(|e| unseen(&mut seen, e)).collect();
            let mut total = total;
            // Appended before the first page came: newer than it, unless it has them too.
            if !self.loaded {
                last.extend(self.entries.drain(..).filter(|e| unseen(&mut seen, e)));
                self.start = start;
            } else {
                // The older pages read stay above the latest one read again, when they reach it.
                let above = start.saturating_sub(self.start) as usize;
                let mut kept = Vec::new();
                if self.start < start && above <= self.entries.len() {
                    kept = self.entries.drain(..above).filter(|e| unseen(&mut seen, e)).collect();
                } else {
                    self.start = start;
                }
                // What came while it was read stays below it (gasho-web's `takePage`): recorded since its last entry
                // (with an empty page, a brand-new session's, all of it), and not in it.
                let tail: Vec<TranscriptEntry> = self
                    .entries
                    .drain(..)
                    .filter(|e| {
                        !e.uuid.is_empty()
                            && last_ts
                                .as_ref()
                                .is_none_or(|last| e.ts.as_ref().is_some_and(|ts| ts >= last))
                            && unseen(&mut seen, e)
                    })
                    .collect();
                total += tail.len() as u64;
                kept.append(&mut last);
                kept.extend(tail);
                last = kept;
            }
            self.entries = last;
            self.seen = seen;
            self.total = total.max(self.start + self.entries.len() as u64);
        }
        self.loaded = true;
        true
    }

    /// Takes a turn told on its own (`transcript.turn`). The turns come with the first page read with them: one told
    /// before belongs to it. `false` when it is of another session, or no page brought the turns.
    pub fn apply_turn(&mut self, machine: &str, session_id: &str, turn: TranscriptTurn) -> bool {
        if !self.is_for(machine, session_id) {
            return false;
        }
        let Some(turns) = &mut self.turns else {
            return false;
        };
        crate::turns::with_turn(turns, turn);
        true
    }

    /// Adds the entries not shown yet at the end. `false` when they are of another session.
    pub fn apply_append(&mut self, machine: &str, session_id: &str, entries: Vec<TranscriptEntry>) -> bool {
        if !self.is_for(machine, session_id) {
            return false;
        }
        let before = self.entries.len();
        let seen = &mut self.seen;
        self.entries.extend(entries.into_iter().filter(|e| unseen(seen, e)));
        let added = self.entries.len() - before;
        self.total += added as u64;
        self.revision += u64::from(added > 0);
        true
    }

    /// Whether an entry with this `uuid` is shown. One without a `uuid` ("") is never taken for one shown.
    pub fn shows(&self, uuid: &str) -> bool {
        self.seen.contains(uuid)
    }
}

/// Whether `entry` is not among those `seen`, which it joins. gasho-daemon gives some entries no `uuid` (""): each of
/// those is an entry of its own.
fn unseen(seen: &mut HashSet<String>, entry: &TranscriptEntry) -> bool {
    entry.uuid.is_empty() || seen.insert(entry.uuid.clone())
}

/// How long a conversation no longer shown is kept, in case it is shown again, as gasho-web keeps it.
pub const KEEP_HIDDEN: Duration = Duration::from_secs(60);

/// The transcripts of the conversations no longer shown, each kept for [`KEEP_HIDDEN`]: one shown again within it
/// comes back with the pages read before (the latest page is read again, as what was added meanwhile was not sent).
#[derive(Debug, Default)]
pub struct HiddenTranscripts {
    kept: Vec<(Transcript, Instant)>,
}

impl HiddenTranscripts {
    /// Keeps `transcript` from `now`, in place of one of the same session. One no page has come for holds nothing.
    pub fn hide(&mut self, transcript: Transcript, now: Instant) {
        self.kept
            .retain(|(t, _)| !t.is_for(&transcript.machine, &transcript.session_id));
        if transcript.loaded {
            self.kept.push((transcript, now));
        }
    }

    /// Takes the session's transcript back, when it is still kept.
    pub fn show(&mut self, machine: &str, session_id: &str, now: Instant) -> Option<Transcript> {
        self.expire(now);
        let at = self.kept.iter().position(|(t, _)| t.is_for(machine, session_id))?;
        Some(self.kept.remove(at).0)
    }

    /// Forgets those kept for [`KEEP_HIDDEN`]. `true` when any was.
    pub fn expire(&mut self, now: Instant) -> bool {
        let before = self.kept.len();
        self.kept
            .retain(|(_, at)| now.saturating_duration_since(*at) < KEEP_HIDDEN);
        self.kept.len() != before
    }

    pub fn len(&self) -> usize {
        self.kept.len()
    }

    pub fn is_empty(&self) -> bool {
        self.kept.is_empty()
    }
}

/// Which conversations gasho-hub was last told are shown (`transcript.watch`): the open one, and those of the sessions
/// the posts of a Reaction's conversation are at work in. Told again only when they change, and again on each connection.
#[derive(Debug, Default)]
pub struct Watching {
    /// `None` until told on this connection.
    told: Option<Vec<(String, String)>>,
}

impl Watching {
    /// A new connection: gasho-hub knows nothing of what was told before.
    pub fn forget(&mut self) {
        self.told = None;
    }

    /// The message that tells gasho-hub the conversations `shown` (machine and session id; none: no conversation is
    /// shown), unless it was told those already.
    pub fn tell(&mut self, shown: &[(&str, &str)]) -> Option<ClientToHub> {
        let shown: Vec<(String, String)> = (shown.iter())
            .map(|&(machine, session_id)| (machine.to_owned(), session_id.to_owned()))
            .collect();
        if self.told.as_ref() == Some(&shown) {
            return None;
        }
        let sessions = (shown.iter())
            .map(|(machine, session_id)| WatchedSession {
                machine: machine.clone(),
                session_id: session_id.clone(),
            })
            .collect();
        self.told = Some(shown);
        Some(ClientToHub::TranscriptWatch { sessions })
    }
}

/// The Senjus' messages (the trial feature senju): read with their fields and without them, and sent with no field
/// gasho-daemon does not know.
#[cfg(test)]
mod senju_tests {
    use serde_json::json;

    use super::*;

    fn read(value: serde_json::Value) -> HubToClient {
        serde_json::from_value(value).expect("a message this app reads")
    }

    fn session(fields: serde_json::Value) -> SessionInfo {
        let mut session = json!({"sessionId": "s1", "cwd": "/repo"});
        session
            .as_object_mut()
            .unwrap()
            .extend(fields.as_object().unwrap().clone());
        serde_json::from_value(session).expect("a session")
    }

    #[test]
    fn a_snapshot_and_senju_tell_of_the_senjus_and_an_older_snapshot_of_none() {
        let mut machines = Machines::default();
        machines.apply(read(json!({"type": "snapshot", "machines": []})));
        assert_eq!(machines.senju, None, "absent from an older gasho-hub");
        machines.apply(read(json!({
            "type": "snapshot", "machines": [],
            "senju": [{
                "id": "d1", "name": "DELL-PC", "connected": true, "lastSeen": 10, "version": "0.1.0",
                "platform": "windows", "screens": [{"id": "0", "width": 1920, "height": 1080, "primary": true}],
                "commands": ["screenshot", "click"], "policy": "view",
                "operator": {"machine": "m1", "sessionId": "s1", "name": "build"},
                "later": "a field of a newer gasho-hub"
            }]
        })));
        let senju = machines.senju.as_deref().expect("the Senjus");
        assert_eq!(senju.len(), 1);
        assert_eq!(senju[0].policy, SenjuPolicy::View);
        assert_eq!(senju[0].platform.as_deref(), Some("windows"));
        assert_eq!(senju[0].screens[0].width, 1920.);
        assert_eq!(senju[0].operator.as_ref().map(|o| o.session_id.as_str()), Some("s1"));

        machines.apply(read(json!({
            "type": "senju",
            "devices": [
                {"id": "d2", "name": "mac", "connected": false, "screens": [], "policy": "ask", "stopped": true},
                {"name": "no id: left out, the rest kept"}
            ]
        })));
        let senju = machines.senju.as_deref().expect("the Senjus");
        assert_eq!(senju.len(), 1);
        assert_eq!(senju[0].id, "d2");
        assert!(senju[0].stopped);
        assert_eq!(senju[0].operator, None);
    }

    #[test]
    fn a_session_reads_its_grants_and_one_without_them_has_none() {
        assert!(session(json!({})).screen_grants.is_empty());
        assert!(session(json!({"screenGrants": null})).screen_grants.is_empty());
        let s = session(json!({"screenGrants": [
            {"device": "d1", "deviceName": "DELL-PC", "level": "operate"},
            {"device": "d2", "deviceName": "mac", "level": "a level of a newer gasho-daemon"},
            {"device": "d3"}
        ]}));
        assert_eq!(
            s.screen_grants,
            [
                ScreenGrant {
                    device: "d1".into(),
                    device_name: "DELL-PC".into(),
                    level: ScreenLevel::Operate
                },
                ScreenGrant {
                    device: "d2".into(),
                    device_name: "mac".into(),
                    level: ScreenLevel::Unknown
                },
            ]
        );
    }

    #[test]
    fn a_question_reads_what_it_asks_of_a_screen_and_one_without_it_none() {
        let request = |fields: serde_json::Value| {
            let mut r = json!({"id": "p1", "toolName": "mcp__gasho__screenshot", "input": "{}"});
            r.as_object_mut().unwrap().extend(fields.as_object().unwrap().clone());
            session(json!({"permissionRequests": [r]}))
                .permission_requests
                .remove(0)
        };
        assert_eq!(request(json!({})).screen, None);
        assert_eq!(request(json!({"screen": {"device": "d1"}})).screen, None, "unreadable");
        let held = request(json!({
            "always": "このセッションに移す",
            "screen": {
                "device": "d1", "deviceName": "DELL-PC", "level": "operate",
                "holder": {"machine": "m1", "sessionId": "s2"}
            }
        }));
        let screen = held.screen.expect("what it asks");
        assert_eq!(screen.level, ScreenLevel::Operate);
        assert_eq!(
            screen.holder,
            Some(ScreenSession {
                machine: "m1".into(),
                session_id: "s2".into(),
                name: None
            })
        );
    }

    #[test]
    fn granting_revoking_and_a_policy_are_sent_with_their_fields_only() {
        let grant = ClientToHub::ScreenGrant {
            request_id: "r1".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
            device: "d1".into(),
            level: ScreenLevel::Operate,
        };
        assert_eq!(
            serde_json::to_value(&grant).unwrap(),
            json!({
                "type": "screen.grant", "requestId": "r1", "machine": "m1", "sessionId": "s1", "device": "d1",
                "level": "operate"
            })
        );
        let revoke = ClientToHub::ScreenRevoke {
            request_id: "r2".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
            device: "d1".into(),
        };
        assert_eq!(
            serde_json::to_value(&revoke).unwrap(),
            json!({"type": "screen.revoke", "requestId": "r2", "machine": "m1", "sessionId": "s1", "device": "d1"})
        );
        let policy = ClientToHub::SenjuPolicySet {
            request_id: "r3".into(),
            device: "d1".into(),
            policy: SenjuPolicy::Off,
        };
        assert_eq!(
            serde_json::to_value(&policy).unwrap(),
            json!({"type": "senju.policy.set", "requestId": "r3", "device": "d1", "policy": "off"})
        );
    }

    #[test]
    fn a_session_is_switched_to_another_account_with_session_switch_account() {
        let switch = ClientToHub::SessionSwitchAccount {
            request_id: "r1".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
            account: "work".into(),
        };
        assert_eq!(
            serde_json::to_value(&switch).unwrap(),
            json!({"type": "session.switchAccount", "requestId": "r1", "machine": "m1", "sessionId": "s1", "account": "work"})
        );
        let machine: MachineInfo =
            serde_json::from_value(json!({"id": "m1", "name": "box", "connected": true, "canSwitchAccount": true}))
                .unwrap();
        assert!(machine.can_switch_account);
        let older: MachineInfo = serde_json::from_value(json!({"id": "m1", "name": "box", "connected": true})).unwrap();
        assert!(!older.can_switch_account);
    }
}
