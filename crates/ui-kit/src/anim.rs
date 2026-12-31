// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! gasho-web's moving parts, moved by [`gasho_gpui_primitives::motion`]: a spinner, a ping and a pulse, which go on for
//! as long as they are drawn, and a bell that shakes as it comes ([`Motion`]); a value that moves to where it is set,
//! as a CSS transition or framer-motion moves it ([`TransitionExt::with_transition`]), which turns the chevrons; and
//! what gives way to another as framer-motion's `AnimatePresence` lets it ([`swap`]). The value's course, the colors
//! under the pointer, an icon turned into another and a place moved as what is laid out changes are egpui's
//! (`egpui::motion`, `egpui::hover`, `egpui::MorphingIcon`, `egpui::layout_motion`), given gasho-web's curves and
//! springs.
//!
//! GPUI 0.3.0 draws a view again on each frame an animation drawn in it asks for (`Window::request_animation_frame`
//! notifies the view being drawn), and a notified view makes the views it is drawn in dirty, cached or not
//! (`Window::mark_view_dirty`). An animation that goes on in a cached view would so draw that whole view again on each
//! frame, and so would one in a view of its own drawn in it. A [`Motion`] in a cached view is therefore laid out there
//! without being drawn ([`Motion::over`]), and a [`Layer`], a view drawn over the cached view and not in it, draws it
//! moving where it was laid out: its frames draw the layer again, and not the cached view. A transition stays in the
//! view it is drawn in, which it draws again for its few frames only.
//!
//! gasho-gpui's window draws `Root` cached (`Shell`, src/ui/parts.rs): a part that goes on moving in `Root` is laid
//! out `.over(&root.parts.root_motion)`, one in the popover the tabs draw deferred (at priority 1) over a layer
//! deferred after it, one in a dialog `Root` draws `.over(&root.parts.modal_motion)`, one in the command palette
//! over `root.parts.palette_motion`, one that lies under the message box (its glow) over a layer drawn under the
//! box and over the conversation, and one in the conversation over the conversation's slots. The panel beside the
//! conversation and what lies over the window (the drawer, the viewers, the accounts) are cached views of their
//! own, with layers of their own: a part there is laid out `.over(&root.parts.dock_motion)` or
//! `.over(&root.parts.overlays_motion)`.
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

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use egpui::{Icon, MorphingIcon};
use gasho_gpui_primitives::motion::{self, DurationSpring, Ping, Spring, Tween};
use gpui::{
    Animation, AnimationExt, AnyElement, App, Bounds, ContentMask, Context, ElementId, Empty, Global, GlobalElementId,
    Hsla, InspectorElementId, LayoutId, Pixels, Render, Svg, Transformation, Window, canvas, div, percentage,
    prelude::*, px, radians,
};

use crate::icons::{self, icon};
use crate::reading;
use crate::theme::{AMBER, FOREGROUND, Tint, rgb};

mod focus;
mod hover;
mod presence;
mod press;

#[cfg(any(test, feature = "test-support"))]
pub use egpui::hover::{frames as hover_frames, seen as hover_seen};
pub use focus::lit_along;
pub use hover::{GroupHoverExt, GroupLit, HoverColors, HoverColorsExt, Hovered, mix_oklab};
pub use presence::{Listeners, Way, swap};
pub use press::{PressExt, Pressed, pressed_icon};

/// Whether the OS asks for less motion, as read last ([`reduced_motion_read`]).
#[derive(Clone, Copy, Debug, Default)]
struct ReducedMotion {
    reduce: bool,
    /// Whether it failed to be read before, and that was logged.
    failed: bool,
}

impl Global for ReducedMotion {}

/// Whether the OS asks for less motion (`prefers-reduced-motion: reduce`): not, before it is read or where it cannot be.
pub fn motion_reduced(cx: &App) -> bool {
    cx.try_global::<ReducedMotion>().is_some_and(|motion| motion.reduce)
}

/// Has the window's OS ask for less motion, or not, as [`reduced_motion_read`] would have been told.
#[cfg(any(test, feature = "test-support"))]
pub fn set_motion_reduced(cx: &mut App, reduce: bool) {
    cx.set_global(ReducedMotion { reduce, failed: false });
}

/// Takes whether the OS asks for less motion, or why that could not be `read`, and draws the windows again if it changed.
/// Not read, motion is not reduced; only the first failure is logged, as it fails alike each time.
pub fn reduced_motion_read(read: Result<bool, String>, cx: &mut App) {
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
}

/// A part that moves for as long as it is drawn, as a CSS animation that repeats, or once as it is first drawn, by an
/// animation run once. Drawn as an element where nothing around it is cached; in a cached view, [`Self::over`] it.
#[derive(Clone)]
pub struct Motion {
    id: ElementId,
    /// None for a part that asks for its next frame itself, as it is drawn.
    animation: Option<Animation>,
    draw: Rc<dyn Fn(f32) -> AnyElement>,
    /// The delta it stands still at where the OS asks for less motion; where none, it moves all the same.
    reduced: Option<f32>,
}

impl Motion {
    /// The part `draw` draws at each delta of `animation`.
    pub fn new(id: impl Into<ElementId>, animation: Animation, draw: impl Fn(f32) -> AnyElement + 'static) -> Self {
        Self {
            id: id.into(),
            animation: Some(animation),
            draw: Rc::new(draw),
            reduced: None,
        }
    }

    /// The part `draw` draws, which asks for its next frame itself, at a time of its own.
    #[cfg(feature = "canary")]
    pub fn timing_itself(id: impl Into<ElementId>, draw: impl Fn(f32) -> AnyElement + 'static) -> Self {
        Self {
            id: id.into(),
            animation: None,
            draw: Rc::new(draw),
            reduced: None,
        }
    }

    /// The part drawn still at `delta` where the OS asks for less motion, as gasho-web stops it there
    /// (`motion-reduce:animate-none`). A part not so set moves all the same, as gasho-web's `animate-spin` does where
    /// it is not told otherwise.
    pub fn reduced_to(self, delta: f32) -> Self {
        Self {
            reduced: Some(delta),
            ..self
        }
    }

    /// The part laid out in a cached view, still and not drawn, for `layer` to draw it moving there.
    pub fn over(self, layer: &Slots) -> impl IntoElement + use<> {
        let at = Rc::new(Cell::new(None));
        let still = (self.draw)(0.);
        layer.0.borrow_mut().push(Slot {
            motion: self,
            at: at.clone(),
        });
        Held { still, at }
    }
}

/// `motion` where it is laid out, or, in a cached view, drawn over it by `layer`.
pub fn place(motion: Motion, layer: Option<&Slots>) -> AnyElement {
    match layer {
        Some(layer) => motion.over(layer).into_any_element(),
        None => motion.into_any_element(),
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
        let still = self.reduced.filter(|_| motion_reduced(cx));
        let mut part = match (still, &self.animation) {
            (Some(delta), _) => (self.draw)(delta),
            (None, None) => (self.draw)(0.),
            (None, Some(animation)) => {
                #[cfg(any(test, feature = "test-support"))]
                moving::count(window.current_view());
                let draw = self.draw.clone();
                Empty
                    .into_any_element()
                    .with_animation(self.id.clone(), animation.clone(), move |_, delta| draw(delta))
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
#[cfg(any(test, feature = "test-support"))]
pub mod moving {
    use std::cell::RefCell;
    use std::collections::HashMap;

    use gpui::EntityId;

    thread_local! {
        static TIMES: RefCell<HashMap<EntityId, usize>> = RefCell::default();
    }

    pub(super) fn count(view: EntityId) {
        TIMES.with_borrow_mut(|times| *times.entry(view).or_default() += 1);
    }

    pub fn times(view: EntityId) -> usize {
        TIMES.with_borrow(|times| times.get(&view).copied().unwrap_or(0))
    }

    /// Forgets the counts, for a new app whose views take the ids of the last one's.
    #[cfg(test)]
    pub(super) fn forget() {
        TIMES.with_borrow_mut(HashMap::clear);
    }
}

/// How many times each view was drawn, for the tests to tell a view drawn anew from one gpui drew from its cache.
#[cfg(any(test, feature = "test-support"))]
pub mod drawn {
    use std::cell::RefCell;
    use std::collections::HashMap;

    use gpui::EntityId;

    thread_local! {
        static TIMES: RefCell<HashMap<EntityId, usize>> = RefCell::default();
    }

    pub fn count(view: EntityId) {
        TIMES.with_borrow_mut(|times| *times.entry(view).or_default() += 1);
    }

    pub fn times(view: EntityId) -> usize {
        TIMES.with_borrow(|times| times.get(&view).copied().unwrap_or(0))
    }
}

/// Where a part was laid out, and the bounds it is cut to there.
type At = Rc<Cell<Option<(Bounds<Pixels>, Bounds<Pixels>)>>>;

struct Slot {
    motion: Motion,
    at: At,
}

/// A part as its layer draws it ([`Slots::shown`]).
struct Shown {
    motion: Motion,
    /// Where it was laid out.
    bounds: Bounds<Pixels>,
    /// What it is cut to, for the pointer.
    clip: Bounds<Pixels>,
    /// What it is cut to, as it is drawn.
    drawn: Bounds<Pixels>,
}

/// The parts that move in a cached view, where the view laid them out, for its [`Layer`] to draw them, and how much of
/// the view's end is under a part that takes the pointer there ([`Slots::end_under`]).
#[derive(Clone, Default)]
pub struct Slots(Rc<RefCell<Vec<Slot>>>, Rc<Cell<Pixels>>);

impl Slots {
    /// Forgets the parts: run as the cached view is drawn again, which lays out the parts it still has.
    pub fn clear(&self) {
        self.0.borrow_mut().clear();
        self.1.set(px(0.));
    }

    /// Its last `under` pixels take no pointer (gasho-gpui's `hit_above`): the view lays its parts out cut to above
    /// them, and draws them down to its end.
    pub fn end_under(&self, under: Pixels) {
        self.1.set(under);
    }

    /// Whether one of the parts laid out asks for its frames itself ([`Motion::timing_itself`]).
    #[cfg(feature = "canary")]
    pub fn any_timing_itself(&self) -> bool {
        self.0.borrow().iter().any(|slot| slot.motion.animation.is_none())
    }

    /// The parts laid out where they can be seen in `view`.
    fn shown(&self, view: Bounds<Pixels>) -> Vec<Shown> {
        let end = view.bottom() - self.1.get();
        self.0
            .borrow()
            .iter()
            .filter_map(|slot| {
                let (bounds, clip) = slot.at.get()?;
                let mut drawn = clip;
                // An image that moves would be seen to end above its ground, which the view draws.
                if slot.motion.animation.is_none() && (clip.bottom() - end).abs() < px(0.5) {
                    drawn.size.height = view.bottom() - clip.top();
                }
                bounds.intersects(&drawn).then(|| Shown {
                    motion: slot.motion.clone(),
                    bounds,
                    clip,
                    drawn,
                })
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
        // The layer draws it out of the code or the like it may be in, which has places of its own on screens read from
        // right to left.
        let (own, outer) = (window.horizontal_map(), window.outer_horizontal_map());
        let place = |bounds| own.bounds_in(outer, bounds);
        self.at.set(Some((place(bounds), place(window.content_mask().bounds))));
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
pub struct Layer {
    slots: Slots,
    /// How many parts it drew in its last frame.
    #[cfg(any(test, feature = "test-support"))]
    drew: Rc<Cell<usize>>,
}

impl Layer {
    pub fn new(slots: Slots) -> Self {
        Self {
            slots,
            #[cfg(any(test, feature = "test-support"))]
            drew: Rc::default(),
        }
    }
}

impl Render for Layer {
    fn render(&mut self, _: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(any(test, feature = "test-support"))]
        drawn::count(_cx.entity_id());
        let slots = self.slots.clone();
        #[cfg(any(test, feature = "test-support"))]
        let drew = self.drew.clone();
        canvas(
            move |view, window, cx| {
                slots
                    .shown(view)
                    .into_iter()
                    .map(|shown| {
                        let mut part = shown.motion.into_any_element();
                        window.with_content_mask(Some(ContentMask { bounds: shown.clip }), |window| {
                            part.layout_as_root(shown.bounds.size.into(), window, cx);
                            part.prepaint_at(shown.bounds.origin, window, cx);
                        });
                        (part, shown.drawn)
                    })
                    .collect::<Vec<_>>()
            },
            move |_, parts, window, cx| {
                #[cfg(any(test, feature = "test-support"))]
                drew.set(parts.len());
                for (mut part, drawn) in parts {
                    window.with_content_mask(Some(ContentMask { bounds: drawn }), |window| part.paint(window, cx));
                }
            },
        )
        .absolute()
        .inset_0()
    }
}

/// `animate-spin`: a Lucide icon turning once a second.
pub fn spinner(id: impl Into<ElementId>, name: &'static str, size: f32, color: impl Into<Hsla>) -> Motion {
    let color = color.into();
    Motion::new(id, motion::spin(), move |turn| {
        icon(name, size, color)
            .with_transformation(Transformation::rotate(percentage(turn)))
            .into_any_element()
    })
}

/// `color` as a disabled button (`disabled:opacity-50`) shows it, for a part a layer draws over the button.
pub fn dimmed(color: impl Tint) -> Hsla {
    Hsla::from(color.tint()).opacity(0.5)
}

/// The opacity gasho-web starts a ping at (`opacity-60`, or a color at 60%).
const PING_OPACITY: f32 = 0.6;

/// A round dot of a state, `size` across, that pings: behind it, `animate-ping` grows a dot of its color to twice its
/// size and fades it out, each second. Where the OS asks for less motion, the ping stays under the dot, as large
/// (`motion-reduce:animate-none`).
pub fn pinging_dot(id: impl Into<ElementId>, color: impl Tint, size: f32) -> Motion {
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
pub fn shaking_bell(id: impl Into<ElementId>, size: f32) -> Motion {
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
pub fn pulse<E: Styled + IntoElement>(
    id: impl Into<ElementId>,
    opacity: f32,
    draw: impl Fn() -> E + 'static,
) -> Motion {
    Motion::new(id, motion::pulse(), move |delta| {
        draw().opacity(pulsed(opacity, delta)).into_any_element()
    })
}

#[cfg(any(test, feature = "test-support"))]
impl Layer {
    /// How many moving parts the view under it laid out for it.
    pub fn laid_out(&self) -> usize {
        self.slots.0.borrow().len()
    }

    /// The ids of the moving parts the view under it laid out for it, in the order it laid them out.
    pub fn laid_out_ids(&self) -> Vec<String> {
        self.slots
            .0
            .borrow()
            .iter()
            .map(|slot| slot.motion.id.to_string())
            .collect()
    }

    /// How many of them it drew in its last frame.
    pub fn drew(&self) -> usize {
        self.drew.get()
    }
}

/// The opacity of an element of `opacity` of its own, `delta` of the way through a round of `animate-pulse`: its
/// keyframes set only the middle, at half, and CSS takes their start and end from the element's own opacity.
fn pulsed(opacity: f32, delta: f32) -> f32 {
    let dimmed = 2. * (1. - motion::pulse_opacity(delta));
    opacity + (0.5 - opacity) * dimmed
}

/// How a value moves to where it is set: as a CSS transition, or as framer-motion moves a value it animates. The four of
/// egpui's [`egpui::motion::Timing`], over gasho-web's curves and springs ([`gasho_gpui_primitives::motion`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Timing {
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

impl From<Timing> for egpui::motion::Timing {
    fn from(timing: Timing) -> Self {
        match timing {
            Timing::Css(tween) => Self::Css(tween.into()),
            Timing::Tween(tween) => Self::Tween(tween.into()),
            Timing::Spring(spring) => Self::Spring(spring.into()),
            Timing::DurationSpring(spring) => Self::DurationSpring(spring.into()),
        }
    }
}

// Where a transitioned value is going, and how it gets there, and an element drawn at values that move to where they
// are set ([`TransitionExt::with_transition`]): egpui's.
pub use egpui::motion::{Course, Transitioned};

/// An element with a value that moves to where it is set: drawn first at it, and moving from where it is by `timing`
/// each time it is set elsewhere. egpui's [`egpui::motion::TransitionExt`], given [`Timing`]s.
pub trait TransitionExt: IntoElement + Sized + 'static {
    /// `animator` draws the element at the value, which goes to `to`. `id` keeps where the value is, among the
    /// element's siblings: it does not change with `to`.
    fn with_transition(
        self,
        id: impl Into<ElementId>,
        to: f32,
        timing: impl Into<Timing>,
        animator: impl Fn(Self, f32) -> Self + 'static,
    ) -> Transitioned<Self> {
        let timing: Timing = timing.into();
        let timing = egpui::motion::Timing::from(timing);
        egpui::motion::TransitionExt::with_transition(self, id, to, timing, animator)
    }

    /// As [`Self::with_transition`], for values that each go to their `to` by their `timing`.
    fn with_transitions<const N: usize>(
        self,
        id: impl Into<ElementId>,
        to: [f32; N],
        timing: [Timing; N],
        animator: impl Fn(Self, [f32; N]) -> Self + 'static,
    ) -> Transitioned<Self, N> {
        egpui::motion::TransitionExt::with_transitions(self, id, to, timing.map(Into::into), animator)
    }
}

impl<E: IntoElement + 'static> TransitionExt for E {}

/// How far a chevron turns as what it opens opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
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

    /// The part of a turn made, open: less than 0 the other way round, to point down from the left.
    fn open(self) -> f32 {
        match self {
            Self::Quarter if reading::from_right() => -0.25,
            Self::Quarter => 0.25,
            Self::Half => 0.5,
        }
    }
}

/// Turned by the part `turned` of a turn, which `percentage` takes from 0 to 1 only.
fn turned_by(turned: f32) -> Transformation {
    Transformation::rotate(radians(turned * std::f32::consts::TAU))
}

/// As [`chevron`], lit as the text is while `group`, the line it is on, is hovered: it takes the line's color in
/// gasho-web (`currentColor`).
pub fn chevron_lit(
    id: impl Into<ElementId>,
    turn: Turn,
    open: bool,
    size: f32,
    color: impl Into<Hsla>,
    group: &'static str,
    tween: Tween,
) -> Transitioned<GroupLit<Svg>> {
    icon(turn.icon(), size, color)
        .group_hover_now(group, |icon| icon.text_color(FOREGROUND()))
        .with_transition(id, if open { turn.open() } else { 0. }, tween, |icon, turned| {
            icon.map_element(|icon| icon.with_transformation(turned_by(turned)))
        })
}

/// A chevron that turns as `open` changes (`transition-transform`), over `tween`: [`Tween::TRANSITION`], or
/// `Tween::TRANSITION.lasting(200)` for `duration-200`.
pub fn chevron(
    id: impl Into<ElementId>,
    turn: Turn,
    open: bool,
    size: f32,
    color: impl Into<Hsla>,
    tween: Tween,
) -> Transitioned<Svg> {
    let id = id.into();
    let name = id.clone();
    icon(turn.icon(), size, color).with_transition(
        id,
        if open { turn.open() } else { 0. },
        tween,
        move |icon, turned| {
            icon.debug_selector(|| format!("{name}-turned-{:.0}", turned * 360.))
                .with_transformation(turned_by(turned))
        },
    )
}

/// Lucide's `from` while not `active` and `to` while it is, `size` across, each turning into the other (gasho-web's
/// `MorphingIcon`, `components/ui/morphing-icon.tsx`): egpui's, over [`Tween::MORPHING_ICON`]'s 300ms. Where the OS asks
/// for less motion, they swap at once.
pub fn morphing_icon(
    id: impl Into<ElementId>,
    [from, to]: [&'static str; 2],
    active: bool,
    size: f32,
    color: impl Into<Hsla>,
    cx: &App,
) -> MorphingIcon {
    let color = color.into();
    let icon = |name: &str| Icon::path(icons::path(name)).size(px(size)).color(color);
    MorphingIcon::new(id, icon(from), icon(to))
        .active(active)
        .size(size)
        .duration(if motion_reduced(cx) { 0. } else { 0.3 })
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use gasho_gpui_primitives::motion::ease;
    use gpui::{point, size};

    use super::*;

    const MS: Duration = Duration::from_millis(1);

    #[test]
    fn gasho_web_s_curves_and_springs_move_egpui_s_course_as_they_are_worked_out_here() {
        let start = Instant::now();

        // A CSS transition: Tailwind's curve over 150ms.
        let mut course = Course::at(0.25);
        course.set(0., Tween::TRANSITION, start);
        let halfway = course.value(start + 75 * MS);
        assert!(
            (halfway - 0.25 * (1. - ease::TAILWIND.at(0.5))).abs() < 1e-5,
            "{halfway}"
        );
        assert_eq!(course.value(start + 150 * MS), 0.);

        // A spring by its physics, for as long as framer-motion runs it over the distance.
        let mut glide = Course::at(6.);
        glide.set(44., Spring::GLIDE, start);
        let settle = Spring::GLIDE.settle_time(38.);
        let want = 6. + 38. * Spring::GLIDE.value((settle / 3).as_secs_f32());
        assert!(
            (glide.value(start + settle / 3) - want).abs() < 1e-3,
            "{} for {want}",
            glide.value(start + settle / 3)
        );
        assert!(glide.moving(start + settle - 50 * MS));
        assert_eq!(glide.value(start + settle + 50 * MS), 44.);

        // A spring by its time: it ends then, and goes past where it is set on the way.
        let mut corners = Course::at(20.);
        corners.set(14., DurationSpring::SEND_BUTTON, start);
        let duration = DurationSpring::SEND_BUTTON.duration();
        assert!((1..100).any(|i| corners.value(start + duration * i / 100) < 14.));
        assert_eq!(corners.value(start + duration + MS), 14.);

        // The `Timing` of each of them is the same as set by itself.
        let mut by_timing = Course::at(0.25);
        by_timing.set(0., Timing::Css(Tween::TRANSITION), start);
        assert_eq!(by_timing, {
            let mut by_tween = Course::at(0.25);
            by_tween.set(0., Tween::TRANSITION, start);
            by_tween
        });
    }

    #[test]
    fn a_chevron_turns_a_quarter_or_a_half_of_a_turn_open() {
        assert_eq!((Turn::Quarter.open(), Turn::Half.open()), (0.25, 0.5));
        assert_eq!(
            (Turn::Quarter.icon(), Turn::Half.icon()),
            ("chevron-right", "chevron-down")
        );
        // Pointing left at first, it goes the other way round to point down.
        reading::read_from_right(true);
        assert_eq!((Turn::Quarter.open(), Turn::Half.open()), (-0.25, 0.5));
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
            let animation = part.animation.as_ref().expect("its animation");
            assert!(!animation.oneshot, "{:?}", part.id);
            assert_eq!(animation.duration, Duration::from_secs(secs), "{:?}", part.id);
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
        let shown = slots.shown(view);
        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].motion.id, ElementId::from("laid-out"));
        assert_eq!(
            (shown[0].bounds, shown[0].clip, shown[0].drawn),
            (spot(20.), view, view)
        );

        // A cached view drawn from its last frame lays nothing out again: the layer goes on drawing what it laid out.
        assert_eq!(slots.shown(view).len(), 1);
        slots.clear();
        assert!(
            slots.shown(view).is_empty(),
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
