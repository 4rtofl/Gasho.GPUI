// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The sidebar as a view of its own, as the panel beside the conversation is
//! ([`super::super::dock_panel::DockView`]): it keeps what the sidebar shows and how it was left, and is drawn from
//! gpui's cache where [`Root`] lays it out. How wide it is, whether it is folded and whether its drawer is open are
//! [`Root`]'s ([`SidebarState`]), as the page beside it is laid out by them.

use std::collections::{BTreeMap, HashSet};

use egpui::motion::{self, Spring};
use gasho_gpui::config;
use gasho_gpui::sidebar_ui_state::HeldList;
use gasho_gpui::worktree::{self, grouping::Grouping};
use gpui::{
    AnyElement, App, Context, Empty, Render, RenderOnce, ScrollHandle, SharedString, Task, WeakEntity, Window, div,
    prelude::*,
};

use super::super::{
    Placing, Refused, Root, Screen, SidebarState, resize_edge, settings, sortable, tab_stops, traffic_lights, trial,
};
use super::{COLLAPSED, Reveal, Tip, sorting};

/// The spring egpui's sidebar moves its width by as it folds and unfolds. The page beside it is not drawn with it:
/// [`Root`] moves the width by the same, for both ([`SidebarState::follow_width`]).
const WIDTH_SPRING: Spring = Spring::new(420., 36., 0.8);

pub(in crate::ui) struct SidebarView {
    root: WeakEntity<Root>,
    /// The repositories to narrow the list to are being picked.
    pub(in crate::ui) filter_open: bool,
    /// The item of the filter's menu the keys or the pointer highlight, among its items in the order they show.
    pub(in crate::ui) filter_highlight: Option<usize>,
    /// The press under way began on the filter's button: it is not one outside its menu.
    pub(in crate::ui) filter_pressed: bool,
    /// 「その他のツール」's dropdown is open, the item of it highlighted, and the press under way began on its button
    /// (the trial feature `sidebar-items`).
    pub(in crate::ui) more_open: bool,
    pub(in crate::ui) more_highlight: Option<usize>,
    pub(in crate::ui) more_pressed: bool,
    /// 「リポジトリを追加」's panel (the trial feature add-repo, Gasho Canary's).
    #[cfg(feature = "canary")]
    pub(in crate::ui) add_repo: super::add_repo::AddRepo,
    /// The repositories picked to narrow the list to, by [`worktree::RepoChoice::key`]: it is narrowed to those of them
    /// a worktree is in ([`worktree::narrowed`]); none narrows nothing.
    pub(in crate::ui) repos: HashSet<String>,
    /// The worktrees are not nested under those they were started from ("worktree を入れ子にする" is off).
    pub(in crate::ui) unnested: bool,
    /// The worktrees whose nested worktrees are folded, by key.
    pub(in crate::ui) folded: HashSet<String>,
    /// The Reactions' stack is folded under their heading ([`config::Sidebar::reactions_folded`]).
    pub(in crate::ui) reactions_folded: bool,
    /// The items show as tiles with their icon alone ([`config::Sidebar::item_tiles`]), in Gasho Canary.
    pub(in crate::ui) item_tiles: bool,
    #[cfg(feature = "canary")]
    pub(in crate::ui) tiles: super::tiles::Tiles,
    /// The keys of the worktrees in the order they were dragged into; empty until one is.
    pub(in crate::ui) order: Vec<String>,
    pub(in crate::ui) grouping: Grouping,
    pub(in crate::ui) folded_groups: BTreeMap<Grouping, Vec<String>>,
    /// What this device keeps of the plugins' lists of the sessions ([`config::Sidebar::plugin_lists`]), which Gasho Canary
    /// shows.
    pub(in crate::ui) plugin_lists: config::PluginLists,
    /// The categories' order dragged into, by grouping ([`config::Sidebar::group_order`]).
    pub(in crate::ui) group_order: BTreeMap<Grouping, Vec<String>>,
    /// The rows' order dragged into in each category, by grouping ([`config::Sidebar::row_order`]).
    pub(in crate::ui) row_order: BTreeMap<Grouping, BTreeMap<String, Vec<String>>>,
    /// The worktrees kept in the list once their sessions are gone, as the working servers' list lists them.
    pub(in crate::ui) kept: worktree::Kept,
    /// The list as it showed when the pointer came over it, or the drawer opened: it shows so meanwhile.
    pub(in crate::ui) held: Option<HeldList>,
    /// The pointer is over the list.
    pub(in crate::ui) over_list: bool,
    /// The worktrees and categories dragged into another order.
    pub(in crate::ui) sort: sortable::Sorter<sorting::SortList>,
    /// What the worktrees scroll in: the list, or, while the part of the sidebar that stays leaves the list less than
    /// [`super::LIST_MIN`], the whole of the sidebar under its header.
    pub(in crate::ui) list_scroll: ScrollHandle,
    /// What brings the open worktree's row into its view.
    pub(in crate::ui) reveal: Reveal,
    /// The tooltip beside a row.
    pub(in crate::ui) tip: Tip,
    /// The row or heading pressed last, which Alt+↑↓ moves, until the mouse is pressed outside the list.
    pub(in crate::ui) focused: Option<(sorting::SortList, String)>,
    /// Its controls, which Tab comes to.
    pub(in crate::ui) stops: tab_stops::Stops,
    /// The worktrees dropped under another heading, shown there until gasho-hub answers.
    pub(in crate::ui) placing: Vec<Placing>,
    /// Those refused of a drop that others of are still in [`Self::placing`], and how many drops there were.
    pub(in crate::ui) refused: Vec<Refused>,
    pub(in crate::ui) drops: u64,
    /// Why those dropped last under another heading could not be put there, told under the worktrees' heading until
    /// the task clears it ([`MOVE_ERROR`]) or another is dropped.
    pub(in crate::ui) move_error: Option<(SharedString, Task<()>)>,
    /// The worktrees' rows selected together (pressed with Shift), by key: a menu of one of them is theirs.
    pub(in crate::ui) selection: HashSet<String>,
    /// The row a range of them starts from: the one opened last from the sidebar.
    pub(in crate::ui) range_start: Option<String>,
}

impl SidebarView {
    /// The sidebar as it was left (`gpui.json`'s `sidebar`).
    pub(in crate::ui) fn new(root: WeakEntity<Root>, kept: &config::Sidebar) -> Self {
        let list_scroll = ScrollHandle::new();
        Self {
            root,
            filter_open: false,
            filter_highlight: None,
            filter_pressed: false,
            more_open: false,
            more_highlight: None,
            more_pressed: false,
            #[cfg(feature = "canary")]
            add_repo: super::add_repo::AddRepo::default(),
            repos: kept.repos.iter().cloned().collect(),
            unnested: kept.unnested,
            folded: kept.folded.iter().cloned().collect(),
            reactions_folded: kept.reactions_folded,
            item_tiles: kept.item_tiles,
            #[cfg(feature = "canary")]
            tiles: super::tiles::Tiles::default(),
            order: kept.order.clone(),
            grouping: kept.grouping,
            folded_groups: kept.folded_groups.clone(),
            plugin_lists: kept.plugin_lists.clone(),
            group_order: kept.group_order.clone(),
            row_order: {
                let mut rows = kept.row_order.clone();
                // As a file written before `row_order` keeps the order under the headings made by hand.
                if !kept.heading_order.is_empty() {
                    rows.entry(Grouping::Manual)
                        .or_insert_with(|| kept.heading_order.clone());
                }
                rows
            },
            kept: kept.kept.clone(),
            held: None,
            over_list: false,
            sort: {
                let sort = sortable::Sorter::new(sortable::Mode::List);
                sort.scroll_in(&list_scroll);
                sort
            },
            list_scroll,
            reveal: Reveal::default(),
            tip: Tip::default(),
            focused: None,
            placing: Vec::new(),
            refused: Vec::new(),
            drops: 0,
            move_error: None,
            stops: tab_stops::Stops::default(),
            selection: HashSet::new(),
            range_start: None,
        }
    }

    /// Takes back how the sidebar was left.
    pub(in crate::ui) fn restore(&mut self, kept: &config::Sidebar) {
        *self = Self::new(self.root.clone(), kept);
    }

    /// Whether a menu of its own, or the panel of a trial feature, is open.
    pub(in crate::ui) fn menu_open(&self) -> bool {
        self.filter_open || self.more_open || trial::sidebar_panel_open(self)
    }

    pub(in crate::ui) fn close_menus(&mut self) {
        self.filter_open = false;
        self.more_open = false;
        trial::close_sidebar_panel(self);
    }
}

impl Render for SidebarView {
    fn render(&mut self, _: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(all(test, target_os = "linux"))]
        super::super::parts::drawn::count(_cx.entity_id());
        Drawn(self.root.clone())
    }
}

/// What the view draws, made once the view is no longer being updated: what [`Root`] makes it from reads the view.
#[derive(IntoElement)]
struct Drawn(WeakEntity<Root>);

impl RenderOnce for Drawn {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.0
            .update(cx, |root, cx| root.draw_sidebar(window, cx))
            .unwrap_or_else(|_| Empty.into_any_element())
    }
}

impl SidebarState {
    /// The width the sidebar is drawn in now, which moves as it folds and unfolds, and follows its edge at once while that
    /// is dragged. None of the page's room in a narrow window, where it is a drawer.
    pub(in crate::ui) fn follow_width(&mut self, window: &mut Window, cx: &mut App) {
        self.drawn_width = if self.narrow {
            0.
        } else if self.edge.dragged().is_some() {
            // The motion is kept at where the width is, so that it moves on from there once the edge is let go.
            motion::animate(
                window,
                cx,
                "sidebar-width",
                self.shown_width(),
                motion::Tween::tailwind(0.001),
            );
            self.shown_width()
        } else {
            let width = if self.collapsed { COLLAPSED } else { self.shown_width() };
            motion::animate(window, cx, "sidebar-width", width, WIDTH_SPRING)
        };
    }
}

impl Root {
    /// What the sidebar alone shows changed: it is drawn again, and not [`Root`].
    pub(in crate::ui) fn sidebar_shows(&self, cx: &mut App) {
        App::notify(cx, self.sidebar_view.entity_id());
    }

    /// Changes what the sidebar keeps and does not show, or shows as it is drawn next: it is not drawn again for it.
    pub(in crate::ui) fn update_sidebar<T>(&self, cx: &mut App, change: impl FnOnce(&mut SidebarView) -> T) -> T {
        self.sidebar_view.update(cx, |sidebar, _| change(sidebar))
    }

    fn draw_sidebar(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        self.parts.sidebar_motion.clear();
        // The sidebar's list, beside the page or in the drawer once it is open: held while the pointer is over it, and
        // the row dragged under the pointer.
        let list = matches!(&self.screen, Screen::Connected(live) if !settings::replaces_list(&self.settings_drawn(live, self.settings.read(cx), cx)))
            && (!self.sidebar.narrow || self.sidebar.drawer);
        if list {
            self.sorting_frame(window, cx);
        } else {
            self.list_gone(cx);
        }
        let Screen::Connected(live) = &self.screen else {
            return Empty.into_any_element();
        };
        div()
            .relative()
            .h_full()
            .flex_none()
            .flex()
            .map(|b| {
                let sidebar = super::render(self, live, self.accounts_page(cx).shown(), cx);
                match traffic_lights::corner() {
                    // On macOS, the folded sidebar, and its line, begin under the window's three buttons.
                    Some(corner) => b.flex_col().child(corner).child(
                        div()
                            .debug_selector(|| "sidebar-beside".into())
                            .flex_1()
                            .min_h_0()
                            .flex()
                            .child(sidebar),
                    ),
                    None => b.child(sidebar),
                }
            })
            .when(!self.sidebar.collapsed && !self.sidebar.narrow, |b| {
                b.child(resize_edge::render(resize_edge::Pane::Sidebar, self, window, cx))
            })
            .into_any_element()
    }
}
