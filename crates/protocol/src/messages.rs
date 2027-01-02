// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What `/ws/client` tells of the machines and their sessions and what this app sends on it, written by hand as
//! `HubToClient` and `ClientToHub` in gasho-web's `packages/protocol` (4rtofl/Gasho.GPUI#2).

use std::collections::HashMap;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::automation::{Automation, AutomationRun};
#[cfg(feature = "canary")]
use crate::browser;
use crate::plugin::{PluginCatalog, PluginInfo};
use crate::read::{empty_as_none, null_as_default};

/// The messages this app sends to gasho-hub, besides the ping the connection sends itself.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type")]
pub enum ClientToHub {
    /// What this app takes beyond what every client does, said when it connects. An older gasho-hub ignores it.
    #[serde(rename = "features")]
    Features { features: Vec<&'static str> },
    /// Sends the working server again with `machine`, after a `machine.sessions` that could not be applied.
    #[serde(rename = "machine.get")]
    MachineGet { machine: String },
    /// The conversations shown now, in place of those said before: gasho-hub sends the `transcript.append` of these
    /// only (gasho-hub 1.12.0 and later; an older one ignores it and sends all).
    #[serde(rename = "transcript.watch")]
    TranscriptWatch { sessions: Vec<WatchedSession> },
    /// The working server whose hardware is shown now, in place of the one said before; without one, none is
    /// ([`MachineInfo::can_monitor`]). Not answered: gasho-hub sends [`HubToClient::MachineMonitor`] while it is shown.
    #[cfg(feature = "canary")]
    #[serde(rename = "monitor.watch")]
    MonitorWatch {
        #[serde(skip_serializing_if = "Option::is_none")]
        machine: Option<String>,
    },
    #[serde(rename = "transcript.get", rename_all = "camelCase")]
    TranscriptGet {
        machine: String,
        session_id: String,
        /// The `start` of the page already shown, for the entries before it; absent for the last entries.
        #[serde(skip_serializing_if = "Option::is_none")]
        before: Option<u64>,
        limit: u64,
        /// Asks for all the turns of the conversation with the page: gasho-daemon
        /// adds them only while the feature is enabled.
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        turns: bool,
    },
    #[serde(rename = "terminal.open", rename_all = "camelCase")]
    TerminalOpen {
        request_id: String,
        plugin: String,
        machine: String,
        session_id: String,
        cols: u16,
        rows: u16,
    },
    #[serde(rename = "terminal.input")]
    TerminalInput { terminal: String, data: String },
    #[serde(rename = "terminal.resize")]
    TerminalResize { terminal: String, cols: u16, rows: u16 },
    #[serde(rename = "terminal.close")]
    TerminalClose { terminal: String },
    #[serde(rename = "terminal.end")]
    TerminalEnd { terminal: String },
    #[serde(rename = "git.graph.get", rename_all = "camelCase")]
    GitGraphGet {
        machine: String,
        session_id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        repo: Option<String>,
    },
    #[serde(rename = "dir.get", rename_all = "camelCase")]
    DirGet {
        machine: String,
        session_id: String,
        path: String,
    },
    #[serde(rename = "file.get", rename_all = "camelCase")]
    FileGet {
        machine: String,
        session_id: String,
        path: String,
        /// The encoding to read a text in, by its name, or `auto` to have it told ([`FileContent::encoding`]). Only where
        /// [`MachineInfo::can_read_file_encodings`]: gasho-hub refuses it for an older gasho-daemon.
        #[serde(skip_serializing_if = "Option::is_none")]
        encoding: Option<String>,
    },
    #[serde(rename = "file.write", rename_all = "camelCase")]
    FileWrite {
        request_id: String,
        machine: String,
        session_id: String,
        path: String,
        content: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        base_hash: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        create: Option<bool>,
    },
    #[serde(rename = "session.input", rename_all = "camelCase")]
    SessionInput {
        request_id: String,
        machine: String,
        session_id: String,
        text: String,
        /// The model to switch to before the input ("opus", or an id of [`MachineInfo::models`]).
        #[serde(skip_serializing_if = "Option::is_none")]
        model: Option<String>,
        /// "low", "medium", "high", "xhigh" or "max".
        #[serde(skip_serializing_if = "Option::is_none")]
        effort: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        ultracode: Option<bool>,
        /// Claude Code's Fast (`/fast on|off`), or Codex's, for this session only. Sent only where the working server's
        /// [`MachineInfo::features`] has "fast": an older gasho-daemon refuses what it does not know.
        #[serde(skip_serializing_if = "Option::is_none")]
        fast: Option<bool>,
        /// Whether the agent plans first, from this input on (4rtofl/Gasho.Epic#2100). This and the two after it are sent
        /// only where the working server's `features` and the agent's [`AgentInfo::operations`] have them.
        #[serde(skip_serializing_if = "Option::is_none")]
        plan: Option<bool>,
        /// The text is the goal the agent goes on until it reaches: of this input alone.
        #[serde(skip_serializing_if = "Option::is_none")]
        goal: Option<bool>,
        /// Whether the session is an orchestrator, which hands work to other sessions, from this input on.
        #[serde(skip_serializing_if = "Option::is_none")]
        orchestration: Option<bool>,
        /// Whether the agent is told, from this input on, to simplify its replies (4rtofl/Gasho.Epic#1460): as it was
        /// when absent. Sent only to an agent whose [`AgentInfo::operations`] has "simplify".
        #[serde(skip_serializing_if = "Option::is_none")]
        simplify: Option<bool>,
        /// Whether 合掌モード is on (4rtofl/Gasho.Epic#2263): the agent is then told to put no emoji in its replies but one 🙏
        /// where it asks the person for something. Gasho Canary's only (`trial::gassho_mode`), on or off, where both
        /// [`MachineInfo::features`] and the agent's [`AgentInfo::operations`] have "gasshoMode".
        #[serde(skip_serializing_if = "Option::is_none")]
        gassho_mode: Option<bool>,
        /// For a session of an agent that lists its models ([`AgentInfo::models`]): one of them (its `id`), and one of
        /// that model's `efforts`, for this reply and the next ones.
        #[serde(skip_serializing_if = "Option::is_none")]
        agent_model: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        agent_effort: Option<String>,
        /// Files sent with it, which gasho-daemon saves and names in the input.
        #[serde(skip_serializing_if = "Option::is_none")]
        files: Option<Vec<InputFile>>,
        /// The plugin it is sent from (its id), for the operations log.
        #[serde(skip_serializing_if = "Option::is_none")]
        via: Option<String>,
    },
    #[serde(rename = "permission.answer", rename_all = "camelCase")]
    PermissionAnswer {
        request_id: String,
        machine: String,
        session_id: String,
        permission_id: String,
        decision: PermissionDecision,
        /// AskUserQuestion: one answer per question, in order, with "allow".
        #[serde(skip_serializing_if = "Option::is_none")]
        answers: Option<Vec<QuestionAnswer>>,
        /// ExitPlanMode: the mode the session goes on in once "allow" approves the plan.
        #[serde(skip_serializing_if = "Option::is_none")]
        mode: Option<PlanMode>,
        /// With "deny": what Claude is told, to go on from (a plan: to plan again), instead of stopping.
        #[serde(skip_serializing_if = "Option::is_none")]
        message: Option<String>,
    },
    /// Lets a session use a Senju's screens at `level` for the rest of the session ([`SessionInfo::screen_grants`]),
    /// as an answer "always" does; operate moves the grant from the session that had it ([`SenjuInfo::operator`]).
    /// The trial feature senju: only to a gasho-daemon that has it enabled (an older one does not answer). Nothing
    /// but these fields: gasho-daemon drops a message with a field it does not know.
    #[serde(rename = "screen.grant", rename_all = "camelCase")]
    ScreenGrant {
        request_id: String,
        machine: String,
        session_id: String,
        device: String,
        level: ScreenLevel,
    },
    /// Takes a session's grant of a Senju's screens back: its next call is asked for again. As `screen.grant`.
    #[serde(rename = "screen.revoke", rename_all = "camelCase")]
    ScreenRevoke {
        request_id: String,
        machine: String,
        session_id: String,
        device: String,
    },
    #[serde(rename = "account.login.start", rename_all = "camelCase")]
    AccountLoginStart {
        request_id: String,
        machine: String,
        agent: &'static str,
    },
    #[serde(rename = "account.login.code", rename_all = "camelCase")]
    AccountLoginCode {
        request_id: String,
        machine: String,
        login_id: String,
        code: String,
    },
    #[serde(rename = "account.login.cancel", rename_all = "camelCase")]
    AccountLoginCancel {
        request_id: String,
        machine: String,
        login_id: String,
    },
    /// Refused with `inUse` while a running or hibernated session uses the account, unless `force`.
    #[serde(rename = "account.logout", rename_all = "camelCase")]
    AccountLogout {
        request_id: String,
        machine: String,
        agent: &'static str,
        account: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        force: Option<bool>,
    },
    #[serde(rename = "account.default.set", rename_all = "camelCase")]
    AccountDefaultSet {
        request_id: String,
        machine: String,
        agent: &'static str,
        account: String,
    },
    /// The tools of a working server as they are now ([`CommandResult::setup_tools`], all six): it only looks. This one
    /// and the `setup.*` below only where [`MachineInfo::can_set_up_tools`] (4rtofl/Gasho.Epic#2163).
    #[serde(rename = "setup.get", rename_all = "camelCase")]
    SetupGet { request_id: String, machine: String },
    /// Installs a tool. gasho-daemon refuses it unless the person agreed to the maker's terms (`terms_accepted`). It is
    /// answered once it has begun, and its steps follow as [`HubToClient::SetupTool`].
    #[serde(rename = "setup.install", rename_all = "camelCase")]
    SetupInstall {
        request_id: String,
        machine: String,
        tool: &'static str,
        terms_accepted: bool,
    },
    /// Sets the name and the address Git records in commits.
    #[serde(rename = "setup.git", rename_all = "camelCase")]
    SetupGit {
        request_id: String,
        machine: String,
        name: String,
        email: String,
    },
    /// Begins the login of the GitHub CLI, answered with its code and its page ([`CommandResult::login`]).
    #[serde(rename = "setup.github.login", rename_all = "camelCase")]
    SetupGitHubLogin { request_id: String, machine: String },
    #[serde(rename = "setup.github.login.cancel", rename_all = "camelCase")]
    SetupGitHubLoginCancel {
        request_id: String,
        machine: String,
        login_id: String,
    },
    /// Adds an API connection of Claude Code (where [`MachineInfo::can_add_api_account`]), answered with its id
    /// ([`CommandResult::account`]). gasho-daemon checks it as `gasho-daemon account add-api` does.
    #[serde(rename = "account.api.add", rename_all = "camelCase")]
    AccountApiAdd {
        request_id: String,
        machine: String,
        name: String,
        url: String,
        model: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        context_tokens: Option<u64>,
        key: ApiKey,
    },
    /// Pauses an automation (`enabled: false`) or resumes it (where [`MachineInfo::can_automations`]).
    #[serde(rename = "automation.set", rename_all = "camelCase")]
    AutomationSet {
        request_id: String,
        machine: String,
        id: String,
        enabled: bool,
    },
    /// What the automations started or let pass, the latest first: of the automation `id`, or of all; at most
    /// `limit`.
    #[serde(rename = "automation.runs", rename_all = "camelCase")]
    AutomationRuns {
        request_id: String,
        machine: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        id: Option<String>,
        limit: u32,
    },
    /// Makes a Reaction as a draft, with the session of its conversation (where [`MachineInfo::can_reactions`]):
    /// answered with its id ([`CommandResult::automation_id`]) and that session's ([`CommandResult::session_id`]).
    /// `name`: 1 to 80 characters, one of a kind on its working server.
    #[serde(rename = "automation.create", rename_all = "camelCase")]
    AutomationCreate {
        request_id: String,
        machine: String,
        name: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        emoji: Option<String>,
    },
    /// Changes a Reaction's name or its emoji: `emoji` absent leaves it, `Some(None)` (`null`) takes it off.
    #[serde(rename = "automation.edit", rename_all = "camelCase")]
    AutomationEdit {
        request_id: String,
        machine: String,
        id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        emoji: Option<Option<String>>,
    },
    /// Removes a Reaction, and ends the session of its conversation.
    #[serde(rename = "automation.remove", rename_all = "camelCase")]
    AutomationRemove {
        request_id: String,
        machine: String,
        id: String,
    },
    /// Runs a Reaction now (▷): its event is `manual`, and `{number}` and the others are filled in with nothing.
    #[serde(rename = "automation.run", rename_all = "camelCase")]
    AutomationRun {
        request_id: String,
        machine: String,
        id: String,
    },
    /// Starts the session of a Reaction's conversation, or brings it back from where it was left: answered with its id
    /// ([`CommandResult::session_id`]), which [`crate::automation::Automation::chat_session_id`] then tells.
    #[serde(rename = "automation.chat", rename_all = "camelCase")]
    AutomationChat {
        request_id: String,
        machine: String,
        id: String,
    },
    /// Keeps `text` to send to the session at `send_at` (ms since the epoch), as an input typed then would be (where
    /// [`MachineInfo::can_schedule_messages`]): answered with its id ([`CommandResult::scheduled_id`]).
    #[serde(rename = "schedule.create", rename_all = "camelCase")]
    ScheduleCreate {
        request_id: String,
        machine: String,
        session_id: String,
        text: String,
        send_at: i64,
    },
    /// Sends a kept message at another time; one that failed waits again.
    #[serde(rename = "schedule.edit", rename_all = "camelCase")]
    ScheduleEdit {
        request_id: String,
        machine: String,
        id: String,
        send_at: i64,
    },
    /// Takes a kept message back: one waiting is not sent, one that failed leaves the list.
    #[serde(rename = "schedule.cancel", rename_all = "camelCase")]
    ScheduleCancel {
        request_id: String,
        machine: String,
        id: String,
    },
    /// Answered with the new session's `sessionId`, or with `needsTrust` when Claude Code asks whether to trust the
    /// folder and `trust` was not given.
    #[serde(rename = "session.launch", rename_all = "camelCase")]
    SessionLaunch {
        request_id: String,
        machine: String,
        cwd: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        agent: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        trust: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        model: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        effort: Option<String>,
        /// Starts it as such a session; an ordinary one when absent. Only on a working server whose
        /// [`MachineInfo::profiles`] has it: an older gasho-daemon would start an ordinary session.
        #[serde(skip_serializing_if = "Option::is_none")]
        profile: Option<SessionProfile>,
        /// The account to start it with (only where [`MachineInfo::can_pick`]); the agent's default when absent.
        #[serde(skip_serializing_if = "Option::is_none")]
        account: Option<String>,
        /// Asks gasho-daemon to tell the agent to write tables as `gasho-ui` `data-table` blocks, kept with the session
        /// (`trial::asks_for_tables`): Gasho Canary's only, where [`MachineInfo::can_launch_tables`]. An older
        /// gasho-daemon refuses a launch that has it.
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        tables: bool,
        /// Asks gasho-daemon to tell the agent of the cards it can place in a reply (4rtofl/Gasho.Epic#1460), kept with
        /// the session (`trial::asks_for_g2rusl`): Gasho Canary's only, where
        /// [`MachineInfo::can_launch_g2rusl`]. An older gasho-daemon refuses a launch that has it.
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        g2rusl: bool,
        /// Asks gasho-daemon to give the session the tools of its browser, kept with the session
        /// (`trial::asks_for_browser`): Gasho Canary's only, where gasho-daemon says it takes it
        /// (`MachineInfo::can_launch_browser`). An older one refuses a launch that has it.
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        browser: bool,
        /// Starts it as an orchestrator, which hands work to sessions of other agents and models it starts
        /// (`launch::Launch::orchestration`): Gasho Canary's only, where
        /// [`MachineInfo::can_launch_orchestration`]. gasho-hub refuses it for any other working server.
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        orchestration: bool,
        /// Whether 合掌モード is on, as `session.input`'s.
        #[serde(skip_serializing_if = "Option::is_none")]
        gassho_mode: Option<bool>,
    },
    #[serde(rename = "session.interrupt", rename_all = "camelCase")]
    SessionInterrupt {
        request_id: String,
        machine: String,
        session_id: String,
    },
    /// Stops the background task `task_id` of a session started from Gasho, or without it, all of them.
    #[serde(rename = "session.stopTask", rename_all = "camelCase")]
    SessionStopTask {
        request_id: String,
        machine: String,
        session_id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        task_id: Option<String>,
    },
    /// Takes back an input waiting (one of the session's [`SessionInfo::queued_inputs`]): it is not typed into the
    /// session. One already typed is not taken back (an error says so).
    #[serde(rename = "session.cancelInput", rename_all = "camelCase")]
    SessionCancelInput {
        request_id: String,
        machine: String,
        session_id: String,
        input_id: String,
    },
    #[serde(rename = "session.rename", rename_all = "camelCase")]
    SessionRename {
        request_id: String,
        machine: String,
        session_id: String,
        name: String,
    },
    /// Pins the session's tab or unpins it ([`SessionInfo::pinned`]), for every screen (where
    /// [`MachineInfo::can_pin_sessions`]). Refused while the trial feature session-tab-pin is not enabled.
    #[serde(rename = "session.pin", rename_all = "camelCase")]
    SessionPin {
        request_id: String,
        machine: String,
        session_id: String,
        pinned: bool,
    },
    /// Starts a copy of a session started from Gasho, with its conversation so far, answered with its `sessionId`.
    #[serde(rename = "session.fork", rename_all = "camelCase")]
    SessionFork {
        request_id: String,
        machine: String,
        session_id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        /// The account to start it with; the source session's when absent.
        #[serde(skip_serializing_if = "Option::is_none")]
        account: Option<String>,
    },
    /// Switches a session of Claude Code started from Gasho to another of its accounts ([`AgentAccount::id`]), going on
    /// with the same conversation (where [`MachineInfo::can_switch_account`]): gasho-daemon hibernates it and wakes it
    /// with the account; a hibernated session only takes the account, for when it wakes.
    #[serde(rename = "session.switchAccount", rename_all = "camelCase")]
    SessionSwitchAccount {
        request_id: String,
        machine: String,
        session_id: String,
        account: String,
    },
    #[serde(rename = "session.remove", rename_all = "camelCase")]
    SessionRemove {
        request_id: String,
        machine: String,
        session_id: String,
    },
    /// The past conversations of the folder `cwd` (with `subfolders`, also of those inside it), answered with `history`.
    #[serde(rename = "session.history", rename_all = "camelCase")]
    SessionHistory {
        request_id: String,
        machine: String,
        cwd: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        subfolders: Option<bool>,
    },
    /// Opens a conversation of `session.history` again, answered with the new session's `sessionId`.
    #[serde(rename = "session.resume", rename_all = "camelCase")]
    SessionResume {
        request_id: String,
        machine: String,
        session_id: String,
        /// The account to start it with; when absent, the one the conversation was recorded with, else the default.
        #[serde(skip_serializing_if = "Option::is_none")]
        account: Option<String>,
    },
    /// The skills and custom commands the session's Claude Code takes after "/", answered with `skills`.
    #[serde(rename = "session.skills", rename_all = "camelCase")]
    SessionSkills {
        request_id: String,
        machine: String,
        session_id: String,
    },
    /// Brings a hibernated session back without sending it anything.
    #[serde(rename = "session.wake", rename_all = "camelCase")]
    SessionWake {
        request_id: String,
        machine: String,
        session_id: String,
    },
    /// Asks gasho-hub to read the plan usage of the working server again when what it knows is older than
    /// `max_age_ms`; the answer comes as `machine.usage`. With `agent` or `account` (only where
    /// [`MachineInfo::can_read_account_usage`]), that account's; without, the default Claude Code account's.
    #[serde(rename = "usage.get", rename_all = "camelCase")]
    UsageGet {
        machine: String,
        max_age_ms: u64,
        #[serde(skip_serializing_if = "Option::is_none")]
        agent: Option<&'static str>,
        #[serde(skip_serializing_if = "Option::is_none")]
        account: Option<String>,
    },
    /// Makes the folder `name` inside the folder `parent`, answered with its `path`.
    #[serde(rename = "folder.create", rename_all = "camelCase")]
    FolderCreate {
        request_id: String,
        machine: String,
        parent: String,
        name: String,
    },
    /// Clones a GitHub repository ("owner/name" or its URL) into `parent` with the working server's `gh`, as the
    /// folder `name` (by default, the repository's name), answered with its `path`.
    #[serde(rename = "repo.clone", rename_all = "camelCase")]
    RepoClone {
        request_id: String,
        machine: String,
        parent: String,
        repo: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
    /// The GitHub repositories that `repo.clone` can clone with the working server's `gh` (its login), the latest
    /// pushed first ([`CommandResult::cloneable`]).
    #[serde(rename = "repo.cloneable", rename_all = "camelCase")]
    RepoCloneable { request_id: String, machine: String },
    /// GitHub's issues and pull requests of these numbers (1 to `github_refs::MAX_REFS`), read with the working
    /// server's `gh` in one query, for the cards of the numbers in a reply ([`CommandResult::github_refs`], or
    /// [`CommandResult::github_error`]). Only where [`MachineInfo::can_read_github_refs`] (the trial feature
    /// `GITHUB_REF_CARDS`).
    #[serde(rename = "github.refs", rename_all = "camelCase")]
    GitHubRefs {
        request_id: String,
        machine: String,
        refs: Vec<GitHubRefKey>,
    },
    /// Registers the repository the folder `path` is in, answered with the repository's folder (`path`).
    #[serde(rename = "repo.register", rename_all = "camelCase")]
    RepoRegister {
        request_id: String,
        machine: String,
        path: String,
    },
    #[serde(rename = "repo.unregister", rename_all = "camelCase")]
    RepoUnregister {
        request_id: String,
        machine: String,
        path: String,
    },
    /// Names a worktree for every client, or without `name` takes its name away; answered with `server.result`.
    #[serde(rename = "worktree.name", rename_all = "camelCase")]
    WorktreeName {
        request_id: String,
        machine: String,
        path: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
    /// Adds a heading of the sidebar's worktrees at the end (`ServerInfo::headings`); answered with `server.result`.
    #[serde(rename = "heading.add", rename_all = "camelCase")]
    HeadingAdd { request_id: String, title: String },
    /// Renames a heading; its id stays.
    #[serde(rename = "heading.rename", rename_all = "camelCase")]
    HeadingRename {
        request_id: String,
        id: String,
        title: String,
    },
    /// Moves a heading one up (-1) or down (1), not past either end.
    #[serde(rename = "heading.move", rename_all = "camelCase")]
    HeadingMove { request_id: String, id: String, delta: i8 },
    /// Removes a heading: the worktrees put under it are under none.
    #[serde(rename = "heading.remove", rename_all = "camelCase")]
    HeadingRemove { request_id: String, id: String },
    /// Puts a worktree under a heading (`MachineInfo::worktree_headings`), or without `heading` under none; answered
    /// with `server.result`, and every client gets the machine again.
    #[serde(rename = "worktree.place", rename_all = "camelCase")]
    WorktreePlace {
        request_id: String,
        machine: String,
        path: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        heading: Option<String>,
    },
    /// Removes a worktree that is not the repository's main one, with the sessions in it. Without `force`, one with
    /// changes is left as it is and the result says how many (`changes`). `branch` is deleted with it.
    #[serde(rename = "worktree.remove", rename_all = "camelCase")]
    WorktreeRemove {
        request_id: String,
        machine: String,
        path: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        branch: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        force: Option<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        pushed: Option<Vec<String>>,
    },
    /// Asks which of the worktrees `paths` (1 to 100 absolute paths) have no folder any more
    /// ([`MachineInfo::can_check_worktrees`]): answered with [`CommandResult::gone`].
    #[serde(rename = "worktree.check", rename_all = "camelCase")]
    WorktreeCheck {
        request_id: String,
        machine: String,
        paths: Vec<String>,
    },
    /// Ends the Claude Codes started outside Gasho that have these sessions open (`can_end`).
    #[serde(rename = "session.end", rename_all = "camelCase")]
    SessionEnd {
        request_id: String,
        machine: String,
        session_ids: Vec<String>,
    },
    #[serde(rename = "notification.read")]
    NotificationRead { ids: Vec<String> },
    /// The last year's tokens per day, answered with `token.days`; `token.days.update` follows what changes.
    #[serde(rename = "token.days.get")]
    TokenDaysGet,
    #[serde(rename = "latest.check")]
    LatestCheck,
    #[serde(rename = "hub.update", rename_all = "camelCase")]
    HubUpdate { request_id: String, version: String },
    #[serde(rename = "daemon.update", rename_all = "camelCase")]
    DaemonUpdate {
        request_id: String,
        machine: String,
        version: String,
    },
    #[serde(rename = "defaultAgent.set", rename_all = "camelCase")]
    DefaultAgentSet { request_id: String, agent: String },
    /// Changes what a Senju lets sessions do without asking ([`SenjuInfo::policy`], the trial feature senju):
    /// answered with `server.result`, and every client and gasho-daemon gets `senju` again. An older gasho-hub does
    /// not answer it.
    #[serde(rename = "senju.policy.set", rename_all = "camelCase")]
    SenjuPolicySet {
        request_id: String,
        device: String,
        policy: SenjuPolicy,
    },
    /// Updates a Senju's gasho-senju to `version` ([`LatestVersions::senju`]), when its [`SenjuInfo::update`] says it
    /// can be: answered with `server.result` once gasho-senju began, and how it goes on is told in `senju`
    /// (4rtofl/Gasho.Epic#1979). `device` is [`SenjuInfo::id`].
    #[serde(rename = "senju.update", rename_all = "camelCase")]
    SenjuUpdate {
        request_id: String,
        device: String,
        version: String,
    },
    #[serde(rename = "defaultEffort.set", rename_all = "camelCase")]
    DefaultEffortSet {
        request_id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        effort: Option<String>,
    },
    #[serde(rename = "defaultModel.set", rename_all = "camelCase")]
    DefaultModelSet {
        request_id: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        model: Option<String>,
    },
    /// Changes the kinds of notification the home shows, for every client (`ServerInfo::home_notification_kinds`);
    /// answered with `server.result`, and every client gets the server again.
    #[serde(rename = "homeNotificationKinds.set", rename_all = "camelCase")]
    HomeNotificationKindsSet { request_id: String, kinds: Vec<String> },
    /// Changes the order of the sidebar's items and those hidden in 「その他のツール」, for every client
    /// (`ServerInfo::sidebar_items`, the trial feature sidebar-items); empty `order` and `hidden` put them back as
    /// they were at first. Answered with `server.result`, and every client gets the server again.
    #[serde(rename = "sidebarItems.set", rename_all = "camelCase")]
    SidebarItemsSet {
        request_id: String,
        order: Vec<String>,
        hidden: Vec<String>,
    },
    /// Replaces the whole of what is set of orchestration ([`ServerInfo::orchestration`]); empty, all is as gasho-daemon
    /// has it built in. Answered with `server.result`, and every client gets the server again.
    #[cfg(feature = "canary")]
    #[serde(rename = "orchestration.set", rename_all = "camelCase")]
    OrchestrationSet {
        request_id: String,
        settings: crate::orchestration::settings::Settings,
    },
    /// Answers [`SessionInfo::handoff`], the one of the id `handoff`: `to` goes on in a session of its own, or, with
    /// none, the session stays as it is. Answered once that session has started, with its `sessionId`.
    #[cfg(feature = "canary")]
    #[serde(rename = "session.handoff", rename_all = "camelCase")]
    SessionHandoff {
        request_id: String,
        machine: String,
        session_id: String,
        handoff: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        to: Option<crate::orchestration::settings::ModelRef>,
    },
    /// Answers one of [`SessionInfo::trust_requests`], the one of the id `trust_request`: with `trust`, its folder is
    /// trusted in Claude Code and its subtask starts; without, neither. Answered once it has started, with its
    /// `sessionId`.
    #[cfg(feature = "canary")]
    #[serde(rename = "session.trustFolder", rename_all = "camelCase")]
    SessionTrustFolder {
        request_id: String,
        machine: String,
        session_id: String,
        trust_request: String,
        trust: bool,
    },
    #[serde(rename = "agentDefault.set", rename_all = "camelCase")]
    AgentDefaultSet {
        request_id: String,
        agent: String,
        field: AgentDefaultField,
        #[serde(skip_serializing_if = "Option::is_none")]
        value: Option<String>,
    },
    /// Reads the catalog of plugins again if it is older than 10 minutes, or at once with `refresh`: answered with
    /// `plugin.catalog`, to every screen.
    #[serde(rename = "plugin.catalog.get")]
    PluginCatalogGet {
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        refresh: bool,
    },
    /// Calls a method of a plugin's daemon part on a working server, answered with `plugin.response`. `summary` is what
    /// the operations log records for a `write` method.
    /// With no `machine` (empty), a method of its hub part beside gasho-hub (4rtofl/Gasho.Epic#1176).
    #[serde(rename = "plugin.request", rename_all = "camelCase")]
    PluginRequest {
        request_id: String,
        plugin: String,
        #[serde(skip_serializing_if = "String::is_empty")]
        machine: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        session_id: Option<String>,
        method: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        params: Option<Value>,
        #[serde(skip_serializing_if = "Option::is_none")]
        summary: Option<String>,
    },
    /// The plugin commands are answered with `plugin.result`.
    #[serde(rename = "plugin.enable", rename_all = "camelCase")]
    PluginEnable {
        request_id: String,
        plugin: String,
        enabled: bool,
    },
    /// A plugin's setting that gasho-hub keeps (its scope is "server"); `value` is absent to go back to the default.
    #[serde(rename = "plugin.setting", rename_all = "camelCase")]
    PluginSetting {
        request_id: String,
        plugin: String,
        key: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        value: Option<Value>,
    },
    /// Stores a value shared by the clients of an installed plugin.
    #[serde(rename = "plugin.shared", rename_all = "camelCase")]
    PluginShared {
        request_id: String,
        plugin: String,
        key: String,
        value: Value,
    },
    /// The tree of a view of a plugin's component (plugin API 2), answered with `plugin.view.tree`: of its daemon part on
    /// `machine`, or of its hub part with none. `instance`: the view's id on this app, which gasho-hub keeps apart from
    /// other screens'; `view`: protocol's `PluginViewContext`.
    #[serde(rename = "plugin.view.render", rename_all = "camelCase")]
    PluginViewRender {
        request_id: String,
        plugin: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        machine: Option<String>,
        instance: String,
        view: Value,
    },
    /// What the person did in a view (`event`: protocol's `PluginUiEvent`), answered with `plugin.view.result`; with the
    /// session the view is for.
    #[serde(rename = "plugin.view.event", rename_all = "camelCase")]
    PluginViewEvent {
        request_id: String,
        plugin: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        machine: Option<String>,
        instance: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        session_id: Option<String>,
        event: Value,
    },
    /// What the hub part of a plugin, or its daemon part on `machine`, adds to `place`, a list of Gasho's own, of the
    /// session or the worktree it is of, as a tree: answered with `plugin.view.tree`. `app`: protocol's
    /// `PluginAppContext`.
    #[serde(rename = "plugin.view.contributions", rename_all = "camelCase")]
    PluginViewContributions {
        request_id: String,
        plugin: String,
        place: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        machine: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        session_id: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        worktree: Option<String>,
        app: Value,
    },
    /// What the person did to what a plugin added to `place`: [`Self::PluginViewEvent`] of no view.
    #[serde(rename = "plugin.view.event", rename_all = "camelCase")]
    PluginPlaceEvent {
        request_id: String,
        plugin: String,
        place: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        machine: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        session_id: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        worktree: Option<String>,
        event: Value,
    },
    /// The view is no longer shown.
    #[serde(rename = "plugin.view.close", rename_all = "camelCase")]
    PluginViewClose {
        plugin: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        machine: Option<String>,
        instance: String,
    },
    /// Adds a plugin of the catalog and enables it.
    #[serde(rename = "plugin.install", rename_all = "camelCase")]
    PluginInstall { request_id: String, plugin: String },
    /// Replaces an installed plugin with the catalog's newer version.
    #[serde(rename = "plugin.update", rename_all = "camelCase")]
    PluginUpdate { request_id: String, plugin: String },
    /// Removes a plugin's files (only the link, for one being developed) and the settings gasho-hub keeps for it.
    #[serde(rename = "plugin.remove", rename_all = "camelCase")]
    PluginRemove { request_id: String, plugin: String },
    /// What is asked of a session's browser, each of its own `type`.
    #[cfg(feature = "canary")]
    #[serde(untagged)]
    Browser(browser::Request),
}

/// An API connection's key, sent once to the working server that keeps it: never told by `Debug`, so that no log or
/// error tells it.
#[derive(Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct ApiKey(pub String);

impl std::fmt::Debug for ApiKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ApiKey(…)")
    }
}

/// A conversation named in `transcript.watch`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchedSession {
    pub machine: String,
    pub session_id: String,
}

/// A file sent with an input: its name and its bytes in base64.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InputFile {
    pub name: String,
    pub data: String,
}

/// The answer to one question of an AskUserQuestion: the options chosen, by index, and what was written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct QuestionAnswer {
    pub picked: Vec<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// The permission mode a session goes on in once its plan is approved: auto mode, or asking before each edit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PlanMode {
    Auto,
    Default,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PermissionDecision {
    Allow,
    /// Allows, and from now on what [`PermissionRequestInfo::always`] says.
    Always,
    Deny,
}

/// The messages of gasho-hub this app reads. Any other `type` is [`HubToClient::Unrecognized`], so that a newer
/// gasho-hub does not cut the connection.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "type")]
pub enum HubToClient {
    #[serde(rename = "terminal.opened", rename_all = "camelCase")]
    TerminalOpened {
        request_id: String,
        machine: String,
        terminal: Option<String>,
        error: Option<String>,
    },
    #[serde(rename = "terminal.output")]
    TerminalOutput {
        terminal: String,
        data: String,
        #[serde(default)]
        reset: bool,
    },
    #[serde(rename = "terminal.exit")]
    TerminalExit {
        terminal: String,
        code: Option<i32>,
        error: Option<String>,
    },
    #[serde(rename = "git.graph", rename_all = "camelCase")]
    GitGraph {
        machine: String,
        session_id: String,
        repo: Option<String>,
        graph: Option<GitGraph>,
        error: Option<String>,
    },
    #[serde(rename = "dir", rename_all = "camelCase")]
    Dir {
        machine: String,
        session_id: String,
        path: String,
        dir: Option<DirListing>,
        error: Option<String>,
    },
    #[serde(rename = "file", rename_all = "camelCase")]
    File {
        machine: String,
        session_id: String,
        path: String,
        file: Option<FileContent>,
        error: Option<String>,
    },
    #[serde(rename = "snapshot")]
    Snapshot {
        machines: Vec<MachineInfo>,
        /// gasho-hub answers `{"type":"ping"}` with `{"type":"pong"}` (absent from an older one, which ignores ping).
        #[serde(default)]
        heartbeat: bool,
        #[serde(default, deserialize_with = "null_as_default")]
        notifications: Vec<GashoNotification>,
        /// The latest hook event of each kind.
        #[serde(default, deserialize_with = "null_as_default")]
        events: Vec<MachineHookEvent>,
        /// What gasho-hub was asked to do in the last 48 hours, oldest first.
        #[serde(default, deserialize_with = "null_as_default")]
        operations: Vec<MachineHookEvent>,
        /// By machine id.
        #[serde(default, deserialize_with = "null_as_default")]
        memory: HashMap<String, MachineMemory>,
        /// By machine id.
        #[serde(default, deserialize_with = "null_as_default")]
        usage: HashMap<String, MachineUsage>,
        /// The times of the instructions sent from Gasho in the last 48 hours, oldest first, to a screen that asked
        /// for the latest operations only (absent from an older gasho-hub, whose `operations` hold them).
        #[serde(default, rename = "sentAt")]
        sent_at: Option<Vec<f64>>,
        #[serde(default)]
        server: Option<Box<ServerInfo>>,
        #[serde(default)]
        latest: Option<Box<LatestVersions>>,
        /// The installed plugins (absent from a gasho-hub without plugins).
        #[serde(default, deserialize_with = "null_as_default")]
        plugins: Vec<PluginInfo>,
        /// The catalog of plugins that can be added, as last read.
        #[serde(default)]
        catalog: Option<Box<PluginCatalog>>,
        /// The Senjus (the trial feature senju; absent while it is disabled, and from an older gasho-hub).
        #[serde(default, deserialize_with = "readable_senju")]
        senju: Option<Vec<SenjuInfo>>,
    },
    /// The Senjus, whenever one changes (the trial feature senju).
    #[serde(rename = "senju")]
    Senju {
        #[serde(default, deserialize_with = "readable_list")]
        devices: Vec<SenjuInfo>,
    },
    /// Boxed: a working server's whole state is much larger than the other messages.
    #[serde(rename = "machine")]
    Machine { machine: Box<MachineInfo> },
    /// What changed in a working server's sessions, instead of `machine`: `ids` is every session's id in the list's
    /// order (those not in it are gone), `sessions` those added or changed. `seq` is the machine's `sessions_seq` after it.
    #[serde(rename = "machine.sessions")]
    MachineSessions {
        machine: String,
        seq: u64,
        #[serde(default, deserialize_with = "null_as_default")]
        ids: Vec<String>,
        #[serde(default, deserialize_with = "null_as_default")]
        sessions: Vec<SessionInfo>,
    },
    #[serde(rename = "machine.removed")]
    MachineRemoved { id: String },
    /// A working server removed a worktree, whoever asked for it. It does not say which: `worktree.check` tells.
    #[serde(rename = "worktree.removed")]
    WorktreeRemoved { machine: String },
    /// A working server's memory; absent once it is no longer known.
    #[serde(rename = "machine.memory")]
    MachineMemory {
        machine: String,
        #[serde(default)]
        memory: Option<MachineMemory>,
    },
    /// What gasho-hub knows of a working server's plan usage; absent once the server is removed. Of the account
    /// `agent` and `account` name; of the default Claude Code account without them.
    #[serde(rename = "machine.usage")]
    MachineUsage {
        machine: String,
        #[serde(default)]
        usage: Option<MachineUsage>,
        #[serde(default)]
        agent: Option<String>,
        #[serde(default)]
        account: Option<String>,
    },
    #[serde(rename = "notification")]
    Notification { notification: GashoNotification },
    #[serde(rename = "notification.read")]
    NotificationRead {
        #[serde(default, deserialize_with = "null_as_default")]
        ids: Vec<String>,
    },
    #[serde(rename = "event")]
    Event { event: MachineHookEvent },
    #[serde(rename = "server")]
    Server { server: ServerInfo },
    #[serde(rename = "latest")]
    Latest { latest: LatestVersions },
    #[serde(rename = "pong")]
    Pong,
    /// The answer to `transcript.get`. `start` is the index of `entries[0]`; `total` counts all entries.
    #[serde(rename = "transcript.page", rename_all = "camelCase")]
    TranscriptPage {
        machine: String,
        session_id: String,
        #[serde(default, deserialize_with = "readable_entries")]
        entries: Vec<TranscriptEntry>,
        #[serde(default)]
        start: u64,
        #[serde(default)]
        total: u64,
        #[serde(default)]
        error: Option<String>,
        /// All the turns of the conversation, oldest first: when `transcript.get` asked for them.
        #[serde(default)]
        turns: Option<Vec<TranscriptTurn>>,
    },
    /// A turn of a conversation shown that began, or whose title was made.
    #[serde(rename = "transcript.turn", rename_all = "camelCase")]
    TranscriptTurn {
        machine: String,
        session_id: String,
        turn: TranscriptTurn,
    },
    /// New entries of a session whose transcript this connection asked for.
    #[serde(rename = "transcript.append", rename_all = "camelCase")]
    TranscriptAppend {
        machine: String,
        session_id: String,
        #[serde(default, deserialize_with = "readable_entries")]
        entries: Vec<TranscriptEntry>,
    },
    /// The answer to the commands with a `requestId`.
    #[serde(rename = "command.result", rename_all = "camelCase")]
    CommandResult {
        request_id: String,
        machine: String,
        result: CommandResult,
    },
    /// The answer to `token.days.get`: the last year's tokens per day, by machine id. `reported`: a working server has
    /// told its days (an older gasho-daemon does not).
    #[serde(rename = "token.days")]
    TokenDays {
        #[serde(default, deserialize_with = "null_as_default")]
        days: HashMap<String, Vec<TokenDay>>,
        #[serde(default, deserialize_with = "null_as_default")]
        reported: bool,
    },
    /// The days of a working server whose totals changed.
    #[serde(rename = "token.days.update")]
    TokenDaysUpdate {
        machine: String,
        #[serde(default, deserialize_with = "null_as_default")]
        days: Vec<TokenDay>,
    },
    /// The answer to the commands gasho-hub carries out itself.
    #[serde(rename = "server.result", rename_all = "camelCase")]
    ServerResult { request_id: String, result: CommandResult },
    /// The installed plugins, whenever one of them changes (files, state, settings, its daemon parts).
    #[serde(rename = "plugins")]
    Plugins {
        #[serde(default, deserialize_with = "null_as_default")]
        plugins: Vec<PluginInfo>,
    },
    /// The catalog of plugins, whenever it was read again or is being read.
    #[serde(rename = "plugin.catalog")]
    PluginCatalog { catalog: PluginCatalog },
    /// The answer to the plugin commands.
    #[serde(rename = "plugin.result", rename_all = "camelCase")]
    PluginResult { request_id: String, result: CommandResult },
    /// The answer to `plugin.request`: the method's `result`, or why it failed (`error`).
    #[serde(rename = "plugin.response", rename_all = "camelCase")]
    PluginResponse {
        request_id: String,
        #[serde(default)]
        result: Option<Value>,
        #[serde(default)]
        error: Option<String>,
    },
    /// The tree `plugin.view.render` asked for (protocol's `PluginTree`, in jco's shape), with the revision of its
    /// parts, or why there is none.
    #[serde(rename = "plugin.view.tree", rename_all = "camelCase")]
    PluginViewTree {
        request_id: String,
        #[serde(default)]
        revision: Option<u32>,
        #[serde(default)]
        tree: Option<Value>,
        #[serde(default)]
        error: Option<String>,
    },
    /// How `plugin.view.event` was handled: what to do on the screen (protocol's `PluginScreenAction`, in order), or why
    /// it failed.
    #[serde(rename = "plugin.view.result", rename_all = "camelCase")]
    PluginViewResult {
        request_id: String,
        #[serde(default, deserialize_with = "null_as_default")]
        screen: Vec<Value>,
        #[serde(default)]
        error: Option<String>,
    },
    /// A view to be drawn again: of the daemon part on `machine`, or of the hub part with none.
    #[serde(rename = "plugin.view.invalidate", rename_all = "camelCase")]
    PluginViewInvalidate {
        plugin: String,
        #[serde(default)]
        machine: Option<String>,
        instance: String,
        /// The part no longer has the view (it started again, or is of another version, or its gasho-daemon connected
        /// again). An older gasho-hub does not say.
        #[serde(default)]
        anew: bool,
    },
    /// What a view asks of the screen by itself, not as the answer to what the person did (protocol's
    /// `PluginScreenAction`, in order): of the daemon part on `machine`, or of the hub part with none.
    #[serde(rename = "plugin.view.screen", rename_all = "camelCase")]
    PluginViewScreen {
        plugin: String,
        #[serde(default)]
        machine: Option<String>,
        instance: String,
        #[serde(default, deserialize_with = "null_as_default")]
        actions: Vec<Value>,
    },
    /// A plugin's views and contributions to be read again: its daemon part (on `machine`) or its hub part changed what
    /// they show.
    #[serde(rename = "plugin.view.refresh", rename_all = "camelCase")]
    PluginViewRefresh {
        plugin: String,
        #[serde(default)]
        machine: Option<String>,
    },
    /// A run of an automation, as it was added or as its summary came (where [`MachineInfo::can_reactions`]).
    #[serde(rename = "automationRun")]
    AutomationRun { machine: String, run: Box<AutomationRun> },
    #[cfg(feature = "canary")]
    #[serde(rename = "browser.opened")]
    BrowserOpened(browser::Opened),
    #[cfg(feature = "canary")]
    #[serde(rename = "browser.state")]
    BrowserState(browser::State),
    #[cfg(feature = "canary")]
    #[serde(rename = "browser.frame")]
    BrowserFrame(browser::Frame),
    #[cfg(feature = "canary")]
    #[serde(rename = "browser.focus")]
    BrowserFocus(browser::Focus),
    #[cfg(feature = "canary")]
    #[serde(rename = "browser.cursor")]
    BrowserCursor(browser::cursor::Cursor),
    #[cfg(feature = "canary")]
    #[serde(rename = "browser.select")]
    BrowserSelect(browser::Select),
    #[cfg(feature = "canary")]
    #[serde(rename = "browser.closed")]
    BrowserClosed(browser::Closed),
    #[cfg(feature = "canary")]
    #[serde(rename = "browser.refused")]
    BrowserRefused(browser::Refused),
    #[cfg(feature = "canary")]
    #[serde(rename = "browser.selection")]
    BrowserSelection(browser::Selection),
    #[cfg(feature = "canary")]
    #[serde(rename = "browser.element")]
    BrowserElement(browser::Found),
    #[cfg(feature = "canary")]
    #[serde(rename = "browser.console")]
    BrowserConsole(browser::console::Read),
    #[cfg(feature = "canary")]
    #[serde(rename = "browser.ports")]
    BrowserPorts(browser::Ports),
    #[cfg(feature = "canary")]
    #[serde(rename = "browser.data.cleared")]
    BrowserDataCleared(browser::DataCleared),
    /// What gasho-daemon read of the hardware of the working server watched ([`ClientToHub::MonitorWatch`]). Without
    /// `sample`, none comes any more.
    #[cfg(feature = "canary")]
    #[serde(rename = "machine.monitor")]
    MachineMonitor {
        machine: String,
        #[serde(default, deserialize_with = "readable_option")]
        sample: Option<Box<crate::monitor::MonitorSample>>,
    },
    /// A tool of a working server as it is now, as it is installed or logged in to (4rtofl/Gasho.Epic#2163).
    #[serde(rename = "setup.tool")]
    SetupTool { machine: String, tool: Box<SetupTool> },
    #[serde(other)]
    Unrecognized,
}

#[cfg(feature = "canary")]
impl HubToClient {
    /// Whether it is of a view on a session's browser.
    pub fn is_browser(&self) -> bool {
        matches!(
            self,
            Self::BrowserOpened(_)
                | Self::BrowserState(_)
                | Self::BrowserFrame(_)
                | Self::BrowserFocus(_)
                | Self::BrowserCursor(_)
                | Self::BrowserSelect(_)
                | Self::BrowserClosed(_)
                | Self::BrowserRefused(_)
                | Self::BrowserSelection(_)
                | Self::BrowserElement(_)
                | Self::BrowserConsole(_)
                | Self::BrowserPorts(_)
                | Self::BrowserDataCleared(_)
        )
    }
}

/// The machine a program of Gasho runs on (`MachineHost`): what runs on the same one is shown in one row
/// (4rtofl/Gasho.Epic#2165).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MachineHost {
    /// The same for what runs on the same machine as the same person, and no other's: random, and nothing of the machine
    /// can be read from it. Absent when it could not be kept.
    #[serde(default, deserialize_with = "empty_as_none")]
    pub mark: Option<String>,
    /// "macos", "linux" or "windows".
    #[serde(default)]
    pub os: Option<String>,
    /// What a Linux calls itself ("Ubuntu").
    #[serde(default, deserialize_with = "empty_as_none")]
    pub os_name: Option<String>,
}

/// A working server (gasho-daemon) gasho-hub knows.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MachineInfo {
    pub id: String,
    pub name: String,
    pub connected: bool,
    #[serde(default)]
    pub sessions: Vec<SessionInfo>,
    /// Counts the lists of `sessions` gasho-hub took: one more with each `machine.sessions`. Absent from an older
    /// gasho-hub, which sends none.
    #[serde(default)]
    pub sessions_seq: Option<u64>,
    /// Whether sessions can be started on it (`session.launch`).
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_launch: bool,
    /// Folders a session can be started in, which Claude Code already trusts.
    #[serde(default, deserialize_with = "null_as_default")]
    pub folders: Vec<String>,
    /// Whether it lists a folder's past conversations and opens one again (`session.history`, `session.resume`).
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_resume: bool,
    #[serde(default)]
    pub daemon_version: Option<String>,
    /// The machine it runs on, as it last told, also while it is offline. Absent from an older gasho-daemon or gasho-hub.
    #[serde(default, deserialize_with = "readable_option")]
    pub host: Option<MachineHost>,
    /// The plugin API its gasho-daemon serves plugins (`MachineInfo.pluginApi`). Absent from an older one.
    #[serde(default)]
    pub plugin_api: Option<String>,
    /// The plugin API 2 its gasho-daemon runs components for ("2.2"). Absent from one that runs none.
    #[serde(default)]
    pub wasm_api: Option<String>,
    #[serde(default)]
    pub update: Option<UpdateInfo>,
    /// The repositories registered with it, whose worktrees the sidebar lists also without sessions. None from an
    /// older gasho-daemon, which cannot register any (gasho-web's `repos === undefined`).
    #[serde(default)]
    pub repos: Option<Vec<RegisteredRepo>>,
    /// The repositories of the folders Claude Code trusts there and of its sessions' folders, offered to register.
    #[serde(default)]
    pub folder_repos: Option<Vec<FolderRepo>>,
    /// The names given to its worktrees, by the worktree's top folder.
    #[serde(default, deserialize_with = "null_as_default")]
    pub worktree_names: HashMap<String, String>,
    /// The id of the heading (`ServerInfo::headings`) each worktree was put under, by the worktree's top folder.
    #[serde(default, deserialize_with = "null_as_default")]
    pub worktree_headings: HashMap<String, String>,
    /// Models as Claude Code's /model picker names them on it.
    #[serde(default, deserialize_with = "null_as_default")]
    pub models: Vec<ModelOption>,
    /// When gasho-daemon read `models` from the picker, in ms since the epoch.
    #[serde(default)]
    pub models_at: Option<f64>,
    /// The models Claude Code offers the default account, from its initialize reply (4rtofl/Gasho.Epic#1159): a new
    /// session's. Absent from an older gasho-daemon, and where it could not read them or
    /// the trial feature `MODEL_CATALOG` is not Gasho's.
    #[serde(default)]
    pub model_catalog: Option<Vec<CatalogModel>>,
    #[serde(default)]
    pub claude_subscription_type: Option<String>,
    /// What gasho-daemon can switch or carry with an input ("model", "effort", "ultracode", "fast", "files", "plan",
    /// "goal", "orchestration", "simplify", "gasshoMode").
    #[serde(default, deserialize_with = "null_as_default")]
    pub features: Vec<String>,
    /// Whether it ends the Claude Codes started outside Gasho (`session.end`).
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_end: bool,
    /// Whether it takes back an input waiting (`session.cancelInput`).
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_cancel_input: bool,
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_terminal: bool,
    /// Whether it opens a session's browser (the messages of [`crate::browser`]). Absent from an older one.
    #[cfg(feature = "canary")]
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_browser: bool,
    /// Whether gasho-daemon takes `session.launch`'s `browser`: an older one refuses a launch that has it. Absent from
    /// an older one.
    #[cfg(feature = "canary")]
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_launch_browser: bool,
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_remove_worktree: bool,
    /// Whether it answers `worktree.check`.
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_check_worktrees: bool,
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_list_skills: bool,
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_read_usage: bool,
    /// The agents found on it, by name ("claude", "codex", "antigravity"). Absent from a gasho-daemon that does not look for them:
    /// there, only Claude Code runs.
    #[serde(default, deserialize_with = "null_as_default")]
    pub agents: HashMap<String, AgentInfo>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_manage_accounts: bool,
    pub accounts: Option<Box<MachineAccounts>>,
    /// Whether a Claude Code session can be started with a chosen account (`session.launch`'s `account`). Only while
    /// gasho-daemon's trial feature `session-accounts` is on.
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_pick_account: bool,
    /// The same for Codex (trial feature `codex-account-servers`).
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_pick_codex_account: bool,
    /// Whether it answers Antigravity's `account.*` and tells its accounts (`accounts.antigravity`). Absent from an
    /// older gasho-daemon.
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_manage_antigravity_accounts: bool,
    /// Whether an Antigravity session can be started with a chosen account.
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_pick_antigravity_account: bool,
    /// Whether it answers `account.api.add`.
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_add_api_account: bool,
    /// Whether `usage.get` reads the usage of any account of Claude Code and Codex.
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_read_account_usage: bool,
    /// …and of Antigravity's (`agent` antigravity). Absent from an older gasho-daemon.
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_read_antigravity_usage: bool,
    /// Whether it switches a running session of Claude Code to another account (`session.switchAccount`). Only while
    /// gasho-daemon's trial feature session-account-switch is on.
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_switch_account: bool,
    /// Whether it pins a session's tab and unpins it (`session.pin`).
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_pin_sessions: bool,
    /// The profiles it starts sessions with (`session.launch`'s `profile`). Absent from a gasho-daemon that starts none.
    #[serde(default, deserialize_with = "null_as_default")]
    pub profiles: Vec<SessionProfile>,
    /// ms since the epoch.
    #[serde(default)]
    pub last_seen: Option<f64>,
    /// Whether gasho-daemon answers `automation.set` and `automation.runs`.
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_automations: bool,
    /// Whether gasho-daemon answers `automation.create`, `.edit`, `.remove`, `.run` and `.chat`, and tells the runs
    /// as they come (`automationRun`): the screens show its automations as Reactions (reactions).
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_reactions: bool,
    /// Its automations, in the order they were added: absent until its gasho-daemon tells them, and from an older one.
    #[serde(default, deserialize_with = "crate::automation::readable")]
    pub automations: Option<Vec<Automation>>,
    /// Whether gasho-daemon keeps messages to send at a time (`schedule.create`, `.edit`, `.cancel`): while the trial
    /// feature scheduled-messages is enabled for it.
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_schedule_messages: bool,
    /// Whether gasho-daemon reads GitHub's issues and pull requests with its `gh` (`github.refs`): while the trial feature
    /// `GITHUB_REF_CARDS` is enabled for it. Absent from an older one.
    #[serde(default, rename = "canReadGitHubRefs", deserialize_with = "null_as_default")]
    pub can_read_github_refs: bool,
    /// Whether gasho-daemon takes `session.launch`'s `tables` (4rtofl/Gasho.Daemon#352): an older one refuses a launch
    /// that has it. Absent from an older one.
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_launch_tables: bool,
    /// Whether gasho-daemon takes `session.launch`'s `g2rusl` (4rtofl/Gasho.Daemon#410): an older one refuses a launch
    /// that has it. Absent from an older one.
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_launch_g2rusl: bool,
    /// Whether gasho-daemon installs the agents, Git and the GitHub CLI and logs in to them (`setup.*`,
    /// 4rtofl/Gasho.Epic#2163). Absent from an older one.
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_set_up_tools: bool,
    /// Whether gasho-daemon takes `file.get`'s `encoding` (4rtofl/Gasho.Daemon#376). Absent from an older one.
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_read_file_encodings: bool,
    /// Whether gasho-daemon takes `session.launch`'s `orchestration` (4rtofl/Gasho.Daemon#500). Absent from an older one.
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_launch_orchestration: bool,
    /// Whether gasho-daemon takes `session.launch`'s `model` of an agent besides Claude Code, by the id its list gives it
    /// ([`AgentInfo::models`]; 4rtofl/Gasho.Daemon#499). Absent from an older one, which takes Claude Code's alone.
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_launch_agent_model: bool,
    /// What gasho-daemon has built in of orchestration: one that says it takes what is set of it
    /// ([`ServerInfo::orchestration`]; 4rtofl/Gasho.Daemon#507). Absent from an older one.
    #[cfg(feature = "canary")]
    #[serde(default)]
    pub orchestration_defaults: Option<crate::orchestration::settings::Defaults>,
    /// Whether its hardware can be watched ([`ClientToHub::MonitorWatch`]; 4rtofl/Gasho.Daemon#639). Absent from an older
    /// gasho-daemon, from an older gasho-hub, and from any while it is not connected.
    #[cfg(feature = "canary")]
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_monitor: bool,
    /// The messages to be sent at a time and those that could not be sent, the earliest made first.
    #[serde(default, deserialize_with = "null_as_default")]
    pub scheduled_messages: Vec<ScheduledMessage>,
}

/// A message gasho-daemon sends to a session at a time (4rtofl/Gasho.Epic#849): at `send_at` it is sent as `gasho-daemon
/// session send` sends one, and leaves the list. One that could not be sent stays, failed with why (`error`), until it
/// is cancelled.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduledMessage {
    pub id: String,
    pub session_id: String,
    pub text: String,
    /// When it is sent: ms since the epoch.
    pub send_at: f64,
    #[serde(default)]
    pub created_at: f64,
    /// "waiting" or "failed".
    pub state: String,
    #[serde(default, deserialize_with = "empty_as_none")]
    pub error: Option<String>,
}

impl ScheduledMessage {
    pub fn failed(&self) -> bool {
        self.state == "failed"
    }
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct MachineAccounts {
    pub claude: Option<AgentAccounts>,
    pub codex: Option<AgentAccounts>,
    /// Where [`MachineInfo::can_manage_antigravity_accounts`]: its "home" is the login of ~/.gemini.
    #[serde(default)]
    pub antigravity: Option<AgentAccounts>,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct AgentAccounts {
    pub accounts: Vec<AgentAccount>,
    pub login: Option<AccountLogin>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct AgentAccount {
    pub id: String,
    pub status: String,
    pub email: Option<String>,
    pub plan: Option<String>,
    #[serde(rename = "default")]
    pub is_default: bool,
    /// An API connection's (4rtofl/Gasho.Epic#715), an account of Claude Code only: what it is called and the model it
    /// runs. It has no email nor plan, and is never the default; its URL and key stay on the working server.
    #[serde(default)]
    pub api: Option<ApiConnection>,
    /// The models Claude Code offers this account (4rtofl/Gasho.Epic#1159), of an account of Claude Code: absent where
    /// gasho-daemon has not read them.
    #[serde(default, rename = "modelCatalog")]
    pub model_catalog: Option<Vec<CatalogModel>>,
    /// An account of Claude Code (not an API connection's) is in the Cyber Verification Program (4rtofl/Gasho.Epic#1069):
    /// its sessions are, until Claude Code says otherwise ([`SessionInfo::cvp`]). gasho-daemon tells it by the models
    /// Claude Code offers the account (4rtofl/Gasho.Epic#1442), where an older one keeps what a person set. Absent from
    /// one older still.
    #[serde(default)]
    pub cvp: Option<bool>,
}

/// A model Claude Code offers an account: one of its initialize reply's `models` (4rtofl/Gasho.Epic#1159).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogModel {
    /// What `--model` and `/model` take: an alias ("default", "opus") or a model ID ("claude-mythos-5-2"). Sent as the
    /// session's model only where the trial feature `MODEL_CATALOG` is Gasho's, since an
    /// older gasho-daemon takes none but the five aliases.
    pub value: String,
    /// The model ID it runs on ("claude-opus-5-5").
    #[serde(default)]
    pub resolved_model: Option<String>,
    /// Claude Code's name: "Opus 5.5", "Mythos 5.2"; for "default", "Default (recommended)".
    #[serde(default)]
    pub display_name: String,
    #[serde(default)]
    pub description: Option<String>,
    /// Claude Code lists it among the other models (claude.ai's 「その他のモデル」).
    #[serde(default, deserialize_with = "null_as_default")]
    pub overflow: bool,
    /// Its effort levels, lowest first; absent where it takes none.
    #[serde(default)]
    pub effort_levels: Option<Vec<String>>,
    /// It has Claude Code's Fast.
    #[serde(default)]
    pub fast: Option<bool>,
}

/// Whether a session runs in the Cyber Verification Program ([`SessionInfo::cvp`]).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct SessionCvp {
    pub enabled: bool,
    /// Its tier, as Claude Code said it when the API refused a request: known only then.
    #[serde(default)]
    pub tier: Option<String>,
    /// Where it was known from: "account" (the account is in it, [`AgentAccount::cvp`]) or "refusal" (what Claude
    /// Code wrote of a refusal, which comes before the account's).
    #[serde(default)]
    pub source: String,
}

/// What an API connection is called and the model it runs ([`AgentAccount::api`]).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ApiConnection {
    pub name: String,
    pub model: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountLogin {
    pub login_id: String,
    pub url: String,
    pub user_code: Option<String>,
    pub needs_code: bool,
    pub error: Option<String>,
}

/// An agent installed on a working server.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentInfo {
    /// "available", "loginRequired" or "unknown".
    #[serde(default)]
    pub status: String,
    /// The agent's own version, when gasho-daemon tells it.
    #[serde(default)]
    pub version: Option<String>,
    /// gasho-daemon starts sessions of this agent. Absent from one that only reports the agent.
    #[serde(default)]
    pub can_launch: bool,
    /// What its sessions can do ("model", "effort", "ultracode", "fast", "files", "fork", "background", "skills",
    /// "shell", "plan", "goal", "orchestration", "simplify", "gasshoMode").
    /// Absent from a gasho-daemon that does not tell.
    #[serde(default)]
    pub operations: Option<Vec<String>>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub models: Vec<AgentModel>,
}

/// A model of an agent's list ([`AgentInfo::models`]).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentModel {
    pub id: String,
    pub name: String,
    /// The effort levels it can be switched to, as the agent names them, lowest first.
    pub efforts: Vec<String>,
    /// The one it takes when none is given.
    #[serde(default)]
    pub default_effort: Option<String>,
    /// It has Codex's Fast (`session.input`'s `fast`).
    #[serde(default, deserialize_with = "null_as_default")]
    pub fast: bool,
}

/// Claude Code's name for the agent of a session that names none.
pub const CLAUDE: &str = "claude";

pub const CODEX: &str = "codex";

pub const ANTIGRAVITY: &str = "antigravity";

/// Qwen Code (`qwen --acp`): Gasho Canary's alone (the trial feature qwen-code), though gasho-daemon tells of it
/// wherever it finds it.
pub const QWEN: &str = "qwen";

impl MachineInfo {
    /// Whether the lists and notifications show `session` of this working server ([`SessionInfo::is_listed`]): a
    /// Reaction's conversation is also told by the Reaction's `chatSessionId`, which gasho-daemon may tell before the
    /// session has its `automationId` (as gasho-web's, 4rtofl/Gasho.Epic#823).
    pub fn lists(&self, session: &SessionInfo) -> bool {
        session.is_listed()
            && !(self.automations.iter().flatten())
                .any(|a| a.chat_session_id.as_deref() == Some(session.session_id.as_str()))
    }

    pub fn agent_accounts(&self, agent: &str) -> Option<&AgentAccounts> {
        let accounts = self.accounts.as_deref()?;
        match agent {
            CLAUDE => accounts.claude.as_ref(),
            CODEX => accounts.codex.as_ref(),
            ANTIGRAVITY => accounts.antigravity.as_ref(),
            _ => None,
        }
    }

    /// Whether a session of `agent` can be started here with a chosen account.
    pub fn can_pick(&self, agent: &str) -> bool {
        match agent {
            CLAUDE => self.can_pick_account,
            CODEX => self.can_pick_codex_account,
            ANTIGRAVITY => self.can_pick_antigravity_account,
            _ => false,
        }
    }

    /// The id of the account the session runs with: one that names none runs with its agent's default.
    pub fn account_of<'a>(&'a self, session: &'a SessionInfo) -> Option<&'a str> {
        session.account.as_deref().or_else(|| {
            self.agent_accounts(session.agent())?
                .accounts
                .iter()
                .find(|a| a.is_default)
                .map(|a| a.id.as_str())
        })
    }

    /// The account the session runs with, when it is not its agent's default.
    /// The models Claude Code offers `session`'s account ([`CatalogModel`]): that account's where it runs on another
    /// than the default, else the working server's; none where they were not read, or are none.
    pub fn model_catalog_for(&self, session: &SessionInfo) -> Option<&[CatalogModel]> {
        let catalog = match self.session_account(session) {
            Some(account) => account.model_catalog.as_deref(),
            None => self.model_catalog.as_deref(),
        };
        catalog.filter(|c| !c.is_empty())
    }

    pub fn session_account(&self, session: &SessionInfo) -> Option<&AgentAccount> {
        let id = session.account.as_deref()?;
        self.agent_accounts(session.agent())?
            .accounts
            .iter()
            .find(|a| a.id == id && !a.is_default)
    }

    /// Whether a session of `agent` can do `operation`. A gasho-daemon that does not list what its agents can do
    /// runs only Claude Code, which can do all of it.
    pub fn can_do(&self, agent: &str, operation: &str) -> bool {
        match self.agents.get(agent).and_then(|a| a.operations.as_ref()) {
            Some(operations) => operations.iter().any(|o| o == operation),
            None => agent == CLAUDE,
        }
    }
}

/// A repository registered with a working server.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisteredRepo {
    /// Its folder, as [`SessionWorktree::repo`] names it.
    pub path: String,
    #[serde(default)]
    pub github: Option<GitHubRepo>,
    /// As `git worktree list` gives them, the main one first.
    #[serde(default, deserialize_with = "null_as_default")]
    pub worktrees: Vec<RepoWorktree>,
    /// Why its worktrees could not be read.
    #[serde(default)]
    pub error: Option<String>,
}

/// A repository a working server offers to register.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderRepo {
    pub path: String,
    /// The main one too.
    #[serde(default)]
    pub worktree_count: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepoWorktree {
    pub path: String,
    /// Absent when HEAD is detached.
    #[serde(default)]
    pub branch: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelOption {
    pub id: String,
    #[serde(default)]
    pub name: String,
}

/// The git worktree a session's folder is in. Older gasho-daemons do not tell it.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionWorktree {
    /// The worktree's top folder.
    pub path: String,
    /// The folder of the repository's main worktree, which its worktrees share.
    #[serde(default)]
    pub repo: String,
    /// Absent when HEAD is detached.
    #[serde(default)]
    pub branch: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitHubRepo {
    pub owner: String,
    pub name: String,
    #[serde(default)]
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitGraph {
    pub root: String,
    pub head: Option<String>,
    pub head_hash: Option<String>,
    pub branches: Vec<GitBranch>,
    pub commits: Vec<GitCommit>,
    pub truncated: bool,
    pub changes: Option<GitChanges>,
    pub github: Option<GitHubRepo>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct GitChanges {
    pub staged: u64,
    pub unstaged: u64,
    pub untracked: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitBranch {
    pub name: String,
    pub remote: bool,
    pub hash: String,
    pub upstream: Option<String>,
    pub ahead: Option<u64>,
    pub behind: Option<u64>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub upstream_gone: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct GitCommit {
    pub hash: String,
    pub parents: Vec<String>,
    pub subject: String,
    pub author: String,
    pub at: f64,
    pub refs: Vec<GitRef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct GitRef {
    pub name: String,
    pub kind: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SessionRepo {
    pub path: String,
    pub branch: Option<String>,
    pub github: Option<GitHubRepo>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DirListing {
    pub path: String,
    pub entries: Vec<DirEntry>,
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DirEntry {
    pub name: String,
    pub kind: String,
    pub size: Option<u64>,
    pub mtime: Option<f64>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub link: bool,
    #[serde(default, deserialize_with = "null_as_default")]
    pub outside: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileContent {
    pub path: String,
    pub size: u64,
    pub mtime: f64,
    pub hash: Option<String>,
    pub text: Option<String>,
    /// The name of the encoding `text` was read in, when `file.get` asked for one.
    pub encoding: Option<String>,
    pub image: Option<FileImage>,
    /// An image not every screen draws (a TIFF, a HEIC), of which the rest is told as of any file: [`Self::binary`], or
    /// over 1 MB [`Self::too_large`]. Gasho, which draws neither, does not keep it.
    #[cfg_attr(not(feature = "canary"), serde(skip))]
    pub other_image: Option<FileImage>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub binary: bool,
    #[serde(default, deserialize_with = "null_as_default")]
    pub too_large: bool,
    pub writable: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct FileImage {
    pub mime: String,
    pub data: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct FileStamp {
    pub hash: String,
    pub size: u64,
    pub mtime: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrLink {
    pub number: u64,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub repository: String,
}

/// Tokens as Claude Code records them for each reply.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TokenUsage {
    pub input: u64,
    pub output: u64,
    pub cache_write: u64,
    pub cache_read: u64,
}

/// The context window, as Claude Code's status line last reported it.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ContextWindow {
    pub used: u64,
    pub size: u64,
    /// 0-100.
    pub percent: f64,
    /// ms since the epoch, the working server's clock.
    pub at: f64,
}

/// The Claude.ai plan's usage limits, as of the session's latest reply.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanLimits {
    #[serde(default)]
    pub five_hour: Option<UsageWindow>,
    #[serde(default)]
    pub seven_day: Option<UsageWindow>,
    #[serde(default)]
    pub at: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UsageWindow {
    /// 0-100.
    pub percent: f64,
    /// ms since the epoch.
    pub resets_at: f64,
}

/// A usage limit of the plan Codex uses.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CodexLimitWindow {
    /// 0-100.
    pub percent: f64,
    /// The window's length in minutes (300: 5 hours, 10080: a week), when Codex tells it.
    pub minutes: Option<f64>,
    /// ms since the epoch, when Codex tells it.
    pub resets_at: Option<f64>,
}

/// The usage limits of the ChatGPT plan Codex uses. The windows depend on the plan: the free plan has a single one of
/// 30 days.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CodexLimits {
    pub primary: Option<CodexLimitWindow>,
    pub secondary: Option<CodexLimitWindow>,
    /// The plan as Codex names it ("free", "plus", "pro", …).
    pub plan: Option<String>,
    /// ms since the epoch, the working server's clock.
    pub at: f64,
}

/// An input sent but not typed into Claude Code yet ([`SessionInfo::queued_inputs`]).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WaitingInput {
    /// What `session.cancelInput` takes.
    pub id: String,
    /// What was sent, its first 500 characters.
    #[serde(default)]
    pub text: String,
    /// The names of the files sent with it.
    #[serde(default, deserialize_with = "null_as_default")]
    pub files: Vec<String>,
    /// Typed once the session's work is done, as an instruction of its own. `false`: typed into the work going on
    /// once Claude Code can take it (after a confirmation is answered), as more of that work.
    #[serde(default, deserialize_with = "null_as_default")]
    pub next: bool,
}

/// Work Claude Code runs in the background for a session.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackgroundTask {
    pub id: String,
    /// "shell", "monitor", "agent" or "workflow".
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub command: Option<String>,
    #[serde(default)]
    pub started_at: Option<f64>,
}

/// What an agent waits for before it goes on by itself ([`SessionInfo::awaiting`]), as `gasho-daemon session wait` was
/// told.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct SessionAwaiting {
    /// What the agent waits for (`--for`).
    #[serde(rename = "for")]
    pub waits_for: String,
    /// What it does once that ends (`--then`).
    pub then: String,
    /// When it said so (ms).
    #[serde(default)]
    pub at: f64,
}

/// The session whose Claude Code started a session with `gasho-daemon session launch`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionParent {
    pub session_id: String,
    /// The parent's folder when it started the session.
    pub cwd: String,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GashoNotification {
    pub id: String,
    pub machine: String,
    pub session_id: String,
    #[serde(default)]
    pub at: f64,
    /// "done", "permission", "idle" or "error".
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub body: Option<String>,
    /// The plugin that said its title and body.
    #[serde(default)]
    pub plugin: Option<String>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub read: bool,
}

/// A hook event of a session on a working server.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MachineHookEvent {
    pub machine: String,
    pub session_id: String,
    pub event: String,
    #[serde(default)]
    pub at: f64,
    #[serde(default)]
    pub cwd: Option<String>,
    #[serde(default)]
    pub tool_name: Option<String>,
    #[serde(default)]
    pub notification_type: Option<String>,
    #[serde(default)]
    pub summary: Option<String>,
    /// Sent by Claude Code by itself, not for something the user typed.
    #[serde(default, deserialize_with = "null_as_default")]
    pub automatic: bool,
}

/// The tokens a working server's sessions started from Gasho used on a day: the day (YYYY-MM-DD, Japan Standard Time)
/// and the tokens, as gasho-hub sends it (`[day, tokens]`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct TokenDay(pub String, pub u64);

/// A working server's memory as a whole, in bytes.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MachineMemory {
    pub total: f64,
    pub used: f64,
}

/// What gasho-hub knows of a working server's plan usage.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MachineUsage {
    #[serde(default)]
    pub usage: Option<PlanUsage>,
    /// Codex's limits, for a `machine.usage` of Codex.
    #[serde(default)]
    pub codex: Option<CodexLimits>,
    /// Antigravity's limits, for a `machine.usage` of Antigravity.
    #[serde(default)]
    pub antigravity: Option<AntigravityUsage>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub reading: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanUsage {
    #[serde(default)]
    pub at: f64,
    /// The account they were read with; absent from an older gasho-daemon, which reads the default one's.
    #[serde(default)]
    pub account: Option<String>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub available: bool,
    #[serde(default)]
    pub five_hour: Option<PlanUsageWindow>,
    #[serde(default)]
    pub seven_day: Option<PlanUsageWindow>,
    #[serde(default)]
    pub seven_day_sonnet: Option<PlanUsageWindow>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub models: Vec<ModelUsageWindow>,
}

/// The usage limits of an account of Antigravity, as gasho-daemon read them with `agy usage --json`: each group of models
/// has limits of its own. No group when agy could not tell them (not installed, or not logged in).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AntigravityUsage {
    /// ms since the epoch, the working server's clock.
    #[serde(default)]
    pub at: f64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub groups: Vec<AntigravityUsageGroup>,
}

/// A group of Antigravity's models, which share a 5-hour limit and a weekly one.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AntigravityUsageGroup {
    /// As agy names it ("Gemini Models").
    #[serde(default)]
    pub name: String,
    /// The names of its models, as agy names them (those of [`AgentInfo::models`]).
    #[serde(default, deserialize_with = "null_as_default")]
    pub models: Vec<String>,
    #[serde(default)]
    pub five_hour: Option<PlanUsageWindow>,
    #[serde(default)]
    pub weekly: Option<PlanUsageWindow>,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanUsageWindow {
    #[serde(default)]
    pub percent: f64,
    #[serde(default)]
    pub resets_at: Option<f64>,
}

/// The weekly limit of a single model, named as Claude.ai names it.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelUsageWindow {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub percent: f64,
    #[serde(default)]
    pub resets_at: Option<f64>,
}

/// gasho-hub itself.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerInfo {
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub commit: Option<String>,
    #[serde(default)]
    pub plugin_api: Option<String>,
    /// The plugin API 2 it relays the views of ("2.2"). Absent from one that knows up to 2.1.
    #[serde(default)]
    pub wasm_api: Option<String>,
    #[serde(default)]
    pub web: Option<String>,
    /// The machine it runs on: a working server whose `host` has the same mark is on it. Absent from an older one.
    #[serde(default, deserialize_with = "readable_option")]
    pub host: Option<MachineHost>,
    #[serde(default)]
    pub update: Option<UpdateInfo>,
    #[serde(default)]
    pub default_agent: Option<String>,
    #[serde(default)]
    pub default_effort: Option<String>,
    #[serde(default)]
    pub default_model: Option<String>,
    /// Absent from a gasho-hub that does not store these defaults.
    #[serde(default)]
    pub agent_defaults: Option<HashMap<String, AgentDefault>>,
    /// Its writes to its database (hub.db) fail. Absent while they work, and from an older gasho-hub.
    #[serde(default)]
    pub db_write_failed: Option<DbWriteFailure>,
    /// The headings the sidebar's worktrees are put under by hand, in their order, the same for every client. Absent
    /// from an older gasho-hub, which keeps none.
    #[serde(default)]
    pub headings: Option<Vec<WorktreeHeading>>,
    /// The kinds of notification the home lists and the count beside 「ホーム」 counts, the same for every client.
    /// Notifications of the other kinds are still kept and read as before. Absent from an older gasho-hub: all.
    #[serde(default)]
    pub home_notification_kinds: Option<Vec<String>>,
    /// The order of the sidebar's items and those hidden in 「その他のツール」, the same for every client (the trial
    /// feature sidebar-items). Absent until they are first set and once they are put back as they were at first,
    /// as from an older gasho-hub, which keeps none; while the trial feature is on, gasho-hub keeps them, and absent is
    /// the first order, none hidden.
    #[serde(default)]
    pub sidebar_items: Option<SidebarItems>,
    /// What is set of orchestration, the same for every client (the trial feature orchestration, Gasho Canary's):
    /// empty while nothing is. Absent from an older gasho-hub, which keeps none (4rtofl/Gasho.Hub#416).
    #[cfg(feature = "canary")]
    #[serde(default)]
    pub orchestration: Option<Box<crate::orchestration::settings::Settings>>,
}

/// How the sidebar's items are set (`sidebar_items`), by their ids (`home`, `devices`, `plugins`,
/// `automations`, `beta`, `plugin:<plugin>:<item>`): 「設定」 and 「その他のツール」 are none of them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct SidebarItems {
    /// Their order. Those not in it go after the one before them in the order they are in at first; those in it that
    /// this app does not show (other screens' plugins) are kept in it.
    #[serde(default)]
    pub order: Vec<String>,
    /// Those hidden in 「その他のツール」: only plugins' (`plugin:`).
    #[serde(default)]
    pub hidden: Vec<String>,
}

/// A heading of the sidebar's worktrees, grouped by hand.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct WorktreeHeading {
    /// Stays the same when it is renamed: the order of its worktrees and whether it is folded are kept by it.
    pub id: String,
    /// 1 to [`MAX_HEADING_TITLE`] characters, without spaces before and after.
    pub title: String,
}

/// How long a heading's name may be, in UTF-16 units as gasho-hub counts it.
pub const MAX_HEADING_TITLE: usize = 80;

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct AgentDefault {
    pub model: Option<String>,
    pub effort: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum AgentDefaultField {
    Model,
    Effort,
}

/// How the writes of gasho-hub to its database fail.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DbWriteFailure {
    /// When they began to fail (ms since the epoch).
    #[serde(default)]
    pub since: f64,
    /// When one last failed (ms since the epoch).
    #[serde(default)]
    pub at: f64,
    /// The database's error.
    #[serde(default)]
    pub error: String,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub can_update: bool,
    pub reason: Option<String>,
    pub command: Option<String>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub installed: Vec<String>,
    pub previous: Option<String>,
    pub progress: Option<UpdateProgress>,
    pub failed: Option<UpdateFailure>,
    pub rolled_back: Option<UpdateRollback>,
    pub trial_ms: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct UpdateProgress {
    pub version: String,
    pub step: String,
    pub at: f64,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct UpdateFailure {
    pub version: String,
    pub error: String,
    pub at: f64,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct UpdateRollback {
    pub from: String,
    pub to: String,
    pub error: Option<String>,
    pub at: f64,
}

/// The latest published versions, as gasho-hub last looked them up.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LatestVersions {
    #[serde(default)]
    pub daemon: Option<String>,
    #[serde(default)]
    pub hub: Option<String>,
    /// The latest gasho-senju (https://gasho.4rtofl.org/senju/latest.json), for updating the Senjus from Gasho
    /// (`senju.update`, 4rtofl/Gasho.Epic#1979). Absent from an older gasho-hub, which does not look it up.
    #[serde(default)]
    pub senju: Option<String>,
    #[serde(default)]
    pub hub_error: Option<String>,
    #[serde(default)]
    pub checked_at: Option<f64>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub checking: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionWork {
    /// ms since the epoch, on gasho-hub's clock.
    pub started_at: f64,
    /// The session's output token count when this work began.
    #[serde(default)]
    pub output_tokens: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionInfo {
    pub session_id: String,
    /// Absent means Claude Code.
    #[serde(default)]
    pub agent: Option<String>,
    /// OS process id of an outside-started session when gasho-daemon knows it (`can_end` target).
    #[serde(default)]
    pub pid: Option<u32>,
    pub cwd: String,
    #[serde(default)]
    pub terminal: Option<String>,
    #[serde(default)]
    pub bridge_session_id: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    /// Generated by Claude Code (`ai-title` in the transcript).
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub status: SessionStatus,
    #[serde(default)]
    pub waiting_for: Option<String>,
    #[serde(default)]
    pub git_branch: Option<String>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub repos: Vec<SessionRepo>,
    /// ms since the epoch.
    #[serde(default)]
    pub last_activity_at: Option<f64>,
    /// ms since the epoch.
    #[serde(default)]
    pub started_at: Option<f64>,
    /// Inputs Gasho holds to type into the session once it is free.
    #[serde(default, deserialize_with = "null_as_default")]
    pub pending_inputs: u32,
    /// The inputs waiting (those `pending_inputs` counts), oldest first: sessions started from Gasho.
    /// `None` from a gasho-daemon that does not list them.
    #[serde(default)]
    pub queued_inputs: Option<Vec<WaitingInput>>,
    /// Started from Gasho, so that it takes `session.input`.
    #[serde(default)]
    pub managed: bool,
    /// Waiting for an answer, oldest first.
    #[serde(default)]
    pub permission_requests: Vec<PermissionRequestInfo>,
    /// Absent when the folder is not in a repository, and from an older gasho-daemon.
    #[serde(default)]
    pub worktree: Option<SessionWorktree>,
    #[serde(default)]
    pub github: Option<GitHubRepo>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub pr_links: Vec<PrLink>,
    /// As Claude Code names it ("Opus 5.5").
    #[serde(default)]
    pub model: Option<String>,
    /// "low", "medium", "high", "xhigh" or "max".
    #[serde(default)]
    pub effort: Option<String>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub ultracode: bool,
    /// Claude Code's Fast is on, or Codex's, for this session.
    #[serde(default, deserialize_with = "null_as_default")]
    pub fast: bool,
    /// The agent plans first (`session.input`'s `plan`): gone once it leaves that by itself, its plan approved.
    #[serde(default, deserialize_with = "null_as_default")]
    pub plan: bool,
    /// The session is an orchestrator (`session.input`'s and `session.launch`'s `orchestration`).
    #[serde(default, deserialize_with = "null_as_default")]
    pub orchestration: bool,
    /// The agent is told to simplify its replies (`session.input`'s `simplify`). Absent while it is not.
    #[serde(default, deserialize_with = "null_as_default")]
    pub simplify: bool,
    /// Whether the session runs in the Cyber Verification Program: absent where its account is not in it and
    /// Claude Code has not said (4rtofl/Gasho.Epic#1069).
    #[serde(default)]
    pub cvp: Option<SessionCvp>,
    /// A session of an agent that lists its models ([`AgentInfo::models`]): the effort level it uses, as the agent
    /// names it. Its `model` is then the model's id.
    #[serde(default)]
    pub agent_effort: Option<String>,
    #[serde(default, rename = "costUSD")]
    pub cost_usd: Option<f64>,
    #[serde(default)]
    pub tokens: Option<TokenUsage>,
    /// The current work, absent from older hubs.
    #[serde(default)]
    pub work: Option<SessionWork>,
    /// The tokens per hour over the last 48 hours, oldest first: the start of the hour (ms since the epoch) and the
    /// tokens. Hours without use are left out.
    #[serde(default, deserialize_with = "null_as_default")]
    pub token_hours: Vec<(f64, TokenUsage)>,
    #[serde(default)]
    pub context: Option<ContextWindow>,
    #[serde(default)]
    pub limits: Option<PlanLimits>,
    /// Sessions of Codex: the usage limits of the ChatGPT plan Codex uses, as its app-server last told them.
    #[serde(default)]
    pub codex_limits: Option<CodexLimits>,
    /// Work run in the background for it, oldest first.
    #[serde(default, deserialize_with = "null_as_default")]
    pub background: Vec<BackgroundTask>,
    /// The agent said it ends its turn to go on later by itself (`gasho-daemon session wait --for … --then …`): what it
    /// waits for and what it does then. Cleared when the next turn starts. Not sent by an older gasho-hub.
    #[serde(default)]
    pub awaiting: Option<SessionAwaiting>,
    /// "hibernated" while its Claude Code does not run, "resuming" while it starts again.
    #[serde(default)]
    pub hibernation: Option<String>,
    /// Why a hibernated session could not be brought back.
    #[serde(default)]
    pub resume_error: Option<String>,
    /// The session whose Claude Code started this one (`gasho-daemon session launch`).
    #[serde(default)]
    pub launched_by: Option<SessionParent>,
    /// The ids it had before /clear, oldest first.
    #[serde(default, deserialize_with = "null_as_default")]
    pub previous_session_ids: Vec<String>,
    /// The profile it was started with (`session.launch`'s `profile`); absent for an ordinary session.
    #[serde(default)]
    pub profile: Option<SessionProfile>,
    /// The id of the account it runs with, for a session started from Gasho on a working server that can pick one.
    #[serde(default)]
    pub account: Option<String>,
    /// The screens of Senjus the session may use now (the trial feature senju), one per Senju, for its card to
    /// show: gasho-hub does not take them as leave to pass a call on. Empty when there are none, and from a
    /// gasho-daemon before them; a grant this app cannot read is left out.
    #[serde(default, deserialize_with = "readable_list")]
    pub screen_grants: Vec<ScreenGrant>,
    /// The session's browser (the trial feature integrated-browser), while it has one.
    #[cfg(feature = "canary")]
    #[serde(default, deserialize_with = "readable_option")]
    pub browser: Option<browser::Summary>,
    /// The automation whose conversation it is ([`crate::automation::Automation::chat_session_id`]).
    #[serde(default, deserialize_with = "empty_as_none")]
    pub automation_id: Option<String>,
    /// The session's tab is pinned (`session.pin`): the tabs put it at the left end, with its status and its agent only.
    /// gasho-daemon keeps it, the same for every screen, while the trial feature session-tab-pin is enabled.
    #[serde(default, deserialize_with = "null_as_default")]
    pub pinned: bool,
    /// The automation (a Reaction) that started this session when it ran (4rtofl/Gasho.Epic#955), not the one whose
    /// conversation it is ([`Self::automation_id`]): it is in the one Reaction tab of its worktree
    /// (4rtofl/Gasho.Epic#2135), not pinned.
    #[serde(default, deserialize_with = "empty_as_none")]
    pub reaction_id: Option<String>,
    /// The models a worker's work went on from as their usage limits were near or reached, the earliest first (the
    /// trial feature orchestration, Gasho Canary's; 4rtofl/Gasho.Daemon#511). One this app cannot read is left out.
    #[cfg(feature = "canary")]
    #[serde(default, deserialize_with = "readable_list")]
    pub rerouted: Vec<crate::orchestration::handoff::Reroute>,
    /// An orchestrator asks who goes on, its usage limit being near or reached (4rtofl/Gasho.Daemon#512).
    #[cfg(feature = "canary")]
    #[serde(default, deserialize_with = "readable_option")]
    pub handoff: Option<crate::orchestration::handoff::Handoff>,
    /// An orchestrator asks whether to trust the folders of subtasks it gave, the oldest first
    /// (4rtofl/Gasho.Daemon#611). Not sent by an older gasho-daemon, whose subtasks fail there. One this app cannot
    /// read is left out.
    #[cfg(feature = "canary")]
    #[serde(default, deserialize_with = "readable_list")]
    pub trust_requests: Vec<crate::orchestration::trust::TrustRequest>,
    /// An orchestrator handed it work (4rtofl/Gasho.Daemon#554). Not sent by an older gasho-daemon.
    #[cfg(feature = "canary")]
    #[serde(default, deserialize_with = "readable_option")]
    pub subtask: Option<crate::orchestration::subtasks::Subtask>,
}

impl SessionInfo {
    /// Whether the lists and notifications show it, as it tells of itself ([`MachineInfo::lists`] also asks its
    /// working server's Reactions). A session with a profile (a chat), and a Reaction's conversation, have a screen of
    /// their own, and show in none of them.
    pub fn is_listed(&self) -> bool {
        self.profile.is_none() && self.automation_id.is_none()
    }

    pub fn allows_shell(&self, machine: &MachineInfo) -> bool {
        self.profile != Some(SessionProfile::Chat) && machine.can_do(self.agent(), "shell")
    }

    /// The agent that runs the session: one that names none is Claude Code.
    pub fn agent(&self) -> &str {
        agent_of(self.agent.as_deref())
    }
}

/// The agent a session or a past conversation names: none is Claude Code.
pub fn agent_of(agent: Option<&str>) -> &str {
    agent.filter(|a| !a.is_empty()).unwrap_or(CLAUDE)
}

/// What a session is started as (`session.launch`'s `profile`). A profile this app does not know is read as `Unknown`,
/// so that a newer gasho-daemon's session or machine is not dropped with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SessionProfile {
    /// A chat that belongs to no folder: its agent can search the web and fetch from it, but neither read nor write
    /// files nor run commands (Just Chat, 4rtofl/Gasho.Epic#176).
    Chat,
    /// Read only; never sent.
    #[serde(other)]
    Unknown,
}

/// A permission Claude Code asks for before using a tool.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionRequestInfo {
    pub id: String,
    pub tool_name: String,
    /// The tool's input as pretty JSON, clipped.
    pub input: String,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub at: Option<f64>,
    /// What "always" would allow ("Bash(npm test:*)"); absent when "always" cannot be answered.
    #[serde(default)]
    pub always: Option<String>,
    /// AskUserQuestion: the questions "allow" answers with `answers`.
    #[serde(default)]
    pub questions: Option<Vec<AskedQuestion>>,
    /// ExitPlanMode: the plan (Markdown, clipped) "allow" approves and "deny" with a `message` sends back.
    #[serde(default)]
    pub plan: Option<String>,
    /// A question gasho-daemon holds no hook for: answering it sends the answers as the next message.
    #[serde(default, deserialize_with = "null_as_default")]
    pub answer_as_message: bool,
    #[serde(default)]
    pub unanswerable: Option<String>,
    /// A question gasho-daemon asks itself before a session's screen tool uses a Senju (the trial feature senju):
    /// "allow" this call only, "always" this level for the rest of the session (with `holder`: moves the grant to
    /// operate to this session, and "allow" is not offered), "deny" refuses it, with a `message` told to the agent.
    /// Absent for the rest, and when this app cannot read it (it is then shown as any other permission).
    #[serde(default, deserialize_with = "readable_option")]
    pub screen: Option<ScreenAsk>,
    /// A question gasho-daemon asks itself before a session's browser tool opens or operates a page of a site (the trial
    /// feature integrated-browser): "allow" this call only, "always" the site for the rest of the session, "deny" refuses
    /// it, with a `message` told to the agent. Absent for the rest, and when this app cannot read it (it is then shown as
    /// any other permission).
    #[serde(default, deserialize_with = "readable_option")]
    pub browser: Option<BrowserAsk>,
}

impl PermissionRequestInfo {
    pub fn unanswerable_reason(&self) -> Option<&str> {
        self.unanswerable.as_deref().filter(|reason| !reason.is_empty())
    }
}

/// The page a session's browser tool is to open or operate, as a question about it tells: nothing of what the page says.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct BrowserAsk {
    /// The scheme, the host (in Punycode) and the port, if it is not the scheme's own.
    pub site: String,
}

/// One question of an AskUserQuestion.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AskedQuestion {
    pub question: String,
    /// A short label for it ("Auth method").
    #[serde(default)]
    pub header: Option<String>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub options: Vec<AskedOption>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub multi_select: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AskedOption {
    pub label: String,
    #[serde(default)]
    pub description: Option<String>,
    /// Something to look at when it is chosen (a mockup, a snippet), shown in a monospace box.
    #[serde(default)]
    pub preview: Option<String>,
}

/// What a call of a screen tool needs: view (screenshot, zoom), or operate (input too; it includes view). One this app
/// does not know is read as `Unknown`, which it never sends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ScreenLevel {
    View,
    Operate,
    #[serde(other)]
    Unknown,
}

/// What a Senju lets sessions do without asking, as set in Gasho (kept by gasho-hub, with the Senju's device). off:
/// nothing, not even asked. ask: every level is asked for (the default). view: viewing is not asked for, operating
/// is. operate: neither is asked for. One this app does not know is read as `Unknown`, shown as ask and never sent.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SenjuPolicy {
    Off,
    #[default]
    Ask,
    View,
    Operate,
    #[serde(other)]
    Unknown,
}

/// A session that uses a Senju, as gasho-hub and gasho-senju name it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScreenSession {
    /// The working server's id.
    pub machine: String,
    pub session_id: String,
    #[serde(default, deserialize_with = "empty_as_none")]
    pub name: Option<String>,
}

/// A screen (a display) of a Senju's machine.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SenjuScreen {
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub primary: bool,
    #[serde(default)]
    pub width: f64,
    #[serde(default)]
    pub height: f64,
    #[serde(default)]
    pub scale: Option<f64>,
}

/// A Senju (gasho-senju), as gasho-hub tells browsers of it (snapshot's `senju`, `senju`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SenjuInfo {
    /// The id of its registered device.
    pub id: String,
    pub name: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub connected: bool,
    /// ms since the epoch.
    #[serde(default)]
    pub last_seen: Option<f64>,
    #[serde(default)]
    pub version: Option<String>,
    /// "windows", "macos", "x11" or "wayland".
    #[serde(default)]
    pub platform: Option<String>,
    /// The machine it runs on, as [`MachineInfo::host`]. Absent from an older gasho-senju or gasho-hub.
    #[serde(default, deserialize_with = "readable_option")]
    pub host: Option<MachineHost>,
    /// Its stop switch is on: every call is refused, and every grant of its screens is gone.
    #[serde(default, deserialize_with = "null_as_default")]
    pub stopped: bool,
    /// It waits for the person (UAC, the lock screen, a permission of the system): what to do, for people.
    #[serde(default, deserialize_with = "empty_as_none")]
    pub needs_human: Option<String>,
    #[serde(default, deserialize_with = "readable_list")]
    pub screens: Vec<SenjuScreen>,
    /// The commands it can do; absent: all of them.
    #[serde(default)]
    pub commands: Option<Vec<String>>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub policy: SenjuPolicy,
    /// The session that may operate it now (only one at a time).
    #[serde(default, deserialize_with = "readable_option")]
    pub operator: Option<ScreenSession>,
    /// Updating it from Gasho (`senju.update`, 4rtofl/Gasho.Epic#1979), as it last told: absent from a gasho-senju that
    /// cannot be told to update, and from an older gasho-hub.
    #[serde(default, deserialize_with = "readable_option")]
    pub update: Option<SenjuUpdateInfo>,
}

/// Updating a gasho-senju from Gasho ([`SenjuInfo::update`]), as [`UpdateInfo`] tells of gasho-daemon. Its steps are
/// "install" (downloading the version and checking that it is what was published) and "restart".
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SenjuUpdateInfo {
    /// Whether `senju.update` can be sent.
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_update: bool,
    /// Why it cannot (the way it was installed cannot be updated from Gasho), for people.
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub progress: Option<UpdateProgress>,
    /// The last update, when it failed before the switch: nothing was changed.
    #[serde(default)]
    pub failed: Option<UpdateFailure>,
    /// The last update that went back by itself.
    #[serde(default)]
    pub rolled_back: Option<UpdateRollback>,
}

/// A level of a Senju's screens a session may use ([`SessionInfo::screen_grants`]).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScreenGrant {
    /// The Senju ([`SenjuInfo::id`]), and its name then.
    pub device: String,
    pub device_name: String,
    pub level: ScreenLevel,
}

/// What a question with `screen` asks for ([`PermissionRequestInfo::screen`]).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScreenAsk {
    /// The Senju ([`SenjuInfo::id`]), and its name then.
    pub device: String,
    pub device_name: String,
    pub level: ScreenLevel,
    /// Operating: the session that may operate the Senju now, when another one may. "allow" is then not offered, and
    /// "always" moves the grant to this session.
    #[serde(default, deserialize_with = "readable_option")]
    pub holder: Option<ScreenSession>,
}

/// A list of which the items this app can read are kept, the rest left out: one from a newer gasho-hub or gasho-daemon
/// that this app cannot read would otherwise lose the whole message with it.
fn readable_list<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned,
{
    let Some(Value::Array(list)) = Option::<Value>::deserialize(deserializer)? else {
        return Ok(Vec::new());
    };
    Ok(list
        .into_iter()
        .filter_map(|v| serde_json::from_value(v).ok())
        .collect())
}

/// [`readable_list`] that tells an absent list (`None`) from an empty one.
fn readable_senju<'de, D>(deserializer: D) -> Result<Option<Vec<SenjuInfo>>, D::Error>
where
    D: Deserializer<'de>,
{
    let Some(Value::Array(list)) = Option::<Value>::deserialize(deserializer)? else {
        return Ok(None);
    };
    Ok(Some(
        list.into_iter()
            .filter_map(|v| serde_json::from_value(v).ok())
            .collect(),
    ))
}

/// A value this app cannot read, read as none.
pub(crate) fn readable_option<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned,
{
    Ok(Option::<Value>::deserialize(deserializer)?.and_then(|v| serde_json::from_value(v).ok()))
}

/// Entries as the working server sent them, each kept in its place, as gasho-web's `readableEntries`: one that cannot
/// be read (from a gasho-daemon of another version) would otherwise lose the whole page, so it is kept marked
/// [`TranscriptEntry::unreadable`], with its uuid and time, and its row says so.
fn readable_entries<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<TranscriptEntry>, D::Error> {
    let Value::Array(list) = Value::deserialize(deserializer)? else {
        return Ok(Vec::new());
    };
    Ok(list
        .into_iter()
        .map(|entry| {
            // Keep only the fallback fields so the decoder can take ownership of long replies and tool output.
            let uuid = entry.get("uuid").and_then(Value::as_str).unwrap_or_default().to_owned();
            let ts = entry.get("ts").and_then(Value::as_str).map(str::to_owned);
            TranscriptEntry::deserialize(entry).unwrap_or_else(|_| TranscriptEntry {
                uuid,
                ts,
                role: TranscriptRole::System,
                unreadable: true,
                ..TranscriptEntry::default()
            })
        })
        .collect())
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscriptEntry {
    pub uuid: String,
    #[serde(default)]
    pub ts: Option<String>,
    #[serde(default)]
    pub role: TranscriptRole,
    /// What it says. An entry without them cannot be drawn (gasho-web reads none).
    pub blocks: Box<[TranscriptBlock]>,
    /// Claude Code's "[Request interrupted by user]" marker.
    #[serde(default)]
    pub interrupted: bool,
    /// Of a subagent's conversation, not of the session's own.
    #[serde(default, deserialize_with = "null_as_default")]
    pub is_sidechain: bool,
    /// Where Claude Code summarized the conversation: "mark" where it did, "summary" for the summary after it.
    #[serde(default)]
    pub compaction: Option<String>,
    /// Sent while Claude worked and taken in before that work ended (Claude Code's queued_command): more of the same
    /// turn, not a new one.
    #[serde(default, deserialize_with = "null_as_default")]
    pub queued: bool,
    /// A system entry with no blocks where a Stop hook kept Claude from ending its turn, and Claude went on.
    #[serde(default, deserialize_with = "null_as_default")]
    pub stop_blocked: bool,
    /// Not of the shape this app reads: kept without its blocks, so that its row says it cannot be shown.
    #[serde(skip)]
    pub unreadable: bool,
}

impl TranscriptEntry {
    /// Whether the person said it: not the results of the agent's tool calls, which are the user's too, nor what Claude
    /// told a subagent (a user's entry of its sidechain).
    pub fn sent_by_person(&self) -> bool {
        self.role == TranscriptRole::User
            && !self.is_sidechain
            && !(self.blocks.iter()).all(|b| matches!(b, TranscriptBlock::ToolResult { .. }))
    }
}

/// A turn of a conversation: one instruction of the person's, and what came of it until the next (Gasho.Hub's
/// docs/session-paging.md).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscriptTurn {
    /// The index of the entry it starts at, as `Transcript::start` counts.
    pub index: u64,
    /// The uuid of the instruction's entry.
    pub uuid: String,
    /// When the instruction was written.
    #[serde(default)]
    pub ts: Option<String>,
    /// The instruction, its first 300 characters.
    #[serde(default)]
    pub prompt: String,
    /// When its last entry was written.
    #[serde(default)]
    pub end_ts: Option<String>,
    /// The first sentence of its last reply, its first 120 characters.
    #[serde(default)]
    pub answer: Option<String>,
    /// Made once its work was done.
    #[serde(default)]
    pub title: Option<TurnTitle>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct TurnTitle {
    pub text: String,
    pub state: TitleState,
    /// "haiku": made from the reply by Claude Code's Haiku; "mark": taken from the ✅, ⏳ or ❓ the reply began with.
    #[serde(default)]
    pub by: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TitleState {
    Done,
    Ask,
    Progress,
    /// A state this app does not know: shown as no state.
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TranscriptRole {
    User,
    Assistant,
    System,
    #[default]
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "type")]
pub enum TranscriptBlock {
    #[serde(rename = "text")]
    Text {
        text: String,
        /// The cards its lines `[g2:<ticket>]` are the places of, at most 4 (4rtofl/Gasho.Daemon#410). An older
        /// gasho-daemon sends none, nor does one whose page would be too long with them.
        #[serde(default, deserialize_with = "null_as_default")]
        cards: Vec<ReplyCard>,
    },
    #[serde(rename = "tool_use")]
    ToolUse {
        #[serde(default)]
        id: Option<String>,
        name: String,
        #[serde(default)]
        input: String,
        #[serde(default)]
        summary: Option<String>,
        /// The call sent files to the person (SendUserFile): shown as those files instead of as a call.
        #[serde(default)]
        sent: Option<Box<SentFiles>>,
    },
    #[serde(rename = "tool_result")]
    ToolResult {
        #[serde(default, rename = "toolUseId")]
        tool_use_id: Option<String>,
        #[serde(default)]
        content: String,
        #[serde(default, rename = "isError")]
        is_error: bool,
    },
    #[serde(rename = "image")]
    Image,
    #[serde(other)]
    Unrecognized,
}

/// A card an agent placed in its reply, written in G2RUSL (4rtofl/Gasho.Epic#1460).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ReplyCard {
    /// The 6 letters and digits of its place in the text.
    pub ticket: String,
    /// The card as it is written.
    pub source: String,
    /// The card in words, as it is at first.
    #[serde(default, deserialize_with = "null_as_default")]
    pub words: String,
}

/// The files Claude sent to the person with a call of Claude Code's SendUserFile tool.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SentFiles {
    #[serde(default)]
    pub files: Vec<SentFile>,
    #[serde(default)]
    pub caption: Option<String>,
    /// Claude asked for them to be offered as files rather than shown.
    #[serde(default)]
    pub attach: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SentFile {
    /// Where it is on the working server, read from it through gasho-hub's `/media/` when it is shown.
    pub path: String,
    #[serde(default)]
    pub kind: SentFileKind,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SentFileKind {
    Image,
    Video,
    #[default]
    #[serde(other)]
    File,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandResult {
    pub ok: bool,
    #[serde(default)]
    pub error: Option<String>,
    pub written: Option<FileStamp>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub conflict: bool,
    /// `session.input`: the input waits for the session to become idle.
    #[serde(default)]
    pub queued: bool,
    /// Done, but something asked for did not happen (e.g. the model could not be switched).
    #[serde(default, deserialize_with = "empty_as_none")]
    pub warning: Option<String>,
    /// `session.input`: what it was asked to switch and did not ("model", "effort", "ultracode", "fast", "plan", "goal",
    /// "orchestration").
    #[serde(default, deserialize_with = "null_as_default")]
    pub unapplied: Vec<String>,
    /// `session.launch`, `session.resume`: the new session.
    #[serde(default)]
    pub session_id: Option<String>,
    /// `session.launch` without `trust`: Claude Code asked whether to trust the folder, so nothing was started.
    #[serde(default, deserialize_with = "null_as_default")]
    pub needs_trust: bool,
    /// What Claude Code pointed out about the folder's own settings while asking (in English).
    #[serde(default, deserialize_with = "null_as_default")]
    pub trust_warnings: Vec<String>,
    /// `session.history`: the conversations, the latest first.
    #[serde(default)]
    pub history: Option<Vec<PastConversation>>,
    /// `session.skills`: what the session's Claude Code takes after "/".
    #[serde(default)]
    pub skills: Option<Vec<SkillInfo>>,
    /// `folder.create`, `repo.clone`: the folder made (an absolute path). `repo.register`: the repository's folder.
    #[serde(default)]
    pub path: Option<String>,
    /// `session.end`: the sessions whose Claude Code has ended. `worktree.remove`: the sessions it ended (also when it
    /// then failed).
    #[serde(default, deserialize_with = "null_as_default")]
    pub ended: Vec<String>,
    pub login: Option<AccountLogin>,
    /// `account.api.add`: the id of the API connection added.
    #[serde(default)]
    pub account: Option<String>,
    pub stopped_turns: Option<u32>,
    /// `account.logout` without `force`: refused, as these sessions use the account.
    #[serde(default, deserialize_with = "null_as_default")]
    pub in_use: Vec<String>,
    /// `worktree.remove` without `force`: not removed because of these.
    #[serde(default)]
    pub changes: Option<WorktreeChanges>,
    /// `automation.runs`: the records, the latest first.
    #[serde(default, deserialize_with = "crate::automation::readable")]
    pub automation_runs: Option<Vec<AutomationRun>>,
    /// `automation.create`: the id of the Reaction made.
    #[serde(default, deserialize_with = "empty_as_none")]
    pub automation_id: Option<String>,
    /// `schedule.create`: the id of the message kept.
    #[serde(default, deserialize_with = "empty_as_none")]
    pub scheduled_id: Option<String>,
    /// `repo.cloneable`: the repositories, the latest pushed first.
    #[serde(default)]
    pub cloneable: Option<Vec<CloneableRepo>>,
    /// `github.refs`: what was read of each number asked, each once, in the order asked.
    #[serde(default)]
    pub github_refs: Option<Vec<GitHubRefResult>>,
    /// `github.refs`: why GitHub could not be read (with `error`, and without `github_refs`).
    #[serde(default)]
    pub github_error: Option<GitHubRefsError>,
    /// `worktree.check`: those of the paths asked about, as they were sent, whose folder is gone.
    #[serde(default, deserialize_with = "null_as_default")]
    pub gone: Vec<String>,
    /// `setup.get`: every tool. `setup.install`, `setup.git`: the one it was about, also when it was refused.
    #[serde(default, deserialize_with = "null_as_default")]
    pub setup_tools: Vec<SetupTool>,
}

/// What gasho-daemon installs and logs in to on its working server (4rtofl/Gasho.Epic#2163).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetupTool {
    /// "claude", "codex", "antigravity", "qwen", "git" or "gh".
    pub id: String,
    #[serde(default)]
    pub installed: bool,
    #[serde(default)]
    pub version: Option<String>,
    /// "available", "loginRequired" or "unknown": of an agent, with its default account. Absent while it is not
    /// installed, and for Git.
    #[serde(default)]
    pub login: Option<String>,
    /// It can be logged in to from Gasho. Absent for Git and for Qwen Code.
    #[serde(default, deserialize_with = "null_as_default")]
    pub can_login: bool,
    /// gasho-daemon cannot install it alone: the command the person runs on the working server first.
    #[serde(default, deserialize_with = "empty_as_none")]
    pub manual_command: Option<String>,
    /// The installation under way, or the last one while it failed.
    #[serde(default)]
    pub install: Option<SetupInstall>,
    /// The GitHub CLI: the login under way, or the one that failed.
    #[serde(default)]
    pub github_login: Option<AccountLogin>,
    /// Git: what its global configuration has.
    #[serde(default)]
    pub identity: Option<GitIdentity>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct SetupInstall {
    /// "waiting", "downloading", "installing", "checking" or "failed".
    pub state: String,
    #[serde(default, deserialize_with = "empty_as_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct GitIdentity {
    #[serde(default, deserialize_with = "empty_as_none")]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "empty_as_none")]
    pub email: Option<String>,
}

/// An issue or a pull request of a GitHub repository, by its number (`github.refs`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GitHubRefKey {
    pub owner: String,
    pub repo: String,
    pub number: u64,
}

/// What `github.refs` read of a number: `item` none when the repository has no issue nor pull request of it (or the
/// repository cannot be seen).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct GitHubRefResult {
    pub owner: String,
    pub repo: String,
    pub number: u64,
    #[serde(default)]
    pub item: Option<GitHubRefItem>,
}

/// Why `github.refs` could not read GitHub: the working server has no `gh`, it is not logged in, GitHub's API limit was
/// reached, or something else (as one this app does not know).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GitHubRefsError {
    GhMissing,
    GhAuth,
    RateLimit,
    #[serde(other)]
    Failed,
}

/// An issue or a pull request, as its card shows it (`github.refs`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitHubRefItem {
    pub kind: GitHubRefKind,
    pub title: String,
    #[serde(default)]
    pub url: String,
    pub state: GitHubRefState,
    /// An issue's: why it was closed, or that it was reopened.
    #[serde(default)]
    pub state_reason: Option<GitHubStateReason>,
    /// A draft pull request (false for an issue).
    #[serde(default, deserialize_with = "null_as_default")]
    pub draft: bool,
    /// None when the account is gone ("ghost").
    #[serde(default)]
    pub author: Option<GitHubRefAuthor>,
    /// ISO 8601, as GitHub gives it.
    pub created_at: String,
    #[serde(default)]
    pub closed_at: Option<String>,
    /// A pull request's, once merged.
    #[serde(default)]
    pub merged_at: Option<String>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub labels: Vec<String>,
    #[serde(default, deserialize_with = "null_as_default")]
    pub comments: u64,
    /// An issue's sub-issues: how many are closed as completed, of how many.
    #[serde(default)]
    pub sub_issues: Option<GitHubSubIssues>,
    /// A pull request's lines added and removed, files changed, and branches.
    #[serde(default)]
    pub additions: Option<u64>,
    #[serde(default)]
    pub deletions: Option<u64>,
    #[serde(default)]
    pub changed_files: Option<u64>,
    #[serde(default)]
    pub head_ref_name: Option<String>,
    #[serde(default)]
    pub base_ref_name: Option<String>,
    /// How far a pull request's CI is; absent where it has none, and from an older gasho-daemon.
    #[serde(default)]
    pub checks: Option<GitHubChecks>,
}

/// The checks of a pull request (4rtofl/Gasho.Daemon#410).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct GitHubChecks {
    /// `pending`, `success` or `failure`.
    pub state: String,
    #[serde(default, deserialize_with = "null_as_default")]
    pub done: u64,
    #[serde(default, deserialize_with = "null_as_default")]
    pub total: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GitHubRefKind {
    Issue,
    Pr,
}

/// One this app does not know is read as closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GitHubRefState {
    Open,
    Merged,
    #[serde(other)]
    Closed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GitHubStateReason {
    NotPlanned,
    Reopened,
    Duplicate,
    #[serde(other)]
    Completed,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct GitHubSubIssues {
    pub completed: u64,
    pub total: u64,
}

/// Who opened an issue or a pull request.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitHubRefAuthor {
    pub login: String,
    #[serde(default)]
    pub avatar_url: String,
    /// A GitHub App's bot (its icon is shown square).
    #[serde(default, deserialize_with = "null_as_default")]
    pub bot: bool,
}

/// A GitHub repository the working server's `gh` can clone (`repo.cloneable`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CloneableRepo {
    pub owner: String,
    pub name: String,
    #[serde(default, deserialize_with = "empty_as_none")]
    pub description: Option<String>,
    /// Its main language, as GitHub names it ("TypeScript").
    #[serde(default, deserialize_with = "empty_as_none")]
    pub language: Option<String>,
}

/// What keeps a worktree from being removed without `force`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct WorktreeChanges {
    /// Files changed, staged or untracked.
    pub uncommitted: u64,
    /// Commits of its HEAD that no remote branch has.
    pub unpushed: u64,
}

/// A skill or custom command that a session's Claude Code takes after "/".
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillInfo {
    /// What follows the "/" ("impl-review", "anthropic-skills:pdf").
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
}

/// A conversation Claude Code keeps on a working server, which no Claude Code has open now.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PastConversation {
    pub session_id: String,
    /// Whose conversation it is. Absent from a gasho-daemon that lists only Claude Code's: it is Claude Code's.
    #[serde(default)]
    pub agent: Option<String>,
    /// Its name, or the title Claude Code gave it, or the start of its first message.
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub cwd: String,
    /// When its transcript was last written (ms since the epoch).
    #[serde(default)]
    pub last_activity_at: f64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SessionStatus {
    Busy,
    Waiting,
    Idle,
    #[default]
    #[serde(other)]
    Unknown,
}
