// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the sidebar's list of the worktrees shows, in what order and in which words ([`SidebarUiState`]), worked out
//! without drawing it: `src/ui/sidebar.rs` only draws it. The categories themselves are [`grouping::groups`]'s and the
//! nesting [`worktree::rows`]'s; here is what the person picked, dragged and holds put over the list of the working
//! servers. The words are in the language the screens are in (`i18n`).

use std::borrow::Cow;
use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use crate::i18n;
use crate::state::{SidebarFailure, WorktreeHeading};
use crate::worktree::grouping::{self, Group, Grouping};
use crate::worktree::{self, RepoChoice, Row, WorktreeEntry, WorktreeStatus};

/// The orders the person dragged the list into.
#[derive(Debug, Clone, Copy)]
pub struct Dragged<'a> {
    /// The keys of the worktrees, ungrouped.
    pub worktrees: &'a [String],
    /// The ids of the categories of each grouping.
    pub categories: &'a BTreeMap<Grouping, Vec<String>>,
    /// The keys of the rows in each category of each grouping.
    pub rows: &'a BTreeMap<Grouping, BTreeMap<String, Vec<String>>>,
}

impl Dragged<'_> {
    /// Whether `grouping` was dragged into another order: 「最後に使った順に戻す」 then shows.
    pub fn has_order(&self, grouping: Grouping) -> bool {
        match grouping {
            Grouping::Flat => !self.worktrees.is_empty(),
            grouping => {
                self.categories.get(&grouping).is_some_and(|o| !o.is_empty())
                    || self.rows.get(&grouping).is_some_and(|o| !o.is_empty())
            }
        }
    }
}

/// The list as it showed when it was held: it stays so until it is let go.
#[derive(Debug, Clone, PartialEq)]
pub struct HeldList {
    /// The keys of all the worktrees, ungrouped, in the order they showed.
    pub order: Vec<String>,
    /// The categories of the grouping shown, with their worktrees.
    pub categories: Option<(Grouping, Vec<grouping::Held>)>,
}

/// A worktree dropped under another heading, which gasho-hub has not answered yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placed<'a> {
    pub key: &'a str,
    /// The id of the heading; `None` for 「その他」.
    pub heading: Option<&'a str>,
}

/// What the list is worked out from.
#[derive(Debug, Clone)]
pub struct SidebarInput<'a> {
    /// Those of all the working servers, the one used last first.
    pub worktrees: &'a Arc<Vec<WorktreeEntry>>,
    /// gasho-hub's headings made by hand; `None` from an older one, which keeps none.
    pub headings: Option<&'a [WorktreeHeading]>,
    /// There are several working servers: each repository and worktree tells its own.
    pub several: bool,
    /// The grouping picked.
    pub grouping: Grouping,
    /// The keys of the repositories picked to narrow the list to.
    pub picked_repos: &'a HashSet<String>,
    /// "worktree を入れ子にする" is off.
    pub unnested: bool,
    /// The keys of the worktrees whose nested ones are folded.
    pub folded: &'a HashSet<String>,
    /// The ids of the categories folded, by grouping.
    pub folded_groups: &'a BTreeMap<Grouping, Vec<String>>,
    pub dragged: Dragged<'a>,
    pub held: Option<&'a HeldList>,
    /// In the order they were dropped.
    pub placed: Vec<Placed<'a>>,
}

impl SidebarInput<'_> {
    /// The grouping the list shows: the one picked, but none while 「手で決めた状態」 is picked and gasho-hub keeps no
    /// headings, as in Web.
    pub fn shown_grouping(&self) -> Grouping {
        match self.grouping {
            Grouping::Manual if self.headings.is_none() => Grouping::Flat,
            grouping => grouping,
        }
    }

    /// The keys of the repositories the list is narrowed to ([`worktree::narrowed`]).
    pub fn narrowed(&self) -> HashSet<String> {
        worktree::narrowed(&worktree::repo_choices(self.worktrees), self.picked_repos)
    }

    /// All the worktrees, as held, then in the order dragged into: one that came since comes first.
    pub fn arranged(&self) -> Vec<WorktreeEntry> {
        self.in_order(self.worktrees.to_vec())
    }

    fn in_order(&self, entries: Vec<WorktreeEntry>) -> Vec<WorktreeEntry> {
        let held = self.held.map_or(&[][..], |held| held.order.as_slice());
        worktree::arrange(worktree::arrange(entries, held), self.dragged.worktrees)
    }

    /// The worktrees in the repositories `narrowed`, which [`Self::rows`] puts in rows. They are the ones given, not
    /// copied, while nothing changes them.
    pub fn entries(&self, narrowed: &HashSet<String>) -> Arc<Vec<WorktreeEntry>> {
        let grouping = self.shown_grouping();
        let ordered = grouping == Grouping::Flat && (self.held.is_some() || !self.dragged.worktrees.is_empty());
        let placing = grouping == Grouping::Manual && !self.placed.is_empty();
        if !ordered && !placing && narrowed.is_empty() && !self.unnested {
            return self.worktrees.clone();
        }
        let mut entries = if ordered {
            self.arranged()
        } else {
            self.worktrees.to_vec()
        };
        if placing {
            for placed in &self.placed {
                if let Some(entry) = entries.iter_mut().find(|e| e.key == placed.key) {
                    entry.heading = placed.heading.map(str::to_owned);
                }
            }
        }
        let mut entries = worktree::narrow(entries, narrowed);
        if self.unnested {
            for entry in &mut entries {
                entry.launched_from = None;
            }
        }
        Arc::new(entries)
    }

    /// The rows of `entries` ungrouped, or their categories: one of the two is empty. `open`: the key of the worktree
    /// open, which shows though what it is in is folded.
    pub fn rows(&self, entries: &[WorktreeEntry], open: Option<&str>) -> (Vec<Row>, Vec<Group>) {
        let grouping = self.shown_grouping();
        if grouping == Grouping::Flat {
            return (worktree::rows(entries, self.folded, open), Vec::new());
        }
        let held = self
            .held
            .and_then(|held| held.categories.as_ref())
            .filter(|(of, _)| *of == grouping)
            .map(|(_, categories)| categories.as_slice());
        let folded = self.folded_groups.get(&grouping).map_or(&[][..], Vec::as_slice);
        let groups = self.groups(grouping, entries, folded, self.folded, open, held);
        (Vec::new(), groups)
    }

    fn groups(
        &self,
        grouping: Grouping,
        entries: &[WorktreeEntry],
        folded: &[String],
        folded_parents: &HashSet<String>,
        open: Option<&str>,
        held: Option<&[grouping::Held]>,
    ) -> Vec<Group> {
        static NONE: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let order = grouping::Order {
            headings: self.headings.unwrap_or_default(),
            categories: self.dragged.categories.get(&grouping).map_or(&[], Vec::as_slice),
            rows: self.dragged.rows.get(&grouping).unwrap_or(&NONE),
            held,
        };
        grouping::groups(grouping, entries, self.several, folded, folded_parents, open, order)
    }

    /// The list as it shows now, to be held so.
    pub fn hold(&self) -> HeldList {
        let order = self.arranged().into_iter().map(|e| e.key).collect();
        let grouping = self.shown_grouping();
        let categories = (grouping != Grouping::Flat).then(|| {
            // Every row, those of folded categories and parents too, for when they unfold.
            let entries = self.entries(&self.narrowed());
            let held = self
                .groups(grouping, &entries, &[], &HashSet::new(), None, None)
                .into_iter()
                .map(|g| grouping::Held {
                    id: g.id,
                    keys: g.rows.iter().map(|r| entries[r.index].key.clone()).collect(),
                })
                .collect();
            (grouping, held)
        });
        HeldList { order, categories }
    }
}

/// What the list shows.
#[derive(Debug, PartialEq)]
pub struct SidebarUiState {
    /// The repositories the list can be narrowed to, and the keys of those it is narrowed to.
    pub repos: Vec<RepoChoice>,
    pub narrowed: HashSet<String>,
    /// What the rows are of ([`Row::index`]).
    pub entries: Arc<Vec<WorktreeEntry>>,
    /// The key of the worktree open, while it is among `entries`.
    pub open: Option<String>,
    /// The grouping shown ([`SidebarInput::shown_grouping`]).
    pub grouping: Grouping,
    /// Whether 「手で決めた状態」 can be picked.
    pub manual_offered: bool,
    /// Whether the order shown is one dragged into.
    pub ordered: bool,
    /// The rows ungrouped; none while they are grouped.
    pub rows: Vec<Row>,
    /// The categories; none while the rows are ungrouped.
    pub groups: Vec<Group>,
}

impl SidebarUiState {
    /// `open`: the key of the worktree whose page or session is open, listed or not.
    pub fn new(input: &SidebarInput, open: Option<String>) -> Self {
        let repos = worktree::repo_choices(input.worktrees);
        let narrowed = worktree::narrowed(&repos, input.picked_repos);
        let entries = input.entries(&narrowed);
        let open = open.filter(|key| entries.iter().any(|e| e.key == *key));
        let (rows, groups) = input.rows(&entries, open.as_deref());
        let grouping = input.shown_grouping();
        Self {
            repos,
            narrowed,
            entries,
            open,
            grouping,
            manual_offered: input.headings.is_some(),
            ordered: input.dragged.has_order(grouping),
            rows,
            groups,
        }
    }

    /// The key of the worktree under (`step` 1) or over (-1) the open one, as the list shows them; the first or the
    /// last while none of them is open. None past the ends (gasho-web's `rowFrom`).
    pub fn worktree_from(&self, step: isize) -> Option<&str> {
        let keys: Vec<&str> = self
            .rows
            .iter()
            .chain(self.groups.iter().flat_map(|group| &group.rows))
            .map(|r| self.entries[r.index].key.as_str())
            .collect();
        let at = self.open.as_deref().and_then(|o| keys.iter().position(|k| *k == o));
        match at {
            Some(at) => at.checked_add_signed(step).and_then(|i| keys.get(i)).copied(),
            None if step > 0 => keys.first().copied(),
            None => keys.last().copied(),
        }
    }
}

/// The names of the repositories `narrowed`, in the menu's order.
fn narrowed_names(repos: &[RepoChoice], narrowed: &HashSet<String>) -> Option<String> {
    let names: Vec<&str> = repos
        .iter()
        .filter(|c| narrowed.contains(&c.key))
        .map(|c| c.name.as_str())
        .collect();
    (!names.is_empty()).then(|| i18n::listed(names))
}

/// The list's title: with the repositories it is narrowed to.
pub fn list_title(repos: &[RepoChoice], narrowed: &HashSet<String>) -> String {
    match narrowed_names(repos, narrowed) {
        Some(names) => i18n::text_with("sidebar-worktrees-of", [("repos", names.into())]),
        None => i18n::text("sidebar-worktrees").into(),
    }
}

/// The groupings offered, in the menu's order (gasho-web's `worktree-groupings.ts`). An older gasho-hub keeps no
/// headings: 「手で決めた状態」 is not offered.
pub fn groupings(manual_offered: bool) -> impl Iterator<Item = Grouping> {
    [Grouping::Flat, Grouping::Repo, Grouping::Status, Grouping::Manual]
        .into_iter()
        .filter(move |grouping| *grouping != Grouping::Manual || manual_offered)
}

pub fn grouping_name(grouping: Grouping) -> Cow<'static, str> {
    i18n::text(match grouping {
        Grouping::Flat => "sidebar-filter-flat",
        Grouping::Repo => "sidebar-filter-by-repo",
        Grouping::Status => "sidebar-filter-by-status",
        Grouping::Manual => "sidebar-filter-by-hand",
    })
}

/// What the button of the menu says of itself: what the list is narrowed to and how it is grouped.
pub fn filter_label(repos: &[RepoChoice], narrowed: &HashSet<String>, grouping: Grouping) -> String {
    let picked = narrowed_names(repos, narrowed)
        .map(|names| i18n::text_with("sidebar-filter-on-repos", [("repos", names.into())]));
    let grouped = (grouping != Grouping::Flat).then(|| {
        i18n::text_with(
            "sidebar-filter-on-grouping",
            [("grouping", grouping_name(grouping).into())],
        )
    });
    match i18n::listed(picked.into_iter().chain(grouped)) {
        states if states.is_empty() => i18n::text("sidebar-filter-button").into(),
        states => i18n::text_with("sidebar-filter-button-on", [("states", states.into())]),
    }
}

/// What the dot of a worktree's row tells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowMark {
    /// One of its sessions has a notification not read yet.
    Bell,
    /// An error stopped one of its sessions, all at rest.
    Failed,
    Status(WorktreeStatus),
}

/// The mark of `entry` (gasho-web's `worktreeDot`): `unread`, one of its sessions has a notification not read; `failed`,
/// an error stopped one of them. The row's badge tells of the error also beside a bell or a session that works.
pub fn row_mark(entry: &WorktreeEntry, unread: bool, failed: bool) -> RowMark {
    match entry.status() {
        _ if unread => RowMark::Bell,
        WorktreeStatus::Idle if failed => RowMark::Failed,
        status => RowMark::Status(status),
    }
}

pub fn failed_badge_tip(failures: &[SidebarFailure]) -> Option<String> {
    if failures.is_empty() {
        return None;
    }
    let line = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut lines = Vec::new();
    for failure in failures.iter().take(3) {
        let name = line(&failure.name);
        let Some(mut reason) = failure.reason.as_deref().map(line).filter(|s| !s.is_empty()) else {
            lines.push(name);
            continue;
        };
        if let Some((end, _)) = reason.char_indices().nth(120) {
            reason.truncate(end);
            reason.push('…');
        }
        lines.push(i18n::text_with(
            "sidebar-failed-tip-reason",
            [("name", name.into()), ("reason", reason.into())],
        ));
    }
    if failures.len() > 3 {
        lines.push(i18n::text_with(
            "sidebar-failed-tip-more",
            [("count", (failures.len() - 3).into())],
        ));
    }
    Some(lines.join("\n"))
}

/// The badge of what an error stopped, by its text's id.
pub const FAILED: &str = "sidebar-state-failed";

/// What a worktree's row tells at its right (gasho-web's `worktreeRow`): that it is removed in the background, that its
/// working server is offline, that one of its sessions, or of those folded under it, waits for an answer, or that an
/// error stopped one of its sessions (`failed`).
pub fn row_badge(
    entry: &WorktreeEntry,
    hidden_waiting: bool,
    failed: bool,
    removing: bool,
) -> Option<Cow<'static, str>> {
    if removing {
        Some(i18n::text("sidebar-worktree-deleting"))
    } else if !entry.connected {
        Some(i18n::text("common-offline"))
    } else if entry.waits() || hidden_waiting {
        Some(i18n::text("sidebar-worktree-waiting"))
    } else if failed {
        Some(i18n::text(FAILED))
    } else {
        None
    }
}

/// The line under a worktree's name: its repository, and its working server while there are `several`. None under the
/// heading of its repository, which tells them.
pub fn row_description(entry: &WorktreeEntry, grouping: Grouping, several: bool) -> Option<String> {
    if grouping == Grouping::Repo {
        return None;
    }
    let description = i18n::in_a_row(
        [entry.repo.as_deref(), several.then_some(entry.machine_name.as_str())]
            .into_iter()
            .flatten(),
    );
    (!description.is_empty()).then_some(description)
}

/// What a worktree's row tells under the pointer: folded to icons (`collapsed`), its name and its `description`; else
/// the branch or the folder of one that has a name (gasho-web's `worktreeOrigin`).
pub fn row_tip(entry: &WorktreeEntry, description: Option<&str>, collapsed: bool) -> Option<String> {
    if !collapsed {
        return entry.name.as_ref().map(|_| entry.origin());
    }
    Some(match description {
        Some(description) => i18n::in_a_row([entry.title(), description]),
        None => entry.title().to_owned(),
    })
}

/// What the heading of `group` tells at its right: folded, how many of its worktrees wait for an answer.
pub fn heading_badge(group: &Group) -> Option<String> {
    (group.folded && group.waiting > 0)
        .then(|| i18n::text_with("sidebar-group-waiting-count", [("count", i18n::plain(group.waiting))]))
}

/// What the icon of the folded `group` tells under the pointer: its title, its description and its badge.
pub fn heading_tip(group: &Group) -> String {
    let badge = heading_badge(group);
    i18n::in_a_row(
        [
            Some(group.title.as_str()),
            Some(group.description.as_str()),
            badge.as_deref(),
        ]
        .into_iter()
        .flatten()
        .filter(|part| !part.is_empty()),
    )
}
