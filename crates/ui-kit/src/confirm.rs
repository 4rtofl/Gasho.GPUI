// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The dialog that asks to confirm what was picked (gasho-web's `AlertDialog`), and then waits for it to be done: it
//! closes once it is, and says why where it could not be, to be tried again.

use std::pin::Pin;
use std::task::{self, Poll, Waker};

use gpui::{
    AnyElement, App, Context, DismissEvent, EventEmitter, FocusHandle, FontWeight, Pixels, Render, SharedString,
    Stateful, Task, Window, div, prelude::*, px,
};
use web_time::Instant;

use super::anim::{HoverColors, HoverColorsExt, Hovered};
use super::modal::{DEFAULT_WIDTH, Modal, ModalStop};
use super::tab_stops::{BUTTON_KEYS, Stop, pressable};
use super::texts;
use super::theme::{
    DESTRUCTIVE, FOREGROUND, HIGHLIGHT, MUTED_FG, RADIUS_LG, RED_600, Shade, TwText as _, alpha, border, button, rgb,
};

/// red-500, the ground of the button that removes under the pointer: in Light a deeper one than red-600, for its white
/// words to be read as well.
const DANGER_HOVER: Shade = Shade::new(0xfb2c36, 0xc10007);

/// What an [`AsyncConfirmDialog`] says of what it asks to confirm.
#[derive(Clone)]
pub struct ConfirmText {
    /// What it asks (「セッションを削除しますか？」).
    pub title: SharedString,
    /// Its button that does it (「削除する」).
    pub confirm: SharedString,
    /// The same button while it is being done (「削除しています…」).
    pub working: SharedString,
}

/// What an [`AsyncConfirmDialog`] says as it is drawn, where that changes while it is open.
pub struct ConfirmNow {
    pub text: ConfirmText,
    /// Whether it can be confirmed: its button is disabled, and Tab passes over it, while there is nothing to do.
    pub ready: bool,
}

/// What came of confirming it.
pub enum Confirmed {
    /// Nothing was begun: the dialog is as it was, to be confirmed again.
    NotStarted,
    /// It is being done. A task that is ready already is over at once, with nothing said of it being done.
    Started(Task<Result<(), Failure>>),
}

/// Why what was confirmed could not be done.
#[derive(Clone, Debug, PartialEq)]
pub enum Failure {
    /// What the dialog says of it, over its buttons.
    Said(SharedString),
    /// Its body tells it.
    InBody,
}

impl From<SharedString> for Failure {
    fn from(said: SharedString) -> Self {
        Self::Said(said)
    }
}

enum Progress {
    Asking,
    /// Being done: dropped with the dialog, which then hears nothing of how it went.
    Working {
        _task: Task<()>,
    },
    Failed(Failure),
}

type Now = Box<dyn Fn(&App) -> ConfirmNow>;
type Run = Box<dyn Fn(&mut Window, &mut App) -> Confirmed>;
type Body = Box<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// Asks to confirm, in a [`ModalHost`](super::modal::ModalHost), what its `run` does.
pub struct AsyncConfirmDialog {
    now: Now,
    /// Of its own, in place of 「キャンセル」.
    cancel_label: Option<SharedString>,
    danger: bool,
    body: Option<Body>,
    controls: Vec<Stop>,
    run: Run,
    progress: Progress,
    /// Where it stands among the dialogs of its screen: what it is, and how wide.
    frame: Option<(SharedString, Pixels)>,
    /// It is not confirmed before then, nor by a press that began before.
    shut_until: Option<Instant>,
    /// The press on it now began while it was shut.
    early: bool,
    cancel: Stop,
    confirm: Stop,
}

impl EventEmitter<DismissEvent> for AsyncConfirmDialog {}

impl AsyncConfirmDialog {
    /// `run` starts what is confirmed.
    pub fn new(text: ConfirmText, run: impl Fn(&mut Window, &mut App) -> Confirmed + 'static, cx: &App) -> Self {
        Self {
            now: Box::new(move |_| ConfirmNow {
                text: text.clone(),
                ready: true,
            }),
            cancel_label: None,
            danger: false,
            body: None,
            controls: Vec::new(),
            run: Box::new(run),
            progress: Progress::Asking,
            frame: None,
            shut_until: None,
            early: false,
            cancel: Stop::new(cx),
            confirm: Stop::new(cx),
        }
    }

    /// What it says asked anew each time it is drawn, in place of the text it was made with.
    pub fn now(mut self, now: impl Fn(&App) -> ConfirmNow + 'static) -> Self {
        self.now = Box::new(now);
        self
    }

    /// `what` it is among the dialogs of its screen, and how wide: opened in place of another of the same name, it does
    /// not come in again.
    pub fn frame(mut self, what: impl Into<SharedString>, width: Pixels) -> Self {
        self.frame = Some((what.into(), width));
        self
    }

    /// It opens as one that failed, for why it was not done before it was asked again.
    pub fn failed(mut self, why: impl Into<Failure>) -> Self {
        self.progress = Progress::Failed(why.into());
        self
    }

    /// It is not confirmed until `then`: a press meant for what was there before it is no answer, though it ends later.
    pub fn shut_until(mut self, then: Instant) -> Self {
        self.shut_until = Some(then);
        self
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
            Progress::Failed(Failure::Said(error)) => Some(error),
            Progress::Failed(Failure::InBody) | Progress::Asking | Progress::Working { .. } => None,
        }
    }

    /// Does what it asks to confirm, as its button does, unless it is being done or cannot be.
    pub fn confirm(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy() || self.is_shut(cx) || !(self.now)(cx).ready {
            return;
        }
        let Confirmed::Started(mut run) = (self.run)(window, cx) else {
            return;
        };
        if let Poll::Ready(result) = Pin::new(&mut run).poll(&mut task::Context::from_waker(Waker::noop())) {
            return self.done(result, cx);
        }
        let task = cx.spawn(async move |this, cx| {
            let result = run.await;
            // The dialog has gone, and with it who would be told.
            let _ = this.update(cx, |this, cx| this.done(result, cx));
        });
        self.progress = Progress::Working { _task: task };
        cx.notify();
    }

    /// Its controls in the order Tab goes through them, by what they are (`body`, `cancel`, `confirm`), each with its
    /// focus and whether it can be used now.
    #[cfg(any(test, feature = "test-support"))]
    pub fn named_stops(&self, cx: &App) -> Vec<(&'static str, FocusHandle, bool)> {
        let names = (self.controls.iter().map(|_| "body")).chain(["cancel", "confirm"]);
        names
            .zip(self.stops(cx))
            .map(|(name, stop)| (name, stop.focus(cx), stop.usable()))
            .collect()
    }

    fn done(&mut self, result: Result<(), Failure>, cx: &mut Context<Self>) {
        self.progress = match result {
            Ok(()) => {
                cx.emit(DismissEvent);
                Progress::Asking
            }
            Err(failure) => Progress::Failed(failure),
        };
        cx.notify();
    }

    fn is_shut(&self, cx: &App) -> bool {
        self.shut_until
            .is_some_and(|then| cx.background_executor().now() < then)
    }
}

impl Modal for AsyncConfirmDialog {
    fn stops(&self, cx: &App) -> Vec<ModalStop> {
        let free = !self.busy();
        let ready = free && (self.now)(cx).ready;
        self.controls
            .iter()
            .chain([&self.cancel])
            .map(|stop| ModalStop::control(stop).usable_if(free))
            .chain([ModalStop::control(&self.confirm).usable_if(ready)])
            .collect()
    }

    /// Its cancel, so that Enter pressed once too often does nothing.
    fn opens_on(&self, _: &App) -> FocusHandle {
        self.cancel.focus.clone()
    }

    fn busy(&self) -> bool {
        matches!(self.progress, Progress::Working { .. })
    }

    fn width(&self) -> Pixels {
        self.frame.as_ref().map_or(DEFAULT_WIDTH, |(_, width)| *width)
    }

    fn named(&self) -> Option<SharedString> {
        self.frame.as_ref().map(|(what, _)| what.clone())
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
        let ConfirmNow { text, ready } = (self.now)(cx);
        let ready = free && ready;
        let label = if free { text.confirm } else { text.working };
        let confirm = if self.danger {
            danger_button(label, ready)
        } else {
            button("confirm-run", label, ready)
                .h(px(36.))
                .px(px(14.))
                .rounded(px(RADIUS_LG))
        };
        let body = self.body.as_ref().map(|body| body(window, cx));
        let error = self.error().cloned();
        let cancel = (self.cancel_label.clone()).unwrap_or_else(|| texts::text("common-cancel"));
        let act = |usable: bool, act: fn(&mut Self, &mut Window, &mut Context<Self>)| {
            let this = cx.weak_entity();
            usable.then_some(move |window: &mut Window, cx: &mut App| {
                // Pressed, it is drawn, and so is there.
                let _ = this.update(cx, |this, cx| act(this, window, cx));
            })
        };
        div()
            .capture_any_mouse_down(cx.listener(|this, _, _, cx| this.early = this.is_shut(cx)))
            .flex()
            .flex_col()
            .child(div().tw_text_base().font_weight(FontWeight::SEMIBOLD).child(text.title))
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
                        act(free, |_, _, cx| cx.emit(DismissEvent)),
                    ))
                    .child(pressable(
                        self.confirm.drawn(confirm).debug_selector(|| "confirm-run".into()),
                        &self.confirm.focus,
                        BUTTON_KEYS,
                        act(ready, |this, window, cx| {
                            if !std::mem::take(&mut this.early) {
                                this.confirm(window, cx);
                            }
                        }),
                    )),
            )
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests;
