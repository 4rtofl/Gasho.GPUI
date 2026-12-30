// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The notices at the bottom of the screen, as gasho-web's `components/plugin-notices.tsx`: one under the other, the
//! newest last, over the dialogs drawn before them.
//!
//! They are drawn from values, which are the app's to keep: how many show at most, and when each goes
//! (gasho-gpui-core's `NoticeQueue`, which this crate does not know). A screen keeps a [`ToastHandle`], and draws a
//! [`ToastHost`] of the toasts there are, which tells it of what is done to them ([`ToastEvent`]). A toast is not to go
//! while it is held: one [pointed at](ToastEvent::Pointed) has no time to go at until it is [left](ToastEvent::Left),
//! and is then given its whole time again, and so is one that [is held](ToastHandle::is_held) as its time comes.

use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Div, FocusHandle, FontWeight, Pixels, SharedString, Stateful, Window, deferred, div, prelude::*,
    px,
};

use super::anim::HoverColorsExt as _;
use super::icons::icon;
use super::modal::PRIORITY;
use super::tab_stops::{BUTTON_KEYS, pressable};
use super::theme::{
    AMBER_400, EMERALD_400, FOREGROUND, MUTED_FG, RADIUS_MD, RADIUS_XL, RED_400, SECONDARY, SKY_400, SURFACE,
    SURFACE_RAISED, TwShadow, TwText as _, border, rgb,
};
use super::touch::ScrollsDown as _;

/// How wide a toast is at most.
const WIDTH: Pixels = px(384.);

/// The room between two toasts.
const GAP: Pixels = px(8.);

/// What a toast tells of, which its icon shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Info,
    Success,
    Warning,
    Error,
}

impl Tone {
    fn icon(self) -> AnyElement {
        let (name, color) = match self {
            Self::Info => ("info", SKY_400),
            Self::Success => ("circle-check", EMERALD_400),
            Self::Warning => ("triangle-alert", AMBER_400),
            Self::Error => ("circle-alert", RED_400),
        };
        icon(name, 16., rgb(color)).into_any_element()
    }
}

/// What one toast says.
#[derive(Clone, Debug)]
pub struct Toast {
    message: SharedString,
    look: Look,
}

#[derive(Clone, Debug)]
enum Look {
    Line,
    Card {
        tone: Tone,
        detail: Option<SharedString>,
        action: Option<SharedString>,
    },
}

impl Toast {
    /// A card with its icon and a × that closes it.
    pub fn new(tone: Tone, message: impl Into<SharedString>) -> Self {
        Self {
            message: message.into(),
            look: Look::Card {
                tone,
                detail: None,
                action: None,
            },
        }
    }

    /// Words alone, with nothing to press: what is under them is pressed through them, and pointing at them does not
    /// hold them.
    pub fn line(message: impl Into<SharedString>) -> Self {
        Self {
            message: message.into(),
            look: Look::Line,
        }
    }

    /// More of it in small under what it says, which scrolls where it is long. A line has none.
    pub fn detail(mut self, text: impl Into<SharedString>) -> Self {
        if let Look::Card { detail, .. } = &mut self.look {
            *detail = Some(text.into());
        }
        self
    }

    /// A button (「元に戻す」), while it can be pressed. A line has none.
    pub fn action(mut self, label: impl Into<SharedString>) -> Self {
        if let Look::Card { action, .. } = &mut self.look {
            *action = Some(label.into());
        }
        self
    }
}

/// What is done to the toast of an id. The app says what comes of it: the toast itself does not go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastEvent<I> {
    /// Its button is pressed.
    Action(I),
    /// Its × is pressed.
    Close(I),
    /// The pointer came over it.
    Pointed(I),
    /// The pointer left it.
    Left(I),
}

/// What is kept of a card between its drawings.
#[derive(Clone)]
struct Kept<I> {
    id: I,
    /// Which card of the handle it is, from 1: its elements are found by it.
    n: u64,
    pointed: bool,
    /// Around it.
    within: FocusHandle,
    action: FocusHandle,
    close: FocusHandle,
}

struct Cards<I> {
    /// How many there ever were.
    said: u64,
    shown: Vec<Kept<I>>,
}

/// What a screen keeps of the toasts of one [`ToastHost`] between their drawings: which has the pointer or the focus.
pub struct ToastHandle<I>(Rc<RefCell<Cards<I>>>);

impl<I> Clone for ToastHandle<I> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<I> Default for ToastHandle<I> {
    fn default() -> Self {
        Self(Rc::new(RefCell::new(Cards {
            said: 0,
            shown: Vec::new(),
        })))
    }
}

impl<I: Copy + Eq> ToastHandle<I> {
    /// Whether the pointer or the focus is in the toast `id`, which is then not to go yet.
    pub fn is_held(&self, id: I, window: &Window, cx: &App) -> bool {
        let cards = self.0.borrow();
        (cards.shown.iter()).any(|card| card.id == id && (card.pointed || card.within.contains_focused(window, cx)))
    }

    /// Whether the × of the toast `id`, or its button while it has one (`action`), has the focus: not what is around
    /// them, which has it as its words are pressed.
    pub fn control_focused(&self, id: I, action: bool, window: &Window) -> bool {
        let cards = self.0.borrow();
        (cards.shown.iter())
            .filter(|card| card.id == id)
            .any(|card| card.close.is_focused(window) || (action && card.action.is_focused(window)))
    }

    fn set_pointed(&self, id: I, pointed: bool) {
        if let Some(card) = self.0.borrow_mut().shown.iter_mut().find(|card| card.id == id) {
            card.pointed = pointed;
        }
    }

    /// The card `id`, kept from now on if it was not.
    fn card(&self, id: I, cx: &App) -> Kept<I> {
        let mut cards = self.0.borrow_mut();
        if let Some(card) = cards.shown.iter().find(|card| card.id == id) {
            return card.clone();
        }
        cards.said += 1;
        let card = Kept {
            id,
            n: cards.said,
            pointed: false,
            within: cx.focus_handle(),
            action: cx.focus_handle().tab_stop(true),
            close: cx.focus_handle().tab_stop(true),
        };
        cards.shown.push(card.clone());
        card
    }
}

type OnEvent<I> = Rc<dyn Fn(ToastEvent<I>, &mut Window, &mut App)>;

/// The toasts at the bottom of the element it is drawn in, which is the whole window's: at its right, or in the
/// [middle](Self::middle).
///
/// Drawn after a [`ModalHost`](super::modal::ModalHost), they are over its dialog; drawn before it, under it.
#[derive(IntoElement)]
pub struct ToastHost<I: Copy + Eq + 'static> {
    id: SharedString,
    handle: ToastHandle<I>,
    toasts: Vec<(I, Toast)>,
    narrow: bool,
    middle: bool,
    raised: Pixels,
    on_event: OnEvent<I>,
}

impl<I: Copy + Eq + 'static> ToastHost<I> {
    /// `id` is what it is found by in a test, too, as `{id}-{n}` is the `n`th card `handle` ever had.
    pub fn new(
        id: impl Into<SharedString>,
        handle: &ToastHandle<I>,
        on_event: impl Fn(ToastEvent<I>, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            handle: handle.clone(),
            toasts: Vec::new(),
            narrow: false,
            middle: false,
            raised: px(0.),
            on_event: Rc::new(on_event),
        }
    }

    /// `toast`, under those there are. No other of the host is ever to have its `id`, even once it is gone.
    pub fn toast(mut self, id: I, toast: Toast) -> Self {
        self.toasts.push((id, toast));
        self
    }

    /// As wide as the window, while that is `narrow`.
    pub fn narrow(mut self, narrow: bool) -> Self {
        self.narrow = narrow;
        self
    }

    /// In the middle of the window, each as wide as what it says.
    pub fn middle(mut self) -> Self {
        self.middle = true;
        self
    }

    /// `by` higher, over what else is at the bottom.
    pub fn raised(mut self, by: Pixels) -> Self {
        self.raised = by;
        self
    }
}

impl<I: Copy + Eq + 'static> RenderOnce for ToastHost<I> {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            handle,
            toasts,
            narrow,
            middle,
            raised,
            on_event,
        } = self;
        (handle.0.borrow_mut().shown).retain(|card| toasts.iter().any(|(id, _)| *id == card.id));
        if toasts.is_empty() {
            return gpui::Empty.into_any_element();
        }
        let host = id.clone();
        let toasts = toasts.into_iter().map(|(toast_id, toast)| {
            let kept = handle.card(toast_id, cx);
            let name = SharedString::from(format!("{host}-{}", kept.n));
            match toast.look {
                Look::Line => line(name, toast.message),
                Look::Card { tone, detail, action } => {
                    let words = words(&name, toast.message, detail);
                    let buttons = buttons(&name, action, &kept, &on_event);
                    card(name, &kept, &handle, &on_event)
                        .child(div().flex_none().mt(px(2.)).child(tone.icon()))
                        .child(words)
                        .children(buttons)
                        .into_any_element()
                }
            }
        });
        let column = div()
            .debug_selector(move || id.into())
            .absolute()
            .flex()
            .flex_col()
            .gap(GAP);
        let column = if middle {
            (column.bottom(px(16.) + raised).left_0().right_0())
                .px(px(16.))
                .items_center()
        } else if narrow {
            (column.bottom(px(12.) + raised).left(px(12.)).right(px(12.))).items_center()
        } else {
            (column.bottom(px(12.) + raised).right(px(16.)).w(WIDTH)).items_end()
        };
        deferred(column.children(toasts))
            .with_priority(PRIORITY)
            .into_any_element()
    }
}

fn line(name: SharedString, message: SharedString) -> AnyElement {
    div()
        .debug_selector(move || name.into())
        .max_w(WIDTH)
        .px(px(14.))
        .py(px(10.))
        .rounded(px(RADIUS_XL))
        .border_1()
        .border_color(border())
        .bg(SURFACE_RAISED())
        .text_color(FOREGROUND())
        .tw_text_sm()
        .shadow(TwShadow::Lg.layers())
        .child(message)
        .into_any_element()
}

/// The ground of a card, which tells of the pointer.
fn card<I: Copy + Eq + 'static>(
    name: SharedString,
    kept: &Kept<I>,
    handle: &ToastHandle<I>,
    on_event: &OnEvent<I>,
) -> Stateful<Div> {
    let (id, handle, on_event) = (kept.id, handle.clone(), on_event.clone());
    div()
        .id(name.clone())
        .debug_selector(move || name.into())
        .track_focus(&kept.within)
        .occlude()
        .on_hover(move |pointed, window, cx| {
            handle.set_pointed(id, *pointed);
            let event = if *pointed {
                ToastEvent::Pointed(id)
            } else {
                ToastEvent::Left(id)
            };
            on_event(event, window, cx);
        })
        .w_full()
        .max_w(WIDTH)
        .flex()
        .items_start()
        .gap(px(10.))
        .pl(px(12.))
        .pr(px(8.))
        .py(px(10.))
        .rounded(px(RADIUS_XL))
        .border_1()
        .border_color(border())
        .bg(SURFACE())
        .text_color(FOREGROUND())
        .tw_text_sm()
        .shadow(TwShadow::Lg.layers())
}

fn words(name: &str, message: SharedString, detail: Option<SharedString>) -> Div {
    div().flex_1().min_w_0().child(message).children(detail.map(|detail| {
        let id = SharedString::from(format!("{name}-detail"));
        div()
            .id(id.clone())
            .debug_selector(move || id.into())
            .mt(px(2.))
            .max_h(px(128.))
            .scroll_down()
            .tw_text_xs()
            .text_color(MUTED_FG())
            .child(detail)
    }))
}

/// Its button, if it has one, and its ×.
fn buttons<I: Copy + 'static>(
    name: &str,
    action: Option<SharedString>,
    kept: &Kept<I>,
    on_event: &OnEvent<I>,
) -> impl Iterator<Item = AnyElement> + use<I> {
    let control = |what: &str| {
        let id = SharedString::from(format!("{name}-{what}"));
        div()
            .id(id.clone())
            .debug_selector(move || id.into())
            .flex_none()
            .cursor_pointer()
            .rounded(px(RADIUS_MD))
    };
    let press = |event: ToastEvent<I>| {
        let on_event = on_event.clone();
        Some(move |window: &mut Window, cx: &mut App| on_event(event, window, cx))
    };
    let action = action.map(|label| {
        pressable(
            control("action")
                .border_1()
                .border_color(border())
                .px(px(8.))
                .py(px(2.))
                .tw_text_xs()
                .font_weight(FontWeight::MEDIUM)
                .hover_now(|b| b.bg(SECONDARY()))
                .child(label),
            &kept.action,
            BUTTON_KEYS,
            press(ToastEvent::Action(kept.id)),
        )
    });
    let close = pressable(
        control("close")
            .size(px(24.))
            .flex()
            .items_center()
            .justify_center()
            .hover_now(|b| b.bg(SECONDARY()))
            .child(icon("x", 14., MUTED_FG())),
        &kept.close,
        BUTTON_KEYS,
        press(ToastEvent::Close(kept.id)),
    );
    action.into_iter().chain([close])
}

#[cfg(all(test, target_os = "linux"))]
mod tests;
