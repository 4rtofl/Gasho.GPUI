// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The automations as Reactions (the trial feature [`REACTIONS`](gasho_gpui::trial::REACTIONS), 4rtofl/Gasho.Epic#823), as gasho-web shows them
//! (`lib/reactions.ts`, `lib/reaction-store.ts`): an automation is a Reaction, shown by its emoji or its name's initials.
//! Under the sidebar's items, the heading 「Reactions」 and EasyUI's AvatarStack of every working server's Reactions in
//! the order they ran ([`stack`]); the Reactions screen, a list and the conversation of each, where what it does is
//! decided and what it did is posted ([`screen`], [`post`]); and the dialog that makes one and changes its name and
//! emoji (`dialogs::reaction`).
//!
//! Off, and with a gasho-daemon that does not tell `canReactions`, the sidebar has 「自動処理」 and its screen, as before.
//!
//! What this keeps besides the Gasho server's state: the records of the runs of each working server, read once with
//! `automation.runs` and then added to or replaced as `automationRun` tells them (in [`Live`], read again on each
//! connection); and, in the app's own settings file, when each conversation was last opened (its posts are unread until
//! then) and which conversation was opened last.

mod at_work;
#[cfg(all(test, target_os = "linux", feature = "canary"))]
mod key_tests;
#[cfg(all(test, target_os = "linux", feature = "canary"))]
mod look_tests;
#[cfg(all(test, target_os = "linux", feature = "canary"))]
mod more_tests;
mod post;
mod screen;
#[cfg(all(test, target_os = "linux"))]
pub(super) mod screen_tests;

pub(super) use at_work::AtWork;
pub(super) use post::{Post, post_page};
pub(super) use screen::{intro, render, runs_pane, transcript};

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};
use std::time::Duration;

use gasho_gpui::automation::{Automation, AutomationFolder, AutomationRun, AutomationTrigger, by_run, month_day_time};
use gasho_gpui::i18n;
use gasho_gpui::state::{
    ClientToHub, CommandResult, MachineInfo, SessionInfo, SessionStatus, not_connected, result_lost,
};
use gasho_gpui::usage::now_ms;
use gpui::{Context, ScrollHandle};

use super::automations::RunRow;
use super::dialogs::menu_step;
use super::{Detail, Link, Live, Root, Route, Screen};

/// The records read from each working server: as many as gasho-daemon gives at most.
const RUNS: u32 = 500;
/// The Reactions shown at most in the stack: the rest are in the dropdown of "+N".
pub(super) const STACK_MAX: usize = 5;
/// The emoji offered for a Reaction, after 「絵文字なし」: 24 cells in all.
pub(super) const EMOJIS: [&str; 23] = [
    "👀", "🩹", "🔧", "☀️", "🚀", "💬", "🧪", "📝", "🔔", "🧹", "🐛", "✅", "📦", "🛰️", "🧭", "🌙", "⚡", "🔍", "📣",
    "🧯", "🗂️", "⏰", "🤝",
];
/// A Reaction's name: 1 to 80 characters, as gasho-daemon takes it.
pub(super) const MAX_NAME: usize = 80;
const WAIT: Duration = Duration::from_secs(60);

/// The key a Reaction is known by on this machine: `<working server>/<automation>` (gasho-web's `reactionKey`).
pub(super) fn key(machine: &str, id: &str) -> String {
    format!("{machine}/{id}")
}

/// Whether the screen shows the automations as Reactions: the trial feature is on, and a working server's gasho-daemon
/// keeps them (gasho-web's `showsReactions`).
pub(super) fn shown(live: &Live) -> bool {
    gasho_gpui::trial::REACTIONS && live.machines.list.iter().any(|m| m.can_reactions)
}

/// The working servers whose gasho-daemon is older than the Reactions, with automations: theirs are not shown, and the
/// list says why (gasho-web's `olderMachines`).
pub(super) fn older(live: &Live) -> Vec<&MachineInfo> {
    (live.machines.list.iter())
        .filter(|m| !m.can_reactions && m.can_automations && m.automations.as_ref().is_some_and(|a| !a.is_empty()))
        .collect()
}

/// A Reaction with its working server.
#[derive(Clone, Copy)]
pub(super) struct Listed<'a> {
    pub(super) machine: &'a MachineInfo,
    pub(super) automation: &'a Automation,
}

impl Listed<'_> {
    pub(super) fn key(&self) -> String {
        key(&self.machine.id, &self.automation.id)
    }

    /// Its conversation's session, while it is there.
    pub(super) fn chat_session(&self) -> Option<&SessionInfo> {
        let id = self.automation.chat_session_id.as_deref()?;
        self.machine.sessions.iter().find(|s| s.session_id == id)
    }
}

/// The Reactions of the working servers that keep them (gasho-web's `listReactions`): the working servers' in their
/// order, each's as it lists them.
pub(super) fn listed(live: &Live) -> Vec<Listed<'_>> {
    (live.machines.list.iter())
        .filter(|m| m.can_reactions)
        .flat_map(|m| (m.automations.iter().flatten()).map(move |automation| Listed { machine: m, automation }))
        .collect()
}

/// `list` in the order they last ran, the latest first; those that never ran after them, as they were listed
/// (gasho-web's `byLastRun`).
pub(super) fn by_last_run(list: Vec<Listed<'_>>) -> Vec<Listed<'_>> {
    by_run(list.into_iter().map(|r| (r.automation.last_run_at, r)).collect())
}

/// The groups of the screen's list (gasho-web's `ReactionGroup`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Group {
    Draft,
    Enabled,
    Paused,
}

impl Group {
    pub(super) fn of(a: &Automation) -> Self {
        if a.draft {
            Self::Draft
        } else if a.enabled {
            Self::Enabled
        } else {
            Self::Paused
        }
    }

    pub(super) fn title(self) -> Cow<'static, str> {
        i18n::text(match self {
            Self::Draft => "reactions-group-draft",
            Self::Enabled => "reactions-group-enabled",
            Self::Paused => "reactions-group-paused",
        })
    }
}

/// The Reactions under 作りかけ, 有効 and 停止中, as they were listed; a group with none is left out (gasho-web's
/// `groupReactions`).
pub(super) fn groups<'a>(list: &[Listed<'a>]) -> Vec<(Group, Vec<Listed<'a>>)> {
    [Group::Draft, Group::Enabled, Group::Paused]
        .into_iter()
        .filter_map(|group| {
            let items: Vec<Listed<'a>> = list
                .iter()
                .filter(|r| Group::of(r.automation) == group)
                .copied()
                .collect();
            (!items.is_empty()).then_some((group, items))
        })
        .collect()
}

/// Drawn dim: paused (not a draft, which is not enabled either).
pub(super) fn dim(a: &Automation) -> bool {
    !a.enabled && !a.draft
}

/// Whether a Reaction has posts not read on this machine: one ran after its conversation was last opened. One never
/// seen here has none (`opened` absent): it is taken as read when first seen (gasho-web's `isUnread`).
pub(super) fn unread(opened: Option<f64>, a: &Automation) -> bool {
    opened.is_some_and(|opened| a.last_run_at.is_some_and(|at| at > opened))
}

/// The tooltip of a Reaction in the AvatarStack: 「ci-fix · 12/15 14:04」, its name alone while it never ran
/// (gasho-web's `stackTip`).
pub(super) fn stack_tip(a: &Automation, offset: i64) -> String {
    match a.last_run_at.filter(|at| *at > 0.) {
        Some(at) => i18n::in_a_row([&a.name, &month_day_time(at, offset)]),
        None => a.name.clone(),
    }
}

/// Why ▷ cannot run a Reaction now; none when it can (gasho-web's `cannotRunText`). A draft has nothing to do yet, one
/// that starts in the pull request's worktree has no pull request to run for, and one that starts in the folder of the
/// session that stopped has no such session.
pub(super) fn cannot_run(a: &Automation) -> Option<Cow<'static, str>> {
    if a.draft {
        return Some(i18n::text("reactions-run-undecided"));
    }
    if matches!(a.folder, Some(AutomationFolder::Worktree)) {
        return Some(i18n::text(
            if matches!(a.trigger, Some(AutomationTrigger::Session { .. })) {
                "reactions-run-needs-session"
            } else {
                "reactions-run-needs-pr"
            },
        ));
    }
    None
}

/// Why a name cannot be given to a Reaction of `automations` (that of `except` being renamed); none when it can
/// (gasho-web's `nameProblem`).
pub(super) fn name_problem(name: &str, automations: &[Automation], except: Option<&str>) -> Option<String> {
    let name = name.trim();
    if name.is_empty() {
        return Some(i18n::text("reactions-name-empty").into());
    }
    if name.chars().count() > MAX_NAME {
        return Some(i18n::text_with("reactions-name-long", [("max", i18n::plain(MAX_NAME))]));
    }
    if (automations.iter()).any(|a| Some(a.id.as_str()) != except && a.name == name) {
        return Some(i18n::text("reactions-name-taken").into());
    }
    None
}

/// What the conversation shows in the order of time (gasho-web's `interleave`): a turn, or a post, by its place among
/// its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Item {
    Turn(usize),
    Post(usize),
}

/// The pages of a conversation and the posts among them, in the order of time: each turn (`turns`: when its instruction
/// was written, none when it is not known) in its own order, and before it the posts that came before it; the rest at
/// the end.
pub(super) fn interleave(turns: &[Option<f64>], posts: &[f64]) -> Vec<Item> {
    let mut order: Vec<(f64, usize)> = posts.iter().copied().zip(0..).collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut out = Vec::with_capacity(turns.len() + posts.len());
    let mut next = order.into_iter().peekable();
    for (i, at) in turns.iter().enumerate() {
        if let Some(at) = at {
            while let Some((_, p)) = next.next_if(|(post, _)| post < at) {
                out.push(Item::Post(p));
            }
        }
        out.push(Item::Turn(i));
    }
    out.extend(next.map(|(_, p)| Item::Post(p)));
    out
}

/// The records of a working server, read once since it connected and added to since.
#[derive(Debug, Default)]
pub(super) struct MachineRecords {
    /// The latest first.
    pub(super) runs: Vec<RunRow>,
    /// Asked for once since this connection: not asked for again where they could not be read, until the screen is
    /// opened again.
    asked: bool,
    /// Read with `automation.runs` once since this connection: `automationRun` adds to them since.
    read: bool,
    pub(super) error: Option<String>,
}

/// The records of the runs of every working server, kept for the connection (gasho-web's `RunsState` of each).
#[derive(Debug, Default)]
pub(super) struct Records {
    machines: HashMap<String, MachineRecords>,
}

impl MachineRecords {
    /// The connection was lost: what was asked has no answer, and they are read again once it is back.
    fn lost(&mut self) {
        self.asked = false;
        self.read = false;
    }
}

impl Records {
    /// A record told by gasho-daemon (a session started, an event let pass, a reply done) goes in at once, also before
    /// the records were read: reading them keeps it.
    pub(super) fn told(&mut self, machine: &str, run: AutomationRun) {
        let records = self.machines.entry(machine.to_owned()).or_default();
        with_run(&mut records.runs, machine, run);
    }

    /// The records read from `machine`, as they were answered.
    fn read(&mut self, machine: &str, result: &CommandResult) {
        let records = self.machines.entry(machine.to_owned()).or_default();
        if !result.ok {
            records.read = false;
            records.error =
                Some((result.error.clone()).unwrap_or_else(|| i18n::text("reactions-history-not-loaded").into()));
            return;
        }
        records.read = true;
        records.error = None;
        // The records told while they were being read are newer than what was read.
        for run in result.automation_runs.iter().flatten() {
            if !records.runs.iter().any(|r| r.run.id == run.id) {
                records.runs.push(RunRow {
                    machine: machine.to_owned(),
                    run: run.clone(),
                });
            }
        }
        records.runs.sort_by(|a, b| b.run.at.total_cmp(&a.run.at));
    }

    /// Whether `machine`'s records are to be asked for.
    fn to_read(&self, machine: &str) -> bool {
        self.machines.get(machine).is_none_or(|r| !r.asked && !r.read)
    }

    fn asking(&mut self, machine: &str) {
        let records = self.machines.entry(machine.to_owned()).or_default();
        records.asked = true;
        records.error = None;
    }

    /// The connection was lost: what was asked has no answer, and the records are read again once it is back.
    fn connection_lost(&mut self) {
        self.machines.values_mut().for_each(MachineRecords::lost);
    }

    /// The records of the `machines` that are away: what runs until they are back is not told.
    fn away(&mut self, machines: &[MachineInfo]) {
        for machine in machines.iter().filter(|m| !m.connected) {
            if let Some(records) = self.machines.get_mut(&machine.id) {
                records.lost();
            }
        }
    }

    /// The screen is opened: the records that could not be read are asked for again.
    pub(super) fn retry_failed(&mut self) {
        for records in self.machines.values_mut().filter(|r| r.error.is_some()) {
            records.asked = false;
        }
    }

    /// Whether one of `machines` is still being read.
    pub(super) fn loading(&self, machines: &[&str]) -> bool {
        (machines.iter()).any(|m| self.machines.get(*m).is_none_or(|r| !r.read && r.error.is_none()))
    }

    /// The records of `machines`, the latest first.
    pub(super) fn of<'a>(&'a self, machines: &[&str]) -> Vec<&'a RunRow> {
        let mut rows: Vec<&RunRow> = (machines.iter())
            .filter_map(|m| self.machines.get(*m))
            .flat_map(|r| r.runs.iter())
            .collect();
        rows.sort_by(|a, b| b.run.at.total_cmp(&a.run.at));
        rows
    }

    /// Why the records of `machine` could not be read.
    pub(super) fn error(&self, machine: &str) -> Option<&str> {
        self.machines.get(machine)?.error.as_deref()
    }

    /// A Reaction's runs, the oldest first: its posts, as its conversation shows them among its turns (gasho-web's
    /// `postsOf`).
    pub(super) fn posts(&self, machine: &str, id: &str) -> Vec<&AutomationRun> {
        let mut posts: Vec<&AutomationRun> = (self.machines.get(machine).into_iter())
            .flat_map(|r| r.runs.iter())
            .map(|r| &r.run)
            .filter(|r| r.automation_id == id)
            .collect();
        posts.sort_by(|a, b| a.at.total_cmp(&b.at));
        posts
    }
}

/// `runs` with `run` added, or put in place of the one with its id; the latest first (gasho-web's `withRun`).
fn with_run(runs: &mut Vec<RunRow>, machine: &str, run: AutomationRun) {
    runs.retain(|r| r.run.id != run.id);
    let at = runs.iter().position(|r| r.run.at < run.at).unwrap_or(runs.len());
    runs.insert(
        at,
        RunRow {
            machine: machine.to_owned(),
            run,
        },
    );
}

/// What the right of the Reactions screen shows (gasho-web's route `automations`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) enum Pane {
    /// Nothing picked: on a computer's window, the conversation opened last, else the first Reaction of the list
    /// ([`Reactions::picked`]); else the screen with none.
    #[default]
    Latest,
    /// The records of the runs (`#/automations/runs`).
    Runs,
    /// A Reaction's conversation.
    Chat { machine: String, id: String },
}

/// What was asked of a working server, waited for by its request.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Ask {
    Runs { machine: String },
    Switch { key: String },
    Run { key: String },
    Remove { key: String },
    Chat { machine: String, id: String },
}

/// The Reactions screen and the sidebar's stack, kept while the app runs.
#[derive(Debug, Default)]
pub(super) struct Reactions {
    pub(super) pane: Pane,
    /// When each conversation was last opened (ms since the epoch), by [`key`]: saved in the settings file.
    opened: BTreeMap<String, f64>,
    /// The conversation opened last, by [`key`]: saved too.
    last: Option<String>,
    waiting: HashMap<String, Ask>,
    /// Why what was asked of a Reaction did not go, by its key: said under its heading.
    errors: HashMap<String, String>,
    /// The sessions `automation.chat` answered with, by the Reaction's key: its conversation, until the Reaction tells
    /// it.
    chats: HashMap<String, String>,
    /// Why a Reaction's conversation could not be had, by its key: said in its place, with 「もう一度」; not asked again
    /// until then, or until it is opened again.
    chat_failed: HashMap<String, String>,
    /// The Reaction whose 「削除」 is being confirmed, by its key.
    pub(super) confirm_remove: Option<String>,
    /// Scrolls the rows of the screen's list.
    list_scroll: ScrollHandle,
    /// The dropdown of "+N" is open, the row highlighted, and the press under way began on its button.
    pub(super) more_open: bool,
    pub(super) more_highlight: Option<usize>,
    pub(super) more_scroll: ScrollHandle,
    pub(super) more_pressed: bool,
    /// The post to show of the conversation opened from the records, until its page shows or the user goes elsewhere:
    /// the Reaction's key and the run.
    pub(super) show_run: Option<(String, String)>,
}

impl Reactions {
    /// As the settings file left them.
    pub(super) fn new(opened: BTreeMap<String, f64>, last: Option<String>) -> Self {
        Self {
            opened,
            last,
            ..Self::default()
        }
    }

    pub(super) fn opened(&self, key: &str) -> Option<f64> {
        self.opened.get(key).copied()
    }

    /// Whether `key` has posts not read.
    pub(super) fn is_unread(&self, r: &Listed<'_>) -> bool {
        unread(self.opened(&r.key()), r.automation)
    }

    pub(super) fn error(&self, key: &str) -> Option<&str> {
        self.errors.get(key).map(String::as_str)
    }

    /// Why the conversation of `key` could not be had, while it is not asked for again.
    pub(super) fn chat_error(&self, key: &str) -> Option<&str> {
        self.chat_failed.get(key).map(String::as_str)
    }

    /// Whether ▷ waits for its answer.
    pub(super) fn running(&self, key: &str) -> bool {
        (self.waiting.values()).any(|ask| matches!(ask, Ask::Run { key: k } if k == key))
    }

    /// Whether 「削除する」 waits for its answer.
    pub(super) fn removing(&self, key: &str) -> bool {
        (self.waiting.values()).any(|ask| matches!(ask, Ask::Remove { key: k } if k == key))
    }

    /// Whether something asked of `key` waits for its answer: the switch, ▷ or 「削除する」.
    pub(super) fn busy(&self, key: &str) -> bool {
        self.waiting.values().any(|ask| match ask {
            Ask::Switch { key: k } | Ask::Run { key: k } | Ask::Remove { key: k } => k == key,
            _ => false,
        })
    }

    /// Whether its conversation is being had (`automation.chat`).
    pub(super) fn preparing(&self, machine: &str, id: &str) -> bool {
        (self.waiting.values()).any(|ask| matches!(ask, Ask::Chat { machine: m, id: i } if m == machine && i == id))
    }

    /// The Reaction the pane shows the conversation of, among `list`: the one picked; with none picked, in a window not
    /// `narrow`, the one opened last, else the first of the list's groups (gasho-web's `fallback`, `groups[0]?.items[0]`).
    /// A narrow window shows the list alone then, none of it lit (gasho-web's `desktop`).
    pub(super) fn picked<'a>(&self, list: &[Listed<'a>], narrow: bool) -> Option<Listed<'a>> {
        match &self.pane {
            Pane::Runs => None,
            Pane::Chat { machine, id } => list
                .iter()
                .find(|r| r.machine.id == *machine && r.automation.id == *id)
                .copied(),
            Pane::Latest if narrow => None,
            Pane::Latest => (self.last.as_ref())
                .and_then(|last| list.iter().find(|r| r.key() == *last).copied())
                .or_else(|| groups(list).first().and_then(|(_, items)| items.first().copied())),
        }
    }

    /// Whether `detail` is the conversation of `r`: its session, or the one `automation.chat` answered with.
    pub(super) fn shows(&self, r: &Listed<'_>, detail: &Detail) -> bool {
        let session = &detail.transcript().session_id;
        detail.transcript().machine == r.machine.id
            && (self.chats.get(&r.key()) == Some(session) || r.chat_session().is_some_and(|s| s.session_id == *session))
    }

    /// Whether the conversation open is the one the screen shows, in a window `narrow` or not: not beside the records,
    /// behind the list, or before its Reaction is listed.
    pub(super) fn conversation_visible(&self, live: &Live, narrow: bool) -> bool {
        shown(live)
            && self
                .picked(&listed(live), narrow)
                .zip(live.detail.as_ref())
                .is_some_and(|(r, detail)| self.shows(&r, detail))
    }

    /// The Reactions seen for the first time are taken as read now: what they posted before is not new. Whether that
    /// changed what is kept.
    fn see(&mut self, keys: impl IntoIterator<Item = String>, now: f64) -> bool {
        let mut changed = false;
        for key in keys {
            self.opened.entry(key).or_insert_with(|| {
                changed = true;
                now
            });
        }
        changed
    }

    /// The conversation `key` is open: what was posted in it up to `now` is read; it is the one opened last.
    fn opened_now(&mut self, key: &str, now: f64) {
        self.opened.insert(key.to_owned(), now);
        self.last = Some(key.to_owned());
    }

    /// What `request_id` asked, once answered.
    fn answered(&mut self, request_id: &str) -> Option<Ask> {
        self.waiting.remove(request_id)
    }

    fn connection_lost(&mut self) {
        for (_, ask) in self.waiting.drain() {
            match ask {
                Ask::Switch { key } | Ask::Run { key } | Ask::Remove { key } => {
                    self.errors.insert(key, result_lost().into());
                }
                Ask::Chat { machine, id } => {
                    self.chat_failed.insert(self::key(&machine, &id), result_lost().into());
                }
                Ask::Runs { .. } => {}
            }
        }
    }
}

/// Whether a Reaction's conversation or one of its runs is at work: the green dot of its row.
pub(super) fn at_work(live: &Live, r: &Listed<'_>) -> bool {
    let busy = |s: &SessionInfo| s.status == SessionStatus::Busy;
    r.chat_session().is_some_and(busy)
        || (live.reaction_records.posts(&r.machine.id, &r.automation.id).iter()).any(|run| {
            run.working()
                && (run.session_id.as_deref()).is_some_and(|id| r.machine.sessions.iter().any(|s| s.session_id == id))
        })
}

impl Root {
    /// Whether the Reactions screen is open.
    pub(super) fn reactions_open(&self) -> bool {
        matches!(&self.screen, Screen::Connected(live) if live.route == Route::Automations && shown(live))
    }

    /// Opens a Reaction's conversation on the Reactions screen.
    pub(super) fn open_reaction(&mut self, machine: &str, id: &str, cx: &mut Context<Self>) {
        let key = key(machine, id);
        self.reactions.errors.remove(&key);
        self.reactions.chat_failed.remove(&key);
        self.reactions.confirm_remove = None;
        self.reactions.more_open = false;
        self.reactions.pane = Pane::Chat {
            machine: machine.to_owned(),
            id: id.to_owned(),
        };
        self.show_reactions(cx);
    }

    /// Opens a Reaction's conversation at the post of `run` (a row of the records).
    pub(super) fn open_reaction_post(&mut self, machine: &str, id: &str, run: &str, cx: &mut Context<Self>) {
        if self.reactions_open()
            && let Some(detail) = self.detail_mut()
        {
            // The conversation open already: it is moved to the post at once.
            detail.paging.list_open = false;
        }
        self.open_reaction(machine, id, cx);
        self.reactions.show_run = Some((key(machine, id), run.to_owned()));
        self.show_asked_post(cx);
    }

    /// 「Reactions」: the conversation opened last, else the first of the list; on a narrow window, the list.
    pub(super) fn open_reactions(&mut self, cx: &mut Context<Self>) {
        self.reactions.confirm_remove = None;
        self.reactions.pane = Pane::Latest;
        self.show_reactions(cx);
    }

    /// The ▸／▾ beside 「Reactions」: folds their stack, or unfolds it, as the app opens it next time too.
    pub(super) fn toggle_fold_reactions(&mut self, cx: &mut Context<Self>) {
        let mut sidebar = self.sidebar_view.as_mut(cx);
        sidebar.reactions_folded = !sidebar.reactions_folded;
        drop(sidebar);
        self.keep_sidebar(cx);
    }

    /// The records of the runs.
    pub(super) fn open_reaction_runs(&mut self, cx: &mut Context<Self>) {
        self.reactions.confirm_remove = None;
        self.reactions.pane = Pane::Runs;
        self.show_reactions(cx);
    }

    fn show_reactions(&mut self, cx: &mut Context<Self>) {
        self.reactions.show_run = None;
        self.close_drawer(cx);
        if matches!(&self.screen, Screen::Connected(live) if live.route == Route::Automations) {
            self.sync_reactions(cx);
            cx.notify();
        } else {
            // [`Root::show_route`] syncs them as the screen opens.
            self.go(Route::Automations, cx);
        }
    }

    /// Keeps what the Reactions need in step with the working servers: the Reactions seen for the first time are taken
    /// as read, the records are read where they are not yet, and the conversation the pane shows is open (had with
    /// `automation.chat` where it has no session).
    pub(super) fn sync_reactions(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        live.reaction_records.away(&live.machines.list);
        let live = &*live;
        if !shown(live) {
            return;
        }
        let now = now_ms();
        let list = listed(live);
        let mut save = self.reactions.see(list.iter().map(Listed::key), now);
        let online = matches!(live.link, Link::Online);
        let on_screen = live.route == Route::Automations;
        // What the screen needs: the records of every working server that keeps Reactions, and the conversation picked.
        let to_read: Vec<String> = if on_screen && online {
            (live.machines.list.iter())
                .filter(|m| m.can_reactions && m.connected && live.reaction_records.to_read(&m.id))
                .map(|m| m.id.clone())
                .collect()
        } else {
            Vec::new()
        };
        let picked = on_screen
            .then(|| self.reactions.picked(&list, self.sidebar.narrow))
            .flatten();
        // One just made, before its working server lists it: its conversation opens all the same.
        let made = match (&self.reactions.pane, picked) {
            (Pane::Chat { machine, id }, None) if on_screen => {
                let key = key(machine, id);
                (self.reactions.chats.get(&key).cloned()).map(|session| {
                    let m = live.machines.list.iter().find(|m| m.id == *machine);
                    let listed = m.is_some_and(|m| m.sessions.iter().any(|s| s.session_id == session));
                    let connected = m.is_some_and(|m| m.connected);
                    (machine.clone(), id.clone(), key, Some(session), listed, None, connected)
                })
            }
            _ => None,
        };
        let picked = picked.map(|r| {
            let key = r.key();
            let session = (self.reactions.chats.get(&key).cloned())
                .filter(|id| r.machine.sessions.iter().any(|s| s.session_id == *id) || r.chat_session().is_none())
                .or_else(|| r.chat_session().map(|s| s.session_id.clone()));
            let listed_session = session
                .as_ref()
                .is_some_and(|id| r.machine.sessions.iter().any(|s| s.session_id == *id));
            (
                r.machine.id.clone(),
                r.automation.id.clone(),
                key,
                session,
                listed_session,
                r.automation.last_run_at,
                r.machine.connected,
            )
        });
        let picked = picked.or(made);
        drop(list);
        for machine in to_read {
            self.read_reaction_records(machine, cx);
        }
        let Some((machine, id, key, session, listed_session, last_run, connected)) = picked else {
            if on_screen {
                self.leave_reaction_chat(cx);
            }
            if save {
                self.save_reactions();
            }
            return;
        };
        // Open: what it posted is read, also what it posts while it is open.
        let read = self.reactions.opened(&key);
        if read.is_none_or(|read| last_run.is_some_and(|at| at > read)) || self.reactions.last.as_ref() != Some(&key) {
            // Its last run's time, where the working server's clock is ahead of this one's: the dot goes all the same
            // (gasho-web's `Math.max(Date.now(), lastRunAt)`).
            self.reactions.opened_now(&key, now.max(last_run.unwrap_or(0.)));
            save = true;
        }
        if save {
            self.save_reactions();
        }
        let open = self
            .detail_ref()
            .is_some_and(|d| d.transcript().machine == machine && session.as_ref() == Some(&d.transcript().session_id));
        match session {
            Some(_) if open => self.show_asked_post(cx),
            // Its session is there, or was just had: it opens, and shows once it is listed.
            Some(session) if listed_session || self.reactions.chats.get(&key) == Some(&session) => {
                self.show_session(&machine, &session, Route::Automations, cx);
            }
            _ => {
                self.leave_reaction_chat(cx);
                let asked = self.reactions.preparing(&machine, &id);
                if !asked && connected && online && !self.reactions.chat_failed.contains_key(&key) {
                    self.ask_reaction_chat(machine, id, cx);
                }
            }
        }
    }

    /// The pane shows no conversation: the one open goes.
    fn leave_reaction_chat(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        if live.detail.is_none() {
            return;
        }
        self.keep_draft(cx);
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        let hid = live.hide_detail();
        live.sync_watch();
        if hid {
            Self::forget_hidden_later(cx);
        }
    }

    /// Shows the page of the post asked for from the records, once its conversation is open with its turns read
    /// (gasho-web's `focusPost`): until then its pages are the posts alone, and a post's place among them is not the one
    /// it has among the turns.
    pub(super) fn show_asked_post(&mut self, cx: &mut Context<Self>) {
        let (Some((key, run)), Screen::Connected(live)) = (&self.reactions.show_run, &self.screen) else {
            return;
        };
        let open = live
            .open_reaction()
            .is_some_and(|(m, a)| self::key(&m.id, &a.id) == *key);
        let read = (live.detail.as_ref()).is_some_and(|d| d.transcript().turns.is_some());
        if !open || !read {
            return;
        }
        let at = live.pages().and_then(|pages| pages.post_place(run));
        if let Some(at) = at {
            self.go_page(at, cx);
        }
    }

    fn save_reactions(&self) {
        let opened = self.reactions.opened.clone();
        let last = self.reactions.last.clone();
        // A settings file that cannot be written keeps them for this run only, as a private window's localStorage.
        self.save_config(|saved| {
            saved.reactions_opened = opened;
            saved.reactions_last = last;
        })
        .ok();
    }

    /// Sends what `build` makes of a new request, waits for its answer as `ask`: the request, or why it was not sent.
    fn ask_reactions(
        &mut self,
        ask: Ask,
        build: impl FnOnce(String) -> ClientToHub,
        cx: &mut Context<Self>,
    ) -> Result<(), String> {
        let request_id = self.request_id();
        let Screen::Connected(live) = &self.screen else {
            return Err(not_connected().into());
        };
        live.send(&build(request_id.clone())).map_err(|e| e.to_string())?;
        self.reactions.waiting.insert(request_id.clone(), ask);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(WAIT).await;
            this.update(cx, |this, cx| {
                let no_reply = CommandResult {
                    error: Some(i18n::text("common-no-reply").into()),
                    ..Default::default()
                };
                if this.reactions.waiting.contains_key(&request_id) {
                    this.reactions_result(&request_id, &no_reply, cx);
                }
            })
            .ok();
        })
        .detach();
        Ok(())
    }

    fn read_reaction_records(&mut self, machine: String, cx: &mut Context<Self>) {
        let ask = Ask::Runs {
            machine: machine.clone(),
        };
        let sent = self.ask_reactions(
            ask,
            |request_id| ClientToHub::AutomationRuns {
                request_id,
                machine: machine.clone(),
                id: None,
                limit: RUNS,
            },
            cx,
        );
        let Screen::Connected(live) = &mut self.screen else {
            return;
        };
        live.reaction_records.asking(&machine);
        if let Err(error) = sent {
            live.reaction_records.read(
                &machine,
                &CommandResult {
                    error: Some(error),
                    ..Default::default()
                },
            );
        }
    }

    fn ask_reaction_chat(&mut self, machine: String, id: String, cx: &mut Context<Self>) {
        let ask = Ask::Chat {
            machine: machine.clone(),
            id: id.clone(),
        };
        let key = key(&machine, &id);
        let sent = self.ask_reactions(
            ask,
            |request_id| ClientToHub::AutomationChat {
                request_id,
                machine: machine.clone(),
                id: id.clone(),
            },
            cx,
        );
        if let Err(error) = sent {
            self.reactions.chat_failed.insert(key, error);
        }
        cx.notify();
    }

    /// 「もう一度」 where its conversation could not be had: asks for it again.
    pub(super) fn retry_reaction_chat(&mut self, machine: &str, id: &str, cx: &mut Context<Self>) {
        self.reactions.chat_failed.remove(&key(machine, id));
        self.ask_reaction_chat(machine.to_owned(), id.to_owned(), cx);
    }

    /// Pauses or resumes a Reaction (`automation.set`).
    pub(super) fn switch_reaction(&mut self, machine: &str, id: &str, enabled: bool, cx: &mut Context<Self>) {
        let key = key(machine, id);
        if self.reactions.busy(&key) {
            return;
        }
        self.reactions.errors.remove(&key);
        let sent = self.ask_reactions(
            Ask::Switch { key: key.clone() },
            |request_id| ClientToHub::AutomationSet {
                request_id,
                machine: machine.to_owned(),
                id: id.to_owned(),
                enabled,
            },
            cx,
        );
        if let Err(error) = sent {
            self.reactions.errors.insert(key, error);
        }
        cx.notify();
    }

    /// ▷ 「今すぐ動かす」 (`automation.run`): what it does is posted in its conversation.
    pub(super) fn run_reaction(&mut self, machine: &str, id: &str, cx: &mut Context<Self>) {
        let key = key(machine, id);
        if self.reactions.busy(&key) {
            return;
        }
        self.reactions.errors.remove(&key);
        let sent = self.ask_reactions(
            Ask::Run { key: key.clone() },
            |request_id| ClientToHub::AutomationRun {
                request_id,
                machine: machine.to_owned(),
                id: id.to_owned(),
            },
            cx,
        );
        if let Err(error) = sent {
            self.reactions.errors.insert(key, error);
        }
        cx.notify();
    }

    /// 「削除する」 (`automation.remove`): its conversation goes with it.
    pub(super) fn remove_reaction(&mut self, machine: &str, id: &str, cx: &mut Context<Self>) {
        let key = key(machine, id);
        if self.reactions.busy(&key) {
            return;
        }
        self.reactions.errors.remove(&key);
        let sent = self.ask_reactions(
            Ask::Remove { key: key.clone() },
            |request_id| ClientToHub::AutomationRemove {
                request_id,
                machine: machine.to_owned(),
                id: id.to_owned(),
            },
            cx,
        );
        if let Err(error) = sent {
            self.reactions.confirm_remove = None;
            self.reactions.errors.insert(key, error);
        }
        cx.notify();
    }

    /// A Reaction made by the dialog: its conversation opens, its session `session` (none from a gasho-daemon that
    /// does not tell it) until the Reaction tells its own.
    pub(super) fn reaction_made(&mut self, machine: &str, id: &str, session: Option<&str>, cx: &mut Context<Self>) {
        if let Some(session) = session {
            self.reactions.chats.insert(key(machine, id), session.to_owned());
        }
        self.open_reaction(machine, id, cx);
    }

    /// An answer to what the Reactions asked: whether it was one of theirs.
    pub(super) fn reactions_result(
        &mut self,
        request_id: &str,
        result: &CommandResult,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(ask) = self.reactions.answered(request_id) else {
            return false;
        };
        // gasho-web's words for each, by the ids of their texts, where gasho-daemon tells no reason.
        let failed = |id: &str| (result.error.clone()).unwrap_or_else(|| i18n::text(id).into());
        match ask {
            Ask::Runs { machine: m } => {
                if let Screen::Connected(live) = &mut self.screen {
                    live.reaction_records.read(&m, result);
                }
            }
            Ask::Switch { key } => {
                if !result.ok {
                    self.reactions.errors.insert(key, failed("common-not-changed"));
                }
            }
            Ask::Run { key } => {
                if !result.ok {
                    self.reactions.errors.insert(key, failed("reactions-not-run"));
                }
            }
            Ask::Remove { key } => {
                self.reactions.confirm_remove = None;
                if result.ok {
                    self.reactions.chats.remove(&key);
                    if matches!(&self.reactions.pane, Pane::Chat { machine, id } if self::key(machine, id) == key) {
                        self.reactions.pane = Pane::Latest;
                    }
                    if self.reactions.last.as_ref() == Some(&key) {
                        self.reactions.last = None;
                        self.save_reactions();
                    }
                    self.leave_reaction_chat(cx);
                    self.sync_reactions(cx);
                } else {
                    self.reactions.errors.insert(key, failed("common-not-deleted"));
                }
            }
            Ask::Chat { machine, id } => {
                let key = key(&machine, &id);
                match result.session_id.as_deref().filter(|_| result.ok) {
                    Some(session) => {
                        self.reactions.chats.insert(key, session.to_owned());
                        self.sync_reactions(cx);
                    }
                    None => {
                        let why = (result.error.clone()).unwrap_or_else(|| i18n::text("reactions-chat-failed").into());
                        self.reactions.chat_failed.insert(key, why);
                    }
                }
            }
        }
        cx.notify();
        true
    }

    /// The connection was lost: what was asked has no answer.
    pub(super) fn reactions_connection_lost(&mut self) {
        self.reactions.connection_lost();
        if let Screen::Connected(live) = &mut self.screen {
            live.reaction_records.connection_lost();
        }
    }

    /// The "+N" of the stack, pressed.
    pub(super) fn toggle_reactions_more(&mut self, cx: &mut Context<Self>) {
        self.reactions.more_open = !self.reactions.more_open;
        self.reactions.more_highlight = None;
        self.reactions.more_scroll = ScrollHandle::default();
        cx.notify();
    }

    /// The keys of the dropdown of "+N" (Radix's `DropdownMenu`): ↑↓, Home and End move the highlight, Enter and Space
    /// open the Reaction highlighted. Whether it took the key.
    pub(super) fn reactions_more_key(&mut self, key: &str, cx: &mut Context<Self>) -> bool {
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        let rest: Vec<Listed<'_>> = by_last_run(listed(live)).into_iter().skip(STACK_MAX).collect();
        let lit = self.reactions.more_highlight;
        match key {
            "up" | "down" | "home" | "end" => {
                let next = menu_step(&vec![true; rest.len()], lit, key);
                self.reactions.more_highlight = next;
                if let Some(row) = next {
                    self.reactions.more_scroll.scroll_to_item(row);
                }
                cx.notify();
                true
            }
            "enter" | "space" => {
                let picked = lit.and_then(|row| rest.get(row));
                if let Some((machine, id)) = picked.map(|r| (r.machine.id.clone(), r.automation.id.clone())) {
                    self.open_reaction(&machine, &id, cx);
                }
                true
            }
            _ => false,
        }
    }

    pub(super) fn close_reactions_more(&mut self, cx: &mut Context<Self>) {
        if self.reactions.more_open {
            self.reactions.more_open = false;
            cx.notify();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gasho_gpui::automation::AutomationEvent;

    fn automation(id: &str, name: &str) -> Automation {
        serde_json::from_value(serde_json::json!({"id": id, "name": name, "enabled": true})).unwrap()
    }

    fn run(id: &str, automation: &str, at: f64) -> AutomationRun {
        AutomationRun {
            id: id.into(),
            automation_id: automation.into(),
            name: "n".into(),
            at,
            event: AutomationEvent {
                kind: "manual".into(),
                at,
                ..Default::default()
            },
            session_id: None,
            skipped: None,
            error: None,
            summary: None,
            finished_at: None,
        }
    }

    #[test]
    fn the_posts_go_before_the_turn_written_after_them_and_the_rest_at_the_end() {
        // Turns at 10 and 30 (the second's time unknown, the third at 50); posts at 5, 20, 40 and 60.
        let items = interleave(&[Some(10.), None, Some(50.)], &[40., 5., 60., 20.]);
        assert_eq!(
            items,
            vec![
                Item::Post(1),
                Item::Turn(0),
                Item::Turn(1),
                Item::Post(3),
                Item::Post(0),
                Item::Turn(2),
                Item::Post(2),
            ]
        );
        assert_eq!(interleave(&[], &[2., 1.]), vec![Item::Post(1), Item::Post(0)]);
    }

    #[test]
    fn a_reaction_is_unread_only_once_it_ran_after_it_was_opened() {
        let mut a = automation("a", "ci-fix");
        assert!(!unread(None, &a), "never seen: taken as read");
        assert!(!unread(Some(100.), &a), "never ran");
        a.last_run_at = Some(150.);
        assert!(unread(Some(100.), &a));
        assert!(!unread(Some(150.), &a));
        assert!(!unread(None, &a));

        let mut reactions = Reactions::new(BTreeMap::new(), None);
        assert!(reactions.see(["m/a".to_owned()], 10.));
        assert!(!reactions.see(["m/a".to_owned()], 20.), "seen once is kept");
        assert_eq!(reactions.opened("m/a"), Some(10.));
        reactions.opened_now("m/a", 30.);
        assert_eq!(
            (reactions.opened("m/a"), reactions.last.as_deref()),
            (Some(30.), Some("m/a"))
        );
    }

    #[test]
    fn the_tooltip_says_when_it_last_ran_and_why_it_cannot_run_now() {
        let mut a = automation("a", "ci-fix");
        assert_eq!(stack_tip(&a, 9 * 3600), "ci-fix");
        a.last_run_at = Some(1_796_447_040_000.);
        assert_eq!(stack_tip(&a, 9 * 3600), "ci-fix · 12/05 14:04");

        a.draft = true;
        assert_eq!(cannot_run(&a).as_deref(), Some("いつ何をするかが決まると動かせます"));
        a.draft = false;
        a.trigger = Some(
            serde_json::from_value::<AutomationTrigger>(serde_json::json!({"type": "schedule", "at": "09:00"}))
                .unwrap(),
        );
        a.folder = Some(AutomationFolder::Path { path: "/w".into() });
        a.prompt = Some("/sum".into());
        a.chrome = true;
        assert_eq!(cannot_run(&a), None);
        a.folder = Some(AutomationFolder::Worktree);
        assert!(cannot_run(&a).is_some_and(|why| why.contains("worktree")));
        // It starts in the folder of the session that stopped, and ▷ has none.
        a.trigger = Some(AutomationTrigger::Session {
            folder: "/w".into(),
            state: None,
            body: None,
        });
        assert!(cannot_run(&a).is_some_and(|why| why.contains("止まったセッション")));
    }

    #[test]
    fn a_name_is_written_short_and_one_of_a_kind_on_its_working_server() {
        let them = [automation("a", "ci-fix"), automation("b", "朝のまとめ")];
        assert_eq!(
            name_problem("  ", &them, None).as_deref(),
            Some("名前を書いてください。")
        );
        assert!(name_problem(&"あ".repeat(81), &them, None).is_some());
        assert!(name_problem(&"あ".repeat(80), &them, None).is_none());
        assert!(name_problem(" ci-fix ", &them, None).is_some_and(|why| why.contains("同じ名前")));
        assert!(name_problem("ci-fix", &them, Some("a")).is_none(), "its own name");
    }

    #[test]
    fn a_record_told_goes_in_place_and_reading_keeps_what_was_told_meanwhile() {
        let mut records = Records::default();
        records.told("m", run("r2", "a", 20.));
        records.asking("m");
        assert!(!records.to_read("m"));
        let mut done = run("r2", "a", 20.);
        done.summary = Some("直しました".into());
        records.told("m", done);
        records.read(
            "m",
            &CommandResult {
                ok: true,
                automation_runs: Some(vec![run("r1", "a", 10.), run("r2", "a", 20.), run("r3", "b", 30.)]),
                ..Default::default()
            },
        );
        let ids: Vec<&str> = records.of(&["m"]).iter().map(|r| r.run.id.as_str()).collect();
        assert_eq!(ids, ["r3", "r2", "r1"]);
        let posts = records.posts("m", "a");
        assert_eq!(posts.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["r1", "r2"]);
        assert_eq!(
            posts[1].summary.as_deref(),
            Some("直しました"),
            "the one told is newer than the one read"
        );
        assert!(!records.loading(&["m"]));
        records.connection_lost();
        assert!(records.to_read("m"));
    }

    // 6-31 of 4rtofl/Gasho.Epic#1239: a failure is said until the records are asked for again, as the screen is opened.
    #[test]
    fn records_not_read_say_why_and_wait_for_the_screen_to_be_opened_again() {
        let mut records = Records::default();
        assert!(records.loading(&["m"]), "not asked for yet");
        records.asking("m");
        assert!(records.loading(&["m"]));
        let failed = CommandResult {
            error: Some("読めません".into()),
            ..Default::default()
        };
        records.read("m", &failed);
        assert_eq!(records.error("m"), Some("読めません"));
        assert!(!records.loading(&["m"]) && !records.to_read("m"));

        records.retry_failed();
        assert!(records.to_read("m"));
        records.asking("m");
        assert_eq!(records.error("m"), None);
        assert!(records.loading(&["m"]) && !records.to_read("m"));
    }

    #[test]
    fn the_reactions_are_grouped_as_drafts_enabled_and_paused() {
        let machine = MachineInfo::default();
        let mut draft = automation("d", "d");
        draft.draft = true;
        draft.enabled = false;
        let mut paused = automation("p", "p");
        paused.enabled = false;
        let enabled = automation("e", "e");
        let list: Vec<Listed<'_>> = [&enabled, &draft, &paused]
            .into_iter()
            .map(|automation| Listed {
                machine: &machine,
                automation,
            })
            .collect();
        let groups: Vec<(Cow<str>, Vec<&str>)> = groups(&list)
            .into_iter()
            .map(|(g, items)| (g.title(), items.iter().map(|r| r.automation.id.as_str()).collect()))
            .collect();
        assert_eq!(
            groups,
            [
                (Cow::from("作りかけ"), vec!["d"]),
                (Cow::from("有効"), vec!["e"]),
                (Cow::from("停止中"), vec!["p"]),
            ]
        );
        assert!(dim(&paused) && !dim(&draft) && !dim(&enabled));
    }
}
