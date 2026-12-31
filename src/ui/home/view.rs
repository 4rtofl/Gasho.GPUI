// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The home as a view of its own, as the 端末 screen is ([`super::super::devices::DevicesView`]): it keeps its tiles
//! and what its notifications have, and is drawn from gpui's cache where [`Root`] lays it out. Its launch form is a view
//! of its own in it ([`super::super::launcher::LaunchFormView`]).

use std::time::Duration;

use gpui::{AnyElement, App, Context, Empty, Render, ScrollHandle, Task, WeakEntity, Window, prelude::*};

use super::super::{Root, Screen, parts::Parts, window_controls};
use super::{Notifications, TileOrder, current_now};

pub(in crate::ui) struct HomeView {
    root: WeakEntity<Root>,
    pub(in crate::ui) tiles: TileOrder,
    pub(in crate::ui) notifications: Notifications,
    pub(in crate::ui) scroll: ScrollHandle,
    /// When the home is next scheduled to redraw for a relative time change, and its timer task.
    clock: Option<(f64, Task<()>)>,
}

impl HomeView {
    pub(in crate::ui) fn new(root: WeakEntity<Root>, tiles: TileOrder, cx: &mut Context<Self>) -> Self {
        Self {
            root,
            tiles,
            notifications: Notifications::new(cx),
            scroll: ScrollHandle::new(),
            clock: None,
        }
    }

    /// Before the home is drawn: the tile dragged follows the pointer again.
    fn sorting_frame(&mut self, window: &mut Window, cx: &App) {
        if self.tiles.sort.frame(cx.background_executor().now()) {
            window.request_animation_frame();
        }
        self.tiles.sort.drawing();
    }

    /// Schedules a redraw of this view alone at `at` (ms since the epoch), rescheduling only when the deadline changes.
    fn redraw_at(&mut self, at: f64, now: f64, cx: &mut Context<Self>) {
        if !at.is_finite() {
            self.clock = None;
            return;
        }
        if self.clock.as_ref().is_some_and(|(scheduled, _)| *scheduled == at) {
            return;
        }
        let wait = Duration::from_millis((at - now).max(1.) as u64);
        let task = cx.spawn(async move |view, cx| {
            cx.background_executor().timer(wait).await;
            view.update(cx, |view, cx| {
                view.clock = None;
                cx.notify();
            })
            .ok();
        });
        self.clock = Some((at, task));
    }

    /// The home is not drawn: the tile dragged in it is let go where it was, and its relative-time timer stops.
    pub(in crate::ui) fn not_drawn(&mut self) {
        self.tiles.sort.cancel();
        self.clock = None;
    }

    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn has_clock(&self) -> bool {
        self.clock.is_some()
    }
}

impl Render for HomeView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(all(test, target_os = "linux"))]
        super::super::parts::drawn::count(cx.entity_id());
        window_controls::new_page(cx);
        self.sorting_frame(window, cx);
        let now = current_now();
        let view = &*self;
        let (element, redraw_at) = self
            .root
            .update(cx, |root, cx| draw(root, view, now, window, cx))
            .unwrap_or_else(|_| (Empty.into_any_element(), f64::INFINITY));
        self.redraw_at(redraw_at, now, cx);
        element
    }
}

fn draw(root: &Root, view: &HomeView, now: f64, window: &mut Window, cx: &mut Context<Root>) -> (AnyElement, f64) {
    let Screen::Connected(live) = &root.screen else {
        return (Empty.into_any_element(), f64::INFINITY);
    };
    root.parts.screen_drawn();
    let (body, redraw_at) = super::render_home(live, root, view, now, window, cx);
    (Parts::dragged_by_its_top(body), redraw_at)
}

impl Root {
    /// `change` of what the home keeps, which by itself draws nothing again.
    pub(in crate::ui) fn change_home<T>(&self, cx: &mut App, change: impl FnOnce(&mut HomeView) -> T) -> T {
        self.home.update(cx, |home, _| change(home))
    }

    /// `change` of what only the home shows: it is drawn again, and not the rest of the window's state.
    pub(super) fn update_home<T>(&self, cx: &mut App, change: impl FnOnce(&mut HomeView) -> T) -> T {
        self.home.update(cx, |home, cx| {
            cx.notify();
            change(home)
        })
    }
}
