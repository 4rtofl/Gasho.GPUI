// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The text of a session's screen picked out with the mouse and copied: which of its texts a press picks from, the
//! conversation, the cards over the message box or a file, and the view that draws what is picked of the conversation.
//! The picks themselves are gasho-gpui-ui-kit's (`text_picks`).

use gpui::{
    App, Context, DispatchPhase, IntoElement, MouseButton, MouseDownEvent, Render, Styled, TouchDragEvent, TouchPhase,
    WeakEntity, Window, canvas,
};

pub(super) use gasho_gpui_ui_kit::text_picks::*;

use super::{Detail, Root, trial};

impl Root {
    /// A press on what lies over the conversation, which the mouse finds first ([`super::parts`]): the message box, the
    /// cards over it and the way to the latest message. gpui tells what is painted last of a press first, so the press
    /// is stopped here before what is hidden under them takes it, and does what one in the conversation does besides.
    pub(super) fn press_over_conversation(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.stop_propagation();
        if super::trial::press_beside_plugin_views(self, event.click_count, cx) {
            return;
        }
        self.let_go_of_text(cx);
        if self.terminal_focused(window, cx) {
            window.focus(&self.focus, cx);
        }
    }

    /// As [`Root::press_over_conversation`], for a finger put down on what this is drawn in, all of it: nothing hidden
    /// under it is dragged, nor turned by a finger that goes across. The finger scrolls or taps as elsewhere.
    pub(super) fn touch_over_conversation() -> impl IntoElement {
        canvas(
            |_, _, _| {},
            |bounds, (), window, _| {
                window.on_mouse_event(move |event: &TouchDragEvent, phase, _, cx| {
                    if phase == DispatchPhase::Bubble
                        && event.phase == TouchPhase::Started
                        && bounds.contains(&event.position)
                    {
                        cx.stop_propagation();
                    }
                });
                #[cfg(feature = "canary")]
                window.on_mouse_event(move |event: &gpui::ScrollEvent, phase, _, cx| {
                    if phase == DispatchPhase::Bubble
                        && event.source == gpui::ScrollSource::Touch
                        && event.delta.pixel_delta(gpui::px(1.)).x != gpui::px(0.)
                        && bounds.contains(&event.position)
                    {
                        cx.stop_propagation();
                    }
                });
            },
        )
        .absolute()
        .inset_0()
    }

    /// A press in the cards over the message box starts picking their text, as [`Root::press_text`] does the
    /// conversation's; in a field of theirs, the field picks its own.
    pub(super) fn press_card_text(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let in_field = self.form_fields(cx).any(|field| field.read(cx).selecting());
        self.let_go_of_text(cx);
        let Some(detail) = self.detail_ref() else {
            return;
        };
        if in_field {
            detail.card_picks.clear();
        } else {
            // A button or an answer pressed twice picks no word of the text nearest to it.
            let clicks = if detail.card_picks.on_text(event.position) {
                event.click_count
            } else {
                1
            };
            (detail.card_picks).press(event.position, event.modifiers.shift, clicks);
        }
        if self.terminal_focused(window, cx) || super::trial::file_text_focused(self, window, cx) {
            window.focus(&self.focus, cx);
        }
        cx.notify();
    }

    /// A press out of the cards lets go of what was picked of them.
    pub(super) fn press_out_of_card(&mut self, event: &MouseDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        if event.button == MouseButton::Left {
            self.let_go_of_card(cx);
        }
    }

    pub(super) fn let_go_of_card(&mut self, cx: &mut Context<Self>) {
        if self.detail_ref().is_some_and(|detail| detail.card_picks.clear()) {
            cx.notify();
        }
    }

    /// What is picked of the conversation, of the cards over the message box, or of the file shown as Markdown: of one
    /// of them, as a press in one lets go of what was picked of the others.
    pub(super) fn picked_text(&self, cx: &App) -> Option<String> {
        let picked = |detail: &Detail| detail.text_picks.text().or_else(|| detail.card_picks.text());
        // A plugin's view is over them, and keeps what was picked of the conversation as it is pressed.
        (trial::plugin_picked_text(self, cx))
            .or_else(|| self.details().find_map(picked))
            .or_else(|| self.dock.read(cx).files.picked_text())
    }
}

/// Draws what is picked of the conversation over it, and moves the pick's end as the pointer drags it: a view of its
/// own, which the pick's changes draw again, and not the conversation.
pub(super) struct Layer {
    root: WeakEntity<Root>,
}

impl Layer {
    pub(super) fn new(root: WeakEntity<Root>) -> Self {
        Self { root }
    }
}

impl Render for Layer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(all(test, target_os = "linux"))]
        super::parts::drawn::count(cx.entity_id());
        let picks =
            (self.root.upgrade()).and_then(|root| root.read(cx).detail_ref().map(|detail| detail.text_picks.clone()));
        canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                if let Some(picks) = picks {
                    picks.paint(window);
                    picks.listen(window);
                }
            },
        )
        .absolute()
        .inset_0()
    }
}

#[cfg(all(test, target_os = "linux"))]
mod window_tests;
