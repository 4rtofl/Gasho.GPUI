// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The プラグイン screen as a view of its own, as the 端末 screen is ([`super::super::devices::DevicesView`]): it keeps
//! what the screen shows, and is drawn from gpui's cache where [`Root`] lays it out. What it keeps shows over it and
//! beside it too: in a plugin's detail and in its settings, which [`Root::plugins_changed`] draws again.

use gpui::{Context, Empty, Render, WeakEntity, Window, prelude::*};

use super::super::{Root, Screen, parts::Parts, plugins_grid, window_controls};
use super::Plugins;

pub(in crate::ui) struct PluginsView {
    root: WeakEntity<Root>,
    pub(in crate::ui) page: Plugins,
}

impl PluginsView {
    pub(in crate::ui) fn new(root: WeakEntity<Root>, cx: &mut Context<Self>) -> Self {
        Self {
            root,
            page: Plugins::new(cx),
        }
    }

    /// Forgets all the screen shows, and what it waits for: another registration signs in, or none.
    pub(super) fn reset(&mut self, cx: &mut Context<Self>) {
        self.page = Plugins::new(cx);
        cx.notify();
    }
}

impl Render for PluginsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(all(test, target_os = "linux"))]
        super::super::parts::drawn::count(cx.entity_id());
        window_controls::new_page(cx);
        let page = &self.page;
        self.root
            .update(cx, |root, cx| {
                let over = &root.parts.screen_motion;
                root.parts.screen_drawn();
                let Screen::Connected(live) = &root.screen else {
                    return Empty.into_any_element();
                };
                let screen = plugins_grid::render(live, page, root.room(), over, window, cx);
                Parts::dragged_by_its_top(screen)
            })
            .unwrap_or_else(|_| Empty.into_any_element())
    }
}
