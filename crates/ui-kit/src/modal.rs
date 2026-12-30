// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A dialog over the screen, as gasho-web's are (Radix's `Dialog`): the window dimmed under it, the focus and Tab kept
//! in it, Esc and a press beside it closing it unless it waits for an answer, and the focus given back to what had it
//! as it closes.
//!
//! A screen keeps one [`ModalHost`], draws it as its last child, and [opens](ModalHost::open) a [`Modal`] in it. Keys
//! the dialog has no use for go on to the screen, whose shortcuts tell by [`ModalHost::is_open`] whether they are to
//! act.

use gpui::{
    AnyView, App, Context, DismissEvent, ElementId, Entity, EventEmitter, FocusHandle, Focusable, KeyDownEvent,
    MouseButton, Pixels, Render, ScrollHandle, SharedString, Subscription, Window, deferred, div, prelude::*, px, rgba,
};

use super::input::TextInput;
use super::scrollbar::ScrollbarsExt;
use super::tab_stops::{Stop, reveal};
use super::theme::{FOREGROUND, RADIUS_2XL, SURFACE, TwShadow, TwText as _, border};
use super::touch::{self, ScrollsDown as _};
use super::{enter, focus_ring};

/// Where a dialog is drawn among what is deferred: over the popovers (1).
pub const PRIORITY: usize = 2;

/// The black at 50% the window is dimmed with (`bg-black/50`, `DIALOG_OVERLAY`).
const BACKDROP: u32 = 0x00000080;

/// How far a dialog stays from the window's edges (`p-4`).
const MARGIN: Pixels = px(16.);

/// How wide a dialog is unless it says ([`Modal::width`]).
pub const DEFAULT_WIDTH: Pixels = px(448.);

/// What a [`ModalHost`] shows. It asks to be closed by emitting [`DismissEvent`].
pub trait Modal: Render + EventEmitter<DismissEvent> {
    /// What Tab goes through in it, in the order they show.
    fn stops(&self, cx: &App) -> Vec<ModalStop>;

    /// What has the focus as it opens.
    fn opens_on(&self, cx: &App) -> FocusHandle;

    /// Whether it waits for an answer: it stays open to show it.
    fn busy(&self) -> bool {
        false
    }

    /// How wide it is, where the window has the room.
    fn width(&self) -> Pixels {
        DEFAULT_WIDTH
    }

    /// What it is among the dialogs of its screen, if it says: one opened in place of another of the same name stands
    /// where that one stood, and does not come in again.
    fn named(&self) -> Option<SharedString> {
        None
    }
}

/// A place Tab goes to in a [`Modal`].
pub struct ModalStop {
    kind: StopKind,
    usable: bool,
}

enum StopKind {
    Control(Stop),
    Field(Entity<TextInput>),
}

impl ModalStop {
    /// A button or another control, drawn by `stop`.
    pub fn control(stop: &Stop) -> Self {
        Self {
            kind: StopKind::Control(stop.clone()),
            usable: true,
        }
    }

    /// A text field. While its IME converts, Esc and Tab are the IME's.
    pub fn field(field: &Entity<TextInput>) -> Self {
        Self {
            kind: StopKind::Field(field.clone()),
            usable: true,
        }
    }

    /// Passed over by Tab unless `usable`, as a disabled button is.
    pub fn usable_if(mut self, usable: bool) -> Self {
        self.usable = usable;
        self
    }

    #[cfg(any(test, feature = "test-support"))]
    pub(super) fn usable(&self) -> bool {
        self.usable
    }

    pub(super) fn focus(&self, cx: &App) -> FocusHandle {
        match &self.kind {
            StopKind::Control(stop) => stop.focus.clone(),
            StopKind::Field(field) => field.focus_handle(cx),
        }
    }
}

/// The stop Tab goes to from the one at `at` (Shift+Tab: back), round the ends and past those that cannot be used now:
/// from none, the first one (Shift+Tab: the last). `None` when none can be used.
fn next_stop(stops: &[ModalStop], at: Option<usize>, back: bool) -> Option<&ModalStop> {
    let len = stops.len();
    let from = at.unwrap_or(if back { 0 } else { len.checked_sub(1)? });
    (1..=len)
        .map(|step| &stops[if back { from + len - step } else { from + step } % len])
        .find(|stop| stop.usable)
}

/// A [`Modal`] of any type.
trait AnyModal {
    fn view(&self) -> AnyView;
    fn stops(&self, cx: &App) -> Vec<ModalStop>;
    fn busy(&self, cx: &App) -> bool;
    fn width(&self, cx: &App) -> Pixels;
    fn named(&self, cx: &App) -> Option<SharedString>;
}

impl<M: Modal> AnyModal for Entity<M> {
    fn view(&self) -> AnyView {
        self.clone().into()
    }

    fn stops(&self, cx: &App) -> Vec<ModalStop> {
        self.read(cx).stops(cx)
    }

    fn busy(&self, cx: &App) -> bool {
        self.read(cx).busy()
    }

    fn width(&self, cx: &App) -> Pixels {
        self.read(cx).width()
    }

    fn named(&self, cx: &App) -> Option<SharedString> {
        self.read(cx).named()
    }
}

struct Open {
    modal: Box<dyn AnyModal>,
    /// What had the focus before it.
    opener: Option<FocusHandle>,
    scroll: ScrollHandle,
    _subscriptions: [Subscription; 2],
}

/// Shows one [`Modal`] at a time over the screen that draws it.
pub struct ModalHost {
    /// The screen's own focus, around all it draws.
    screen: FocusHandle,
    /// The dialog's own focus, for when nothing in it has it: Esc and Tab still come to the dialog.
    panel: FocusHandle,
    open: Option<Open>,
}

impl ModalHost {
    /// `screen` is the focus of an element around what may open a dialog: it gets the keys as a dialog closes whose
    /// opener has gone.
    pub fn new(screen: FocusHandle, cx: &mut Context<Self>) -> Self {
        Self {
            screen,
            panel: cx.focus_handle(),
            open: None,
        }
    }

    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Opens `modal`, in place of the one open if there is one, whose opener it keeps.
    pub fn open<M: Modal>(&mut self, modal: Entity<M>, window: &mut Window, cx: &mut Context<Self>) {
        let opener = window.focused(cx);
        self.open_from(modal, opener, window, cx);
    }

    /// [`Self::open`], giving the focus back to `opener` and not to what has it now, which goes as the dialog opens (a
    /// menu's row).
    pub fn open_from<M: Modal>(
        &mut self,
        modal: Entity<M>,
        opener: Option<FocusHandle>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let named = modal.read(cx).named();
        let (opener, scroll) = match self.open.take() {
            Some(open) => {
                let same = named.is_some() && open.modal.named(cx) == named;
                (open.opener, same.then_some(open.scroll))
            }
            None => (opener, None),
        };
        let first = modal.read(cx).opens_on(cx);
        let subscriptions = [
            cx.subscribe_in(&modal, window, |this, _, _: &DismissEvent, window, cx| {
                this.close(window, cx);
            }),
            cx.on_focus_lost(window, |this, window, cx| window.focus(&this.panel, cx)),
        ];
        self.open = Some(Open {
            modal: Box::new(modal),
            opener,
            scroll: scroll.unwrap_or_default(),
            _subscriptions: subscriptions,
        });
        focus_ring::focus_by_last_input(&first, window, cx);
        cx.notify();
    }

    /// Closes the dialog open, unless it waits for an answer.
    pub fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(open) = self.open.take_if(|open| !open.modal.busy(cx)) else {
            return;
        };
        let back = open.opener.filter(|opener| self.screen.contains(opener, window));
        focus_ring::focus_by_last_input(back.as_ref().unwrap_or(&self.screen), window, cx);
        cx.notify();
    }

    /// Closes the dialog open though it waits for an answer, which no longer comes to anyone: what it was over has gone
    /// (a sign-out), or another takes its place. What had the focus before it is the caller's to give it back to.
    pub fn close_though_busy(&mut self, cx: &mut Context<Self>) -> Option<FocusHandle> {
        let open = self.open.take()?;
        cx.notify();
        open.opener
    }

    /// Whether the dialog open has the focus, in it or as a whole.
    pub fn has_focus(&self, window: &Window, cx: &App) -> bool {
        self.open.as_ref().is_some_and(|open| {
            self.panel.is_focused(window)
                || open
                    .modal
                    .stops(cx)
                    .iter()
                    .any(|stop| stop.focus(cx).is_focused(window))
        })
    }

    /// Moves the focus to the next stop of the dialog, never out of it.
    fn tab(&self, back: bool, window: &mut Window, cx: &mut App) {
        let Some(open) = &self.open else {
            return;
        };
        let stops = open.modal.stops(cx);
        let at = stops.iter().position(|stop| stop.focus(cx).is_focused(window));
        if let Some(next) = next_stop(&stops, at, back) {
            if let StopKind::Control(stop) = &next.kind {
                reveal(stop.bounds(), [&open.scroll]);
            }
            focus_ring::focus_by_last_input(&next.focus(cx), window, cx);
        }
    }

    /// Whether the dialog's field with the focus has what the IME is converting: the keys are the IME's, and the screen
    /// they go on to is to leave them alone.
    pub fn composing(&self, window: &Window, cx: &App) -> bool {
        self.open.as_ref().is_some_and(|open| {
            open.modal.stops(cx).iter().any(|stop| match &stop.kind {
                StopKind::Field(field) => stop.focus(cx).is_focused(window) && field.read(cx).is_composing(),
                StopKind::Control(_) => false,
            })
        })
    }
}

impl Render for ModalHost {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(open) = &self.open else {
            return gpui::Empty.into_any_element();
        };
        let view = open.modal.view();
        // Of each dialog its own: one that opens in place of another comes in anew, unless it is named the same.
        let of = open
            .modal
            .named(cx)
            .unwrap_or_else(|| view.entity_id().to_string().into());
        let named = |part: &str| -> ElementId { SharedString::from(format!("modal-{of}-{part}")).into() };
        let (overlay_id, panel_id, enter_id, backdrop_id) =
            (named("overlay"), named("panel"), named("enter"), named("backdrop"));
        let panel = focus_ring::watch_pointer(div())
            .id(panel_id)
            .debug_selector(|| "modal-panel".into())
            .occlude()
            .min_h_0()
            .scroll_down()
            .track_scroll(&open.scroll)
            .p_5()
            // The face draws the border: this keeps its place.
            .border_1()
            .border_color(gpui::transparent_black())
            .text_color(FOREGROUND())
            .tw_text_sm()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(view)
            .scrollbars()
            .inside_corners(RADIUS_2XL, RADIUS_2XL, 1.)
            .handle(&open.scroll);
        let overlay = div()
            .id(overlay_id)
            .occlude()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .p(MARGIN)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, window, cx| this.close(window, cx)),
            )
            // Before a field in it, which would take Tab for itself.
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "tab" && !this.composing(window, cx) {
                    this.tab(event.keystroke.modifiers.shift, window, cx);
                    cx.stop_propagation();
                }
            }))
            // After what is in it, which may have something of its own to close.
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" && !this.composing(window, cx) {
                    this.close(window, cx);
                    cx.stop_propagation();
                }
            }))
            // Not on the panel, which a press on its text would then give the focus.
            .child(div().absolute().size_0().track_focus(&self.panel))
            .child(enter::panel(
                enter_id,
                div()
                    .w(open.modal.width(cx))
                    .max_w_full()
                    .max_h_full()
                    .flex()
                    .flex_col(),
                div()
                    .rounded(px(RADIUS_2XL))
                    .border_1()
                    .border_color(border())
                    .bg(SURFACE())
                    .shadow(TwShadow::Xl2.layers()),
                panel,
            ));
        deferred(enter::backdrop(
            backdrop_id,
            touch::to_edges(overlay, MARGIN),
            rgba(BACKDROP),
        ))
        .with_priority(PRIORITY)
        .into_any_element()
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests;
