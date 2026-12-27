// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The dialog that asks to confirm what was picked (gasho-web's `AlertDialog`), and then waits for it to be done: it
//! closes once it is, and says why where it could not be, to be tried again.

use gpui::{
    AnyElement, App, Context, DismissEvent, EventEmitter, FocusHandle, FontWeight, Render, SharedString, Stateful,
    Task, Window, div, prelude::*, px,
};

use super::anim::{HoverColors, HoverColorsExt, Hovered};
use super::modal::{Modal, ModalStop};
use super::tab_stops::{BUTTON_KEYS, Stop, pressable};
use super::texts;
use super::theme::{
    DESTRUCTIVE, FOREGROUND, HIGHLIGHT, MUTED_FG, RADIUS_LG, RED_600, Shade, TwText as _, alpha, border, button, rgb,
};

/// red-500, the ground of the button that removes under the pointer: in Light a deeper one than red-600, for its white
/// words to be read as well.
const DANGER_HOVER: Shade = Shade::new(0xfb2c36, 0xc10007);

/// What an [`AsyncConfirmDialog`] says of what it asks to confirm.
pub struct ConfirmText {
    /// What it asks (「セッションを削除しますか？」).
    pub title: SharedString,
    /// Its button that does it (「削除する」).
    pub confirm: SharedString,
    /// The same button while it is being done (「削除しています…」).
    pub working: SharedString,
}

enum Progress {
    Asking,
    /// Being done: dropped with the dialog, which then hears nothing of how it went.
    Working {
        _task: Task<()>,
    },
    Failed(SharedString),
}

type Run = Box<dyn Fn(&mut Window, &mut App) -> Task<Result<(), SharedString>>>;
type Body = Box<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// Asks to confirm, in a [`ModalHost`](super::modal::ModalHost), what its `run` does.
pub struct AsyncConfirmDialog {
    text: ConfirmText,
    /// Of its own, in place of 「キャンセル」.
    cancel_label: Option<SharedString>,
    danger: bool,
    body: Option<Body>,
    controls: Vec<Stop>,
    run: Run,
    progress: Progress,
    cancel: Stop,
    confirm: Stop,
}

impl EventEmitter<DismissEvent> for AsyncConfirmDialog {}

impl AsyncConfirmDialog {
    /// `run` starts what is confirmed; its error is what the dialog says of the failure.
    pub fn new(
        text: ConfirmText,
        run: impl Fn(&mut Window, &mut App) -> Task<Result<(), SharedString>> + 'static,
        cx: &App,
    ) -> Self {
        Self {
            text,
            cancel_label: None,
            danger: false,
            body: None,
            controls: Vec::new(),
            run: Box::new(run),
            progress: Progress::Asking,
            cancel: Stop::new(cx),
            confirm: Stop::new(cx),
        }
    }

    /// Its button that does it in red, of what removes something.
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    /// Another label than 「キャンセル」.
    pub fn cancel_label(mut self, label: impl Into<SharedString>) -> Self {
        self.cancel_label = Some(label.into());
        self
    }

    /// What it says under its title, made anew each time it is drawn.
    pub fn body(mut self, body: impl Fn(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        self.body = Some(Box::new(body));
        self
    }

    /// The controls its body draws (a checkbox), which Tab comes to before its buttons.
    pub fn controls(mut self, controls: impl IntoIterator<Item = Stop>) -> Self {
        self.controls.extend(controls);
        self
    }

    /// Why it could not be done, when it was tried last.
    pub fn error(&self) -> Option<&SharedString> {
        match &self.progress {
            Progress::Failed(error) => Some(error),
            Progress::Asking | Progress::Working { .. } => None,
        }
    }

    fn start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy() {
            return;
        }
        let run = (self.run)(window, cx);
        let task = cx.spawn(async move |this, cx| {
            let result = run.await;
            // The dialog has gone, and with it who would be told.
            let _ = this.update(cx, |this, cx| {
                match result {
                    Ok(()) => {
                        this.progress = Progress::Asking;
                        cx.emit(DismissEvent);
                    }
                    Err(error) => this.progress = Progress::Failed(error),
                }
                cx.notify();
            });
        });
        self.progress = Progress::Working { _task: task };
        cx.notify();
    }
}

impl Modal for AsyncConfirmDialog {
    fn stops(&self, _: &App) -> Vec<ModalStop> {
        self.controls
            .iter()
            .chain([&self.cancel, &self.confirm])
            .map(|stop| ModalStop::control(stop).usable_if(!self.busy()))
            .collect()
    }

    /// Its cancel, so that Enter pressed once too often does nothing.
    fn opens_on(&self, _: &App) -> FocusHandle {
        self.cancel.focus.clone()
    }

    fn busy(&self) -> bool {
        matches!(self.progress, Progress::Working { .. })
    }
}

/// The button that leaves things as they are.
fn cancel_button(label: SharedString, enabled: bool) -> Hovered<Stateful<gpui::Div>> {
    let hovered = alpha(HIGHLIGHT(), if enabled { 0xff } else { 0 });
    confirm_base("confirm-cancel", label, enabled)
        .border_1()
        .border_color(border())
        .text_color(FOREGROUND())
        .hover_colors(HoverColors::default().bg(alpha(HIGHLIGHT(), 0), hovered))
}

/// The button that removes, in red.
fn danger_button(label: SharedString, enabled: bool) -> Hovered<Stateful<gpui::Div>> {
    confirm_base("confirm-run", label, enabled)
        .text_color(rgb(0xffffff))
        .hover_colors(HoverColors::default().bg(rgb(RED_600), if enabled { rgb(DANGER_HOVER) } else { rgb(RED_600) }))
}

fn confirm_base(id: &'static str, label: SharedString, enabled: bool) -> Stateful<gpui::Div> {
    div()
        .id(id)
        .h(px(36.))
        .px(px(14.))
        .flex()
        .flex_none()
        .whitespace_nowrap()
        .items_center()
        .justify_center()
        .rounded(px(RADIUS_LG))
        .tw_text_sm()
        .font_weight(FontWeight::MEDIUM)
        .child(label)
        .when(!enabled, |b| b.opacity(0.5))
        .when(enabled, |b| b.cursor_pointer())
}

impl Render for AsyncConfirmDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let free = !self.busy();
        let label = if free { &self.text.confirm } else { &self.text.working }.clone();
        let confirm = if self.danger {
            danger_button(label, free)
        } else {
            button("confirm-run", label, free)
                .h(px(36.))
                .px(px(14.))
                .rounded(px(RADIUS_LG))
        };
        let body = self.body.as_ref().map(|body| body(window, cx));
        let error = self.error().cloned();
        let cancel = (self.cancel_label.clone()).unwrap_or_else(|| texts::text("common-cancel"));
        let act = |act: fn(&mut Self, &mut Window, &mut Context<Self>)| {
            let this = cx.weak_entity();
            free.then_some(move |window: &mut Window, cx: &mut App| {
                // Pressed, it is drawn, and so is there.
                let _ = this.update(cx, |this, cx| act(this, window, cx));
            })
        };
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .tw_text_base()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.text.title.clone()),
            )
            .children(body.map(|body| {
                div()
                    .debug_selector(|| "confirm-says".into())
                    .mt_2()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .tw_text_sm()
                    .text_color(MUTED_FG())
                    .child(body)
            }))
            .children(error.map(|error| {
                div()
                    .debug_selector(|| "confirm-error".into())
                    .mt_3()
                    .tw_text_sm()
                    .text_color(DESTRUCTIVE())
                    .child(error)
            }))
            .child(
                div()
                    .mt_5()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(pressable(
                        self.cancel
                            .drawn(cancel_button(cancel, free))
                            .debug_selector(|| "confirm-cancel".into()),
                        &self.cancel.focus,
                        BUTTON_KEYS,
                        act(|_, _, cx| cx.emit(DismissEvent)),
                    ))
                    .child(pressable(
                        self.confirm.drawn(confirm).debug_selector(|| "confirm-run".into()),
                        &self.confirm.focus,
                        BUTTON_KEYS,
                        act(Self::start),
                    )),
            )
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests;
