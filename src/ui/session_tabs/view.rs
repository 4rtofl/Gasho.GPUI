// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The tabs over a session's screen, a worktree's and a plugin's as a view of their own: what is dragged, scrolled and
//! lit in their row draws neither [`Root`] nor the conversation again. [`Root`] lays out their place
//! ([`Parts::tabs`](super::super::parts::Parts::tabs)), and [`Shell`](super::super::parts::Shell) draws them there.

use gpui::{AnyElement, App, Context, Empty, Render, RenderOnce, WeakEntity, Window, div, prelude::*};

use super::super::{Root, Route, Screen, trial};
use super::{TabSort, reaction_tab, render_tabs, render_worktree_tabs};

pub(in crate::ui) struct SessionTabsView {
    root: WeakEntity<Root>,
    /// The order of the tabs, how far they are scrolled, and their controls.
    pub(in crate::ui) sort: TabSort,
}

impl SessionTabsView {
    pub(in crate::ui) fn new(root: WeakEntity<Root>, sort: TabSort) -> Self {
        Self { root, sort }
    }
}

impl Render for SessionTabsView {
    fn render(&mut self, _: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(all(test, target_os = "linux"))]
        super::super::parts::drawn::count(_cx.entity_id());
        Drawn(self.root.clone())
    }
}

/// What the view draws, made once the view is no longer being updated: [`Root`], which makes it, updates the view.
#[derive(IntoElement)]
struct Drawn(WeakEntity<Root>);

impl RenderOnce for Drawn {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.0
            .update(cx, |root, cx| root.draw_tabs(window, cx))
            .unwrap_or_else(|_| Empty.into_any_element())
    }
}

impl Root {
    /// The order of the tabs, and what else their view keeps of them.
    pub(in crate::ui) fn tabs<'a>(&self, cx: &'a App) -> &'a TabSort {
        &self.tabs_view.read(cx).sort
    }

    /// Changes what the tabs' view keeps: it is not drawn again for it.
    pub(in crate::ui) fn update_tabs<T>(&self, cx: &mut App, change: impl FnOnce(&mut TabSort) -> T) -> T {
        self.tabs_view.update(cx, |view, _| change(&mut view.sort))
    }

    /// What the tabs alone show changed: their view is drawn again, and not [`Root`].
    pub(in crate::ui) fn tabs_show(&self, cx: &mut App) {
        App::notify(cx, self.tabs_view.entity_id());
    }

    fn draw_tabs(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        self.parts.tabs_drawn();
        self.tab_sorting_frame(window, cx);
        let cx = &*cx;
        let Screen::Connected(live) = &self.screen else {
            return Empty.into_any_element();
        };
        let (tabs, layers, narrow) = (self.tabs(cx), self.parts.tabs_layers(), self.sidebar.narrow);
        let row = match (&live.route, &live.detail) {
            (Route::Session { .. }, Some(detail)) => {
                let open = (!narrow && !trial::header_stays(self)).then_some(self.header_open());
                let room = self.controls_room();
                let beside = open.and_then(|_| trial::hidden_browser_button(self, live, &tabs.stops, cx));
                render_tabs(
                    live,
                    Some(detail),
                    tabs,
                    open,
                    beside,
                    self.popover,
                    layers,
                    room,
                    narrow,
                    cx,
                )
            }
            (Route::Worktree { machine, .. } | Route::PluginTab { machine, .. }, _) => {
                let Some(server) = live.machines.list.iter().find(|m| m.id == *machine) else {
                    return Empty.into_any_element();
                };
                render_worktree_tabs(live, server, tabs, self.popover, layers, narrow, cx)
            }
            _ => return Empty.into_any_element(),
        };
        let runs = reaction_tab::render_runs(live, tabs, narrow, cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(row)
            .children(runs)
            .into_any_element()
    }
}
