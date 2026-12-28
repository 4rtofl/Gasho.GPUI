// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! gasho-web's `PeekCard` (`components/ui/peek-card.tsx`): egpui's, a small card that opens from the button it is
//! about, with the pointer on the button, with the focus on it, or as it is pressed. It opens below the button, unless
//! it would run off the bottom of the window while there is more room above. egpui's goes with the pointer: on a device
//! used by touch, where the finger is gone once it pressed, the app draws the card itself ([`Touched`]).

use egpui::motion::{self, Easing, Spring, Transition, Tween};
use egpui::peek_card::{PeekAlign, PeekCard, PeekPlacement};
use gpui::{
    AnyElement, App, Bounds, Entity, Pixels, ScrollEvent, SharedString, Window, canvas, deferred, div, hsla,
    prelude::*, px,
};

use super::theme::{FOREGROUND, RADIUS_XL, SURFACE_RAISED, border, css_shadow, shadow};
use super::touch;

/// `w-64`.
const WIDTH: f32 = 256.;
/// `p-3`.
const PADDING: f32 = 12.;
/// How far from the button the card comes in from (`y: 6`).
const TRAVEL: f32 = 6.;
/// How long it goes for.
const EXIT: f32 = 0.12;

/// `button`, dressed by the caller, with the card `id` it opens holding what `content` draws. Its focus is the card's
/// own: Tab reaches it.
pub(super) fn peek_card(
    id: impl Into<SharedString>,
    button: impl IntoElement,
    content: impl FnOnce() -> AnyElement + 'static,
) -> AnyElement {
    if touch::on() {
        return Touched {
            id: id.into(),
            button: button.into_any_element(),
            content: Box::new(content),
        }
        .into_any_element();
    }
    PeekCard::new(id.into())
        .render_content(move |_, _| content())
        .placement(PeekPlacement::PreferBottom)
        .align(PeekAlign::Start)
        .toggle_on_click(false)
        .hover_on_card(false)
        .metrics(|m| {
            m.width = Some(WIDTH);
            // `p-3 rounded-xl`, at 96% from 6px towards the button.
            m.padding = PADDING;
            m.radius = px(RADIUS_XL);
            m.scale = 0.96;
            m.enter_travel = TRAVEL;
            m.exit_travel = 0.;
        })
        .colors(|c| {
            c.background = SURFACE_RAISED().into();
            c.text = FOREGROUND().into();
            // Its ring is drawn by what is around it, as gasho-web's: egpui's is thinner and further out.
            c.focus_ring = gpui::transparent_black();
        })
        .motion(|m| {
            // framer-motion's `{ duration: 0.12 }` without an `ease`: easeOut for an opacity, by which the browser runs
            // it, and easeInOut for a transform.
            m.exit = Tween::ease_in_out(EXIT).into();
            m.exit_fade = Some(Tween::new(EXIT, Easing::EASE_OUT).into());
        })
        .child(button)
        .into_any_element()
}

/// [`peek_card`] on a device used by touch: open from the press of its button, or while the keys have it on the button,
/// until something else is touched or scrolled, in what is seen of the window.
#[derive(IntoElement)]
struct Touched {
    id: SharedString,
    button: AnyElement,
    content: Box<dyn FnOnce() -> AnyElement>,
}

#[derive(Default)]
struct Peek {
    open: bool,
    /// Whether it opens below the button.
    below: bool,
    /// Whether the button had the focus as it was drawn last.
    focused: bool,
    /// Where the button was drawn last.
    button: Bounds<Pixels>,
}

impl Peek {
    fn open(&mut self, window: &Window) {
        /// The room under the button that is enough for the card, however much there is over it.
        const ROOM: Pixels = px(180.);

        let seen = touch::visible(window);
        let (over, under) = (self.button.top() - seen.top(), seen.bottom() - self.button.bottom());
        self.below = under >= ROOM || over < under;
        self.open = true;
    }
}

impl RenderOnce for Touched {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        /// The room between the button and the card, and between the card and the edges of what is seen of the window.
        const GAP: f32 = 8.;

        let Self { id, button, content } = self;
        let key = |part: &str| SharedString::from(format!("{id}-{part}"));
        let peek = window.use_keyed_state(key("peek"), cx, |_, _| Peek::default());
        let focus = window.use_keyed_state(key("focus"), cx, |_, cx| cx.focus_handle().tab_stop(true));
        let focus = focus.read(cx).clone();
        let focused = focus.is_focused(window);
        let (open, below) = peek.update(cx, |peek, _| {
            if peek.focused != focused {
                peek.focused = focused;
                if focused {
                    peek.open(window);
                } else {
                    peek.open = false;
                }
            }
            (peek.open, peek.below)
        });
        let transition: Transition = if open {
            Spring::SNAPPY.into()
        } else {
            Tween::ease_in_out(EXIT).into()
        };
        let card = motion::presence(window, cx, key("presence"), open, transition).map(|shown| {
            let gap = px(GAP - if open { (1. - shown) * TRAVEL } else { 0. });
            let outside = peek.clone();
            let card = div()
                .id(key("card"))
                .debug_selector(|| "peek-card".into())
                .occlude()
                .absolute()
                .left_0()
                .map(|card| {
                    if below {
                        card.top_full().mt(gap)
                    } else {
                        card.bottom_full().mb(gap)
                    }
                })
                .w(px(WIDTH))
                .p(px(PADDING))
                .rounded(px(RADIUS_XL))
                .border_1()
                .border_color(border())
                .bg(SURFACE_RAISED())
                .shadow(vec![css_shadow(0., 16., 40., 0., shadow(hsla(0., 0., 0., 0.6)))])
                .text_color(FOREGROUND())
                .cursor_default()
                .opacity(shown.clamp(0., 1.))
                .when(open, |card| {
                    card.on_mouse_down_out(move |_, _, cx| close(&outside, cx))
                        .child(closed_by_a_scroll(&peek))
                })
                .child(content());
            deferred(touch::fit(card, GAP)).with_priority(1)
        });
        let (drawn, pressed) = (peek.clone(), peek);
        let measure = canvas(
            move |bounds, _, cx| drawn.update(cx, |peek, _| peek.button = bounds),
            |_, _, _, _| {},
        )
        .absolute()
        .size_full();
        div()
            .id(id)
            .track_focus(&focus)
            .relative()
            .flex()
            .items_center()
            .cursor_pointer()
            .on_click(move |_, window, cx| {
                pressed.update(cx, |peek, cx| {
                    peek.open(window);
                    cx.notify();
                })
            })
            .child(measure)
            .child(button)
            .children(card)
    }
}

fn close(peek: &Entity<Peek>, cx: &mut App) {
    peek.update(cx, |peek, cx| {
        peek.open = false;
        cx.notify();
    });
}

/// Closes the card as the screen under it is scrolled.
fn closed_by_a_scroll(peek: &Entity<Peek>) -> impl IntoElement + use<> {
    let peek = peek.clone();
    canvas(
        |_, _, _| {},
        move |_, (), window, _| {
            window.on_mouse_event(move |_: &ScrollEvent, phase, _, cx| {
                if phase.capture() {
                    close(&peek, cx);
                }
            });
        },
    )
    .absolute()
    .size_0()
}
