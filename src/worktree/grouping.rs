use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::state::{SessionStatus, WorktreeHeading};

use super::{Row, WorktreeEntry, arrange_by, basename, key, rows_in_order};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Grouping {
    Flat,
    #[default]
    Repo,
    Status,
    /// Under the headings made by hand (gasho-web's 「手で決めた状態」), then 「その他」.
    Manual,
}

impl Grouping {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

pub struct Group {
    pub id: String,
    pub title: String,
    pub description: String,
    pub folded: bool,
    pub rows: Vec<Row>,
}

impl Group {
    fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: String::new(),
            folded: false,
            rows: Vec::new(),
        }
    }
}

/// The category of the worktrees put under no heading, or under one removed since, as gasho-web's.
pub const OTHER: &str = "\u{1f}other";

/// What puts the categories and their rows in order besides the worktrees' own last-used order.
#[derive(Clone, Copy)]
pub struct Order<'a> {
    /// gasho-hub's headings, in their order: the categories of [`Grouping::Manual`].
    pub headings: &'a [WorktreeHeading],
    /// The ids of the categories in the order dragged into (gasho-web's `CategoryPrefs.categories`).
    pub categories: &'a [String],
    /// The keys of the worktrees of each category, by its id, in the order dragged into (kept on this device, as
    /// gasho-web keeps them in each browser).
    pub rows: &'a BTreeMap<String, Vec<String>>,
    /// The categories as they showed when the list was held, with their worktrees: while the pointer is over the list,
    /// each worktree stays in the category it showed in, in the order it showed, as gasho-web's `keepHeld`.
    pub held: Option<&'a [Held]>,
}

/// A category as it showed when the list was held: its id, and the keys of its worktrees in the order they showed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    pub id: String,
    pub keys: Vec<String>,
}

/// Classifies the narrowed list in its last-used order. A child follows its parent across categories.
pub fn groups(
    grouping: Grouping,
    entries: &[WorktreeEntry],
    several: bool,
    folded: &[String],
    folded_parents: &HashSet<String>,
    open: Option<&str>,
    order: Order,
) -> Vec<Group> {
    if entries.is_empty() && grouping != Grouping::Manual {
        return Vec::new();
    }
    let (mut groups, mut category) = match grouping {
        Grouping::Flat => return Vec::new(),
        Grouping::Repo => repo_groups(entries, several),
        Grouping::Status => status_groups(entries),
        Grouping::Manual => manual_groups(entries, order.headings),
    };
    let held = order.held.unwrap_or_default();
    if !held.is_empty() {
        // A worktree that showed stays in the category it showed in, while that is one still.
        let at: HashMap<&str, usize> = groups.iter().enumerate().map(|(i, g)| (g.id.as_str(), i)).collect();
        let was: HashMap<&str, usize> = held
            .iter()
            .filter_map(|c| Some((c, *at.get(c.id.as_str())?)))
            .flat_map(|(c, group)| c.keys.iter().map(move |k| (k.as_str(), group)))
            .collect();
        for (entry, group) in entries.iter().zip(&mut category) {
            if let Some(&was) = was.get(entry.key.as_str()) {
                *group = was;
            }
        }
    }
    for group in &mut groups {
        group.folded = folded.contains(&group.id);
    }
    let mut by_category = vec![Vec::new(); groups.len()];
    for (i, &group) in category.iter().enumerate() {
        by_category[group].push(i);
    }
    // As held, then as dragged into: one that came since comes first.
    for (group, indices) in groups.iter().zip(&mut by_category) {
        for saved in [
            held.iter().find(|c| c.id == group.id).map(|c| &c.keys),
            order.rows.get(&group.id),
        ]
        .into_iter()
        .flatten()
        {
            let keyed = indices.iter().map(|&i| (i, entries[i].key.as_str())).collect();
            *indices = arrange_by(keyed, saved, |&(_, key)| key)
                .into_iter()
                .map(|(i, _)| i)
                .collect();
        }
    }
    let rows = rows_in_order(entries, by_category.into_iter().flatten(), folded_parents, open);
    let mut shown = vec![false; groups.len()];
    for row in rows {
        if let Some(parent) = row.under {
            category[row.index] = category[parent];
        }
        shown[category[row.index]] = true;
        let group = &mut groups[category[row.index]];
        if !group.folded {
            group.rows.push(row);
        } else if open == Some(entries[row.index].key.as_str()) {
            // The open worktree still shows when its category is folded, as in Web.
            group.rows.push(Row {
                index: row.index,
                under: None,
                depth: 0,
                parent: false,
                folded: false,
                hidden_waiting: false,
            });
        }
    }
    if grouping == Grouping::Manual && !shown[groups.len() - 1] {
        // 「その他」 shows only while a worktree is in it, as in Web.
        groups.pop();
    }
    let held: Vec<String> = held.iter().map(|c| c.id.clone()).collect();
    let groups = arrange_by(groups, &held, |g| g.id.as_str());
    arrange_by(groups, order.categories, |g| g.id.as_str())
}

/// A category per heading, in their order, even an empty one (a row can be dropped only in one that shows), then
/// 「その他」.
fn manual_groups(entries: &[WorktreeEntry], headings: &[WorktreeHeading]) -> (Vec<Group>, Vec<usize>) {
    let mut groups: Vec<Group> = headings.iter().map(|h| Group::new(&h.id, &h.title)).collect();
    let other = groups.len();
    groups.push(Group::new(OTHER, "その他"));
    let category = entries
        .iter()
        .map(|entry| {
            entry
                .heading
                .as_deref()
                .and_then(|id| headings.iter().position(|h| h.id == id))
                .unwrap_or(other)
        })
        .collect();
    (groups, category)
}

fn status_groups(entries: &[WorktreeEntry]) -> (Vec<Group>, Vec<usize>) {
    let groups = [
        ("waiting", "確認待ち"),
        ("busy", "作業中"),
        ("idle", "待機中"),
        ("offline", "オフライン"),
        ("none", "セッションなし"),
    ]
    .map(|(id, title)| Group::new(id, title));
    let category = entries
        .iter()
        .map(|entry| {
            if entry.sessions.is_empty() {
                4
            } else if !entry.connected {
                3
            } else if entry.sessions.iter().any(|s| s.status == SessionStatus::Waiting) {
                0
            } else if entry.sessions.iter().any(|s| s.status == SessionStatus::Busy) {
                1
            } else {
                2
            }
        })
        .collect();
    (Vec::from(groups), category)
}

fn repo_groups(entries: &[WorktreeEntry], several: bool) -> (Vec<Group>, Vec<usize>) {
    fn name(entry: &WorktreeEntry) -> Option<&str> {
        entry
            .repo
            .as_deref()
            .filter(|name| !name.is_empty())
            .or_else(|| entry.repo_folder.as_deref().map(basename))
    }
    let mut folders: HashMap<_, HashSet<&str>> = HashMap::new();
    for entry in entries {
        if let Some(folder) = entry.repo_folder.as_deref() {
            folders
                .entry((&entry.machine_id, name(entry)))
                .or_default()
                .insert(folder);
        }
    }
    let mut at = HashMap::new();
    let mut groups = Vec::new();
    let mut details = Vec::new();
    let mut category = Vec::with_capacity(entries.len());
    for entry in entries {
        let title = name(entry);
        let folder = entry.repo_folder.as_deref().or_else(|| {
            let matches = folders.get(&(&entry.machine_id, title))?;
            if matches.len() == 1 {
                matches.iter().copied().next()
            } else {
                None
            }
        });
        let id = match (folder, title) {
            (Some(folder), _) => key(&entry.machine_id, folder),
            (None, Some(title)) => key(&entry.machine_id, &format!("\u{1f}name\u{1f}{title}")),
            (None, None) => key(&entry.machine_id, "\u{1f}outside"),
        };
        let group = *at.entry(id.clone()).or_insert_with(|| {
            let i = groups.len();
            details.push((entry, folder, title));
            groups.push(Group::new(id, title.unwrap_or("リポジトリの外")));
            i
        });
        category.push(group);
    }
    let mut names = HashMap::new();
    for &(entry, _, title) in &details {
        if let Some(title) = title {
            *names.entry((&entry.machine_id, title)).or_insert(0) += 1;
        }
    }
    for (group, (entry, folder, title)) in groups.iter_mut().zip(details) {
        let same_name = title.is_some_and(|title| names[&(&entry.machine_id, title)] > 1);
        group.description = [
            same_name.then(|| folder.unwrap_or("フォルダー不明")),
            several.then_some(entry.machine_name.as_str()),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ");
    }
    (groups, category)
}
