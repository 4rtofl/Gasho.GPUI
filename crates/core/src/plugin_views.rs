// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Which part draws a view of a plugin of plugin API 2 (4rtofl/Gasho.Epic#1177): the contribution's `parts`, in their
//! order, skipping one that cannot draw here and now. The app part (app.wasm, run by this app: crates/core/src/app_part.rs) while
//! the trial feature wasm-plugins is built in (Gasho Canary), when this app can run it (never on the web, which has no
//! wasmtime, nor on Android); the daemon part on a working server that runs its component (of a session's or a worktree's view, on its
//! own alone); the hub part while gasho-hub runs it (4rtofl/Gasho.Epic#1176). A view whose part fails to start goes
//! to the next ([`ViewParts::next_source`]).
//!
//! And what the screens' host of the views (src/ui/plugin_view.rs) keeps to itself of one, with no window: what it is
//! opened with ([`ViewOpen`], WIT's `view-context`), what it is told apart from the others by ([`ViewKey`]), its renders
//! ([`Renders`]) and its events ([`Events`]) on their way, and what a handler asks of the screen ([`ScreenAction`]).

use std::collections::{BTreeMap, HashSet, VecDeque};

use serde_json::{Map, Value, json};

use crate::i18n;
use crate::palette::fold;
use crate::plugin::{
    Contribution, DaemonStateText as _, OnMachines, PartKind, PluginDaemonState, PluginInfo, SettingKind, When,
};
use crate::plugin_host::{Ran, relays};
use crate::plugin_tree;
use crate::state::{MachineInfo, SessionInfo};

/// The places a plugin's views can show in, as gasho-plugin.json `wasm.contributes` names them, with the place's slot
/// (`view-context.slot`) and the part it belongs to (what draws it when its `parts` are left out).
pub const PLACES: &[(&str, &str, PartKind)] = &[
    ("answerSelection", "answer-selection", PartKind::Daemon),
    ("sessionPanel", "session-panel", PartKind::Daemon),
    ("worktreeView", "worktree-view", PartKind::Daemon),
    ("page", "page", PartKind::Hub),
    ("pagePanel", "page-panel", PartKind::Hub),
    ("settings", "settings", PartKind::Hub),
    ("homeTile", "home-tile", PartKind::Hub),
    ("replyCardEnd", "reply-card-end", PartKind::Daemon),
    ("conversationEnd", "conversation-end", PartKind::Daemon),
    ("sessionHeader", SESSION_HEADER, PartKind::Daemon),
    ("worktreeTabs", WORKTREE_TABS, PartKind::Daemon),
];

/// The places where a daemon part adds to a list of Gasho's own (WIT's `ui.contributions`), as a tree that is no view's:
/// the header over a session, and the tabs of a worktree. Plugin API 2.2's.
pub const SESSION_HEADER: &str = "session-header";
pub const WORKTREE_TABS: &str = "worktree-tabs";

/// Whether `slot` is one of those places.
pub fn adds_to_list(slot: &str) -> bool {
    slot == SESSION_HEADER || slot == WORKTREE_TABS
}

/// The `order` of a button over a session whose plugin gives none.
const DEFAULT_ORDER: f64 = 500.;

/// What can draw a view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    App,
    /// Its daemon part on the working server `machine`.
    Daemon(String),
    Hub,
}

impl Source {
    pub fn part(&self) -> PartKind {
        match self {
            Source::App => PartKind::App,
            Source::Daemon(_) => PartKind::Daemon,
            Source::Hub => PartKind::Hub,
        }
    }

    /// The working server of a daemon part.
    pub fn machine(&self) -> Option<&str> {
        match self {
            Source::Daemon(m) => Some(m),
            _ => None,
        }
    }
}

/// Why none of a view's parts can draw it, where no more is known.
pub fn no_part_runs() -> String {
    i18n::text("plugins-view-no-part").into()
}

/// The same, while one of them starts.
pub fn starting() -> String {
    i18n::text("plugins-view-starting").into()
}

/// Whether this app runs `info`'s app part.
#[cfg(not(any(target_family = "wasm", target_os = "android")))]
fn runs_app_part(info: &PluginInfo) -> bool {
    crate::app_part::why_not_run(info).is_none()
}

/// There is no wasmtime on the web, and none is built in on Android yet: no app part runs, and the view goes to the next
/// of its parts.
#[cfg(any(target_family = "wasm", target_os = "android"))]
fn runs_app_part(_: &PluginInfo) -> bool {
    false
}

/// The parts that can draw a contribution, in its order, as they stand: `machine` is the working server the view is
/// for (the session's, the worktree's), whose daemon part alone draws it; with none, the first that runs it does.
pub fn sources(
    info: &PluginInfo,
    contribution: &Contribution,
    place_part: PartKind,
    wasm_on: bool,
    machines: &[MachineInfo],
    machine: Option<&str>,
) -> Vec<Source> {
    let parts = contribution.parts.clone().unwrap_or_else(|| vec![place_part]);
    let mut out = Vec::new();
    for part in parts {
        let source = match part {
            PartKind::App if wasm_on && runs_app_part(info) => Some(Source::App),
            PartKind::Daemon => daemon_machine(info, machines, machine).map(Source::Daemon),
            PartKind::Hub if info.hub.as_ref().is_some_and(|h| h.state == PluginDaemonState::Running) => {
                Some(Source::Hub)
            }
            _ => None,
        };
        if let Some(s) = source
            && !out.contains(&s)
        {
            out.push(s);
        }
    }
    out
}

/// The working server whose daemon part (its component) draws: `machine`, while it runs there; with none, the first
/// connected one that runs it.
fn daemon_machine(info: &PluginInfo, machines: &[MachineInfo], machine: Option<&str>) -> Option<String> {
    daemon_machines(info, machines)
        .find(|id| machine.is_none_or(|of| of == *id))
        .map(str::to_owned)
}

/// The working servers connected that run `info`'s daemon part (its component), in their order.
fn daemon_machines<'a>(info: &'a PluginInfo, machines: &'a [MachineInfo]) -> impl Iterator<Item = &'a str> {
    (machines.iter().filter(|m| m.connected))
        .map(|m| m.id.as_str())
        .filter(move |id| (info.daemon.get(*id)).is_some_and(|d| d.wasm && d.state == PluginDaemonState::Running))
}

/// How many views a contribution that belongs to no working server (a page, a page's panel, a plugin's settings) is
/// drawn as.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DrawnOn {
    /// One, of no working server: by the hub part, by the app part, or by none, which it says itself.
    Once,
    /// By the daemon part on the working servers `machines`, which run it, or are away: on `each`, or on the one of them
    /// picked.
    Machines { machines: Vec<String>, each: bool },
}

/// Where `contribution` is drawn as the parts stand: by the first of them that can ([`sources`]), or could and is away for
/// a while, as `ran` has it.
pub fn drawn_on(
    info: &PluginInfo,
    contribution: &Contribution,
    place_part: PartKind,
    machines: &[MachineInfo],
    ran: &Ran,
) -> DrawnOn {
    let running: Vec<&str> = daemon_machines(info, machines).collect();
    let on: Vec<String> = (machines.iter())
        .filter(|machine| running.contains(&machine.id.as_str()) || ran.away(info, machine))
        .map(|machine| machine.id.clone())
        .collect();
    let parts = (contribution.parts.as_deref()).unwrap_or(std::slice::from_ref(&place_part));
    let by = parts.iter().find(|part| match part {
        PartKind::App => runs_app_part(info),
        PartKind::Daemon => !on.is_empty(),
        PartKind::Hub => (info.hub.as_ref()).is_some_and(|hub| hub.state == PluginDaemonState::Running),
        _ => false,
    });
    if by == Some(&PartKind::Daemon) {
        DrawnOn::Machines {
            machines: on,
            each: contribution.machines == Some(OnMachines::Each),
        }
    } else {
        DrawnOn::Once
    }
}

/// Why none of the parts of a view for `machine` can draw it, as [`sources`] found none: one that starts, or what is
/// wrong with its daemon part there, for a view a daemon part draws, or with any of them.
pub fn no_part(
    info: &PluginInfo,
    contribution: &Contribution,
    place_part: PartKind,
    machines: &[MachineInfo],
    machine: Option<&str>,
) -> String {
    let by_daemon = match &contribution.parts {
        Some(parts) => parts.contains(&PartKind::Daemon),
        None => place_part == PartKind::Daemon,
    };
    let by_hub = match &contribution.parts {
        Some(parts) => parts.contains(&PartKind::Hub),
        None => place_part == PartKind::Hub,
    };
    // In the order of the working servers, for the same one of several failed to be told of each time.
    let there: Vec<_> = (machines.iter())
        .filter(|m| by_daemon && machine.is_none_or(|of| of == m.id))
        .filter_map(|m| info.daemon.get(&m.id))
        .map(|daemon| (daemon.state, daemon.error.as_deref()))
        .chain((info.hub.iter().filter(|_| by_hub)).map(|hub| (hub.state, hub.error.as_deref())))
        .collect();
    if there.iter().any(|(state, _)| *state == PluginDaemonState::Stopped) {
        return starting();
    }
    let Some(machine) = machine.filter(|_| by_daemon) else {
        return why_still(&there);
    };
    let Some(server) = machines.iter().find(|m| m.id == machine) else {
        return i18n::text("plugins-view-server-missing").into();
    };
    if !server.connected {
        return not_connected(server);
    }
    let why = match info.daemon.get(machine) {
        Some(daemon) if daemon.state == PluginDaemonState::Old => return old_daemon(),
        // Its daemon.js, of plugin API 1.
        Some(daemon) if daemon.state == PluginDaemonState::Running => i18n::text("plugins-view-why-old").into(),
        Some(daemon) => (daemon.error.clone()).unwrap_or_else(|| daemon.state.label().into()),
        None => i18n::text("plugins-view-why-not-there").into(),
    };
    i18n::text_with(
        "plugins-view-unusable",
        [
            ("server", server.name.as_str().into()),
            ("plugin", info.name().into()),
            ("why", why.into()),
        ],
    )
}

/// Why the daemon part of a view of `server` cannot draw it while that is away.
pub fn not_connected(server: &MachineInfo) -> String {
    i18n::text_with("plugins-view-server-offline", [("server", server.name.as_str().into())])
}

/// What a view's place says where the gasho-daemon is too old for its plugin.
pub fn old_daemon() -> String {
    i18n::text("plugins-view-old-daemon").into()
}

/// Why none of the parts that stand so draws a view of no working server's (gasho-web's `whyStill`).
fn why_still(parts: &[(PluginDaemonState, Option<&str>)]) -> String {
    let any = |of: PluginDaemonState| parts.iter().any(|(state, _)| *state == of);
    if any(PluginDaemonState::Failed) {
        (parts.iter())
            .filter(|(state, _)| *state == PluginDaemonState::Failed)
            .find_map(|(_, error)| *error)
            .map_or_else(|| i18n::text("plugins-view-part-failed").into(), str::to_owned)
    } else if any(PluginDaemonState::Old) {
        old_daemon()
    } else if any(PluginDaemonState::Offline) {
        i18n::text("common-working-server-offline").into()
    } else {
        no_part_runs()
    }
}

/// The values of `info`'s settings of scope "app" (each app keeps its own; this one keeps none yet): their defaults.
pub fn app_settings(info: &PluginInfo) -> Map<String, Value> {
    let mut out = Map::new();
    for (key, setting) in &info.manifest.settings {
        if setting.scope != "app" {
            continue;
        }
        let value = match &setting.kind {
            SettingKind::Boolean { default } => default.map(Value::Bool),
            SettingKind::Number { default, .. } => default.and_then(serde_json::Number::from_f64).map(Value::Number),
            SettingKind::String { default, .. } | SettingKind::Select { default, .. } => {
                default.clone().map(Value::String)
            }
            SettingKind::Unknown => None,
        };
        if let Some(v) = value {
            out.insert(key.clone(), v);
        }
    }
    out
}

/// A contribution of a place, of a plugin: what lists it (an item of the selection's menu).
#[derive(Debug, Clone, PartialEq)]
pub struct Contributed {
    pub plugin: String,
    pub contribution: Contribution,
    pub place_part: PartKind,
}

/// The contributions of `place` (gasho-plugin.json `wasm.contributes`'s key) of the plugins enabled, in the plugins'
/// order, then the manifest's. Without the trial feature wasm-plugins (`wasm_on`, Gasho), none. A plugin for a plugin API
/// before 2.2 has none of what came with that: its `order` stays none, at the end. Nor has one before 2.3 of what that added.
pub fn contributed(plugins: &[PluginInfo], place: &str, wasm_on: bool) -> Vec<Contributed> {
    if !wasm_on {
        return Vec::new();
    }
    let Some((_, slot, place_part)) = PLACES.iter().find(|(p, _, _)| *p == place) else {
        return Vec::new();
    };
    let to_list = adds_to_list(slot);
    plugins
        .iter()
        .filter(|p| p.enabled)
        .filter_map(|p| Some((p, p.manifest.wasm.as_ref()?)))
        .filter_map(|(p, wasm)| Some((p, wasm, wasm.contributes.get(place)?)))
        .filter(|(_, wasm, _)| !to_list || relays(Some(&wasm.api), 2))
        .flat_map(|(p, wasm, list)| {
            let since_2_2 = relays(Some(&wasm.api), 2);
            let since_2_3 = relays(Some(&wasm.api), 3);
            // The hub part's places are the daemon part's of a plugin with none.
            let place_part = match place_part {
                PartKind::Hub if wasm.hub.is_none() => PartKind::Daemon,
                part => *part,
            };
            // It adds to a list once, by its daemon part.
            let most = if to_list { 1 } else { usize::MAX };
            list.iter().take(most).map(move |c| {
                let mut contribution = if since_2_2 { c.clone() } else { c.clone().before_2_2() };
                if !since_2_3 {
                    contribution = contribution.before_2_3();
                }
                if since_2_2 {
                    contribution.order.get_or_insert(DEFAULT_ORDER);
                }
                if to_list {
                    contribution.parts = None;
                }
                Contributed {
                    plugin: p.id.clone(),
                    contribution,
                    place_part,
                }
            })
        })
        .collect()
}

/// Whether the button of `panel` (`sessionPanel`) is over `session`: by its agent, and by its repository.
pub fn over_session(panel: &Contribution, session: &SessionInfo) -> bool {
    let on_github = || session.github.is_some() || session.repos.iter().any(|repo| repo.github.is_some());
    let of_agent = |agents: &Vec<String>| agents.iter().any(|agent| agent == session.agent());
    (panel.when != Some(When::Github) || on_github()) && panel.agents.as_ref().is_none_or(of_agent)
}

/// Whether `item`, of the plugin `info`, is of the working server `machine`: its daemon part's component is there (one
/// that does not run now has its view say why), or was and is away for a while, as `ran` has it, or another of its parts
/// draws it.
pub fn on_machine(info: &PluginInfo, item: &Contributed, machines: &[MachineInfo], ran: &Ran, machine: &str) -> bool {
    let by_daemon = match &item.contribution.parts {
        Some(parts) => parts.contains(&PartKind::Daemon),
        None => item.place_part == PartKind::Daemon,
    };
    let away = || {
        let server = machines.iter().find(|server| server.id == machine);
        server.is_some_and(|server| ran.away(info, server))
    };
    (by_daemon && (info.daemon.get(machine).is_some_and(|daemon| daemon.wasm) || away()))
        || !sources(info, &item.contribution, item.place_part, true, machines, Some(machine)).is_empty()
}

/// The key of `wasm.contributes` that declares the groups of the buttons over a session (plugin API 2.3). It is no place
/// of a view's: it is not in [`PLACES`].
const GROUPS: &str = "sessionPanelGroups";

/// What the plugins put in the header over a session: the button of a panel, or several in one.
#[derive(Debug, Clone, PartialEq)]
pub enum HeaderItem {
    Panel(Contributed),
    Group(PanelGroup),
}

/// Panels whose buttons are one, as the plugins say (plugin API 2.3): two of them at least.
#[derive(Debug, Clone, PartialEq)]
pub struct PanelGroup {
    /// The same in every plugin that declares it or has a panel in it.
    pub id: String,
    pub label: String,
    pub icon: Option<String>,
    /// What it says under the pointer.
    pub title: Option<String>,
    /// Its place among the items over a session.
    pub order: f64,
    /// In their order; each has a label.
    pub panels: Vec<Contributed>,
}

impl HeaderItem {
    /// Its place among the items over a session: Gasho's own are at 0 to 1000. Last, of a plugin that can give none.
    pub fn order(&self) -> f64 {
        match self {
            Self::Panel(panel) => order_of(panel),
            Self::Group(group) => group.order,
        }
    }
}

fn order_of(panel: &Contributed) -> f64 {
    panel.contribution.order.unwrap_or(f64::INFINITY)
}

/// What the plugins put in the header over `session` of the working server `machine`, in its order: of the panels with a
/// label that are for that session ([`over_session`]) and there ([`on_machine`]), those of a declared group together, and
/// the others, or the only one of its group, on their own. Those of one order go by their plugins' names. `ran` as for
/// [`drawn_on`].
pub fn header_items(
    plugins: &[PluginInfo],
    machines: &[MachineInfo],
    ran: &Ran,
    machine: &str,
    session: &SessionInfo,
) -> Vec<HeaderItem> {
    let info = |id: &str| plugins.iter().find(|info| info.id == id);
    let mut panels = contributed(plugins, "sessionPanel", true);
    panels.retain(|item| {
        item.contribution.label.is_some()
            && over_session(&item.contribution, session)
            && info(&item.plugin).is_some_and(|info| on_machine(info, item, machines, ran, machine))
    });
    panels.sort_by_cached_key(|item| info(&item.plugin).map(|info| fold(info.name())));

    let declared = declared_groups(plugins);
    let mut items: Vec<HeaderItem> = Vec::new();
    for panel in panels {
        let group = panel.contribution.group.as_deref().and_then(|id| declared.get(id));
        let Some(group) = group else {
            items.push(HeaderItem::Panel(panel));
            continue;
        };
        let at = group.order.unwrap_or_else(|| order_of(&panel));
        let there = items.iter_mut().find_map(|item| match item {
            HeaderItem::Group(there) if there.id == group.id => Some(there),
            _ => None,
        });
        if let Some(there) = there {
            there.order = there.order.min(at);
            there.panels.push(panel);
        } else {
            items.push(HeaderItem::Group(PanelGroup {
                id: group.id.clone(),
                label: group.label.clone().unwrap_or_default(),
                icon: group.icon.clone(),
                title: group.title.clone(),
                order: at,
                panels: vec![panel],
            }));
        }
    }
    for item in &mut items {
        if let HeaderItem::Group(group) = item {
            group.panels.sort_by(|a, b| order_of(a).total_cmp(&order_of(b)));
            if group.panels.len() == 1
                && let Some(only) = group.panels.pop()
            {
                *item = HeaderItem::Panel(only);
            }
        }
    }
    items.sort_by(|a, b| a.order().total_cmp(&b.order()));
    items
}

/// The groups the plugins enabled declare, by their ids: each as the first of them by name says. One with no label is
/// none.
fn declared_groups(plugins: &[PluginInfo]) -> BTreeMap<&str, &Contribution> {
    let mut by_name: Vec<&PluginInfo> = plugins.iter().filter(|info| info.enabled).collect();
    by_name.sort_by_cached_key(|info| fold(info.name()));
    let mut declared = BTreeMap::new();
    let groups = (by_name.into_iter())
        .filter_map(|info| info.manifest.wasm.as_ref())
        .filter(|wasm| relays(Some(&wasm.api), 3))
        .filter_map(|wasm| wasm.contributes.get(GROUPS))
        .flatten()
        .filter(|group| group.label.is_some());
    for group in groups {
        declared.entry(group.id.as_str()).or_insert(group);
    }
    declared
}

/// The slot of `place` (`view-context.slot`).
pub fn slot(place: &str) -> Option<&'static str> {
    PLACES.iter().find(|(p, _, _)| *p == place).map(|(_, s, _)| *s)
}

/// The parts a view tries, and the one drawing it.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewParts {
    pub sources: Vec<Source>,
    pub at: usize,
}

impl ViewParts {
    pub fn new(sources: Vec<Source>) -> Self {
        Self { sources, at: 0 }
    }

    pub fn current(&self) -> Option<&Source> {
        self.sources.get(self.at)
    }

    /// The current part cannot draw (it does not start, or it ended): the next, if there is one.
    pub fn next_source(&mut self) -> Option<&Source> {
        if self.at < self.sources.len() {
            self.at += 1;
        }
        self.current()
    }
}

/// Whether the app part of a view's plugin could draw it. One that could not, before anything was drawn, is passed over
/// from then on, however the working servers come and go, until the plugin has other files.
#[derive(Debug, Default)]
pub struct AppTries {
    /// The plugin's files (`PluginInfo.hash`), as the view's parts were picked last…
    hash: Option<String>,
    /// …and as the part that draws it was asked last.
    asked: Option<String>,
    /// Those whose app part could not draw it.
    failed: Option<Option<String>>,
}

impl AppTries {
    /// The parts to draw the view with, of `sources`, those that can ([`sources`]) with the plugin's files `hash`.
    /// `drawn`: one of them drew it before.
    pub fn pick(&self, hash: Option<&str>, mut sources: Vec<Source>, drawn: bool) -> Vec<Source> {
        let failed = self.failed.as_ref().is_some_and(|failed| failed.as_deref() == hash);
        // Alone, with nothing drawn, it is there to be asked again.
        if failed && (drawn || sources.len() > 1) {
            sources.retain(|source| *source != Source::App);
        }
        sources
    }

    /// Its parts were picked with the plugin's files `hash`: whether the plugin had others before.
    pub fn files(&mut self, hash: Option<String>) -> bool {
        let others = self.hash.is_some() && hash.is_some() && self.hash != hash;
        self.hash = hash;
        others
    }

    pub fn asked(&mut self) {
        self.asked.clone_from(&self.hash);
    }

    /// `source`, asked last, drew the view (`drew`) or could not. `drawn`: one drew it before.
    pub fn answered(&mut self, source: Option<&Source>, drew: bool, drawn: bool) {
        if source != Some(&Source::App) {
            return;
        }
        if drew {
            self.failed = None;
        } else if !drawn {
            self.failed = Some(self.asked.clone());
        }
    }
}

/// What a view of the place "answerSelection" is opened with: the text picked in a reply, the reply's text, and what is
/// before and after the text picked in it (its first place there).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AnswerPick {
    pub selected: String,
    pub reply: String,
    pub before: String,
    pub after: String,
}

/// The pick `selected` of the conversation `entries`: in the newest reply that has it (the text of an agent's entry, its
/// texts one after another); a pick that is in none (it runs across replies, or its Markdown is drawn otherwise than
/// written) is the reply itself, with nothing before or after it.
pub fn answer_pick(entries: &[crate::state::TranscriptEntry], selected: &str) -> AnswerPick {
    use crate::state::{TranscriptBlock, TranscriptRole};
    let selected = selected.trim();
    let found = entries
        .iter()
        .rev()
        .filter(|e| e.role == TranscriptRole::Assistant)
        .find_map(|e| {
            let reply: Vec<&str> = e
                .blocks
                .iter()
                .filter_map(|b| match b {
                    TranscriptBlock::Text { text, .. } => Some(text.as_str()),
                    _ => None,
                })
                .collect();
            let reply = reply.join("\n\n");
            let at = reply.find(selected)?;
            Some(AnswerPick {
                selected: selected.to_owned(),
                before: reply[..at].to_owned(),
                after: reply[at + selected.len()..].to_owned(),
                reply,
            })
        });
    found.unwrap_or_else(|| AnswerPick {
        selected: selected.to_owned(),
        reply: selected.to_owned(),
        ..AnswerPick::default()
    })
}

/// What a view shows for.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ViewFor {
    /// The whole of Gasho: a page, a tile of the home, a plugin's settings.
    #[default]
    Gasho,
    /// So is it, drawn by the daemon part on `machine` ([`DrawnOn::Machines`]).
    On {
        machine: String,
    },
    Session {
        machine: String,
        session_id: String,
    },
    /// The worktree whose top folder is `path`.
    Worktree {
        machine: String,
        path: String,
    },
}

impl ViewFor {
    /// The working server it is on, whose daemon part alone draws it.
    pub fn machine(&self) -> Option<&str> {
        match self {
            Self::Gasho => None,
            Self::On { machine } | Self::Session { machine, .. } | Self::Worktree { machine, .. } => Some(machine),
        }
    }

    /// The session, and the worktree, it is of.
    pub fn of_list(&self) -> (Option<String>, Option<String>) {
        match self {
            Self::Session { session_id, .. } => (Some(session_id.clone()), None),
            Self::Worktree { path, .. } => (None, Some(path.clone())),
            Self::Gasho | Self::On { .. } => (None, None),
        }
    }
}

/// A file attached in the conversation, for the view that shows it (attachment-viewer).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ViewAttachment {
    pub name: String,
    pub url: String,
    pub media_type: Option<String>,
}

/// The turn of the latest reply of the conversation `entries`, which the views of the place "replyCardEnd" follow: the
/// uuid of the last message; none where it ends otherwise (with a shell command, or with nothing yet). Of a turn whose
/// message is on a page not read yet, the last of `turns` is that message's.
pub fn latest_reply(
    entries: &[crate::state::TranscriptEntry],
    turns: Option<&[crate::state::TranscriptTurn]>,
) -> Option<String> {
    use crate::reply_turns::{Segment, segments};
    let items = crate::transcript_group::group(entries);
    let Some(Segment::Turn { prompt, .. }) = segments(&items, entries).pop() else {
        return None;
    };
    Some(match prompt {
        Some(prompt) => entries[prompt].uuid.clone(),
        None => (turns.and_then(<[_]>::last)).map_or_else(String::new, |turn| turn.uuid.clone()),
    })
}

/// Where a view is opened, and with what (WIT's `view-context`): each place fills what is its own and leaves the rest
/// (`..ViewOpen::default()`). `id`, `narrow` and `settings` are filled in by the host of the views.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ViewOpen {
    /// The place's slot ([`slot`]).
    pub slot: String,
    /// The contribution's id.
    pub id: String,
    pub view_for: ViewFor,
    /// The arguments it was opened with (`open-page`, `open-panel`, `open-worktree-view`).
    pub params: BTreeMap<String, String>,
    /// answer-selection: the text picked, and the reply around it.
    pub pick: Option<AnswerPick>,
    /// reply-card-end: the turn of the reply the view follows ([`latest_reply`]), which its part is not told.
    pub turn: Option<String>,
    /// file-viewer: the file shown, an absolute path on the working server.
    pub file_path: Option<String>,
    pub attachment: Option<ViewAttachment>,
    /// The width this app shows the view in is a phone's.
    pub narrow: bool,
    /// The plugin's settings of scope "app" ([`app_settings`]).
    pub settings: Map<String, Value>,
}

/// What a part is told of this app (protocol's `PluginAppContext`): whether it is as `narrow` as a phone, and the plugin's
/// settings of scope "app".
pub fn app_context(narrow: bool, settings: &Map<String, Value>) -> Value {
    json!({
        "kind": "gpui",
        "revision": crate::plugin_tree::REVISION,
        "narrow": narrow,
        "settings": settings,
    })
}

impl ViewOpen {
    /// As protocol's `PluginViewContext`, for `plugin.view.render` (its daemon part's, its hub part's).
    pub fn to_json(&self) -> Value {
        let mut v = json!({
            "slot": self.slot,
            "id": self.id,
            "app": app_context(self.narrow, &self.settings),
        });
        if !self.params.is_empty() {
            v["params"] = json!(self.params);
        }
        match &self.view_for {
            ViewFor::Gasho | ViewFor::On { .. } => {}
            ViewFor::Session { session_id, .. } => v["sessionId"] = session_id.clone().into(),
            ViewFor::Worktree { path, .. } => v["worktree"] = path.clone().into(),
        }
        if let Some(p) = &self.pick {
            v["selectedText"] = p.selected.clone().into();
            v["replyText"] = p.reply.clone().into();
            v["textBefore"] = p.before.clone().into();
            v["textAfter"] = p.after.clone().into();
        }
        if let Some(path) = &self.file_path {
            v["filePath"] = path.clone().into();
        }
        if let Some(a) = &self.attachment {
            v["attachment"] = json!({"name": a.name, "url": a.url});
            if let Some(kind) = &a.media_type {
                v["attachment"]["mediaType"] = kind.clone().into();
            }
        }
        v
    }
}

/// A tab a plugin adds to a worktree's (WIT's `worktree-tab`): it opens `view`, a `worktreeView` of the plugin's.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AddedTab {
    pub view: String,
    pub params: BTreeMap<String, String>,
    pub label: String,
    pub icon: Option<String>,
    /// What the icon says by its color.
    pub tone: plugin_tree::Tone,
    /// A count or a short word: what is new there.
    pub badge: Option<String>,
    pub tooltip: Option<String>,
}

/// The tabs in a tree of the place "worktree-tabs", in their order, whatever holds them.
pub fn added_tabs(tree: &Value) -> Vec<AddedTab> {
    let nodes = tree.get("nodes").and_then(Value::as_array);
    let tab = |node: &Value| {
        let part = node.get("part").filter(|part| part["tag"] == "worktree-tab")?;
        let val = part.get("val")?;
        let text = |v: &Value| v.as_str().map(str::to_owned);
        let params = val.get("params").and_then(Value::as_array);
        Some(AddedTab {
            view: text(&val["view"])?,
            params: (params.into_iter().flatten())
                .filter_map(|pair| Some((text(&pair[0])?, text(&pair[1])?)))
                .collect(),
            label: text(&val["label"])?,
            icon: text(&val["icon"]["name"]),
            tone: plugin_tree::tone(&val["icon"]),
            badge: text(&val["badge"]),
            tooltip: text(&val["tooltip"]),
        })
    };
    nodes.into_iter().flatten().filter_map(tab).collect()
}

/// A page of a plugin open on the screen, with the panel beside it: back and forward go over them with what each was
/// opened with, as gasho-web's `#/plugin/<plugin>/<page>`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PagePlace {
    pub plugin: String,
    /// The contribution's id (`contributes.page`).
    pub page: String,
    pub params: BTreeMap<String, String>,
    pub panel: Option<PagePanel>,
}

/// The panel open beside a plugin's page (`contributes.pagePanel`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PagePanel {
    pub id: String,
    pub params: BTreeMap<String, String>,
}

/// What a view is told apart from the others open by: the same plugin's same contribution, for the same thing and with
/// the same arguments, is one view, wherever it is asked for again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewKey {
    pub plugin: String,
    pub slot: String,
    pub id: String,
    pub view_for: ViewFor,
    pub params: BTreeMap<String, String>,
    /// The turn of the reply it follows: the view of another reply is another view.
    pub turn: Option<String>,
}

impl ViewKey {
    pub fn new(plugin: &str, open: &ViewOpen) -> Self {
        Self {
            plugin: plugin.to_owned(),
            slot: open.slot.clone(),
            id: open.id.clone(),
            view_for: open.view_for.clone(),
            params: open.params.clone(),
            turn: open.turn.clone(),
        }
    }
}

/// The renders of a view asked of its part, one at a time: however many times it is to be drawn again while one is on
/// its way, it is asked once more, after that one's answer.
#[derive(Debug, Default)]
pub struct Renders {
    last: u64,
    sent: Option<u64>,
    again: bool,
}

impl Renders {
    /// The view is to be drawn (again): the number of the render to ask for, or none while one is on its way.
    pub fn ask(&mut self) -> Option<u64> {
        if self.sent.is_some() {
            self.again = true;
            return None;
        }
        self.last += 1;
        self.sent = Some(self.last);
        self.sent
    }

    /// The render `n` was answered: whether the view is to be drawn again since. None for one no longer waited for.
    pub fn answered(&mut self, n: u64) -> Option<bool> {
        if self.sent != Some(n) {
            return None;
        }
        self.sent = None;
        Some(std::mem::take(&mut self.again))
    }

    /// No answer comes to the one on its way (the connection ended, another part draws the view).
    pub fn lost(&mut self) {
        self.sent = None;
        self.again = false;
    }

    pub fn waiting(&self) -> bool {
        self.sent.is_some()
    }

    /// The number of the next render to be asked for: not of the one on its way.
    pub fn to_come(&self) -> u64 {
        self.last + 1
    }
}

/// The events of a view sent to its part, one at a time and in order, each of a part of its tree (by its name). A press (a
/// button, a row, a form sent) of what waits for the answer to one before is none; what changed (a field's text, a box
/// checked) waits for its turn, the newest of a part's alone.
#[derive(Debug, Default)]
pub struct Events {
    last: u64,
    /// The one on its way, with its number.
    sent: Option<(u64, Done)>,
    waiting: VecDeque<Done>,
    /// How many things were done.
    done: u64,
    /// Which of them those with a number are, by that: until they are answered.
    numbered: Vec<(u64, u64)>,
}

/// Something done in the view.
#[derive(Debug)]
struct Done {
    event: Value,
    told: Told,
    /// Which of all that was done it is, however often it is sent.
    which: u64,
}

/// A press no answer comes to any more ([`Events::interrupted`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unanswered {
    pub of: String,
    /// Whether it was on its way: it may have been done.
    pub sent: bool,
}

/// What an event is of, and whether it is a press.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Told {
    pub of: String,
    pub press: bool,
}

impl Events {
    /// What has no answer yet, in turn.
    fn all(&self) -> impl Iterator<Item = &Done> {
        (self.sent.iter().map(|(_, done)| done)).chain(&self.waiting)
    }

    fn presses(&self) -> impl Iterator<Item = &str> {
        (self.all().map(|done| &done.told))
            .filter(|told| told.press)
            .map(|told| told.of.as_str())
    }

    /// Which of all that was done has no answer yet, in turn.
    pub fn pending(&self) -> impl Iterator<Item = u64> {
        self.all().map(|done| done.which)
    }

    /// Which of all that was done the event `n` is, until it is answered.
    pub fn done_as(&self, n: u64) -> Option<u64> {
        self.numbered.iter().find(|(of, _)| *of == n).map(|(_, which)| *which)
    }

    /// Whether a press is not answered yet.
    pub fn pressing(&self) -> bool {
        self.presses().next().is_some()
    }

    /// Whether a press of `of` is not answered yet: it cannot be pressed meanwhile.
    pub fn waits(&self, of: &str) -> bool {
        self.presses().any(|at| at == of)
    }

    /// What was pressed and has no answer yet.
    pub fn pressed(&self) -> HashSet<String> {
        self.presses().map(str::to_owned).collect()
    }

    /// Whether anything of `of` is not answered yet.
    pub fn telling(&self, of: &str) -> bool {
        self.all().any(|done| done.told.of == of)
    }

    /// What is on its way, with its number.
    pub fn on_its_way(&self) -> Option<(u64, &Told)> {
        self.sent.as_ref().map(|(n, done)| (*n, &done.told))
    }

    /// `of` did what `event` says.
    fn does(&mut self, of: &str, event: Value, press: bool) -> Done {
        self.done += 1;
        Done {
            event,
            told: Told {
                of: of.to_owned(),
                press,
            },
            which: self.done,
        }
    }

    /// A press of `of`: whether it is taken.
    pub fn press(&mut self, of: &str, event: Value) -> bool {
        if self.waits(of) {
            return false;
        }
        let done = self.does(of, event, true);
        self.waiting.push_back(done);
        true
    }

    /// `of` changed.
    pub fn change(&mut self, of: &str, event: Value) {
        let done = self.does(of, event, false);
        self.waiting.pop_back_if(|last| done.replaces(last));
        self.waiting.push_back(done);
    }

    /// A part that is back is told `told`, each of a node and the event it is, before what was done since: what waited of
    /// the nodes `of`, which that has the newest of, goes.
    pub fn tell_first(&mut self, of: &[&str], told: Vec<(String, Value)>) {
        self.waiting
            .retain(|done| done.told.press || !of.contains(&done.told.of.as_str()));
        for (of, event) in told.into_iter().rev() {
            let done = self.does(&of, event, false);
            self.waiting.push_front(done);
        }
    }

    /// The next to send, with its number, unless one is on its way.
    pub fn next_to_send(&mut self) -> Option<(u64, Value)> {
        if self.sent.is_some() {
            return None;
        }
        self.sends(0)
    }

    /// The next press to send, before what changed until it: that waits on for the connection to be back.
    pub fn press_to_send(&mut self) -> Option<(u64, Value)> {
        if self.sent.is_some() {
            return None;
        }
        self.sends(self.waiting.iter().position(|done| done.told.press)?)
    }

    fn sends(&mut self, at: usize) -> Option<(u64, Value)> {
        let done = self.waiting.remove(at)?;
        let (n, event) = (self.number(&done), done.event.clone());
        self.sent = Some((n, done));
        Some((n, event))
    }

    fn number(&mut self, done: &Done) -> u64 {
        self.last += 1;
        self.numbered.push((self.last, done.which));
        self.last
    }

    /// All that waits, each with its number and what it is of: its view closes, and none waits for the answer to the one
    /// before it.
    pub fn rest_to_send(&mut self) -> Vec<(u64, Value, Told)> {
        let rest = std::mem::take(&mut self.waiting).into_iter();
        rest.map(|done| (self.number(&done), done.event, done.told)).collect()
    }

    /// The event `n` was answered: what it was of, if it was waited for.
    pub fn answered(&mut self, n: u64) -> Option<Told> {
        self.numbered.retain(|(of, _)| *of != n);
        self.sent.take_if(|(sent, _)| *sent == n).map(|(_, done)| done.told)
    }

    /// The part is away for a while: no answer comes. A press is none, and is given back, in turn; what changed waits on
    /// until the part is back, that on its way too, which it may not have been told of.
    pub fn interrupted(&mut self) -> Vec<Unanswered> {
        self.numbered.clear();
        let mut presses = Vec::new();
        match self.sent.take() {
            Some((_, done)) if done.told.press => presses.push(Unanswered {
                of: done.told.of,
                sent: true,
            }),
            Some((_, done)) if !(self.waiting.front()).is_some_and(|next| next.replaces(&done)) => {
                self.waiting.push_front(done);
            }
            _ => {}
        }
        for done in std::mem::take(&mut self.waiting) {
            if done.told.press {
                presses.push(Unanswered {
                    of: done.told.of,
                    sent: false,
                });
            } else {
                self.waiting.push_back(done);
            }
        }
        presses
    }

    /// What waits of `of` is not sent.
    pub fn forget(&mut self, of: &str) {
        self.waiting.retain(|done| done.told.of != of);
    }

    /// No answer comes, and what waited is not sent.
    pub fn lost(&mut self) {
        self.sent = None;
        self.waiting.clear();
        self.numbered.clear();
    }
}

impl Done {
    /// Whether it takes the place of `before`, which came right before it: both are what the same node changed to.
    fn replaces(&self, before: &Done) -> bool {
        !self.told.press && self.told == before.told && self.event["action"] == before.event["action"]
    }
}

/// What a handler asks of the screen (protocol's `PluginScreenAction`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScreenAction {
    OpenPage {
        page: String,
        params: BTreeMap<String, String>,
    },
    /// `replace`: in the place of the panel open (`replace-panel`).
    OpenPanel {
        panel: String,
        params: BTreeMap<String, String>,
        replace: bool,
    },
    ClosePanel,
    OpenSession {
        machine: String,
        session_id: String,
    },
    OpenWorktreeView {
        machine: String,
        path: String,
        view: String,
        params: BTreeMap<String, String>,
    },
    OpenUrl(String),
    Toast(String),
    CopyText(String),
    // Since plugin API 2.2.
    /// A session with a panel of the plugin's beside it.
    OpenSessionPanel {
        machine: String,
        session_id: String,
        panel: String,
        params: BTreeMap<String, String>,
    },
    /// In the place of the plugin's page open.
    ReplacePage {
        page: String,
        params: BTreeMap<String, String>,
    },
    /// In the place of the plugin's screen of that worktree open.
    ReplaceWorktreeView {
        machine: String,
        path: String,
        view: String,
        params: BTreeMap<String, String>,
    },
    /// A screen of Gasho's own, by its name.
    OpenGasho(String),
    /// Keeps `value` on this device under `name` for the plugin, or forgets it without one.
    Keep {
        name: String,
        value: Option<String>,
    },
    Notify(Notice),
    /// Ends the shell of a terminal the plugin shows.
    EndTerminal {
        machine: String,
        session_id: String,
    },
    /// Sends a message to a session, as the person's own.
    SendInput {
        machine: String,
        session_id: String,
        text: String,
    },
}

/// What a plugin tells the person (`notify`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub message: String,
    pub tone: Tone,
    /// Under the message.
    pub detail: Option<String>,
    pub button: Option<NoticeButton>,
}

/// A notice's button, which does `action` in the view the notice is of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoticeButton {
    pub label: String,
    pub action: String,
}

/// What a notice is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Info,
    Success,
    Warning,
    Error,
}

/// What an action that goes to another place is about: not done once the person went to another themselves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Moves {
    /// The page, whatever panel is beside it.
    Page,
    /// The panel open too.
    Panel,
}

impl ScreenAction {
    /// None for one that leaves the person where they are.
    pub fn moves(&self) -> Option<Moves> {
        match self {
            Self::OpenPanel { .. } | Self::ClosePanel => Some(Moves::Panel),
            Self::OpenPage { .. }
            | Self::ReplacePage { .. }
            | Self::OpenSession { .. }
            | Self::OpenSessionPanel { .. }
            | Self::OpenWorktreeView { .. }
            | Self::ReplaceWorktreeView { .. }
            | Self::OpenGasho(_) => Some(Moves::Page),
            Self::OpenUrl(_)
            | Self::Toast(_)
            | Self::CopyText(_)
            | Self::Keep { .. }
            | Self::Notify(_)
            | Self::EndTerminal { .. }
            | Self::SendInput { .. } => None,
        }
    }

    /// None for one this app does not know (a newer plugin API's).
    pub fn from_json(v: &Value) -> Option<Self> {
        let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
        let params = || {
            (v.get("params").and_then(Value::as_object).into_iter().flatten())
                .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_owned())))
                .collect()
        };
        Some(match v.get("type")?.as_str()? {
            "open-page" => Self::OpenPage {
                page: s("page"),
                params: params(),
            },
            kind @ ("open-panel" | "replace-panel") => Self::OpenPanel {
                panel: s("panel"),
                params: params(),
                replace: kind == "replace-panel",
            },
            "close-panel" => Self::ClosePanel,
            "open-session" => Self::OpenSession {
                machine: s("machine"),
                session_id: s("sessionId"),
            },
            "open-worktree-view" => Self::OpenWorktreeView {
                machine: s("machine"),
                path: s("path"),
                view: s("view"),
                params: params(),
            },
            "open-url" => Self::OpenUrl(s("url")),
            "toast" => Self::Toast(s("message")),
            "copy-text" => Self::CopyText(s("text")),
            "open-session-panel" => Self::OpenSessionPanel {
                machine: s("machine"),
                session_id: s("sessionId"),
                panel: s("panel"),
                params: params(),
            },
            "replace-page" => Self::ReplacePage {
                page: s("page"),
                params: params(),
            },
            "replace-worktree-view" => Self::ReplaceWorktreeView {
                machine: s("machine"),
                path: s("path"),
                view: s("view"),
                params: params(),
            },
            "open-gasho" => Self::OpenGasho(s("name")),
            "keep" => Self::Keep {
                name: s("name"),
                value: v.get("value").and_then(Value::as_str).map(str::to_owned),
            },
            "notify" => Self::Notify(Notice {
                message: s("message"),
                tone: match v.get("tone").and_then(Value::as_str) {
                    Some("success") => Tone::Success,
                    Some("warning") => Tone::Warning,
                    Some("error") => Tone::Error,
                    _ => Tone::Info,
                },
                detail: v.get("detail").and_then(Value::as_str).map(str::to_owned),
                button: v.get("action").filter(|action| action.is_object()).map(|action| {
                    let s = |k: &str| action.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
                    NoticeButton {
                        label: s("label"),
                        action: s("action"),
                    }
                }),
            }),
            "end-terminal" => Self::EndTerminal {
                machine: s("machine"),
                session_id: s("sessionId"),
            },
            "send-input" => Self::SendInput {
                machine: s("machine"),
                session_id: s("sessionId"),
                text: s("text"),
            },
            _ => return None,
        })
    }
}
