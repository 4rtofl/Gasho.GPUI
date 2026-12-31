// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::i18n;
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

#[derive(Debug, PartialEq)]
pub struct Group {
    pub id: String,
    pub title: String,
    pub description: String,
    /// What its heading tells under the pointer (gasho-web's `hint`); empty for none.
    pub hint: String,
    /// The key of the worktree its 「＋」 starts a session in (gasho-web's `launch`).
    pub launch: Option<String>,
    /// The working server's id and the folder of the repository it stands for, which its heading's menu takes off.
    pub repo: Option<(String, String)>,
    pub folded: bool,
    /// How many of its worktrees wait for an answer, those nested under another too, which its heading tells while
    /// it is folded.
    pub waiting: usize,
    pub rows: Vec<Row>,
}

impl Group {
    fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: String::new(),
            hint: String::new(),
            launch: None,
            repo: None,
            folded: false,
            waiting: 0,
            rows: Vec::new(),
        }
    }

    fn hinted(mut self, hint: impl Into<String>) -> Self {
        self.hint = hint.into();
        self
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
    // A row nested under a folded one still counts in its category.
    let listed = by_category.into_iter().flatten();
    let rows = rows_in_order(entries, listed, folded_parents, open, |i, parent| {
        if let Some(parent) = parent {
            category[i] = category[parent];
        }
        if entries[i].waits() {
            groups[category[i]].waiting += 1;
        }
    });
    let mut shown = vec![false; groups.len()];
    for row in rows {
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
    groups.push(Group::new(OTHER, i18n::text("sidebar-group-other")));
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
    // gasho-web's `grouping-status.ts`.
    let groups = [
        ("waiting", "sidebar-group-waiting", "sidebar-group-waiting-tip"),
        ("busy", "sidebar-group-busy", "sidebar-group-busy-tip"),
        ("idle", "sidebar-group-idle", "sidebar-group-idle-tip"),
        ("offline", "common-offline", "sidebar-group-offline-tip"),
        ("none", "sidebar-group-none", "sidebar-group-none-tip"),
    ]
    .map(|(id, title, hint)| Group::new(id, i18n::text(title)).hinted(i18n::text(hint)));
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
            let title = title.map_or_else(|| i18n::text("sidebar-group-outside"), Cow::Borrowed);
            groups.push(Group::new(id, title));
            i
        });
        category.push(group);
    }
    // Headings of the same name on a working server (a fork and its upstream in two clones) tell the folder they are in.
    let mut same_name: HashMap<_, Vec<usize>> = HashMap::new();
    for (i, &(entry, _, title)) in details.iter().enumerate() {
        if let Some(title) = title {
            same_name.entry((&entry.machine_id, title)).or_default().push(i);
        }
    }
    let mut wheres: HashMap<usize, String> = HashMap::new();
    for of_name in same_name.values().filter(|of_name| of_name.len() > 1) {
        let with_folder: Vec<usize> = of_name.iter().copied().filter(|&i| details[i].1.is_some()).collect();
        let labels = folder_labels(&with_folder.iter().map(|&i| details[i].1.unwrap()).collect::<Vec<_>>());
        wheres.extend(with_folder.into_iter().zip(labels));
        for &i in of_name {
            wheres
                .entry(i)
                .or_insert_with(|| i18n::text("sidebar-group-folder-unknown").into());
        }
    }
    for (i, (group, &(entry, folder, title))) in groups.iter_mut().zip(&details).enumerate() {
        // The folder goes before the server's name: on a phone, only the start of the description shows.
        group.description = i18n::in_a_row(
            [wheres.remove(&i), several.then(|| entry.machine_name.clone())]
                .into_iter()
                .flatten(),
        );
        group.hint = match (folder, title) {
            (Some(folder), _) => i18n::in_a_row([entry.machine_name.as_str(), folder]),
            (None, Some(title)) => i18n::in_a_row([entry.machine_name.as_str(), title]),
            (None, None) => i18n::text_with(
                "sidebar-group-outside-tip",
                [("machine", entry.machine_name.as_str().into())],
            ),
        };
        if title.is_some() || folder.is_some() {
            // 「＋」 starts in the repository's main worktree; without it here, in the one used last.
            let mut of_group = category.iter().zip(entries).filter(|&(&c, _)| c == i).map(|(_, e)| e);
            let first = of_group.clone().next();
            group.launch = of_group
                .find(|e| Some(e.path.as_str()) == folder)
                .or(first)
                .map(|e| e.key.clone());
        }
        group.repo = folder.map(|folder| (entry.machine_id.clone(), folder.to_owned()));
    }
    (groups, category)
}

/// For folders of the same name, where each is: the end of the path of the folder it is in, as far up as it takes to
/// tell them apart; when two are in one folder, the end of its own path (gasho-web's `folderLabels`).
fn folder_labels(folders: &[&str]) -> Vec<String> {
    let paths: Vec<Vec<&str>> = folders
        .iter()
        .map(|f| f.split('/').filter(|p| !p.is_empty()).collect())
        .collect();
    let parents: Vec<&[&str]> = paths.iter().map(|p| &p[..p.len().saturating_sub(1)]).collect();
    let distinct = parents.iter().map(|p| p.join("/")).collect::<HashSet<_>>().len() == parents.len();
    let by: Vec<&[&str]> = if distinct {
        parents
    } else {
        paths.iter().map(Vec::as_slice).collect()
    };
    let whole: Vec<String> = by.iter().map(|p| format!("/{}", p.join("/"))).collect();
    shorten(&path_ends(&by), &whole)
}

/// The ends of the paths, as far up as it takes to tell them apart; at the top, the whole path.
fn path_ends(paths: &[&[&str]]) -> Vec<String> {
    for n in 1.. {
        let labels: Vec<String> = paths
            .iter()
            .map(|p| {
                if n >= p.len() {
                    format!("/{}", p.join("/"))
                } else {
                    format!("…/{}", p[p.len() - n..].join("/"))
                }
            })
            .collect();
        if labels.iter().collect::<HashSet<_>>().len() == labels.len() || paths.iter().all(|p| n >= p.len()) {
            return labels;
        }
    }
    unreachable!()
}

/// Whether a word starts at `k` of `s`: at a mark, where small letters turn to a capital, or letters to digits and back.
fn word_start(s: &[char], k: usize) -> bool {
    let c = s[k];
    if !c.is_alphanumeric() {
        return true;
    }
    let Some(&b) = k.checked_sub(1).and_then(|k| s.get(k)) else {
        return false;
    };
    if !b.is_alphanumeric() {
        return false;
    }
    (c.is_uppercase() && b.is_lowercase()) || c.is_numeric() != b.is_numeric()
}

/// The labels without the start they share with another, from the word where they differ (gasho-web's `shorten`).
fn shorten(labels: &[String], paths: &[String]) -> Vec<String> {
    let chars: Vec<Vec<char>> = labels.iter().map(|l| l.chars().collect()).collect();
    chars
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let same = chars
                .iter()
                .enumerate()
                .filter(|&(j, _)| j != i)
                .map(|(_, m)| l.iter().zip(m).take_while(|(a, b)| a == b).count())
                .max()
                .unwrap_or(0);
            if same >= l.len() {
                return labels[i].clone();
            }
            let mut k = same;
            while k > 1 && !word_start(l, k) {
                k -= 1;
            }
            let rest: String = l[k..].iter().collect();
            if k > 1 && !paths.iter().enumerate().any(|(j, p)| j != i && p.ends_with(&rest)) {
                format!("…{rest}")
            } else {
                labels[i].clone()
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::folder_labels;

    // gasho-web's `folderLabels`, with the examples it is written with.
    #[test]
    fn folders_of_the_same_name_are_told_by_as_little_of_their_path_as_it_takes() {
        assert_eq!(
            folder_labels(&["/u/Project/GashoPlugins", "/u/Project/GashoPlugins/GashoPlugins"]),
            ["…/Project", "…/GashoPlugins"]
        );
        // Side by side in one folder: by the end of their own path, from the word where they differ.
        assert_eq!(
            folder_labels(&["/u/repos/Gasho", "/u/repos/Gasho-fork"]),
            ["…/Gasho", "…-fork"]
        );
        assert_eq!(folder_labels(&["/r/app", "/other/app"]), ["/r", "/other"]);
    }
}
