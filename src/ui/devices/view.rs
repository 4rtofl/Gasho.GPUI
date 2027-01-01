// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The 端末 screen as a view of its own: it keeps what the screen shows, and is drawn from gpui's cache where [`Root`]
//! lays the screen out ([`super::super::parts`]). What only it shows is told to it alone; what its buttons ask for over
//! the window (a dialog, a menu, a notice) is [`Root`]'s, which it hears of as the other parts do.

use gpui::{Context, Empty, Entity, Render, WeakEntity, Window, prelude::*};

use super::super::{Root, Screen, input::TextInput, parts::Parts, touch, trial, window_controls, worktree};
use super::{Devices, cards};

pub(in crate::ui) struct DevicesView {
    root: WeakEntity<Root>,
    pub(in crate::ui) page: Devices,
    /// A registered device's new name, in the dialog that renames it.
    pub(in crate::ui) name: Entity<TextInput>,
}

impl DevicesView {
    pub(in crate::ui) fn new(root: WeakEntity<Root>, cx: &mut Context<Self>) -> Self {
        Self {
            root,
            page: Devices::new(),
            name: cx.new(|cx| TextInput::new(false, "", "", cx).max_len(worktree::MAX_NAME)),
        }
    }

    /// Forgets all the screen shows, and what it waits for: another registration signs in, or none.
    pub(super) fn reset(&mut self, cx: &mut Context<Self>) {
        self.page = Devices::new();
        cx.notify();
    }
}

impl Render for DevicesView {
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
                let app = root.app_update(&page.stops, cx);
                let viewport = f32::from(touch::room(window).width);
                let direct = trial::direct_card(root, page, over, cx);
                page.alone.set(direct.is_some());
                let screen = cards::render(live, page, &root.together, direct, app, viewport, root.room(), over, cx);
                Parts::dragged_by_its_top(screen)
            })
            .unwrap_or_else(|_| Empty.into_any_element())
    }
}
