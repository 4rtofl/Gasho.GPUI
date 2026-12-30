// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The Chat page as a view of its own, as the 端末 screen is ([`super::super::devices::DevicesView`]): it keeps what the
//! page shows and the field of a chat's new name, and is drawn from gpui's cache where [`Root`] lays it out. The
//! conversation open and its message box are the session screen's, and so [`Root`]'s: the page draws them in it.

use gpui::{Context, Empty, Entity, Render, WeakEntity, Window, prelude::*};

use super::super::input::TextInput;
use super::super::{Root, Screen, parts::Parts, touch, window_controls};
use super::ChatPage;

pub(in crate::ui) struct JustChatView {
    root: WeakEntity<Root>,
    pub(in crate::ui) page: ChatPage,
    /// The title of the chat open, being renamed.
    pub(in crate::ui) name: Entity<TextInput>,
}

impl JustChatView {
    pub(in crate::ui) fn new(root: WeakEntity<Root>, cx: &mut Context<Self>) -> Self {
        Self {
            root,
            page: ChatPage::default(),
            name: cx.new(|cx| TextInput::new(false, "", "", cx).chat_name().tab_stop()),
        }
    }

    /// Forgets all the page shows, and what it waits for: another registration signs in, or none.
    pub(in crate::ui) fn reset(&mut self, cx: &mut Context<Self>) {
        self.page = ChatPage::default();
        cx.notify();
    }
}

impl Render for JustChatView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(all(test, target_os = "linux"))]
        super::super::parts::drawn::count(cx.entity_id());
        window_controls::new_page(cx);
        let view = &*self;
        self.root
            .update(cx, |root, cx| {
                root.parts.screen_drawn();
                // Here too, as what is typed in the message box draws the page alone.
                root.sync_slash(cx);
                root.sync_placeholder(cx);
                let Screen::Connected(live) = &root.screen else {
                    return Empty.into_any_element();
                };
                if let Some(detail) = &live.detail {
                    detail.transcript_cache.sweep(false);
                }
                let width = f32::from(touch::room(window).width);
                let page = super::page::render(root, live, view, width, cx);
                Parts::dragged_by_its_top(page)
            })
            .unwrap_or_else(|_| Empty.into_any_element())
    }
}
