// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What a device used by touch, an iPhone, asks of the screens (4rtofl/Gasho.Epic#1662, the trial feature touch): they
//! lie in what is seen of the window, which the status bar, the home indicator and the keyboard hide the edges of
//! ([`visible`]); a long press opens what a right click opens ([`held`]); a list scrolls down only as the finger moves
//! down ([`ScrollsDown`]); and nothing is left lit where the finger was ([`unlight`]).
//!
//! Whether the app is on such a device is decided in [`on`] alone: elsewhere, all here leaves the screens as they are,
//! however narrow the window.

use std::cell::Cell;

use gpui::{
    AnyElement, App, Bounds, Edges, Element, ElementId, GlobalElementId, HitboxBehavior, InspectorElementId, LayoutId,
    LongPressEvent, Modifiers, MouseMoveEvent, MouseUpEvent, Pixels, PlatformInput, Point, ScrollEvent, ScrollSource,
    Size, TouchPhase, Window, canvas, point, prelude::*, px,
};

#[cfg(all(test, target_os = "linux", feature = "canary"))]
mod tests;

/// Whether the app is on a device used by touch: in the browser of one alone, and in Gasho Canary alone. In a test, only
/// once [`set_for_test`] asked for it.
pub(super) fn on() -> bool {
    gasho_gpui::trial::TOUCH && used_by_touch()
}

#[cfg(test)]
fn used_by_touch() -> bool {
    TEST_ON.with(Cell::get)
}

/// Whether the browser's first pointer is a finger (`(pointer: coarse)`), which does not change while the app runs.
#[cfg(all(not(test), target_arch = "wasm32"))]
fn used_by_touch() -> bool {
    use wasm_bindgen::{JsCast as _, JsValue};

    fn coarse() -> Option<bool> {
        let global = js_sys::global();
        let query: js_sys::Function = js_sys::Reflect::get(&global, &JsValue::from_str("matchMedia"))
            .ok()?
            .dyn_into()
            .ok()?;
        let answer = query.call1(&global, &JsValue::from_str("(pointer: coarse)")).ok()?;
        js_sys::Reflect::get(&answer, &JsValue::from_str("matches"))
            .ok()?
            .as_bool()
    }
    thread_local! {
        static COARSE: bool = coarse().unwrap_or(false);
    }
    COARSE.with(|coarse| *coarse)
}

#[cfg(not(any(test, target_arch = "wasm32")))]
fn used_by_touch() -> bool {
    false
}

#[cfg(test)]
thread_local! {
    static TEST_ON: Cell<bool> = const { Cell::new(false) };
}

/// Draws this test's windows as on a device used by touch ([`on`]) or not: gpui's tests draw each window on the thread
/// of their test.
#[cfg(all(test, target_os = "linux", feature = "canary"))]
pub(super) fn set_for_test(on: bool) {
    TEST_ON.with(|cell| cell.set(on));
}

/// What is seen of the window: all of it, but on a device used by touch.
pub(super) fn visible(window: &Window) -> Bounds<Pixels> {
    if on() {
        window.fully_visible_bounds()
    } else {
        Bounds::new(Point::default(), window.viewport_size())
    }
}

/// The size of what is seen of the window ([`visible`]).
pub(super) fn room(window: &Window) -> Size<Pixels> {
    visible(window).size
}

thread_local! {
    /// What of each edge of the window was not seen as it was last drawn.
    static HIDDEN: Cell<Edges<Pixels>> = const {
        Cell::new(Edges {
            top: Pixels::ZERO,
            right: Pixels::ZERO,
            bottom: Pixels::ZERO,
            left: Pixels::ZERO,
        })
    };
    /// How high what is seen of the window was as it was last drawn.
    static SEEN: Cell<Pixels> = const { Cell::new(Pixels::ZERO) };
}

/// Keeps what is not seen of the window for [`hidden`], and how high what is seen is for [`at_most`], as its root is
/// drawn, before all it holds.
pub(super) fn measure(window: &Window) {
    let (seen, all) = (visible(window), window.viewport_size());
    SEEN.set(seen.size.height);
    HIDDEN.set(Edges {
        top: seen.top(),
        right: all.width - seen.right(),
        bottom: all.height - seen.bottom(),
        left: seen.left(),
    });
}

/// How much of each edge of the window is not seen: none but on a device used by touch. For what is drawn over the
/// whole window, its ground up to the edges, and keeps what it holds from them.
pub(super) fn hidden() -> Edges<Pixels> {
    if on() { HIDDEN.get() } else { Edges::default() }
}

/// How high what opens over the screens may be: `most`, but on a device used by touch no higher than what is seen of the
/// window less `beside`, what is to stay clear over and under it.
pub(super) fn at_most(most: f32, beside: f32) -> Pixels {
    let most = px(most);
    if on() {
        most.min(SEEN.get() - px(beside)).max(Pixels::ZERO)
    } else {
        most
    }
}

/// A backdrop which fills what is seen of the window, with `padding` in it, drawn on to the window's edges, what it
/// holds staying in place.
pub(super) fn to_edges<E: Styled>(backdrop: E, padding: Pixels) -> E {
    if !on() {
        return backdrop;
    }
    let hidden = hidden();
    backdrop
        .w_auto()
        .h_auto()
        .top(-hidden.top)
        .right(-hidden.right)
        .bottom(-hidden.bottom)
        .left(-hidden.left)
        .pt(padding + hidden.top)
        .pr(padding + hidden.right)
        .pb(padding + hidden.bottom)
        .pl(padding + hidden.left)
}

/// How far to move what lies at `bounds` for it to lie in `seen`, `margin` from its edges: not at all where it does not
/// run out of it. What is larger than it shows its top left.
fn shift(bounds: Bounds<Pixels>, seen: Bounds<Pixels>, margin: Pixels) -> Point<Pixels> {
    let along = |from: Pixels, to: Pixels, first: Pixels, last: Pixels| {
        let back = if to > last { last - margin - to } else { Pixels::ZERO };
        if from + back < first {
            first + margin - from
        } else {
            back
        }
    };
    point(
        along(bounds.left(), bounds.right(), seen.left(), seen.right()),
        along(bounds.top(), bounds.bottom(), seen.top(), seen.bottom()),
    )
}

/// `child`, a menu or a popover placed by its own means, moved into what is seen of the window, `margin` from its
/// edges, where it runs out of it on a device used by touch. gpui's `anchored` keeps to the window's edges alone.
pub(super) fn fit(child: impl IntoElement, margin: f32) -> Fit {
    Fit {
        child: child.into_any_element(),
        margin: px(margin),
    }
}

/// What [`fit`] draws.
pub(super) struct Fit {
    child: AnyElement,
    margin: Pixels,
}

impl Element for Fit {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let by = if on() {
            shift(bounds, visible(window), self.margin)
        } else {
            Point::default()
        };
        window.with_element_offset(by, |window| self.child.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

/// `el` pressed long does what `hold` does, given where the finger is, on a device used by touch: what a right click on
/// it does. The finger lifted presses nothing. It is told before what `el` holds (whose tooltips take a long press), but
/// for what in it is `held` itself.
pub(super) fn held<E: ParentElement + Styled>(
    el: E,
    hold: impl Fn(&Point<Pixels>, &mut Window, &mut App) + 'static,
) -> E {
    if !on() {
        return el;
    }
    el.relative().child(
        canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            move |_, hitbox, window, _| {
                window.on_mouse_event(move |event: &LongPressEvent, phase, window, cx| {
                    if phase.capture() && event.phase == TouchPhase::Started && hitbox.is_hovered(window) {
                        window.prevent_default();
                        cx.stop_propagation();
                        hold(&event.start_position, window, cx);
                        leave(window, cx);
                    }
                });
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full(),
    )
}

/// Leaves nothing lit where a finger was, nor its tooltip shown: gpui keeps the pointer where it was last, and egpui
/// lights what is under it. Drawn before all the rest of the window, to be told of each touch.
pub(super) fn unlight() -> impl IntoElement {
    let over = |phase: TouchPhase| matches!(phase, TouchPhase::Ended | TouchPhase::Cancelled);
    canvas(
        |_, _, _| {},
        move |_, (), window, _| {
            if !on() {
                return;
            }
            window.on_mouse_event(|_: &MouseUpEvent, phase, window, cx| {
                if phase.capture() && window.last_input_was_touch() {
                    leave(window, cx);
                }
            });
            window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                if phase.capture() && event.source == ScrollSource::Touch && over(event.touch_phase) {
                    leave(window, cx);
                }
            });
            window.on_mouse_event(move |event: &LongPressEvent, phase, window, cx| {
                if phase.capture() && over(event.phase) {
                    leave(window, cx);
                }
            });
        },
    )
    .absolute()
    .size_0()
}

/// Takes the pointer out of the window, once what is being told is told.
fn leave(window: &Window, cx: &mut App) {
    window.defer(cx, |window, cx| {
        let away = MouseMoveEvent {
            position: point(px(-1.), px(-1.)),
            pressed_button: None,
            modifiers: Modifiers::default(),
        };
        window.dispatch_event(PlatformInput::MouseMove(away), cx);
    });
}

/// A list that scrolls down.
pub(in crate::ui) trait ScrollsDown: StatefulInteractiveElement {
    /// gpui's `overflow_y_scroll`, which takes a move across for one down where the list scrolls down alone: not on a
    /// device used by touch, where a finger moved across is not to scroll it.
    fn scroll_down(self) -> Self {
        let list = self.overflow_y_scroll();
        if on() { list.restrict_scroll_to_axis() } else { list }
    }
}

impl<E: StatefulInteractiveElement> ScrollsDown for E {}
