// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What a device used by touch, a phone, asks of the screens (4rtofl/Gasho.Epic#1662, the trial feature touch): they
//! lie in what is seen of the window, which the status bar, the home indicator and the keyboard hide the edges of
//! ([`visible`]); the field typed in is brought into it ([`typed`]); a long press opens what a right click opens
//! ([`held`]), and on a field its menu ([`menu`]); a list scrolls down only as the finger moves down ([`ScrollsDown`],
//! and [`across`] for egpui's); and nothing is left lit where the finger was ([`unlight`]), but for what tells more where
//! it was touched ([`stays`]).
//!
//! Whether the app is on such a device is decided in [`on`] alone: elsewhere, all here but [`Fit::anywhere`] leaves the
//! screens as they are, however narrow the window.

use std::cell::{Cell, RefCell};

use gpui::{
    AnyElement, App, Bounds, Edges, Element, ElementId, GlobalElementId, HitboxBehavior, InspectorElementId,
    IsZero as _, LayoutId, LongPressEvent, Modifiers, MouseMoveEvent, MouseUpEvent, OngoingScroll, Pixels,
    PlatformInput, Point, ScrollDelta, ScrollEvent, ScrollSource, Size, TouchDragEvent, TouchPhase, WeakFocusHandle,
    Window, canvas, point, prelude::*, px,
};

pub(super) mod menu;
pub(super) mod prompt;
pub(super) mod row;
#[cfg(all(test, target_os = "linux", feature = "canary"))]
mod tests;

/// Whether the app is on a device used by touch: on Android, or in the browser of one, and in Gasho Canary alone. In a
/// test, only once [`set_for_test`] asked for it.
pub(super) fn on() -> bool {
    by_touch(gasho_gpui::trial::TOUCH, cfg!(target_os = "android"), used_by_touch)
}

/// [`on`] in an app with the trial feature touch or not (`trial`), on Android or elsewhere (`android`), where `finger`
/// tells whether the first pointer is one.
fn by_touch(trial: bool, android: bool, finger: impl FnOnce() -> bool) -> bool {
    trial && (android || finger())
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
    /// How many times [`ask_keyboard`] asked.
    static ASKED: Cell<usize> = const { Cell::new(0) };
}

/// Draws this test's windows as on a device used by touch ([`on`]) or not: gpui's tests draw each window on the thread
/// of their test.
#[cfg(all(test, target_os = "linux", feature = "canary"))]
pub(super) fn set_for_test(on: bool) {
    TEST_ON.with(|cell| cell.set(on));
}

/// How many times this test's windows asked for the keyboard ([`ask_keyboard`]).
#[cfg(all(test, target_os = "linux", feature = "canary"))]
fn asked_for_test() -> usize {
    ASKED.with(Cell::get)
}

/// Asks for the keyboard as a field is touched on a device used by touch: by itself, the platform brings back one put
/// away only for a touch on the text of the field typed in last.
pub(super) fn ask_keyboard(window: &Window) {
    if on() {
        #[cfg(test)]
        ASKED.with(|asked| asked.set(asked.get() + 1));
        window.request_virtual_keyboard();
    }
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
        anywhere: false,
    }
}

/// What [`fit`] draws.
pub(super) struct Fit {
    child: AnyElement,
    margin: Pixels,
    anywhere: bool,
}

impl Fit {
    /// Moved in on every device: for what is as wide as what it lies in, which it would not be in gpui's `anchored`.
    pub(super) fn anywhere(mut self) -> Self {
        self.anywhere = true;
        self
    }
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
        let by = if self.anywhere || on() {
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

thread_local! {
    /// How many long presses were [`held`].
    static HELD: Cell<usize> = const { Cell::new(0) };
}

/// The long press held last, or none yet, as on a device not used by touch: what is opened now is open until the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Held(usize);

impl Held {
    pub(super) fn last() -> Self {
        Self(HELD.get())
    }

    pub(super) fn is_last(self) -> bool {
        self == Self::last()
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
                        // What the last one opened goes, whatever view it is in.
                        HELD.set(HELD.get() + 1);
                        window.refresh();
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

thread_local! {
    /// Where what [`stays`] is that the tap told of now is on.
    static TAPPED: Cell<Option<Bounds<Pixels>>> = const { Cell::new(None) };
    /// The same, of the tap the pointer stays at.
    static KEPT: Cell<Option<Bounds<Pixels>>> = const { Cell::new(None) };
}

/// `el`, a figure of egpui's which tells more where the pointer is, and no more once it has gone: on a device used by
/// touch the pointer stays where a tap on it was ([`unlight`]), until something else is touched or scrolled.
pub(super) fn stays<E: ParentElement + Styled>(el: E) -> E {
    if !on() {
        return el;
    }
    el.relative().child(
        canvas(
            |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
            |_, hitbox, window, _| {
                window.on_mouse_event(move |_: &MouseUpEvent, phase, window, _| {
                    if phase.capture() && window.last_input_was_touch() && hitbox.is_hovered(window) {
                        TAPPED.set(Some(hitbox.bounds));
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
/// lights what is under it. What [`stays`] alone keeps it as it is tapped. Drawn before all the rest of the window, to
/// be told of each touch.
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
                    // Once what the finger was on is told, too.
                    window.defer(cx, |window, cx| {
                        KEPT.set(TAPPED.take());
                        if KEPT.get().is_none() {
                            leave(window, cx);
                        }
                    });
                }
            });
            // What keeps the pointer is told that it goes before it is moved: egpui's figures forget that it was on them
            // as they are drawn elsewhere.
            window.on_mouse_event(|event: &TouchDragEvent, phase, window, cx| {
                let beside = |kept: Bounds<Pixels>| !kept.contains(&event.start_position);
                if phase.capture() && event.phase == TouchPhase::Started && KEPT.get().is_some_and(beside) {
                    leave(window, cx);
                }
            });
            window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                let ends = over(event.touch_phase) || KEPT.get().is_some();
                if phase.capture() && event.source == ScrollSource::Touch && ends {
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
    KEPT.set(None);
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

/// What scrolls sideways alone.
pub(in crate::ui) trait ScrollsAcross: StatefulInteractiveElement {
    /// gpui's `overflow_x_scroll`, which takes a move down for one across as well: not on a device used by touch, where
    /// a finger moved down is to scroll what it is in alone.
    fn scroll_across(self) -> Self {
        let line = self.overflow_x_scroll();
        if on() { line.restrict_scroll_to_axis() } else { line }
    }
}

impl<E: StatefulInteractiveElement> ScrollsAcross for E {}

/// Drawn first in what a list of egpui's holds, keeps a finger moved across from scrolling the list down on a device
/// used by touch, as [`ScrollsDown`] does the app's own lists: egpui has no way to tell it to. What scrolls sideways in
/// the list still does: gpui tells the last drawn first.
pub(super) fn across(id: &'static str) -> Option<AnyElement> {
    on().then(|| {
        keep_from_across(id, |_, window| window.content_mask().bounds)
            .absolute()
            .size_0()
            .into_any_element()
    })
}

/// The same, drawn after a list which holds nothing of the app's, over all of it.
pub(super) fn across_over(id: &'static str) -> Option<AnyElement> {
    on().then(|| {
        keep_from_across(id, |bounds, _| bounds)
            .absolute()
            .inset_0()
            .into_any_element()
    })
}

/// Stops the moves across over `area`, told apart from those down as gpui's `restrict_scroll_to_axis` does.
fn keep_from_across(
    id: &'static str,
    area: impl FnOnce(Bounds<Pixels>, &Window) -> Bounds<Pixels> + 'static,
) -> impl IntoElement + Styled {
    canvas(
        move |bounds, window, cx| {
            let area = area(bounds, window);
            let gesture = window.use_keyed_state(id, cx, |_, _| OngoingScroll::default());
            (window.insert_hitbox(area, HitboxBehavior::Normal), gesture)
        },
        |_, (hitbox, gesture), window, _| {
            window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                if !phase.bubble() || !hitbox.should_handle_scroll(window) {
                    return;
                }
                let mut delta = event.delta.pixel_delta(window.line_height());
                let across = !delta.x.is_zero();
                gesture.update(cx, |gesture, _| gesture.filter(&mut delta, event.touch_phase));
                if across && delta.y.is_zero() {
                    cx.stop_propagation();
                }
            });
        },
    )
}

/// The field typed in on a device used by touch, as it was last drawn.
#[derive(Clone)]
pub(super) struct Typed {
    /// Its focus, not kept from being let go with the field.
    pub(super) focus: WeakFocusHandle,
    pub(super) bounds: Bounds<Pixels>,
    /// What is drawn of what it is in.
    clip: Bounds<Pixels>,
    place: Spot,
}

/// Where a field is to the message box, which is drawn over the conversation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spot {
    /// It has nothing to do with it.
    Apart,
    /// In the conversation, which goes on under the message box.
    Under,
    /// In the message box, kept over the keyboard by itself ([`prompt`]).
    Box,
}

impl Typed {
    /// What is seen of what the field is in.
    pub(super) fn seen(&self, window: &Window) -> Bounds<Pixels> {
        let mut seen = self.clip.intersect(&visible(window));
        if self.place == Spot::Under {
            seen.size.height = seen.size.height.min(prompt::top() - seen.top()).max(px(0.));
        }
        seen
    }

    /// Scrolls what the field is in, whatever it is, for the field to be seen, as the finger would: to its top when it
    /// is above it or taller than it, to its bottom when it is under it. Whether it was not seen.
    pub(super) fn reveal(&self, window: &Window, cx: &mut App) -> bool {
        if self.place == Spot::Box {
            return false;
        }
        let (field, seen) = (self.bounds, self.seen(window));
        let Some(by) = out_of(field, seen) else {
            return false;
        };
        // Over the field, for what scrolls in it to stay as it is.
        let within = |at: Pixels, from: Pixels, to: Pixels| at.min(to - px(1.)).max(from);
        let at = point(
            within(field.center().x, seen.left(), seen.right()),
            within(field.top() - px(2.), seen.top(), seen.bottom()),
        );
        window.defer(cx, move |window, cx| {
            let moved = ScrollEvent {
                position: at,
                delta: ScrollDelta::Pixels(point(Pixels::ZERO, by)),
                modifiers: Modifiers::default(),
                touch_phase: TouchPhase::Started,
                source: ScrollSource::Touch,
            };
            window.dispatch_event(PlatformInput::Scroll(moved), cx);
            leave(window, cx);
        });
        true
    }
}

/// How far down to move what lies at `field` for it to be seen in `seen`, clear of its edges: none where it is, or is
/// taller and seen from its top.
fn out_of(field: Bounds<Pixels>, seen: Bounds<Pixels>) -> Option<Pixels> {
    /// What stays clear over and under the field.
    const AROUND: Pixels = px(10.);
    /// What is not looked at: a field is laid out between two pixels.
    const LEAST: Pixels = px(1.);

    let over = seen.top() - field.top();
    let under = field.bottom() - seen.bottom();
    let tall = field.size.height + AROUND * 2. > seen.size.height;
    if over > LEAST || (tall && under > LEAST && -over > AROUND + LEAST) {
        Some(over + AROUND)
    } else if !tall && under > LEAST {
        Some(-under - AROUND)
    } else {
        None
    }
}

thread_local! {
    static TYPED: RefCell<Option<Typed>> = const { RefCell::new(None) };
    /// Where what is painted now is.
    static PLACE: Cell<Spot> = const { Cell::new(Spot::Apart) };
}

/// The field typed in on a device used by touch: the last drawn in [`typed`] while it has the focus.
pub(super) fn typed_in(window: &Window, cx: &App) -> Option<Typed> {
    let focused = window.focused(cx)?;
    TYPED.with_borrow(|typed| typed.clone().filter(|typed| typed.focus == focused))
}

/// `field`, for [`typed_in`] to tell where it is while it `has_focus`: at `place` given where it was drawn, for one of
/// which a part alone is to be seen.
pub(super) fn typed(
    field: impl IntoElement,
    has_focus: impl Fn(&Window, &App) -> bool + 'static,
    place: impl Fn(Bounds<Pixels>, &App) -> Bounds<Pixels> + 'static,
) -> AnyElement {
    let field = field.into_any_element();
    if !on() {
        return field;
    }
    TypedField {
        field,
        has_focus: Box::new(has_focus),
        place: Box::new(place),
    }
    .into_any_element()
}

/// What tells whether a field has the focus, and where of it, as drawn, is typed in.
type HasFocus = Box<dyn Fn(&Window, &App) -> bool>;
type Place = Box<dyn Fn(Bounds<Pixels>, &App) -> Bounds<Pixels>>;

/// What [`typed`] draws: the field as it is.
struct TypedField {
    field: AnyElement,
    has_focus: HasFocus,
    place: Place,
}

impl Element for TypedField {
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
        (self.field.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.field.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.field.paint(window, cx);
        if (self.has_focus)(window, cx)
            && let Some(focus) = window.focused(cx)
        {
            let typed = Typed {
                focus: focus.downgrade(),
                bounds: (self.place)(bounds, cx),
                clip: window.content_mask().bounds,
                place: PLACE.get(),
            };
            TYPED.set(Some(typed));
        }
    }
}

/// `conversation`, which goes on under the message box: a field in it is brought over that.
pub(super) fn under_box(conversation: impl IntoElement) -> AnyElement {
    if on() {
        placed(conversation, Spot::Under)
    } else {
        conversation.into_any_element()
    }
}

fn placed(child: impl IntoElement, place: Spot) -> AnyElement {
    let child = child.into_any_element();
    Placed { child, place }.into_any_element()
}

/// What [`placed`] draws: the child as it is.
struct Placed {
    child: AnyElement,
    place: Spot,
}

impl Element for Placed {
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
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.prepaint(window, cx);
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
        let around = PLACE.replace(self.place);
        self.child.paint(window, cx);
        PLACE.set(around);
    }
}
