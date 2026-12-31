// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The sidebar's sessions in the categories of a plugin, in place of the worktrees (gasho-plugin.json `wasm.contributes`'s
//! `sessionCategories`, 4rtofl/Gasho.GPUI#845), as gasho-web's `lib/session-list.ts` and `lib/hub-lists.ts`: which
//! plugin's list it is and whether it is waited for ([`mode`]), what is kept of the tree its hub part gives
//! ([`categories`]), and the order dragged into put over the plugin's ([`arrange`]).

use std::collections::{HashMap, HashSet};

use serde_json::{Value, json};

use crate::config::{PluginList, ShownList};
use crate::i18n;
use crate::plugin::{Contribution, DaemonStateText as _, PluginDaemonState, PluginInfo};
use crate::plugin_tree::{self, NodeId, Part, SessionRef, Tree, WorktreeRef};
use crate::state::MachineInfo;
use crate::worktree::{self, WorktreeEntry, WorktreeSession, grouping::Held};

/// The key of `wasm.contributes` that says a plugin's hub part lists the sessions.
pub const CONTRIBUTES: &str = "sessionCategories";
/// The place its tree is asked for by (WIT's).
pub const PLACE: &str = "session-categories";
/// The category Gasho adds for the sessions the plugin put in none, so that every session can be reached.
pub const OTHER: &str = "\u{1f}other";

/// At most this many categories are kept, with an id, a title and what is after it at most this long.
const MAX_CATEGORIES: usize = 200;
const MAX_ID: usize = 500;
const MAX_TITLE: usize = 80;
/// How long what a category tells under the pointer is at most.
const MAX_HINT: usize = 300;

/// A category of the list, and its sessions.
#[derive(Debug, Clone, PartialEq)]
pub struct Category {
    pub id: String,
    pub title: String,
    /// Dimmer, after its title.
    pub subtitle: Option<String>,
    /// What its heading tells under the pointer.
    pub tooltip: Option<String>,
    /// The key of the worktree its 「＋」 starts a session in, one that is listed.
    pub launch: Option<String>,
    /// What is told when a session of another is dropped in it; none for one that takes none.
    pub on_drop: Option<OnDrop>,
    pub sessions: Vec<Listed>,
}

/// The action of a group that takes what is dropped in it, and its node's key.
#[derive(Debug, Clone, PartialEq)]
pub struct OnDrop {
    pub action: String,
    pub key: Option<String>,
}

impl OnDrop {
    /// The event of `session` dropped in the group (protocol's `PluginUiEvent`).
    pub fn event(&self, session: &SessionRef) -> Value {
        let dropped = json!({"tag": "session", "val": {"machine": session.machine, "sessionId": session.session_id}});
        plugin_tree::event(
            &self.action,
            self.key.as_deref(),
            json!({"tag": "drop", "val": dropped}),
        )
    }
}

/// A session of a category.
#[derive(Debug, Clone, PartialEq)]
pub struct Listed {
    /// Its working server and its id ([`worktree::key`]).
    pub key: String,
    pub session: SessionRef,
    /// The line under its name.
    pub description: Option<String>,
}

/// `text` on one line, at most `most` long; none when nothing is left of it.
fn line(text: &str, most: usize) -> Option<String> {
    let words: Vec<&str> = text
        .split(|c: char| c.is_whitespace() || c.is_control())
        .filter(|word| !word.is_empty())
        .collect();
    let line: String = words.join(" ").chars().take(most).collect();
    (!line.is_empty()).then_some(line)
}

/// A group of a tree, with the sessions in it.
struct Group<'a> {
    id: &'a str,
    title: &'a str,
    subtitle: Option<&'a str>,
    tooltip: Option<&'a str>,
    launch: Option<&'a WorktreeRef>,
    on_drop: Option<OnDrop>,
    sessions: Vec<&'a SessionRef>,
}

/// The groups of `tree`, in its order; one in another is one of its own, after it. A session in none is left out.
fn groups(tree: &Tree) -> Vec<Group<'_>> {
    let mut out = Vec::new();
    // The nodes to go to, the next one last, each with the group it is in.
    let mut next: Vec<(NodeId, Option<usize>)> = tree.root().map(|root| (root, None)).into_iter().collect();
    while let Some((id, mut within)) = next.pop() {
        let Some(node) = tree.nodes.get(id) else { continue };
        match &node.part {
            Part::Group {
                id,
                title,
                subtitle,
                tooltip,
                on_drop,
                launch,
                ..
            } => {
                within = Some(out.len());
                out.push(Group {
                    id,
                    title,
                    subtitle: subtitle.as_deref(),
                    tooltip: tooltip.as_deref(),
                    launch: launch.as_ref(),
                    on_drop: on_drop.clone().map(|action| OnDrop {
                        action,
                        key: node.key.clone(),
                    }),
                    sessions: Vec::new(),
                });
            }
            Part::SessionItem(session) => {
                if let Some(group) = within {
                    out[group].sessions.push(session);
                }
            }
            _ => {}
        }
        next.extend(node.part.children().into_iter().rev().map(|child| (child, within)));
    }
    out
}

/// The categories `tree` gives, of the sessions in `worktrees`: a group without an id or a title, with an id used before,
/// or past the first [`MAX_CATEGORIES`] is left out; so is a session that is in no worktree, or that a category before
/// already has, and the worktree a group starts a session in that is not one of `worktrees`. The sessions left out of
/// them all are in one more at the end ([`OTHER`]), the one used last first. Under a session is the name of its worktree,
/// where the group's sessions are not all in one. A session with a new id since /clear ([`moved`]) is where the tree has
/// it by the one before: the plugin answers with the new one only later.
pub fn categories(tree: &Tree, worktrees: &[WorktreeEntry], moved: &HashMap<String, String>) -> Vec<Category> {
    let known: HashMap<String, (&WorktreeEntry, &WorktreeSession)> = worktrees
        .iter()
        .flat_map(|w| (w.sessions.iter()).map(move |s| (worktree::key(&w.machine_id, &s.session_id), (w, s))))
        .collect();
    let mut placed = HashSet::new();
    let mut ids = HashSet::from([OTHER]);
    let mut out = Vec::new();
    for group in groups(tree) {
        if out.len() >= MAX_CATEGORIES {
            break;
        }
        let Some(title) = line(group.title, MAX_TITLE) else {
            continue;
        };
        if group.id.is_empty() || group.id.len() > MAX_ID || !ids.insert(group.id) {
            continue;
        }
        let of: Vec<String> = (group.sessions.into_iter())
            .map(|s| worktree::key(&s.machine, &s.session_id))
            .map(|key| moved.get(&key).cloned().unwrap_or(key))
            .collect();
        let homes: HashSet<&str> = (of.iter())
            .filter_map(|key| known.get(key).map(|(w, _)| w.key.as_str()))
            .collect();
        let spread = homes.len() > 1;
        let sessions = (of.into_iter())
            .filter_map(|key| {
                let (home, session) = known.get(&key)?;
                placed.insert(key.clone()).then(|| Listed {
                    key,
                    session: SessionRef {
                        machine: home.machine_id.clone(),
                        session_id: session.session_id.clone(),
                    },
                    description: spread
                        .then(|| {
                            let folder = || worktree::basename(&home.path).to_owned();
                            line(&home.branch.clone().unwrap_or_else(folder), MAX_TITLE)
                        })
                        .flatten(),
                })
            })
            .collect();
        out.push(Category {
            id: group.id.to_owned(),
            title,
            subtitle: group.subtitle.and_then(|text| line(text, MAX_TITLE)),
            tooltip: group.tooltip.and_then(|text| line(text, MAX_HINT)),
            launch: (group.launch)
                .map(|at| worktree::key(&at.machine, &at.path))
                .filter(|key| worktrees.iter().any(|w| w.key == *key)),
            on_drop: group.on_drop,
            sessions,
        });
    }
    let mut rest: Vec<(f64, Listed)> = worktrees
        .iter()
        .flat_map(|w| w.sessions.iter().map(move |s| (w, s)))
        .filter_map(|(w, s)| {
            let key = worktree::key(&w.machine_id, &s.session_id);
            (!placed.contains(&key)).then(|| {
                let session = SessionRef {
                    machine: w.machine_id.clone(),
                    session_id: s.session_id.clone(),
                };
                let listed = Listed {
                    key,
                    session,
                    description: None,
                };
                (s.last_used, listed)
            })
        })
        .collect();
    if !rest.is_empty() {
        rest.sort_by(|(a, x), (b, y)| b.total_cmp(a).then_with(|| x.key.cmp(&y.key)));
        out.push(Category {
            id: OTHER.into(),
            title: i18n::text("sidebar-group-other").into(),
            subtitle: None,
            tooltip: None,
            launch: None,
            on_drop: None,
            sessions: rest.into_iter().map(|(_, listed)| listed).collect(),
        });
    }
    out
}

/// The keys of the ids that sessions had before /clear, each with that of the id it runs under now.
pub fn moved(machines: &[MachineInfo]) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for m in machines {
        for (old, now) in (m.sessions.iter()).flat_map(|s| s.previous_session_ids.iter().map(move |old| (old, s))) {
            if !m.sessions.iter().any(|s| s.session_id == *old) {
                out.entry(worktree::key(&m.id, old))
                    .or_insert_with(|| worktree::key(&m.id, &now.session_id));
            }
        }
    }
    out
}

/// The categories and their sessions in the order to show: the plugin's, or the one `held`, then the one dragged into
/// over it. What is in neither (started since) comes first. A session with a new id since /clear (`moved`) is where it
/// was.
pub fn arrange(
    mut categories: Vec<Category>,
    prefs: &PluginList,
    held: Option<&[Held]>,
    moved: &HashMap<String, String>,
) -> Vec<Category> {
    let follow =
        |keys: &[String]| -> Vec<String> { (keys.iter()).map(|key| moved.get(key).unwrap_or(key).clone()).collect() };
    if let Some(held) = held {
        let ids: Vec<String> = held.iter().map(|h| h.id.clone()).collect();
        categories = worktree::arrange_by(categories, &ids, |c| &c.id);
    }
    categories = worktree::arrange_by(categories, &prefs.categories, |c| &c.id);
    for category in &mut categories {
        let held = held.and_then(|held| held.iter().find(|h| h.id == category.id));
        for order in [held.map(|h| &h.keys), prefs.sessions.get(&category.id)]
            .into_iter()
            .flatten()
        {
            let sessions = std::mem::take(&mut category.sessions);
            category.sessions = worktree::arrange_by(sessions, &follow(order), |s| &s.key);
        }
    }
    categories
}

impl PluginList {
    /// Folds the category `id`, or unfolds it.
    pub fn toggle(&mut self, id: &str) {
        match self.folded.iter().position(|folded| folded == id) {
            Some(at) => {
                self.folded.remove(at);
            }
            None => {
                self.folded.push(id.to_owned());
                let past = self.folded.len().saturating_sub(MAX_CATEGORIES);
                self.folded.drain(..past);
            }
        }
    }

    /// Whether the categories, or the sessions of one, were dragged into another order.
    pub fn has_order(&self) -> bool {
        !self.categories.is_empty() || !self.sessions.is_empty()
    }

    /// The orders dragged into go; the categories folded stay.
    pub fn forget_order(&mut self) {
        self.categories.clear();
        self.sessions.clear();
    }
}

/// What the hub part of a plugin said of its list last: its tree, or why there is none.
#[derive(Debug, Clone, PartialEq)]
pub struct Said {
    pub plugin: String,
    /// Of the files that said it: others are asked anew.
    pub hash: Option<String>,
    pub tree: Result<Tree, String>,
}

/// What the sidebar lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
    /// The worktrees; with the name of the plugin whose list failed. `forget`: the one shown last is waited for no more.
    Gasho { failed: Option<String>, forget: bool },
    /// Nothing yet: the plugin's list is on its way.
    Pending { hide_tabs: bool },
    /// The categories of the plugin.
    Plugin { plugin: String, hide_tabs: bool },
}

impl Mode {
    /// Whether the tabs over a session leave out the other sessions of its worktree.
    pub fn hides_tabs(&self) -> bool {
        matches!(
            self,
            Mode::Pending { hide_tabs: true } | Mode::Plugin { hide_tabs: true, .. }
        )
    }
}

/// What `info` says of its list of the sessions, if it is enabled and has one.
pub(crate) fn contribution(info: &PluginInfo) -> Option<&Contribution> {
    let wasm = info.manifest.wasm.as_ref().filter(|_| info.enabled)?;
    wasm.contributes.get(CONTRIBUTES)?.first()
}

/// The plugin whose list the sidebar shows, with what it says of it: the first, by name, whose hub part runs.
pub fn source(plugins: &[PluginInfo]) -> Option<(&PluginInfo, &Contribution)> {
    plugins
        .iter()
        .filter(|info| (info.hub.as_ref()).is_some_and(|hub| hub.state == PluginDaemonState::Running))
        .filter_map(|info| Some((info, contribution(info)?)))
        .min_by(|(a, _), (b, _)| worktree::by_name(a.name(), b.name()))
}

/// The plugins with a list whose hub part stands as `state`.
fn hub_parts(plugins: &[PluginInfo], state: PluginDaemonState) -> impl Iterator<Item = &PluginInfo> {
    plugins
        .iter()
        .filter(move |info| contribution(info).is_some() && (info.hub.as_ref()).is_some_and(|hub| hub.state == state))
}

/// The ids of the plugins with a list whose hub part has not started yet.
pub fn starting(plugins: &[PluginInfo]) -> HashSet<String> {
    hub_parts(plugins, PluginDaemonState::Stopped)
        .map(|info| info.id.clone())
        .collect()
}

/// Why the list of the plugin `id` cannot be shown: what it `said`, or, as none runs, why its hub part does not; those of
/// `late` did not start in time.
pub fn trouble(plugins: &[PluginInfo], said: Option<&Said>, late: &HashSet<String>, id: &str) -> Option<String> {
    if source(plugins).is_some() {
        let said = said.filter(|said| said.plugin == id)?;
        return said.tree.as_ref().err().cloned();
    }
    let is = |info: &&PluginInfo| info.id == id;
    if let Some(info) = hub_parts(plugins, PluginDaemonState::Failed).find(is) {
        let why = info.hub.as_ref().and_then(|hub| hub.error.clone());
        return Some(why.unwrap_or_else(|| PluginDaemonState::Failed.label().into()));
    }
    let stopped = hub_parts(plugins, PluginDaemonState::Stopped).find(is)?;
    late.contains(&stopped.id)
        .then(|| i18n::text("sidebar-list-not-started").into())
}

/// What the sidebar lists, by what is known: `received`, whether gasho-hub told of its `plugins`; what the list's
/// plugin `said`; and the plugin whose list this app showed last, `shown`, which is waited for as the app starts, and
/// while its hub part does, unless it is one of `late`, which did not in time.
pub fn mode(
    received: bool,
    plugins: &[PluginInfo],
    said: Option<&Said>,
    shown: Option<&ShownList>,
    late: &HashSet<String>,
) -> Mode {
    if let Some((info, contribution)) = source(plugins) {
        let hide_tabs = contribution.hide_session_tabs;
        return match said.filter(|said| said.plugin == info.id && said.hash == info.hash) {
            Some(Said { tree: Ok(_), .. }) => Mode::Plugin {
                plugin: info.id.clone(),
                hide_tabs,
            },
            Some(_) => Mode::Gasho {
                failed: Some(info.name().to_owned()),
                forget: true,
            },
            None => Mode::Pending { hide_tabs },
        };
    }
    let starts =
        |id: &str| !late.contains(id) && hub_parts(plugins, PluginDaemonState::Stopped).any(|info| info.id == id);
    if let Some(shown) = shown.filter(|shown| !received || starts(&shown.plugin)) {
        return Mode::Pending {
            hide_tabs: shown.hide_tabs,
        };
    }
    let by_name = |a: &&PluginInfo, b: &&PluginInfo| worktree::by_name(a.name(), b.name());
    if let Some(info) = hub_parts(plugins, PluginDaemonState::Failed).min_by(by_name) {
        return Mode::Gasho {
            failed: Some(info.name().to_owned()),
            forget: true,
        };
    }
    // It may start yet, and is waited for again as the app starts next.
    let stopped = hub_parts(plugins, PluginDaemonState::Stopped)
        .filter(|info| late.contains(&info.id))
        .min_by(by_name);
    if let Some(info) = stopped {
        return Mode::Gasho {
            failed: Some(info.name().to_owned()),
            forget: false,
        };
    }
    Mode::Gasho {
        failed: None,
        forget: shown.is_some(),
    }
}
