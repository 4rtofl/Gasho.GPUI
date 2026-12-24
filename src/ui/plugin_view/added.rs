// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What plugins add to the header over a session and to the tabs of a worktree (plugin API 2.2, 4rtofl/Gasho.GPUI#852),
//! as gasho-web's `HeaderTree` and `TreeTabs` (`plugins/parts.tsx`): the trees their daemon parts give for the places
//! "session-header" and "worktree-tabs".
//!
//! Such a tree is no view's ([`adds_to_list`]), but a [`PluginView`] holds it as it does a view's, and draws the
//! header's: the host asks for it with `plugin.view.contributions`, and tells what the person did in it by its place.
//! They are asked for the session and the worktree on the screen alone; again as the plugin says that it changed, and,
//! of a session, as its state changes. While the working server is away, what it gave last stays.

use gasho_gpui::plugin::PluginDaemonState;
use gasho_gpui::plugin_views::{self, Contributed, SESSION_HEADER, ViewFor, ViewOpen, adds_to_list, contributed};
use gasho_gpui::state::SessionInfo;
use gpui::{AnyElement, App, Context, Entity, SharedString, div, prelude::*};

use super::super::{Live, Root, Screen};
use super::panels::{drawn_on, tabs_of};
use super::plugin;
use super::view::PluginView;

/// The places, as gasho-plugin.json `wasm.contributes` names them.
const HEADER: &str = "sessionHeader";
const TABS: &str = "worktreeTabs";

/// One of them open: a plugin's, for a session or a worktree.
struct Open {
    item: Contributed,
    view_for: ViewFor,
    /// The session as it was when it was asked for last.
    session: Option<SessionInfo>,
    view: Entity<PluginView>,
}

#[derive(Default)]
pub(super) struct Added {
    open: Vec<Open>,
}

impl Added {
    pub(super) fn has(&self, view: &Entity<PluginView>) -> bool {
        self.open.iter().any(|open| open.view == *view)
    }

    /// What the plugins gave for the place `slot`, in the plugins' order.
    fn of<'a>(&'a self, slot: &'a str) -> impl Iterator<Item = &'a Entity<PluginView>> + 'a {
        let of_slot = move |open: &&Open| plugin_views::slot(open.place()) == Some(slot);
        self.open.iter().filter(of_slot).map(|open| &open.view)
    }

    /// The tabs of the worktree on the screen, each with its plugin.
    pub(super) fn tabs(&self, cx: &App) -> Vec<(String, plugin_views::AddedTab)> {
        self.of(plugin_views::WORKTREE_TABS)
            .flat_map(|view| {
                let view = view.read(cx);
                let plugin = &view.key.plugin;
                view.tabs.iter().map(move |tab| (plugin.clone(), tab.clone()))
            })
            .collect()
    }
}

impl Open {
    fn place(&self) -> &'static str {
        match self.view_for {
            ViewFor::Session { .. } => HEADER,
            _ => TABS,
        }
    }
}

/// Whether what a plugin is told of the session is the same in both: when it was used last alone is not (gasho-web's
/// `sessionKey`).
fn same_state(a: &SessionInfo, b: &SessionInfo) -> bool {
    let background = |s: &SessionInfo| s.background.iter().map(|task| task.id.clone()).collect::<Vec<_>>();
    a.status == b.status
        && a.waiting_for == b.waiting_for
        && a.awaiting == b.awaiting
        && a.name == b.name
        && a.title == b.title
        && a.git_branch == b.git_branch
        && a.github == b.github
        && a.repos == b.repos
        && a.worktree == b.worktree
        && a.pr_links == b.pr_links
        && a.model == b.model
        && a.effort == b.effort
        && a.pending_inputs == b.pending_inputs
        && a.hibernation == b.hibernation
        && a.previous_session_ids == b.previous_session_ids
        && background(a) == background(b)
}

impl Root {
    /// What is asked for as the screen is now: of the session whose header shows, and of the worktree whose tabs do.
    fn added_wanted(&self) -> Vec<(Contributed, ViewFor)> {
        let Screen::Connected(live) = &self.screen else {
            return Vec::new();
        };
        let mut wanted = Vec::new();
        let mut add = |place: &str, view_for: ViewFor| {
            let machine = view_for.machine().unwrap_or_default();
            let off = (live.machines.list.iter()).any(|m| m.id == machine && !m.connected);
            for item in contributed(&live.machines.plugins, place, true) {
                let stays = || {
                    let part = plugin(live, &item.plugin).and_then(|info| info.daemon.get(machine));
                    let away = off || part.is_some_and(|part| part.state == PluginDaemonState::Offline);
                    let mut open = live.plugin_views.added.open.iter();
                    away && open.any(|open| open.item == item && open.view_for == view_for)
                };
                if drawn_on(live, &item, machine) || stays() {
                    wanted.push((item, view_for.clone()));
                }
            }
        };
        if let Some((machine, session)) = live.open_session().filter(|_| self.header_open()) {
            let of = ViewFor::Session {
                machine: machine.id.clone(),
                session_id: session.session_id.clone(),
            };
            add(HEADER, of);
        }
        if let Some((machine, path, _)) = tabs_of(live) {
            let of = ViewFor::Worktree {
                machine: machine.to_owned(),
                path: path.to_owned(),
            };
            add(TABS, of);
        }
        wanted
    }

    fn session_of(&self, view_for: &ViewFor) -> Option<&SessionInfo> {
        let (Screen::Connected(live), ViewFor::Session { machine, session_id }) = (&self.screen, view_for) else {
            return None;
        };
        Some(live.machines.session(machine, session_id)?.1)
    }

    /// The screen changed: what the plugins add is that of the session and of the worktree it shows.
    pub(in crate::ui) fn follow_added(&mut self, cx: &mut Context<Self>) {
        let wanted = self.added_wanted();
        let Some(live) = self.live_mut() else { return };
        let mut before = std::mem::take(&mut live.plugin_views.added.open);
        let mut open = Vec::with_capacity(wanted.len());
        let mut changed = Vec::new();
        for (item, view_for) in wanted {
            let kept = (before.iter()).position(|of| of.item == item && of.view_for == view_for);
            if let Some(kept) = kept {
                let mut kept = before.swap_remove(kept);
                let is = self.session_of(&view_for);
                let same = kept
                    .session
                    .as_ref()
                    .zip(is)
                    .is_none_or(|(was, is)| same_state(was, is));
                if !same {
                    changed.push(kept.view.read(cx).instance.clone());
                    kept.session = is.cloned();
                }
                open.push(kept);
                continue;
            }
            let session = self.session_of(&view_for).cloned();
            let slot = match view_for {
                ViewFor::Session { .. } => SESSION_HEADER,
                _ => plugin_views::WORKTREE_TABS,
            };
            let of = ViewOpen {
                slot: slot.into(),
                view_for: view_for.clone(),
                ..ViewOpen::default()
            };
            if let Some(view) = self.open_plugin_view(&item, of, cx) {
                open.push(Open {
                    item,
                    view_for,
                    session,
                    view,
                });
            }
        }
        if let Some(live) = self.live_mut() {
            live.plugin_views.added.open = open;
        }
        for gone in before {
            // The same place of the same plugin, changed in its new version, goes on in the view it has.
            if self
                .live_mut()
                .is_some_and(|live| !live.plugin_views.added.has(&gone.view))
            {
                let instance = gone.view.read(cx).instance.clone();
                self.close_plugin_view(&instance, cx);
            }
        }
        for instance in changed {
            self.draw_plugin_view(&instance, cx);
        }
    }
}

/// What the plugins put in the header over the open session, after the rest of it: each as wide as what it holds, and
/// none that holds nothing.
pub(super) fn header(live: &Live, cx: &App) -> Vec<AnyElement> {
    live.plugin_views
        .added
        .of(SESSION_HEADER)
        .filter(|view| view.read(cx).shows())
        .map(|view| {
            let id = SharedString::from(format!("meta-plugin-{}", view.read(cx).key.plugin));
            div()
                .debug_selector(move || id.to_string())
                .flex_none()
                .max_w_full()
                .child(view.clone())
                .into_any_element()
        })
        .collect()
}

impl PluginView {
    /// Whether it holds what a plugin adds to a list of Gasho's own, which shows nothing until it is there, nor why it
    /// is not.
    pub(super) fn is_added(&self) -> bool {
        adds_to_list(&self.key.slot)
    }
}
