// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The worktrees and their categories put in another order by dragging them (gasho-web's `SortableItems`,
//! `SortableGroups` and `MovableGroupItems`) or with Alt+↑↓, and the list held in the order it shows while the pointer
//! is over it, or the drawer is open (gasho-web's `holdList`).

use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::{Hash, Hasher};

use gasho_gpui::state::ClientToHub;
use gasho_gpui::worktree::grouping::{self, Group, Grouping};
use gasho_gpui::worktree::{self, Row};
use gpui::{App, Context, KeyDownEvent, Pixels, Point, Window};

use super::super::key_bindings::KeyBindings;
use super::super::sortable::{Dropped, moved, previewed};
use super::super::{Placing, Refused, Root, Screen, trial};
use super::List;

/// A list of the sidebar whose items are dragged into another order.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(in crate::ui) enum SortList {
    /// The worktrees, ungrouped: each row at the top, with those nested under it.
    Worktrees,
    /// The categories, by their headings.
    Groups,
    /// The rows at the top of the category with this id.
    Rows(String),
    /// The rows of all the categories of 「手で決めた状態」 as one list, with the headings fixed in it: a row dragged
    /// past a heading goes under it.
    Moving,
}

impl SortList {
    /// The places at the top of the list an item cannot go to: above the first heading of [`Self::Moving`].
    fn first(&self) -> usize {
        usize::from(*self == Self::Moving)
    }
}

/// A heading's place among the rows of [`SortList::Moving`].
const HEADING: &str = "\u{1e}heading\u{1e}";

/// The id of the heading of the category `id` in [`SortList::Moving`].
pub(in crate::ui) fn heading_id(id: &str) -> String {
    format!("{HEADING}{id}")
}

fn heading_of(id: &str) -> Option<&str> {
    id.strip_prefix(HEADING)
}

/// Saved orders of the rows of at most this many categories of a grouping: those of categories gone go first.
const MAX_SAVED_CATEGORIES: usize = 100;

/// The list as it showed when it was held: it stays so until it is let go.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::ui) struct Held {
    /// The keys of all the worktrees, ungrouped, in the order they showed.
    pub(in crate::ui) order: Vec<String>,
    /// The categories of the grouping shown, with their worktrees.
    pub(in crate::ui) categories: Option<(Grouping, Vec<grouping::Held>)>,
}

/// `rows` in blocks: each row at the top with those nested under it, which are dragged with it.
fn blocks(rows: &[Row]) -> Vec<&[Row]> {
    let mut out = Vec::new();
    let mut start = 0;
    for i in 1..=rows.len() {
        if i == rows.len() || rows[i].depth == 0 {
            out.push(&rows[start..i]);
            start = i;
        }
    }
    out
}

/// What the list shows, as an item dragged has put it.
pub(super) struct Shown<'a> {
    /// The rows ungrouped, in blocks.
    pub(super) rows: Vec<&'a [Row]>,
    /// The categories, each with its rows in blocks.
    pub(super) groups: Vec<(&'a Group, Vec<&'a [Row]>)>,
    /// Changes as the order of what shows does: what is laid out elsewhere then slides there.
    pub(super) generation: u64,
}

impl<'a> List<'a> {
    fn key(&self, block: &[Row]) -> &'a str {
        self.entries[block[0].index].key.as_str()
    }

    /// The ids of the items of `list`, as the list shows them while nothing is dragged.
    pub(super) fn sort_ids(&self, list: &SortList) -> Vec<String> {
        let keys = |rows: &[Row]| -> Vec<String> { blocks(rows).iter().map(|b| self.key(b).to_owned()).collect() };
        match list {
            SortList::Worktrees => keys(self.rows),
            SortList::Groups => self.groups.iter().map(|g| g.id.clone()).collect(),
            SortList::Rows(id) => self
                .groups
                .iter()
                .find(|g| g.id == *id)
                .map_or_else(Vec::new, |g| keys(&g.rows)),
            SortList::Moving => self
                .groups
                .iter()
                .flat_map(|g| std::iter::once(heading_id(&g.id)).chain(keys(&g.rows)))
                .collect(),
        }
    }

    /// What it shows, the items dragged in the order `order` gives them (gasho-web's `useSortable`).
    pub(super) fn shown<'o>(&self, order: impl Fn(&SortList) -> Option<&'o [String]>) -> Shown<'a> {
        let arrange = |blocks: Vec<&'a [Row]>, preview: Option<&[String]>| -> Vec<&'a [Row]> {
            let Some(preview) = preview else {
                return blocks;
            };
            let ids: Vec<String> = blocks.iter().map(|b| self.key(b).to_owned()).collect();
            let by: HashMap<&str, &'a [Row]> = blocks.iter().map(|&b| (self.key(b), b)).collect();
            previewed(&ids, preview)
                .iter()
                .filter_map(|k| by.get(k.as_str()).copied())
                .collect()
        };
        let rows = arrange(blocks(self.rows), order(&SortList::Worktrees));
        let mut groups: Vec<(&'a Group, Vec<&'a [Row]>)> = self
            .groups
            .iter()
            .map(|g| (g, arrange(blocks(&g.rows), order(&SortList::Rows(g.id.clone())))))
            .collect();
        if let Some(preview) = order(&SortList::Groups) {
            let ids: Vec<String> = groups.iter().map(|(g, _)| g.id.clone()).collect();
            let mut by: HashMap<&str, (&'a Group, Vec<&'a [Row]>)> =
                groups.into_iter().map(|(g, rows)| (g.id.as_str(), (g, rows))).collect();
            groups = previewed(&ids, preview)
                .iter()
                .filter_map(|id| by.remove(id.as_str()))
                .collect();
        }
        if let Some(preview) = order(&SortList::Moving) {
            let by: HashMap<&str, (usize, &'a [Row])> = groups
                .iter()
                .enumerate()
                .flat_map(|(i, (_, rows))| rows.iter().map(move |&b| (self.key(b), (i, b))))
                .collect();
            let mut under: Vec<Vec<&'a [Row]>> = vec![Vec::new(); groups.len()];
            let mut current = None;
            for id in previewed(&self.sort_ids(&SortList::Moving), preview) {
                if let Some(heading) = heading_of(&id) {
                    current = groups.iter().position(|(g, _)| g.id == heading);
                } else if let Some(&(home, block)) = by.get(id.as_str()) {
                    under[current.unwrap_or(home)].push(block);
                }
            }
            for ((_, rows), under) in groups.iter_mut().zip(under) {
                *rows = under;
            }
        }
        let mut hasher = DefaultHasher::new();
        for block in &rows {
            self.key(block).hash(&mut hasher);
        }
        for (group, rows) in &groups {
            (&group.id, group.folded, rows.len()).hash(&mut hasher);
            for block in rows {
                (self.key(block), block.len()).hash(&mut hasher);
            }
        }
        Shown {
            rows,
            groups,
            generation: hasher.finish(),
        }
    }
}

/// The ids of the categories after a drop in [`SortList::Moving`], with the keys of their rows, by heading (gasho-web's
/// `itemsByGroup`): a row before the first heading stays in its own, `home`.
pub(super) fn items_by_group(order: &[String], home: impl Fn(&str) -> Option<String>) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    let mut current: Option<usize> = None;
    for id in order {
        if let Some(heading) = heading_of(id) {
            current = Some(out.len());
            out.push((heading.to_owned(), Vec::new()));
            continue;
        }
        let Some(group) = current.map(|i| out[i].0.clone()).or_else(|| home(id)) else {
            continue;
        };
        match out.iter_mut().find(|(g, _)| *g == group) {
            Some((_, keys)) => keys.push(id.clone()),
            None => out.push((group, vec![id.clone()])),
        }
    }
    out
}

/// What a drop in [`SortList::Moving`] did (gasho-web's `GroupDrop`).
#[derive(Debug, PartialEq)]
pub(super) enum GroupDrop {
    /// The row `key` went from the category `from` to `to`, whose rows are then `keys`.
    Move {
        key: String,
        from: String,
        to: String,
        keys: Vec<String>,
    },
    /// The rows of the category `group` went into the order `keys`.
    Reorder { group: String, keys: Vec<String> },
}

/// `before`: the categories with their rows before the drop; `after`: after it ([`items_by_group`]).
pub(super) fn group_drop(before: &[(String, Vec<String>)], after: &[(String, Vec<String>)]) -> Option<GroupDrop> {
    let home: HashMap<&str, &str> = before
        .iter()
        .flat_map(|(g, keys)| keys.iter().map(move |k| (k.as_str(), g.as_str())))
        .collect();
    let keys_of = |id: &str| {
        after
            .iter()
            .find(|(g, _)| g == id)
            .map_or(&[][..], |(_, keys)| keys.as_slice())
    };
    for (group, _) in before {
        let keys = keys_of(group);
        if let Some(came) = keys.iter().find(|k| home.get(k.as_str()).is_some_and(|h| h != group)) {
            return Some(GroupDrop::Move {
                key: came.clone(),
                from: home[came.as_str()].to_owned(),
                to: group.clone(),
                keys: keys.to_vec(),
            });
        }
    }
    before
        .iter()
        .find(|(group, keys)| keys_of(group) != keys.as_slice())
        .map(|(group, _)| GroupDrop::Reorder {
            group: group.clone(),
            keys: keys_of(group).to_vec(),
        })
}

/// The rows that the row `key` dropped in another category takes there (gasho-web's `movesOfDrop`): itself, or, when it
/// is one of the rows `selected` (several, in the order they show), those of them that show in other categories too,
/// where it was dropped. `keys`: the rows of that category once it is dropped; `category_of`: the category a row shows
/// in. The rows of the category then, and each row moved with the category it comes from.
fn moves_of_drop(
    key: &str,
    from: &str,
    keys: &[String],
    selected: &[String],
    category_of: impl Fn(&str) -> Option<String>,
) -> (Vec<String>, Vec<(String, String)>) {
    let moving: Vec<String> = if selected.len() > 1 && selected.iter().any(|k| k == key) {
        selected
            .iter()
            .filter(|k| *k == key || (!keys.contains(k) && category_of(k).is_some()))
            .cloned()
            .collect()
    } else {
        vec![key.to_owned()]
    };
    let keys = keys
        .iter()
        .flat_map(|k| if k == key { moving.clone() } else { vec![k.clone()] })
        .collect();
    let moves = moving
        .into_iter()
        .map(|k| {
            let from = if k == key {
                from.to_owned()
            } else {
                category_of(&k).unwrap_or_default()
            };
            (k, from)
        })
        .collect();
    (keys, moves)
}

/// `saved` once the rows of the category `id` were put in the order `keys` (gasho-web's `withSessionOrder`): those of at
/// most [`MAX_SAVED_CATEGORIES`] categories are kept, those of categories not among `current` going first.
pub(super) fn with_rows(saved: &mut BTreeMap<String, Vec<String>>, id: &str, keys: Vec<String>, current: &[String]) {
    let kept = worktree::remember_order(keys, saved.get(id).map_or(&[][..], Vec::as_slice));
    saved.insert(id.to_owned(), kept);
    while saved.len() > MAX_SAVED_CATEGORIES {
        let drop = saved
            .keys()
            .find(|k| *k != id && !current.contains(k))
            .or_else(|| saved.keys().find(|k| *k != id))
            .cloned();
        match drop {
            Some(drop) => saved.remove(&drop),
            None => break,
        };
    }
}

/// `held` with the worktree `key` in the category `to`, at `index` there (gasho-web's `moveHeldWorktree`).
fn move_held(held: &mut [grouping::Held], key: &str, to: &str, index: usize) {
    for category in held.iter_mut() {
        category.keys.retain(|k| k != key);
    }
    if let Some(category) = held.iter_mut().find(|c| c.id == to) {
        let at = index.min(category.keys.len());
        category.keys.insert(at, key.to_owned());
    }
}

impl Root {
    /// The ids of the items of `list` as the sidebar shows them while nothing is dragged.
    fn sort_ids(&self, list: &SortList, cx: &App) -> Vec<String> {
        if let Some(ids) = trial::plugin_list_ids(self, list, cx) {
            return ids;
        }
        let Screen::Connected(live) = &self.screen else {
            return Vec::new();
        };
        let lists = self.lists(live, cx);
        self.shown_list(live, &lists, cx).sort_ids(list)
    }

    /// The mouse pressed the item `id` of `list` at `at`: it is dragged once the pointer moves, and Alt+↑↓ moves it.
    pub(in crate::ui) fn press_sorted(&mut self, list: SortList, id: &str, at: Point<Pixels>, cx: &mut Context<Self>) {
        let ids = self.sort_ids(&list, cx);
        let first = list.first();
        self.update_sidebar(cx, |sidebar| {
            sidebar.sort.press(list.clone(), id, ids, first, at);
            sidebar.focused = Some((list, id.to_owned()));
        });
    }

    /// The pointer moved to `at`, the button held.
    pub(in crate::ui) fn drag_sorted(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        self.sidebar_view.update(cx, |sidebar, cx| {
            let dragging = sidebar.sort.dragging();
            if sidebar.sort.pointer(at) {
                if !dragging {
                    // No row is under the mouse while one is dragged, nor a tooltip, as gasho-web's.
                    sidebar.tip.go();
                }
                cx.notify();
            }
        });
    }

    /// The button was let go: the order dragged into is kept.
    pub(in crate::ui) fn release_sorted(&mut self, cx: &mut Context<Self>) {
        if let Some(dropped) = self.update_sidebar(cx, |sidebar| sidebar.sort.release()) {
            self.drop_sorted(dropped, cx);
            self.sidebar_shows(cx);
        }
        self.update_sidebar(cx, |sidebar| sidebar.sort.clicked());
    }

    /// Esc while an item is dragged: the order goes back. Whether one was, as Esc then does nothing else.
    pub(in crate::ui) fn cancel_sorted(&mut self, cx: &mut Context<Self>) -> bool {
        let cancelled = self.update_sidebar(cx, |sidebar| sidebar.sort.cancel());
        if cancelled {
            self.sidebar_shows(cx);
        }
        cancelled
    }

    /// Before the list is drawn: it is held while the pointer is over it or the drawer is open, and the item dragged
    /// follows the pointer again.
    pub(in crate::ui) fn sorting_frame(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let over = self.sidebar_view.read(cx).over_list || (self.sidebar.narrow && self.sidebar.drawer);
        self.hold_list(over, cx);
        let now = cx.background_executor().now();
        let moving = self.update_sidebar(cx, |sidebar| {
            let moving = sidebar.sort.frame(now);
            sidebar.sort.drawing();
            moving
        });
        if moving {
            window.request_animation_frame();
        }
    }

    /// The list is not drawn (the settings' categories take its place, or the drawer closed): the pointer is over it
    /// no longer, and it is let go.
    pub(in crate::ui) fn list_gone(&mut self, cx: &mut Context<Self>) {
        self.update_sidebar(cx, |sidebar| sidebar.over_list = false);
        self.hold_list(false, cx);
    }

    /// Alt+↑↓: the row or heading pressed last goes one place up (-1) or down (1), as gasho-web's `moveTo`. Whether
    /// there is one.
    pub(in crate::ui) fn step_sorted(&mut self, step: isize, cx: &mut Context<Self>) -> bool {
        let Some((list, id)) = self.sidebar_view.read(cx).focused.clone() else {
            return false;
        };
        if self.sidebar_view.read(cx).sort.dragging() {
            return true;
        }
        let ids = self.sort_ids(&list, cx);
        let Some(from) = ids.iter().position(|i| *i == id) else {
            return false;
        };
        let to = from.saturating_add_signed(step).clamp(list.first(), ids.len() - 1);
        if to != from {
            self.reorder(list, moved(&ids, from, to), cx);
        }
        true
    }

    /// Alt+↑↓ with the focus on the item `id` of `list`: it goes one place up or down, whichever was pressed last.
    pub(super) fn sort_focused(&mut self, event: &KeyDownEvent, list: &SortList, id: &str, cx: &mut Context<Self>) {
        let Some(step) = KeyBindings::of(cx).sort_step(&event.keystroke) else {
            return;
        };
        let focused = Some((list.clone(), id.to_owned()));
        let pressed = self.update_sidebar(cx, |sidebar| std::mem::replace(&mut sidebar.focused, focused));
        self.step_sorted(step, cx);
        self.update_sidebar(cx, |sidebar| sidebar.focused = pressed);
        cx.stop_propagation();
    }

    fn drop_sorted(&mut self, dropped: Dropped<SortList>, cx: &mut Context<Self>) {
        if let Some(next) = dropped.next(&self.sort_ids(&dropped.list, cx)) {
            self.reorder(dropped.list, next, cx);
        }
    }

    /// Puts the items of `list` in the order `next`.
    pub(super) fn reorder(&mut self, list: SortList, next: Vec<String>, cx: &mut Context<Self>) {
        let Some(next) = trial::reorder_plugin_list(self, &list, next, cx) else {
            return;
        };
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let grouping = self.shown_grouping(live, cx);
        let current: Vec<String> = self.sort_ids(&SortList::Groups, cx);
        match list {
            SortList::Worktrees => {
                let all: Vec<String> = self.arranged(live, cx).into_iter().map(|e| e.key).collect();
                let order = worktree::reorder_shown(&all, &next);
                let mut sidebar = self.sidebar_view.as_mut(cx);
                sidebar.order = worktree::remember_order(order, &sidebar.order);
            }
            SortList::Groups => {
                let mut sidebar = self.sidebar_view.as_mut(cx);
                let saved = sidebar.group_order.entry(grouping).or_default();
                *saved = worktree::remember_order(next, saved);
            }
            SortList::Rows(group) => {
                with_rows(
                    self.sidebar_view.as_mut(cx).row_order.entry(grouping).or_default(),
                    &group,
                    next,
                    &current,
                );
            }
            SortList::Moving => {
                let before: Vec<(String, Vec<String>)> = {
                    let lists = self.lists(live, cx);
                    let shown = self.shown_list(live, &lists, cx);
                    shown
                        .groups
                        .iter()
                        .map(|g| (g.id.clone(), shown.sort_ids(&SortList::Rows(g.id.clone()))))
                        .collect()
                };
                let home = |key: &str| {
                    before
                        .iter()
                        .find(|(_, keys)| keys.iter().any(|k| k == key))
                        .map(|(g, _)| g.clone())
                };
                match group_drop(&before, &items_by_group(&next, home)) {
                    Some(GroupDrop::Move { key, from, to, keys }) => self.place_rows(&key, &from, &to, &keys, cx),
                    Some(GroupDrop::Reorder { group, keys }) => {
                        with_rows(
                            self.sidebar_view.as_mut(cx).row_order.entry(grouping).or_default(),
                            &group,
                            keys,
                            &current,
                        );
                    }
                    None => {}
                }
            }
        }
        self.keep_sidebar(cx);
    }

    /// The row `key` dropped from the category `from` in `to` of 「手で決めた状態」, whose rows are then `keys`: it goes
    /// there, with the rows selected together with it (gasho-web's `moveRow`). They show there at once, and gasho-hub
    /// is told to put each under that heading (`worktree.place`), the same for every client.
    fn place_rows(&mut self, key: &str, from: &str, to: &str, keys: &[String], cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        // The categories with their rows, as they show before the drop.
        let before: Vec<(String, Vec<String>)> = {
            let lists = self.lists(live, cx);
            let list = self.shown_list(live, &lists, cx);
            let keys = |g: &Group| g.rows.iter().map(|r| list.entries[r.index].key.clone()).collect();
            list.groups.iter().map(|g| (g.id.clone(), keys(g))).collect()
        };
        let selected: Vec<String> = before
            .iter()
            .flat_map(|(_, rows)| rows)
            .filter(|k| self.sidebar_view.read(cx).selection.contains(*k))
            .cloned()
            .collect();
        let (keys, moves) = moves_of_drop(key, from, keys, &selected, |k| {
            let home = before.iter().find(|(_, rows)| rows.iter().any(|row| row == k));
            home.map(|(category, _)| category.clone())
        });
        let entries = live.machines.list.worktrees().to_vec();
        let current = self.sort_ids(&SortList::Groups, cx);
        let mut sidebar = self.sidebar_view.as_mut(cx);
        with_rows(
            sidebar.row_order.entry(Grouping::Manual).or_default(),
            to,
            keys.clone(),
            &current,
        );
        sidebar.move_error = None;
        if sidebar.placing.is_empty() {
            // Of a drop whose other answers were left with the sign-out.
            sidebar.refused.clear();
        }
        sidebar.drops += 1;
        let this_drop = sidebar.drops;
        drop(sidebar);
        let heading = (to != grouping::OTHER).then(|| to.to_owned());
        for (at, (moved, from)) in moves.into_iter().enumerate() {
            let of_drop = (this_drop, at);
            let Some(entry) = entries.iter().find(|e| e.key == moved) else {
                continue;
            };
            let request_id = self.request_id();
            let Screen::Connected(live) = &self.screen else {
                return;
            };
            let sent = live.send(&ClientToHub::WorktreePlace {
                request_id: request_id.clone(),
                machine: entry.machine_id.clone(),
                path: entry.path.clone(),
                heading: heading.clone(),
            });
            if let Err(e) = sent {
                self.sidebar_view.as_mut(cx).refused.push(Refused {
                    key: moved,
                    reason: e.to_string(),
                    drop: of_drop,
                });
                continue;
            }
            let mut sidebar = self.sidebar_view.as_mut(cx);
            if let Some((_, held)) = sidebar.held.as_mut().and_then(|h| h.categories.as_mut()) {
                let index = keys.iter().position(|k| *k == moved).unwrap_or(0);
                move_held(held, &moved, to, index);
            }
            sidebar.placing.retain(|p| p.key != moved);
            let before = before.iter().find(|(category, _)| *category == from);
            sidebar.placing.push(Placing {
                request_id,
                key: moved,
                heading: heading.clone(),
                before: before.map(|(_, rows)| rows.clone()).unwrap_or_default(),
                from,
                drop: of_drop,
            });
        }
        self.tell_refused(cx);
    }

    /// gasho-hub refused to put the row of `placing` under its heading: while the list is held, it goes back where it was
    /// in the category it came from.
    pub(in crate::ui) fn unplace_held(&mut self, placing: &Placing, cx: &mut Context<Self>) {
        let mut sidebar = self.sidebar_view.as_mut(cx);
        let held = sidebar.held.as_mut().and_then(|h| h.categories.as_mut());
        for category in held.into_iter().flat_map(|(_, held)| held) {
            if category.id == placing.from {
                category.keys = worktree::put_back(&category.keys, &placing.key, &placing.before);
            } else {
                category.keys.retain(|k| *k != placing.key);
            }
        }
    }

    /// Tells of the rows refused of each drop whose rows are all answered, together (gasho-web's `moveRow`).
    pub(in crate::ui) fn tell_refused(&mut self, cx: &mut Context<Self>) {
        let mut told = self.update_sidebar(cx, |sidebar| {
            let placing = &sidebar.placing;
            let (waiting, told): (Vec<Refused>, Vec<Refused>) = std::mem::take(&mut sidebar.refused)
                .into_iter()
                .partition(|r| placing.iter().any(|p| p.drop.0 == r.drop.0));
            sidebar.refused = waiting;
            told
        });
        if !told.is_empty() {
            told.sort_by_key(|r| r.drop);
            self.show_move_error(&told, cx);
        }
    }

    /// The press on an item in the drawer is that item's alone, and does not pull the drawer (gasho-web's
    /// `stopPropagation`).
    pub(super) fn keep_from_drawer(&self, cx: &mut Context<Self>) {
        if self.sidebar.narrow {
            cx.stop_propagation();
        }
    }

    /// The pointer came over the list or left it, or the drawer opened or closed: the order it shows stays meanwhile,
    /// and is the latest once it is let go. The time a worktree was used last changes as Claude works, and its row
    /// would move away from under the pointer; in a grouping, its category changes too.
    pub(super) fn hold_list(&mut self, on: bool, cx: &mut Context<Self>) {
        trial::hold_plugin_list(self, on, cx);
        if on == self.sidebar_view.read(cx).held.is_some() {
            return;
        }
        let held = if on { self.held_now(cx) } else { None };
        self.update_sidebar(cx, |sidebar| sidebar.held = held);
    }

    fn held_now(&self, cx: &App) -> Option<Held> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        let order = self.arranged(live, cx).into_iter().map(|e| e.key).collect();
        let grouping = self.shown_grouping(live, cx);
        let categories = (grouping != Grouping::Flat).then(|| {
            // Every row, those of folded categories and parents too, for when they unfold.
            let entries = self.sidebar_entries(live, &self.narrowed(live, cx), cx);
            let groups = grouping::groups(
                grouping,
                &entries,
                live.machines.list.len() > 1,
                &[],
                &HashSet::new(),
                None,
                self.order_of(live, grouping, None, cx),
            );
            let held = groups
                .into_iter()
                .map(|g| grouping::Held {
                    id: g.id,
                    keys: g.rows.iter().map(|r| entries[r.index].key.clone()).collect(),
                })
                .collect();
            (grouping, held)
        });
        Some(Held { order, categories })
    }

    /// Whether the order shown is one dragged into: 「最後に使った順に戻す」 then shows.
    pub(in crate::ui) fn has_order(&self, grouping: Grouping, cx: &App) -> bool {
        match grouping {
            Grouping::Flat => !self.sidebar_view.read(cx).order.is_empty(),
            grouping => {
                self.sidebar_view
                    .read(cx)
                    .group_order
                    .get(&grouping)
                    .is_some_and(|o| !o.is_empty())
                    || self
                        .sidebar_view
                        .read(cx)
                        .row_order
                        .get(&grouping)
                        .is_some_and(|o| !o.is_empty())
            }
        }
    }

    /// 「最後に使った順に戻す」: the orders dragged into of the grouping shown go; the folded categories stay. Held, the
    /// list shows the order of the last use at once, and holds that.
    pub(in crate::ui) fn reset_order(&mut self, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let grouping = self.shown_grouping(live, cx);
        let mut sidebar = self.sidebar_view.as_mut(cx);
        match grouping {
            Grouping::Flat => sidebar.order.clear(),
            grouping => {
                sidebar.group_order.remove(&grouping);
                sidebar.row_order.remove(&grouping);
            }
        }
        let was_held = sidebar.held.take().is_some();
        drop(sidebar);
        if was_held {
            let held = self.held_now(cx);
            self.update_sidebar(cx, |sidebar| sidebar.held = held);
        }
        self.keep_sidebar(cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(keys: &[&str]) -> Vec<String> {
        keys.iter().map(|&k| k.to_owned()).collect()
    }

    fn row(index: usize, depth: usize) -> Row {
        Row {
            index,
            under: (depth > 0).then_some(0),
            depth,
            parent: false,
            folded: false,
            hidden_waiting: false,
        }
    }

    #[test]
    fn a_row_is_dragged_with_the_rows_nested_under_it() {
        let rows = [row(0, 0), row(1, 1), row(2, 2), row(3, 0), row(4, 0), row(5, 1)];
        let shown: Vec<Vec<usize>> = blocks(&rows)
            .iter()
            .map(|b| b.iter().map(|r| r.index).collect())
            .collect();
        assert_eq!(shown, [vec![0, 1, 2], vec![3], vec![4, 5]]);
        assert!(blocks(&[]).is_empty());
    }

    fn heading(id: &str) -> String {
        format!("{HEADING}{id}")
    }

    #[test]
    fn a_row_dragged_past_a_heading_goes_under_it() {
        let before = vec![("h1".to_owned(), keys(&["a", "b"])), ("h2".to_owned(), keys(&["c"]))];
        let home = |k: &str| {
            before
                .iter()
                .find(|(_, ks)| ks.iter().any(|x| x == k))
                .map(|(g, _)| g.clone())
        };
        let order = [heading("h1"), "a".into(), heading("h2"), "b".into(), "c".into()];
        let after = items_by_group(&order, home);
        assert_eq!(
            after,
            [("h1".to_owned(), keys(&["a"])), ("h2".to_owned(), keys(&["b", "c"]))]
        );
        assert_eq!(
            group_drop(&before, &after),
            Some(GroupDrop::Move {
                key: "b".into(),
                from: "h1".into(),
                to: "h2".into(),
                keys: keys(&["b", "c"]),
            })
        );
        // Within its own: the order.
        let order = [heading("h1"), "b".into(), "a".into(), heading("h2"), "c".into()];
        assert_eq!(
            group_drop(&before, &items_by_group(&order, home)),
            Some(GroupDrop::Reorder {
                group: "h1".into(),
                keys: keys(&["b", "a"]),
            })
        );
        let order = [heading("h1"), "a".into(), "b".into(), heading("h2"), "c".into()];
        assert_eq!(group_drop(&before, &items_by_group(&order, home)), None);
        // Into an empty one.
        let before = vec![("h1".to_owned(), keys(&["a"])), ("h2".to_owned(), vec![])];
        let order = [heading("h1"), heading("h2"), "a".into()];
        assert_eq!(
            group_drop(&before, &items_by_group(&order, home)),
            Some(GroupDrop::Move {
                key: "a".into(),
                from: "h1".into(),
                to: "h2".into(),
                keys: keys(&["a"]),
            })
        );
    }

    #[test]
    fn a_selected_row_dropped_in_another_category_takes_the_others_selected_with_it() {
        let category = |k: &str| match k {
            "a" | "b" => Some("h1".to_owned()),
            "c" | "x" => Some("h2".to_owned()),
            "o" => Some("h3".to_owned()),
            _ => None,
        };
        // Not selected: itself.
        let (keys_then, moves) = moves_of_drop("a", "h1", &keys(&["c", "a", "x"]), &keys(&["b", "o"]), category);
        assert_eq!(keys_then, keys(&["c", "a", "x"]));
        assert_eq!(moves, [("a".to_owned(), "h1".to_owned())]);
        // Selected with others: those in other categories come with it, where it was dropped, in the order they show;
        // one already there stays where it is.
        let selected = keys(&["a", "b", "x", "o", "gone"]);
        let (keys_then, moves) = moves_of_drop("a", "h1", &keys(&["c", "a", "x"]), &selected, category);
        assert_eq!(keys_then, keys(&["c", "a", "b", "o", "x"]));
        assert_eq!(
            moves,
            [
                ("a".to_owned(), "h1".to_owned()),
                ("b".to_owned(), "h1".to_owned()),
                ("o".to_owned(), "h3".to_owned())
            ]
        );
    }

    #[test]
    fn the_rows_orders_of_at_most_a_hundred_categories_are_kept_those_gone_first() {
        let mut saved = BTreeMap::new();
        for i in 0..MAX_SAVED_CATEGORIES {
            saved.insert(format!("c{i:03}"), keys(&["x"]));
        }
        let current: Vec<String> = (1..=MAX_SAVED_CATEGORIES).map(|i| format!("c{i:03}")).collect();
        with_rows(&mut saved, "c100", keys(&["a", "b"]), &current);
        assert_eq!(saved.len(), MAX_SAVED_CATEGORIES);
        assert!(!saved.contains_key("c000"), "gone, it goes first");
        assert_eq!(saved["c100"], keys(&["a", "b"]));
        // The keys not shown stay after those shown, as the flat list's.
        with_rows(&mut saved, "c100", keys(&["b"]), &current);
        assert_eq!(saved["c100"], keys(&["b", "a"]));
    }

    #[test]
    fn a_row_dropped_while_the_list_is_held_shows_where_it_was_dropped() {
        let mut held = vec![
            grouping::Held {
                id: "h1".into(),
                keys: keys(&["a", "b"]),
            },
            grouping::Held {
                id: "h2".into(),
                keys: keys(&["c"]),
            },
        ];
        move_held(&mut held, "a", "h2", 1);
        assert_eq!(
            (held[0].keys.clone(), held[1].keys.clone()),
            (keys(&["b"]), keys(&["c", "a"]))
        );
        move_held(&mut held, "a", "h1", 0);
        assert_eq!(
            (held[0].keys.clone(), held[1].keys.clone()),
            (keys(&["a", "b"]), keys(&["c"]))
        );
    }
}
