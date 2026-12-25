// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the message box of a view says of what may not have been sent from it, as the session's own box does: all of how
//! that looks is here.

use gpui::{AnyElement, App, FontWeight, div, prelude::*, px};

use super::super::detail::UnsentView;
use super::super::tab_stops::BUTTON_KEYS;
use super::super::theme::*;
use super::super::unknown_sent;
use super::talk::note;
use super::{Act, Drawing, NodeId};

impl Drawing {
    /// Under the message box `id`: that what was sent last may not have been, with what puts it back in the box and what
    /// closes this.
    pub(super) fn unsent(&self, id: NodeId, unsent: UnsentView, cx: &App) -> AnyElement {
        let put_back = if unsent.count > 1 {
            format!("入力欄に戻す（残り {} 件）", unsent.count)
        } else {
            "入力欄に戻す".to_owned()
        };
        let can_put_back = unsent.can_put_back;
        let put_back = div()
            .id(self.id("put-back", id))
            .font_weight(FontWeight::MEDIUM)
            .underline()
            .when_else(can_put_back, |b| b.cursor_pointer(), |b| b.opacity(0.5))
            .child(put_back);
        let close = div()
            .id(self.id("close-unsent", id))
            .font_weight(FontWeight::MEDIUM)
            .underline()
            .cursor_pointer()
            .child("閉じる");
        let buttons = div()
            .flex()
            .flex_wrap()
            .gap(px(12.))
            .child(self.keyed(
                put_back,
                ("putback", id),
                BUTTON_KEYS,
                can_put_back.then_some(|| Act::PutBack),
                cx,
            ))
            .child(self.changes(close, ("closeunsent", id), || Act::CloseUnsent, cx));
        note(unknown_sent(unsent.unread))
            .debug_selector(|| "plugin-view-unsent".into())
            .text_color(rgb(AMBER_400))
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(buttons)
            .into_any_element()
    }
}
