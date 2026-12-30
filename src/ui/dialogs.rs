// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The dialogs besides the launcher's and the menus a right click opens, as gasho-web has them: registering
//! repositories with each working server (`components/repos-dialog.tsx`), cloning one and registering it
//! (`components/clone-repo-dialog.tsx`), naming and removing worktrees
//! (`components/worktree-menu.tsx`), the menus of the sidebar's worktrees and the session tabs
//! (`components/session-menu.tsx`), and renaming a registered device and revoking its registration
//! (`views/devices.tsx`), which `devices` opens and answers.

use crate::ui::theme::{DESTRUCTIVE_ON_RED, HIGHLIGHT, RED_400, Shade, alpha, rgb, soft};
use crate::ui::touch::ScrollsDown as _;
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use egpui::motion::{Easing, Tween};
use egpui::{Combobox, ComboboxOption};
use gasho_gpui::bulk_update::UpdateTarget;
use gasho_gpui::folders::daemon_at_least;
use gasho_gpui::i18n;
use gasho_gpui::outside;
use gasho_gpui::state::{
    AgentAccount, CLAUDE, ClientToHub, CommandResult, FolderRepo, MachineInfo, SessionInfo, SessionStatus,
    WorktreeChanges, display_name, not_connected, result_lost,
};
use gasho_gpui::usage::{now_ms, relative_time};
use gasho_gpui::worktree::{self, Renamed, basename, is_inside, remove_problem, rename_by_replacing, shown_status};
use gpui::{
    AnyElement, App, ClickEvent, Context, Entity, FocusHandle, Focusable, FontWeight, HighlightStyle, KeyDownEvent,
    MouseButton, MouseMoveEvent, Pixels, PlatformInput, Point, ScrollHandle, SharedString, StyledText, Window,
    anchored, deferred, div, prelude::*, px, rgba,
};

use super::anim::{self, HoverColors, HoverColorsExt, Hovered, Slots};
use super::clone_palette::ClonePalette;
use super::devices::{self, DeviceDialog};
use super::enter;
use super::focus_ring::{self, FocusRingExt, Ringed};
use super::fonts::mono_text;
use super::icons::icon;
use super::input::{Placeholder, TextInput};
use super::launcher;
use super::overlay_host::OverlayFields;
use super::rich_text::{Inlines, Piece, rich_text};
use super::scrollbar::ScrollbarsExt;
use super::session_tabs::{pings, session_dot};
use super::theme::*;
use super::{
    CLONE_QUERY, FORK_NAME, LaunchPlacement, Live, NAMES_REPLACE, NAMES_SEARCH, REACTION_NAME, Root, Route,
    SESSION_NAME, Screen, ScrollFocus, WORKTREE_NAME, failed, touch, trial,
};

pub(super) mod account_add;
#[cfg(feature = "canary")]
mod browser_data;
mod bulk_remove;
#[cfg(all(test, target_os = "linux"))]
mod key_tests;
#[cfg(feature = "canary")]
mod plugin_button;
mod plugin_confirm;
mod reaction;
mod remove_in_turn;
mod repo_unregister;
#[cfg(feature = "canary")]
pub(super) mod schedule;
mod screen_grant;
pub(super) mod session_fork;
mod session_remove;
mod session_rename;
#[cfg(feature = "canary")]
pub(super) mod switch_account;
#[cfg(all(test, target_os = "linux"))]
mod text_tests;
use super::accounts::unified::{self, Provider};
use super::info_tip::{InfoTip, info_tip_at};
pub use account_add::AccountAdd;
pub(super) use account_add::{AddField, AddFields};
#[cfg(feature = "canary")]
pub use browser_data::BrowserData;
use bulk_remove::BulkRemove;
#[cfg(feature = "canary")]
pub use plugin_button::{OverDetail, PluginAsks, PluginButtonAsk};
pub use plugin_confirm::{PluginAsk, PluginConfirm};
pub use reaction::ReactionDialog;
pub use remove_in_turn::RemoveInTurn;
pub use repo_unregister::RepoUnregister;
#[cfg(feature = "canary")]
pub use schedule::SchedulePick;
pub use screen_grant::ScreenGrant;
pub use session_fork::SessionFork;
pub use session_remove::{Removal, RemovalAnswer, SessionRemove};
pub use session_rename::SessionRename;
#[cfg(feature = "canary")]
pub use switch_account::SwitchAccount;

/// red-600, the ground of the button that removes, and red-500, its ground under the pointer: in Light a deeper one, for
/// its white words to be read as well.
const DANGER: u32 = RED_600;
const DANGER_HOVER: Shade = Shade::new(0xfb2c36, 0xc10007);

pub(super) fn session_actions_unavailable(machine: &MachineInfo) -> Option<String> {
    if !machine.connected {
        Some(i18n::text_with(
            "common-is-offline",
            [("name", machine.name.as_str().into())],
        ))
    } else if !daemon_at_least(machine.daemon_version.as_deref(), 0, 9) {
        Some(i18n::text_with(
            "dialogs-daemon-too-old",
            [("name", machine.name.as_str().into())],
        ))
    } else {
        None
    }
}

/// What the lost connection leaves untold.
pub(super) fn lost() -> SharedString {
    result_lost().into()
}

/// What the top of the window tells of a session or a worktree `name` that was not removed.
fn not_removed(name: &str, error: &str) -> String {
    i18n::text_with("dialogs-not-removed", [("name", name.into()), ("error", error.into())])
}

pub enum Dialog {
    Repos(Repos),
    /// Adding an account to a working server (unified-accounts, [`account_add`]): boxed, as it keeps a login's steps.
    AccountAdd(Box<AccountAdd>, AddFields),
    /// The clone dialog ([`super::clone_palette`]).
    ClonePalette(ClonePalette),
    WorktreeName(WorktreeName),
    WorktreeNames(WorktreeNames),
    WorktreeRemove(WorktreeRemove),
    BulkRemove(BulkRemove),
    EndOutside(EndOutside),
    /// With the field its new name is typed in, the 端末 screen's own.
    DeviceRename(DeviceDialog, Entity<TextInput>),
    DeviceRevoke(DeviceDialog),
    DeviceUpdate(devices::UpdateDialog),
    /// Registering a browser or a working server, from a 「＋」 of the 端末 screen.
    DeviceRegister(devices::register::RegisterDialog),
    RepoUnregister(RepoUnregister),
    SessionRemove(SessionRemove),
    SessionFork(SessionFork),
    SessionRename(SessionRename),
    /// Adding, removing and updating plugins, from the plugins screen.
    Plugin(PluginConfirm),
    /// The detail of a plugin of the grid of cards, by id (`plugins_grid` draws it).
    PluginDetail(String),
    /// 「画面を許す」 of a session's card on the home (the trial feature senju).
    ScreenGrant(ScreenGrant),
    /// Making a Reaction, and changing its name and emoji (4rtofl/Gasho.Epic#823).
    Reaction(ReactionDialog),
    /// Picking when a message is sent, from the chat box's ＋ or a kept message's 変更 (the trial feature
    /// scheduled-messages, 4rtofl/Gasho.Epic#849).
    #[cfg(feature = "canary")]
    Schedule(SchedulePick),
    /// 「アカウントを切り替え」 of a session's 「＋」 (the trial feature session-account-switch, 4rtofl/Gasho.Epic#994).
    #[cfg(feature = "canary")]
    SwitchAccount(SwitchAccount),
    /// Clearing what the IntegratedBrowser of a session keeps (integrated-browser, 4rtofl/Gasho.Epic#1554).
    #[cfg(feature = "canary")]
    BrowserData(BrowserData),
    /// Asking the person before a button of a plugin's view with `confirm` does what it does (the trial feature
    /// wasm-plugins, 4rtofl/Gasho.Epic#1177).
    #[cfg(feature = "canary")]
    PluginButton(PluginButtonAsk),
}

/// Registering repositories with each working server and taking them off.
#[derive(Default)]
pub struct Repos {
    /// What the working servers wait for: one at a time on each, the others usable meanwhile (gasho-web's
    /// `MachineRepos`).
    busy: Vec<RepoRequest>,
    /// What went wrong and what was done last on each working server, by its id: shown in its section.
    pub errors: HashMap<String, SharedString>,
    pub notices: HashMap<String, SharedString>,
}

struct RepoRequest {
    request_id: String,
    machine: String,
    path: String,
    action: RepoAction,
}

#[derive(Clone, Copy)]
enum RepoAction {
    Register { typed: bool },
    Unregister,
}

impl Repos {
    /// The folder `machine` is busy with, whichever way it was asked for: the list's row of it shows the spinner, as
    /// gasho-web's.
    fn busy_with(&self, machine: &str) -> Option<&str> {
        self.busy.iter().find(|r| r.machine == machine).map(|r| r.path.as_str())
    }

    /// The folder being registered with `machine`: typed in, or picked from the list.
    fn registering(&self, machine: &str, typed: bool) -> Option<&str> {
        self.busy
            .iter()
            .find(|r| r.machine == machine && matches!(r.action, RepoAction::Register { typed: t } if t == typed))
            .map(|r| r.path.as_str())
    }
}

pub struct WorktreeName {
    pub machine: String,
    pub path: String,
    /// The name it has now.
    pub current: Option<String>,
    /// What a name stands in for ([`WorktreeEntry::origin`]).
    pub origin: String,
    pub machine_name: String,
    pub busy: Option<String>,
    pub error: Option<SharedString>,
}

/// Renaming the worktrees selected together by replacing a text in the name each shows (its branch when it has none).
/// Each one's name now and what it becomes show before anything is sent; only those that change are.
#[derive(Default)]
pub struct WorktreeNames {
    /// Their keys, in the order the sidebar showed them.
    pub keys: Vec<String>,
    /// The `worktree.name` sent and not answered yet: its `requestId` and the worktree's key.
    pub busy: Vec<(String, String)>,
    /// Why some were not renamed by the last press, by key.
    pub failed: HashMap<String, SharedString>,
    /// Those renamed by this replacing: a second press, for the others, does not replace in their new names again.
    pub renamed: HashSet<String>,
    /// Those renamed by the press whose answers are not all in: added to `renamed` once they are.
    answered: Vec<String>,
    pub error: Option<SharedString>,
}

/// A worktree of [`WorktreeNames`]: its name now and what it becomes.
pub struct PlannedName {
    pub key: String,
    pub machine: String,
    pub path: String,
    /// Its branch, or its folder's name, which it shows without a name.
    pub label: String,
    pub before: String,
    pub after: Renamed,
}

impl PlannedName {
    /// The name to send, `None` to take it away: `None` when nothing is sent.
    fn to_send(&self) -> Option<Option<String>> {
        match &self.after {
            Renamed::Named(name) => Some(Some(name.clone())),
            Renamed::Cleared => Some(None),
            Renamed::Unchanged | Renamed::Refused { .. } => None,
        }
    }
}

/// What `search` replaced with `replacement` makes of the names of the worktrees, as the working servers have them now:
/// once some were renamed and others failed, those renamed show as they are.
pub fn plan_names(live: &Live, d: &WorktreeNames, search: &str, replacement: &str) -> Vec<PlannedName> {
    let entries = live.machines.list.worktrees();
    d.keys
        .iter()
        .filter_map(|key| entries.iter().find(|e| e.key == *key))
        .map(|e| PlannedName {
            key: e.key.clone(),
            machine: e.machine_id.clone(),
            path: e.path.clone(),
            label: e.label.clone(),
            before: e.title().to_owned(),
            after: if d.renamed.contains(&e.key) {
                Renamed::Unchanged
            } else {
                rename_by_replacing(e.name.as_deref(), &e.label, search, replacement)
            },
        })
        .collect()
}

pub struct WorktreeRemove {
    pub machine: String,
    pub machine_name: String,
    pub path: String,
    pub branch: Option<String>,
    /// The sessions it ends: their id, name and dot, and whether the dot pings.
    pub sessions: Vec<(String, String, gpui::Rgba, Ping)>,
    /// Whether one of them is another agent than Claude Code.
    pub other_agent: bool,
    /// Whether one of them is working (or waiting for an answer).
    pub working: bool,
    pub delete_branch: bool,
    pub busy: Option<String>,
    pub error: Option<SharedString>,
    /// What kept it from being removed: the next removal is with `force`.
    pub changes: Option<WorktreeChanges>,
}

/// Whether `s` is another agent than Claude Code, as gasho-web's worktree menu tells it (`s.agent !== "claude"`).
pub(super) fn other_agent(s: &SessionInfo) -> bool {
    s.agent.as_deref().is_some_and(|a| a != CLAUDE)
}

/// Whether `s` works, or waits for an answer: removing it stops that (gasho-web's worktree menu).
pub(super) fn stops_work(s: &SessionInfo) -> bool {
    matches!(shown_status(s), SessionStatus::Busy | SessionStatus::Waiting)
}

/// What removing worktrees does to the `sessions` in them (gasho-web's `RemoveDialog` and `BatchRemoveDialog`).
pub(super) fn removal_text(sessions: usize, other_agent: bool, working: bool) -> String {
    let mut text = match (sessions, other_agent) {
        (0, _) => i18n::text("dialogs-worktree-remove-does").into_owned(),
        (n, true) => i18n::text_with("dialogs-worktree-remove-ends", [("count", i18n::plain(n))]),
        (n, false) => i18n::text_with("dialogs-worktree-remove-ends-claude", [("count", i18n::plain(n))]),
    };
    if working {
        text.push_str(&i18n::text("dialogs-worktree-remove-stops"));
    }
    text
}

pub struct OutsideRow {
    pub session_id: String,
    pub pid: Option<u32>,
    pub name: String,
    pub dot: gpui::Rgba,
    pub time: Option<String>,
    pub working: bool,
}

/// Hub's per-request limit for `session.end` (`maxEndSessions` in Gasho.Hub).
const MAX_END_SESSIONS: usize = 100;

pub(super) fn take_end_batch(pending: &mut Vec<String>) -> Vec<String> {
    let take = pending.len().min(MAX_END_SESSIONS);
    pending.drain(..take).collect()
}

/// Confirmation dialog for ending Claude Code sessions started outside Gasho in one worktree.
pub struct EndOutside {
    pub machine: String,
    pub machine_name: String,
    pub worktree_path: String,
    pub worktree_key: String,
    pub sessions: Vec<OutsideRow>,
    pub busy: Option<String>,
    /// Remaining session IDs queued for follow-up `session.end` batches when there are more than `MAX_END_SESSIONS`.
    pub pending: Vec<String>,
    /// Session IDs already ended in earlier batches of the current confirmation run.
    pub ended_so_far: Vec<String>,
    /// Warnings collected across batches of the current confirmation run.
    pub warnings: Vec<String>,
    pub error: Option<SharedString>,
}

fn build_outside_rows(machine: &MachineInfo, worktree_path: &str, now: f64) -> Vec<OutsideRow> {
    outside::outside_sessions(machine, worktree_path)
        .into_iter()
        .map(|s| {
            let status = shown_status(s);
            let at = s.last_activity_at.or(s.started_at);
            OutsideRow {
                session_id: s.session_id.clone(),
                pid: s.pid,
                name: display_name(s),
                dot: session_dot(machine, s),
                time: at.map(|t| relative_time(t, now)),
                working: matches!(status, SessionStatus::Busy | SessionStatus::Waiting),
            }
        })
        .collect()
}

impl Dialog {
    pub(super) fn visible_fields(&self) -> &'static [usize] {
        match self {
            Self::ClonePalette(d) if d.step.in_input() => &[CLONE_QUERY],
            Self::WorktreeName(_) => &[WORKTREE_NAME],
            // The name sent is passed over while it waits (gasho-web's `disabled={busy}`).
            Self::SessionRename(d) if d.notice.is_none() && d.busy.is_none() => &[SESSION_NAME],
            Self::Reaction(_) => &[REACTION_NAME],
            Self::WorktreeNames(_) => &[NAMES_SEARCH, NAMES_REPLACE],
            Self::SessionFork(d) if d.notice.is_none() && d.busy.is_none() => &[FORK_NAME],
            _ => &[],
        }
    }

    /// Whether something waits for its answer: the dialog stays open to show it.
    pub fn busy(&self) -> bool {
        match self {
            Self::Repos(d) => !d.busy.is_empty(),
            Self::ClonePalette(d) => d.busy(),
            Self::WorktreeName(d) => d.busy.is_some(),
            Self::WorktreeNames(d) => !d.busy.is_empty(),
            Self::SessionFork(d) => d.busy.is_some(),
            Self::AccountAdd(d, _) => d.busy(),
            Self::WorktreeRemove(d) => d.busy.is_some(),
            Self::BulkRemove(d) => d.busy(),
            Self::EndOutside(d) => d.busy.is_some(),
            Self::DeviceRename(d, _) | Self::DeviceRevoke(d) => d.busy,
            Self::DeviceUpdate(d) => d.busy(),
            Self::DeviceRegister(_) => false,
            Self::RepoUnregister(d) => d.busy.is_some(),
            Self::SessionRemove(d) => d.busy.is_some(),
            Self::SessionRename(d) => d.busy.is_some(),
            Self::Reaction(d) => d.busy.is_some(),
            #[cfg(feature = "canary")]
            Self::Schedule(d) => d.busy.is_some(),
            Self::ScreenGrant(d) => d.busy.is_some(),
            #[cfg(feature = "canary")]
            Self::SwitchAccount(d) => d.busy.is_some(),
            #[cfg(feature = "canary")]
            Self::BrowserData(d) => d.busy.is_some(),
            #[cfg(feature = "canary")]
            Self::PluginButton(_) => false,
            Self::Plugin(_) | Self::PluginDetail(_) => false,
        }
    }

    pub fn connection_lost(&mut self) {
        match self {
            Self::Repos(d) => {
                for request in d.busy.drain(..) {
                    d.errors.insert(request.machine, lost());
                }
            }
            Self::ClonePalette(d) => d.connection_lost(),
            Self::WorktreeName(d) => {
                if d.busy.take().is_some() {
                    d.error = Some(lost());
                }
            }
            Self::WorktreeNames(d) => {
                if !d.busy.is_empty() {
                    d.busy.clear();
                    d.renamed.extend(d.answered.drain(..));
                    d.error = Some(lost());
                }
            }
            Self::WorktreeRemove(d) => {
                if d.busy.take().is_some() {
                    d.error = Some(lost());
                }
            }
            Self::BulkRemove(d) => d.connection_lost(),
            Self::EndOutside(d) => {
                if d.busy.take().is_some() {
                    d.pending.clear();
                    d.error = Some(lost());
                }
            }
            // Asked over HTTP, not over the lost connection: its answer still comes.
            Self::DeviceRename(..) | Self::DeviceRevoke(_) | Self::DeviceRegister(_) => {}
            Self::DeviceUpdate(d) => {
                if d.request.take().is_some() {
                    d.error = Some(lost());
                }
            }
            Self::RepoUnregister(d) => d.connection_lost(),
            Self::SessionRemove(d) => d.connection_lost(),
            Self::SessionFork(d) => d.connection_lost(),
            Self::AccountAdd(d, _) => d.connection_lost(),
            Self::SessionRename(d) => d.connection_lost(),
            Self::Reaction(d) => d.connection_lost(),
            #[cfg(feature = "canary")]
            Self::Schedule(d) => d.connection_lost(),
            Self::ScreenGrant(d) => d.connection_lost(),
            #[cfg(feature = "canary")]
            Self::SwitchAccount(d) => d.connection_lost(),
            #[cfg(feature = "canary")]
            Self::BrowserData(d) => d.connection_lost(),
            // Nothing is asked of gasho-hub until the person says yes.
            #[cfg(feature = "canary")]
            Self::PluginButton(_) => {}
            Self::Plugin(_) | Self::PluginDetail(_) => {}
        }
    }
}

/// A control of the registering or the clone dialog that Tab reaches besides its fields, as the buttons of gasho-web's
/// dialogs.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Control {
    /// The ✕ at the top.
    Close,
    /// The 「i」 beside the title, or beside the launch form's 「フォルダー」.
    Tip,
    /// The launch form's fields that pick: the working server, the agent, the account and the folder.
    LaunchMachine,
    LaunchAgent,
    LaunchAccount,
    LaunchFolder,
    /// The launch form's 「オーケストレーション」, and the model its orchestrator starts with (the trial feature
    /// orchestration, Gasho Canary's).
    #[cfg(feature = "canary")]
    LaunchOrchestration,
    #[cfg(feature = "canary")]
    LaunchModel,
    /// The launch form's 「新しいフォルダー」 and 「GitHub から clone」.
    ToolFolder,
    ToolClone,
    /// 「作る」 and 「clone する」 of the launch form's tools.
    MakeFolder,
    CloneHere,
    /// 「このフォルダーを選ぶ」 of a clone the launch form made.
    PickMade,
    /// 「やめる」 and 「信頼して起動する」 of Claude Code's question in the launch form.
    TrustCancel,
    Trust,
    /// The launch form's 「起動する」.
    Launch,
    /// 「セッションを開く」 of a session that started with something to tell.
    LaunchOpen,
    /// 「解除」 of a registered repository: the working server and the repository's folder.
    Unregister(String, String),
    /// 「登録する」 of a working server's folder typed in.
    Register(String),
    /// 「やめる」.
    Cancel,
    /// 「…ローカルのブランチも消す」 of a dialog removing worktrees.
    DeleteBranch,
    /// The button doing what a dialog asks to confirm (gasho-web's `AlertDialog`): 「削除する」, 「登録を外す」…, or
    /// what a name dialog does: 「変更する」.
    Confirm,
    /// 「名前を消す」 of the dialog naming a worktree.
    Clear,
    /// A group of the dialog's radio buttons, by its place among them: one stop, the arrows picking in it
    /// ([`super::radios`]).
    Choices(usize),
    /// Adding an account: 「もう一度始める」, 「認証のページを開く」, 「URL をコピー」, the code to type in the page, which
    /// copies it, 「送る」 beside the code the page gave, and the eye in the API key's field.
    AccountRestart,
    AccountPage,
    AccountCopy,
    AccountDeviceCode,
    AccountSend,
    AccountKeyShown,
    /// The working server a Reaction is made on.
    ReactionServer,
    /// The registration's 「コードを発行」 and 「新しいコードを発行」.
    Issue,
    /// The registration's code, which copies it, and its copy button.
    Code,
    CopyCode,
    /// The registration's tab picked.
    RegisterTab,
    /// The registration's command for a working server, which copies it.
    Command,
    /// The month before (false) or after (true) of the calendar picking when a message is sent.
    #[cfg(feature = "canary")]
    ScheduleMonth(bool),
    /// A day of it (days since 1970-01-01), and the slot of the day picked.
    #[cfg(feature = "canary")]
    ScheduleDay(i64),
    #[cfg(feature = "canary")]
    ScheduleTime,
}

/// A place Tab goes to in a dialog: a field, by its index, or a control.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stop {
    Field(usize),
    Control(Control),
    /// The search box of the repositories offered to register with a working server.
    Search(String),
    /// The field of a folder typed in to register with a working server.
    RepoField(String),
    /// The new name of a registered device ([`Dialog::DeviceRename`]).
    DeviceName,
    /// A field of the dialog that adds an account ([`Dialog::AccountAdd`]).
    AccountAdd(AddField),
}

/// The focus of the controls of the dialogs Tab goes through, and what scrolls to show the one Tab goes to.
pub struct DialogFocus {
    pub(super) controls: HashMap<Control, ScrollFocus>,
    /// A dialog has opened that one of its controls is to get the focus of as it is drawn: the first of its choices,
    /// or the cancel of one asking to confirm.
    opened: bool,
    /// The launch form has opened as a dialog, and its first field is to get the focus as it is drawn (gasho-web's
    /// `onOpenAutoFocus`).
    pub(super) launch_opened: bool,
    /// 「やめる」 was pressed on Claude Code's question: 「起動する」, back in its place, is to get the focus.
    pub(super) launch_cancelled: bool,
    /// The list of the repositories offered to register, by working server.
    lists: HashMap<String, OfferList>,
    /// The field of a folder to register, by working server (gasho-web's `MachineRepos` has its own).
    pub(super) repo_fields: HashMap<String, Entity<TextInput>>,
    /// The dialog's panel.
    panel: ScrollHandle,
}

impl Default for DialogFocus {
    fn default() -> Self {
        Self {
            controls: HashMap::new(),
            opened: false,
            launch_opened: false,
            launch_cancelled: false,
            lists: HashMap::new(),
            repo_fields: HashMap::new(),
            panel: ScrollHandle::new(),
        }
    }
}

impl DialogFocus {
    pub(super) fn get(&self, control: &Control) -> Option<&ScrollFocus> {
        self.controls.get(control)
    }

    /// The search boxes of the lists of the repositories offered.
    pub(super) fn searches<'a>(&'a self, cx: &'a App) -> impl Iterator<Item = &'a Entity<egpui::TextInput>> {
        self.lists.values().map(|list| list.combobox.read(cx).search_input())
    }

    /// The repository last picked of those offered to register with `machine`.
    #[cfg(all(test, target_os = "linux", feature = "canary"))]
    pub(super) fn offered_picked(&self, machine: &str, cx: &App) -> Option<SharedString> {
        self.lists[machine].combobox.read(cx).value().cloned()
    }

    /// The field of a folder to register that has the focus.
    pub(super) fn focused_repo_field(&self, window: &Window, cx: &App) -> Option<&Entity<TextInput>> {
        self.repo_fields
            .values()
            .find(|field| field.read(cx).focus_handle(cx).is_focused(window))
    }
}

/// A working server's list of the repositories offered to register, and what it was last told.
pub(super) struct OfferList {
    combobox: Entity<Combobox>,
    /// The repositories it lists, each with the words on its right.
    offered: Vec<(String, String)>,
    /// The folder its working server is busy with: none can be picked meanwhile.
    busy: Option<String>,
}

/// The list of the repositories offered to register with `machine` (gasho-web's `ComboboxList`): egpui's combobox,
/// drawn in place.
fn offer_combobox(machine: String, window: &mut Window, cx: &mut Context<Root>) -> Entity<Combobox> {
    let root = cx.entity().downgrade();
    let animated = !anim::motion_reduced(cx);
    cx.new(|cx| {
        let spin = SharedString::from(format!("offer-spin-{machine}"));
        Combobox::new(window, cx)
            .inline(true)
            .check(false)
            .label_weight(FontWeight::MEDIUM)
            .description_font(MONO)
            .search_placeholder(i18n::text("dialogs-repos-search"))
            .empty_text(i18n::text("dialogs-repos-no-match"))
            .busy_indicator(move |_, _| anim::spinner(spin.clone(), "loader-circle", 16., MUTED_FG()))
            .on_value_change(move |path, _, cx| {
                root.update(cx, |this, cx| this.register_repo(&machine, path, false, cx))
                    .ok();
            })
            .animated(animated)
            .keep_active_index(true)
            .scrollbar_min_thumb(17.)
            // A page glides as Chromium's eased scrolls: 200ms up to 120px, 100ms from 480px.
            .scrollbar_page_motion(move |distance| {
                let frames = (14. - distance / 60.).clamp(6., 12.);
                let lasting = if animated { frames / 60. } else { 0. };
                Tween::new(lasting, Easing::EASE_IN_OUT)
            })
            .colors(|c| {
                c.scrollbar_track = gpui::transparent_black();
                c.scrollbar_thumb = border_hover().into();
                c.scrollbar_thumb_hover = MUTED_FG().into();
                c.panel_background = BACKGROUND().into();
                c.panel_border = border().into();
                c.search_icon = MUTED_FG().into();
                c.search_text = FOREGROUND().into();
                c.placeholder = MUTED_FG().into();
                c.field_outline = gpui::transparent_black();
                c.highlight = HIGHLIGHT().into();
                c.option_text = FOREGROUND().into();
                c.option_text_active = FOREGROUND().into();
                c.match_text = FOREGROUND().into();
                c.match_underline = MUTED_FG().into();
                c.description = MUTED_ON_GRAY().into();
                c.aside = MUTED_ON_GRAY().into();
                c.empty = MUTED_FG().into();
            })
    })
}

/// Over the search box at the top of `list`, drawn by egpui: its menu, on a device used by touch.
fn search_menu(list: &Entity<Combobox>, cx: &App) -> impl IntoElement + use<> {
    let search = list.read(cx).search_input().clone();
    let offers = touch::menu::offers_of(&search);
    let over = div().debug_selector(|| "repos-search".into()).h(px(40.));
    let focus = move |window: &mut Window, cx: &mut App| {
        let focus = search.read(cx).focus_handle(cx);
        window.focus(&focus, cx);
    };
    let id = "repos-search-menu";
    div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .child(touch::menu::field(id, over, focus, offers))
}

/// The stop Tab goes to from the one at `at` (Shift+Tab: back), round the ends and past those that cannot be used now:
/// from none, the first one (Shift+Tab: the last). `None` when none can be used.
pub(super) fn next_stop(usable: &[bool], at: Option<usize>, back: bool) -> Option<usize> {
    let len = usable.len();
    let mut i = at.unwrap_or(if back { 0 } else { len.checked_sub(1)? });
    for _ in 0..len {
        i = if back { (i + len - 1) % len } else { (i + 1) % len };
        if usable[i] {
            return Some(i);
        }
    }
    None
}

/// The repositories of the folders Claude Code trusts on `m` that are offered to register: those not registered yet.
pub(super) fn offered_repos(m: &MachineInfo) -> Vec<&FolderRepo> {
    let mut offered: Vec<&FolderRepo> = m
        .folder_repos
        .iter()
        .flatten()
        .filter(|r| !m.repos.iter().flatten().any(|taken| taken.path == r.path))
        .collect();
    // The browser's `localeCompare` of such names: letters whatever their case, then a small letter before its capital.
    let by_name = |a: &str, b: &str| a.to_lowercase().cmp(&b.to_lowercase()).then_with(|| b.cmp(a));
    offered.sort_by(|a, b| {
        by_name(folder_repo_name(&a.path), folder_repo_name(&b.path)).then_with(|| by_name(&a.path, &b.path))
    });
    offered
}

/// Why a working server that tells the repositories of its folders offers none to register.
fn none_offered(found: &[FolderRepo]) -> Cow<'static, str> {
    i18n::text(if found.is_empty() {
        "dialogs-repos-none-trusted"
    } else {
        "dialogs-repos-all-registered"
    })
}

/// The name of a repository offered to register (gasho-web's `folderRepoName`): its folder's, without ".git".
pub(super) fn folder_repo_name(path: &str) -> &str {
    let name = basename(path);
    name.strip_suffix(".git").unwrap_or(name)
}

/// Whether 「登録する」 registers the folder typed in.
/// Whether 「登録する」 of `machine` can be pressed: a folder typed in its field, the IME done with it, and the working
/// server busy with no other.
/// The names the dialogs send, typed in [`OverlayHost`](super::overlay_host::OverlayHost)'s fields: renaming a session and forking it. A device's is the 端末
/// screen's own.
const SENT_NAMES: [usize; 2] = [SESSION_NAME, FORK_NAME];

fn repos_ready(d: &Repos, machine: &str, field: &Entity<TextInput>, cx: &App) -> bool {
    let field = field.read(cx);
    d.busy_with(machine).is_none() && !field.text().trim().is_empty() && !field.is_composing()
}

/// How many of the names of `plan` 「N 件を変更する」 changes.
fn name_changes(plan: &[PlannedName]) -> usize {
    plan.iter().filter(|p| p.to_send().is_some()).count()
}

/// Whether 「N 件を変更する」 can be pressed, changing `changes` names.
fn worktree_names_ready(d: &WorktreeNames, changes: usize, inputs: &OverlayFields, cx: &App) -> bool {
    let composing = [NAMES_SEARCH, NAMES_REPLACE]
        .iter()
        .any(|&i| inputs[i].read(cx).is_composing());
    d.busy.is_empty() && changes > 0 && !composing
}

impl Dialog {
    /// Whether one of its radio buttons has the focus as it opens, as the first control of gasho-web's (Radix's
    /// `Dialog`).
    fn opens_on_choices(&self) -> bool {
        #[cfg(feature = "canary")]
        if matches!(self, Self::SwitchAccount(_)) {
            return true;
        }
        matches!(self, Self::ScreenGrant(_))
    }

    /// The plugin whose detail is open under it, for what the view of its settings asks.
    pub(super) fn over_detail(&self) -> Option<&str> {
        #[cfg(feature = "canary")]
        if let Self::PluginButton(asked) = self {
            return asked.over.as_ref().map(|over| over.plugin.as_str());
        }
        None
    }

    /// Whether it asks to confirm what was picked (gasho-web's `AlertDialog`): its cancel has the focus as it opens.
    fn confirms(&self) -> bool {
        #[cfg(feature = "canary")]
        if matches!(self, Self::BrowserData(_) | Self::PluginButton(_)) {
            return true;
        }
        matches!(
            self,
            Self::WorktreeRemove(_)
                | Self::BulkRemove(_)
                | Self::EndOutside(_)
                | Self::DeviceRevoke(_)
                | Self::DeviceUpdate(_)
                | Self::RepoUnregister(_)
                | Self::SessionRemove(_)
                | Self::Plugin(_)
        )
    }

    /// What Tab goes through in the dialog, in the order they show, each with whether it can be used now: one that
    /// cannot is passed over, as a disabled button of gasho-web is. `None` for the clone palette, and for a plugin's
    /// detail, which [`Root::tab_held`] goes round.
    pub(super) fn stops(
        &self,
        live: &Live,
        inputs: &OverlayFields,
        focus: &DialogFocus,
        cx: &App,
    ) -> Option<Vec<(Stop, bool)>> {
        let control = |c: Control, usable: bool| (Stop::Control(c), usable);
        let mut stops = vec![];
        match self {
            Self::Repos(d) => {
                stops.push(control(Control::Tip, true));
                stops.push(control(Control::Close, d.busy.is_empty()));
                for m in &live.machines.list {
                    let busy = d.busy_with(&m.id).is_some();
                    stops.extend(
                        m.repos
                            .iter()
                            .flatten()
                            .map(|r| control(Control::Unregister(m.id.clone(), r.path.clone()), m.connected && !busy)),
                    );
                    if !m.connected {
                        continue;
                    }
                    if m.repos.is_some() && m.folder_repos.is_some() && !offered_repos(m).is_empty() {
                        stops.push((Stop::Search(m.id.clone()), true));
                    }
                    if let Some(field) = focus.repo_fields.get(&m.id) {
                        stops.push((Stop::RepoField(m.id.clone()), !busy));
                        stops.push(control(
                            Control::Register(m.id.clone()),
                            repos_ready(d, &m.id, field, cx),
                        ));
                    }
                }
            }
            Self::WorktreeRemove(d) => {
                let free = d.busy.is_none();
                if d.branch.is_some() {
                    stops.push(control(Control::DeleteBranch, free));
                }
                stops.push(control(Control::Cancel, free));
                stops.push(control(Control::Confirm, free));
            }
            Self::BulkRemove(d) => bulk_remove::stops(d, &mut stops),
            Self::EndOutside(d) => {
                let free = d.busy.is_none();
                stops.push(control(Control::Cancel, free));
                stops.push(control(Control::Confirm, free && !d.sessions.is_empty()));
            }
            Self::DeviceRevoke(d) => {
                stops.push(control(Control::Cancel, !d.busy));
                stops.push(control(Control::Confirm, !d.busy));
            }
            Self::DeviceUpdate(d) => {
                stops.push(control(Control::Cancel, !d.busy()));
                stops.push(control(Control::Confirm, !d.busy()));
            }
            Self::DeviceRegister(d) => stops.extend(d.stops(now_ms()).into_iter().map(|c| control(c, true))),
            Self::RepoUnregister(d) => {
                let free = d.busy.is_none();
                stops.push(control(Control::Cancel, free));
                stops.push(control(Control::Confirm, free));
            }
            Self::SessionFork(d) if d.notice.is_some() => stops.push(control(Control::Confirm, true)),
            Self::SessionFork(d) => {
                let free = d.busy.is_none();
                stops.push((Stop::Field(FORK_NAME), free));
                if !d.accounts.is_empty() {
                    stops.push(control(Control::LaunchAccount, free));
                }
                stops.push(control(Control::Cancel, free));
                stops.push(control(
                    Control::Confirm,
                    session_fork::ready(d, inputs[FORK_NAME].read(cx)),
                ));
            }
            Self::SessionRemove(d) => {
                let free = d.busy.is_none();
                stops.push(control(Control::Cancel, free));
                stops.push(control(Control::Confirm, free));
            }
            // The name dialogs (gasho-web's `Dialog`): the field, then the buttons in the order they show.
            Self::WorktreeName(d) => {
                let free = d.busy.is_none();
                stops.push((Stop::Field(WORKTREE_NAME), true));
                if d.current.is_some() {
                    stops.push(control(Control::Clear, free));
                }
                stops.push(control(Control::Cancel, free));
                stops.push(control(Control::Confirm, worktree_name_ready(d, inputs, cx)));
            }
            Self::WorktreeNames(d) => {
                let text = |field: usize| inputs[field].read(cx).text();
                let changes = name_changes(&plan_names(live, d, text(NAMES_SEARCH), text(NAMES_REPLACE)));
                stops.push((Stop::Field(NAMES_SEARCH), true));
                stops.push((Stop::Field(NAMES_REPLACE), true));
                stops.push(control(Control::Cancel, d.busy.is_empty()));
                stops.push(control(Control::Confirm, worktree_names_ready(d, changes, inputs, cx)));
            }
            Self::AccountAdd(d, fields) => stops.extend(d.stops(matches!(live.link, super::Link::Online), fields, cx)),
            Self::DeviceRename(d, name) => {
                stops.push((Stop::DeviceName, !d.busy));
                stops.push(control(Control::Cancel, !d.busy));
                stops.push(control(Control::Confirm, devices::rename_ready(d, name, cx)));
            }
            Self::SessionRename(d) if d.notice.is_some() => stops.push(control(Control::Cancel, true)),
            Self::SessionRename(d) => {
                let field = inputs[SESSION_NAME].read(cx);
                stops.push(control(Control::Tip, true));
                stops.push((Stop::Field(SESSION_NAME), d.busy.is_none()));
                stops.push(control(Control::Cancel, d.busy.is_none()));
                stops.push(control(
                    Control::Confirm,
                    d.ready(field.text()) && !field.is_composing(),
                ));
            }
            Self::Reaction(d) => {
                let field = inputs[REACTION_NAME].read(cx);
                let free = d.busy.is_none();
                stops.push(control(Control::Close, free));
                if d.picks_server(live) {
                    stops.push(control(Control::ReactionServer, free));
                }
                stops.push((Stop::Field(REACTION_NAME), true));
                stops.push(control(reaction::EMOJI, free));
                stops.push(control(Control::Cancel, free));
                stops.push(control(
                    Control::Confirm,
                    d.ready(field.text(), d.automations(live)) && !field.is_composing(),
                ));
            }
            #[cfg(feature = "canary")]
            Self::Schedule(d) => {
                let free = d.busy.is_none();
                let today = gasho_gpui::schedule::day_of(d.now, d.clock);
                stops.push(control(Control::Close, free));
                stops.push(control(
                    Control::ScheduleMonth(false),
                    free && d.month > gasho_gpui::schedule::first_of_month(today, 0),
                ));
                stops.push(control(Control::ScheduleMonth(true), free));
                for day in gasho_gpui::schedule::month_weeks(d.month)
                    .into_iter()
                    .flatten()
                    .flatten()
                {
                    stops.push(control(Control::ScheduleDay(day), free && day >= today));
                }
                stops.push(control(Control::ScheduleTime, free));
                stops.push(control(Control::Cancel, free));
                stops.push(control(Control::Confirm, d.ready()));
            }
            Self::Plugin(_) => {
                stops.push(control(Control::Cancel, true));
                stops.push(control(Control::Confirm, true));
            }
            #[cfg(feature = "canary")]
            Self::PluginButton(_) => {
                stops.push(control(Control::Cancel, true));
                stops.push(control(Control::Confirm, true));
            }
            Self::ScreenGrant(d) => stops.extend(d.stops(live).into_iter().map(|(c, usable)| control(c, usable))),
            #[cfg(feature = "canary")]
            Self::SwitchAccount(d) => stops.extend(d.stops(live).into_iter().map(|(c, usable)| control(c, usable))),
            #[cfg(feature = "canary")]
            Self::BrowserData(d) => {
                let free = d.busy.is_none();
                stops.extend([control(Control::Cancel, free), control(Control::Confirm, free)]);
            }
            _ => return None,
        }
        Some(stops)
    }
}

/// What a right click opened a menu on.
pub enum Menu {
    /// A worktree of the sidebar, by its key.
    Worktree(String),
    /// A worktree of the sidebar, by its key, whose menu also takes off its repository, registered at `path` on `machine`
    /// (the trial feature add-repo).
    #[cfg(feature = "canary")]
    WorktreeInRepo {
        key: String,
        machine: String,
        path: String,
        title: String,
    },
    /// The worktrees of the sidebar selected together, by key, in the order they show.
    Worktrees(Vec<String>),
    /// A session's tab.
    Session { machine: String, session_id: String },
    /// The 「＋」 of a category of the worktrees, which starts a session in the worktree of this key.
    Launch(String),
    /// The 「＋」 of the tabs, which starts a session in the open worktree, of this key.
    TabLaunch(String),
    /// The heading of a category that stands for the repository at `path` on `machine`.
    Repo {
        machine: String,
        path: String,
        title: String,
    },
    /// The 「＋」 of a working server's accounts (unified-accounts): the kinds of account to add to it.
    AccountAdd { machine: String },
    /// An account's 「…」 (unified-accounts).
    Account {
        machine: String,
        agent: &'static str,
        account: String,
    },
    /// A card's 「…」 on the 端末 screen: a device's, by id, or the Gasho server's (none). Its updates cannot be asked
    /// while 「すべて更新」 runs, as it did when the menu opened.
    DeviceCard { card: Option<String>, running: bool },
}

pub struct OpenMenu {
    pub menu: Menu,
    /// Where it was clicked, in the window.
    pub at: Point<Pixels>,
    /// Which of its corners is at `at`: the top left, but for a menu under its button's right edge.
    pub anchor: gpui::Anchor,
    /// The item the keys or the pointer highlight, among all of them (Radix's `data-highlighted`).
    pub highlight: Option<usize>,
}

impl OpenMenu {
    /// What its entrance is told by: a menu opened at another place comes in again, as gasho-web's, which Radix
    /// mounts anew, even while one is open.
    fn entrance(&self) -> SharedString {
        format!("context-menu-enter-{}-{}", f32::from(self.at.x), f32::from(self.at.y)).into()
    }
}

impl Menu {
    pub(super) fn target_exists(&self, live: &Live) -> bool {
        match self {
            Self::Worktree(key) => live.machines.list.worktrees().iter().any(|entry| entry.key == *key),
            #[cfg(feature = "canary")]
            Self::WorktreeInRepo { key, .. } => live.machines.list.worktrees().iter().any(|entry| entry.key == *key),
            Self::Worktrees(keys) => {
                let entries = live.machines.list.worktrees();
                keys.iter().all(|key| entries.iter().any(|entry| entry.key == *key))
            }
            Self::Session { machine, session_id } => live.machines.session(machine, session_id).is_some(),
            Self::Launch(key) | Self::TabLaunch(key) => {
                live.machines.list.worktrees().iter().any(|entry| entry.key == *key)
            }
            Self::Repo { machine, .. } | Self::AccountAdd { machine } => {
                live.machines.list.iter().any(|m| m.id == *machine)
            }
            Self::Account {
                machine,
                agent,
                account,
            } => live
                .machines
                .list
                .iter()
                .filter(|m| m.id == *machine)
                .filter_map(|m| m.agent_accounts(agent))
                .any(|a| a.accounts.iter().any(|a| a.id == *account)),
            // A device's is answered over HTTP, apart from the connection: its card says when it is gone.
            Self::DeviceCard { .. } => true,
        }
    }
}

/// A label over what it names.
pub fn field_label(label: impl Into<SharedString>) -> gpui::Div {
    under_label(div().child(label.into()))
}

/// [`field_label`], with the 「i」 that says more of what it names.
pub(super) fn tipped_label(label: impl Into<SharedString>, tip: InfoTip) -> gpui::Div {
    // As high as without the 「i」.
    under_label(
        div()
            .h(px(16.))
            .flex()
            .items_center()
            .gap(px(6.))
            .child(label.into())
            .child(tip),
    )
}

fn under_label(label: gpui::Div) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(label.tw_text_xs().text_color(MUTED_FG()))
}

/// A box in a color at 10%, for what is said of a result.
pub fn notice_box(color: impl Tint) -> gpui::Div {
    div().px_3().py_2().rounded(px(RADIUS_LG)).bg(soft(color)).tw_text_sm()
}

/// A dialog: the window dimmed under it, a press there or Esc closing it (unless something waits for its answer,
/// which [`Root::close_modal`] tells). `scroll` follows the scrolling of its panel. It comes in as gasho-web's do
/// ([`enter`]), each time it opens.
pub fn modal(
    id: &'static str,
    width: f32,
    panel: impl IntoElement,
    scroll: Option<&ScrollHandle>,
    cx: &Context<Root>,
) -> AnyElement {
    modal_at(id, width, panel, scroll, MODAL_PRIORITY, cx)
}

/// A [`modal`] drawn at `priority` among what is deferred.
pub fn modal_at(
    id: &'static str,
    width: f32,
    panel: impl IntoElement,
    scroll: Option<&ScrollHandle>,
    priority: usize,
    cx: &Context<Root>,
) -> AnyElement {
    let overlay = div()
        .id(SharedString::from(format!("{id}-overlay")))
        .occlude()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .p_4()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                if !super::info_tip::pressed_away(cx) {
                    this.close_modal(cx);
                }
            }),
        )
        .child(enter::panel(
            SharedString::from(format!("{id}-enter")),
            div().w(px(width)).max_w_full().max_h_full().flex().flex_col(),
            div()
                .rounded(px(RADIUS_2XL))
                .border_1()
                .border_color(border())
                .bg(SURFACE())
                .shadow(TwShadow::Xl2.layers()),
            focus_ring::watch_pointer(div())
                .id(id)
                .debug_selector(move || format!("{id}-dialog"))
                .occlude()
                .min_h_0()
                .scroll_down()
                .when_some(scroll, |b, scroll| b.track_scroll(scroll))
                .p_5()
                // The face draws the border: this keeps its place.
                .border_1()
                .border_color(gpui::transparent_black())
                .text_color(FOREGROUND())
                .tw_text_sm()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(panel)
                .scrollbars()
                .inside_corners(RADIUS_2XL, RADIUS_2XL, 1.)
                .when_some(scroll, |b, scroll| b.handle(scroll)),
        ));
    deferred(enter::backdrop(
        SharedString::from(format!("{id}-backdrop")),
        touch::to_edges(overlay, px(16.)),
        rgba(BACKDROP),
    ))
    .with_priority(priority)
    .into_any_element()
}

/// Where a dialog is drawn among what is deferred: over the popovers (1), under the menus (3) and the palette (4).
pub(super) const MODAL_PRIORITY: usize = 2;

/// Where a plugin's detail (its dialog, or its sheet) is drawn among what is deferred: with the popovers (1), not
/// over them as the other dialogs are. Its 「外す」 is in the menu of egpui's split button, which draws it at 1 and
/// cannot be told otherwise (egpui 0.3.5). gpui 0.3.0 draws what is deferred by its priority, a menu deferred in a
/// dialog among the rest, so at 2 the dialog would hide it and take the presses on it (4rtofl/Gasho.Epic#1546). Of
/// one priority, gpui draws them in the order they were deferred: the menu, deferred as the detail is drawn, is drawn
/// after it, over it. What else is deferred at 1 on the plugins screen is deferred before the detail, under it, which
/// [`super::parts::Shell`] draws after them: the popovers of Root and the cards' peek cards. The layer drawn after
/// Root at 1 holds what moves in the popover of the past conversations of a session's tabs, which are not on that
/// screen. Once egpui's split button can be given the priority of its menu, this can be [`MODAL_PRIORITY`] again,
/// with [`MENU_PRIORITY`] given to the menu.
pub(super) const PLUGIN_DETAIL_PRIORITY: usize = 1;

/// The widest the bubble of a 「i」 is in a dialog.
pub(super) const DIALOG_TIP: f32 = 300.;

/// Where a menu is drawn, and the list of a [`select`](super::select): over the dialogs, as one can be opened in them.
pub(super) const MENU_PRIORITY: usize = MODAL_PRIORITY + 1;

/// The black at 50% a dialog or a palette dims the window with (`bg-black/50`, `DIALOG_OVERLAY`). gasho-web's also
/// blurs what is under it by 2px (`backdrop-blur-[2px]`), which GPUI 0.3.0 cannot: its renderer draws each thing
/// over what is drawn and never reads that back (it blurs only shadows).
pub(super) const BACKDROP: u32 = 0x00000080;

/// The sky the border of the control with the focus shows, as the question cards' controls show it.
const FOCUS_RING: Shade = SKY_400;

/// `el`, pressed by a click and, with the focus, by Enter or Space, as a button of gasho-web is; with `focus`, Tab
/// reaches it, and its border shows the focus. Nothing presses it while it cannot be used.
fn pressable<E: StatefulInteractiveElement + Styled + IntoElement>(
    el: E,
    focus: Option<&ScrollFocus>,
    enabled: bool,
    cx: &Context<Root>,
    press: impl Fn(&mut Root, &mut Window, &mut Context<Root>) + 'static,
) -> E {
    press_on(el, focus, enabled, cx, press).when(focus.is_some(), |b| b.focus(|b| b.border_color(rgb(FOCUS_RING))))
}

/// One of the dialog's buttons (`secondary`, `primary`, `danger`), pressed as [`pressable`] is; its focus shows as
/// gasho-web's `BUTTON` shows it, by the ring around it while the keyboard brought it there.
pub(super) fn pressable_button<E: StatefulInteractiveElement + Styled + IntoElement + 'static>(
    el: E,
    focus: Option<&ScrollFocus>,
    enabled: bool,
    cx: &Context<Root>,
    press: impl Fn(&mut Root, &mut Window, &mut Context<Root>) + 'static,
) -> Ringed<E> {
    press_on(
        el.focus_ring(focus.map(|focus| &focus.handle)),
        focus,
        enabled,
        cx,
        press,
    )
}

/// A checkbox in its label (gasho-web's `<input type="checkbox">` in a `<label>`): a click on either ticks it, and Space
/// (not Enter) while it has the focus, which shows by Chromium's ring round its box.
fn checkbox(
    id: &'static str,
    checked: bool,
    enabled: bool,
    focus: Option<&ScrollFocus>,
    label: impl IntoElement,
    cx: &Context<Root>,
    toggle: impl Fn(&mut Root, &mut Context<Root>) + 'static,
) -> gpui::Stateful<gpui::Div> {
    let toggle = Rc::new(toggle);
    let by_key = toggle.clone();
    div()
        .id(id)
        .mt_3()
        .flex()
        .items_center()
        .gap_2()
        .when_some(focus, |b, focus| {
            b.track_focus(&focus.handle).track_scroll(&focus.layout)
        })
        .when(enabled, |b| {
            b.cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| toggle(this, cx)))
                .on_key_down(cx.listener(move |this, event: &KeyDownEvent, _, cx| {
                    if !event.is_held && !event.keystroke.modifiers.modified() && event.keystroke.key == "space" {
                        by_key(this, cx);
                        cx.stop_propagation();
                    }
                }))
        })
        .child(
            div()
                .debug_selector(move || format!("{id}-box"))
                .flex_none()
                .size(px(16.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(4.))
                .border_1()
                .border_color(border_hover())
                .when(checked, |b| b.bg(FOREGROUND()).child(icon("check", 12., BACKGROUND())))
                .focus_ring(focus.map(|focus| &focus.handle))
                .browser_outline(),
        )
        .child(label)
}

/// `el` pressed as [`pressable`] tells, with nothing drawn for its focus.
fn press_on<V: 'static, E: StatefulInteractiveElement + Styled + IntoElement>(
    el: E,
    focus: Option<&ScrollFocus>,
    enabled: bool,
    cx: &Context<V>,
    press: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static,
) -> E {
    let press = Rc::new(press);
    let by_key = press.clone();
    el.when_some(focus, |b, focus| {
        b.track_focus(&focus.handle).track_scroll(&focus.layout)
    })
    .when(enabled, |b| {
        // Enter and Space press it as they go down: the click gpui sends as they are let go does not press it again.
        b.on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
            if !event.is_keyboard() {
                press(this, window, cx);
            }
        }))
        .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
            if !event.is_held
                && !event.keystroke.modifiers.modified()
                && matches!(event.keystroke.key.as_str(), "enter" | "space")
            {
                by_key(this, window, cx);
                cx.stop_propagation();
            }
        }))
    })
}

/// What a dialog is, and the 「i」 that says more of it where there is more to say.
fn tipped_title(text: impl Into<SharedString>, tip: Option<InfoTip>) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .tw_text_base()
        .font_weight(FontWeight::SEMIBOLD)
        .child(div().debug_selector(|| "dialog-title".into()).child(text.into()))
        .children(tip)
}

/// A dialog's title, with the 「i」 that says more of it (`tip`) where there is more to say, and the ✕.
fn title(
    text: impl Into<SharedString>,
    tip: Option<InfoTip>,
    busy: bool,
    focus: Option<&ScrollFocus>,
    cx: &Context<Root>,
) -> impl IntoElement {
    div()
        .flex()
        .items_start()
        .justify_between()
        .gap_3()
        .child(div().flex_1().min_w_0().child(tipped_title(text, tip)))
        .child(pressable(
            div()
                .id("dialog-close")
                .debug_selector(|| "dialog-close".into())
                .flex_none()
                .rounded(px(RADIUS_SM))
                // The border its focus shows takes a pixel of the padding: it stays the same size.
                .map(|b| match focus {
                    Some(_) => b.p(px(3.)).border_1().border_color(gpui::transparent_black()),
                    None => b.p_1(),
                })
                .when(busy, |b| b.opacity(0.4))
                .when(!busy, |b| b.cursor_pointer())
                .hover_now(move |b| if busy { b } else { b.bg(SURFACE_HOVER()) })
                .child(icon("x", 16., MUTED_FG())),
            focus,
            !busy,
            cx,
            |this, _, cx| this.close_modal(cx),
        ))
}

pub(super) fn secondary(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    enabled: bool,
) -> Hovered<gpui::Stateful<gpui::Div>> {
    // Not on `quiet_button`, which has its own hover colors.
    let id = id.into();
    div()
        .debug_selector(|| id.to_string())
        .id(id)
        .h(px(36.))
        .px(px(14.))
        .flex()
        .flex_none()
        .whitespace_nowrap()
        .items_center()
        .justify_center()
        .gap_1()
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(border())
        .tw_text_sm()
        .font_weight(FontWeight::MEDIUM)
        .text_color(FOREGROUND())
        .child(label.into())
        .when(!enabled, |b| b.opacity(0.5))
        .when(enabled, |b| b.cursor_pointer())
        .hover_colors(HoverColors::default().bg(
            alpha(HIGHLIGHT(), 0),
            alpha(HIGHLIGHT(), if enabled { 0xff } else { 0 }),
        ))
}

pub(super) fn primary(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    enabled: bool,
) -> Hovered<gpui::Stateful<gpui::Div>> {
    button(id, label, enabled).h(px(36.)).px(px(14.)).rounded(px(RADIUS_LG))
}

pub(super) fn danger(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    enabled: bool,
) -> Hovered<gpui::Stateful<gpui::Div>> {
    div()
        .id(id)
        .h(px(36.))
        .px(px(14.))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(RADIUS_LG))
        .text_color(rgb(0xffffff))
        .tw_text_sm()
        .font_weight(FontWeight::MEDIUM)
        .child(label.into())
        .when(!enabled, |b| b.opacity(0.5))
        .when(enabled, |b| b.cursor_pointer())
        .hover_colors(HoverColors::default().bg(rgb(DANGER), if enabled { rgb(DANGER_HOVER) } else { rgb(DANGER) }))
}

pub(super) fn error_text(error: Option<SharedString>) -> Option<impl IntoElement> {
    error.map(|e| div().tw_text_sm().text_color(DESTRUCTIVE()).child(e))
}

/// `server`: the URL of the gasho-hub signed in at.
pub fn render(
    live: &Live,
    server: &str,
    dialog: &Dialog,
    inputs: &OverlayFields,
    focus: &DialogFocus,
    layer: &Slots,
    cx: &Context<Root>,
) -> AnyElement {
    let panel = Some(&focus.panel);
    match dialog {
        Dialog::Repos(d) => modal("repos", 576., render_repos(live, d, focus, layer, cx), panel, cx),
        Dialog::WorktreeName(d) => modal(
            "worktree-name",
            448.,
            render_worktree_name(d, inputs, focus, cx),
            None,
            cx,
        ),
        Dialog::AccountAdd(d, fields) => modal(
            "account-add",
            448.,
            account_add::render(d, fields, matches!(live.link, super::Link::Online), focus, layer, cx),
            None,
            cx,
        ),
        Dialog::SessionFork(d) => modal(
            "session-fork",
            448.,
            session_fork::render(d, &inputs[FORK_NAME], focus, cx),
            None,
            cx,
        ),
        Dialog::WorktreeNames(d) => modal(
            "worktree-names",
            512.,
            render_worktree_names(live, d, inputs, focus, cx),
            None,
            cx,
        ),
        Dialog::WorktreeRemove(d) => modal(
            "worktree-remove",
            448.,
            render_worktree_remove(d, focus, layer, cx),
            None,
            cx,
        ),
        Dialog::BulkRemove(d) => modal("worktrees-remove", 512., bulk_remove::render(d, focus, cx), None, cx),
        Dialog::EndOutside(d) => modal("end-outside", 448., render_end_outside(d, focus, layer, cx), None, cx),
        Dialog::DeviceRename(d, name) => modal(
            "device-rename",
            448.,
            devices::render_rename(d, name, focus, cx),
            None,
            cx,
        ),
        Dialog::DeviceRevoke(d) => modal("device-revoke", 448., devices::render_revoke(d, focus, cx), None, cx),
        Dialog::DeviceUpdate(d) => modal(
            "device-update",
            448.,
            devices::render_update(live, d, focus, cx),
            None,
            cx,
        ),
        Dialog::DeviceRegister(d) => modal(
            "device-register",
            448.,
            devices::register::render(server, d, focus, cx),
            None,
            cx,
        ),
        Dialog::RepoUnregister(d) => modal("repo-unregister", 448., repo_unregister::render(d, focus, cx), None, cx),
        Dialog::ScreenGrant(d) => modal(
            "screen-grant",
            448.,
            screen_grant::render(live, d, focus, cx),
            panel,
            cx,
        ),
        #[cfg(feature = "canary")]
        Dialog::SwitchAccount(d) => modal(
            "switch-account",
            448.,
            switch_account::render(live, d, focus, cx),
            panel,
            cx,
        ),
        // Drawn by [`super::clone_palette::render`], over the screen as the command palette is.
        Dialog::ClonePalette(_) => gpui::Empty.into_any_element(),
        Dialog::Plugin(d) => modal(
            "plugin-confirm",
            448.,
            plugin_confirm::render(live, d, focus, cx),
            None,
            cx,
        ),
        #[cfg(feature = "canary")]
        Dialog::PluginButton(d) => modal("plugin-button", 448., plugin_button::render(d, focus, cx), None, cx),
        // Drawn by `plugins_grid`, which knows how its plugin stands.
        Dialog::PluginDetail(_) => div().into_any_element(),
        Dialog::SessionRemove(d) => modal(
            "session-remove",
            448.,
            session_remove::render(live, d, focus, cx),
            None,
            cx,
        ),
        Dialog::SessionRename(d) => modal(
            "session-rename",
            448.,
            session_rename::render(d, inputs, focus, cx),
            None,
            cx,
        ),
        #[cfg(feature = "canary")]
        Dialog::BrowserData(d) => modal("browser-data", 448., browser_data::render(d, focus, cx), None, cx),
        #[cfg(feature = "canary")]
        Dialog::Schedule(d) => modal("schedule-dialog", 352., schedule::render(d, focus, cx), None, cx),
        Dialog::Reaction(d) => modal(
            "reaction-dialog",
            448.,
            reaction::render(live, d, inputs, focus, cx),
            None,
            cx,
        ),
    }
}

fn render_repos(live: &Live, d: &Repos, focus: &DialogFocus, layer: &Slots, cx: &Context<Root>) -> impl IntoElement {
    let machines = &live.machines.list;
    div()
        .flex()
        .flex_col()
        .gap_5()
        .child(title(
            i18n::text("dialogs-repos-title"),
            Some(
                info_tip_at(
                    "repos",
                    &i18n::text("dialogs-repos-title"),
                    i18n::text("dialogs-repos-note"),
                    focus.get(&Control::Tip),
                    cx,
                )
                .max_width(DIALOG_TIP),
            ),
            !d.busy.is_empty(),
            focus.get(&Control::Close),
            cx,
        ))
        .when(machines.is_empty(), |b| {
            b.child(
                div()
                    .tw_text_sm()
                    .text_color(MUTED_FG())
                    .child(i18n::text("dialogs-repos-no-server")),
            )
        })
        .children(machines.iter().map(|m| {
            let busy = d.busy_with(&m.id).is_some();
            // What went wrong and what was done, at the end of its section (gasho-web's `MachineRepos`).
            let said = |section: gpui::Div| {
                section
                    .children(error_text(d.errors.get(&m.id).cloned()))
                    .when_some(d.notices.get(&m.id).cloned(), |b, notice| {
                        b.child(div().tw_text_sm().text_color(rgb(EMERALD_400)).child(notice))
                    })
            };
            let section = div().flex().flex_col().gap_3().child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .tw_text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .child(m.name.clone())
                    .when(!m.connected, |b| {
                        b.child(
                            div()
                                .tw_text_xs()
                                .text_color(MUTED_FG())
                                .child(i18n::text("common-offline")),
                        )
                    }),
            );
            let note = |kind: &str, machine: &str, text: Cow<'static, str>| {
                div()
                    .debug_selector({
                        let id = format!("{kind}-{machine}");
                        move || id
                    })
                    .tw_text_xs()
                    .text_color(MUTED_FG())
                    .child(text)
            };
            // gasho-web's `repos === undefined`: a gasho-daemon too old to register any, or offline, which tells them
            // once it connects.
            let Some(repos) = &m.repos else {
                let (kind, text) = if m.connected {
                    ("repos-old", i18n::text("dialogs-repos-old"))
                } else {
                    ("repos-offline", i18n::text("dialogs-repos-offline"))
                };
                return section.child(note(kind, &m.id, text));
            };
            let section = if repos.is_empty() {
                section.child(note("repos-none", &m.id, i18n::text("dialogs-repos-none")))
            } else {
                // No taller than 184px (gasho-web's `max-h-[11.5rem]`), which cuts through a row so that it shows there
                // are more: the field below stays in view however many are registered.
                section.child(
                    div()
                        .id(SharedString::from(format!("registered-repos-{}", m.id)))
                        .debug_selector({
                            let id = format!("registered-repos-{}", m.id);
                            move || id
                        })
                        .max_h(px(184.))
                        .scroll_down()
                        .flex()
                        .flex_col()
                        .rounded(px(RADIUS_XL))
                        .border_1()
                        .border_color(border())
                        .children(repos.iter().enumerate().map(|(i, r)| {
                            let (machine, path) = (m.id.clone(), r.path.clone());
                            let enabled = m.connected && !busy;
                            let unregistering = d.busy.iter().any(|request| {
                                matches!(request.action, RepoAction::Unregister)
                                    && request.machine == m.id
                                    && request.path == r.path
                            });
                            let name = r.github.as_ref().map_or_else(
                                || basename(&r.path).trim_end_matches(".git").to_owned(),
                                |g| g.name.clone(),
                            );
                            div()
                                .debug_selector({
                                    let id = format!("registered-repo-{}-{}", m.id, r.path);
                                    move || id
                                })
                                .flex()
                                .items_center()
                                .gap_3()
                                .px_3()
                                .py_2()
                                .when(i > 0, |b| b.border_t_1().border_color(border()))
                                .child(icon("folder-git-2", 16., MUTED_FG()))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        // On one line, as gasho-web's `<span>` in its `<p>`: a block of gpui's
                                        // under the name would go to the next.
                                        .child(
                                            div()
                                                .debug_selector(|| "registered-repo-name".into())
                                                .flex()
                                                .items_end()
                                                .tw_text_sm()
                                                .child(div().min_w_0().truncate().child(name))
                                                .child(
                                                    div()
                                                        .debug_selector(|| "registered-repo-count".into())
                                                        .flex_none()
                                                        .tw_text_xs()
                                                        .text_color(MUTED_FG())
                                                        .child(i18n::in_a_row([
                                                            "",
                                                            &worktrees(r.worktrees.len() as u64),
                                                        ])),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .id(("registered-repo-path", i))
                                                .debug_selector(|| "registered-repo-path".into())
                                                .tooltip(super::tooltip::text(r.path.clone()))
                                                .truncate()
                                                .font_family(MONO)
                                                .tw_text_xs()
                                                .text_color(MUTED_FG())
                                                .child(mono_text(r.path.clone())),
                                        )
                                        .when_some(r.error.clone(), |b, e| {
                                            b.child(div().tw_text_xs().text_color(DESTRUCTIVE()).child(e))
                                        }),
                                )
                                .child(pressable_button(
                                    secondary(
                                        SharedString::from(format!("unregister-{}-{}", m.id, r.path)),
                                        i18n::text(if unregistering {
                                            "dialogs-repos-unregistering"
                                        } else {
                                            "dialogs-repos-unregister"
                                        }),
                                        enabled,
                                    )
                                    .h(px(32.))
                                    .px_3(),
                                    focus.get(&Control::Unregister(m.id.clone(), r.path.clone())),
                                    enabled,
                                    cx,
                                    move |this, _, cx| this.unregister_repo(&machine, &path, cx),
                                ))
                        }))
                        .scrollbars(),
                )
            };
            if !m.connected {
                return said(section);
            }
            let offered = offered_repos(m);
            let candidates = match (&m.folder_repos, focus.lists.get(&m.id)) {
                (None, _) => div()
                    .tw_text_xs()
                    .text_color(MUTED_FG())
                    .child(i18n::text("dialogs-repos-offers-old"))
                    .into_any_element(),
                (Some(found), _) if offered.is_empty() => div()
                    .tw_text_xs()
                    .text_color(MUTED_FG())
                    .child(none_offered(found))
                    .into_any_element(),
                // Its combobox is made as the dialog is kept in step, before it is drawn.
                (Some(_), None) => div().into_any_element(),
                (Some(_), Some(list)) => {
                    let search = list.combobox.read(cx).search_input().focus_handle(cx);
                    // Tab goes on through the dialog from the search box, which keeps the keys it is given.
                    div()
                        .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                            if event.keystroke.key == "tab"
                                && this.tab_dialog(event.keystroke.modifiers.shift, window, cx)
                            {
                                cx.stop_propagation();
                            }
                        }))
                        .child(
                            div()
                                .debug_selector(|| "repos-offered".into())
                                .relative()
                                .child(touch::typed(
                                    list.combobox.clone(),
                                    move |window, _| search.is_focused(window),
                                    |bounds, _| bounds,
                                ))
                                .children(touch::across_over("offered-across"))
                                .when(touch::on(), |b| b.child(search_menu(&list.combobox, cx))),
                        )
                        .into_any_element()
                }
            };
            let id = m.id.clone();
            let field = focus.repo_fields.get(&m.id).map(|field| {
                let ready = repos_ready(d, &m.id, field, cx);
                field_label(i18n::text("dialogs-repos-other-folder")).child(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            div()
                                .debug_selector({
                                    let id = format!("repo-field-{}", m.id);
                                    move || id
                                })
                                .flex_1()
                                .min_w_0()
                                // `disabled:opacity-60`, while its working server waits.
                                .when(d.busy_with(&m.id).is_some(), |b| b.opacity(0.6))
                                // Tab goes on through the dialog from the field.
                                .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                                    if event.keystroke.key == "tab"
                                        && this.tab_dialog(event.keystroke.modifiers.shift, window, cx)
                                    {
                                        cx.stop_propagation();
                                    }
                                }))
                                .child(field.clone()),
                        )
                        .child(pressable_button(
                            primary(
                                SharedString::from(format!("register-typed-{}", m.id)),
                                i18n::text("dialogs-repos-register"),
                                ready,
                            )
                            .gap(px(6.))
                            .flex_row_reverse()
                            .child(if d.registering(&m.id, true).is_some() {
                                anim::spinner(
                                    SharedString::from(format!("register-typed-spin-{}", m.id)),
                                    "loader-circle",
                                    16.,
                                    anim::dimmed(PRIMARY_FG()),
                                )
                                .over(layer)
                                .into_any_element()
                            } else {
                                icon("plus", 16., PRIMARY_FG()).into_any_element()
                            }),
                            focus.get(&Control::Register(m.id.clone())),
                            ready,
                            cx,
                            move |this, _, cx| this.register_typed(&id, cx),
                        )),
                )
            });
            said(
                section
                    .child(
                        div()
                            .tw_text_xs()
                            .text_color(MUTED_FG())
                            .child(i18n::text("dialogs-repos-offered")),
                    )
                    .child(candidates)
                    .children(field),
            )
        }))
}

/// How many worktrees a repository has, beside its name.
fn worktrees(count: u64) -> String {
    i18n::text_with("dialogs-repos-worktrees", [("count", i18n::plain(count))])
}

fn worktree_name_ready(d: &WorktreeName, inputs: &OverlayFields, cx: &App) -> bool {
    let field = inputs[WORKTREE_NAME].read(cx);
    let unchanged = field.text().trim() == d.current.as_deref().unwrap_or_default();
    d.busy.is_none() && !unchanged && !field.is_composing()
}

fn render_worktree_name(
    d: &WorktreeName,
    inputs: &OverlayFields,
    focus: &DialogFocus,
    cx: &Context<Root>,
) -> impl IntoElement {
    let busy = d.busy.is_some();
    let ready = worktree_name_ready(d, inputs, cx);
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .tw_text_base()
                .font_weight(FontWeight::SEMIBOLD)
                .child(i18n::text("common-rename")),
        )
        .child(
            div()
                .debug_selector(|| "worktree-name-says".into())
                .mt_2()
                .tw_text_sm()
                .text_color(MUTED_FG())
                .child(i18n::text("dialogs-worktree-name-note")),
        )
        .child(
            div()
                .id("worktree-name-place")
                .debug_selector(|| "worktree-name-place".into())
                .mt_3()
                .truncate()
                .font_family(MONO)
                .tw_text_xs()
                .text_color(MUTED_FG())
                .tooltip(super::tooltip::text(d.path.clone()))
                .child(mono_text(i18n::in_a_row([&d.origin, &d.machine_name]))),
        )
        .child(
            div()
                .mt_4()
                .child(field_label(i18n::text("common-name")).child(inputs[WORKTREE_NAME].clone())),
        )
        .children(error_text(d.error.clone()).map(|e| div().mt_2().child(e)))
        .child(
            div()
                .mt_5()
                .flex()
                .flex_wrap()
                .justify_end()
                .gap_2()
                .when(d.current.is_some(), |b| {
                    b.child(
                        pressable_button(
                            secondary("worktree-name-clear", i18n::text("dialogs-worktree-name-clear"), !busy),
                            focus.get(&Control::Clear),
                            !busy,
                            cx,
                            |this, _, cx| this.save_worktree_name(true, cx),
                        )
                        .mr_auto(),
                    )
                })
                .child(pressable_button(
                    secondary("worktree-name-cancel", i18n::text("common-cancel"), !busy),
                    focus.get(&Control::Cancel),
                    !busy,
                    cx,
                    |this, _, cx| this.close_modal(cx),
                ))
                .child(pressable_button(
                    primary("worktree-name-save", rename_label(busy), ready),
                    focus.get(&Control::Confirm),
                    ready,
                    cx,
                    |this, _, cx| this.save_worktree_name(false, cx),
                )),
        )
}

/// What the button of a dialog that renames says.
fn rename_label(busy: bool) -> Cow<'static, str> {
    i18n::text(if busy { "dialogs-renaming" } else { "dialogs-rename-run" })
}

fn render_worktree_names(
    live: &Live,
    d: &WorktreeNames,
    inputs: &OverlayFields,
    focus: &DialogFocus,
    cx: &Context<Root>,
) -> impl IntoElement {
    let busy = !d.busy.is_empty();
    let (search, replacement) = (inputs[NAMES_SEARCH].read(cx), inputs[NAMES_REPLACE].read(cx));
    let plan = plan_names(live, d, search.text(), replacement.text());
    let changes = name_changes(&plan);
    let ready = worktree_names_ready(d, changes, inputs, cx);
    let muted = |text: String| div().flex_1().min_w_0().truncate().text_color(MUTED_FG()).child(text);
    // A name, cut where it does not fit and told in full under the pointer.
    let named = |part: &'static str, i: usize, name: String| {
        div()
            .id((part, i))
            .debug_selector(move || format!("{part}-{i}"))
            .flex_1()
            .min_w_0()
            .truncate()
            .tooltip(super::tooltip::text(name.clone()))
            .child(name)
    };
    let rows = plan.into_iter().enumerate().map(|(i, p)| {
        let error = d.failed.get(&p.key).cloned().or(match &p.after {
            Renamed::Refused { error, .. } => Some(error.clone().into()),
            _ => None,
        });
        let after = match p.after {
            Renamed::Named(name) => named("worktree-names-after", i, name)
                .font_weight(FontWeight::MEDIUM)
                .into_any_element(),
            Renamed::Cleared => muted(i18n::text_with(
                "dialogs-worktree-names-cleared",
                [("branch", p.label.into())],
            ))
            .into_any_element(),
            Renamed::Refused { after, .. } => named("worktree-names-after", i, after).into_any_element(),
            Renamed::Unchanged => muted(i18n::text("dialogs-worktree-names-unchanged").into()).into_any_element(),
        };
        div()
            .px_2()
            .py(px(6.))
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(named("worktree-names-before", i, p.before))
                    .child(icon("arrow-right", 14., MUTED_FG()))
                    .child(after),
            )
            .children(error.map(|e| div().tw_text_xs().text_color(DESTRUCTIVE()).child(e)))
    });
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .tw_text_base()
                .font_weight(FontWeight::SEMIBOLD)
                .child(i18n::text_with(
                    "dialogs-worktree-names-title",
                    [("count", i18n::plain(d.keys.len()))],
                )),
        )
        .child(
            div()
                .debug_selector(|| "worktree-names-says".into())
                .mt_2()
                .tw_text_sm()
                .text_color(MUTED_FG())
                .child(i18n::text("dialogs-worktree-names-note")),
        )
        .child(
            div()
                .mt_4()
                .flex()
                .gap_3()
                .child(
                    field_label(i18n::text("dialogs-worktree-names-search"))
                        .flex_1()
                        .min_w_0()
                        .child(inputs[NAMES_SEARCH].clone()),
                )
                .child(
                    field_label(i18n::text("dialogs-worktree-names-replace"))
                        .flex_1()
                        .min_w_0()
                        .child(inputs[NAMES_REPLACE].clone()),
                ),
        )
        .child(
            div()
                .id("worktree-names-plan")
                .mt_3()
                .max_h(px(256.))
                .scroll_down()
                .p_1()
                .flex()
                .flex_col()
                .gap(px(2.))
                .rounded(px(RADIUS_LG))
                .border_1()
                .border_color(border())
                .children(rows)
                .scrollbars(),
        )
        .children(error_text(d.error.clone()).map(|e| div().mt_2().child(e)))
        .child(
            div()
                .mt_5()
                .flex()
                .justify_end()
                .gap_2()
                .child(pressable_button(
                    secondary("worktree-names-cancel", i18n::text("common-cancel"), !busy),
                    focus.get(&Control::Cancel),
                    !busy,
                    cx,
                    |this, _, cx| this.close_modal(cx),
                ))
                .child(pressable_button(
                    primary(
                        "worktree-names-save",
                        if !busy && changes > 0 {
                            i18n::text_with("dialogs-worktree-names-run", [("count", i18n::plain(changes))]).into()
                        } else {
                            rename_label(busy)
                        },
                        ready,
                    ),
                    focus.get(&Control::Confirm),
                    ready,
                    cx,
                    |this, _, cx| this.rename_worktrees(cx),
                )),
        )
}

fn changes_text(c: &WorktreeChanges) -> String {
    let counted = [
        ("dialogs-changes-uncommitted", c.uncommitted),
        ("dialogs-changes-unpushed", c.unpushed),
    ];
    let some = counted.into_iter().filter(|(_, count)| *count > 0);
    i18n::listed(some.map(|(id, count)| i18n::text_with(id, [("count", i18n::plain(count))])))
}

/// Why the worktree was kept, at its dialog's second press (gasho-web's `changesError`).
fn changes_error(c: &WorktreeChanges) -> String {
    i18n::text_with("dialogs-worktree-kept", [("changes", changes_text(c).into())])
}

/// Why the worktree cannot be removed now, for people; `None` when it can (gasho-web's `problemOf`).
pub(super) fn worktree_remove_problem(live: &Live, entry: &worktree::WorktreeEntry) -> Option<String> {
    if live.remove_in_turn.removing(&entry.key) {
        return Some(i18n::text("dialogs-worktree-removing").into());
    }
    match live.machines.list.iter().find(|m| m.id == entry.machine_id) {
        Some(machine) => remove_problem(machine, entry),
        None => Some(i18n::text("dialogs-worktree-server-gone").into()),
    }
}

/// 「ローカルのブランチ `branch` も消す」, the branch in the monospaced font (gasho-web's `<code className="font-mono">`).
/// GPUI cannot change the size of a run inside a text: it stays the text's, not gasho-web's `0.92em`.
fn delete_branch_label(branch: &str) -> Inlines {
    let (before, after) = i18n::around("dialogs-worktree-remove-branch", "branch", []);
    Inlines {
        text: format!("{before}{branch}{after}").into(),
        pieces: vec![Piece {
            range: before.len()..before.len() + branch.len(),
            style: HighlightStyle::default(),
            mono: true,
        }],
        ..Inlines::default()
    }
}

fn render_worktree_remove(
    d: &WorktreeRemove,
    focus: &DialogFocus,
    layer: &Slots,
    cx: &Context<Root>,
) -> impl IntoElement {
    let busy = d.busy.is_some();
    let n = d.sessions.len();
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .tw_text_base()
                .font_weight(FontWeight::SEMIBOLD)
                .child(i18n::text("dialogs-worktree-remove-title")),
        )
        .child(
            div()
                .mt_2()
                .flex()
                .debug_selector(|| "confirm-says".into())
                .flex_col()
                .gap(px(6.))
                .tw_text_sm()
                .text_color(MUTED_FG())
                .child(removal_text(n, d.other_agent, d.working))
                .when(n > 0, |b| {
                    b.child(i18n::text_with(
                        "dialogs-worktree-remove-kept",
                        [("server", d.machine_name.as_str().into())],
                    ))
                }),
        )
        .child(facts(&[
            Fact::path("common-folder", d.path.clone()),
            Fact {
                mono: true,
                ..Fact::text(
                    "common-branch",
                    (d.branch.clone()).unwrap_or_else(|| i18n::text("dialogs-worktree-no-branch").into()),
                )
            },
            Fact::text("dialogs-working-server", d.machine_name.clone()),
        ]))
        .when(n > 0, |b| {
            b.child(
                div()
                    .id("worktree-remove-sessions")
                    .debug_selector(|| "worktree-remove-sessions".into())
                    .mt_3()
                    .flex()
                    .flex_col()
                    // gasho-web's `max-h-48`: the rest scrolls.
                    .max_h(px(192.))
                    .scroll_down()
                    .p_1()
                    .rounded(px(RADIUS_LG))
                    .border_1()
                    .border_color(border())
                    .children(d.sessions.iter().map(|(id, name, color, ping)| {
                        div()
                            .debug_selector({
                                let id = format!("worktree-remove-session-{id}");
                                move || id
                            })
                            .flex()
                            .items_center()
                            .gap_2()
                            .px_2()
                            .py(px(6.))
                            .child(state_dot(
                                SharedString::from(format!("worktree-remove-ping-{id}")),
                                *color,
                                10.,
                                *ping,
                                Some(layer),
                            ))
                            .child(
                                div()
                                    .id(SharedString::from(format!("worktree-remove-name-{id}")))
                                    .debug_selector({
                                        let id = format!("worktree-remove-name-{id}");
                                        move || id
                                    })
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .tooltip(super::tooltip::text(name.clone()))
                                    .child(name.clone()),
                            )
                    }))
                    .scrollbars(),
            )
        })
        .when_some(d.branch.clone(), |b, branch| {
            b.child(checkbox(
                "delete-branch",
                d.delete_branch,
                !busy,
                focus.get(&Control::DeleteBranch),
                div()
                    .flex_1()
                    .min_w_0()
                    .child(rich_text("delete-branch-label", Rc::new(delete_branch_label(&branch)))),
                cx,
                Root::toggle_delete_branch,
            ))
        })
        .children(error_text(d.error.clone()).map(|e| div().mt_3().child(e)))
        .child(
            div()
                .mt_5()
                .flex()
                .justify_end()
                .gap_2()
                .child(pressable_button(
                    secondary("worktree-remove-cancel", i18n::text("common-cancel"), !busy),
                    focus.get(&Control::Cancel),
                    !busy,
                    cx,
                    |this, _, cx| this.close_modal(cx),
                ))
                .child(pressable_button(
                    danger(
                        "worktree-remove-run",
                        i18n::text(if busy {
                            "common-deleting"
                        } else if d.changes.is_some() {
                            "dialogs-worktree-remove-forced"
                        } else {
                            "common-delete-now"
                        }),
                        !busy,
                    ),
                    focus.get(&Control::Confirm),
                    !busy,
                    cx,
                    |this, _, cx| this.remove_worktree(cx),
                )),
        )
}

fn render_end_outside(d: &EndOutside, focus: &DialogFocus, layer: &Slots, cx: &Context<Root>) -> impl IntoElement {
    let busy = d.busy.is_some();
    let working = d.sessions.iter().any(|s| s.working);
    let can_end = !busy && !d.sessions.is_empty();
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .tw_text_base()
                .font_weight(FontWeight::SEMIBOLD)
                .child(i18n::text("dialogs-end-outside-title")),
        )
        .child(
            div()
                .mt_2()
                .flex()
                .flex_col()
                .gap(px(6.))
                .tw_text_sm()
                .text_color(MUTED_FG())
                .child(i18n::text(if working {
                    "dialogs-end-outside-working"
                } else {
                    "dialogs-end-outside-note"
                }))
                .child(i18n::text_with(
                    "dialogs-end-outside-kept",
                    [("server", d.machine_name.as_str().into())],
                )),
        )
        .child(
            div()
                .id("end-outside-list")
                .mt_3()
                .max_h(px(240.))
                .scroll_down()
                .flex()
                .flex_col()
                .p_1()
                .rounded(px(RADIUS_LG))
                .border_1()
                .border_color(border())
                .children(d.sessions.iter().map(|s| {
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_2()
                        .py(px(6.))
                        .child(state_dot(
                            SharedString::from(format!("end-outside-ping-{}", s.session_id)),
                            s.dot,
                            10.,
                            Ping::if_working(s.working),
                            Some(layer),
                        ))
                        .child({
                            let id = SharedString::from(format!("end-outside-{}", s.session_id));
                            div()
                                .id(id.clone())
                                .debug_selector(move || id.to_string())
                                .tooltip(super::tooltip::text(s.name.clone()))
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .child(s.name.clone())
                        })
                        .when_some(s.time.clone(), |b, t| {
                            b.child(
                                div()
                                    .flex_none()
                                    .whitespace_nowrap()
                                    .tw_text_xs()
                                    .text_color(MUTED_FG())
                                    .child(t),
                            )
                        })
                }))
                .scrollbars(),
        )
        .children(error_text(d.error.clone()).map(|e| div().mt_3().child(e)))
        .child(
            div()
                .mt_5()
                .flex()
                .justify_end()
                .gap_2()
                .child(pressable_button(
                    secondary("end-outside-cancel", i18n::text("common-cancel"), !busy),
                    focus.get(&Control::Cancel),
                    !busy,
                    cx,
                    |this, _, cx| this.close_modal(cx),
                ))
                .child(pressable_button(
                    danger(
                        "end-outside-run",
                        i18n::text(if busy {
                            "dialogs-end-outside-running"
                        } else {
                            "dialogs-end-outside-run"
                        }),
                        can_end,
                    ),
                    focus.get(&Control::Confirm),
                    can_end,
                    cx,
                    |this, _, cx| this.confirm_end_outside(cx),
                )),
        )
}

/// A line of [`facts`]: the id of its label, and its value, in the mono font or not, whole in its tooltip or not.
pub(super) struct Fact {
    label: &'static str,
    value: String,
    mono: bool,
    titled: bool,
}

impl Fact {
    pub(super) fn text(label: &'static str, value: String) -> Self {
        Self {
            label,
            value,
            mono: false,
            titled: false,
        }
    }

    /// A path: in the mono font, whole in its tooltip.
    pub(super) fn path(label: &'static str, value: String) -> Self {
        Self {
            mono: true,
            titled: true,
            ..Self::text(label, value)
        }
    }
}

/// What a dialog is about, in a box: each label, and its value after the longest label (gasho-web's `<dl>` of
/// `grid grid-cols-[auto_minmax(0,1fr)] gap-x-3 gap-y-1 text-xs`). GPUI's grid has no column as wide as its content: the
/// labels and the values are two columns of lines of one height.
pub(super) fn facts(lines: &[Fact]) -> gpui::Div {
    let column = || div().flex().flex_col().gap_1();
    div()
        .mt_3()
        .flex()
        .gap_3()
        .px_3()
        .py_2()
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(border())
        .tw_text_xs()
        .child(
            column()
                .flex_none()
                .text_color(MUTED_FG())
                .children(lines.iter().map(|f| div().child(i18n::text(f.label)))),
        )
        .child(column().flex_1().min_w_0().children(lines.iter().map(|f| {
            div()
                .id(f.label)
                .debug_selector(move || format!("fact-{}", f.label))
                .truncate()
                .when(f.mono, |b| b.font_family(MONO))
                .when(f.titled, |b| b.tooltip(super::tooltip::text(f.value.clone())))
                .child(mono_text(f.value.clone()))
        })))
}

/// What lies under the menus while one is open, over the rest of the window: as Radix's modal menus leave the page out
/// of the pointer's reach, nothing else is hovered or scrolled, and a press outside the menu only closes it. The menus
/// are deferred after it, of its priority or above.
pub(super) fn menu_backdrop(window: &mut Window, cx: &mut Context<Root>) -> impl IntoElement {
    // GPUI tells hover on a move: without one once it lies under the pointer, what it covers keeps the look it had
    // hovered, and a tooltip that waited to show there shows over the menu, until the pointer moves.
    window.use_keyed_state("menu-backdrop-moved", cx, |window, _| {
        window.on_next_frame(move_in_place)
    });
    deferred(
        div()
            .id("menu-backdrop")
            .debug_selector(|| "menu-backdrop".into())
            .absolute()
            .inset_0()
            .occlude()
            .on_any_mouse_down(cx.listener(|this, _, _, cx| {
                this.sidebar_view.as_mut(cx).close_menus();
                this.reactions.more_open = false;
                this.close_menu(cx);
            })),
    )
    .with_priority(1)
}

/// Moves the pointer where it is, as a browser does once what lies under the pointer changes (Chromium's fake mouse
/// move).
pub(super) fn move_in_place(window: &mut Window, cx: &mut App) {
    let event = MouseMoveEvent {
        position: window.mouse_position(),
        pressed_button: None,
        modifiers: window.modifiers(),
    };
    window.dispatch_event(PlatformInput::MouseMove(event), cx);
}

/// What an item of a right-click menu does: picked by a click, or by Enter or Space once the keys highlight it.
#[derive(Debug, Clone, PartialEq)]
pub enum MenuAction {
    RenameWorktree(String),
    RemoveWorktree(String),
    RenameWorktrees(Vec<String>),
    RemoveWorktrees(Vec<String>),
    Launch {
        tabs: bool,
        key: String,
        agent: &'static str,
        account: Option<String>,
    },
    /// Opens the launch form on the folder of the worktree of this key, with orchestration on (the trial feature
    /// orchestration).
    #[cfg(feature = "canary")]
    Orchestrate(String),
    UnregisterRepo {
        machine: String,
        path: String,
        title: String,
    },
    Session {
        machine: String,
        session_id: String,
        action: SessionAction,
    },
    /// The dialog that adds an account of the kind to the working server.
    AccountAdd {
        machine: String,
        provider: Provider,
    },
    /// Makes the account its kind's default.
    AccountDefault {
        machine: String,
        agent: &'static str,
        account: String,
    },
    /// Sets whether Claude Code's account is in the Cyber Verification Program (`enabled`, what it becomes).
    AccountCvp {
        machine: String,
        agent: &'static str,
        account: String,
        enabled: bool,
    },
    /// Asks to log the account out (an API connection: to remove it).
    AccountLogout {
        machine: String,
        agent: &'static str,
        account: String,
    },
    /// Asks to update the Gasho server or a working server, or to put it back to its previous version.
    DeviceUpdate(UpdateTarget),
    /// Renames a device, by id.
    DeviceRename(String),
    /// Asks to revoke a device's registration, by id.
    DeviceRevoke(String),
}

/// What the items of `menu` do, in the order they show: `None` for one that cannot be used now. Empty once what it
/// was opened on is gone.
pub fn menu_actions(live: &Live, menu: &Menu) -> Vec<Option<MenuAction>> {
    match menu {
        Menu::Worktree(key) => {
            let entries = live.machines.list.worktrees();
            let Some(entry) = entries.iter().find(|e| e.key == *key) else {
                return vec![];
            };
            let removable = worktree_remove_problem(live, entry).is_none();
            vec![
                Some(MenuAction::RenameWorktree(key.clone())),
                removable.then(|| MenuAction::RemoveWorktree(key.clone())),
            ]
        }
        #[cfg(feature = "canary")]
        Menu::WorktreeInRepo {
            key,
            machine,
            path,
            title,
        } => super::sidebar::add_repo::worktree_menu_actions(live, key, machine, path, title),
        Menu::Worktrees(keys) => vec![
            Some(MenuAction::RenameWorktrees(keys.clone())),
            BulkRemove::can_remove(&live.machines.list, &live.remove_in_turn, keys)
                .then(|| MenuAction::RemoveWorktrees(keys.clone())),
        ],
        Menu::Launch(key) | Menu::TabLaunch(key) => {
            let tabs = matches!(menu, Menu::TabLaunch(_));
            let entries = live.machines.list.worktrees();
            let Some(machine) = entries
                .iter()
                .find(|e| e.key == *key)
                .and_then(|e| live.machines.list.iter().find(|m| m.id == e.machine_id))
            else {
                return vec![];
            };
            let (_, items, _) = super::sidebar::launch_menu_items(machine, key);
            items
                .into_iter()
                .map(|item| {
                    item.enabled.then_some(MenuAction::Launch {
                        tabs,
                        key: item.key,
                        agent: item.agent,
                        account: item.account,
                    })
                })
                .chain(super::trial::launch_menu_action(machine, key).map(Some))
                .collect()
        }
        Menu::Repo { machine, path, title } => {
            let Some(m) = live.machines.list.iter().find(|m| m.id == *machine) else {
                return vec![];
            };
            vec![
                worktree::unregister_problem(m, path)
                    .is_none()
                    .then(|| MenuAction::UnregisterRepo {
                        machine: machine.clone(),
                        path: path.clone(),
                        title: title.clone(),
                    }),
            ]
        }
        Menu::Session { machine, session_id } => {
            let Some((m, s)) = live.machines.session(machine, session_id) else {
                return vec![];
            };
            let ok = session_actions_unavailable(m).is_none() && s.managed;
            let action = |action| MenuAction::Session {
                machine: machine.clone(),
                session_id: session_id.clone(),
                action,
            };
            let mut actions = vec![ok.then(|| action(SessionAction::Rename))];
            if m.can_do(s.agent(), "fork") {
                actions.push((ok && m.can_launch).then(|| action(SessionAction::Fork)));
            }
            if let Some(pin) = pin_action(live, s) {
                actions.push((m.connected && m.can_pin_sessions).then(|| action(pin)));
            }
            actions.push(ok.then(|| action(SessionAction::Remove)));
            actions
        }
        Menu::AccountAdd { machine } => {
            let Some(m) = live.machines.list.iter().find(|m| m.id == *machine) else {
                return vec![];
            };
            Provider::ALL
                .into_iter()
                .map(|provider| {
                    unified::adds(m, provider).then(|| MenuAction::AccountAdd {
                        machine: machine.clone(),
                        provider,
                    })
                })
                .collect()
        }
        Menu::Account {
            machine,
            agent,
            account,
        } => {
            let Some(a) = account_of(live, machine, agent, account) else {
                return vec![];
            };
            let mut actions = vec![];
            if account_can_default(a) {
                actions.push(Some(MenuAction::AccountDefault {
                    machine: machine.clone(),
                    agent,
                    account: account.clone(),
                }));
            }
            if let Some(on) = account_cvp(&live.machines, machine, agent, a, gasho_gpui::trial::CVP_MODEL_LABEL) {
                actions.push(Some(MenuAction::AccountCvp {
                    machine: machine.clone(),
                    agent,
                    account: account.clone(),
                    enabled: !on,
                }));
            }
            actions.push(Some(MenuAction::AccountLogout {
                machine: machine.clone(),
                agent,
                account: account.clone(),
            }));
            actions
        }
        Menu::DeviceCard { card, running } => (devices::cards::card_items(live, card.as_deref(), *running).into_iter())
            .map(|item| item.action)
            .collect(),
    }
}

fn account_of<'a>(live: &'a Live, machine: &str, agent: &str, account: &str) -> Option<&'a AgentAccount> {
    let m = live.machines.list.iter().find(|m| m.id == machine)?;
    m.agent_accounts(agent)?.accounts.iter().find(|a| a.id == account)
}

/// Whether the account is set as in the Cyber Verification Program, where its 「…」 switches it: Claude Code's, not an
/// API connection, on a working server that keeps it ([`MachineInfo::can_set_account_cvp`]), while the trial feature
/// cvp-model-label is `on` ([`gasho_gpui::trial::CVP_MODEL_LABEL`], 4rtofl/Gasho.Epic#1069).
fn account_cvp(
    machines: &gasho_gpui::state::Machines,
    machine: &str,
    agent: &str,
    a: &AgentAccount,
    on: bool,
) -> Option<bool> {
    let keeps = machines.list.iter().any(|m| m.id == machine && m.can_set_account_cvp);
    (keeps && agent == CLAUDE && a.api.is_none() && on).then(|| a.cvp.unwrap_or(false))
}

/// Whether an account can be made its kind's default from its 「…」: logged in, not the default, not an API connection.
fn account_can_default(a: &AgentAccount) -> bool {
    !a.is_default && a.api.is_none() && a.status == "available"
}

/// Where the keys move the highlight among the items `usable` from `at` (Radix's menus): ↓ to the next, ↑ to the one
/// before, from none to the first or the last, not round the ends; Home and End to the ends. What cannot be used is
/// passed over.
pub(super) fn menu_step(usable: &[bool], at: Option<usize>, key: &str) -> Option<usize> {
    let mut usable_at = usable.iter().enumerate().filter(|(_, u)| **u).map(|(i, _)| i);
    match key {
        "home" => usable_at.next(),
        "end" => usable_at.next_back(),
        "down" => match at {
            None => usable_at.next(),
            Some(at) => usable_at.find(|&i| i > at).or(Some(at)),
        },
        "up" => match at {
            None => usable_at.next_back(),
            Some(at) => usable_at.rfind(|&i| i < at).or(Some(at)),
        },
        _ => at,
    }
}

/// An item of a menu that says what it does without an icon (gasho-web's `MENU_ITEM` with text alone).
fn text_item(
    id: impl Into<gpui::ElementId>,
    label: impl IntoElement,
    enabled: bool,
    highlighted: bool,
) -> Hovered<gpui::Stateful<gpui::Div>> {
    div()
        .id(id)
        .flex()
        .items_center()
        .px(px(10.))
        .py(px(6.))
        .rounded(px(RADIUS_LG))
        .child(div().min_w_0().truncate().child(label))
        .when(!enabled, |b| b.opacity(0.4))
        .when(enabled, |b| b.cursor_pointer())
        .when(highlighted, |b| b.bg(HIGHLIGHT()))
        .hover_now(move |b| if enabled { b.bg(HIGHLIGHT()) } else { b })
}

/// The top of a worktree's menu: its name, and what the name stands in for, as gasho-web's menu shows it where no
/// pointer hovers.
fn worktree_header(entry: &worktree::WorktreeEntry) -> gpui::Div {
    div()
        .max_w(px(288.))
        .px(px(10.))
        .pt_1()
        .pb(px(6.))
        .tw_text_xs()
        .text_color(MUTED_FG())
        .child(div().truncate().child(entry.title().to_owned()))
        .when(entry.name.is_some(), |b| {
            b.child(
                div()
                    .truncate()
                    .font_family(MONO)
                    .text_size(px(11.))
                    .child(mono_text(entry.origin())),
            )
        })
}

pub(super) fn menu_item(
    id: &'static str,
    name: &'static str,
    label: impl Into<SharedString>,
    enabled: bool,
    destructive: bool,
    highlighted: bool,
) -> Hovered<gpui::Stateful<gpui::Div>> {
    let color = if destructive {
        DESTRUCTIVE_ON_RED()
    } else {
        FOREGROUND()
    };
    let lit = match (enabled, destructive) {
        (false, _) => None,
        (true, true) => Some(soft(RED_500)),
        (true, false) => Some(HIGHLIGHT()),
    };
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(10.))
        .py(px(6.))
        .rounded(px(RADIUS_LG))
        .text_color(rgb(color))
        .when(!enabled, |b| b.opacity(0.4))
        .when(enabled, |b| b.cursor_pointer())
        .when_some(lit.filter(|_| highlighted), |b, bg| b.bg(bg))
        .hover_now(move |b| match lit {
            Some(bg) => b.bg(bg),
            None => b,
        })
        .child(icon(name, 16., rgb(if destructive { color } else { MUTED_FG() })))
        .child(label.into())
}

/// 「CVP が有効」 of an account's menu (gasho-web's `CheckboxItem`): what it does under its name, and a switch 28 by 16
/// at its right, both it and the shield green while it is `on`.
fn cvp_item(on: bool, highlighted: bool) -> Hovered<gpui::Stateful<gpui::Div>> {
    div()
        .id("menu-account-cvp")
        .debug_selector(|| "menu-account-cvp".into())
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(10.))
        .py(px(6.))
        .rounded(px(RADIUS_LG))
        .cursor_pointer()
        .when(highlighted, |b| b.bg(HIGHLIGHT()))
        .hover_now(|b| b.bg(HIGHLIGHT()))
        .child(icon("shield-check", 16., if on { rgb(EMERALD) } else { MUTED_FG() }))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(i18n::text("dialogs-menu-account-cvp"))
                .child(
                    div()
                        .debug_selector(|| "menu-account-cvp-note".into())
                        .text_size(px(11.))
                        .line_height(px(16.))
                        .text_color(MUTED_ON_GRAY())
                        .child(i18n::text("dialogs-menu-account-cvp-note")),
                ),
        )
        .child(
            div()
                .debug_selector(|| "menu-account-cvp-switch".into())
                .relative()
                .flex_none()
                .w(px(28.))
                .h(px(16.))
                .rounded_full()
                .bg(if on { rgb(EMERALD) } else { SURFACE_HOVER() })
                .child(
                    div()
                        .absolute()
                        .top(px(2.))
                        .left(px(if on { 14. } else { 2. }))
                        .size(px(12.))
                        .rounded_full()
                        .bg(rgb(0xffffff)),
                ),
        )
}

/// The item `i` of the menu: a click does what it does, and the pointer over it highlights it, from where the keys go
/// on (Radix's `onPointerMove`).
fn menu_entry(
    item: Hovered<gpui::Stateful<gpui::Div>>,
    i: usize,
    action: Option<MenuAction>,
    cx: &Context<Root>,
) -> Hovered<gpui::Stateful<gpui::Div>> {
    let usable = action.is_some();
    item.on_mouse_move(cx.listener(move |this, _, _, cx| {
        if let Some(open) = this.menu.as_mut()
            && usable
            && open.highlight != Some(i)
        {
            open.highlight = Some(i);
            cx.notify();
        }
    }))
    .when_some(action, |b, action| {
        b.on_click(cx.listener(move |this, _, window, cx| this.run_menu_action(action.clone(), window, cx)))
    })
}

pub fn render_menu(live: &Live, open: &OpenMenu, cx: &Context<Root>) -> AnyElement {
    let header = |text: String| {
        div()
            .px(px(10.))
            .pt_1()
            .pb(px(6.))
            .truncate()
            .tw_text_xs()
            .text_color(MUTED_FG())
            .child(text)
    };
    let separator = || div().mx_1().my_1().h(px(1.)).bg(border());
    let note = |text: String| {
        div()
            .max_w(px(240.))
            .px(px(10.))
            .pt(px(6.))
            .pb_1()
            .tw_text_xs()
            .text_color(MUTED_FG())
            .child(text)
    };
    let actions = menu_actions(live, &open.menu);
    let lit = |i: usize| open.highlight == Some(i);
    let entry = |item, i: usize| menu_entry(item, i, actions.get(i).cloned().flatten(), cx);
    let usable = |i: usize| actions.get(i).is_some_and(Option::is_some);
    let content = match &open.menu {
        Menu::Worktree(key) => {
            let entries = live.machines.list.worktrees();
            let Some(entry_of) = entries.iter().find(|e| e.key == *key) else {
                return div().into_any_element();
            };
            let problem = worktree_remove_problem(live, entry_of);
            div()
                .child(worktree_header(entry_of))
                .child(entry(
                    menu_item(
                        "menu-worktree-rename",
                        "pencil",
                        i18n::text("dialogs-menu-rename"),
                        true,
                        false,
                        lit(0),
                    ),
                    0,
                ))
                .child(separator())
                .child(entry(
                    menu_item(
                        "menu-worktree-remove",
                        "trash-2",
                        i18n::text("dialogs-menu-delete"),
                        usable(1),
                        true,
                        lit(1),
                    ),
                    1,
                ))
                .when_some(problem, |b, problem| b.child(note(problem)))
        }
        #[cfg(feature = "canary")]
        Menu::WorktreeInRepo {
            key,
            machine,
            path,
            title,
        } => {
            let entries = live.machines.list.worktrees();
            let Some(entry_of) = entries.iter().find(|e| e.key == *key) else {
                return div().into_any_element();
            };
            let machine = live.machines.list.iter().find(|m| m.id == *machine);
            let kept = machine.and_then(|m| worktree::unregister_problem(m, path));
            let problem = worktree_remove_problem(live, entry_of);
            div()
                .child(worktree_header(entry_of))
                .child(entry(
                    menu_item(
                        "menu-worktree-rename",
                        "pencil",
                        i18n::text("dialogs-menu-rename"),
                        true,
                        false,
                        lit(0),
                    ),
                    0,
                ))
                .child(entry(
                    menu_item(
                        "menu-worktree-unregister",
                        "circle-minus",
                        i18n::text_with("dialogs-menu-unregister-named", [("name", title.as_str().into())]),
                        usable(1),
                        true,
                        lit(1),
                    )
                    .debug_selector(|| "menu-worktree-unregister".into()),
                    1,
                ))
                .when_some(kept, |b, kept| b.child(note(kept)))
                .child(separator())
                .child(entry(
                    menu_item(
                        "menu-worktree-remove",
                        "trash-2",
                        i18n::text("dialogs-menu-delete"),
                        usable(2),
                        true,
                        lit(2),
                    ),
                    2,
                ))
                .when_some(problem, |b, problem| b.child(note(problem)))
        }
        Menu::Worktrees(keys) => div()
            .child(header(i18n::text_with(
                "dialogs-menu-worktrees",
                [("count", i18n::plain(keys.len()))],
            )))
            .child(entry(
                menu_item(
                    "menu-worktrees-rename",
                    "pencil",
                    i18n::text("dialogs-menu-rename"),
                    true,
                    false,
                    lit(0),
                ),
                0,
            ))
            .child(separator())
            .child(entry(
                menu_item(
                    "menu-worktrees-remove",
                    "trash-2",
                    i18n::text("dialogs-menu-delete"),
                    usable(1),
                    true,
                    lit(1),
                ),
                1,
            ))
            .when(!usable(1), |b| {
                b.child(note(i18n::text("dialogs-menu-worktrees-kept").into()))
            }),
        Menu::Launch(key) | Menu::TabLaunch(key) => {
            let entries = live.machines.list.worktrees();
            let Some(machine) = entries
                .iter()
                .find(|e| e.key == *key)
                .and_then(|e| live.machines.list.iter().find(|m| m.id == e.machine_id))
            else {
                return div().into_any_element();
            };
            let (label, items, problems) = super::sidebar::launch_menu_items(machine, key);
            let agents = items.len();
            div()
                .when(agents > 0, |b| b.child(header(label.into_owned())))
                .children(items.into_iter().enumerate().map(|(i, item)| {
                    // The account in the muted color after the agent (gasho-web's `text-muted-foreground` span).
                    let from = item.label.len();
                    let label = match item.account_name {
                        Some(name) => format!("{}{}", item.label, i18n::in_a_row(["", &name])),
                        None => item.label.to_string(),
                    };
                    let muted = from..label.len();
                    let label = StyledText::new(label).with_highlights([(
                        muted,
                        HighlightStyle {
                            color: Some(MUTED_FG().into()),
                            ..HighlightStyle::default()
                        },
                    )]);
                    entry(text_item(("menu-launch", i), label, item.enabled, lit(i)), i)
                }))
                .children(problems.into_iter().map(note))
                .when_some(super::trial::launch_menu_item(machine, lit(agents)), |b, item| {
                    b.when(agents > 0, |b| b.child(separator())).child(entry(item, agents))
                })
        }
        Menu::Repo { machine, path, title } => {
            let Some(m) = live.machines.list.iter().find(|m| m.id == *machine) else {
                return div().into_any_element();
            };
            let problem = worktree::unregister_problem(m, path);
            let place = i18n::in_a_row([&m.name, path]);
            div()
                .child(
                    div()
                        .max_w(px(288.))
                        .px(px(10.))
                        .pt_1()
                        .pb(px(6.))
                        .tw_text_xs()
                        .text_color(MUTED_FG())
                        .child(div().truncate().child(title.clone()))
                        .child(
                            div()
                                .id("menu-repo-place")
                                .truncate()
                                .font_family(MONO)
                                .text_size(px(11.))
                                .child(mono_text(place))
                                .tooltip(super::tooltip::text(path.clone())),
                        ),
                )
                .child(separator())
                .child(entry(
                    menu_item(
                        "menu-repo-unregister",
                        "circle-minus",
                        i18n::text("dialogs-menu-unregister"),
                        usable(0),
                        true,
                        lit(0),
                    ),
                    0,
                ))
                .when_some(problem, |b, problem| b.child(note(problem)))
        }
        Menu::Session { machine, session_id } => {
            let Some((m, s)) = live.machines.session(machine, session_id) else {
                return div().into_any_element();
            };
            let unavailable = session_actions_unavailable(m);
            let fork = m.can_do(s.agent(), "fork");
            let pin = pin_action(live, s).is_some();
            let pin_at = 1 + usize::from(fork);
            let remove = pin_at + usize::from(pin);
            div()
                .child(header(gasho_gpui::dashboard::session_label(s)))
                .child(entry(
                    menu_item(
                        "menu-session-rename",
                        "pencil",
                        i18n::text("dialogs-menu-rename"),
                        usable(0),
                        false,
                        lit(0),
                    ),
                    0,
                ))
                .children(fork.then(|| {
                    entry(
                        menu_item(
                            "menu-session-fork",
                            "git-fork",
                            i18n::text("dialogs-menu-fork"),
                            usable(1),
                            false,
                            lit(1),
                        ),
                        1,
                    )
                }))
                .when(pin, |b| {
                    let (name, label) = if s.pinned {
                        ("pin-off", i18n::text("dialogs-menu-unpin"))
                    } else {
                        ("pin", i18n::text("dialogs-menu-pin"))
                    };
                    let item = menu_item("menu-session-pin", name, label, usable(pin_at), false, lit(pin_at));
                    b.child(entry(item.debug_selector(|| "menu-session-pin".into()), pin_at))
                })
                .child(separator())
                .child(entry(
                    menu_item(
                        "menu-session-remove",
                        "trash-2",
                        i18n::text("dialogs-menu-delete"),
                        usable(remove),
                        true,
                        lit(remove),
                    ),
                    remove,
                ))
                .when_some(unavailable, |b, text| b.child(note(text)))
        }
        Menu::AccountAdd { machine } => {
            let Some(m) = live.machines.list.iter().find(|m| m.id == *machine) else {
                return div().into_any_element();
            };
            div()
                .child(
                    div()
                        .px(px(10.))
                        .pt_1()
                        .pb(px(6.))
                        .truncate()
                        .text_size(px(11.))
                        .line_height(px(16.))
                        .text_color(MUTED_FG())
                        .child(i18n::text_with(
                            "dialogs-menu-account-add",
                            [("server", m.name.as_str().into())],
                        )),
                )
                .children(Provider::ALL.into_iter().enumerate().map(|(i, provider)| {
                    let can = usable(i);
                    let item = div()
                        .id(("menu-account-add", i))
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .px(px(10.))
                        .py(px(6.))
                        .rounded(px(RADIUS_LG))
                        .child(unified::provider_mark(provider, 16.))
                        .child(
                            div().flex_1().min_w_0().child(provider.name()).child(
                                div()
                                    .truncate()
                                    .text_size(px(11.))
                                    .line_height(px(16.))
                                    .text_color(MUTED_ON_GRAY())
                                    .child(if can {
                                        SharedString::from(provider.how())
                                    } else {
                                        i18n::text("dialogs-menu-account-add-old").into()
                                    }),
                            ),
                        )
                        .when(!can, |b| b.opacity(0.6))
                        .when(can, |b| b.cursor_pointer())
                        .when(can && lit(i), |b| b.bg(HIGHLIGHT()))
                        .hover_now(move |b| if can { b.bg(HIGHLIGHT()) } else { b });
                    entry(item, i)
                }))
        }
        Menu::Account {
            machine,
            agent,
            account,
        } => {
            let Some(a) = account_of(live, machine, agent, account) else {
                return div().into_any_element();
            };
            let api = a.api.is_some();
            let default = account_can_default(a);
            let cvp = account_cvp(&live.machines, machine, agent, a, gasho_gpui::trial::CVP_MODEL_LABEL);
            let cvp_at = usize::from(default);
            let logout = cvp_at + usize::from(cvp.is_some());
            let provider = live
                .machines
                .list
                .iter()
                .find(|m| m.id == *machine)
                .and_then(|m| {
                    unified::listed(m)
                        .into_iter()
                        .find(|l| l.agent == *agent && l.account.id == *account)
                })
                .map_or(Provider::Claude, |l| l.provider);
            div()
                .when(default, |b| {
                    b.child(entry(
                        menu_item(
                            "menu-account-default",
                            "check",
                            i18n::text_with("dialogs-menu-account-default", [("provider", provider.name().into())]),
                            true,
                            false,
                            lit(0),
                        )
                        .debug_selector(|| "menu-account-default".into()),
                        0,
                    ))
                    .when(cvp.is_some(), |b| b.child(separator()))
                })
                .when_some(cvp, |b, on| b.child(entry(cvp_item(on, lit(cvp_at)), cvp_at)))
                .when(logout > 0, |b| b.child(separator()))
                .child(entry(
                    menu_item(
                        "menu-account-logout",
                        if api { "trash-2" } else { "log-out" },
                        i18n::text(if api {
                            "dialogs-menu-account-remove"
                        } else {
                            "dialogs-menu-account-logout"
                        }),
                        true,
                        true,
                        lit(logout),
                    )
                    .debug_selector(|| "menu-account-logout".into()),
                    logout,
                ))
        }
        Menu::DeviceCard { card, running } => div().children(
            (devices::cards::card_items(live, card.as_deref(), *running).into_iter())
                .enumerate()
                .map(|(i, item)| {
                    let enabled = item.action.is_some();
                    let item = text_item(("menu-device-card", i), item.label, enabled, lit(i))
                        .when(item.danger, |b| b.text_color(rgb(RED_400)));
                    entry(item, i)
                }),
        ),
    };
    deferred(
        anchored()
            .anchor(open.anchor)
            .position(open.at)
            .snap_to_window_with_margin(px(8.))
            .child(touch::fit(
                enter::panel(
                    open.entrance(),
                    div().min_w(px(208.)).max_w(px(288.)).flex().flex_col(),
                    div()
                        .rounded(px(RADIUS_XL))
                        .border_1()
                        .border_color(border())
                        .bg(SURFACE())
                        .shadow(TwShadow::Xl.layers()),
                    div()
                        .id("context-menu")
                        .debug_selector(|| "context-menu".into())
                        .occlude()
                        .p(px(6.))
                        .border_1()
                        .border_color(gpui::transparent_black())
                        .tw_text_sm()
                        .text_color(FOREGROUND())
                        .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close_menu(cx)))
                        // The pointer leaving the items leaves none highlighted (Radix's `onPointerLeave`).
                        .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                            if !*hovered && let Some(open) = this.menu.as_mut().filter(|o| o.highlight.is_some()) {
                                open.highlight = None;
                                cx.notify();
                            }
                        }))
                        .child(content),
                ),
                8.,
            )),
    )
    .with_priority(MENU_PRIORITY)
    .into_any_element()
}

impl Root {
    /// Does what an item of the open menu does: the menu closes first.
    pub(super) fn run_menu_action(&mut self, action: MenuAction, window: &mut Window, cx: &mut Context<Self>) {
        self.menu = None;
        match action {
            MenuAction::RenameWorktree(key) => self.open_worktree_name(&key, window, cx),
            MenuAction::RemoveWorktree(key) => self.open_worktree_remove(&key, cx),
            MenuAction::RenameWorktrees(keys) => {
                if self.open_worktree_names(keys, cx) {
                    window.focus(&self.focus(NAMES_SEARCH, cx), cx);
                }
            }
            MenuAction::RemoveWorktrees(keys) => self.open_bulk_remove(&keys, cx),
            MenuAction::Launch {
                tabs,
                key,
                agent,
                account,
            } => {
                if tabs {
                    self.launch_in_worktree_as(Some(agent), account, cx);
                } else {
                    self.launch_in(&key, Some(agent), account, cx);
                }
            }
            #[cfg(feature = "canary")]
            MenuAction::Orchestrate(key) => self.open_orchestration(&key, cx),
            MenuAction::UnregisterRepo { machine, path, title } => {
                self.open_repo_unregister(&machine, &path, &title, cx)
            }
            MenuAction::Session {
                machine,
                session_id,
                action,
            } => self.session_action(&machine, &session_id, action, window, cx),
            MenuAction::AccountAdd { machine, provider } => self.open_account_add(&machine, provider, window, cx),
            MenuAction::AccountDefault {
                machine,
                agent,
                account,
            } => self.account_default(&machine, agent, &account, cx),
            MenuAction::AccountCvp {
                machine,
                agent,
                account,
                enabled,
            } => self.account_cvp(&machine, agent, &account, enabled, cx),
            MenuAction::AccountLogout {
                machine,
                agent,
                account,
            } => self.account_logout(&machine, agent, &account, cx),
            action @ (MenuAction::DeviceUpdate(_) | MenuAction::DeviceRename(_) | MenuAction::DeviceRevoke(_)) => {
                self.run_card_action(action, window, cx)
            }
        }
        cx.notify();
    }

    /// The keys of the open menu (Radix's `ContextMenu`): ↑↓, Home and End move the highlight, Enter and Space do
    /// what the item highlighted does. Whether it took the key.
    pub(super) fn menu_key(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        let Some(open) = &self.menu else {
            return false;
        };
        let actions = menu_actions(live, &open.menu);
        match key {
            "up" | "down" | "home" | "end" => {
                let usable: Vec<bool> = actions.iter().map(Option::is_some).collect();
                let next = menu_step(&usable, open.highlight, key);
                if let Some(open) = &mut self.menu {
                    open.highlight = next;
                }
                cx.notify();
                true
            }
            "enter" | "space" => {
                if let Some(action) = open.highlight.and_then(|i| actions.get(i).cloned().flatten()) {
                    self.run_menu_action(action, window, cx);
                }
                true
            }
            _ => false,
        }
    }

    /// A right-click menu or the sidebar's filter takes the keys as it opens, and gives them back to what had them once
    /// it closes (Radix's `ContextMenu` and `DropdownMenu`). A dialog opened from it gives them back there too as it
    /// closes.
    pub(super) fn sync_menu_focus(&mut self, window: &mut Window, cx: &mut App) {
        let open = self.menu.is_some()
            || self.sidebar_view.read(cx).filter_open
            || self.sidebar_view.read(cx).more_open
            || self.reactions.more_open;
        if open && !self.menu_keys {
            self.menu_keys = true;
            self.menu_opener = window.focused(cx).filter(|f| *f != self.focus);
            window.focus(&self.focus, cx);
        } else if !open && self.menu_keys {
            self.menu_keys = false;
            let Some(opener) = self.menu_opener.take() else {
                return;
            };
            if self.dialog_open(cx) {
                if self.dialog_opener.as_ref().is_none_or(|f| *f == self.focus) {
                    self.dialog_opener = Some(opener);
                }
            } else if self.focus.is_focused(window) {
                window.focus(&opener, cx);
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionAction {
    Rename,
    Fork,
    /// Pins the session's tab, at once, without a dialog (the trial feature session-tab-pin).
    Pin,
    /// Unpins it, the same way.
    Unpin,
    Remove,
}

/// What the menu of a session's tab has between 「フォーク…」 and 「削除…」 (gasho-web's `onPin`), in Gasho Canary
/// (session-tab-pin): 「固定を解除」 on a pinned tab, else 「タブを固定」, but none on the tab of a
/// session a Reaction started, which is not pinned from it, nor while the sessions have no tabs.
fn pin_action(live: &Live, session: &SessionInfo) -> Option<SessionAction> {
    if !gasho_gpui::trial::SESSION_TAB_PIN || super::trial::hides_session_tabs(live) {
        None
    } else if session.pinned {
        Some(SessionAction::Unpin)
    } else if session.reaction_id.is_none() {
        Some(SessionAction::Pin)
    } else {
        None
    }
}

/// Opening, closing and answering the dialogs and the menus.
impl Root {
    pub(super) fn live_mut(&mut self) -> Option<&mut Live> {
        match &mut self.screen {
            Screen::Connected(live) => Some(live),
            _ => None,
        }
    }

    /// Whether a dialog, or the settings in one, is open over the screen, which has neither the keys nor the mouse.
    pub(super) fn modal_open(&self, cx: &App) -> bool {
        self.dialog_open(cx) || trial::settings_modal_open(self)
    }

    /// Whether a dialog is open over the screen, and over the settings where they are in one.
    pub(super) fn dialog_open(&self, cx: &App) -> bool {
        matches!(&self.screen, Screen::Connected(live)
            if live.dialog(cx).is_some() || live.launch_open.dialog)
    }

    /// Closes the dialog open, unless something waits for its answer.
    pub(super) fn close_modal(&mut self, cx: &mut Context<Self>) {
        if super::trial::back_to_plugin_detail(self, cx) {
            return;
        }
        let Some(live) = self.live_mut() else {
            return;
        };
        match live.dialog(cx) {
            Some(Dialog::AccountAdd(d, _)) if !d.busy() => {
                self.account_add_closing(cx);
                if let Some(live) = self.live_mut() {
                    live.drop_dialog(cx);
                }
            }
            Some(dialog) if !dialog.busy() => live.drop_dialog(cx),
            Some(_) => {}
            None if live.launch_open.dialog => self.close_launcher(cx),
            None => {}
        }
        cx.notify();
    }

    pub(super) fn open_dialog(&mut self, dialog: Dialog, cx: &mut Context<Self>) {
        if !matches!(self.screen, Screen::Connected(_)) {
            return;
        }
        self.dialog_opener = None;
        // The registration's first is its ✕, as Radix's `Dialog` gives the focus to its first control.
        self.dialog_focus.opened =
            dialog.confirms() || dialog.opens_on_choices() || matches!(dialog, Dialog::DeviceRegister(_));
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        live.take_launcher(LaunchPlacement::Modal, cx);
        live.show_dialog(dialog, cx);
        if let Some(detail) = &mut live.detail {
            detail.stop_viewing();
        }
        self.menu = None;
        self.drop_palette(cx);
        self.sidebar_view.as_mut(cx).close_menus();
        cx.notify();
    }

    /// Whether a dialog is open (the launch form is none of them): what had the focus gets it back as it closes.
    pub(super) fn focus_dialog_open(&self, cx: &App) -> bool {
        matches!(&self.screen, Screen::Connected(live) if live.dialog(cx).is_some())
    }

    /// What had the focus as a dialog opens, given back when it closes: what had it before, while one is open already
    /// (and gives way to the other).
    pub(super) fn dialog_opener_now(&mut self, window: &Window, cx: &App) -> Option<FocusHandle> {
        if self.focus_dialog_open(cx) {
            self.dialog_opener.take()
        } else {
            window.focused(cx)
        }
    }

    /// What had the focus when the registering or the clone dialog, or the command palette, opened, once it has closed:
    /// the focus goes back to it, as gasho-web gives it back (`lib/focus-back.ts`, `components/ui/command-palette.tsx`).
    /// The dialog's first, when the palette had opened over it and both have closed.
    pub(super) fn closed_opener(&mut self, cx: &App) -> Option<FocusHandle> {
        let dialog = if self.focus_dialog_open(cx) {
            None
        } else {
            self.dialog_opener.take()
        };
        let palette = if self.palette_open(cx) {
            None
        } else {
            self.palette_opener.take()
        };
        dialog.or(palette)
    }

    /// What Tab goes through in the registering or the clone dialog open, as [`Dialog::stops`].
    pub(super) fn dialog_stops(&self, cx: &App) -> Option<Vec<(Stop, bool)>> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        match (live.dialog(cx), live.launch_form(cx)) {
            (Some(dialog), _) => dialog.stops(live, &self.overlay.read(cx).fields, &self.dialog_focus, cx),
            (None, Some(form)) => Some(launcher::stops(live, form.read(cx), cx)),
            (None, None) => None,
        }
    }

    /// Gives each control of the dialog or the launch form open its focus, keeping the focus of those it shows still.
    pub(super) fn sync_dialog_focus(&mut self, cx: &mut Context<Self>) {
        let stops = self.dialog_stops(cx);
        self.sync_controls(stops, cx);
    }

    /// [`Self::sync_dialog_focus`] as `dialog`, with its fields, is drawn: [`OverlayHost`], which has them, is not read
    /// then.
    pub(super) fn sync_controls_of(&mut self, dialog: &Dialog, fields: &OverlayFields, cx: &mut Context<Self>) {
        let stops = match &self.screen {
            Screen::Connected(live) => dialog.stops(live, fields, &self.dialog_focus, cx),
            _ => None,
        };
        self.sync_controls(stops, cx);
    }

    fn sync_controls(&mut self, stops: Option<Vec<(Stop, bool)>>, cx: &mut Context<Self>) {
        let Some(stops) = stops else {
            if !self.dialog_focus.controls.is_empty() {
                self.dialog_focus = DialogFocus::default();
            }
            return;
        };
        let controls: Vec<Control> = stops
            .into_iter()
            .filter_map(|(stop, _)| match stop {
                Stop::Control(control) => Some(control),
                Stop::Search(_) | Stop::Field(_) | Stop::RepoField(_) | Stop::DeviceName | Stop::AccountAdd(_) => None,
            })
            .collect();
        let focus = &mut self.dialog_focus;
        focus.controls.retain(|control, _| controls.contains(control));
        for control in controls {
            focus
                .controls
                .entry(control)
                .or_insert_with(|| ScrollFocus::new(cx.focus_handle()));
        }
    }

    /// Gives each working server's list of the registering dialog its combobox, keeping it while it shows, and tells
    /// it the repositories offered and what its server is busy with.
    pub(super) fn sync_offer_lists(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut wanted = vec![];
        if let Screen::Connected(live) = &self.screen
            && let Some(Dialog::Repos(d)) = live.dialog(cx)
        {
            for m in live.machines.list.iter().filter(|m| m.connected) {
                let offered: Vec<(String, String)> = offered_repos(m)
                    .into_iter()
                    .map(|r| (r.path.clone(), worktrees(r.worktree_count)))
                    .collect();
                if !offered.is_empty() {
                    wanted.push((m.id.clone(), offered, d.busy_with(&m.id).map(str::to_owned)));
                }
            }
        }
        let lists = &mut self.dialog_focus.lists;
        lists.retain(|machine, _| wanted.iter().any(|(wanted, ..)| wanted == machine));
        for (machine, offered, busy) in wanted {
            let list = lists.entry(machine.clone()).or_insert_with(|| OfferList {
                combobox: offer_combobox(machine, window, cx),
                offered: Vec::new(),
                busy: None,
            });
            if list.offered != offered {
                let options: Vec<ComboboxOption> = offered
                    .iter()
                    .map(|(path, aside)| {
                        ComboboxOption::new(path.clone(), folder_repo_name(path).to_owned())
                            // The text is what the search looks in; the element draws its CJK in the sans font.
                            .description(path.clone())
                            .description_element({
                                let path = SharedString::from(path.clone());
                                move |_, _| mono_text(path.clone())
                            })
                            .aside(aside.clone())
                    })
                    .collect();
                list.combobox
                    .update(cx, |combobox, cx| combobox.set_options(options, cx));
                list.offered = offered;
            }
            if list.busy != busy {
                let path = busy.clone().map(SharedString::from);
                list.combobox
                    .update(cx, |combobox, cx| combobox.set_busy(path.is_some(), path, cx));
                list.busy = busy;
            }
        }
    }

    /// As gasho-web's `AlertDialog` opens, the focus goes to its cancel, and as a dialog of radio buttons does, to the
    /// one picked (as a script's `focus()`: the ring shows only where a key was pressed last), and back to what had it
    /// once it closes (`lib/focus-back.ts`).
    pub(super) fn focus_opened_dialog(&mut self, window: &mut Window, cx: &mut App) {
        for (flag, control) in [
            (
                std::mem::take(&mut self.dialog_focus.launch_opened),
                Control::LaunchMachine,
            ),
            (std::mem::take(&mut self.dialog_focus.launch_cancelled), Control::Launch),
        ] {
            if flag && let Some(focus) = self.dialog_focus.get(&control).map(|f| f.handle.clone()) {
                if control == Control::LaunchMachine {
                    self.dialog_opener = window.focused(cx);
                }
                window.focus(&focus, cx);
            }
        }
        if !std::mem::take(&mut self.dialog_focus.opened) {
            return;
        }
        let choices = self
            .dialog_stops(cx)
            .into_iter()
            .flatten()
            .find_map(|(stop, usable)| match stop {
                Stop::Control(control @ Control::Choices(_)) if usable => Some(control),
                _ => None,
            });
        let first = [choices, Some(Control::Cancel), Some(Control::Close)]
            .into_iter()
            .flatten()
            .find_map(|control| self.dialog_focus.get(&control));
        let Some(first) = first.map(|f| f.handle.clone()) else {
            return;
        };
        // One opened from a menu keeps the menu's opener, which [`Self::sync_menu_focus`] gave it before.
        if self.dialog_opener.is_none() {
            self.dialog_opener = window.focused(cx);
        }
        window.focus(&first, cx);
    }

    /// Whether the focus is on a control of a dialog, on the search box of a list of it, or on a field of a folder to
    /// register.
    pub(super) fn dialog_control_focused(&self, window: &Window, cx: &App) -> bool {
        self.dialog_focus.controls.values().any(|f| f.handle.is_focused(window))
            || self
                .dialog_focus
                .searches(cx)
                .any(|search| search.focus_handle(cx).is_focused(window))
            || self.dialog_focus.focused_repo_field(window, cx).is_some()
    }

    /// Tab and Shift+Tab in the registering or the clone dialog: they go through its fields and its controls in the
    /// order they show, round the ends, never out of the dialog. False when neither is open (under the palette).
    pub(super) fn tab_dialog(&self, back: bool, window: &mut Window, cx: &mut App) -> bool {
        if self.palette_open(cx) {
            return false;
        }
        let Some(stops) = self.dialog_stops(cx) else {
            return false;
        };
        let search = |machine: &String| {
            self.dialog_focus
                .lists
                .get(machine)
                .map(|list| list.combobox.read(cx).focus_handle(cx))
        };
        let repo_field = |machine: &String| {
            self.dialog_focus
                .repo_fields
                .get(machine)
                .map(|field| field.read(cx).focus_handle(cx))
        };
        let device_name = self.devices.read(cx).name.read(cx).focus_handle(cx);
        let add = self.accounts.read(cx).add.clone();
        let at = stops.iter().position(|(stop, _)| match stop {
            Stop::Field(i) => self.focus(*i, cx).is_focused(window),
            Stop::Control(c) => self.dialog_focus.get(c).is_some_and(|f| f.handle.is_focused(window)),
            Stop::Search(machine) => search(machine).is_some_and(|f| f.is_focused(window)),
            Stop::RepoField(machine) => repo_field(machine).is_some_and(|f| f.is_focused(window)),
            Stop::DeviceName => device_name.is_focused(window),
            Stop::AccountAdd(field) => add[*field].focus_handle(cx).is_focused(window),
        });
        // The home's form takes Tab only from its own controls: the rest of the home is the page's.
        if at.is_none() && !self.dialog_open(cx) {
            return false;
        }
        let usable: Vec<bool> = stops.iter().map(|(_, usable)| *usable).collect();
        match next_stop(&usable, at, back).map(|next| &stops[next].0) {
            Some(Stop::Field(i)) => window.focus(&self.focus(*i, cx), cx),
            Some(Stop::Control(c)) => {
                if let Some(focus) = self.dialog_focus.get(c) {
                    focus.focus(None, &self.dialog_focus.panel, window, cx);
                }
            }
            Some(Stop::Search(machine)) => {
                if let Some(focus) = search(machine) {
                    window.focus(&focus, cx);
                }
            }
            Some(Stop::RepoField(machine)) => {
                if let Some(focus) = repo_field(machine) {
                    window.focus(&focus, cx);
                }
            }
            Some(Stop::DeviceName) => window.focus(&device_name, cx),
            Some(Stop::AccountAdd(field)) => window.focus(&add[*field].focus_handle(cx), cx),
            None => {}
        }
        true
    }

    pub(super) fn open_menu(&mut self, menu: Menu, at: Point<Pixels>, cx: &mut Context<Self>) {
        self.open_menu_anchored(menu, at, gpui::Anchor::TopLeft, cx);
    }

    /// [`Self::open_menu`] with its `anchor` corner at `at`.
    pub(super) fn open_menu_anchored(
        &mut self,
        menu: Menu,
        at: Point<Pixels>,
        anchor: gpui::Anchor,
        cx: &mut Context<Self>,
    ) {
        self.sidebar_view.as_mut(cx).close_menus();
        self.menu = Some(OpenMenu {
            menu,
            at,
            anchor,
            highlight: None,
        });
        cx.notify();
    }

    /// A worktree's row's menu: the menu of the rows selected together when it is one of them, as in Web.
    pub(super) fn open_worktree_menu(&mut self, key: &str, at: Point<Pixels>, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let selection = self.selected_worktrees(live, cx);
        let menu = if selection.len() > 1 && selection.iter().any(|k| k == key) {
            Menu::Worktrees(selection)
        } else {
            trial::worktree_menu(live, self.sidebar_view.read(cx).grouping, key)
        };
        self.open_menu(menu, at, cx);
    }

    pub(super) fn close_menu(&mut self, cx: &mut Context<Self>) {
        self.menu = None;
        cx.notify();
    }

    /// Sends a command built from a new `requestId`: the `requestId`, or why it could not be sent.
    pub(super) fn send_command(&mut self, build: impl FnOnce(String) -> ClientToHub) -> Result<String, SharedString> {
        let request_id = self.request_id();
        let live = self.live_mut().ok_or_else(|| SharedString::from(not_connected()))?;
        live.send(&build(request_id.clone()))
            .map(|()| request_id)
            .map_err(|e| e.to_string().into())
    }

    pub(super) fn open_repos(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.live_mut().is_none_or(|live| live.modal_busy(cx)) {
            return;
        }
        let opener = self.dialog_opener_now(window, cx);
        self.dialog_focus.repo_fields.clear();
        self.open_dialog(Dialog::Repos(Repos::default()), cx);
        self.dialog_opener = opener;
        self.sync_repo_fields(cx);
        // The field of the first working server it can register with.
        let first = self.live_mut().and_then(|live| {
            live.machines
                .list
                .iter()
                .find(|m| m.connected && m.repos.is_some())
                .map(|m| m.id.clone())
        });
        if let Some(field) = first.and_then(|m| self.dialog_focus.repo_fields.get(&m)) {
            window.focus(&field.read(cx).focus_handle(cx), cx);
        }
    }

    /// Gives each working server the registering dialog can register with a field of a folder to type in, and takes
    /// it from those that cannot any longer. Nothing is typed in a field while its working server waits (gasho-web's
    /// `disabled={busy !== undefined}`).
    pub(super) fn sync_repo_fields(&mut self, cx: &mut Context<Self>) {
        let wanted: Vec<(String, bool)> = match &self.screen {
            Screen::Connected(live) => match live.dialog(cx) {
                Some(Dialog::Repos(d)) => live
                    .machines
                    .list
                    .iter()
                    .filter(|m| m.connected && m.repos.is_some())
                    .map(|m| (m.id.clone(), d.busy_with(&m.id).is_some()))
                    .collect(),
                _ => vec![],
            },
            _ => vec![],
        };
        self.dialog_focus
            .repo_fields
            .retain(|machine, _| wanted.iter().any(|(wanted, _)| wanted == machine));
        for (machine, busy) in wanted {
            let field = match self.dialog_focus.repo_fields.get(&machine) {
                Some(field) => field.clone(),
                None => {
                    // gasho-web's `FIELD` with `font-mono`.
                    let field = cx.new(|cx| {
                        TextInput::new(false, "", Placeholder::Text(super::launcher::FOLDER_PLACEHOLDER), cx)
                            .form()
                            .font_mono()
                    });
                    let id = machine.clone();
                    cx.subscribe(&field, move |this, _, event, cx| {
                        if matches!(event, super::input::InputEvent::Submit) {
                            this.register_typed(&id, cx);
                        }
                    })
                    .detach();
                    self.dialog_focus.repo_fields.insert(machine, field.clone());
                    field
                }
            };
            if field.read(cx).is_read_only() != busy {
                field.update(cx, |field, _| field.set_read_only(busy));
            }
        }
    }

    /// Nothing is typed in the name a dialog sent while it waits for the answer (gasho-web's `disabled={busy}`), and
    /// the names of the others can be typed in.
    pub(super) fn sync_name_fields(&mut self, cx: &mut Context<Self>) {
        let dialog = match &self.screen {
            Screen::Connected(live) => live.dialog(cx),
            _ => None,
        };
        let waiting = match dialog {
            Some(Dialog::SessionRename(d)) if d.busy.is_some() => Some(SESSION_NAME),
            Some(Dialog::SessionFork(d)) if d.busy.is_some() => Some(FORK_NAME),
            _ => None,
        };
        let device_waits = matches!(dialog, Some(Dialog::DeviceRename(d, _)) if d.busy);
        let device_name = self.devices.read(cx).name.clone();
        let sent = SENT_NAMES.map(|index| (self.field(index, cx).clone(), waiting == Some(index)));
        for (field, read_only) in sent.into_iter().chain([(device_name, device_waits)]) {
            if field.read(cx).is_read_only() != read_only {
                field.update(cx, |field, cx| {
                    field.set_read_only(read_only);
                    cx.notify();
                });
            }
        }
    }

    /// A field that waits lets the focus go, as Chromium's does a field disabled: that of a working server waiting in
    /// the registering dialog, or the name a dialog sent.
    pub(super) fn blur_waiting_fields(&self, window: &mut Window, cx: &mut App) {
        let waiting = self
            .dialog_focus
            .repo_fields
            .values()
            .chain(SENT_NAMES.iter().map(|&index| self.field(index, cx)))
            .chain([&self.devices.read(cx).name])
            .any(|field| {
                let field = field.read(cx);
                field.is_read_only() && field.focus_handle(cx).is_focused(window)
            });
        if waiting {
            window.blur(cx);
        }
    }

    fn repos_send(&mut self, machine: &str, path: &str, action: RepoAction, cx: &mut Context<Self>) {
        if !matches!(self.live_mut().and_then(|live| live.dialog(cx)), Some(Dialog::Repos(d)) if d.busy_with(machine).is_none())
        {
            return;
        }
        let sent = self.send_command(|request_id| {
            let machine = machine.to_owned();
            let path = path.to_owned();
            match action {
                RepoAction::Register { .. } => ClientToHub::RepoRegister {
                    request_id,
                    machine,
                    path,
                },
                RepoAction::Unregister => ClientToHub::RepoUnregister {
                    request_id,
                    machine,
                    path,
                },
            }
        });
        if let Some(Dialog::Repos(d)) = &mut self.overlay.as_mut(cx).dialog {
            d.notices.remove(machine);
            match sent {
                Ok(request_id) => {
                    d.busy.push(RepoRequest {
                        request_id,
                        machine: machine.to_owned(),
                        path: path.to_owned(),
                        action,
                    });
                    d.errors.remove(machine);
                }
                Err(e) => {
                    d.errors.insert(machine.to_owned(), e);
                }
            }
        }
        cx.notify();
    }

    fn register_repo(&mut self, machine: &str, path: &str, typed: bool, cx: &mut Context<Self>) {
        if !path.starts_with('/') {
            if let Some(Dialog::Repos(d)) = &mut self.overlay.as_mut(cx).dialog {
                d.errors
                    .insert(machine.to_owned(), i18n::text("dialogs-repos-not-absolute").into());
            }
            cx.notify();
            return;
        }
        self.repos_send(machine, path, RepoAction::Register { typed }, cx);
    }

    /// Registers the folder typed in `machine`'s field with it.
    pub(super) fn register_typed(&mut self, machine: &str, cx: &mut Context<Self>) {
        let Some(field) = self.dialog_focus.repo_fields.get(machine).map(|field| field.read(cx)) else {
            return;
        };
        let path = field.text().trim().to_owned();
        if field.is_composing() || path.is_empty() {
            return;
        }
        self.register_repo(machine, &path, true, cx);
    }

    fn unregister_repo(&mut self, machine: &str, path: &str, cx: &mut Context<Self>) {
        self.repos_send(machine, path, RepoAction::Unregister, cx);
    }

    pub(super) fn open_clone(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.live_mut().is_none_or(|live| live.modal_busy(cx)) {
            return;
        }
        // gasho-web's `App.tsx`: the palette.
        self.open_clone_palette(window, cx);
    }

    pub(super) fn open_worktree_name(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut().filter(|live| !live.modal_busy(cx)) else {
            return;
        };
        let Some(entry) = live.machines.list.worktrees().iter().find(|e| e.key == key).cloned() else {
            return;
        };
        self.set_value(WORKTREE_NAME, entry.name.as_deref().unwrap_or(""), cx);
        // As gasho-web's: the branch (or the folder) shows where no name is written, and the name is selected.
        let origin = entry.origin();
        self.field(WORKTREE_NAME, cx).clone().update(cx, |input, cx| {
            input.set_placeholder(entry.label.clone(), cx);
            input.select_all(cx);
        });
        let opener = self.dialog_opener_now(window, cx);
        self.open_dialog(
            Dialog::WorktreeName(WorktreeName {
                machine: entry.machine_id,
                path: entry.path,
                current: entry.name,
                origin,
                machine_name: entry.machine_name,
                busy: None,
                error: None,
            }),
            cx,
        );
        self.dialog_opener = opener;
        window.focus(&self.focus(WORKTREE_NAME, cx), cx);
    }

    /// Names the worktree as written, or with `clear`, takes its name away.
    pub(super) fn save_worktree_name(&mut self, clear: bool, cx: &mut Context<Self>) {
        if self.composing(&[WORKTREE_NAME], cx) {
            return;
        }
        let name = if clear {
            String::new()
        } else {
            self.value(WORKTREE_NAME, cx)
        };
        let Some(Dialog::WorktreeName(d)) = self.live_mut().and_then(|live| live.dialog(cx)) else {
            return;
        };
        if d.busy.is_some() || (!clear && name == d.current.clone().unwrap_or_default()) {
            return;
        }
        let (machine, path) = (d.machine.clone(), d.path.clone());
        let sent = self.send_command(|request_id| ClientToHub::WorktreeName {
            request_id,
            machine,
            path,
            name: Some(name).filter(|n| !n.is_empty()),
        });
        if let Some(Dialog::WorktreeName(d)) = &mut self.overlay.as_mut(cx).dialog {
            match sent {
                Ok(request_id) => {
                    d.busy = Some(request_id);
                    d.error = None;
                }
                Err(e) => d.error = Some(e),
            }
        }
        cx.notify();
    }

    /// Opens the renaming of the worktrees `keys` together, with nothing to replace yet: whether it opened.
    pub(super) fn open_worktree_names(&mut self, keys: Vec<String>, cx: &mut Context<Self>) -> bool {
        if self.live_mut().filter(|live| !live.modal_busy(cx)).is_none() {
            return false;
        }
        self.set_value(NAMES_SEARCH, "", cx);
        self.set_value(NAMES_REPLACE, "", cx);
        self.open_dialog(
            Dialog::WorktreeNames(WorktreeNames {
                keys,
                ..WorktreeNames::default()
            }),
            cx,
        );
        true
    }

    /// The name is written again: what was refused for the last one no longer stands.
    pub(super) fn worktree_name_edited(&mut self, cx: &mut Context<Self>) {
        if let Some(Dialog::WorktreeName(d)) = &mut self.overlay.as_mut(cx).dialog
            && d.busy.is_none()
        {
            d.error = None;
        }
    }

    /// The text to replace or what replaces it was edited: what failed is for the replacing before.
    pub(super) fn names_edited(&mut self, cx: &mut Context<Self>) {
        if let Some(Dialog::WorktreeNames(d)) = &mut self.overlay.as_mut(cx).dialog
            && d.busy.is_empty()
        {
            d.failed.clear();
            d.renamed.clear();
            d.error = None;
        }
    }

    /// Sends the new names of those of the worktrees selected together whose names the replacing changes, each as one
    /// is renamed (`worktree.name`).
    pub(super) fn rename_worktrees(&mut self, cx: &mut Context<Self>) {
        if self.composing(&[NAMES_SEARCH, NAMES_REPLACE], cx) {
            return;
        }
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let Some(Dialog::WorktreeNames(d)) = live.dialog(cx) else {
            return;
        };
        if !d.busy.is_empty() {
            return;
        }
        let (search, replacement) = (
            self.field(NAMES_SEARCH, cx).read(cx).text(),
            self.field(NAMES_REPLACE, cx).read(cx).text(),
        );
        let changes: Vec<(String, String, String, Option<String>)> = plan_names(live, d, search, replacement)
            .into_iter()
            .filter_map(|p| {
                let name = p.to_send()?;
                Some((p.key, p.machine, p.path, name))
            })
            .collect();
        if changes.is_empty() {
            return;
        }
        let mut busy = Vec::new();
        let mut not_sent = HashMap::new();
        for (key, machine, path, name) in changes {
            match self.send_command(|request_id| ClientToHub::WorktreeName {
                request_id,
                machine,
                path,
                name,
            }) {
                Ok(request_id) => busy.push((request_id, key)),
                Err(e) => {
                    not_sent.insert(key, e);
                }
            }
        }
        if let Some(Dialog::WorktreeNames(d)) = &mut self.overlay.as_mut(cx).dialog {
            d.busy = busy;
            d.failed = not_sent;
            d.answered.clear();
            d.error = None;
        }
        cx.notify();
    }

    pub(super) fn open_worktree_remove(&mut self, key: &str, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut().filter(|live| !live.modal_busy(cx)) else {
            return;
        };
        let Some(entry) = live.machines.list.worktrees().iter().find(|e| e.key == key).cloned() else {
            return;
        };
        if worktree_remove_problem(live, &entry).is_some() {
            return;
        }
        let Some(machine) = live.machines.list.iter().find(|m| m.id == entry.machine_id) else {
            return;
        };
        let inside: Vec<&SessionInfo> = machine
            .sessions
            .iter()
            .filter(|s| is_inside(&s.cwd, &entry.path))
            .collect();
        let other_agent = inside.iter().any(|s| other_agent(s));
        let working = inside.iter().any(|s| stops_work(s));
        let sessions = inside
            .into_iter()
            .map(|s| {
                (
                    s.session_id.clone(),
                    gasho_gpui::dashboard::session_label(s),
                    session_dot(machine, s),
                    Ping::if_working(pings(machine, s)),
                )
            })
            .collect();
        self.open_dialog(
            Dialog::WorktreeRemove(WorktreeRemove {
                machine: entry.machine_id,
                machine_name: entry.machine_name,
                path: entry.path,
                branch: entry.branch,
                sessions,
                other_agent,
                working,
                delete_branch: true,
                busy: None,
                error: None,
                changes: None,
            }),
            cx,
        );
    }

    fn toggle_delete_branch(&mut self, cx: &mut Context<Self>) {
        if let Some(Dialog::WorktreeRemove(d)) = &mut self.overlay.as_mut(cx).dialog
            && d.busy.is_none()
        {
            d.delete_branch = !d.delete_branch;
        }
    }

    fn send_worktree_remove(
        &mut self,
        machine: String,
        path: String,
        branch: Option<String>,
        force: bool,
    ) -> Result<String, SharedString> {
        self.send_command(|request_id| ClientToHub::WorktreeRemove {
            request_id,
            machine,
            path,
            branch,
            force: force.then_some(true),
            pushed: None,
        })
    }

    /// Removes the worktree; once it was kept for its changes, with `force`, dropping them. With the trial feature
    /// worktree-remove-background, the dialog closes at once and it is removed in the background.
    fn remove_worktree(&mut self, cx: &mut Context<Self>) {
        let background = self.removes_in_background();
        let Some(live) = self.live_mut() else {
            return;
        };
        let Some(Dialog::WorktreeRemove(d)) = live.dialog(cx) else {
            return;
        };
        if d.busy.is_some() {
            return;
        }
        let (machine, path) = (d.machine.clone(), d.path.clone());
        let branch = d.branch.clone().filter(|_| d.delete_branch);
        let force = d.changes.is_some();
        if background {
            let delete_branch = d.delete_branch;
            let key = worktree::key(&machine, &path);
            let entries = live.machines.list.worktrees();
            let title = entries
                .iter()
                .find(|e| e.key == key)
                .map_or(path.as_str(), |e| e.title())
                .to_owned();
            let what = remove_in_turn::ToRemove {
                key,
                machine,
                path,
                branch,
                force,
                title,
            };
            self.close_modal(cx);
            self.remove_in_turn(vec![what], delete_branch, cx);
            return;
        }
        let sent = self.send_worktree_remove(machine, path, branch, force);
        if let Some(Dialog::WorktreeRemove(d)) = &mut self.overlay.as_mut(cx).dialog {
            match sent {
                Ok(request_id) => {
                    d.busy = Some(request_id);
                    d.error = None;
                }
                Err(e) => d.error = Some(e),
            }
        }
        cx.notify();
    }

    /// Opens the confirmation dialog listing sessions started outside Gasho in `worktree_path`.
    pub(super) fn ask_end_outside(&mut self, machine_id: &str, worktree_path: &str, cx: &mut Context<Self>) {
        let now = now_ms();
        let dialog = {
            let Some(live) = self.live_mut() else {
                return;
            };
            let Some(machine) = live.machines.list.iter().find(|m| m.id == machine_id) else {
                return;
            };
            if !machine.connected || !machine.can_end {
                return;
            }
            let sessions = build_outside_rows(machine, worktree_path, now);
            if sessions.is_empty() {
                return;
            }
            EndOutside {
                machine: machine.id.clone(),
                machine_name: machine.name.clone(),
                worktree_path: worktree_path.to_owned(),
                worktree_key: worktree::key(machine_id, worktree_path),
                sessions,
                busy: None,
                pending: Vec::new(),
                ended_so_far: Vec::new(),
                warnings: Vec::new(),
                error: None,
            }
        };
        self.open_dialog(Dialog::EndOutside(dialog), cx);
    }

    /// Leaves the currently viewed session if it was just ended, opening a remaining session in the same worktree
    /// (preferring one not still queued for ending in follow-up batches), or falling back to `Route::Worktree`.
    fn leave_ended_session(
        &mut self,
        machine: &str,
        worktree_path: &str,
        worktree_key: &str,
        ended: &[String],
        pending: &[String],
        cx: &mut Context<Self>,
    ) {
        if ended.is_empty() {
            return;
        }
        let next_entry = {
            let Some(live) = self.live_mut() else {
                return;
            };
            let viewing_ended = matches!(
                &live.route,
                Route::Session { machine: m, session_id }
                    if m == machine && ended.contains(session_id)
            );
            if !viewing_ended {
                return;
            }
            live.machines
                .list
                .worktrees()
                .iter()
                .find(|e| e.key == worktree_key)
                .cloned()
        };
        let next_session = next_entry.and_then(|mut entry| {
            let non_pending: Vec<_> = entry
                .sessions
                .iter()
                .filter(|s| !pending.contains(&s.session_id))
                .cloned()
                .collect();
            if !non_pending.is_empty() {
                entry.sessions = non_pending;
            }
            entry
                .session_to_open(self.last_opened.get(worktree_key).map(String::as_str))
                .map(str::to_owned)
        });
        let route = match next_session {
            Some(session_id) => Route::Session {
                machine: machine.to_owned(),
                session_id,
            },
            None => Route::Worktree {
                machine: machine.to_owned(),
                path: worktree_path.to_owned(),
            },
        };
        // As gasho-web's `leave`: the page of the session that ended is replaced.
        self.replacing(cx, |this, cx| this.go(route, cx));
    }

    pub(super) fn confirm_end_outside(&mut self, cx: &mut Context<Self>) {
        let now = now_ms();
        let (machine_id, worktree_path, confirmed) = {
            let Some(Dialog::EndOutside(d)) = self.live_mut().and_then(|live| live.dialog(cx)) else {
                return;
            };
            if d.busy.is_some() || d.sessions.is_empty() {
                return;
            }
            let confirmed: Vec<(String, Option<u32>, bool)> = d
                .sessions
                .iter()
                .map(|s| (s.session_id.clone(), s.pid, s.working))
                .collect();
            (d.machine.clone(), d.worktree_path.clone(), confirmed)
        };
        let refreshed = {
            let Some(live) = self.live_mut() else {
                return;
            };
            match live.machines.list.iter().find(|m| m.id == machine_id) {
                None => Err("dialogs-end-outside-no-server"),
                Some(m) if !m.connected => Err("dialogs-end-outside-offline"),
                Some(m) if !m.can_end => Err("dialogs-end-outside-old"),
                Some(m) => Ok(build_outside_rows(m, &worktree_path, now)),
            }
        };
        match refreshed {
            Err(problem) => {
                if let Some(Dialog::EndOutside(d)) = &mut self.overlay.as_mut(cx).dialog {
                    d.error = Some(i18n::text(problem).into());
                }
                cx.notify();
                return;
            }
            Ok(fresh) => {
                let same = fresh.len() == confirmed.len()
                    && fresh
                        .iter()
                        .zip(&confirmed)
                        .all(|(f, (id, pid, working))| f.session_id == *id && f.pid == *pid && f.working == *working);
                if fresh.is_empty() {
                    let prior = self
                        .live_mut()
                        .and_then(|l| match l.overlay.as_mut(cx).dialog.as_mut() {
                            Some(Dialog::EndOutside(d)) if !d.ended_so_far.is_empty() => {
                                let warning = (!d.warnings.is_empty()).then(|| d.warnings.join(" / "));
                                Some((
                                    d.worktree_key.clone(),
                                    outside::end_notice(d.ended_so_far.len(), warning.as_deref()),
                                ))
                            }
                            Some(Dialog::EndOutside(d)) => {
                                d.sessions = fresh;
                                d.error = Some(i18n::text("dialogs-end-outside-none-left").into());
                                None
                            }
                            _ => None,
                        });
                    if let Some((worktree_key, notice)) = prior {
                        if let Some(live) = self.live_mut() {
                            live.drop_dialog(cx);
                        }
                        self.outside_notices.insert(worktree_key, notice.into());
                    }
                    cx.notify();
                    return;
                }
                if !same {
                    if let Some(Dialog::EndOutside(d)) = &mut self.overlay.as_mut(cx).dialog {
                        d.sessions = fresh;
                        d.error = Some(i18n::text("dialogs-end-outside-changed").into());
                    }
                    cx.notify();
                    return;
                }
            }
        }
        let mut pending: Vec<String> = confirmed.into_iter().map(|(id, _, _)| id).collect();
        let session_ids = take_end_batch(&mut pending);
        let sent = self.send_command(|request_id| ClientToHub::SessionEnd {
            request_id,
            machine: machine_id,
            session_ids,
        });
        if let Some(Dialog::EndOutside(d)) = &mut self.overlay.as_mut(cx).dialog {
            match sent {
                Ok(request_id) => {
                    d.busy = Some(request_id);
                    d.pending = pending;
                    d.error = None;
                }
                Err(e) => {
                    d.pending.clear();
                    d.error = Some(e);
                }
            }
        }
        cx.notify();
    }

    /// A session tab's menu: the session opens, and its header renames or forks it; the dialog asks whether to remove
    /// it, over the page open.
    fn session_action(
        &mut self,
        machine: &str,
        session_id: &str,
        action: SessionAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            SessionAction::Remove => self.ask_remove(machine, session_id, cx),
            SessionAction::Rename => self.ask_rename(machine, session_id, window, cx),
            SessionAction::Pin => self.pin_tab(machine, session_id, true, cx),
            SessionAction::Unpin => self.pin_tab(machine, session_id, false, cx),
            // gasho-web asks over the page open, without opening the session.
            SessionAction::Fork => self.ask_fork(machine, session_id, window, cx),
        }
    }

    /// What an answer changes in the dialog open.
    pub(super) fn dialog_result(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        if self.account_add_result(request_id, result, cx) {
            return;
        }
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        match live.dialog(cx) {
            None => return,
            Some(Dialog::Repos(_)) => return self.repos_result(request_id, result, cx),
            Some(Dialog::SessionFork(_)) => return self.fork_result(request_id, result, cx),
            Some(Dialog::WorktreeRemove(_)) => return self.worktree_remove_result(request_id, result, cx),
            Some(Dialog::BulkRemove(_)) => return self.bulk_remove_result(request_id, result, cx),
            Some(Dialog::EndOutside(_)) => return self.end_outside_result(request_id, result, cx),
            Some(Dialog::Reaction(_)) => return self.reaction_result(request_id, result, cx),
            Some(_) => {}
        }
        let answered = match &mut self.overlay.as_mut(cx).dialog {
            Some(Dialog::WorktreeName(d)) => d.busy.take_if(|r| r == request_id).map(|_| {
                if !result.ok {
                    d.error = Some(failed(&i18n::text("dialogs-not-renamed"), result));
                }
                result.ok
            }),
            Some(Dialog::WorktreeNames(d)) => d.busy.iter().position(|(r, _)| r == request_id).map(|at| {
                let (_, key) = d.busy.remove(at);
                if result.ok {
                    d.answered.push(key);
                } else {
                    d.failed.insert(key, failed(&i18n::text("dialogs-not-renamed"), result));
                }
                let over = d.busy.is_empty();
                if over && !d.failed.is_empty() {
                    d.renamed.extend(d.answered.drain(..));
                }
                over && d.failed.is_empty()
            }),
            Some(Dialog::RepoUnregister(d)) => d.answered(request_id, result),
            Some(Dialog::SessionRemove(d)) => d.answered(request_id, result),
            Some(Dialog::SessionRename(d)) => d.answered(request_id, result),
            Some(Dialog::ScreenGrant(d)) => d.answered(request_id, result),
            #[cfg(feature = "canary")]
            Some(Dialog::SwitchAccount(d)) => d.answered(request_id, result),
            #[cfg(feature = "canary")]
            Some(Dialog::Schedule(d)) => d.answered(request_id, result),
            // Answered in `devices` (a device's over HTTP), in `plugins`, which waits for every plugin's command, in
            // `plugin_view`, as the view's other events, in `browser_panel`, and by [`Root::account_add_result`] and
            // [`Root::clone_palette_result`].
            _ => None,
        };
        let Some(closes) = answered else {
            return;
        };
        if closes {
            self.overlay.as_mut(cx).dialog = None;
        }
        cx.notify();
    }

    fn repos_result(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        let mut overlay = self.overlay.as_mut(cx);
        let Some(Dialog::Repos(d)) = &mut overlay.dialog else {
            return;
        };
        let Some(at) = d.busy.iter().position(|r| r.request_id == request_id) else {
            return;
        };
        let request = d.busy.remove(at);
        let registering = matches!(request.action, RepoAction::Register { .. });
        if !result.ok {
            let failed = if registering {
                "dialogs-repos-not-registered"
            } else {
                "dialogs-repos-not-unregistered"
            };
            let error = result.error.clone().unwrap_or_else(|| i18n::text(failed).into());
            d.errors.insert(request.machine.clone(), error.into());
        } else if registering {
            // As gasho-web's: a registration says where it went; taking one off says nothing, the list shows it.
            let registered = result.path.as_deref().unwrap_or(&request.path);
            let notice = i18n::text_with("dialogs-repos-registered", [("path", registered.into())]);
            d.notices.insert(request.machine.clone(), notice.into());
        }
        drop(overlay);
        // As gasho-web's, the field is emptied while it still has the folder registered.
        if result.ok
            && matches!(request.action, RepoAction::Register { typed: true })
            && let Some(field) = self.dialog_focus.repo_fields.get(&request.machine)
            && field.read(cx).text().trim() == request.path
        {
            field.update(cx, |field, cx| field.set_text("", cx));
        }
        cx.notify();
    }

    fn fork_result(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        let answered = match &mut self.overlay.as_mut(cx).dialog {
            Some(Dialog::SessionFork(d)) => d
                .answered(request_id, result)
                .map(|(opened, close)| (d.machine.clone(), opened, close)),
            _ => None,
        };
        if let Some((machine, opened, close)) = answered {
            self.forked(&machine, opened, close, cx);
        }
    }

    fn worktree_remove_result(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        let mut overlay = self.overlay.as_mut(cx);
        let Some(Dialog::WorktreeRemove(d)) = &mut overlay.dialog else {
            return;
        };
        if d.busy.take_if(|r| r == request_id).is_none() {
            return;
        }
        if !result.ok {
            d.sessions.retain(|(id, ..)| !result.ended.contains(id));
            match result.changes {
                Some(changes) => {
                    d.error = Some(changes_error(&changes).into());
                    d.changes = Some(changes);
                }
                None => d.error = Some(failed(&i18n::text("dialogs-not-deleted"), result)),
            }
            drop(overlay);
            cx.notify();
            return;
        }
        let (machine, path) = (d.machine.clone(), d.path.clone());
        let mut ended: Vec<String> = d.sessions.iter().map(|(id, ..)| id.clone()).collect();
        ended.extend(result.ended.iter().cloned());
        overlay.dialog = None;
        drop(overlay);
        let shows = self
            .live_mut()
            .is_some_and(|live| shows_removed_worktree(&live.route, &machine, &path, &ended));
        if let Some(warning) = result.warning.clone() {
            self.notice = Some(warning.into());
        }
        self.forget_worktree(&worktree::key(&machine, &path), cx);
        if shows {
            // As gasho-web's worktree menu: the page of the worktree removed is replaced.
            self.replacing(cx, |this, cx| this.go(Route::Home, cx));
        }
        cx.notify();
    }

    fn end_outside_result(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        let mut overlay = self.overlay.as_mut(cx);
        let Some(Dialog::EndOutside(d)) = &mut overlay.dialog else {
            return;
        };
        if d.busy.take_if(|r| r == request_id).is_none() {
            return;
        }
        if !result.ended.is_empty() {
            d.ended_so_far.extend(result.ended.iter().cloned());
            d.sessions.retain(|s| !result.ended.contains(&s.session_id));
        }
        let (machine, worktree_path) = (d.machine.clone(), d.worktree_path.clone());
        let worktree_key = d.worktree_key.clone();
        if !result.ok {
            d.pending.clear();
            d.error = Some(failed(&i18n::text("dialogs-end-outside-failed"), result));
            drop(overlay);
            self.forget_ended(&machine, &result.ended);
            self.leave_ended_session(&machine, &worktree_path, &worktree_key, &result.ended, &[], cx);
            cx.notify();
            return;
        }
        if let Some(warning) = result.warning.as_deref().filter(|w| !w.is_empty()) {
            d.warnings.push(warning.to_owned());
        }
        if d.pending.is_empty() {
            let ended_all = std::mem::take(&mut d.ended_so_far);
            let warning = (!d.warnings.is_empty()).then(|| d.warnings.join(" / "));
            let notice = outside::end_notice(ended_all.len(), warning.as_deref());
            overlay.dialog = None;
            drop(overlay);
            self.forget_ended(&machine, &ended_all);
            self.outside_notices.insert(worktree_key.clone(), notice.into());
            self.leave_ended_session(&machine, &worktree_path, &worktree_key, &ended_all, &[], cx);
            cx.notify();
            return;
        }
        let next_batch = take_end_batch(&mut d.pending);
        let still_pending: Vec<String> = next_batch.iter().chain(&d.pending).cloned().collect();
        drop(overlay);
        self.forget_ended(&machine, &result.ended);
        self.leave_ended_session(
            &machine,
            &worktree_path,
            &worktree_key,
            &result.ended,
            &still_pending,
            cx,
        );
        let sent = self.send_command(|request_id| ClientToHub::SessionEnd {
            request_id,
            machine,
            session_ids: next_batch,
        });
        if let Some(Dialog::EndOutside(d)) = &mut self.overlay.as_mut(cx).dialog {
            match sent {
                Ok(request_id) => d.busy = Some(request_id),
                Err(e) => {
                    d.pending.clear();
                    d.error = Some(e);
                }
            }
        }
        cx.notify();
    }

    /// The sessions `ended` on `machine` leave the list before it says so.
    fn forget_ended(&mut self, machine: &str, ended: &[String]) {
        if let Some(live) = self.live_mut()
            && !ended.is_empty()
            && let Some(m) = live.machines.list.iter_mut().find(|m| m.id == machine)
        {
            m.sessions.retain(|s| !ended.contains(&s.session_id));
        }
    }

    fn reaction_result(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        let mut overlay = self.overlay.as_mut(cx);
        let Some(Dialog::Reaction(d)) = &mut overlay.dialog else {
            return;
        };
        let Some(answered) = d.answered(request_id, result) else {
            return;
        };
        if answered.is_ok() {
            overlay.dialog = None;
        }
        drop(overlay);
        if let Ok(made) = answered
            && made.made
            && let Some(id) = made.id
        {
            self.reaction_made(&made.machine, &id, made.session.as_deref(), cx);
        }
        cx.notify();
    }
}

fn shows_removed_worktree(route: &Route, machine: &str, path: &str, ended: &[String]) -> bool {
    match route {
        Route::Worktree { machine: m, path: p }
        | Route::PluginTab {
            machine: m, path: p, ..
        } => m == machine && p == path,
        Route::Session { machine: m, session_id } => m == machine && ended.contains(session_id),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::{account_cvp, menu_step, next_stop};
    use gasho_gpui::state::Machines;
    use serde_json::json;

    /// A working server with Claude Code's account c1 (`cvp` as given), an API connection and Codex's account, whose
    /// gasho-daemon keeps the program where `keeps`.
    fn cvp_machines(keeps: bool, cvp: Option<bool>) -> Machines {
        let mut machines = Machines::default();
        machines.list = vec![
            serde_json::from_value(json!({
                "id": "m1", "name": "box", "connected": true, "canManageAccounts": true,
                "canSetAccountCvp": keeps,
                "accounts": {
                    "claude": {"accounts": [
                        {"id": "c1", "status": "available", "default": true, "cvp": cvp},
                        {"id": "q1", "status": "available", "default": false, "api": {"name": "Qwen", "model": "qwen3"}},
                    ]},
                    "codex": {"accounts": [{"id": "home", "status": "available", "default": true}]},
                },
            }))
            .expect("a machine"),
        ]
        .into();
        machines
    }

    fn cvp_of(machines: &Machines, agent: &str, account: &str, on: bool) -> Option<bool> {
        let m = &machines.list[0];
        let a = m.agent_accounts(agent)?.accounts.iter().find(|a| a.id == account)?;
        account_cvp(machines, "m1", agent, a, on)
    }

    // 4rtofl/Gasho.Epic#1069: 「CVP が有効」 is in the 「…」 of Claude Code's accounts alone, where gasho-daemon keeps
    // it and the trial feature cvp-model-label is on, checked as the account is set.
    #[test]
    fn claude_code_s_accounts_switch_the_cyber_verification_program_with_the_trial_feature_on() {
        assert_eq!(
            cvp_of(&cvp_machines(true, Some(true)), "claude", "c1", true),
            Some(true)
        );
        assert_eq!(cvp_of(&cvp_machines(true, None), "claude", "c1", true), Some(false));
        let machines = cvp_machines(true, Some(false));
        assert_eq!(cvp_of(&machines, "claude", "c1", true), Some(false));
        assert_eq!(cvp_of(&machines, "claude", "q1", true), None, "not an API connection");
        assert_eq!(cvp_of(&machines, "codex", "home", true), None, "not Codex");
        assert_eq!(
            cvp_of(&cvp_machines(false, Some(true)), "claude", "c1", true),
            None,
            "an older gasho-daemon"
        );
        assert_eq!(
            cvp_of(&cvp_machines(true, Some(true)), "claude", "c1", false),
            None,
            "the trial feature off"
        );
    }

    // gasho-web's 「ローカルのブランチ <code className="font-mono">…</code> も消す」 of the dialog removing a worktree.
    #[test]
    fn the_local_branch_to_delete_is_named_in_the_monospaced_font() {
        use super::super::rich_text::Piece;

        let label = super::delete_branch_label("feat/615-x");
        assert_eq!(label.text.as_ref(), "ローカルのブランチ feat/615-x も消す");
        let at = "ローカルのブランチ ".len();
        assert_eq!(
            label.pieces,
            [Piece {
                range: at..at + "feat/615-x".len(),
                style: gpui::HighlightStyle::default(),
                mono: true,
            }]
        );
    }

    // Radix's menus: ↑↓ go past what cannot be used and stop at the ends, Home and End go to the first and the last
    // that can; with none highlighted, ↓ highlights the first and ↑ the last.
    #[test]
    fn the_keys_move_a_menu_s_highlight_past_what_cannot_be_used_and_stop_at_its_ends() {
        let usable = [true, false, true, false];
        assert_eq!(menu_step(&usable, None, "down"), Some(0));
        assert_eq!(menu_step(&usable, None, "up"), Some(2));
        assert_eq!(menu_step(&usable, Some(0), "down"), Some(2));
        assert_eq!(menu_step(&usable, Some(2), "down"), Some(2));
        assert_eq!(menu_step(&usable, Some(0), "up"), Some(0));
        assert_eq!(menu_step(&usable, Some(2), "up"), Some(0));
        assert_eq!(menu_step(&usable, Some(2), "home"), Some(0));
        assert_eq!(menu_step(&usable, None, "end"), Some(2));
        assert_eq!(menu_step(&[false, false], None, "down"), None);
    }

    #[test]
    fn tab_goes_round_the_ends_past_what_cannot_be_used() {
        let usable = [true, false, true, true, false];
        assert_eq!(next_stop(&usable, Some(0), false), Some(2));
        assert_eq!(next_stop(&usable, Some(3), false), Some(0));
        assert_eq!(next_stop(&usable, Some(0), true), Some(3));
        assert_eq!(next_stop(&usable, Some(2), true), Some(0));
        // From one that can no longer be used, on to the next that can.
        assert_eq!(next_stop(&usable, Some(1), false), Some(2));
        assert_eq!(next_stop(&usable, Some(4), true), Some(3));
        // With the focus outside, Tab goes to the first, Shift+Tab to the last.
        assert_eq!(next_stop(&usable, None, false), Some(0));
        assert_eq!(next_stop(&usable, None, true), Some(3));
        // Alone, it stays.
        assert_eq!(next_stop(&[true], Some(0), false), Some(0));
        assert_eq!(next_stop(&[false, false], None, false), None);
        assert_eq!(next_stop(&[], None, true), None);
    }

    #[test]
    fn a_menu_comes_in_again_once_it_opens_at_another_place() {
        let open = |x: f32, y: f32| super::OpenMenu {
            menu: super::Menu::Worktree("m1:/repo".into()),
            at: gpui::point(gpui::px(x), gpui::px(y)),
            anchor: gpui::Anchor::TopLeft,
            highlight: None,
        };
        // Drawn again where it is, it does not come in again.
        assert_eq!(open(120., 48.).entrance(), open(120., 48.).entrance());
        assert_ne!(open(120., 48.).entrance(), open(120., 80.).entrance());
        assert_ne!(open(120., 48.).entrance(), open(64., 48.).entrance());
    }

    #[test]
    fn a_folder_being_registered_turns_a_spinner_where_it_was_asked_for() {
        use super::{RepoAction, RepoRequest, Repos};
        let asked = |action| Repos {
            busy: vec![RepoRequest {
                request_id: "r1".into(),
                machine: "m1".into(),
                path: "/repo".into(),
                action,
            }],
            ..Repos::default()
        };
        // Typed in: on 「登録する」.
        let typed = asked(RepoAction::Register { typed: true });
        assert_eq!(typed.registering("m1", true), Some("/repo"));
        assert_eq!(typed.registering("m1", false), None);
        assert_eq!(typed.registering("m2", true), None, "another working server's");
        // Picked from the list: on its row.
        let picked = asked(RepoAction::Register { typed: false });
        assert_eq!(picked.registering("m1", false), Some("/repo"));
        assert_eq!(picked.registering("m1", true), None);
        // 「解除しています…」 says it in words, as gasho-web does.
        let removed = asked(RepoAction::Unregister);
        assert_eq!(
            (removed.registering("m1", true), removed.registering("m1", false)),
            (None, None)
        );
        assert_eq!(Repos::default().registering("m1", false), None);
        // The list's row of the folder spins whichever way it was asked for, as gasho-web's.
        assert_eq!(typed.busy_with("m1"), Some("/repo"));
        assert_eq!(removed.busy_with("m1"), Some("/repo"));
        assert_eq!(typed.busy_with("m2"), None, "another working server's");
        assert_eq!(Repos::default().busy_with("m1"), None);
    }

    // gasho-web's `repoOptions`: the folder's name without ".git", by `localeCompare` of the names, then of the paths,
    // those registered left out.
    #[test]
    fn the_repositories_offered_are_those_not_registered_by_name() {
        let m: gasho_gpui::state::MachineInfo = serde_json::from_value(serde_json::json!({
            "id": "m1", "name": "box", "connected": true,
            "repos": [{"path": "/r/taken"}],
            "folderRepos": [
                {"path": "/a/zeta", "worktreeCount": 1},
                {"path": "/r/taken", "worktreeCount": 1},
                {"path": "/r/Alpha", "worktreeCount": 1},
                {"path": "/r/beta.git", "worktreeCount": 1},
                {"path": "/r/alpha", "worktreeCount": 1},
                {"path": "/q/alpha", "worktreeCount": 1}
            ]
        }))
        .unwrap();
        let offered: Vec<(&str, &str)> = super::offered_repos(&m)
            .into_iter()
            .map(|r| (super::folder_repo_name(&r.path), r.path.as_str()))
            .collect();
        assert_eq!(
            offered,
            [
                ("alpha", "/q/alpha"),
                ("alpha", "/r/alpha"),
                ("Alpha", "/r/Alpha"),
                ("beta", "/r/beta.git"),
                ("zeta", "/a/zeta"),
            ]
        );
        assert_eq!(
            super::none_offered(&[]),
            "Claude Code が信頼しているフォルダーに、git のリポジトリはありません。"
        );
        assert_eq!(
            super::none_offered(m.folder_repos.as_deref().unwrap()),
            "Claude Code が信頼しているフォルダーのリポジトリは、すべて登録してあります。"
        );
    }
}

#[cfg(all(test, target_os = "linux"))]
mod root_tests {
    use gasho_gpui::state::MachineInfo;
    use gpui::AppContext;
    use serde_json::json;

    use gpui::Entity;

    use super::super::devices::DeviceDialog;
    use super::super::tests::root_for_test;
    use super::super::{INPUT, Root, Screen};
    use super::{Control, Dialog, EndOutside, Repos, Stop, WorktreeRemove};

    fn machine(value: serde_json::Value) -> MachineInfo {
        serde_json::from_value(value).unwrap()
    }

    fn control(c: Control, usable: bool) -> (Stop, bool) {
        (Stop::Control(c), usable)
    }

    fn quit(cx: &mut gpui::App) {
        cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
    }

    #[test]
    fn tab_goes_through_the_registering_dialog_in_the_order_it_shows() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                live.machines.list = vec![
                    machine(json!({
                        "id": "m1", "name": "box", "connected": true,
                        "repos": [{"path": "/r1"}],
                        "folderRepos": [{"path": "/r1", "worktreeCount": 1}, {"path": "/r2", "worktreeCount": 2}]
                    })),
                    machine(json!({"id": "m2", "name": "away", "connected": false, "repos": [{"path": "/x"}]})),
                    machine(json!({"id": "m3", "name": "other", "connected": true, "repos": [], "folderRepos": []})),
                    // An older gasho-daemon, which tells no repositories: none to take off or to register.
                    machine(json!({"id": "m4", "name": "old", "connected": true})),
                ]
                .into();
                live.show_dialog(Dialog::Repos(Repos::default()), cx);
                root.sync_repo_fields(cx);
                let m = |s: &str| s.to_owned();
                assert_eq!(
                    root.dialog_stops(cx).unwrap(),
                    vec![
                        control(Control::Tip, true),
                        control(Control::Close, true),
                        control(Control::Unregister(m("m1"), m("/r1")), true),
                        // The repositories offered are found from their search box, which Tab goes to once.
                        (Stop::Search(m("m1")), true),
                        // Each working server connected has its field (gasho-web's `MachineRepos`).
                        (Stop::RepoField(m("m1")), true),
                        // Nothing typed yet.
                        control(Control::Register(m("m1")), false),
                        // Offline: it can be neither taken off nor added to.
                        control(Control::Unregister(m("m2"), m("/x")), false),
                        (Stop::RepoField(m("m3")), true),
                        control(Control::Register(m("m3")), false),
                    ]
                );
                let field = root.dialog_focus.repo_fields[&m("m1")].clone();
                field.update(cx, |field, cx| field.set_text("/r3", cx));
                let stops = root.dialog_stops(cx).unwrap();
                assert_eq!(stops[5], control(Control::Register(m("m1")), true));
                assert_eq!(stops[8], control(Control::Register(m("m3")), false), "its own field");

                // Each control gets its focus, kept while it shows.
                root.sync_dialog_focus(cx);
                assert_eq!(root.dialog_focus.controls.len(), 6);
                let close = root.dialog_focus.controls[&Control::Close].handle.clone();
                root.sync_dialog_focus(cx);
                assert_eq!(root.dialog_focus.controls[&Control::Close].handle, close);

                // Closed, they go.
                root.close_modal(cx);
                root.sync_dialog_focus(cx);
                assert!(root.dialog_focus.controls.is_empty());
                assert!(root.dialog_stops(cx).is_none());
            });
            quit(cx);
        });
    }

    // gasho-web's `ComboboxList` in the registering dialog: Tab comes to its search box and goes on from it, and ↓ and
    // Enter in it register the repository picked.
    #[gpui::test]
    fn tab_comes_to_the_search_box_of_the_repositories_offered_and_goes_on_from_it(app: &mut gpui::TestAppContext) {
        use gpui::Focusable;

        let (root, cx) = super::super::parts::window_for_test(app, |cx| root_for_test("m1", "s1", cx));
        let m = |s: &str| s.to_owned();
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.list = vec![machine(json!({
                "id": "m1", "name": "box", "connected": true,
                "repos": [{"path": "/r1"}],
                "folderRepos": [{"path": "/r/gasho", "worktreeCount": 1}, {"path": "/r/web", "worktreeCount": 2}]
            }))]
            .into();
            live.show_dialog(Dialog::Repos(Repos::default()), cx);
            cx.notify();
        });
        cx.run_until_parked();
        // A repository registered: its name and its count of worktrees on one line (`text-sm` and `text-xs`).
        let line = cx.debug_bounds("registered-repo-name").expect("drawn");
        let count = cx.debug_bounds("registered-repo-count").expect("drawn");
        assert_eq!((line.size.height, count.size.height), (gpui::px(20.), gpui::px(16.)));
        assert_eq!(count.bottom(), line.bottom());
        assert!(line.left() < count.left() && count.right() <= line.right());
        let unregister = root.read_with(cx, |root, _| {
            root.dialog_focus.controls[&Control::Unregister(m("m1"), m("/r1"))]
                .handle
                .clone()
        });
        cx.update(|window, cx| window.focus(&unregister, cx));
        cx.run_until_parked();
        cx.simulate_keystrokes("tab");
        cx.run_until_parked();
        let combobox = root.read_with(cx, |root, _| root.dialog_focus.lists[&m("m1")].combobox.clone());
        let search = combobox.read_with(cx, |combobox, cx| combobox.focus_handle(cx));
        assert!(
            cx.update(|window, _| search.is_focused(window)),
            "Tab comes to the search box"
        );
        cx.simulate_keystrokes("down enter");
        cx.run_until_parked();
        assert_eq!(
            combobox.read_with(cx, |combobox, _| combobox.value().cloned()),
            Some("/r/web".into())
        );
        // No gasho-hub in a test: what was to be sent is said not to have been.
        let said = root.read_with(cx, |root, cx| {
            let Screen::Connected(live) = &root.screen else {
                panic!("expected connected screen");
            };
            matches!(live.dialog(cx), Some(Dialog::Repos(d)) if d.errors.contains_key("m1"))
        });
        assert!(said, "picking it registers it");
        assert!(
            cx.update(|window, _| search.is_focused(window)),
            "the box keeps the keys"
        );
        cx.simulate_keystrokes("tab");
        cx.run_until_parked();
        let path = root.read_with(cx, |root, cx| {
            root.dialog_focus.repo_fields[&m("m1")].read(cx).focus_handle(cx)
        });
        assert!(
            cx.update(|window, _| path.is_focused(window)),
            "Tab goes on to the field"
        );
        // The test's fields have not Root's own handling of Tab: back from the search box instead.
        cx.update(|window, cx| window.focus(&search, cx));
        cx.simulate_keystrokes("shift-tab");
        cx.run_until_parked();
        assert!(cx.update(|window, _| unregister.is_focused(window)), "and back");
    }

    /// A window 1400 × 1600 on the registering dialog, of the working servers `machines`, drawn as it settles.
    fn repos_window(
        app: &mut gpui::TestAppContext,
        machines: Vec<serde_json::Value>,
    ) -> (Entity<Root>, &mut gpui::VisualTestContext) {
        let (root, cx) = super::super::parts::window_for_test(app, |cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.list = machines.into_iter().map(machine).collect::<Vec<_>>().into();
            live.show_dialog(Dialog::Repos(Repos::default()), cx);
            cx.notify();
        });
        cx.simulate_resize(gpui::size(gpui::px(1400.), gpui::px(1600.)));
        // Drawn once more, as its lists find whether they overflow.
        for _ in 0..2 {
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
        }
        (root, cx)
    }

    // gasho-web's `MachineRepos` (4rtofl/Gasho.Web#54): the registered repositories in a list no taller than 184px, the
    // rest scrolling in it, which gives up the bar's 6px while it overflows; and each working server connected with its
    // own field for a folder typed in.
    #[gpui::test]
    fn each_server_lists_its_repositories_under_184px_and_has_its_own_field(app: &mut gpui::TestAppContext) {
        use gpui::px;

        let many: Vec<_> = (0..8).map(|i| json!({"path": format!("/r{i}")})).collect();
        let (_, cx) = repos_window(
            app,
            vec![
                json!({"id": "m1", "name": "box", "connected": true, "repos": many, "folderRepos": []}),
                json!({"id": "m2", "name": "other", "connected": true, "repos": [{"path": "/x"}], "folderRepos": []}),
            ],
        );
        let list = cx.debug_bounds("registered-repos-m1").expect("m1's list");
        assert_eq!(list.size.height, px(184.));
        let row = cx.debug_bounds("registered-repo-m1-/r0").expect("its first row");
        // Inside its border, and the bar's room.
        assert_eq!(row.size.width, list.size.width - px(2. + 6.));
        let short = cx.debug_bounds("registered-repos-m2").expect("m2's list");
        let row = cx.debug_bounds("registered-repo-m2-/x").expect("its row");
        assert_eq!(row.size.width, short.size.width - px(2.), "no bar");
        assert!(short.size.height < px(184.));
        for field in ["repo-field-m1", "repo-field-m2"] {
            assert!(cx.debug_bounds(field).is_some(), "{field}");
        }
    }

    // gasho-web's `title` of a registered repository's path, which the list cuts.
    #[gpui::test]
    fn a_registered_repository_s_whole_path_is_said_under_the_pointer(app: &mut gpui::TestAppContext) {
        let path = "/home/me/work/a-folder-of-folders/another-folder-in-it/and-the-repository-at-the-end";
        let (_, cx) = repos_window(
            app,
            vec![json!({"id": "m1", "name": "box", "connected": true, "repos": [{"path": path}], "folderRepos": []})],
        );
        let (said, _) = super::super::tooltip::said_over(cx, "registered-repo-path").expect("the whole path");
        assert_eq!(said, path);
    }

    // gasho-web's `MachineRepos`: a working server whose gasho-daemon tells no repositories (`repos` undefined) is too
    // old to register any while it is connected, and tells them once it connects while it is not; one that tells none
    // registered says so, connected or not.
    #[gpui::test]
    fn a_server_that_tells_no_repositories_is_said_to_be_too_old(app: &mut gpui::TestAppContext) {
        let (_, cx) = repos_window(
            app,
            vec![
                json!({"id": "m1", "name": "old", "connected": true, "folderRepos": []}),
                json!({"id": "m2", "name": "away", "connected": false}),
                json!({"id": "m3", "name": "none", "connected": false, "repos": []}),
            ],
        );
        assert!(cx.debug_bounds("repos-old-m1").is_some(), "too old");
        assert!(cx.debug_bounds("repos-offline-m2").is_some(), "told once it connects");
        assert!(cx.debug_bounds("repos-none-m3").is_some(), "none registered, offline");
        for (said, machines) in [
            ("repos-old", ["m2", "m3"]),
            ("repos-offline", ["m1", "m3"]),
            ("repos-none", ["m1", "m2"]),
        ] {
            for m in machines {
                assert!(cx.debug_bounds(format!("{said}-{m}").leak()).is_none(), "{said} of {m}");
            }
        }
        for m in ["m1", "m2", "m3"] {
            assert!(
                cx.debug_bounds(format!("repo-field-{m}").leak()).is_none(),
                "no field on {m}"
            );
        }
    }

    // gasho-web's `disabled={busy !== undefined}` on a working server's field: while the server waits to register a
    // folder or to take a repository off, nothing is typed in the field and a click gives it no focus, Tab passes it
    // over, and it lets the focus go, as Chromium does a field being disabled; another server's stays usable, and the
    // field is usable again once the answer comes.
    #[gpui::test]
    fn a_server_s_field_takes_nothing_while_the_server_waits(app: &mut gpui::TestAppContext) {
        use gpui::{Focusable, Modifiers, VisualTestContext};

        use super::super::sidebar::heading::tests::connect_to;
        use super::super::tests::hub_event;

        let (root, cx) = repos_window(
            app,
            vec![
                json!({"id": "m1", "name": "box", "connected": true, "repos": [{"path": "/r1"}], "folderRepos": []}),
                json!({"id": "m3", "name": "other", "connected": true, "repos": [], "folderRepos": []}),
            ],
        );
        let field = root.read_with(cx, |root, _| root.dialog_focus.repo_fields["m1"].clone());
        let waits = |cx: &mut VisualTestContext| field.read_with(cx, |field, _| field.is_read_only());
        let focused = |cx: &mut VisualTestContext| cx.update(|window, cx| field.focus_handle(cx).is_focused(window));
        let tab_stops = |cx: &mut VisualTestContext| {
            root.read_with(cx, |root, cx| {
                let stops = root.dialog_stops(cx).expect("the dialog's stops");
                ["m1", "m3"].map(|m| stops.iter().any(|stop| *stop == (Stop::RepoField(m.to_owned()), true)))
            })
        };
        field.update(cx, |field, cx| field.set_text("/r3", cx));
        cx.update(|window, cx| window.focus(&field.focus_handle(cx), cx));
        let sent = root.update(cx, |root, cx| {
            let sent = connect_to(root, vec!["repo.register", "repo.unregister"], cx);
            root.register_typed("m1", cx);
            sent
        });
        let asked = sent().expect("repo.register");
        cx.run_until_parked();
        assert!(waits(cx), "nothing is typed in it");
        assert!(!focused(cx), "it lets the focus go");
        assert_eq!(tab_stops(cx), [false, true], "Tab passes it over, not another server's");
        let at = cx.debug_bounds("repo-field-m1").expect("drawn");
        cx.simulate_click(at.center(), Modifiers::none());
        cx.run_until_parked();
        assert!(!focused(cx), "a click gives it no focus");

        root.update(cx, |root, cx| {
            root.ws_event(
                hub_event(json!({
                    "type": "command.result", "requestId": asked["requestId"], "machine": "m1",
                    "result": {"ok": true, "path": "/r3"}
                })),
                cx,
            );
        });
        cx.run_until_parked();
        assert!(!waits(cx), "answered");
        assert_eq!(tab_stops(cx), [true, true]);

        root.update(cx, |root, cx| root.unregister_repo("m1", "/r1", cx));
        sent().expect("repo.unregister");
        cx.run_until_parked();
        assert!(waits(cx), "taking a repository off");
        assert_eq!(tab_stops(cx), [false, true]);
    }

    // gasho-web's `FIELD` with `font-mono` on a working server's field: the folder is typed in the monospaced font, at
    // the `text-sm` of the dialog's other fields.
    #[gpui::test]
    fn a_server_s_field_is_typed_in_the_monospaced_font(app: &mut gpui::TestAppContext) {
        use gpui::px;

        use super::super::theme::MONO;

        let (root, cx) = repos_window(
            app,
            vec![json!({"id": "m1", "name": "box", "connected": true, "repos": [], "folderRepos": []})],
        );
        let field = root.read_with(cx, |root, _| root.dialog_focus.repo_fields["m1"].clone());
        field.update(cx, |field, cx| field.set_text("/r3", cx));
        cx.run_until_parked();
        let (family, size) = field.read_with(cx, |field, _| {
            let (_, font, size) = field.painted().expect("drawn");
            (font.family.clone(), size)
        });
        assert_eq!((family.as_ref(), size), (MONO, px(14.)));
    }

    // Chromium's `input:disabled { cursor: default }`, which gasho-web keeps: the pointer over a working server's field
    // is the arrow while the server waits, and the I-beam over another server's field, which can be typed in.
    #[gpui::test]
    fn the_pointer_over_a_server_s_field_is_the_arrow_while_the_server_waits(app: &mut gpui::TestAppContext) {
        use gpui::{CursorStyle, point, px};

        use super::super::parts::cursor_at;
        use super::super::sidebar::heading::tests::connect_to;

        let (root, cx) = repos_window(
            app,
            vec![
                json!({"id": "m1", "name": "box", "connected": true, "repos": [], "folderRepos": []}),
                json!({"id": "m3", "name": "other", "connected": true, "repos": [], "folderRepos": []}),
            ],
        );
        let over = |machine: &str, cx: &mut gpui::VisualTestContext| {
            let field = root.read_with(cx, |root, _| root.dialog_focus.repo_fields[machine].clone());
            field.read_with(cx, |field, _| field.painted().expect("drawn").0) + point(px(2.), px(2.))
        };
        let at = over("m1", cx);
        assert_eq!(cursor_at(cx, at), CursorStyle::IBeam, "it can be typed in");

        let field = root.read_with(cx, |root, _| root.dialog_focus.repo_fields["m1"].clone());
        field.update(cx, |field, cx| field.set_text("/r3", cx));
        let sent = root.update(cx, |root, cx| {
            let sent = connect_to(root, vec!["repo.register"], cx);
            root.register_typed("m1", cx);
            sent
        });
        sent().expect("repo.register");
        cx.run_until_parked();
        let at = over("m1", cx);
        assert_eq!(cursor_at(cx, at), CursorStyle::Arrow, "its server waits");
        let other = over("m3", cx);
        assert_eq!(cursor_at(cx, other), CursorStyle::IBeam, "another server's");
    }

    // gasho-web's `disabled={busy}` on the name of `NameDialog`, which renames and forks a session: while the name sent
    // waits for its answer, nothing is typed in the field and a click gives it no focus, Tab passes it over, it lets the
    // focus go, as Chromium does a field being disabled, and the pointer over it is the arrow; refused, the field can be
    // typed in again.
    #[gpui::test]
    fn a_session_s_name_takes_nothing_while_it_is_sent(app: &mut gpui::TestAppContext) {
        use gpui::{CursorStyle, Focusable, Modifiers, VisualTestContext, point, px};

        use super::super::parts::{cursor_at, window_for_test};
        use super::super::sidebar::heading::tests::connect_to;
        use super::super::tests::hub_event;
        use super::super::{FORK_NAME, SESSION_NAME};

        let (root, cx) = window_for_test(app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.machines.list = vec![machine(json!({
                "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.60.0",
                "sessions": [{"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"}]
            }))]
            .into();
            root
        });
        cx.simulate_resize(gpui::size(px(1200.), px(900.)));
        cx.run_until_parked();
        let sent = root.update(cx, |root, cx| {
            connect_to(root, vec!["session.rename", "session.fork"], cx)
        });
        for (index, kind) in [(SESSION_NAME, "session.rename"), (FORK_NAME, "session.fork")] {
            root.update_in(cx, |root, window, cx| {
                if index == SESSION_NAME {
                    root.ask_rename("m1", "s1", window, cx);
                } else {
                    root.ask_fork("m1", "s1", window, cx);
                }
            });
            cx.run_until_parked();
            let field = root.read_with(cx, |root, cx| root.field(index, cx).clone());
            let waits = |cx: &mut VisualTestContext| field.read_with(cx, |field, _| field.is_read_only());
            let focused =
                |cx: &mut VisualTestContext| cx.update(|window, cx| field.focus_handle(cx).is_focused(window));
            let tab_stop = |cx: &mut VisualTestContext| {
                root.read_with(cx, |root, cx| {
                    let stops = root.dialog_stops(cx).expect("the dialog's stops");
                    stops.contains(&(Stop::Field(index), true))
                })
            };
            cx.update(|window, cx| window.focus(&field.focus_handle(cx), cx));
            root.update(cx, |root, cx| {
                root.set_value(index, "new", cx);
                if index == SESSION_NAME {
                    root.save_session_name(cx);
                } else {
                    root.send_fork(cx);
                }
            });
            let asked = sent().expect(kind);
            cx.run_until_parked();
            assert!(waits(cx), "{kind}: nothing is typed in it");
            assert!(!focused(cx), "{kind}: it lets the focus go");
            assert!(!tab_stop(cx), "{kind}: Tab passes it over");
            let at = field.read_with(cx, |field, _| field.painted().expect("drawn").0) + point(px(2.), px(2.));
            assert_eq!(cursor_at(cx, at), CursorStyle::Arrow, "{kind}");
            cx.simulate_click(at, Modifiers::none());
            cx.run_until_parked();
            assert!(!focused(cx), "{kind}: a click gives it no focus");

            root.update(cx, |root, cx| {
                root.ws_event(
                    hub_event(json!({
                        "type": "command.result", "requestId": asked["requestId"], "machine": "m1",
                        "result": {"ok": false, "error": "refused"}
                    })),
                    cx,
                );
            });
            cx.run_until_parked();
            assert!(!waits(cx), "{kind}: refused, it can be typed in again");
            assert!(tab_stop(cx), "{kind}");
            assert_eq!(cursor_at(cx, at), CursorStyle::IBeam, "{kind}");
            root.update(cx, |root, cx| root.close_modal(cx));
            cx.run_until_parked();
        }
    }

    // gasho-web's `max-h-48` list of the sessions that end with the worktree: past it, the list scrolls in itself, and
    // gives up the bar's 6px while it overflows.
    #[test]
    fn the_sessions_ending_with_a_worktree_scroll_past_192px() {
        use gpui::px;

        use super::super::theme::Ping;

        for (count, gutter) in [(2, 0.), (12, 6.)] {
            let mut app = gpui::TestAppContext::single();
            let (root, cx) = super::super::parts::window_for_test(&mut app, |cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let Dialog::WorktreeRemove(mut d) = worktree_remove(Some("feat"), false) else {
                    unreachable!()
                };
                d.sessions = (0..count)
                    .map(|i| (format!("s{i}"), format!("会話 {i}"), gpui::rgb(0x34d399), Ping::Still))
                    .collect();
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                live.show_dialog(Dialog::WorktreeRemove(d), cx);
                cx.notify();
            });
            cx.simulate_resize(gpui::size(px(1400.), px(900.)));
            for _ in 0..2 {
                root.update(cx, |_, cx| cx.notify());
                cx.run_until_parked();
            }
            let list = cx.debug_bounds("worktree-remove-sessions").expect("the list");
            let row = cx.debug_bounds("worktree-remove-session-s0").expect("its first row");
            // Inside its border and its `p-1`, and the bar's room.
            assert_eq!(
                row.size.width,
                list.size.width - px(2. + 8. + gutter),
                "{count} sessions"
            );
            if gutter > 0. {
                assert_eq!(list.size.height, px(192.));
            }
        }
    }

    fn worktree_remove(branch: Option<&str>, busy: bool) -> Dialog {
        Dialog::WorktreeRemove(WorktreeRemove {
            machine: "m1".into(),
            machine_name: "box".into(),
            path: "/wt".into(),
            branch: branch.map(Into::into),
            sessions: vec![],
            other_agent: false,
            working: false,
            delete_branch: true,
            busy: busy.then(|| "r1".to_owned()),
            error: None,
            changes: None,
        })
    }

    // gasho-web's `AlertDialog`s: Tab goes round what can take the focus in the order it shows, the checkbox before
    // the buttons, passing over what is disabled while an answer is awaited.
    #[test]
    fn tab_goes_through_a_confirming_dialog_its_checkbox_then_its_buttons() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let mut stops = |dialog: Dialog| {
                    let Screen::Connected(live) = &mut root.screen else {
                        panic!("expected connected screen");
                    };
                    live.show_dialog(dialog, cx);
                    root.dialog_stops(cx).expect("a confirming dialog has stops")
                };
                let (branch, cancel, confirm) = (Control::DeleteBranch, Control::Cancel, Control::Confirm);
                assert_eq!(
                    stops(worktree_remove(Some("feat"), false)),
                    [
                        control(branch.clone(), true),
                        control(cancel.clone(), true),
                        control(confirm.clone(), true)
                    ]
                );
                assert_eq!(
                    stops(worktree_remove(None, false)),
                    [control(cancel.clone(), true), control(confirm.clone(), true)]
                );
                assert_eq!(
                    stops(worktree_remove(Some("feat"), true)),
                    [
                        control(branch, false),
                        control(cancel.clone(), false),
                        control(confirm.clone(), false)
                    ]
                );
                let revoke = |busy| {
                    Dialog::DeviceRevoke(DeviceDialog {
                        id: "d1".into(),
                        name: "phone".into(),
                        kind: "browser".into(),
                        current: false,
                        busy,
                        error: None,
                    })
                };
                assert_eq!(
                    stops(revoke(false)),
                    [control(cancel.clone(), true), control(confirm.clone(), true)]
                );
                assert_eq!(
                    stops(revoke(true)),
                    [control(cancel.clone(), false), control(confirm.clone(), false)]
                );
                // Nothing left to end: 「終了する」 is passed over.
                let end = |busy: Option<&str>| {
                    Dialog::EndOutside(EndOutside {
                        machine: "m1".into(),
                        machine_name: "box".into(),
                        worktree_path: "/wt".into(),
                        worktree_key: "m1:/wt".into(),
                        sessions: vec![],
                        busy: busy.map(Into::into),
                        pending: vec![],
                        ended_so_far: vec![],
                        warnings: vec![],
                        error: None,
                    })
                };
                assert_eq!(
                    stops(end(None)),
                    [control(cancel.clone(), true), control(confirm.clone(), false)]
                );
                assert_eq!(
                    stops(end(Some("r1"))),
                    [control(cancel, false), control(confirm, false)]
                );
            });
            quit(cx);
        });
    }

    // The window of the tests, on a session open, and a worktree of the repository with a branch and two sessions
    // outside Gasho in it.
    fn confirming_window(app: &mut gpui::TestAppContext) -> (Entity<Root>, &mut gpui::VisualTestContext) {
        let (root, cx) = super::super::parts::window_for_test(app, |cx| root_for_test("m1", "s1", cx));
        let session = |id: &str| {
            json!({
                "sessionId": id, "cwd": "/repo-wt", "managed": false, "status": "idle", "pid": 100,
                "name": "端末", "title": format!("{id} の{}", "とても長い題".repeat(12)),
                "worktree": {"path": "/repo-wt", "repo": "/repo", "branch": "feat"}
            })
        };
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                panic!("expected connected screen");
            };
            live.machines.list = vec![machine(json!({
                "id": "m1", "name": "box", "connected": true, "canRemoveWorktree": true, "canEnd": true,
                "repos": [{"path": "/repo", "worktrees": [{"path": "/repo-wt", "branch": "feat"}]}],
                "sessions": [
                    session("o1"),
                    session("o2"),
                    {"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle", "pid": 101}
                ]
            }))]
            .into();
            cx.notify();
        });
        cx.run_until_parked();
        (root, cx)
    }

    fn focused(root: &Entity<Root>, cx: &mut gpui::VisualTestContext) -> Option<Control> {
        let focused = cx.update(|window, cx| window.focused(cx));
        root.read_with(cx, |root, _| {
            root.dialog_focus
                .controls
                .iter()
                .find(|(_, focus)| Some(&focus.handle) == focused.as_ref())
                .map(|(control, _)| control.clone())
        })
    }

    /// The rings drawn as the window is drawn again, and the color of the last and whether it was a checkbox's.
    fn rings(root: &Entity<Root>, cx: &mut gpui::VisualTestContext) -> (usize, Option<gpui::Hsla>, bool) {
        use super::super::focus_ring::drawn;

        let before = drawn::times();
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        (drawn::times() - before, drawn::last(), drawn::last_outline())
    }

    // gasho-web's `AlertDialog` (Radix): as it opens, its cancel has the focus, the ring showing only where a key was
    // pressed last (a script's `focus()` in Chromium); Tab goes round its checkbox and buttons, Space ticks the box,
    // Enter presses a button; closed, the focus goes back to what had it (`lib/focus-back.ts`).
    #[gpui::test]
    fn a_confirming_dialog_opens_with_the_focus_on_its_cancel_and_gives_it_back_as_it_closes(
        app: &mut gpui::TestAppContext,
    ) {
        let (root, cx) = confirming_window(app);
        // Opened from a menu by the pointer, the message box having the focus.
        cx.simulate_click(gpui::point(gpui::px(1.), gpui::px(1.)), gpui::Modifiers::none());
        let input = root.read_with(cx, |root, cx| root.focus(INPUT, cx));
        cx.update(|window, cx| window.focus(&input, cx));
        cx.run_until_parked();
        assert!(
            cx.update(|window, _| input.is_focused(window)),
            "the message box has the focus"
        );

        let key = gasho_gpui::worktree::key("m1", "/repo-wt");
        root.update(cx, |root, cx| root.open_worktree_remove(&key, cx));
        cx.run_until_parked();
        assert_eq!(focused(&root, cx), Some(Control::Cancel));
        assert_eq!(
            root.read_with(cx, |root, _| root.dialog_opener.clone()),
            Some(input.clone())
        );
        assert_eq!(rings(&root, cx).0, 0, "opened by the pointer: no ring");

        let ring = Some(gpui::Hsla::from(super::super::theme::alpha(0x737373, 0x80)));
        cx.simulate_keystrokes("tab");
        assert_eq!(focused(&root, cx), Some(Control::Confirm));
        assert_eq!(rings(&root, cx), (1, ring, false), "by the keyboard");
        cx.simulate_keystrokes("tab");
        assert_eq!(
            focused(&root, cx),
            Some(Control::DeleteBranch),
            "round to the checkbox first in it"
        );
        assert_eq!(rings(&root, cx), (1, ring, true), "Chromium's ring round the checkbox");
        cx.simulate_keystrokes("tab");
        assert_eq!(focused(&root, cx), Some(Control::Cancel));
        cx.simulate_keystrokes("shift-tab");
        assert_eq!(focused(&root, cx), Some(Control::DeleteBranch));

        let ticked = |root: &Entity<Root>, cx: &mut gpui::VisualTestContext| {
            root.read_with(cx, |root, cx| match &root.screen {
                Screen::Connected(live) => match live.dialog(cx) {
                    Some(Dialog::WorktreeRemove(d)) => Some(d.delete_branch),
                    _ => None,
                },
                _ => None,
            })
        };
        cx.simulate_keystrokes("enter");
        assert_eq!(ticked(&root, cx), Some(true), "Enter does not tick a checkbox");
        cx.simulate_keystrokes("space");
        assert_eq!(ticked(&root, cx), Some(false), "Space does");

        cx.simulate_keystrokes("tab");
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        assert_eq!(ticked(&root, cx), None, "Enter on its cancel closes it");
        assert!(
            cx.update(|window, _| input.is_focused(window)),
            "the focus is back in the message box"
        );
    }

    // A dialog occludes the window under it, whose own element hears nothing of what is pressed in the dialog.
    #[gpui::test]
    fn what_is_pressed_in_a_dialog_has_no_ring_though_a_key_opened_it(app: &mut gpui::TestAppContext) {
        let (root, cx) = confirming_window(app);
        let input = root.read_with(cx, |root, cx| root.focus(INPUT, cx));
        cx.update(|window, cx| window.focus(&input, cx));
        cx.run_until_parked();
        cx.simulate_keystrokes("x");
        let key = gasho_gpui::worktree::key("m1", "/repo-wt");
        root.update(cx, |root, cx| root.open_worktree_remove(&key, cx));
        cx.run_until_parked();
        assert_eq!(focused(&root, cx), Some(Control::Cancel));
        assert_eq!(rings(&root, cx).0, 1, "opened by a key");
        cx.simulate_keystrokes("tab");
        assert_eq!(focused(&root, cx), Some(Control::Confirm));
        assert_eq!(rings(&root, cx).0, 1, "Tab brought the focus there");

        let checkbox = cx.debug_bounds("delete-branch-box").expect("the checkbox").center();
        cx.simulate_click(checkbox, gpui::Modifiers::none());
        cx.run_until_parked();
        assert_eq!(
            focused(&root, cx),
            Some(Control::DeleteBranch),
            "a click gives it the focus"
        );
        assert_eq!(rings(&root, cx).0, 0, "pressed by the pointer");

        cx.simulate_keystrokes("tab");
        assert_eq!(focused(&root, cx), Some(Control::Cancel));
        assert_eq!(rings(&root, cx).0, 1, "Tab again");
    }

    // 4rtofl/Gasho.Epic#1815: a dialog scrolls whole, its bar down its side from one round corner to the other.
    #[gpui::test]
    fn the_thumb_of_a_dialog_taller_than_the_window_stays_inside_its_round_corners(app: &mut gpui::TestAppContext) {
        use gpui::{Bounds, Modifiers, MouseButton, Pixels, VisualTestContext, point, px, size};

        use super::super::parts::painted_boxes;
        use super::super::scrollbar::{out_of_panel, thumbs_on};
        use super::super::theme::RADIUS_2XL;

        fn drawn(root: &Entity<Root>, cx: &mut VisualTestContext) -> (Bounds<Pixels>, Bounds<Pixels>) {
            for _ in 0..3 {
                cx.executor().advance_clock(std::time::Duration::from_millis(500));
                root.update(cx, |_, cx| cx.notify());
                cx.run_until_parked();
            }
            let thumbs = thumbs_on("worktree-remove").expect("the dialog has a scrollbar");
            let [thumb] = thumbs[..] else {
                panic!("one thumb, not {thumbs:?}")
            };
            let boxes = painted_boxes(cx);
            let panel = (boxes.iter())
                .find(|b| b.sides == [true; 4] && (b.bounds.size.width - px(448.)).abs() < px(0.5))
                .unwrap_or_else(|| panic!("the panel is not among {boxes:?}"));
            (thumb, panel.bounds)
        }

        let (root, cx) = confirming_window(app);
        cx.simulate_resize(size(px(1000.), px(240.)));
        let key = gasho_gpui::worktree::key("m1", "/repo-wt");
        root.update(cx, |root, cx| root.open_worktree_remove(&key, cx));
        let (first, panel) = drawn(&root, cx);
        let out = out_of_panel(first, panel, RADIUS_2XL);
        assert!(out < 0.01, "at the head, {first:?} is {out}px out of {panel:?}");

        let drag = |cx: &mut VisualTestContext, thumb: Bounds<Pixels>, to: f32| {
            let to = point(thumb.center().x, px(to));
            cx.simulate_mouse_down(thumb.center(), MouseButton::Left, Modifiers::none());
            cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
            cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
            drawn(&root, cx).0
        };
        let last = drag(cx, first, 2000.);
        assert!(last.top() > first.top(), "dragged down");
        let out = out_of_panel(last, panel, RADIUS_2XL);
        assert!(out < 0.01, "at the foot, {last:?} is {out}px out of {panel:?}");

        // Past the track's foot, in the corner, a press comes neither to the bar nor to what is behind the dialog, which
        // closes it.
        assert_eq!(drag(cx, last, -2000.), first);
        let below = last.bottom() + (panel.bottom() - last.bottom()) / 2.;
        cx.simulate_click(point(last.center().x, below), Modifiers::none());
        assert_eq!(drawn(&root, cx).0, first, "it does not scroll");
        assert!(root.read_with(
            cx,
            |root, cx| matches!(&root.screen, Screen::Connected(live) if live.dialog(cx).is_some())
        ));
    }

    // gasho-web's `sessionLabel` and `title`: a session of a terminal is named by its title before its name.
    #[gpui::test]
    fn the_whole_name_of_a_session_to_end_is_said_under_the_pointer(app: &mut gpui::TestAppContext) {
        let (root, cx) = confirming_window(app);
        root.update(cx, |root, cx| root.ask_end_outside("m1", "/repo-wt", cx));
        cx.run_until_parked();
        cx.executor().advance_clock(std::time::Duration::from_secs(1));
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        let said = super::super::tooltip::said_over(cx, "end-outside-o1").expect("its name");
        assert_eq!(said.0, format!("o1 の{}", "とても長い題".repeat(12)));
    }

    #[gpui::test]
    fn each_confirming_dialog_opens_with_the_focus_on_its_cancel(app: &mut gpui::TestAppContext) {
        let (root, cx) = confirming_window(app);
        let open = |root: &Entity<Root>,
                    cx: &mut gpui::VisualTestContext,
                    open: &dyn Fn(&mut Root, &mut gpui::Context<Root>)| {
            root.update(cx, |root, cx| open(root, cx));
            cx.run_until_parked();
            let shown = focused(root, cx);
            // The focus is on the button itself: Enter presses it.
            cx.simulate_keystrokes("enter");
            cx.run_until_parked();
            let closed = root.read_with(
                cx,
                |root, cx| matches!(&root.screen, Screen::Connected(live) if live.dialog(cx).is_none()),
            );
            assert!(closed, "Enter on its cancel closes it");
            shown
        };
        assert_eq!(
            open(&root, cx, &|root, cx| root.ask_end_outside("m1", "/repo-wt", cx)),
            Some(Control::Cancel)
        );
        assert_eq!(
            open(&root, cx, &|root, cx| root
                .open_repo_unregister("m1", "/repo", "repo", cx)),
            Some(Control::Cancel)
        );
        let key = gasho_gpui::worktree::key("m1", "/repo-wt");
        assert_eq!(
            open(&root, cx, &|root, cx| root
                .open_bulk_remove(std::slice::from_ref(&key), cx)),
            Some(Control::Cancel)
        );
        let stops = root.update(cx, |root, cx| {
            root.open_bulk_remove(std::slice::from_ref(&key), cx);
            let stops = root.dialog_stops(cx);
            root.close_modal(cx);
            stops
        });
        assert_eq!(
            stops.expect("a confirming dialog has stops"),
            [
                control(Control::DeleteBranch, true),
                control(Control::Cancel, true),
                control(Control::Confirm, true)
            ]
        );
        let revoke = |root: &mut Root, cx: &mut gpui::Context<Root>| {
            root.open_dialog(
                Dialog::DeviceRevoke(DeviceDialog {
                    id: "d1".into(),
                    name: "phone".into(),
                    kind: "browser".into(),
                    current: false,
                    busy: false,
                    error: None,
                }),
                cx,
            )
        };
        assert_eq!(open(&root, cx, &revoke), Some(Control::Cancel));
    }

    #[test]
    fn the_focus_goes_back_to_the_opener_once_the_dialog_or_the_palette_closes() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| root_for_test("m1", "s1", cx));
            root.update(cx, |root, cx| {
                let (opener, in_dialog) = (cx.focus_handle(), cx.focus_handle());
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                live.show_dialog(Dialog::Repos(Repos::default()), cx);
                root.dialog_opener = Some(opener.clone());
                assert_eq!(root.closed_opener(cx), None);

                // Esc, ✕ and 「やめる」 close it; the opener is given back once.
                root.close_modal(cx);
                assert_eq!(root.closed_opener(cx), Some(opener.clone()));
                assert_eq!(root.closed_opener(cx), None);

                // The palette gives back what had the focus before it.
                root.overlay.as_mut(cx).palette = Some(0);
                root.palette_opener = Some(opener.clone());
                assert_eq!(root.closed_opener(cx), None);
                root.close_palette(cx);
                assert_eq!(root.closed_opener(cx), Some(opener.clone()));

                // The palette opened over the dialog, and both closed: the dialog's opener.
                let Screen::Connected(live) = &mut root.screen else {
                    panic!("expected connected screen");
                };
                live.show_dialog(Dialog::Repos(Repos::default()), cx);
                root.dialog_opener = Some(opener.clone());
                root.overlay.as_mut(cx).palette = Some(0);
                root.palette_opener = Some(in_dialog);
                root.close_palette(cx);
                root.close_modal(cx);
                assert_eq!(root.closed_opener(cx), Some(opener));
                assert_eq!(root.closed_opener(cx), None);
            });
            quit(cx);
        });
    }
}

#[cfg(all(test, target_os = "linux"))]
mod press_tests {
    use gpui::{
        Context, KeyUpEvent, Keystroke, Modifiers, TestAppContext, VisualTestContext, Window, div, prelude::*, px,
    };

    use super::super::ScrollFocus;
    use super::press_on;

    /// A dialog's button that keeps the focus as it is pressed, counting how many times it is.
    struct Button {
        focus: ScrollFocus,
        times: usize,
    }

    impl Render for Button {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let button = div().id("button").debug_selector(|| "button".into()).size(px(40.));
            div()
                .p_10()
                .child(press_on(button, Some(&self.focus), true, cx, |this, _, cx| {
                    this.times += 1;
                    cx.notify();
                }))
        }
    }

    fn press_and_let_go(cx: &mut VisualTestContext, key: &'static str) {
        cx.simulate_keystrokes(key);
        cx.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse(key).unwrap(),
        });
        cx.run_until_parked();
    }

    // A button of gasho-web's acts once as Enter or Space goes down, and not again as gpui clicks it as the key is let
    // go (the focus stays on it); a click acts once.
    #[gpui::test]
    fn a_button_that_keeps_the_focus_is_pressed_once_by_each_key_and_by_a_click(app: &mut TestAppContext) {
        let (button, cx) = app.add_window_view(|_, cx| Button {
            focus: ScrollFocus::new(cx.focus_handle()),
            times: 0,
        });
        cx.run_until_parked();
        cx.update(|window, cx| {
            window.activate_window();
            let focus = button.read(cx).focus.handle.clone();
            window.focus(&focus, cx);
        });
        cx.run_until_parked();
        let times = |cx: &mut VisualTestContext| button.read_with(cx, |button, _| button.times);

        press_and_let_go(cx, "enter");
        assert_eq!(times(cx), 1, "Enter");
        press_and_let_go(cx, "space");
        assert_eq!(times(cx), 2, "Space");
        let at = cx.debug_bounds("button").expect("drawn").center();
        cx.simulate_click(at, Modifiers::none());
        assert_eq!(times(cx), 3, "a click");
    }
}
