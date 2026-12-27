// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The home as a view of its own, as the 端末 screen is ([`super::super::devices::DevicesView`]): it keeps its tiles
//! and what its notifications have, and is drawn from gpui's cache where [`Root`] lays it out. Its launch form is a view
//! of its own in it ([`super::super::launcher::LaunchFormView`]).

use gpui::{AnyElement, App, Context, Empty, Render, ScrollHandle, WeakEntity, Window, prelude::*};

use super::super::{Root, Screen, parts::Parts, window_controls};
use super::{Notifications, TileOrder};

pub(in crate::ui) struct HomeView {
    root: WeakEntity<Root>,
    pub(in crate::ui) tiles: TileOrder,
    pub(in crate::ui) notifications: Notifications,
    pub(in crate::ui) scroll: ScrollHandle,
}

impl HomeView {
    pub(in crate::ui) fn new(root: WeakEntity<Root>, tiles: TileOrder, cx: &mut Context<Self>) -> Self {
        Self {
            root,
            tiles,
            notifications: Notifications::new(cx),
            scroll: ScrollHandle::new(),
        }
    }

    /// Before the home is drawn: the tile dragged follows the pointer again.
    fn sorting_frame(&mut self, window: &mut Window, cx: &App) {
        if self.tiles.sort.frame(cx.background_executor().now()) {
            window.request_animation_frame();
        }
        self.tiles.sort.drawing();
    }

    /// The home is not drawn: the tile dragged in it is let go where it was.
    pub(in crate::ui) fn not_drawn(&mut self) {
        self.tiles.sort.cancel();
    }
}

impl Render for HomeView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(all(test, target_os = "linux"))]
        super::super::parts::drawn::count(cx.entity_id());
        window_controls::new_page(cx);
        self.sorting_frame(window, cx);
        let view = &*self;
        self.root
            .update(cx, |root, cx| draw(root, view, window, cx))
            .unwrap_or_else(|_| Empty.into_any_element())
    }
}

fn draw(root: &Root, view: &HomeView, window: &mut Window, cx: &mut Context<Root>) -> AnyElement {
    let Screen::Connected(live) = &root.screen else {
        return Empty.into_any_element();
    };
    root.parts.screen_drawn();
    Parts::dragged_by_its_top(super::render_home(live, root, view, window, cx))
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
