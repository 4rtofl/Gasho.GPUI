// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The comments sent, in the conversation: the message they were sent in, which tells the agent of each element, is
//! drawn as the elements' names with what the person wrote on each.

use gasho_gpui::browser::comments;
use gpui::{AnyElement, div, prelude::*, px};

use super::super::conversation_pick::{Kind, TextPicks};
use super::super::icons::icon;
use super::super::theme::*;

/// The most an element's name takes of its line, which in a narrow window is little longer.
const NAME: f32 = 160.;

/// The message `text` of the person, `key` in the conversation, where it is of comments and nothing else.
pub(in crate::ui) fn render(key: &str, text: &str, picks: &TextPicks, scale: f32) -> Option<AnyElement> {
    let comments = comments::read(text)?;
    let rows = comments.into_iter().enumerate().map(|(i, comment)| {
        div()
            .debug_selector(move || format!("comment-sent-{i}"))
            .flex()
            .items_start()
            .gap(px(10.))
            .child(
                div()
                    .debug_selector(move || format!("comment-sent-name-{i}"))
                    .flex()
                    .flex_none()
                    .max_w(px(NAME))
                    .items_center()
                    .gap(px(6.))
                    .px_2()
                    .py_1()
                    .rounded(px(RADIUS_LG))
                    .bg(alpha(FOREGROUND(), 0x0f))
                    .tw_text_xs_by(scale)
                    .text_color(FOREGROUND())
                    .child(icon("mouse-pointer-2", 14., FOREGROUND()))
                    .child(div().min_w_0().truncate().child(comment.label)),
            )
            .child(div().min_w_0().leading_relaxed().child(picks.text_in(
                Kind::Paragraph,
                format!("{key}-comment-{i}"),
                comment.text,
            )))
    });
    Some(div().flex().flex_col().gap_1().children(rows).into_any_element())
}
