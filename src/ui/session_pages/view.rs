// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The open session's conversation a turn at a time as a view of its own, as
//! [`TranscriptView`](super::super::detail::view::TranscriptView) is of the whole of it: one of the two shows. The ticks
//! and the list of the turns over the message box are the box's
//! ([`ComposerView`](super::super::composer::view::ComposerView)), but for the field that narrows the list.

use gpui::{Context, Entity, Render, WeakEntity, Window, prelude::*};

use super::super::Root;
use super::super::detail::view::{Conversation, Drawing, DrawsConversation};
use super::super::input::{Placeholder, TextInput};

pub(in crate::ui) struct SessionPagesView {
    root: WeakEntity<Root>,
    drawn: Drawing,
    /// What narrows the list of the turns.
    pub(in crate::ui) query: Entity<TextInput>,
}

impl SessionPagesView {
    pub(in crate::ui) fn new(
        root: WeakEntity<Root>,
        placeholder: impl Into<Placeholder>,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            root,
            drawn: Drawing::default(),
            query: cx.new(|cx| TextInput::new(false, "", placeholder, cx).tab_stop()),
        }
    }
}

impl DrawsConversation for SessionPagesView {
    fn drawing(&mut self) -> &mut Drawing {
        &mut self.drawn
    }
}

impl Render for SessionPagesView {
    fn render(&mut self, _: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(all(test, target_os = "linux"))]
        super::super::parts::drawn::count(_cx.entity_id());
        Conversation(self.root.clone())
    }
}
