// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The 「自動処理」 screen as a view of its own, as the 端末 screen is ([`super::super::devices::DevicesView`]): it keeps
//! what the screen shows, and is drawn from gpui's cache where [`Root`] lays it out. While the automations are shown as
//! Reactions, it is the records of their runs, the same table. Their list and the conversation beside it are drawn by
//! [`Root`], which has the conversation and its message box.

use gpui::{Context, Empty, Render, WeakEntity, Window, prelude::*};

use super::super::{Root, Screen, parts::Parts, reactions, window_controls};
use super::Automations;

pub(in crate::ui) struct AutomationsView {
    root: WeakEntity<Root>,
    pub(in crate::ui) page: Automations,
}

impl AutomationsView {
    pub(in crate::ui) fn new(root: WeakEntity<Root>, cx: &mut Context<Self>) -> Self {
        Self {
            root,
            page: Automations::new(cx),
        }
    }
}

impl Render for AutomationsView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(all(test, target_os = "linux"))]
        super::super::parts::drawn::count(cx.entity_id());
        window_controls::new_page(cx);
        let page = &self.page;
        self.root
            .update(cx, |root, cx| {
                // Nothing here goes on moving: what the screen before this one laid out over it is let go.
                root.parts.screen_motion.clear();
                let Screen::Connected(live) = &root.screen else {
                    return Empty.into_any_element();
                };
                let (width, narrow) = (root.room(), root.sidebar.narrow);
                let screen = if reactions::shown(live) {
                    reactions::runs_pane(live, page, narrow, width, cx)
                } else {
                    super::render(live, page, width, narrow, cx).into_any_element()
                };
                Parts::dragged_by_its_top(screen)
            })
            .unwrap_or_else(|_| Empty.into_any_element())
    }
}
