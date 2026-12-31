// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! gasho-web's `UndoToast` (`components/ui/undo-toast.tsx`): egpui's, a notice at the bottom of the page with
//! 「元に戻す」 and a bar that counts down. What was done is done by the caller once the count ends (`on_expire`, also
//! as × is pressed), or never where 「元に戻す」 is pressed (`on_undo`, after which the caller says so with
//! [`UndoToast::restore`]).
//!
//! It is a view of its own, so that the count draws it alone, and the caller drops it as soon as the count ends.
//! The count lasts only while the toast is drawn: a caller that stops drawing it does at once what waits.

use std::rc::Rc;
use std::time::Duration;

use egpui::motion::Tween;
use egpui::undo_toast::{UndoToast as EgpuiUndoToast, UndoToastColors, UndoToastMetrics};
use gasho_gpui::i18n;
use gpui::{
    App, Context, FocusHandle, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, prelude::*, px,
};

use super::dialogs::MODAL_PRIORITY;
use super::theme::{BACKGROUND, EMERALD_400, FOREGROUND, HIGHLIGHT, MUTED_FG, RING, alpha, rgb};

/// What is done as 「元に戻す」 is pressed, or as the count ends.
pub(super) type Act = Rc<dyn Fn(&mut Window, &mut App)>;

/// A notice that what was done can be undone until its count ends.
pub(super) struct UndoToast {
    title: SharedString,
    restored_message: SharedString,
    /// 「元に戻す」 was pressed: it says `restored_message`, and counts no more.
    restored: bool,
    duration: Duration,
    /// What lies left of the page, such as the sidebar: egpui centers the toast in the window, this moves it to the
    /// middle of the page.
    beside: f32,
    on_undo: Act,
    on_expire: Act,
    focus: FocusHandle,
}

impl UndoToast {
    /// A toast saying `title`, which counts down `duration` from now.
    pub(super) fn new(
        title: impl Into<SharedString>,
        restored_message: impl Into<SharedString>,
        duration: Duration,
        on_undo: Act,
        on_expire: Act,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            title: title.into(),
            restored_message: restored_message.into(),
            restored: false,
            duration,
            beside: 0.,
            on_undo,
            on_expire,
            focus: cx.focus_handle().tab_stop(false),
        }
    }

    /// Whether any control inside the toast currently holds focus.
    pub(super) fn focused(&self, window: &Window, cx: &App) -> bool {
        self.focus.contains_focused(window, cx)
    }

    /// The page starts `beside` from the window's left.
    pub(super) fn set_beside(&mut self, beside: f32, cx: &mut Context<Self>) {
        if self.beside != beside {
            self.beside = beside;
            cx.notify();
        }
    }

    /// It says that what was done is back, and counts no more (`restored`).
    pub(super) fn restore(&mut self, cx: &mut Context<Self>) {
        self.restored = true;
        cx.notify();
    }
}

impl Render for UndoToast {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (on_undo, on_expire, restored) = (self.on_undo.clone(), self.on_expire.clone(), self.restored);
        div().track_focus(&self.focus).child(
            EgpuiUndoToast::new("undo-toast")
                .left(px(self.beside / 2.))
                .title(self.title.clone())
                .description("")
                .undo_label(i18n::text("app-undo"))
                .restored_message(self.restored_message.clone())
                .restored(restored)
                .show_close_when_restored(false)
                .duration(self.duration)
                .pause_on_focus(true)
                .act_on_key_down(true)
                .priority(MODAL_PRIORITY)
                .metrics(metrics)
                .colors(colors)
                .motion(|m| {
                    m.hover = Some(Tween::TAILWIND);
                    m.restored_pop = false;
                })
                .on_undo(move |window, cx| on_undo(window, cx))
                // egpui also dismisses what was restored once it has said so: the caller takes that one away itself.
                .on_dismiss(move |window, cx| {
                    if !restored {
                        on_expire(window, cx);
                    }
                }),
        )
    }
}

fn metrics(m: &mut UndoToastMetrics) {
    // `w-full max-w-sm p-3.5`, its words `text-sm`.
    m.max_width = 384.;
    m.min_width = Some(0.);
    m.fill_width = true;
    m.padding = Some(14.);
    m.side_margin = 16.;
    m.title_size = 14.;
    m.title_line_height = 20.;
    m.title_weight = gpui::FontWeight::NORMAL;
    m.text_padding_right = 0.;
    m.rounded_progress = true;
    m.enter_scale = 0.96;
    m.focus_ring_width = 2.;
    m.focus_ring_offset = 0.;
}

fn colors(c: &mut UndoToastColors) {
    c.icon_background = HIGHLIGHT().into();
    c.restored_icon = FOREGROUND().into();
    c.undo_background_hover = HIGHLIGHT().into();
    c.undo_icon = MUTED_FG().into();
    c.close_icon = MUTED_FG().into();
    c.close_icon_hover = FOREGROUND().into();
    c.close_background_hover = HIGHLIGHT().into();
    c.progress_track = BACKGROUND().into();
    c.progress = rgb(EMERALD_400).into();
    c.focus_ring = alpha(RING(), 0x80).into();
}
