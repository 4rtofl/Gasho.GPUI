use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::state::SessionStatus;

use super::{Row, WorktreeEntry, basename, key, rows_in_order};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Grouping {
    Flat,
    #[default]
    Repo,
    Status,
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

/// Classifies the narrowed list in its last-used order. A child follows its parent across categories.
pub fn groups(
    grouping: Grouping,
    entries: &[WorktreeEntry],
    several: bool,
    folded: &[String],
    folded_parents: &HashSet<String>,
    open: Option<&str>,
) -> Vec<Group> {
    if entries.is_empty() {
        return Vec::new();
    }
    let (mut groups, mut category) = match grouping {
        Grouping::Flat => return Vec::new(),
        Grouping::Repo => repo_groups(entries, several),
        Grouping::Status => status_groups(entries),
    };
    for group in &mut groups {
        group.folded = folded.contains(&group.id);
    }
    let mut by_category = vec![Vec::new(); groups.len()];
    for (i, &group) in category.iter().enumerate() {
        by_category[group].push(i);
    }
    let rows = rows_in_order(entries, by_category.into_iter().flatten(), folded_parents, open);
    for row in rows {
        if let Some(parent) = row.under {
            category[row.index] = category[parent];
        }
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
    groups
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
