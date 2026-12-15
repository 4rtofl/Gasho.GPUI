// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! gasho-web's `PeekCard` (`components/ui/peek-card.tsx`, EasyUI's): a small card that opens from the button it is
//! about, with the pointer on the button after 200ms, with the focus on it, or as it is pressed, and closes as they
//! leave, or as the pointer is pressed outside the button and the card. It opens below the button, unless it would run
//! off the bottom of the window while there is more room above.
//!
//! It comes in from 6px towards the button, at 96% and transparent, by springSnappy, and goes to 96% and transparent
//! over 0.12s. gpui scales no div: its face is drawn in from each side by the part of its size the scale takes off, and
//! what it holds keeps its size, as a dialog's ([`super::enter`]).

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gasho_gpui::motion::{Spring, Tween, ease};
use gpui::{
    AnyElement, App, Bounds, Context, Div, FocusHandle, Hsla, Pixels, SharedString, Stateful, Subscription, Task,
    Window, canvas, deferred, div, prelude::*, px, relative,
};

use super::anim::{Timing, Way, presence};
use super::theme::{FOREGROUND, RADIUS_XL, SURFACE_RAISED, border, css_shadow};

/// How long the pointer is on the button before the card opens (`delay = 200`).
const DELAY: Duration = Duration::from_millis(200);
/// The room under the button it opens below in, whatever the room above (`window.innerHeight - r.bottom >= 180`).
const ROOM_BELOW: f32 = 180.;
/// How far from the button it lies (`mt-2`, `mb-2`).
const GAP: f32 = 8.;
/// How wide it is (`w-64`).
const WIDTH: f32 = 256.;

/// Whether the card is open, and where.
struct Peek {
    open: bool,
    /// It opens below the button, or above it.
    below: bool,
    /// Opens it once the pointer has been on the button long enough.
    wait: Option<Task<()>>,
    focus: FocusHandle,
    /// Where the button and the card were laid out last.
    button_at: Rc<Cell<Option<Bounds<Pixels>>>>,
    card_at: Rc<Cell<Option<Bounds<Pixels>>>>,
    _focus: [Subscription; 2],
}

impl Peek {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle().tab_stop(true);
        let subscriptions = [
            cx.on_focus(&focus, window, |this, window, cx| this.show(window, cx)),
            cx.on_blur(&focus, window, |this, _, cx| this.hide(cx)),
        ];
        Self {
            open: false,
            below: true,
            wait: None,
            focus,
            button_at: Rc::default(),
            card_at: Rc::default(),
            _focus: subscriptions,
        }
    }

    /// Opens it, below unless it would run off the bottom of the window while there is more room above.
    fn show(&mut self, window: &Window, cx: &mut Context<Self>) {
        if let Some(button) = self.button_at.get() {
            let below = window.viewport_size().height - button.bottom();
            self.below = below >= px(ROOM_BELOW) || button.top() < below;
        }
        self.open = true;
        cx.notify();
    }

    fn hide(&mut self, cx: &mut Context<Self>) {
        self.wait = None;
        self.open = false;
        cx.notify();
    }
}

/// `button`, dressed by the caller, with the card `id` it opens holding what `content` draws. Its focus is the card's
/// own: Tab reaches it.
pub(super) fn peek_card(
    id: impl Into<SharedString>,
    button: Stateful<Div>,
    content: impl Fn() -> AnyElement + 'static,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let id: SharedString = id.into();
    let peek = window.use_keyed_state(id.clone(), cx, Peek::new);
    let (open, below, focus, button_at, card_at) = {
        let peek = peek.read(cx);
        let at = (peek.button_at.clone(), peek.card_at.clone());
        (peek.open, peek.below, peek.focus.clone(), at.0, at.1)
    };
    let (hover, click, away) = (peek.downgrade(), peek.downgrade(), peek.downgrade());
    let at_away = card_at.clone();
    let button = button
        .track_focus(&focus)
        // Only opens: a press focuses it first, which has opened it already.
        .on_click(move |_, window, cx| {
            click.update(cx, |peek, cx| peek.show(window, cx)).ok();
        });
    div()
        .relative()
        .flex()
        .on_children_prepainted(move |bounds, _, _| button_at.set(bounds.first().copied()))
        .id(id.clone())
        .on_hover(move |hovered, window, cx| {
            let hovered = *hovered;
            hover
                .update(cx, |peek, cx| {
                    if !hovered {
                        peek.hide(cx);
                        return;
                    }
                    peek.wait = Some(cx.spawn_in(window, async move |peek, cx| {
                        cx.background_executor().timer(DELAY).await;
                        peek.update_in(cx, |peek, window, cx| peek.show(window, cx)).ok();
                    }));
                })
                .ok();
        })
        .when(open, |root| {
            root.on_mouse_down_out(move |event, _, cx| {
                if !at_away.get().is_some_and(|card| card.contains(&event.position)) {
                    away.update(cx, |peek, cx| peek.hide(cx)).ok();
                }
            })
        })
        .child(button)
        .child(presence(
            SharedString::from(format!("{id}-card")),
            open.then_some(below),
            ways(below),
            move |&below, [opacity, scale, y]| card(id.clone(), below, opacity, scale, y, content(), card_at.clone()),
        ))
        .into_any_element()
}

/// How the card comes and goes: its opacity, its scale about its middle, and how far down from its place it is,
/// coming in from towards the button (`y: below ? -6 : 6`).
fn ways(below: bool) -> [Way; 3] {
    let enter = Timing::Spring(Spring::SNAPPY);
    // framer-motion's `{ duration: 0.12 }` without an `ease`: easeOut for an opacity, by which the browser runs it, and
    // easeInOut for a transform, by which framer-motion runs it.
    let (fade, shift) = (
        Timing::Tween(Tween::new(120, ease::FRAMER_EASE_OUT)),
        Timing::Tween(Tween::new(120, ease::FRAMER_EASE_IN_OUT)),
    );
    [
        Way {
            from: 0.,
            to: 1.,
            gone: 0.,
            enter,
            exit: fade,
        },
        Way {
            from: 0.96,
            to: 1.,
            gone: 0.96,
            enter,
            exit: shift,
        },
        Way {
            from: if below { -6. } else { 6. },
            to: 0.,
            gone: 0.,
            enter,
            exit: shift,
        },
    ]
}

/// The card, `y` down from its place, at `opacity` and `scale`: `absolute left-0 w-64 rounded-xl border border-border
/// bg-surface-raised p-3 text-left shadow-[0_16px_40px_rgba(0,0,0,0.6)]`, `top-full mt-2` below the button and
/// `bottom-full mb-2` above it.
fn card(
    id: SharedString,
    below: bool,
    opacity: f32,
    scale: f32,
    y: f32,
    content: AnyElement,
    at: Rc<Cell<Option<Bounds<Pixels>>>>,
) -> AnyElement {
    #[cfg(test)]
    tests::CARD.set(Some((opacity, scale, y)));
    let inset = (1. - scale) / 2.;
    deferred(
        div()
            .debug_selector({
                let id = id.clone();
                move || format!("{id}-card")
            })
            .absolute()
            .left_0()
            .w(px(WIDTH))
            .map(|card| {
                if below {
                    card.top_full().mt(px(GAP + y))
                } else {
                    card.bottom_full().mb(px(GAP - y))
                }
            })
            .opacity(opacity)
            .occlude()
            .child(
                canvas(move |bounds, _, _| at.set(Some(bounds)), |_, (), _, _| {})
                    .absolute()
                    .size_full(),
            )
            .child(
                div()
                    .absolute()
                    .inset(relative(inset))
                    .rounded(px(RADIUS_XL))
                    .border_1()
                    .border_color(border())
                    .bg(SURFACE_RAISED())
                    .shadow(vec![css_shadow(0., 16., 40., 0., Hsla::black().opacity(0.6))]),
            )
            .child(
                div()
                    .relative()
                    .p_3()
                    // The face draws the border: this keeps its place.
                    .border_1()
                    .border_color(gpui::transparent_black())
                    .text_color(FOREGROUND())
                    .child(content),
            ),
    )
    .with_priority(1)
    .into_any_element()
}

#[cfg(test)]
mod tests {
    use gpui::{Entity, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext, point, size};

    use super::*;

    thread_local! {
        /// The card's opacity, scale and offset down, as it was drawn last.
        pub(super) static CARD: Cell<Option<(f32, f32, f32)>> = const { Cell::new(None) };
    }

    const MS: Duration = Duration::from_millis(1);

    /// A button 80 by 24 at (40, `top`) in a window 600 by 400, with a card about it.
    struct Screen {
        top: f32,
    }

    impl Render for Screen {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let button = div()
                .id("peek-button")
                .debug_selector(|| "peek-button".into())
                .w(px(80.))
                .h(px(24.));
            div()
                .size_full()
                .pl(px(40.))
                .pt(px(self.top))
                .flex()
                .items_start()
                .child(peek_card(
                    "peek",
                    button,
                    || div().h(px(60.)).child("Gasho に頼む操作").into_any_element(),
                    window,
                    cx,
                ))
        }
    }

    fn screen(app: &mut TestAppContext, top: f32) -> (Entity<Screen>, &mut VisualTestContext) {
        let (screen, cx) = app.add_window_view(|_, _| Screen { top });
        cx.simulate_resize(size(px(600.), px(400.)));
        cx.run_until_parked();
        (screen, cx)
    }

    fn after(millis: u32, screen: &Entity<Screen>, cx: &mut VisualTestContext) {
        cx.executor().advance_clock(MS * millis);
        screen.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    fn card_bounds(cx: &mut VisualTestContext) -> Option<Bounds<Pixels>> {
        cx.debug_bounds("peek-card")
    }

    fn button(cx: &mut VisualTestContext) -> Bounds<Pixels> {
        cx.debug_bounds("peek-button").expect("drawn")
    }

    // `onMouseEnter`: `setTimeout(show, 200)`; `onMouseLeave`: hide.
    #[gpui::test]
    fn the_pointer_on_the_button_opens_the_card_after_200ms_and_leaving_closes_it(app: &mut TestAppContext) {
        let (screen, cx) = screen(app, 40.);
        let over = button(cx).center();
        cx.simulate_mouse_move(over, None, Modifiers::none());
        after(199, &screen, cx);
        assert!(card_bounds(cx).is_none());
        after(1, &screen, cx);
        assert!(card_bounds(cx).is_some());
        after(1000, &screen, cx);
        cx.simulate_mouse_move(point(px(500.), px(300.)), None, Modifiers::none());
        after(0, &screen, cx);
        after(119, &screen, cx);
        assert!(card_bounds(cx).is_some(), "going");
        after(1, &screen, cx);
        assert!(card_bounds(cx).is_none(), "gone after 0.12s");
    }

    #[gpui::test]
    fn the_pointer_leaving_before_200ms_opens_nothing(app: &mut TestAppContext) {
        let (screen, cx) = screen(app, 40.);
        let at = button(cx).center();
        cx.simulate_mouse_move(at, None, Modifiers::none());
        after(100, &screen, cx);
        cx.simulate_mouse_move(point(px(500.), px(300.)), None, Modifiers::none());
        after(500, &screen, cx);
        assert!(card_bounds(cx).is_none());
    }

    // `absolute left-0 w-64`, `top-full mt-2`; in from `y: -6`, at 96%, transparent, by springSnappy.
    #[gpui::test]
    fn a_press_opens_it_8px_below_the_button_256_wide_from_6px_above(app: &mut TestAppContext) {
        let (screen, cx) = screen(app, 40.);
        let at = button(cx).center();
        cx.simulate_click(at, Modifiers::none());
        after(0, &screen, cx);
        let (opacity, scale, y) = CARD.get().expect("drawn");
        assert_eq!((opacity, scale, y), (0., 0.96, -6.));
        after(40, &screen, cx);
        let (opacity, _, y) = CARD.get().expect("drawn");
        let snappy = Spring::SNAPPY.set_off(0., 1., 0.).value(0.04);
        assert!((opacity - snappy).abs() < 1e-3, "{opacity}");
        assert!((y + 6. * (1. - snappy)).abs() < 1e-3, "{y}");
        after(1000, &screen, cx);
        let (button, card) = (button(cx), card_bounds(cx).expect("open"));
        assert_eq!(card.origin, point(button.left(), button.bottom() + px(8.)));
        assert_eq!(card.size.width, px(256.));
        assert_eq!(card.size.height, px(1. + 12. + 60. + 12. + 1.));
    }

    // `window.innerHeight - r.bottom >= 180 || r.top < window.innerHeight - r.bottom`.
    #[gpui::test]
    fn near_the_bottom_with_more_room_above_it_opens_above_from_6px_below(app: &mut TestAppContext) {
        let (screen, cx) = screen(app, 300.);
        let at = button(cx).center();
        cx.simulate_click(at, Modifiers::none());
        after(0, &screen, cx);
        assert_eq!(CARD.get().map(|(_, _, y)| y), Some(6.));
        after(1000, &screen, cx);
        let (button, card) = (button(cx), card_bounds(cx).expect("open"));
        assert_eq!(card.bottom(), button.top() - px(8.));
    }

    // A press outside the button and the card closes it; one on the card does not.
    #[gpui::test]
    fn a_press_outside_the_button_and_the_card_closes_it(app: &mut TestAppContext) {
        let (screen, cx) = screen(app, 40.);
        let at = button(cx).center();
        cx.simulate_click(at, Modifiers::none());
        after(1000, &screen, cx);
        let card = card_bounds(cx).expect("open");
        cx.simulate_mouse_down(card.center(), MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(card.center(), MouseButton::Left, Modifiers::none());
        after(500, &screen, cx);
        assert!(card_bounds(cx).is_some());
        cx.simulate_mouse_down(point(px(500.), px(300.)), MouseButton::Left, Modifiers::none());
        after(500, &screen, cx);
        assert!(card_bounds(cx).is_none());
    }

    // `onFocus={show}`, `onBlur={hide}`.
    #[gpui::test]
    fn the_focus_on_the_button_opens_it_and_leaving_closes_it(app: &mut TestAppContext) {
        let (screen, cx) = screen(app, 40.);
        cx.update(|window, cx| {
            window.activate_window();
            window.focus_next(cx);
        });
        after(0, &screen, cx);
        assert!(card_bounds(cx).is_some(), "Tab brings the focus to the button");
        after(1000, &screen, cx);
        cx.update(|window, cx| window.blur(cx));
        after(0, &screen, cx);
        after(120, &screen, cx);
        assert!(card_bounds(cx).is_none());
    }
}
