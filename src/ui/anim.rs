// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! gasho-web's moving parts, moved by [`gasho_gpui::motion`]: a spinner, a ping and a pulse, which go on for as long as
//! they are drawn, and a bell that shakes as it comes ([`Motion`]); a value that moves to where it is set, as a CSS
//! transition or framer-motion moves it ([`TransitionExt::with_transition`]), which turns the chevrons; what comes and
//! goes as framer-motion's `AnimatePresence` lets it ([`presence`]); and a height and a place that move as what is laid
//! out changes ([`fit_height`], framer-motion's `layout`).
//!
//! GPUI 0.3.0 draws a view again on each frame an animation drawn in it asks for (`Window::request_animation_frame`
//! notifies the view being drawn), and a notified view makes the views it is drawn in dirty, cached or not
//! (`Window::mark_view_dirty`). An animation that goes on in a cached view would so draw that whole view again on each
//! frame, and so would one in a view of its own drawn in it. A [`Motion`] in a cached view is therefore laid out there
//! without being drawn ([`Motion::over`]), and a [`Layer`], a view drawn over the cached view and not in it, draws it
//! moving where it was laid out: its frames draw the layer again, and not the cached view. A transition stays in the
//! view it is drawn in, which it draws again for its few frames only.
//!
//! The window draws `Root` cached ([`super::Shell`]): a part that goes on moving in `Root` is laid out
//! `.over(&root.parts.root_motion)`, one in a popover `Root` draws deferred (at priority 1) over
//! `root.parts.popover_motion`, whose layer is deferred after it, one in a dialog `Root` draws
//! `.over(&root.parts.modal_motion)`, one in the command palette over `root.parts.palette_motion`, one that `Root`
//! draws over (the glow under the message box) over `root.parts.beneath_motion`, whose layer is drawn under `Root` and
//! over the conversation, and one in the conversation over the conversation's slots. The panel beside the conversation
//! and what lies over the window (the drawer, the viewers, the accounts) are cached views of their own, with layers of
//! their own: a part there is laid out `.over(&root.parts.dock_motion)` or `.over(&root.parts.overlays_motion)`.
//!
//! A layer draws a part out of the element it is laid out in, which does not dim it: a part in a disabled button
//! (`disabled:opacity-50`) is drawn in a [`dimmed`] color.
//!
//! Where the OS asks for less motion ([`motion_reduced`]), a part gasho-web stops (`motion-reduce:animate-none`,
//! `useReducedMotion`) is drawn still ([`Motion::reduced_to`]), and asks for no frames.
//!
//! A part reads the time it is drawn at from gpui's clock (`cx.background_executor().now()`), as gpui's own animations
//! do, and not from `Instant::now()`: tests move that clock on (`advance_clock`), and see each part at a set time on
//! however slow a machine.

use crate::ui::theme::rgb;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use gasho_gpui::motion::{self, DurationSpring, Ping, Spring, SpringMove, SpringRun, Tween};
use gpui::{
    Animation, AnimationExt, AnyElement, App, Bounds, ContentMask, Context, ElementId, Empty, Global, GlobalElementId,
    Hsla, InspectorElementId, LayoutId, Pixels, Render, Svg, Transformation, Window, canvas, div, percentage,
    prelude::*, px, radians,
};

use super::icons::icon;
use super::theme::{AMBER, FOREGROUND, Tint};

mod focus;
mod hover;
mod layout;
mod presence;
mod press;

pub(super) use focus::{FocusAlong, focus_along, lit_along};
#[cfg(all(test, target_os = "linux"))]
pub(super) use hover::frames as hover_frames;
#[cfg(all(test, target_os = "linux"))]
pub(super) use hover::seen as hover_seen;
pub(super) use hover::{GroupHoverExt, GroupLit, HoverColors, HoverColorsExt, Hovered, mix_oklab};
pub(super) use layout::{Slide, fit_height, part_height};
pub(super) use presence::{Listeners, Way, presence, presence_list, swap};
pub(super) use press::{PressExt, Pressed, pressed_icon};

/// Whether the OS asks for less motion, as read last ([`read_reduced_motion`]).
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct ReducedMotion {
    reduce: bool,
    /// Whether it failed to be read before, and that was logged.
    failed: bool,
}

impl Global for ReducedMotion {}

/// Whether the OS asks for less motion (`prefers-reduced-motion: reduce`): not, before it is read or where it cannot be.
pub(super) fn motion_reduced(cx: &App) -> bool {
    cx.try_global::<ReducedMotion>().is_some_and(|motion| motion.reduce)
}

/// Has the window's OS ask for less motion, or not, as [`read_reduced_motion`] would have read it.
#[cfg(test)]
pub(super) fn set_motion_reduced(cx: &mut App, reduce: bool) {
    cx.set_global(ReducedMotion { reduce, failed: false });
}

/// Asks the OS whether it asks for less motion, and draws the windows again if that changed: run as the window comes
/// to the front, after the OS's settings may have been changed. Not read, motion is not reduced; only the first failure
/// is logged, as it fails alike each time.
pub(super) fn read_reduced_motion(cx: &mut App) {
    cx.spawn(async move |cx| {
        let read = gasho_gpui::reduced_motion::os_reduces_motion().await;
        cx.update(|cx| {
            let was = cx.try_global::<ReducedMotion>().copied().unwrap_or_default();
            let now = match read {
                Ok(reduce) => ReducedMotion { reduce, ..was },
                Err(e) => {
                    if !was.failed {
                        eprintln!("OS の「動きを減らす」の設定を読めませんでした。動きは減らしません: {e}");
                    }
                    ReducedMotion {
                        reduce: false,
                        failed: true,
                    }
                }
            };
            cx.set_global(now);
            if now.reduce != was.reduce {
                cx.refresh_windows();
            }
        })
    })
    .detach();
}

/// A part that moves for as long as it is drawn, as a CSS animation that repeats, or once as it is first drawn, by an
/// animation run once. Drawn as an element where nothing around it is cached; in a cached view, [`Self::over`] it.
#[derive(Clone)]
pub(super) struct Motion {
    id: ElementId,
    animation: Animation,
    draw: Rc<dyn Fn(f32) -> AnyElement>,
    /// The delta it stands still at where the OS asks for less motion; where none, it moves all the same.
    reduced: Option<f32>,
}

impl Motion {
    /// The part `draw` draws at each delta of `animation`.
    pub(super) fn new(
        id: impl Into<ElementId>,
        animation: Animation,
        draw: impl Fn(f32) -> AnyElement + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            animation,
            draw: Rc::new(draw),
            reduced: None,
        }
    }

    /// The part drawn still at `delta` where the OS asks for less motion, as gasho-web stops it there
    /// (`motion-reduce:animate-none`). A part not so set moves all the same, as gasho-web's `animate-spin` does where
    /// it is not told otherwise.
    pub(super) fn reduced_to(self, delta: f32) -> Self {
        Self {
            reduced: Some(delta),
            ..self
        }
    }

    /// The part laid out in a cached view, still and not drawn, for `layer` to draw it moving there.
    pub(super) fn over(self, layer: &Slots) -> impl IntoElement + use<> {
        let at = Rc::new(Cell::new(None));
        let still = (self.draw)(0.);
        layer.0.borrow_mut().push(Slot {
            motion: self,
            at: at.clone(),
        });
        Held { still, at }
    }
}

impl Element for Motion {
    type RequestLayoutState = AnyElement;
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
    ) -> (LayoutId, AnyElement) {
        let mut part = match self.reduced.filter(|_| motion_reduced(cx)) {
            Some(delta) => (self.draw)(delta),
            None => {
                #[cfg(test)]
                moving::count(window.current_view());
                let draw = self.draw.clone();
                Empty
                    .into_any_element()
                    .with_animation(self.id.clone(), self.animation.clone(), move |_, delta| draw(delta))
                    .into_any_element()
            }
        };
        (part.request_layout(window, cx), part)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        part: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        part.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        part: &mut AnyElement,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        part.paint(window, cx);
    }
}

/// How many parts each view drew moving, each of which asks for frames for it: the tests' measure of the parts drawn
/// still.
#[cfg(test)]
pub(super) mod moving {
    use std::cell::RefCell;
    use std::collections::HashMap;

    use gpui::EntityId;

    thread_local! {
        static TIMES: RefCell<HashMap<EntityId, usize>> = RefCell::default();
    }

    pub(super) fn count(view: EntityId) {
        TIMES.with_borrow_mut(|times| *times.entry(view).or_default() += 1);
    }

    pub(in super::super) fn times(view: EntityId) -> usize {
        TIMES.with_borrow(|times| times.get(&view).copied().unwrap_or(0))
    }

    /// Forgets the counts, for a new app whose views take the ids of the last one's.
    pub(super) fn forget() {
        TIMES.with_borrow_mut(HashMap::clear);
    }
}

/// Where a part was laid out, and the bounds it is cut to there.
type At = Rc<Cell<Option<(Bounds<Pixels>, Bounds<Pixels>)>>>;

struct Slot {
    motion: Motion,
    at: At,
}

/// The parts that move in a cached view, where the view laid them out, for its [`Layer`] to draw them.
#[derive(Clone, Default)]
pub(super) struct Slots(Rc<RefCell<Vec<Slot>>>);

impl Slots {
    /// Forgets the parts: run as the cached view is drawn again, which lays out the parts it still has.
    pub(super) fn clear(&self) {
        self.0.borrow_mut().clear();
    }

    /// The parts laid out where they can be seen, where they were laid out, and the bounds they are cut to.
    fn shown(&self) -> Vec<(Motion, Bounds<Pixels>, Bounds<Pixels>)> {
        self.0
            .borrow()
            .iter()
            .filter_map(|slot| {
                let (bounds, clip) = slot.at.get()?;
                bounds.intersects(&clip).then(|| (slot.motion.clone(), bounds, clip))
            })
            .collect()
    }
}

/// A part of a cached view laid out and not drawn: it is drawn by the view's [`Layer`] where it is laid out.
struct Held {
    still: AnyElement,
    at: At,
}

impl Element for Held {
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
        (self.still.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        _: &mut App,
    ) {
        self.at.set(Some((bounds, window.content_mask().bounds)));
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }
}

/// Draws the moving parts of a cached view, where the view laid them out, over it. It is drawn after the view, and
/// out of it: as it reads where the parts are once the view has laid them out, it draws them in the same frame.
pub(super) struct Layer {
    slots: Slots,
    /// How many parts it drew in its last frame.
    #[cfg(all(test, target_os = "linux"))]
    drew: Rc<Cell<usize>>,
}

impl Layer {
    pub(super) fn new(slots: Slots) -> Self {
        Self {
            slots,
            #[cfg(all(test, target_os = "linux"))]
            drew: Rc::default(),
        }
    }
}

impl Render for Layer {
    fn render(&mut self, _: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(all(test, target_os = "linux"))]
        super::parts::drawn::count(_cx.entity_id());
        let slots = self.slots.clone();
        #[cfg(all(test, target_os = "linux"))]
        let drew = self.drew.clone();
        canvas(
            move |_, window, cx| {
                slots
                    .shown()
                    .into_iter()
                    .map(|(motion, bounds, clip)| {
                        let mut part = motion.into_any_element();
                        window.with_content_mask(Some(ContentMask { bounds: clip }), |window| {
                            part.layout_as_root(bounds.size.into(), window, cx);
                            part.prepaint_at(bounds.origin, window, cx);
                        });
                        (part, clip)
                    })
                    .collect::<Vec<_>>()
            },
            move |_, parts, window, cx| {
                #[cfg(all(test, target_os = "linux"))]
                drew.set(parts.len());
                for (mut part, clip) in parts {
                    window.with_content_mask(Some(ContentMask { bounds: clip }), |window| part.paint(window, cx));
                }
            },
        )
        .absolute()
        .inset_0()
    }
}

/// `animate-spin`: a Lucide icon turning once a second.
pub(super) fn spinner(id: impl Into<ElementId>, name: &'static str, size: f32, color: impl Into<Hsla>) -> Motion {
    let color = color.into();
    Motion::new(id, motion::spin(), move |turn| {
        icon(name, size, color)
            .with_transformation(Transformation::rotate(percentage(turn)))
            .into_any_element()
    })
}

/// `color` as a disabled button (`disabled:opacity-50`) shows it, for a part a layer draws over the button.
pub(super) fn dimmed(color: impl Tint) -> Hsla {
    Hsla::from(color.tint()).opacity(0.5)
}

/// The opacity gasho-web starts a ping at (`opacity-60`, or a color at 60%).
const PING_OPACITY: f32 = 0.6;

/// A round dot of a state, `size` across, that pings: behind it, `animate-ping` grows a dot of its color to twice its
/// size and fades it out, each second. Where the OS asks for less motion, the ping stays under the dot, as large
/// (`motion-reduce:animate-none`).
pub(super) fn pinging_dot(id: impl Into<ElementId>, color: impl Tint, size: f32) -> Motion {
    Motion::new(id, motion::ping(), move |delta| {
        let (grown, opacity) = ping_grown(size, delta);
        let from = px((size - grown) / 2.);
        div()
            .relative()
            .flex_none()
            .size(px(size))
            .child(
                div()
                    .absolute()
                    .left(from)
                    .top(from)
                    .size(px(grown))
                    .rounded_full()
                    .bg(color.tint())
                    .opacity(opacity),
            )
            .child(div().absolute().inset_0().rounded_full().bg(color.tint()))
            .into_any_element()
    })
    .reduced_to(0.)
}

/// How big the bell is (`size-3.5`): over the place of the dot it stands in, it spills out of it (`-inset-0.5`).
const BELL_SIZE: f32 = 14.;

/// The bell gasho-web's `StatusDot` shows in place of a dot `size` across while what the dot stands for has a
/// notification not read yet: Lucide's `Bell` in amber, over the dot's place, shaking once as it comes, unless the OS
/// asks for less motion (`useReducedMotion`).
pub(super) fn shaking_bell(id: impl Into<ElementId>, size: f32) -> Motion {
    Motion::new(id, motion::bell_shake(), move |delta| {
        let from = px((size - BELL_SIZE) / 2.);
        div()
            .relative()
            .flex_none()
            .size(px(size))
            .child(
                icon("bell-unread", BELL_SIZE, rgb(AMBER))
                    .absolute()
                    .left(from)
                    .top(from)
                    .with_transformation(Transformation::rotate(radians(motion::bell_angle(delta).to_radians()))),
            )
            .into_any_element()
    })
    .reduced_to(0.)
}

/// How far across the ping behind a dot `size` across is, and how opaque, `delta` of the way through its round. gpui
/// scales no div, so the ping grows by its size about its middle.
fn ping_grown(size: f32, delta: f32) -> (f32, f32) {
    let ping = Ping::at(delta);
    (size * ping.scale, PING_OPACITY * ping.opacity)
}

/// `animate-pulse`: what `draw` draws, of an `opacity` of its own, dimming to half and back every two seconds.
pub(super) fn pulse<E: Styled + IntoElement>(
    id: impl Into<ElementId>,
    opacity: f32,
    draw: impl Fn() -> E + 'static,
) -> Motion {
    Motion::new(id, motion::pulse(), move |delta| {
        draw().opacity(pulsed(opacity, delta)).into_any_element()
    })
}

#[cfg(all(test, target_os = "linux"))]
impl Layer {
    /// How many moving parts the view under it laid out for it.
    pub(super) fn laid_out(&self) -> usize {
        self.slots.0.borrow().len()
    }

    /// The ids of the moving parts the view under it laid out for it, in the order it laid them out.
    pub(super) fn laid_out_ids(&self) -> Vec<String> {
        self.slots
            .0
            .borrow()
            .iter()
            .map(|slot| slot.motion.id.to_string())
            .collect()
    }

    /// How many of them it drew in its last frame.
    pub(super) fn drew(&self) -> usize {
        self.drew.get()
    }
}

/// The opacity of an element of `opacity` of its own, `delta` of the way through a round of `animate-pulse`: its
/// keyframes set only the middle, at half, and CSS takes their start and end from the element's own opacity.
fn pulsed(opacity: f32, delta: f32) -> f32 {
    let dimmed = 2. * (1. - motion::pulse_opacity(delta));
    opacity + (0.5 - opacity) * dimmed
}

/// How a value moves to where it is set: as a CSS transition, or as framer-motion moves a value it animates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Timing {
    /// A CSS transition (a [`Tween`] is one): set back to where it set off from while it moves, it goes back in as
    /// much of its time as it had come (CSS Transitions Level 1).
    Css(Tween),
    /// A framer-motion tween: set anew while it moves, it takes its whole time from where it is.
    Tween(Tween),
    /// A framer-motion spring set by its physics, run for as long as framer-motion runs it over the distance moved.
    /// Set anew while it moves, it goes on as fast as it went.
    Spring(Spring),
    /// A framer-motion spring set by its time and bounce. Set anew while it moves, it sets off from rest, as
    /// framer-motion sets off one that is to end at its time.
    DurationSpring(DurationSpring),
}

impl From<Tween> for Timing {
    fn from(tween: Tween) -> Self {
        Self::Css(tween)
    }
}

impl From<Spring> for Timing {
    fn from(spring: Spring) -> Self {
        Self::Spring(spring)
    }
}

impl From<DurationSpring> for Timing {
    fn from(spring: DurationSpring) -> Self {
        Self::DurationSpring(spring)
    }
}

/// An element with a value that moves to where it is set: drawn first at it, and moving from where it is by `timing`
/// each time it is set elsewhere.
pub(super) trait TransitionExt: IntoElement + Sized + 'static {
    /// `animator` draws the element at the value, which goes to `to`. `id` keeps where the value is, among the
    /// element's siblings: it does not change with `to`.
    fn with_transition(
        self,
        id: impl Into<ElementId>,
        to: f32,
        timing: impl Into<Timing>,
        animator: impl Fn(Self, f32) -> Self + 'static,
    ) -> Transition<Self> {
        self.with_transitions(id, [to], [timing.into()], move |element, [value]| {
            animator(element, value)
        })
    }

    /// As [`Self::with_transition`], for values that each go to their `to` by their `timing`.
    fn with_transitions<const N: usize>(
        self,
        id: impl Into<ElementId>,
        to: [f32; N],
        timing: [Timing; N],
        animator: impl Fn(Self, [f32; N]) -> Self + 'static,
    ) -> Transition<Self, N> {
        Transition {
            id: id.into(),
            to,
            timing,
            entering: None,
            element: Some(self),
            animator: Box::new(animator),
        }
    }
}

impl<E: IntoElement + 'static> TransitionExt for E {}

/// An element drawn at values that move to where they are set ([`TransitionExt::with_transition`]).
pub(super) struct Transition<E, const N: usize = 1> {
    id: ElementId,
    to: [f32; N],
    timing: [Timing; N],
    /// Where the values set off from as the element is first drawn, and how they go from there.
    entering: Option<([f32; N], [Timing; N])>,
    element: Option<E>,
    animator: Box<dyn Fn(E, [f32; N]) -> E>,
}

impl<E, const N: usize> Transition<E, N> {
    /// The values drawn first at `from`, going from there to their `to` by `timing` (framer-motion's `initial`).
    pub(super) fn entering(mut self, from: [f32; N], timing: [Timing; N]) -> Self {
        self.entering = Some((from, timing));
        self
    }

    /// Its values' courses at `now`: each set to go to its `to` from where `courses` had it, or, at first, from where
    /// they enter or there.
    fn courses(&self, courses: Option<[Course; N]>, now: Instant) -> [Course; N] {
        let (mut courses, timing) = match (courses, self.entering) {
            (Some(courses), _) => (courses, self.timing),
            (None, Some((from, timing))) => (from.map(Course::at), timing),
            (None, None) => (self.to.map(Course::at), self.timing),
        };
        for ((course, to), timing) in courses.iter_mut().zip(self.to).zip(timing) {
            course.set(to, timing, now);
        }
        courses
    }

    /// Its values `after` it sets off from `from`, as a window draws them once it was drawn at `from`.
    #[cfg(test)]
    pub(super) fn drawn_after(&self, from: [f32; N], after: Duration) -> [f32; N] {
        let start = Instant::now();
        self.courses(Some(from.map(Course::at)), start)
            .map(|course| course.value(start + after))
    }
}

impl<E: IntoElement + 'static, const N: usize> Element for Transition<E, N> {
    type RequestLayoutState = AnyElement;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, AnyElement) {
        let now = cx.background_executor().now();
        let id = id.expect("a transition has an id");
        let (values, moving) = window.with_element_state(id, |courses: Option<[Course; N]>, _| {
            let courses = self.courses(courses, now);
            let moving = courses.iter().any(|course| course.moving(now));
            ((courses.map(|course| course.value(now)), moving), courses)
        });
        if moving {
            window.request_animation_frame();
        }
        let element = self.element.take().expect("an element is laid out once");
        let mut element = (self.animator)(element, values).into_any_element();
        (element.request_layout(window, cx), element)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        element: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        element.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        element: &mut AnyElement,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        element.paint(window, cx);
    }
}

/// Where a transitioned value is going, and how it gets there: CSS Transitions Level 1's starting of a transition, and
/// its shortening of one that goes back to where it set off from; framer-motion's start of a new animation from where
/// the value is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Course {
    to: f32,
    run: Option<Run>,
}

/// A transition, from where the value was when it was set.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Run {
    from: f32,
    /// Where a CSS transition back is shortened to (the reversing-adjusted start value).
    back_to: f32,
    /// The part of the full time a CSS transition back takes (the reversing shortening factor).
    shortening: f32,
    start: Instant,
    ride: Ride,
}

/// The curve a run takes, over its time.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ride {
    Css(Tween),
    Tween(Tween),
    /// A spring set off from rest, over the way.
    Sprung(SpringRun),
    /// A spring set off at a speed, in the value's own units.
    Moved(SpringMove),
}

impl Ride {
    fn duration(self) -> Duration {
        match self {
            Self::Css(tween) | Self::Tween(tween) => tween.duration,
            Self::Sprung(run) => run.duration(),
            Self::Moved(spring) => spring.duration(),
        }
    }
}

impl Run {
    /// A run from `from` to `to` by `timing`, set off at `velocity` a second where a spring of physics goes on as fast
    /// as the value went.
    fn new(from: f32, to: f32, timing: Timing, velocity: f32, start: Instant) -> Self {
        let ride = match timing {
            Timing::Css(tween) => Ride::Css(tween),
            Timing::Tween(tween) => Ride::Tween(tween),
            Timing::Spring(spring) => Ride::Moved(spring.set_off(from, to, velocity)),
            Timing::DurationSpring(spring) => Ride::Sprung(spring.run()),
        };
        Self {
            from,
            back_to: from,
            shortening: 1.,
            start,
            ride,
        }
    }

    fn progress(&self, now: Instant) -> f32 {
        let duration = self.ride.duration();
        if duration.is_zero() {
            return 1.;
        }
        self.secs(now) / duration.as_secs_f32()
    }

    fn secs(&self, now: Instant) -> f32 {
        now.saturating_duration_since(self.start).as_secs_f32()
    }

    /// Where the value is at `now`, while the run goes on.
    fn value(&self, to: f32, now: Instant) -> f32 {
        let along = |part: f32| self.from + (to - self.from) * part;
        match self.ride {
            Ride::Css(tween) | Ride::Tween(tween) => along(tween.ease.at(self.progress(now))),
            Ride::Sprung(run) => along(run.at(self.progress(now))),
            Ride::Moved(spring) => spring.value(self.secs(now)),
        }
    }
}

impl Course {
    /// The value at rest at `to`, as it is first drawn.
    pub(super) fn at(to: f32) -> Self {
        Self { to, run: None }
    }

    /// Sets the value to go to `to` at `now`, from where it is, by `timing`. A CSS transition back to where it set off
    /// from takes as much of its time as it had come.
    pub(super) fn set(&mut self, to: f32, timing: impl Into<Timing>, now: Instant) {
        if to == self.to {
            return;
        }
        let timing = timing.into();
        let from = self.value(now);
        let velocity = self.velocity(now);
        let running = self.run.filter(|run| run.progress(now) < 1.);
        self.run = match (running, timing) {
            _ if from == to => None,
            (
                Some(
                    old @ Run {
                        ride: Ride::Css(old_tween),
                        ..
                    },
                ),
                Timing::Css(tween),
            ) if old.back_to == to => {
                let come = old_tween.ease.at(old.progress(now));
                let shortening = (come * old.shortening + 1. - old.shortening).abs().clamp(0., 1.);
                Some(Run {
                    from,
                    back_to: self.to,
                    shortening,
                    start: now,
                    ride: Ride::Css(Tween {
                        duration: tween.duration.mul_f32(shortening),
                        ..tween
                    }),
                })
            }
            _ => Some(Run::new(from, to, timing, velocity, now)),
        };
        self.to = to;
    }

    pub(super) fn value(&self, now: Instant) -> f32 {
        match self.run {
            Some(run) if run.progress(now) < 1. => run.value(self.to, now),
            _ => self.to,
        }
    }

    /// How fast the value goes at `now`, a second, where a spring of physics moves it: only such a spring is set off as
    /// fast as the value goes.
    fn velocity(&self, now: Instant) -> f32 {
        match self.run {
            Some(
                run @ Run {
                    ride: Ride::Moved(spring),
                    ..
                },
            ) => spring.velocity(run.secs(now)),
            _ => 0.,
        }
    }

    pub(super) fn moving(&self, now: Instant) -> bool {
        self.run.is_some_and(|run| run.progress(now) < 1.)
    }
}

/// How far a chevron turns as what it opens opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Turn {
    /// Lucide's chevron-right, a quarter turn down (`rotate-90`).
    Quarter,
    /// Lucide's chevron-down, a half turn up (`rotate-180`).
    Half,
}

impl Turn {
    fn icon(self) -> &'static str {
        match self {
            Self::Quarter => "chevron-right",
            Self::Half => "chevron-down",
        }
    }

    /// The part of a turn made, open.
    fn open(self) -> f32 {
        match self {
            Self::Quarter => 0.25,
            Self::Half => 0.5,
        }
    }
}

/// As [`chevron`], lit as the text is while `group`, the line it is on, is hovered: it takes the line's color in
/// gasho-web (`currentColor`).
pub(super) fn chevron_lit(
    id: impl Into<ElementId>,
    turn: Turn,
    open: bool,
    size: f32,
    color: impl Into<Hsla>,
    group: &'static str,
    tween: Tween,
) -> Transition<GroupLit<Svg>> {
    icon(turn.icon(), size, color)
        .group_hover_now(group, |icon| icon.text_color(FOREGROUND()))
        .with_transition(id, if open { turn.open() } else { 0. }, tween, |icon, turned| {
            icon.map_element(|icon| icon.with_transformation(Transformation::rotate(percentage(turned))))
        })
}

/// A chevron that turns as `open` changes (`transition-transform`), over `tween`: [`Tween::TRANSITION`], or
/// `Tween::TRANSITION.lasting(200)` for `duration-200`.
pub(super) fn chevron(
    id: impl Into<ElementId>,
    turn: Turn,
    open: bool,
    size: f32,
    color: impl Into<Hsla>,
    tween: Tween,
) -> Transition<Svg> {
    icon(turn.icon(), size, color).with_transition(id, if open { turn.open() } else { 0. }, tween, |icon, turned| {
        icon.with_transformation(Transformation::rotate(percentage(turned)))
    })
}

/// How an icon of a [`morphing_icon`] is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Morphed {
    opacity: f32,
    scale: f32,
    /// The part of a turn it is turned by, clockwise.
    turn: f32,
}

/// The icon that goes and the icon that comes of a [`morphing_icon`], `along` of the way from the first to the second
/// (gasho-web's `animate` of each).
fn morphed(along: f32) -> [Morphed; 2] {
    let away = |along: f32| (1. - along, 1. - 0.35 * along);
    let ((going, going_scale), (coming, coming_scale)) = (away(along), away(1. - along));
    [
        Morphed {
            opacity: going,
            scale: going_scale,
            turn: -0.25 * along,
        },
        Morphed {
            opacity: coming,
            scale: coming_scale,
            turn: 0.25 * (1. - along),
        },
    ]
}

/// Lucide's `from` while not `active` and `to` while it is, `size` across, each turning into the other (gasho-web's
/// `MorphingIcon`, `components/ui/morphing-icon.tsx`): the one that goes fades, shrinks to 65% and turns a quarter
/// back, and the one that comes does so the other way round, over [`Tween::MORPHING_ICON`]. Where the OS asks for less
/// motion, they swap at once.
pub(super) fn morphing_icon(
    id: impl Into<ElementId>,
    [from, to]: [&'static str; 2],
    active: bool,
    size: f32,
    color: impl Into<Hsla>,
    cx: &App,
) -> Transition<gpui::Div> {
    let color = color.into();
    let tween = if motion_reduced(cx) {
        Tween::MORPHING_ICON.lasting(0)
    } else {
        Tween::MORPHING_ICON
    };
    let place = div().relative().flex_none().size(px(size));
    place.with_transition(
        id,
        if active { 1. } else { 0. },
        Timing::Tween(tween),
        move |place, along| {
            let drawn = |name, look: Morphed| {
                div().absolute().inset_0().flex().items_center().justify_center().child(
                    icon(name, size, color.opacity(look.opacity)).with_transformation(
                        // A quarter back is below `percentage`'s 0, which gpui asserts against.
                        Transformation::rotate(radians(look.turn * std::f32::consts::TAU))
                            .with_scaling(gpui::size(look.scale, look.scale)),
                    ),
                )
            };
            let [going, coming] = morphed(along);
            place.child(drawn(from, going)).child(drawn(to, coming))
        },
    )
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use gasho_gpui::motion::ease;
    use gpui::{point, size};

    use super::*;

    const MS: Duration = Duration::from_millis(1);

    #[test]
    fn a_value_is_drawn_first_where_it_is_set_and_moves_only_once_set_elsewhere() {
        let start = Instant::now();
        let mut course = Course::at(0.25);
        assert_eq!(course.value(start), 0.25);
        assert!(!course.moving(start));
        course.set(0.25, Tween::TRANSITION, start + 10 * MS);
        assert!(!course.moving(start + 10 * MS));

        course.set(0., Tween::TRANSITION, start);
        assert!(course.moving(start));
        assert_eq!(course.value(start), 0.25);
        let halfway = course.value(start + 75 * MS);
        assert!(
            (halfway - 0.25 * (1. - ease::TAILWIND.at(0.5))).abs() < 1e-6,
            "{halfway}"
        );
        assert_eq!(course.value(start + 150 * MS), 0.);
        assert!(!course.moving(start + 150 * MS));
    }

    #[test]
    fn a_value_set_back_while_moving_goes_back_in_as_much_time_as_it_came() {
        let start = Instant::now();
        let mut course = Course::at(0.);
        course.set(0.25, Tween::TRANSITION, start);
        let set_back = start + 60 * MS;
        let there = course.value(set_back);
        course.set(0., Tween::TRANSITION, set_back);
        assert_eq!(course.value(set_back), there);
        // It had come `ease(60/150)` of the way: going back takes as much of the 150ms.
        let back = Duration::from_secs_f32(0.15 * ease::TAILWIND.at(0.4));
        assert!(course.moving(set_back + back - MS));
        assert!(!course.moving(set_back + back + MS));
        assert_eq!(course.value(set_back + back + MS), 0.);

        // Set elsewhere, it takes the full time from where it is.
        let mut course = Course::at(0.);
        course.set(0.25, Tween::TRANSITION, start);
        course.set(0.5, Tween::TRANSITION, start + 60 * MS);
        assert!(course.moving(start + 200 * MS));
        assert_eq!(course.value(start + 210 * MS), 0.5);
    }

    #[test]
    fn a_framer_motion_tween_set_back_while_moving_takes_its_whole_time_from_where_it_is() {
        let start = Instant::now();
        let tween = Timing::Tween(Tween::TRANSITION);
        let mut course = Course::at(0.);
        course.set(1., tween, start);
        let set_back = start + 60 * MS;
        let there = course.value(set_back);
        course.set(0., tween, set_back);
        assert_eq!(course.value(set_back), there);
        assert!(course.moving(set_back + 149 * MS));
        let halfway = course.value(set_back + 75 * MS);
        assert!(
            (halfway - there * (1. - ease::TAILWIND.at(0.5))).abs() < 1e-6,
            "{halfway}"
        );
        assert_eq!(course.value(set_back + 150 * MS), 0.);
    }

    #[test]
    fn a_spring_runs_as_long_as_framer_motion_runs_it_over_the_distance_and_bounces() {
        let start = Instant::now();
        let mut course = Course::at(6.);
        course.set(44., Spring::GLIDE, start);
        let settle = Spring::GLIDE.settle_time(38.);
        let at = start + settle / 3;
        let want = 6. + 38. * Spring::GLIDE.value((settle / 3).as_secs_f32());
        assert!(
            (course.value(at) - want).abs() < 1e-3,
            "{} for {want}",
            course.value(at)
        );
        assert!(course.moving(start + settle - MS));
        assert!(!course.moving(start + settle));
        assert_eq!(course.value(start + settle), 44.);

        // Set by its time, it ends then whatever the distance, and goes past where it is set on the way.
        let mut corners = Course::at(20.);
        corners.set(14., DurationSpring::SEND_BUTTON, start);
        let duration = DurationSpring::SEND_BUTTON.duration();
        assert!((1..100).any(|i| corners.value(start + duration * i / 100) < 14.));
        assert!(corners.moving(start + duration - MS));
        assert_eq!(corners.value(start + duration), 14.);
    }

    #[test]
    fn a_spring_of_physics_set_anew_goes_on_as_fast_as_it_went_and_one_set_by_its_time_sets_off_from_rest() {
        let start = Instant::now();
        let turned = start + 60 * MS;

        let mut glide = Course::at(6.);
        glide.set(44., Spring::GLIDE, start);
        let (from, velocity) = (glide.value(turned), glide.velocity(turned));
        assert!(velocity > 100., "{velocity}");
        glide.set(6., Spring::GLIDE, turned);
        let gone_on = Spring::GLIDE.set_off(from, 6., velocity);
        assert!((glide.value(turned + 30 * MS) - gone_on.value(0.03)).abs() < 1e-3);
        assert!(
            glide.value(turned + 5 * MS) > from,
            "it goes on down before it turns back"
        );
        assert!((glide.velocity(turned) - velocity).abs() < 1e-2);

        let mut corners = Course::at(20.);
        corners.set(14., DurationSpring::SEND_BUTTON, start);
        let from = corners.value(turned);
        corners.set(20., DurationSpring::SEND_BUTTON, turned);
        let from_rest = from + (20. - from) * DurationSpring::SEND_BUTTON.run().at(0.1);
        let at = turned + DurationSpring::SEND_BUTTON.duration().mul_f32(0.1);
        assert!((corners.value(at) - from_rest).abs() < 1e-4, "{}", corners.value(at));
        assert_eq!(corners.velocity(turned), 0., "it tells no speed to hand on");
    }

    #[test]
    fn a_chevron_turns_a_quarter_or_a_half_of_a_turn_open() {
        let white = gpui::white();
        let quarter = chevron("fold", Turn::Quarter, true, 14., white, Tween::TRANSITION);
        assert_eq!((quarter.to, quarter.timing), ([0.25], [Timing::Css(Tween::TRANSITION)]));
        let half = chevron("menu", Turn::Half, true, 14., white, Tween::TRANSITION.lasting(200));
        assert_eq!(
            (half.to, half.timing),
            ([0.5], [Timing::Css(Tween::TRANSITION.lasting(200))])
        );
        for turn in [Turn::Quarter, Turn::Half] {
            assert_eq!(chevron("shut", turn, false, 14., white, Tween::TRANSITION).to, [0.]);
        }
        assert_eq!(
            (Turn::Quarter.icon(), Turn::Half.icon()),
            ("chevron-right", "chevron-down")
        );
    }

    #[test]
    fn a_morphing_icon_turns_one_icon_into_the_other_over_300ms_or_at_once_with_less_motion() {
        let app = gpui::TestAppContext::single();
        app.update(|cx| {
            let icons = ["panel-top-close", "panel-top-open"];
            let part = morphing_icon("header", icons, true, 16., gpui::white(), cx);
            assert_eq!((part.to, part.timing), ([1.], [Timing::Tween(Tween::MORPHING_ICON)]));
            assert_eq!(morphing_icon("header", icons, false, 16., gpui::white(), cx).to, [0.]);

            set_motion_reduced(cx, true);
            let part = morphing_icon("header", icons, true, 16., gpui::white(), cx);
            assert_eq!(part.drawn_after([0.], Duration::ZERO), [1.]);
        });

        // gasho-web's `animate`: shown, as large as its place and upright; or gone, at 65% and a quarter turned.
        let shown = Morphed {
            opacity: 1.,
            scale: 1.,
            turn: 0.,
        };
        let away = |turn| Morphed {
            opacity: 0.,
            scale: 0.65,
            turn,
        };
        assert_eq!(morphed(0.), [shown, away(0.25)]);
        assert_eq!(morphed(1.), [away(-0.25), shown]);
    }

    #[test]
    fn a_part_over_a_disabled_button_is_dimmed_to_half_as_the_button_is() {
        let full = Hsla::from(rgb(0xa3a3a3));
        let dim = dimmed(0xa3a3a3);
        assert_eq!((dim.h, dim.s, dim.l), (full.h, full.s, full.l));
        assert_eq!(dim.a, 0.5);
    }

    #[test]
    fn a_spinner_and_a_ping_go_round_each_second_and_a_pulse_each_two() {
        for (part, secs) in [
            (spinner("spin", "loader-circle", 16., gpui::white()), 1),
            (pinging_dot("ping", 0xf59e0b, 8.), 1),
            (pulse("pulse", 1., div), 2),
        ] {
            assert!(!part.animation.oneshot, "{:?}", part.id);
            assert_eq!(part.animation.duration, Duration::from_secs(secs), "{:?}", part.id);
        }
    }

    #[test]
    fn a_ping_grows_out_of_its_dot_to_twice_across_and_fades_from_60_percent() {
        assert_eq!(ping_grown(8., 0.), (8., 0.6));
        let (across, opacity) = ping_grown(8., 0.375);
        assert!((across - 8. * Ping::at(0.375).scale).abs() < 1e-6, "{across}");
        assert!((opacity - 0.6 * Ping::at(0.375).opacity).abs() < 1e-6, "{opacity}");
        for delta in [0.75, 0.9, 1.] {
            assert_eq!(ping_grown(8., delta), (16., 0.), "{delta}");
        }
    }

    #[test]
    fn a_pulse_dims_an_element_from_its_own_opacity_to_half_and_back() {
        for delta in [0., 0.2, 0.5, 0.8, 1.] {
            assert!(
                (pulsed(1., delta) - motion::pulse_opacity(delta)).abs() < 1e-6,
                "{delta}"
            );
        }
        // A tick of a turn not shown is at 70%: it pulses from there, and not from opaque.
        assert!((pulsed(0.7, 0.) - 0.7).abs() < 1e-6);
        assert!((pulsed(0.7, 0.5) - 0.5).abs() < 1e-6);
        assert!((pulsed(0.7, 1.) - 0.7).abs() < 1e-6);
        let quarter = (motion::pulse_opacity(0.25) - 1.) / -0.5;
        assert!((pulsed(0.7, 0.25) - (0.7 - 0.2 * quarter)).abs() < 1e-6);
        assert!((pulsed(0.7, 0.25) - pulsed(0.7, 0.75)).abs() < 1e-6);
    }

    /// A part over a cached view, laid out by it at `bounds` and cut to `clip`, as its prepaint records it.
    fn laid_out(slots: &Slots, id: &'static str, at: Option<(Bounds<Pixels>, Bounds<Pixels>)>) {
        let held = Motion::new(id, motion::spin(), |_| Empty.into_any_element()).over(slots);
        drop(held);
        let slots = slots.0.borrow();
        slots.last().expect("the part is kept for the layer").at.set(at);
    }

    #[test]
    fn a_layer_draws_the_parts_laid_out_where_they_can_be_seen_until_the_view_is_drawn_again() {
        let slots = Slots::default();
        let view = Bounds::new(point(px(0.), px(0.)), size(px(400.), px(300.)));
        let spot = |y: f32| Bounds::new(point(px(10.), px(y)), size(px(16.), px(16.)));
        laid_out(&slots, "laid-out", Some((spot(20.), view)));
        laid_out(&slots, "scrolled-away", Some((spot(320.), view)));
        laid_out(&slots, "not-laid-out", None);
        let shown = slots.shown();
        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].0.id, ElementId::from("laid-out"));
        assert_eq!((shown[0].1, shown[0].2), (spot(20.), view));

        // A cached view drawn from its last frame lays nothing out again: the layer goes on drawing what it laid out.
        assert_eq!(slots.shown().len(), 1);
        slots.clear();
        assert!(
            slots.shown().is_empty(),
            "drawn without the part, the layer asks for no frames"
        );
    }

    /// A view of parts drawn where nothing is cached.
    struct Parts(Vec<Motion>);

    impl Render for Parts {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().children(self.0.clone())
        }
    }

    /// How many of `parts` are drawn moving, by a window whose OS does or does not ask for less motion, as a view
    /// draws them and as a layer draws them.
    fn drawn_moving(reduce: bool, parts: impl Fn() -> Vec<Motion>) -> (usize, usize) {
        moving::forget();
        let mut app = gpui::TestAppContext::single();
        app.update(|cx| set_motion_reduced(cx, reduce));
        let (view, _) = app.add_window_view(|_, _| Parts(parts()));

        let slots = Slots::default();
        let spot = Bounds::new(point(px(10.), px(10.)), size(px(16.), px(16.)));
        for part in parts() {
            drop(part.over(&slots));
            slots
                .0
                .borrow()
                .last()
                .expect("kept for the layer")
                .at
                .set(Some((spot, spot)));
        }
        let (layer, _) = app.add_window_view(|_, _| Layer::new(slots));
        (moving::times(view.entity_id()), moving::times(layer.entity_id()))
    }

    #[test]
    fn where_the_os_asks_for_less_motion_what_gasho_web_stops_is_drawn_still_and_asks_for_no_frames() {
        let stopped = || {
            vec![
                pinging_dot("ping", AMBER, 8.),
                shaking_bell("bell", 10.),
                spinner("stopped-spin", "loader-circle", 16., gpui::white()).reduced_to(0.),
            ]
        };
        let moving_all_the_same = || {
            vec![
                spinner("spin", "loader-circle", 16., gpui::white()),
                pulse("pulse", 1., div),
            ]
        };
        assert_eq!(drawn_moving(true, stopped), (0, 0));
        assert_eq!(drawn_moving(false, stopped), (3, 3));
        assert_eq!(drawn_moving(true, moving_all_the_same), (2, 2));
        assert_eq!(drawn_moving(false, moving_all_the_same), (2, 2));
    }

    #[test]
    fn a_part_stopped_where_the_os_asks_for_less_motion_is_drawn_where_gasho_web_leaves_it() {
        let drawn = Rc::new(Cell::new(None));
        let part = Motion::new("spin", motion::spin(), {
            let drawn = drawn.clone();
            move |delta| {
                drawn.set(Some(delta));
                Empty.into_any_element()
            }
        })
        .reduced_to(0.25);
        let mut app = gpui::TestAppContext::single();
        app.update(|cx| set_motion_reduced(cx, true));
        app.add_empty_window()
            .draw(point(px(0.), px(0.)), size(px(40.), px(40.)), |_, _| part);
        assert_eq!(drawn.get(), Some(0.25));

        // gasho-web's ping stands still as large as its dot, under it; its bell, unturned.
        assert_eq!(ping_grown(8., 0.), (8., 0.6));
        assert_eq!(motion::bell_angle(0.), 0.);
    }

    #[test]
    fn a_part_laid_out_over_a_layer_is_drawn_still_where_it_is() {
        let drawn = Rc::new(Cell::new(None));
        let slots = Slots::default();
        let part = Motion::new("spin", motion::spin(), {
            let drawn = drawn.clone();
            move |delta| {
                drawn.set(Some(delta));
                Empty.into_any_element()
            }
        });
        drop(part.over(&slots));
        assert_eq!(drawn.get(), Some(0.), "laid out at the start of its round");
    }
}
