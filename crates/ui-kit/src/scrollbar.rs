// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! gasho-web's scrollbars (`packages/plugin-sdk/theme.css`, `::-webkit-scrollbar`), which gpui does not draw: a round
//! thumb 6px thick in the color of the borders, lighter under the pointer or while held, on no track. They are laid out
//! and moved as Chromium does them: the content gives up the bar's 6px only while it overflows, or would without, and a
//! press on the track pages toward the pointer and goes on while held, a press with Shift or the middle button brings
//! the thumb's middle under the pointer, and the thumb is dragged.
//!
//! A scroller is a [`Stateful<Div>`] that scrolls on its own ([`ScrollbarsExt::scrollbars`]), or a list that makes only
//! the rows in view ([`gpui::list`]) and knows how tall they all are ([`list_scrollbars`]).

use std::cell::{Cell, RefCell};
#[cfg(any(test, feature = "test-support"))]
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui::{
    AbsoluteLength, Along, AnyElement, App, Axis, Bounds, CursorStyle, Div, Edges, Element, ElementId, EntityId,
    GlobalElementId, Hitbox, HitboxBehavior, Hsla, InspectorElementId, IntoElement, LayoutId, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Overflow, Pixels, Point, ScrollHandle, Size, Stateful,
    StatefulInteractiveElement, StyleRefinement, Styled, Window, fill, point, px, size,
};
use web_time::Instant;

use super::anim::motion_reduced;
use super::theme::{MUTED_FG, border_hover};
use gasho_gpui_primitives::motion::ease;

/// `::-webkit-scrollbar { width: 6px; height: 6px }`: the thumb's thickness, and the room the content gives up for it.
pub const THICKNESS: f32 = 6.;
/// Chromium's shortest thumb, for a `::-webkit-scrollbar-thumb` of no length of its own: 17px on gasho-web, at any
/// length of the bar.
pub const MIN_THUMB: f32 = 17.;
/// A press on the track scrolls by this much of what shows (`kMinFractionToStepWhenPaging`, Chromium's
/// `cc/input/scroll_utils.h`).
const PAGE: f32 = 0.875;
/// Held on the track, it pages again after this (measured on gasho-web)…
const FIRST_REPEAT: Duration = Duration::from_millis(250);
/// …and then this often.
const REPEAT: Duration = Duration::from_millis(50);

/// The room a scroller tracking `handle` gave up to its vertical bar as it was laid out last: the bar's 6px while it
/// overflowed, else none: not the 6px it goes without while it shows no bar ([`gives_up`]). What measures the scroller's
/// width as gasho-web's container queries do takes it off.
pub fn vertical_bar_room(handle: &ScrollHandle) -> f32 {
    if handle.max_offset().y > px(0.) { THICKNESS } else { 0. }
}

/// Scrollbars on a scroller, given as it is made.
pub trait ScrollbarsExt {
    /// Draws the scroller's scrollbars, for the axes it scrolls on (`overflow_y_scroll()` and the like), once it has
    /// all its children. A scroller that tracks a handle of its own (`track_scroll`) gives it to [`Scrollbars::handle`]:
    /// without, the bars scroll it with one of theirs.
    fn scrollbars(self) -> Scrollbars;
}

impl ScrollbarsExt for Stateful<Div> {
    fn scrollbars(self) -> Scrollbars {
        scrollbars(self)
    }
}

fn scrollbars(scroller: Stateful<Div>) -> Scrollbars {
    let id = scroller.id().expect("a scroller has an id");
    Scrollbars {
        id: ElementId::NamedChild(Arc::new(id), "scrollbars".into()),
        scroller: Some(Scroller::Div(scroller)),
        handle: None,
        beside: false,
        row_bars: None,
        moved: None,
        left_out: Default::default(),
        element: None,
        layout: Layout::default(),
    }
}

/// A list of rows made only while in view ([`gpui::list`]), as its bar scrolls it: in px of all its rows, which it
/// knows the heights of without making them.
pub trait ListScroll: 'static {
    /// How tall its rows are together.
    fn height(&self) -> f32;
    /// How far down it is scrolled.
    fn scrolled(&self) -> f32;
    /// Scrolls it `to` px down.
    fn scroll_to(&self, to: f32);
}

/// A bar on the list in `frame`, which fills it and scrolls as `scroll` tells: the frame gives up the bar's 6px on its
/// right while the list overflows. `id` names the bar's state.
pub fn list_scrollbars(id: impl Into<ElementId>, frame: Div, scroll: impl ListScroll) -> Scrollbars {
    Scrollbars {
        id: id.into(),
        scroller: Some(Scroller::List(frame, Rc::new(scroll))),
        handle: None,
        beside: false,
        row_bars: None,
        moved: None,
        left_out: Default::default(),
        element: None,
        layout: Layout::default(),
    }
}

/// What the bars are on.
enum Scroller {
    Div(Stateful<Div>),
    List(Div, Rc<dyn ListScroll>),
}

/// What the bars scroll, and read how far it is scrolled from.
#[derive(Clone)]
enum Source {
    Handle(ScrollHandle),
    List(Rc<dyn ListScroll>),
}

impl Default for Source {
    fn default() -> Self {
        Source::Handle(ScrollHandle::default())
    }
}

impl Source {
    fn scrolled(&self, axis: Axis) -> f32 {
        match self {
            Source::Handle(handle) => -f32::from(handle.offset().along(axis)),
            Source::List(list) => list.scrolled(),
        }
    }

    fn scroll_to(&self, axis: Axis, to: f32) {
        match self {
            Source::Handle(handle) => handle.set_offset(handle.offset().apply_along(axis, |_| px(-to))),
            Source::List(list) => list.scroll_to(to),
        }
    }

    /// How far it scrolls on each axis, showing `shown` of it.
    fn max(&self, shown: Size<Pixels>) -> Point<Pixels> {
        match self {
            Source::Handle(handle) => handle.max_offset(),
            Source::List(list) => point(px(0.), (px(list.height()) - shown.height).max(px(0.))),
        }
    }

    /// How large its content is, also while it fits, where a handle tells no more than its children's bounds.
    fn content(&self) -> Size<Pixels> {
        match self {
            Source::Handle(handle) => {
                (0..handle.children_count())
                    .filter_map(|child| handle.bounds_for_item(child))
                    .reduce(|all, child| all.union(&child))
                    .unwrap_or_default()
                    .size
            }
            Source::List(list) => size(px(0.), px(list.height())),
        }
    }
}

/// The scrollbars of a scroller, laid out as its own element. See [`ScrollbarsExt::scrollbars`].
pub struct Scrollbars {
    id: ElementId,
    scroller: Option<Scroller>,
    handle: Option<ScrollHandle>,
    /// [`Scrollbars::beside_content`].
    beside: bool,
    /// [`Scrollbars::in_row`].
    row_bars: Option<RowBars>,
    /// [`Scrollbars::moved_by`].
    moved: Option<Rc<Cell<f32>>>,
    /// What the track down its right leaves out at its top and at its bottom ([`Scrollbars::inside_corners`]).
    left_out: (Pixels, Pixels),
    element: Option<AnyElement>,
    layout: Layout,
}

impl Scrollbars {
    /// Scrolls with `handle`: the one the scroller tracks.
    pub fn handle(mut self, handle: &ScrollHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }

    /// Lays the bar in the room the content leaves at its side, which is as wide or wider: the content gives up none,
    /// and lies the same with the bar and without (`scrollbar-gutter: stable both-edges`).
    pub fn beside_content(mut self) -> Self {
        self.beside = true;
        self
    }

    /// The scroller is in a row that is left out of the drawing out of view, but while one of its bars is held or on its
    /// way, which `bars` tells of. Drawn again after it was not for a while, its content gives up the bar's room at once
    /// where it overflowed when it was drawn last, as the handle given ([`Scrollbars::handle`]) has it: the scroller is as
    /// high as it was from its first frame on.
    pub fn in_row(mut self, bars: &RowBars) -> Self {
        self.row_bars = Some(bars.clone());
        self
    }

    /// What is in the scroller scrolls it down by `moved`, to leave what is seen where it is as what is over that grows:
    /// a page being glided to is as much further down.
    pub fn moved_by(mut self, moved: &Rc<Cell<f32>>) -> Self {
        self.moved = Some(moved.clone());
        self
    }

    /// Keeps the bar down the scroller's right inside the round corners of the panel whose right it lies along, which
    /// gpui does not clip it to: `top` and `bottom` are the radii of the corners at the bar's ends, outside the panel's
    /// border of `border`, and 0 where an end lies in none. The track ends where the thumb's own round end touches the
    /// corner from inside; what is past it is no part of the track.
    pub fn inside_corners(mut self, top: f32, bottom: f32, border: f32) -> Self {
        let left_out = |radius: f32| px((radius - border - THICKNESS / 2.).max(0.));
        self.left_out = (left_out(top), left_out(bottom));
        self
    }
}

/// The scroller's style.
impl Styled for Scrollbars {
    fn style(&mut self) -> &mut StyleRefinement {
        match self.scroller.as_mut().expect("styled before it is laid out") {
            Scroller::Div(scroller) => scroller.style(),
            Scroller::List(frame, _) => frame.style(),
        }
    }
}

/// What a drawing of the bars reads from the scroller before it is laid out.
#[derive(Default)]
struct Layout {
    state: Rc<RefCell<State>>,
    source: Source,
    /// The axes the scroller scrolls on.
    axes: Point<bool>,
    borders: Edges<AbsoluteLength>,
}

/// What the bars of one scroller keep from one drawing to the next.
#[derive(Default)]
struct State {
    /// The handle the bars scroll with when not given one.
    own: ScrollHandle,
    /// The axes whose room the content gave up as it was laid out, as [`gives_up`] told when it was drawn before.
    gutter: Point<bool>,
    /// What [`gives_up`] goes by on each axis.
    fitted: Point<Vec<Fitted>>,
    /// The thumb under the pointer.
    hovered: Option<Axis>,
    grab: Option<Grab>,
    paging: Option<Paging>,
    glide: Option<Glide>,
    /// [`Scrollbars::moved_by`].
    moved: Option<Rc<Cell<f32>>>,
}

/// The bars drawn in the rows of what leaves out those out of view ([`Scrollbars::in_row`]).
#[derive(Clone, Default)]
pub struct RowBars(Rc<RefCell<Vec<RowBar>>>);

struct RowBar {
    state: Rc<RefCell<State>>,
    /// How far down the window the middle of its scroller is.
    at: Pixels,
}

impl RowBars {
    /// Forgets those drawn: run as the rows are drawn again.
    pub(crate) fn forget_drawn(&self) {
        self.0.borrow_mut().clear();
    }

    /// How far down the window the scrollers are whose thumb or track is held, or that glide where a press sent them: not
    /// drawn for a while, they would be let go of.
    pub(crate) fn held_at(&self) -> Vec<Pixels> {
        let held = |state: &State| state.grab.is_some() || state.paging.is_some() || state.glide.is_some();
        (self.0.borrow().iter())
            .filter(|bar| held(&bar.state.borrow()))
            .map(|bar| bar.at)
            .collect()
    }
}

/// How large a scroller and its content were as the content fitted with a bar's room given up.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Fitted {
    frame: Size<Pixels>,
    content: Size<Pixels>,
}

/// Whether the content gives up a bar's room as it is laid out next: while it `overflows`, and while it fits only
/// because it `gave` the room up, as a picture as wide as the content is lower once that is narrower. Whether it fits
/// without is seen by giving the room back once: `fitted` has the sizes it was given back at since it last did. They may
/// be several of one content, in which another scroller gives up its own room and takes it back.
fn gives_up(overflows: bool, gave: bool, fitted: &mut Vec<Fitted>, now: impl FnOnce() -> Fitted) -> bool {
    if overflows {
        return true;
    }
    if !gave {
        fitted.clear();
        return false;
    }
    let now = now();
    let seen = fitted.contains(&now);
    if !seen {
        fitted.push(now);
    }
    seen
}

/// The thumb, held where it was pressed: that far from its start.
struct Grab {
    axis: Axis,
    at: f32,
}

/// The track, held: it pages toward where it is held, from its start, until the thumb comes under it.
struct Paging {
    /// The bar as drawn last.
    bar: Bar,
    at: f32,
    forward: bool,
    next: Instant,
    /// Not while the pointer is off the track, as in Chromium.
    paused: bool,
}

/// A page's scroll, which Chromium eases in and out.
#[derive(Clone, Copy, Debug)]
struct Glide {
    axis: Axis,
    from: f32,
    to: f32,
    start: Instant,
    lasting: Duration,
    /// Where it was last put, to tell when something else scrolled the scroller, which stops it.
    put: f32,
}

impl Glide {
    /// From `from` to `to` over the time Chromium's eased scrolls take (`EaseInOutSegmentDuration` with
    /// `kInverseDelta`, `cc/animation/scroll_offset_animation_curve.cc`): 200ms up to 120px, 100ms from 480px.
    fn new(axis: Axis, from: f32, to: f32, start: Instant) -> Self {
        let frames = (14. - (to - from).abs() / 60.).clamp(6., 12.);
        Glide {
            axis,
            from,
            to,
            start,
            lasting: Duration::from_secs_f32(frames / 60.),
            put: from,
        }
    }

    fn move_by(&mut self, by: f32) {
        self.from += by;
        self.to += by;
        self.put += by;
    }

    /// Where it is at `now`, and whether it is over.
    fn at(&self, now: Instant) -> (f32, bool) {
        let t = now.saturating_duration_since(self.start).as_secs_f32() / self.lasting.as_secs_f32();
        if t >= 1. {
            return (self.to, true);
        }
        (
            self.from + (self.to - self.from) * ease::FRAMER_EASE_IN_OUT.at(t),
            false,
        )
    }
}

/// Where a thumb lies along its track, from the track's start.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Thumb {
    start: f32,
    length: f32,
}

impl Thumb {
    /// The thumb of a track `track` long, over a scroller showing `visible` of `content`, scrolled `scrolled` of `max`,
    /// as Chromium lays it out (`ScrollUtils::CalculateScrollbarThumbLength`, `ScrollbarTheme::ThumbPosition`): as
    /// much of the track as shows of the content, to the nearest pixel, and no shorter than [`MIN_THUMB`]; at a whole
    /// pixel, but a pixel in as soon as it moves at all.
    fn of(track: f32, visible: f32, content: f32, max: f32, scrolled: f32) -> Option<Thumb> {
        if max <= 0. || track <= 0. || content <= 0. {
            return None;
        }
        let length = (visible / content * track).round().max(MIN_THUMB).min(track);
        let at = scrolled.clamp(0., max) * (track - length) / max;
        let start = if at > 0. && at < 1. { 1. } else { at.trunc() };
        Some(Thumb { start, length })
    }

    fn end(&self) -> f32 {
        self.start + self.length
    }
}

/// The bars as drawn.
pub struct Drawn(Vec<Bar>);

/// One bar as drawn: where its track and thumb are, and how far the scroller scrolls on its axis.
#[derive(Clone)]
struct Bar {
    axis: Axis,
    track: Bounds<Pixels>,
    thumb: Thumb,
    visible: f32,
    content: f32,
    max: f32,
    hitbox: Hitbox,
}

impl Bar {
    fn thumb_bounds(&self) -> Bounds<Pixels> {
        let mut bounds = self.track;
        match self.axis {
            Axis::Vertical => {
                bounds.origin.y += px(self.thumb.start);
                bounds.size.height = px(self.thumb.length);
            }
            Axis::Horizontal => {
                bounds.origin.x += px(self.thumb.start);
                bounds.size.width = px(self.thumb.length);
            }
        }
        bounds
    }

    /// How far along the track `position` is, from its start.
    fn along(&self, position: Point<Pixels>) -> f32 {
        f32::from(position.along(self.axis) - self.track.origin.along(self.axis))
    }

    fn room(&self) -> f32 {
        f32::from(self.track.size.along(self.axis)) - self.thumb.length
    }

    /// How far the scroller is scrolled with the thumb's start `start` along the track.
    fn scrolled_at(&self, start: f32) -> f32 {
        let room = self.room();
        if room <= 0. {
            return 0.;
        }
        start.clamp(0., room) * self.max / room
    }

    /// One page from `from`, toward the end or back.
    fn page(&self, from: f32, forward: bool) -> f32 {
        let step = (self.visible * PAGE).trunc().max(1.);
        (if forward { from + step } else { from - step }).clamp(0., self.max)
    }
}

/// The thumb's color: `--border-hover`, or `--muted-foreground` under the pointer or while held.
fn thumb_color(lit: bool) -> Hsla {
    if lit { MUTED_FG().into() } else { border_hover().into() }
}

impl Element for Scrollbars {
    type RequestLayoutState = ();
    type PrepaintState = Drawn;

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
    ) -> (LayoutId, ()) {
        let (state, first) = window.with_element_state(id.expect("the scroller has an id"), |state, _| {
            let first = state.is_none();
            let state: Rc<RefCell<State>> = state.unwrap_or_default();
            ((state.clone(), first), state)
        });
        state.borrow_mut().moved = self.moved.take();
        let mut gutter = state.borrow().gutter;
        let borders = |style: &StyleRefinement| Edges {
            top: style.border_widths.top.unwrap_or_default(),
            right: style.border_widths.right.unwrap_or_default(),
            bottom: style.border_widths.bottom.unwrap_or_default(),
            left: style.border_widths.left.unwrap_or_default(),
        };
        let (mut element, source, axes, borders) = match self.scroller.take().expect("laid out once") {
            Scroller::Div(mut scroller) => {
                let handle = self.handle.clone().unwrap_or_else(|| state.borrow().own.clone());
                let style = scroller.style();
                let axes = point(
                    style.overflow.x == Some(Overflow::Scroll),
                    style.overflow.y == Some(Overflow::Scroll),
                );
                let borders = borders(style);
                if first && self.row_bars.is_some() {
                    let max = handle.max_offset();
                    gutter = point(axes.x && max.x > px(0.), axes.y && max.y > px(0.));
                    state.borrow_mut().gutter = gutter;
                }
                // Taffy gives up the room on every axis that scrolls, where Chromium does on those that overflow.
                if (gutter.x || gutter.y) && !self.beside {
                    style.scrollbar_width = Some(px(THICKNESS).into());
                }
                let element = scroller.track_scroll(&handle).into_any_element();
                (element, Source::Handle(handle), axes, borders)
            }
            Scroller::List(mut frame, list) => {
                let style = frame.style();
                let borders = borders(style);
                if gutter.y && !self.beside {
                    style.padding.right = Some(px(THICKNESS).into());
                }
                (
                    frame.into_any_element(),
                    Source::List(list),
                    point(false, true),
                    borders,
                )
            }
        };
        let layout_id = element.request_layout(window, cx);
        self.element = Some(element);
        self.layout = Layout {
            state,
            source,
            axes,
            borders,
        };
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Drawn {
        let Layout {
            state,
            source,
            axes,
            borders,
        } = &self.layout;
        let now = cx.background_executor().now();
        {
            let mut state = state.borrow_mut();
            let moved = state.moved.as_ref().map_or(0., |moved| moved.take());
            if let Some(glide) = state.glide.as_mut().filter(|glide| glide.axis == Axis::Vertical) {
                glide.move_by(moved);
            }
            // Before the scroller lays its content out at the offset they put.
            let gliding = glide(&mut state, source, now);
            if paging(&mut state, source, now, cx) || gliding {
                window.request_animation_frame();
            }
        }
        self.element.as_mut().expect("laid out").prepaint(window, cx);
        if let Some(RowBars(drawn)) = &self.row_bars {
            drawn.borrow_mut().push(RowBar {
                state: state.clone(),
                at: bounds.center().y,
            });
        }

        let mut state = state.borrow_mut();
        let max = source.max(bounds.size);
        let overflows = point(axes.x && max.x > px(0.), axes.y && max.y > px(0.));
        let gutter = state.gutter;
        let fitted = || Fitted {
            frame: bounds.size,
            content: source.content(),
        };
        let room = point(
            gives_up(overflows.x, gutter.x, &mut state.fitted.x, fitted),
            gives_up(overflows.y, gutter.y, &mut state.fitted.y, fitted),
        );
        if room != gutter {
            // Laid out again, with the room or without.
            state.gutter = room;
            window.request_animation_frame();
        }
        let borders = borders.to_pixels(window.rem_size());
        let inner = Bounds::from_corners(
            point(bounds.left() + borders.left, bounds.top() + borders.top),
            point(bounds.right() - borders.right, bounds.bottom() - borders.bottom),
        );
        let corner = |other: bool| if other { px(THICKNESS) } else { px(0.) };
        let mut bars = Vec::new();
        for axis in [Axis::Vertical, Axis::Horizontal] {
            let (laid, across) = match axis {
                Axis::Vertical => (gutter.y && overflows.y, gutter.x && overflows.x),
                Axis::Horizontal => (gutter.x && overflows.x, gutter.y && overflows.y),
            };
            if !laid {
                continue;
            }
            let mut track = match axis {
                Axis::Vertical => Bounds::new(
                    point(inner.right() - px(THICKNESS), inner.top()),
                    size(px(THICKNESS), inner.size.height - corner(across)),
                ),
                Axis::Horizontal => Bounds::new(
                    point(inner.left(), inner.bottom() - px(THICKNESS)),
                    size(inner.size.width - corner(across), px(THICKNESS)),
                ),
            };
            let visible = f32::from(track.size.along(axis));
            if axis == Axis::Vertical {
                let (top, bottom) = self.left_out;
                track.origin.y += top;
                track.size.height -= top + bottom;
            }
            let length = f32::from(track.size.along(axis));
            let max = f32::from(max.along(axis));
            let content = max + f32::from(bounds.size.along(axis));
            let Some(thumb) = Thumb::of(length, visible, content, max, source.scrolled(axis)) else {
                continue;
            };
            bars.push(Bar {
                axis,
                track,
                thumb,
                visible,
                content,
                max,
                hitbox: window.insert_hitbox(track, HitboxBehavior::Normal),
            });
        }
        // A hitbox is the frame's own: the pointer is over the track's as drawn now.
        if let Some(paging) = state.paging.as_mut() {
            match bars.iter().find(|bar| bar.axis == paging.bar.axis) {
                Some(bar) => paging.bar = bar.clone(),
                None => state.paging = None,
            }
        }
        Drawn(bars)
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        Drawn(bars): &mut Drawn,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.element.as_mut().expect("laid out").paint(window, cx);
        let state = &self.layout.state;
        {
            let state = state.borrow();
            #[cfg(any(test, feature = "test-support"))]
            {
                PAINTED.with_borrow_mut(Vec::clear);
                let thumbs = bars.iter().map(Bar::thumb_bounds).collect();
                PAINTED_ON.with_borrow_mut(|on| on.insert(self.id.to_string(), thumbs));
            }
            for bar in bars.iter() {
                let held = state.grab.as_ref().is_some_and(|grab| grab.axis == bar.axis);
                let lit = held || state.hovered == Some(bar.axis);
                let radius = px(THICKNESS / 2.);
                window.paint_quad(fill(bar.thumb_bounds(), thumb_color(lit)).corner_radii(radius));
                window.set_cursor_style(CursorStyle::Arrow, &bar.hitbox);
                #[cfg(any(test, feature = "test-support"))]
                PAINTED.with_borrow_mut(|painted| painted.push((bar.thumb_bounds(), thumb_color(lit))));
            }
        }
        let view = window.current_view();
        listen(window, state, &self.layout.source, bars, view);
    }
}

/// Moves the glide on to `now`: whether it goes on.
fn glide(state: &mut State, source: &Source, now: Instant) -> bool {
    let Some(glide) = state.glide.as_mut() else {
        return false;
    };
    if (source.scrolled(glide.axis) - glide.put).abs() > 0.5 {
        state.glide = None;
        return false;
    }
    let (at, over) = glide.at(now);
    glide.put = at;
    source.scroll_to(glide.axis, at);
    if over {
        state.glide = None;
    }
    !over
}

/// Pages again if the track has been held long enough, unless the thumb has come under the pointer (where it will be
/// once it has glided there, as Chromium's `ThumbWillBeUnderMouse`): whether it is still held where it pages.
fn paging(state: &mut State, source: &Source, now: Instant, cx: &App) -> bool {
    let Some(paging) = state.paging.as_ref() else {
        return false;
    };
    if paging.paused {
        return false;
    }
    if now < paging.next {
        return true;
    }
    let (bar, at, forward) = (paging.bar.clone(), paging.at, paging.forward);
    let target = state.glide.map_or_else(|| source.scrolled(bar.axis), |glide| glide.to);
    let track = f32::from(bar.track.size.along(bar.axis));
    let thumb = Thumb::of(track, bar.visible, bar.content, bar.max, target);
    if thumb.is_some_and(|thumb| (thumb.start..thumb.end()).contains(&at)) {
        state.paging = None;
        return false;
    }
    step(state, source, bar.axis, bar.page(target, forward), now, cx);
    if let Some(paging) = state.paging.as_mut() {
        paging.next += REPEAT;
    }
    true
}

/// Scrolls to `to`: gliding there, or at once where the OS asks for less motion.
fn step(state: &mut State, source: &Source, axis: Axis, to: f32, now: Instant, cx: &App) {
    if motion_reduced(cx) {
        state.glide = None;
        source.scroll_to(axis, to);
    } else {
        // It starts from where that has moved it.
        if let Some(moved) = &state.moved {
            moved.set(0.);
        }
        state.glide = Some(Glide::new(axis, source.scrolled(axis), to, now));
    }
}

/// Listens to the pointer on the bars, and while one is held, anywhere in the window.
fn listen(window: &mut Window, state: &Rc<RefCell<State>>, source: &Source, bars: &[Bar], view: EntityId) {
    let bars: Rc<[Bar]> = bars.into();
    window.on_mouse_event({
        let (state, source, bars) = (state.clone(), source.clone(), bars.clone());
        move |event: &MouseDownEvent, phase, window, cx| {
            if !phase.bubble() {
                return;
            }
            let Some(bar) = bars.iter().find(|bar| bar.hitbox.is_hovered(window)) else {
                return;
            };
            let mut state = state.borrow_mut();
            let at = bar.along(event.position);
            let thumb = bar.thumb;
            let on_thumb = (thumb.start..thumb.end()).contains(&at);
            let axis = bar.axis;
            match event.button {
                MouseButton::Left | MouseButton::Middle if on_thumb => {
                    state.glide = None;
                    state.grab = Some(Grab {
                        axis,
                        at: at - thumb.start,
                    });
                }
                // Chromium on Linux (`ScrollbarThemeAura::ShouldCenterOnThumb`): the thumb's middle comes under the
                // pointer, and it is held there.
                MouseButton::Middle | MouseButton::Left
                    if event.button == MouseButton::Middle || event.modifiers.shift =>
                {
                    state.glide = None;
                    source.scroll_to(axis, bar.scrolled_at(at - thumb.length / 2.));
                    state.grab = Some(Grab {
                        axis,
                        at: thumb.length / 2.,
                    });
                }
                MouseButton::Left => {
                    let forward = at >= thumb.end();
                    let from = state.glide.map_or_else(|| source.scrolled(axis), |glide| glide.to);
                    let now = cx.background_executor().now();
                    step(&mut state, &source, axis, bar.page(from, forward), now, cx);
                    state.paging = Some(Paging {
                        bar: bar.clone(),
                        at,
                        forward,
                        next: now + FIRST_REPEAT,
                        paused: false,
                    });
                }
                _ => return,
            }
            cx.stop_propagation();
            cx.notify(view);
        }
    });
    window.on_mouse_event({
        let (state, source, bars) = (state.clone(), source.clone(), bars.clone());
        move |event: &MouseMoveEvent, phase, window, cx| {
            if !phase.bubble() {
                return;
            }
            let mut state = state.borrow_mut();
            if let Some(grab) = state.grab.as_ref() {
                if let Some(bar) = bars.iter().find(|bar| bar.axis == grab.axis) {
                    source.scroll_to(bar.axis, bar.scrolled_at(bar.along(event.position) - grab.at));
                    cx.notify(view);
                }
                return;
            }
            if let Some(paging) = state.paging.as_mut() {
                paging.at = paging.bar.along(event.position);
                let off = !paging.bar.hitbox.is_hovered(window);
                if off != paging.paused {
                    paging.paused = off;
                    paging.next = cx.background_executor().now() + REPEAT;
                    cx.notify(view);
                }
            }
            let hovered = bars
                .iter()
                .find(|bar| bar.hitbox.is_hovered(window) && bar.thumb_bounds().contains(&event.position))
                .map(|bar| bar.axis);
            if hovered != state.hovered {
                state.hovered = hovered;
                cx.notify(view);
            }
        }
    });
    window.on_mouse_event({
        let state = state.clone();
        move |_: &MouseUpEvent, phase, _, cx| {
            if !phase.bubble() {
                return;
            }
            let mut state = state.borrow_mut();
            let grabbed = state.grab.take().is_some();
            if state.paging.take().is_some() || grabbed {
                cx.notify(view);
            }
        }
    });
}

#[cfg(any(test, feature = "test-support"))]
thread_local! {
    /// The thumbs painted last, with their colors.
    static PAINTED: RefCell<Vec<(Bounds<Pixels>, Hsla)>> = RefCell::default();
}

#[cfg(any(test, feature = "test-support"))]
thread_local! {
    /// The thumbs each scroller painted last, by the id of its bars.
    static PAINTED_ON: RefCell<HashMap<String, Vec<Bounds<Pixels>>>> = RefCell::default();
}

/// Where the thumbs of the scroller `id` are, as it was painted last: the one down its right first. `None` where it has
/// no bars, or was not painted.
#[cfg(any(test, feature = "test-support"))]
pub fn thumbs_on(id: &str) -> Option<Vec<Bounds<Pixels>>> {
    PAINTED_ON.with_borrow(|on| on.get(&format!("{id}-scrollbars")).cloned())
}

/// The ids of the bars of the scrollers painted.
#[cfg(any(test, feature = "test-support"))]
pub fn painted_ids() -> Vec<String> {
    PAINTED_ON.with_borrow(|on| on.keys().cloned().collect())
}

/// Where the thumbs of the scroller painted last are.
#[cfg(any(test, feature = "test-support"))]
pub fn painted_thumbs() -> Vec<Bounds<Pixels>> {
    PAINTED.with_borrow(|painted| painted.iter().map(|(bounds, _)| *bounds).collect())
}

/// How far out of `panel`, round by `radius` with a border of 1px, the thumb `thumb` is drawn, whose ends are round: 0
/// where it touches the border from inside, and less further in.
#[cfg(any(test, feature = "test-support"))]
pub fn out_of_panel(thumb: Bounds<Pixels>, panel: Bounds<Pixels>, radius: f32) -> f32 {
    let (inner, radius, end) = (panel.inset(px(1.)), radius - 1., THICKNESS / 2.);
    let out = |y: Pixels| {
        // How far past the middles of the corners the middle of the thumb's end is, on each axis.
        let from = point(thumb.center().x, y) - inner.center();
        let past = |from: Pixels, size: Pixels| f32::from(from).abs() - f32::from(size) / 2. + radius;
        let (x, y) = (past(from.x, inner.size.width), past(from.y, inner.size.height));
        x.max(0.).hypot(y.max(0.)) + x.max(y).min(0.) - radius + end
    };
    out(thumb.top() + px(end)).max(out(thumb.bottom() - px(end)))
}

/// How far out of `panel` the one thumb of the scroller `id` is drawn ([`out_of_panel`]), at its head and dragged to its
/// foot, which the scroller is then scrolled to.
#[cfg(any(test, feature = "test-support"))]
#[track_caller]
pub fn out_at_ends(cx: &mut gpui::VisualTestContext, id: &str, panel: Bounds<Pixels>, radius: f32) -> [f32; 2] {
    let thumb = |cx: &mut gpui::VisualTestContext| {
        for _ in 0..2 {
            cx.update(|window, _| window.refresh());
            cx.run_until_parked();
        }
        let thumbs = thumbs_on(id).unwrap_or_else(|| panic!("{id} has no scrollbar"));
        let [thumb] = thumbs[..] else {
            panic!("{id} has one thumb, not {thumbs:?}")
        };
        thumb
    };
    let head = thumb(cx);
    let to = point(head.center().x, panel.bottom() + px(1000.));
    cx.simulate_mouse_down(head.center(), MouseButton::Left, gpui::Modifiers::none());
    cx.simulate_mouse_move(to, Some(MouseButton::Left), gpui::Modifiers::none());
    cx.simulate_mouse_up(to, MouseButton::Left, gpui::Modifiers::none());
    let foot = thumb(cx);
    assert!(foot.top() > head.top(), "{id} is dragged down");
    [head, foot].map(|thumb| out_of_panel(thumb, panel, radius))
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use gpui::{
        Context, Entity, ListAlignment, ListOffset, ListState, Modifiers, Render, TestAppContext, VisualTestContext,
        div, prelude::*, rgba,
    };

    use super::super::anim::set_motion_reduced;
    use super::*;
    use crate::theme::rgb;

    /// A list's row, in [`Probe`].
    const ROW: f32 = 20.;

    /// A scroller with bars, 300px wide and `height` high, of `content` px of content: a div scrolled with `handle`, or a
    /// list of rows [`ROW`] tall.
    struct Probe {
        height: f32,
        content: f32,
        /// The content is 4px lower once it is 6px narrower, as a picture of 3:2 as wide as it is.
        narrows: bool,
        handle: ScrollHandle,
        list: Option<ListState>,
    }

    /// The probe's list, by its rows.
    struct Rows {
        list: ListState,
        content: f32,
        narrows: bool,
    }

    impl ListScroll for Rows {
        fn height(&self) -> f32 {
            if !self.narrows {
                return self.content;
            }
            let narrower = 300. - f32::from(self.list.viewport_bounds().size.width);
            self.content - narrower / 1.5
        }

        fn scrolled(&self) -> f32 {
            let top = self.list.logical_scroll_top();
            top.item_ix as f32 * ROW + f32::from(top.offset_in_item)
        }

        fn scroll_to(&self, to: f32) {
            let row = (to / ROW).floor();
            self.list.scroll_to(ListOffset {
                item_ix: row as usize,
                offset_in_item: px(to - row * ROW),
            });
        }
    }

    impl Probe {
        fn rows(&self) -> Option<Rows> {
            Some(Rows {
                list: self.list.clone()?,
                content: self.content,
                narrows: self.narrows,
            })
        }
    }

    impl Render for Probe {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let probe = div().size_full();
            let Some(scroll) = self.rows() else {
                // 200px high in the 300.
                let picture = self.narrows.then(|| div().w_full().aspect_ratio(1.5));
                let rest = self.content - if self.narrows { 200. } else { 0. };
                let scroller = div()
                    .id("probe")
                    .w(px(300.))
                    .h(px(self.height))
                    .overflow_y_scroll()
                    .children(picture)
                    .child(div().debug_selector(|| "content".into()).w_full().h(px(rest)));
                return probe.child(scroller.track_scroll(&self.handle).scrollbars().handle(&self.handle));
            };
            let list = scroll.list.clone();
            let rows = (self.content / ROW) as usize;
            if list.item_count() != rows {
                list.reset(rows);
            }
            let list_element = gpui::list(list, |row, _, _| {
                div()
                    .h(px(ROW))
                    .when(row == 0, |b| b.debug_selector(|| "content".into()))
                    .into_any_element()
            })
            .flex_1();
            let frame = div()
                .w(px(300.))
                .h(px(self.height))
                .flex()
                .flex_col()
                .child(list_element);
            probe.child(list_scrollbars("probe", frame, scroll))
        }
    }

    /// The probe drawn as it settles: once more after it finds whether it overflows. A list's with `list`.
    fn probe(app: &mut TestAppContext, content: f32, list: bool) -> (Entity<Probe>, &mut VisualTestContext) {
        let (probe, cx) = app.add_window_view(|_, _| Probe {
            height: 400.,
            content,
            narrows: false,
            handle: ScrollHandle::new(),
            list: list.then(|| ListState::new(0, ListAlignment::Top, px(0.))),
        });
        cx.update(|_, cx| set_motion_reduced(cx, true));
        redraw(&probe, cx);
        (probe, cx)
    }

    fn redraw(probe: &Entity<Probe>, cx: &mut VisualTestContext) {
        probe.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    /// Draws the probe as `change` leaves it.
    fn change(probe: &Entity<Probe>, cx: &mut VisualTestContext, change: impl FnOnce(&mut Probe)) {
        probe.update(cx, |probe, cx| {
            change(probe);
            cx.notify()
        });
        cx.run_until_parked();
    }

    /// Draws the frames the probe asks for, until it asks for none: how many.
    #[track_caller]
    fn frames(cx: &mut VisualTestContext) -> usize {
        for frames in 0..20 {
            if cx.update(|window, cx| window.simulate_next_frame(cx)) == 0 {
                return frames;
            }
            cx.run_until_parked();
        }
        panic!("it goes on asking for frames")
    }

    /// How wide the content is drawn: 300px, or 294 with the bar's room given up.
    fn content_width(cx: &mut VisualTestContext) -> f32 {
        f32::from(cx.debug_bounds("content").expect("the content is drawn").size.width)
    }

    fn no_thumb() -> bool {
        PAINTED.with_borrow(Vec::is_empty)
    }

    fn scrolled(probe: &Entity<Probe>, cx: &mut VisualTestContext) -> f32 {
        probe.read_with(cx, |probe, _| match probe.rows() {
            Some(rows) => rows.scrolled(),
            None => -f32::from(probe.handle.offset().y),
        })
    }

    /// The thumb painted last: its top, its length, and whether it is lit.
    fn painted() -> (f32, f32, bool) {
        let painted = PAINTED.with_borrow(|painted| painted.clone());
        let [(bounds, color)] = painted[..] else {
            panic!("one thumb is painted, not {}", painted.len());
        };
        assert_eq!(
            (bounds.left(), bounds.size.width),
            (px(294.), px(6.)),
            "at the scroller's right"
        );
        // gasho-web's `--muted-foreground` and `--border-hover`.
        let lit = color == Hsla::from(rgb(0xa1a1a1));
        assert!(lit || color == Hsla::from(rgba(0xffffff38)), "{color:?}");
        (f32::from(bounds.top()), f32::from(bounds.size.height), lit)
    }

    fn at(y: f32) -> Point<Pixels> {
        point(px(297.), px(y))
    }

    // Measured on gasho-web: a 400px track over 1000px, 5000px, 100000px and 410px of content.
    #[test]
    fn a_thumb_is_as_long_and_lies_where_chromium_lays_it() {
        let thumb = |content: f32, scrolled: f32| Thumb::of(400., 400., content, content - 400., scrolled);
        assert_eq!(
            thumb(1000., 0.),
            Some(Thumb {
                start: 0.,
                length: 160.
            })
        );
        assert_eq!(
            thumb(1000., 300.),
            Some(Thumb {
                start: 120.,
                length: 160.
            })
        );
        assert_eq!(
            thumb(1000., 600.),
            Some(Thumb {
                start: 240.,
                length: 160.
            })
        );
        assert_eq!(
            thumb(5000., 2300.),
            Some(Thumb {
                start: 184.,
                length: 32.
            })
        );
        assert_eq!(thumb(100_000., 0.), Some(Thumb { start: 0., length: 17. }));
        assert_eq!(
            thumb(410., 0.),
            Some(Thumb {
                start: 0.,
                length: 390.
            })
        );
        // A pixel in as soon as it moves.
        assert_eq!(thumb(100_000., 10.).map(|thumb| thumb.start), Some(1.));
        // With the other bar, the track is 6px shorter, as what shows.
        assert_eq!(
            Thumb::of(394., 394., 1000., 606., 0.).map(|thumb| thumb.length),
            Some(155.)
        );
        assert_eq!(thumb(400., 0.), None);
    }

    // `kInverseDelta`'s times on Chromium's ease-in-out, half way at half time.
    #[test]
    fn a_page_glides_over_100_to_200ms_the_further_the_faster() {
        let start = Instant::now();
        let lasting = |to: f32| Glide::new(Axis::Vertical, 0., to, start).lasting.as_millis();
        assert_eq!([lasting(87.), lasting(350.), lasting(700.)], [200, 136, 100]);
        let glide = Glide::new(Axis::Vertical, 0., 700., start);
        assert_eq!(glide.at(start + Duration::from_millis(50)), (350., false));
        assert_eq!(glide.at(start + Duration::from_millis(100)), (700., true));
    }

    #[test]
    fn a_page_s_glide_goes_on_from_where_what_is_shown_moved_it() {
        let start = Instant::now();
        let source = Source::Handle(ScrollHandle::new());
        source.scroll_to(Axis::Vertical, 1000.);
        let mut state = State {
            glide: Some(Glide::new(Axis::Vertical, 1000., 300., start)),
            ..State::default()
        };
        assert!(glide(&mut state, &source, start + Duration::from_millis(50)));
        assert_eq!(source.scrolled(Axis::Vertical), 650.);
        source.scroll_to(Axis::Vertical, 656.);
        state.glide.as_mut().expect("it goes on").move_by(6.);
        assert!(!glide(&mut state, &source, start + Duration::from_millis(100)));
        assert_eq!(source.scrolled(Axis::Vertical), 306.);
    }

    #[test]
    fn the_content_gives_up_the_bar_s_6px_only_while_it_overflows() {
        // The bar on a div, and on a list.
        for list in [false, true] {
            let mut app = TestAppContext::single();
            let (probe, cx) = probe(&mut app, 1000., list);
            assert_eq!(cx.debug_bounds("content").unwrap().size.width, px(294.));
            assert_eq!(painted(), (0., 160., false));

            probe.update(cx, |probe, cx| {
                probe.content = 300.;
                cx.notify()
            });
            cx.run_until_parked();
            redraw(&probe, cx);
            assert_eq!(cx.debug_bounds("content").unwrap().size.width, px(300.));
            assert!(PAINTED.with_borrow(Vec::is_empty), "no thumb");
        }
    }

    // It overflows by 2px, and 6px narrower it fits by 2.
    #[test]
    fn content_that_fits_only_with_the_bar_s_room_given_up_comes_to_rest_without_a_thumb() {
        // The bar on a div, and on a list.
        for list in [false, true] {
            let mut app = TestAppContext::single();
            let (probe, cx) = probe(&mut app, 300., list);
            change(&probe, cx, |probe| {
                probe.content = 402.;
                probe.narrows = true;
            });
            frames(cx);
            assert_eq!(content_width(cx), 294., "the room stays given up");
            assert!(no_thumb());
            // Drawn again for something else, it stays so.
            redraw(&probe, cx);
            assert_eq!((content_width(cx), frames(cx)), (294., 0));
        }
    }

    #[test]
    fn the_room_kept_is_given_back_once_the_scroller_is_taller_or_the_content_shorter() {
        // The bar on a div, and on a list.
        for list in [false, true] {
            let mut app = TestAppContext::single();
            let (probe, cx) = probe(&mut app, 300., list);
            change(&probe, cx, |probe| {
                probe.content = 402.;
                probe.narrows = true;
            });
            frames(cx);
            change(&probe, cx, |probe| probe.height = 500.);
            frames(cx);
            assert_eq!(content_width(cx), 300., "in a taller scroller");

            change(&probe, cx, |probe| probe.height = 400.);
            frames(cx);
            assert_eq!(content_width(cx), 294.);
            change(&probe, cx, |probe| probe.content = 380.);
            frames(cx);
            assert_eq!(content_width(cx), 300., "with shorter content");
            assert!(no_thumb());
        }
    }

    #[test]
    fn content_as_high_at_any_width_gives_up_the_room_and_takes_it_back_a_frame_after() {
        // The bar on a div, and on a list.
        for list in [false, true] {
            let mut app = TestAppContext::single();
            let (probe, cx) = probe(&mut app, 300., list);
            change(&probe, cx, |probe| probe.content = 402.);
            assert_eq!((content_width(cx), frames(cx)), (300., 1));
            assert_eq!((content_width(cx), painted()), (294., (0., 398., false)));

            change(&probe, cx, |probe| probe.content = 398.);
            assert_eq!((content_width(cx), frames(cx)), (294., 1));
            assert_eq!(content_width(cx), 300.);
            assert!(no_thumb());

            // Too high for one drawing only, as an image over the window is before its stage is measured again.
            change(&probe, cx, |probe| probe.content = 402.);
            change(&probe, cx, |probe| probe.content = 398.);
            frames(cx);
            assert_eq!(content_width(cx), 300.);
        }
    }

    #[test]
    fn a_thumb_is_lit_under_the_pointer_and_while_held_and_dragged_along() {
        // The bar on a div, and on a list.
        for list in [false, true] {
            let mut app = TestAppContext::single();
            let (probe, cx) = probe(&mut app, 1000., list);
            cx.simulate_mouse_move(at(80.), None, Modifiers::none());
            assert_eq!(painted(), (0., 160., true));
            cx.simulate_mouse_move(at(300.), None, Modifiers::none());
            assert_eq!(painted(), (0., 160., false), "not over the track");

            cx.simulate_mouse_down(at(80.), MouseButton::Left, Modifiers::none());
            cx.simulate_mouse_move(point(px(100.), px(140.)), Some(MouseButton::Left), Modifiers::none());
            assert_eq!(scrolled(&probe, cx), 150., "60px of the 240 it moves in, of 600");
            assert_eq!(painted(), (60., 160., true), "held, off the bar");
            cx.simulate_mouse_move(at(900.), Some(MouseButton::Left), Modifiers::none());
            assert_eq!(scrolled(&probe, cx), 600.);
            cx.simulate_mouse_up(at(900.), MouseButton::Left, Modifiers::none());
            assert_eq!(painted(), (240., 160., false));
        }
    }

    #[test]
    fn a_press_on_the_track_pages_toward_it_and_with_shift_or_the_middle_button_brings_the_thumb_under_it() {
        // The bar on a div, and on a list.
        for list in [false, true] {
            let mut app = TestAppContext::single();
            let (probe, cx) = probe(&mut app, 3000., list);
            cx.simulate_click(at(380.), Modifiers::none());
            assert_eq!(scrolled(&probe, cx), 350., "0.875 of the 400 that shows");
            cx.simulate_click(at(380.), Modifiers::none());
            assert_eq!(scrolled(&probe, cx), 700.);
            cx.simulate_click(at(10.), Modifiers::none());
            assert_eq!(scrolled(&probe, cx), 350.);

            // The thumb is 53px long, in 347px, at a whole pixel.
            cx.simulate_click(at(300.), Modifiers::shift());
            assert_eq!(painted().0, (300_f32 - 26.5).trunc());
            cx.simulate_mouse_down(at(30.), MouseButton::Middle, Modifiers::none());
            assert_eq!(painted().0, 3.);
            cx.simulate_mouse_move(at(130.), Some(MouseButton::Middle), Modifiers::none());
            assert_eq!(painted(), (103., 53., true), "and held there");
            cx.simulate_mouse_up(at(130.), MouseButton::Middle, Modifiers::none());
        }
    }

    #[test]
    fn a_held_track_pages_again_after_250ms_until_the_thumb_comes_under_the_pointer() {
        // The bar on a div, and on a list.
        for list in [false, true] {
            let mut app = TestAppContext::single();
            let (probe, cx) = probe(&mut app, 3000., list);
            // The thumb, 53px long, comes under 130 at 700: from 93 to 146.
            cx.simulate_mouse_down(at(130.), MouseButton::Left, Modifiers::none());
            redraw(&probe, cx);
            assert_eq!(scrolled(&probe, cx), 350.);
            cx.simulate_mouse_move(at(131.), Some(MouseButton::Left), Modifiers::none());
            cx.executor().advance_clock(Duration::from_millis(260));
            redraw(&probe, cx);
            assert_eq!(scrolled(&probe, cx), 700.);
            cx.executor().advance_clock(Duration::from_millis(60));
            redraw(&probe, cx);
            assert_eq!(scrolled(&probe, cx), 700., "it stops with the thumb under the pointer");
            cx.simulate_mouse_up(at(130.), MouseButton::Left, Modifiers::none());
        }
    }
}
