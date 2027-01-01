// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The sidebar's list: the sessions of all working servers by the worktree they are in, and the worktrees of the
//! repositories registered with each, as gasho-web's `lib/sessions.ts` and `lib/worktree-nesting.ts` make it.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::i18n;
use crate::state::{CommandResult, MachineInfo, SessionInfo, SessionStatus};

pub mod grouping;

/// A worktree's state in the sidebar: that of its most pressing session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorktreeStatus {
    /// A session waits for an answer.
    Waiting,
    Busy,
    Idle,
    /// Its working server is offline, or its sessions' state is not known.
    Unknown,
    /// No session runs in it.
    None,
}

/// A session of a worktree, as much of it as the list needs.
#[derive(Debug, Clone, PartialEq)]
pub struct WorktreeSession {
    pub session_id: String,
    pub status: SessionStatus,
    /// `last_activity_at`, or `started_at` when absent, or 0 (gasho-web's `lastUsed`).
    pub last_used: f64,
    /// It waits for an answer: its status says so, or it has permission requests.
    pub waiting: bool,
    /// The worktree's tabs have it ([`crate::trial::in_tabs`]).
    pub tab: bool,
}

/// A row of the sidebar: a worktree on a working server and the sessions in it.
#[derive(Debug, Clone, PartialEq)]
pub struct WorktreeEntry {
    /// Unique among all working servers ([`key`]).
    pub key: String,
    pub machine_id: String,
    pub machine_name: String,
    pub connected: bool,
    /// Its top folder: where a session is started in it.
    pub path: String,
    /// The branch, or the folder's name when no branch is checked out or the folder is not in a repository.
    pub label: String,
    /// The name given to it (`worktreeNames`), shown in place of `label`.
    pub name: Option<String>,
    /// The id of the heading it was put under by hand (`worktreeHeadings`).
    pub heading: Option<String>,
    /// The repository's name: its GitHub repository's, or its folder's.
    pub repo: Option<String>,
    pub branch: Option<String>,
    /// A git worktree, whose sessions may run in the folders inside `path` too.
    pub git: bool,
    /// The folder of its repository's main worktree, when it is in a repository: removing that one is refused.
    pub repo_folder: Option<String>,
    /// The folder the first of its sessions started by another session's Claude Code was started from.
    pub launched_from: Option<String>,
    /// In the order the working servers list them.
    pub sessions: Vec<WorktreeSession>,
}

impl WorktreeEntry {
    /// What it shows as: the name given to it, or its branch (or its folder's name).
    pub fn title(&self) -> &str {
        self.name.as_deref().unwrap_or(&self.label)
    }

    /// What a name given to it stands in for: its branch, or its folder (gasho-web's `worktreeOrigin`).
    pub fn origin(&self) -> String {
        match &self.branch {
            Some(branch) => i18n::text_with("sidebar-worktree-branch", [("branch", branch.as_str().into())]),
            None => i18n::text_with("sidebar-worktree-folder", [("folder", self.label.as_str().into())]),
        }
    }

    /// When its session used last was; 0 without sessions.
    pub fn last_used(&self) -> f64 {
        self.sessions.iter().map(|s| s.last_used).fold(0., f64::max)
    }

    /// How many of its sessions wait for an answer.
    pub fn waiting(&self) -> usize {
        self.sessions.iter().filter(|s| s.waiting).count()
    }

    /// Whether it tells that a session waits for an answer: not while its working server is offline.
    pub fn waits(&self) -> bool {
        self.connected && self.waiting() > 0
    }

    pub fn status(&self) -> WorktreeStatus {
        if !self.connected {
            return WorktreeStatus::Unknown;
        }
        if self.sessions.is_empty() {
            return WorktreeStatus::None;
        }
        [
            (SessionStatus::Waiting, WorktreeStatus::Waiting),
            (SessionStatus::Busy, WorktreeStatus::Busy),
            (SessionStatus::Idle, WorktreeStatus::Idle),
        ]
        .into_iter()
        .find(|(status, _)| {
            self.sessions
                .iter()
                .any(|s| s.status == *status || (*status == SessionStatus::Waiting && s.waiting))
        })
        .map_or(WorktreeStatus::Unknown, |(_, shown)| shown)
    }

    /// The session to open for it: `last` (the one it had open last) while it is in it, else the one of its tabs used
    /// last.
    pub fn session_to_open(&self, last: Option<&str>) -> Option<&str> {
        if let Some(last) = last.and_then(|l| self.sessions.iter().find(|s| s.session_id == l)) {
            return Some(&last.session_id);
        }
        let mut latest: Option<&WorktreeSession> = None;
        for s in self.sessions.iter().filter(|s| s.tab) {
            if latest.is_none_or(|l| s.last_used > l.last_used) {
                latest = Some(s);
            }
        }
        latest.map(|s| s.session_id.as_str())
    }
}

/// The worktree to open again when the app starts: the one `selected` names, while it is still listed and its working
/// server is connected. `None` sends the app to the home, as when nothing was selected.
pub fn to_restore<'a>(entries: &'a [WorktreeEntry], selected: Option<&str>) -> Option<&'a WorktreeEntry> {
    let selected = selected?;
    entries.iter().find(|e| e.key == selected && e.connected)
}

/// The keys of `shown` from `from` to `to`, both of them in, whichever comes first: the rows pressed with Shift select.
/// None when one of them does not show.
pub fn range(shown: &[String], from: &str, to: &str) -> Vec<String> {
    let at = |key: &str| shown.iter().position(|k| k == key);
    let (Some(a), Some(b)) = (at(from), at(to)) else {
        return Vec::new();
    };
    shown[a.min(b)..=a.max(b)].to_vec()
}

/// The longest name, in UTF-16 units as gasho-web counts it (`MAX_SESSION_NAME`).
pub const MAX_NAME: usize = 60;

/// Why `name` cannot be a worktree's name, or `None`, as gasho-web's `nameProblem`.
pub fn name_problem(name: &str) -> Option<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        Some(i18n::text("sidebar-name-empty").into())
    } else if trimmed.encode_utf16().count() > MAX_NAME {
        Some(i18n::text_with(
            "sidebar-name-too-long",
            [("count", i18n::plain(MAX_NAME))],
        ))
    } else if trimmed.chars().any(char::is_control) {
        Some(i18n::text("sidebar-name-control").into())
    } else {
        None
    }
}

/// What replacing a text makes of a worktree's name, when the worktrees selected together are renamed at once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Renamed {
    Unchanged,
    /// The name is taken away: the worktree shows its branch again.
    Cleared,
    Named(String),
    /// What the replacing made, which cannot be a name, and why.
    Refused {
        after: String,
        error: String,
    },
}

/// `search` replaced with `replacement` wherever it is in the name the worktree shows (`name`, or `label` without
/// one), as Finder renames files and gasho-web's `planName` does. Replacing nothing changes nothing.
pub fn rename_by_replacing(name: Option<&str>, label: &str, search: &str, replacement: &str) -> Renamed {
    let before = name.unwrap_or(label);
    if search.is_empty() {
        return Renamed::Unchanged;
    }
    let after = before.replace(search, replacement).trim().to_owned();
    if after == before || (after.is_empty() && name.is_none()) {
        Renamed::Unchanged
    } else if after.is_empty() {
        Renamed::Cleared
    } else if let Some(error) = name_problem(&after) {
        Renamed::Refused { after, error }
    } else {
        Renamed::Named(after)
    }
}

/// A worktree's key: its working server's id and its folder.
pub fn key(machine: &str, path: &str) -> String {
    format!("{machine}\u{1f}{path}")
}

/// The last folder of a path, Unix's or Windows'.
pub fn basename(path: &str) -> &str {
    let trimmed = path.trim_end_matches(['/', '\\']);
    trimmed
        .rsplit(['/', '\\'])
        .next()
        .filter(|n| !n.is_empty())
        .unwrap_or(trimmed)
}

/// A repository's name: its GitHub repository's, or its folder's (without ".git", for a bare one).
pub fn repo_name(folder: &str, github: Option<&crate::state::GitHubRepo>) -> String {
    match github {
        Some(github) => github.name.clone(),
        None => {
            let name = basename(folder);
            name.strip_suffix(".git").unwrap_or(name).to_owned()
        }
    }
}

/// The state shown for a session, in the sidebar and on the home page alike (gasho-web's `shownStatus`): one whose turn
/// has ended while work it started runs on in the background is shown as working, unless it is hibernated.
pub fn shown_status(s: &SessionInfo) -> SessionStatus {
    if s.status == SessionStatus::Idle && s.hibernation.as_deref() != Some("hibernated") && !s.background.is_empty() {
        SessionStatus::Busy
    } else {
        s.status
    }
}

/// Whether removing the session stops its work or drops the inputs waiting to be sent, and so asks first.
pub fn removal_asks(s: &SessionInfo) -> bool {
    shown_status(s) == SessionStatus::Busy || s.status == SessionStatus::Waiting || s.pending_inputs > 0
}

/// Why the worktree cannot be removed, for people; `None` when it can.
pub fn remove_problem(machine: &MachineInfo, entry: &WorktreeEntry) -> Option<String> {
    let Some(repo) = &entry.repo_folder else {
        return Some(i18n::text("sidebar-delete-outside").into());
    };
    if *repo == entry.path {
        return Some(i18n::text("sidebar-delete-main").into());
    }
    if !machine.connected {
        return Some(i18n::text_with(
            "common-is-offline",
            [("name", machine.name.as_str().into())],
        ));
    }
    if !machine.can_remove_worktree {
        return Some(i18n::text_with(
            "sidebar-delete-outdated",
            [("machine", machine.name.as_str().into())],
        ));
    }
    None
}

/// Whether the folder `dir` is `root` or inside it.
pub fn is_inside(dir: &str, root: &str) -> bool {
    dir == root || dir.starts_with(&format!("{}/", root.trim_end_matches('/')))
}

/// A worktree the sidebar keeps once its sessions are gone, until it is removed (gasho-web's `RememberedWorktree`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Remembered {
    pub machine: String,
    pub path: String,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repo: Option<String>,
    /// In a git repository: [`WorktreeEntry::git`].
    pub git: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repo_folder: Option<String>,
}

impl Remembered {
    /// What is kept of `entry`.
    pub fn of(entry: &WorktreeEntry) -> Self {
        Self {
            machine: entry.machine_id.clone(),
            path: entry.path.clone(),
            label: entry.label.clone(),
            repo: entry.repo.clone(),
            git: entry.git,
            branch: entry.branch.clone(),
            repo_folder: entry.repo_folder.clone(),
        }
    }

    fn key(&self) -> String {
        key(&self.machine, &self.path)
    }
}

/// How many worktrees are kept at most: the oldest go first (gasho-web's `remembered-worktrees.ts`).
pub const MAX_REMEMBERED: usize = 100;
/// How many folders the worktrees were started from are kept at most: the oldest go first.
pub const MAX_PARENTS: usize = 300;

/// What the sidebar keeps of the worktrees once their sessions are gone: the worktrees, the latest first, and the folder
/// each was started from by its key, the oldest first (gasho-web's `gasho.worktrees` and `gasho.worktreeParents`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Kept {
    pub worktrees: Vec<Remembered>,
    pub parents: Vec<(String, String)>,
}

impl Kept {
    pub fn is_empty(&self) -> bool {
        self.worktrees.is_empty() && self.parents.is_empty()
    }

    /// What is kept once the worktrees with sessions among `entries` were kept, as gasho-web's `rememberWorktrees` and
    /// `rememberParents`: a new worktree first, one kept already updated where it is (a branch switched, say); a new or
    /// changed folder last. `None` when that changes nothing.
    pub fn with(&self, entries: &[WorktreeEntry]) -> Option<Self> {
        let known: HashMap<_, _> = self
            .worktrees
            .iter()
            .enumerate()
            .map(|(i, r)| ((r.machine.as_str(), r.path.as_str()), i))
            .collect();
        let mut updated = vec![None; self.worktrees.len()];
        let mut added = Vec::new();
        let mut added_keys = HashSet::new();
        let mut parents: Vec<_> = self
            .parents
            .iter()
            .map(|(k, f)| Some((k.as_str(), f.as_str())))
            .collect();
        let mut positions: HashMap<_, _> = self
            .parents
            .iter()
            .enumerate()
            .map(|(i, (k, _))| (k.as_str(), i))
            .collect();
        for entry in entries.iter().filter(|e| !e.sessions.is_empty()) {
            if let Some(&i) = known.get(&(entry.machine_id.as_str(), entry.path.as_str())) {
                updated[i] = Some(entry);
            } else if added.len() < MAX_REMEMBERED && added_keys.insert(&entry.key) {
                added.push(entry);
            }
            if let Some(from) = &entry.launched_from {
                if let Some(&i) = positions.get(entry.key.as_str()) {
                    if parents[i].is_some_and(|(_, f)| f == from) {
                        continue;
                    }
                    parents[i] = None;
                }
                positions.insert(&entry.key, parents.len());
                parents.push(Some((&entry.key, from)));
            }
        }
        let parents = parents
            .iter()
            .flatten()
            .copied()
            .skip(positions.len().saturating_sub(MAX_PARENTS));
        if added.is_empty()
            && updated.iter().zip(&self.worktrees).all(|(now, old)| {
                now.is_none_or(|e| {
                    e.label == old.label
                        && e.repo == old.repo
                        && e.git == old.git
                        && e.branch == old.branch
                        && e.repo_folder == old.repo_folder
                })
            })
            && parents
                .clone()
                .eq(self.parents.iter().map(|(k, f)| (k.as_str(), f.as_str())))
        {
            return None;
        }
        let worktrees = added
            .into_iter()
            .map(Remembered::of)
            .chain(
                updated
                    .into_iter()
                    .zip(&self.worktrees)
                    .map(|(now, old)| now.map_or_else(|| old.clone(), Remembered::of)),
            )
            .take(MAX_REMEMBERED)
            .collect();
        Some(Self {
            worktrees,
            parents: parents.map(|(k, f)| (k.to_owned(), f.to_owned())).collect(),
        })
    }

    /// What is kept once the worktrees `keys` were removed: they are no longer listed while they have no session. `None`
    /// when none of them is kept.
    pub fn without(&self, keys: &[String]) -> Option<Self> {
        let worktrees: Vec<Remembered> = (self.worktrees.iter())
            .filter(|r| !keys.contains(&r.key()))
            .cloned()
            .collect();
        (worktrees.len() != self.worktrees.len()).then(|| Self {
            worktrees,
            parents: self.parents.clone(),
        })
    }
}

/// The folder of the worktree a session is in, or the one it runs in.
fn folder(s: &SessionInfo) -> &str {
    s.worktree.as_ref().map_or(s.cwd.as_str(), |w| w.path.as_str())
}

/// Whether `r` is in a repository registered with `machine`, whose list tells whether it is still there.
fn is_registered(machine: &MachineInfo, r: &Remembered) -> bool {
    machine
        .repos
        .iter()
        .flatten()
        .any(|repo| Some(&repo.path) == r.repo_folder.as_ref() || repo.worktrees.iter().any(|t| t.path == r.path))
}

/// The most worktrees gasho-hub takes in a `worktree.check` (its `maxChecked`): no more are kept ([`MAX_REMEMBERED`]),
/// but by settings written by hand.
const MAX_CHECKED: usize = 100;

/// Whether gasho-hub takes `path` in a `worktree.check` (its `absolute` and `maxPath`, in UTF-16 units): for one it does
/// not, it refuses the question whole.
fn is_checkable(path: &str) -> bool {
    path.starts_with('/') && path.encode_utf16().count() <= 1024
}

/// Which of the worktrees kept the working servers are asked about (`worktree.check`), and which they say are gone
/// (4rtofl/Gasho.Epic#1082). That answer alone has a worktree forgotten, and only while nothing came since the question
/// that it may not know of: a session in the worktree, its repository registered, or the connection or a change of the
/// sessions lost. `worktree.removed` is but a reason to ask.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Checks {
    /// A snapshot has come on the connection open now: before it, the list is that of the connection before.
    told: bool,
    /// By working server: those connected that answer `worktree.check`, whose sessions are all known here.
    servers: HashMap<String, Check>,
}

#[derive(Debug, Clone, Default, PartialEq)]
struct Check {
    /// It is to be asked, once it has answered what it was asked before.
    due: bool,
    /// The folders its sessions are in.
    in_use: HashSet<String>,
    /// Those of the worktrees kept alone since it was last due: another one is a reason to ask.
    settled: HashSet<String>,
    asked: Option<Asked>,
    /// What it said is gone, until [`Checks::take_gone`].
    gone: HashSet<String>,
}

#[derive(Debug, Clone, PartialEq)]
struct Asked {
    request_id: String,
    /// Without those that were not kept alone since, if only for a while.
    paths: HashSet<String>,
}

impl Check {
    /// Whether `r` is one the sidebar lists on this working server for being kept alone.
    fn is_only_kept(&self, machine: &MachineInfo, r: &Remembered) -> bool {
        r.machine == machine.id && !self.in_use.contains(&r.path) && !is_registered(machine, r)
    }

    /// The folders of the worktrees `kept` alone on this working server, which it can be asked about.
    fn kept_alone<'a>(&self, machine: &MachineInfo, kept: &'a Kept) -> Vec<&'a str> {
        (kept.worktrees.iter())
            .filter(|r| self.is_only_kept(machine, r) && is_checkable(&r.path))
            .map(|r| r.path.as_str())
            .collect()
    }
}

impl Checks {
    /// As a snapshot begins what a connection tells: each working server is to be asked.
    pub fn begin() -> Self {
        Self {
            told: true,
            ..Self::default()
        }
    }

    /// Follows the working servers, but those `behind`, whose sessions are to be told again whole. To be told of each
    /// change alone: one offline and back, or a session come and gone, between two of them would be missed, and an
    /// answer from before it used.
    pub fn follow(&mut self, machines: &[MachineInfo], kept: &Kept, behind: &HashSet<String>) {
        if !self.told {
            return;
        }
        let answering: Vec<&MachineInfo> = (machines.iter())
            .filter(|m| m.connected && m.can_check_worktrees && !behind.contains(&m.id))
            .collect();
        self.servers.retain(|id, _| answering.iter().any(|m| m.id == *id));
        for machine in answering {
            let check = self.servers.entry(machine.id.clone()).or_insert_with(|| Check {
                due: true,
                ..Check::default()
            });
            check.in_use = machine.sessions.iter().map(|s| folder(s).to_owned()).collect();
            let alone: HashSet<&str> = check.kept_alone(machine, kept).into_iter().collect();
            let still_alone = |path: &String| alone.contains(path.as_str());
            check.settled.retain(still_alone);
            check.gone.retain(still_alone);
            if let Some(asked) = &mut check.asked {
                asked.paths.retain(still_alone);
            }
            check.due |= alone.iter().any(|&path| !check.settled.contains(path));
        }
    }

    /// A change of the sessions of `machine` was missed: what it was asked, or said, is over, until [`Self::follow`] has
    /// them all again.
    pub fn missed(&mut self, machine: &str) {
        self.servers.remove(machine);
    }

    /// `machine` removed a worktree.
    pub fn removed(&mut self, machine: &str) {
        if let Some(check) = self.servers.get_mut(machine) {
            check.due = true;
        }
    }

    /// What to ask now: each working server that is due, with the worktrees `kept` there without a session. Once sent,
    /// a question is told by [`Self::asked`].
    pub fn questions(&mut self, machines: &[MachineInfo], kept: &Kept) -> Vec<(String, Vec<String>)> {
        let mut questions = Vec::new();
        for machine in machines {
            let Some(check) = self.servers.get_mut(&machine.id) else {
                continue;
            };
            if !check.due || check.asked.is_some() {
                continue;
            }
            let alone = check.kept_alone(machine, kept);
            check.settled = alone.iter().map(|&path| path.to_owned()).collect();
            if alone.is_empty() {
                check.due = false;
            } else {
                let paths = alone.into_iter().take(MAX_CHECKED).map(str::to_owned).collect();
                questions.push((machine.id.clone(), paths));
            }
        }
        questions
    }

    /// `machine` was asked about `paths` by the command `request_id`.
    pub fn asked(&mut self, machine: &str, request_id: String, paths: Vec<String>) {
        if let Some(check) = self.servers.get_mut(machine) {
            check.due = false;
            check.asked = Some(Asked {
                request_id,
                paths: paths.into_iter().collect(),
            });
        }
    }

    /// Takes the answer of `machine` to `request_id`. Returns whether that is what it was asked last.
    pub fn answered(&mut self, machine: &str, request_id: &str, result: &CommandResult) -> bool {
        let Some(check) = self.servers.get_mut(machine) else {
            return false;
        };
        let Some(asked) = check.asked.take_if(|asked| asked.request_id == request_id) else {
            return false;
        };
        if result.ok {
            let gone = result.gone.iter().filter(|path| asked.paths.contains(*path));
            check.gone.extend(gone.cloned());
        }
        true
    }

    /// The keys of the worktrees `kept` to forget now, each told once.
    pub fn take_gone(&mut self, machines: &[MachineInfo], kept: &Kept) -> Vec<String> {
        let mut keys = Vec::new();
        for machine in machines {
            let Some(check) = self.servers.get_mut(&machine.id) else {
                continue;
            };
            let gone = std::mem::take(&mut check.gone);
            let forgotten = (kept.worktrees.iter())
                .filter(|r| gone.contains(&r.path) && check.is_only_kept(machine, r))
                .map(Remembered::key);
            keys.extend(forgotten);
        }
        keys
    }
}

/// The worktrees of all working servers: those with sessions Gasho started, the one used last first (keeping the order
/// the working servers list them in when used at the same time), then the other worktrees of the registered
/// repositories.
pub fn worktrees(machines: &[MachineInfo]) -> Vec<WorktreeEntry> {
    worktrees_with(machines, &Kept::default())
}

/// Why the repository at `path` cannot be taken off `machine` (`repo.unregister`), for people; none when it can
/// (gasho-web's `unregisterRepoProblem`).
pub fn unregister_problem(machine: &MachineInfo, path: &str) -> Option<String> {
    if !machine.connected {
        return Some(i18n::text_with(
            "common-is-offline",
            [("name", machine.name.as_str().into())],
        ));
    }
    let Some(repos) = &machine.repos else {
        return Some(i18n::text_with(
            "sidebar-remove-outdated",
            [("machine", machine.name.as_str().into())],
        ));
    };
    (!repos.iter().any(|r| r.path == path))
        .then(|| i18n::text_with("sidebar-remove-not-added", [("machine", machine.name.as_str().into())]))
}

/// What the sidebar lists of a repository once it is taken off its working server (gasho-web's `UnregisterPlan`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UnregisterPlan {
    /// Its worktrees with sessions, which stay in the list.
    pub staying: usize,
    /// The sessions in them.
    pub sessions: usize,
    /// Its worktrees that leave the list (those without a session).
    pub leaving: usize,
}

/// [`UnregisterPlan`] of the repository at `path` on `machine`, as the list is now (gasho-web's `unregisterRepoPlan`).
pub fn unregister_plan(machines: &[MachineInfo], kept: &Kept, machine: &str, path: &str) -> UnregisterPlan {
    let of = |machines: &[MachineInfo]| -> Vec<WorktreeEntry> {
        worktrees_with(machines, kept)
            .into_iter()
            .filter(|w| w.machine_id == machine && w.repo_folder.as_deref() == Some(path))
            .collect()
    };
    let before = of(machines);
    let mut taken_off = machines.to_vec();
    for repos in taken_off
        .iter_mut()
        .filter(|m| m.id == machine)
        .filter_map(|m| m.repos.as_mut())
    {
        repos.retain(|r| r.path != path);
    }
    let after = of(&taken_off);
    let staying: Vec<_> = after.iter().filter(|w| !w.sessions.is_empty()).collect();
    UnregisterPlan {
        staying: staying.len(),
        sessions: staying.iter().map(|w| w.sessions.len()).sum(),
        // Not a difference of counts: those kept that git no longer lists come back to the list.
        leaving: before.iter().filter(|w| !after.iter().any(|a| a.key == w.key)).count(),
    }
}

/// Whether `path` is a folder where gasho-daemon keeps a Reaction's conversation (`reactions/<id>` in its state folder):
/// a conversation's, one beside it (of a Reaction removed since), or one named for a Reaction (gasho-web's
/// `isReactionFolder`).
fn is_reaction_folder(machine: &MachineInfo, path: &str) -> bool {
    let reactions = || machine.automations.iter().flatten();
    let parent_end = |path: &str| path.rfind('/').unwrap_or(0);
    let parent = &path[..parent_end(path)];
    let among_them = basename(parent) == "reactions";
    machine
        .sessions
        .iter()
        .filter(|s| s.automation_id.is_some() || reactions().any(|r| r.chat_session_id.as_ref() == Some(&s.session_id)))
        .any(|s| s.cwd == path || (among_them && s.cwd[..parent_end(&s.cwd)] == *parent))
        || (among_them && reactions().any(|r| r.id == basename(path)))
}

/// [`worktrees`], then the worktrees `kept` that have no session now, in the order kept, as gasho-web's
/// `worktreesByLastUse` lists them: one of a working server not listed, in a registered repository (whose list tells
/// whether it is still there) or of a Reaction's conversation is left out. One whose sessions do not tell the folder it
/// was started from (they are gone) is nested under the folder kept.
pub fn worktrees_with(machines: &[MachineInfo], kept: &Kept) -> Vec<WorktreeEntry> {
    let mut list: Vec<WorktreeEntry> = Vec::new();
    let mut at = HashMap::<(&str, &str), usize>::new();
    for machine in machines {
        // Those Gasho started, as gasho-web's `shownSessions`: one started outside it is told of only in a worktree
        // listed otherwise (`outside`).
        for s in machine.sessions.iter().filter(|s| s.managed && machine.lists(s)) {
            let path = folder(s);
            let k = (machine.id.as_str(), path);
            let session = WorktreeSession {
                session_id: s.session_id.clone(),
                status: shown_status(s),
                last_used: s.last_activity_at.or(s.started_at).unwrap_or(0.),
                waiting: s.status == SessionStatus::Waiting || !s.permission_requests.is_empty(),
                tab: crate::trial::in_tabs(machine, s),
            };
            // One started in the folder of the session that started it (an orchestrator's that only reads) does not tell
            // where the worktree is from.
            let launched_from =
                (s.launched_by.as_ref().map(|p| p.cwd.clone())).filter(|c| !c.is_empty() && *c != s.cwd);
            if let Some(&i) = at.get(&k) {
                let entry = &mut list[i];
                entry.sessions.push(session);
                if entry.launched_from.is_none() {
                    entry.launched_from = launched_from;
                }
                continue;
            }
            let worktree = s.worktree.as_ref();
            let repo = match worktree {
                Some(w) => Some(repo_name(&w.repo, s.github.as_ref())),
                None => s.github.as_ref().map(|g| g.name.clone()),
            };
            let branch = worktree.and_then(|w| w.branch.clone());
            at.insert(k, list.len());
            list.push(WorktreeEntry {
                key: key(&machine.id, path),
                machine_id: machine.id.clone(),
                machine_name: machine.name.clone(),
                connected: machine.connected,
                path: path.to_owned(),
                label: branch.clone().unwrap_or_else(|| basename(path).to_owned()),
                name: None,
                heading: None,
                repo,
                branch,
                git: worktree.is_some(),
                repo_folder: worktree.map(|w| w.repo.clone()).filter(|r| !r.is_empty()),
                launched_from,
                sessions: vec![session],
            });
        }
    }
    let with_sessions = list.len();
    for machine in machines {
        for repo in machine.repos.iter().flatten() {
            for t in &repo.worktrees {
                let k = (machine.id.as_str(), t.path.as_str());
                let label = t.branch.clone().unwrap_or_else(|| basename(&t.path).to_owned());
                if let Some(&i) = at.get(&k) {
                    // git's list is read more often than a session's worktree.
                    let entry = &mut list[i];
                    entry.label = label;
                    entry.branch = t.branch.clone();
                    entry.git = true;
                    entry.repo_folder = Some(repo.path.clone());
                    continue;
                }
                at.insert(k, list.len());
                list.push(WorktreeEntry {
                    key: key(&machine.id, &t.path),
                    machine_id: machine.id.clone(),
                    machine_name: machine.name.clone(),
                    connected: machine.connected,
                    path: t.path.clone(),
                    label,
                    name: None,
                    heading: None,
                    repo: Some(repo_name(&repo.path, repo.github.as_ref())),
                    branch: t.branch.clone(),
                    git: true,
                    repo_folder: Some(repo.path.clone()),
                    launched_from: None,
                    sessions: vec![],
                });
            }
        }
    }
    for r in &kept.worktrees {
        let k = (r.machine.as_str(), r.path.as_str());
        let Some(machine) = machines.iter().find(|m| m.id == r.machine) else {
            continue;
        };
        if at.contains_key(&k) || is_registered(machine, r) || is_reaction_folder(machine, &r.path) {
            continue;
        }
        at.insert(k, list.len());
        list.push(WorktreeEntry {
            key: r.key(),
            machine_id: machine.id.clone(),
            machine_name: machine.name.clone(),
            connected: machine.connected,
            path: r.path.clone(),
            label: r.label.clone(),
            name: None,
            heading: None,
            repo: r.repo.clone(),
            branch: r.branch.clone(),
            git: r.git,
            repo_folder: r.repo_folder.clone(),
            launched_from: None,
            sessions: vec![],
        });
    }
    drop(at);
    list[..with_sessions].sort_by(|a, b| b.last_used().total_cmp(&a.last_used()));
    let parents: HashMap<_, _> = kept.parents.iter().rev().map(|(k, f)| (k, f)).collect();
    for entry in &mut list {
        if entry.launched_from.is_none() {
            entry.launched_from = parents.get(&entry.key).copied().cloned();
        }
        let machine = machines.iter().find(|m| m.id == entry.machine_id);
        entry.name = machine
            .and_then(|m| m.worktree_names.get(&entry.path))
            .map(|n| n.trim())
            .filter(|n| !n.is_empty())
            .map(str::to_owned);
        entry.heading = machine.and_then(|m| m.worktree_headings.get(&entry.path)).cloned();
    }
    list
}

/// How many keys of the order dragged into are kept at most: those of worktrees that are gone go first.
pub const MAX_SAVED_ORDER: usize = 200;

/// `entries` in the order `saved` holds (the keys of the worktrees as they were dragged into). A worktree it does not
/// have (one that got its first session since) comes first, in the order given; a key of one that is gone is left out.
pub fn arrange(entries: Vec<WorktreeEntry>, saved: &[String]) -> Vec<WorktreeEntry> {
    arrange_by(entries, saved, |e| &e.key)
}

/// `items` in the order `saved` holds, by the key `key` gives each, as [`arrange`] puts the worktrees.
pub fn arrange_by<T>(items: Vec<T>, saved: &[String], key: impl Fn(&T) -> &str) -> Vec<T> {
    if saved.is_empty() {
        return items;
    }
    let (placed, mut fresh) = placed_by(items, saved, key);
    fresh.extend(placed);
    fresh
}

/// A worktree's tabs, `items`, in the order `saved` holds, by the key `key` gives each (gasho-web's `arrangeTabs`): a
/// tab it does not have (a session started or forked since) comes last, before 「＋」, in the order given.
pub fn arrange_tabs<T>(items: Vec<T>, saved: &[String], key: impl Fn(&T) -> &str) -> Vec<T> {
    if saved.is_empty() {
        return items;
    }
    let (mut placed, fresh) = placed_by(items, saved, key);
    placed.extend(fresh);
    placed
}

/// Those of `items` that `saved` has, in its order (where it has a key twice, at the first), and the others as given.
fn placed_by<T>(items: Vec<T>, saved: &[String], key: impl Fn(&T) -> &str) -> (Vec<T>, Vec<T>) {
    let at: HashMap<&str, usize> = saved.iter().enumerate().rev().map(|(i, k)| (k.as_str(), i)).collect();
    let (mut placed, fresh): (Vec<_>, Vec<_>) = items.into_iter().partition(|item| at.contains_key(key(item)));
    placed.sort_by_key(|item| at[key(item)]);
    (placed, fresh)
}

/// `all` (the keys of every worktree, in order) once those of them shown (the list narrowed to some repositories) were
/// put in the order `shown`: they take their places among the others, which stay where they were (gasho-web's
/// `reorderShown`).
pub fn reorder_shown(all: &[String], shown: &[String]) -> Vec<String> {
    let picked: HashSet<&str> = shown.iter().map(String::as_str).collect();
    let mut next = shown.iter();
    all.iter()
        .map(|key| {
            let key = if picked.contains(key.as_str()) {
                next.next().unwrap_or(key)
            } else {
                key
            };
            key.clone()
        })
        .collect()
}

/// What to save after the worktrees were put in `order`: that order, then the saved keys not in it, at most
/// [`MAX_SAVED_ORDER`] in all. Every one of `order` is kept: one left out would come first next time ([`arrange`]).
pub fn remember_order(order: Vec<String>, saved: &[String]) -> Vec<String> {
    let room = MAX_SAVED_ORDER.saturating_sub(order.len());
    let shown: HashSet<&str> = order.iter().map(String::as_str).collect();
    let rest: Vec<String> = saved
        .iter()
        .filter(|k| !shown.contains(k.as_str()))
        .take(room)
        .cloned()
        .collect();
    order.into_iter().chain(rest).collect()
}

/// `ids` with `id` put back where it was in `before`: before the first of those that followed it there, or last when none
/// of them is in `ids`. The others stay in the order of `ids`, however they moved since (gasho-web's `putBack`).
pub fn put_back(ids: &[String], id: &str, before: &[String]) -> Vec<String> {
    let after = before.iter().position(|x| x == id).map_or(0, |at| at + 1);
    let mut ids: Vec<String> = ids.iter().filter(|x| *x != id).cloned().collect();
    let at = ids.iter().position(|x| before[after..].contains(x));
    ids.insert(at.unwrap_or(ids.len()), id.to_owned());
    ids
}

/// A repository the list can be narrowed to: one a worktree is in, on one working server (gasho-web's `RepoChoice`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoChoice {
    /// [`key`] of the working server and the repository's folder, which [`repo_key`] gives a worktree.
    pub key: String,
    pub name: String,
    pub machine_name: String,
}

/// The repository `entry` is in, as [`RepoChoice::key`]: none outside a git repository.
pub fn repo_key(entry: &WorktreeEntry) -> Option<String> {
    entry.repo_folder.as_ref().map(|folder| key(&entry.machine_id, folder))
}

/// The repositories of these worktrees, by name, then by their working server's name (gasho-web's `repoChoices`).
pub fn repo_choices(entries: &[WorktreeEntry]) -> Vec<RepoChoice> {
    let mut seen = HashSet::new();
    let mut choices = Vec::new();
    for entry in entries {
        let Some(folder) = entry.repo_folder.as_deref() else {
            continue;
        };
        if !seen.insert((&entry.machine_id, folder)) {
            continue;
        }
        choices.push(RepoChoice {
            key: key(&entry.machine_id, folder),
            name: entry.repo.clone().unwrap_or_else(|| basename(folder).to_owned()),
            machine_name: entry.machine_name.clone(),
        });
    }
    choices.sort_by(|a, b| by_name(&a.name, &b.name).then_with(|| by_name(&a.machine_name, &b.machine_name)));
    choices
}

/// Names in the order of the browser's `localeCompare`, as far as the names of repositories and machines go: letters
/// whatever their case, then a small letter before its capital.
pub fn by_name(a: &str, b: &str) -> std::cmp::Ordering {
    a.to_lowercase().cmp(&b.to_lowercase()).then_with(|| b.cmp(a))
}

/// The keys of `picked` that are among `choices` (gasho-web's `narrowed`): a repository picked before that no worktree
/// is in now is left out, and the list is not narrowed by it.
pub fn narrowed(choices: &[RepoChoice], picked: &HashSet<String>) -> HashSet<String> {
    choices
        .iter()
        .filter(|c| picked.contains(&c.key))
        .map(|c| c.key.clone())
        .collect()
}

/// The worktrees in the repositories `narrowed` ([`narrowed`]), in the order given; all of them when none is.
pub fn narrow(entries: Vec<WorktreeEntry>, narrowed: &HashSet<String>) -> Vec<WorktreeEntry> {
    if narrowed.is_empty() {
        return entries;
    }
    entries
        .into_iter()
        .filter(|e| repo_key(e).is_some_and(|k| narrowed.contains(&k)))
        .collect()
}

/// The worktree each worktree was started from, by key.
pub fn parents(entries: &[WorktreeEntry]) -> HashMap<String, String> {
    parent_indices(entries)
        .into_iter()
        .enumerate()
        .filter_map(|(i, parent)| Some((entries[i].key.clone(), entries[parent?].key.clone())))
        .collect()
}

fn parent_indices(entries: &[WorktreeEntry]) -> Vec<Option<usize>> {
    let mut parents = vec![None; entries.len()];
    if !entries.iter().any(|e| e.launched_from.is_some()) {
        return parents;
    }
    let mut folders = HashMap::with_capacity(entries.len());
    for (i, entry) in entries.iter().enumerate() {
        let path = entry.path.trim_end_matches(['/', '\\']);
        folders
            .entry((&entry.machine_id, path))
            .or_insert_with(Vec::new)
            .push(i);
    }
    for (i, entry) in entries.iter().enumerate() {
        let Some(cwd) = &entry.launched_from else { continue };
        // Only git worktrees can contain the launching folder below their own.
        let prefixes = std::iter::once(cwd.len()).chain(cwd.rmatch_indices(['/', '\\']).map(|(end, _)| end));
        parents[i] = prefixes
            .filter_map(|end| folders.get(&(&entry.machine_id, &cwd[..end])))
            .flatten()
            .copied()
            .filter(|&j| i != j && (entries[j].git || entries[j].path == *cwd))
            .max_by_key(|&j| entries[j].path.len());
    }

    // Cut the first member of each cycle in list order, even if we reached it through a child.
    let mut visited = vec![None; entries.len()];
    for start in 0..entries.len() {
        let mut current = Some(start);
        while let Some(i) = current {
            if let Some(previous) = visited[i] {
                if previous == start {
                    let mut first = i;
                    let mut j = parents[i].unwrap();
                    while j != i {
                        first = first.min(j);
                        j = parents[j].unwrap();
                    }
                    parents[first] = None;
                }
                break;
            }
            visited[i] = Some(start);
            current = parents[i];
        }
    }
    parents
}

/// A row of the sidebar's list as it shows.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    /// Into the entries given.
    pub index: usize,
    /// The row's entry it is nested under, if any (into the entries given).
    pub under: Option<usize>,
    /// How far it is nested.
    pub depth: usize,
    /// It has worktrees nested under it, which a mark at its left folds.
    pub parent: bool,
    pub folded: bool,
    /// Folded, a worktree hidden under it waits for an answer.
    pub hidden_waiting: bool,
}

/// The rows of `entries` (in the order given) nested under those they were started from. A folded parent still shows
/// the way to `open`; one whose parent is not among them stays at the top.
pub fn rows(entries: &[WorktreeEntry], folded: &HashSet<String>, open: Option<&str>) -> Vec<Row> {
    rows_in_order(entries, 0..entries.len(), folded, open, |_, _| {})
}

fn rows_in_order(
    entries: &[WorktreeEntry],
    order: impl IntoIterator<Item = usize>,
    folded: &HashSet<String>,
    open: Option<&str>,
    mut visit: impl FnMut(usize, Option<usize>),
) -> Vec<Row> {
    if entries.iter().all(|e| e.launched_from.is_none()) {
        return order
            .into_iter()
            .map(|index| {
                visit(index, None);
                Row {
                    index,
                    under: None,
                    depth: 0,
                    parent: false,
                    folded: false,
                    hidden_waiting: false,
                }
            })
            .collect();
    }
    let parents = parent_indices(entries);
    let mut children = vec![Vec::new(); entries.len()];
    let mut stack = Vec::new();
    for i in order {
        if let Some(parent) = parents[i] {
            children[parent].push(i);
        } else {
            stack.push((i, 0));
        }
    }
    stack.reverse();
    let mut on_path = vec![false; entries.len()];
    let mut ancestor = open.and_then(|key| entries.iter().position(|e| e.key == key));
    while let Some(i) = ancestor {
        on_path[i] = true;
        ancestor = parents[i];
    }

    let mut rows: Vec<Row> = Vec::with_capacity(entries.len());
    let mut hidden_by: Vec<Option<usize>> = vec![None; entries.len()];
    while let Some((i, depth)) = stack.pop() {
        visit(i, parents[i]);
        stack.extend(children[i].iter().rev().map(|&c| (c, depth + 1)));
        if let Some(at) = parents[i].and_then(|p| hidden_by[p]) {
            let parent = &mut rows[at];
            if depth > parent.depth + 1 || !on_path[i] {
                parent.hidden_waiting |= entries[i].waits();
                hidden_by[i] = Some(at);
                continue;
            }
        }
        let parent = !children[i].is_empty();
        let is_folded = parent && folded.contains(&entries[i].key);
        if is_folded {
            hidden_by[i] = Some(rows.len());
        }
        rows.push(Row {
            index: i,
            under: parents[i],
            depth,
            parent,
            folded: is_folded,
            hidden_waiting: false,
        });
    }
    rows
}
