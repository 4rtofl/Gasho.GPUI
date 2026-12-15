// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! framer-motion's moves of what is laid out: a height moving to the height of what it holds (`height` animated to
//! what it measures, or to `"auto"`), and something moving to where it is laid out anew (`layout`).
//!
//! gpui lays out and draws in the same frame. What is held is laid out at its own height, and its height is read once
//! it is laid out: the height moves to it from the next frame on, as framer-motion's does once it has measured it.

use std::time::Instant;

use gpui::{
    AnyElement, App, Bounds, ContentMask, ElementId, FlexDirection, GlobalElementId, InspectorElementId, LayoutId,
    Overflow, Pixels, Point, Style, Window, div, point, prelude::*, px,
};

use super::{Course, Timing};

/// How the height moves.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Tall {
    /// To the height of what is held, by the timing, each time that changes; at it at once as it is first laid out.
    Fit(Timing),
    /// A part of the height of what is held.
    Part(f32),
}

/// What it holds, clipped to a height that moves.
pub(in crate::ui) struct Height {
    id: ElementId,
    tall: Tall,
    /// Whether, whole, it is as tall as what it holds as it is laid out, and does not clip it.
    free_when_whole: bool,
    child: Option<AnyElement>,
}

/// `child`, as tall as a height that moves to its own by `timing` each time that changes.
pub(in crate::ui) fn fit_height(
    id: impl Into<ElementId>,
    timing: impl Into<Timing>,
    child: impl IntoElement,
) -> Height {
    Height::new(id, Tall::Fit(timing.into()), child)
}

/// `child`, cut to `part` of its height.
pub(in crate::ui) fn part_height(id: impl Into<ElementId>, part: f32, child: impl IntoElement) -> Height {
    Height::new(id, Tall::Part(part), child)
}

/// How tall what a [`Height`] holds was last laid out, and where its height is going.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Measure {
    held: f32,
    height: Course,
}

impl Height {
    fn new(id: impl Into<ElementId>, tall: Tall, child: impl IntoElement) -> Self {
        // A block lays a flex child out at its widest; out of a flex column, what is held keeps its own height.
        let child = div().flex_none().flex().flex_col().child(child).into_any_element();
        Self {
            id: id.into(),
            tall,
            free_when_whole: false,
            child: Some(child),
        }
    }

    /// Whole, as tall as what it holds is laid out in the same frame, and not clipped: framer-motion clips it only
    /// while it moves (`overflow-hidden` set as it moves), so that a focus ring at its edge shows whole.
    pub(in crate::ui) fn free_when_whole(mut self) -> Self {
        self.free_when_whole = true;
        self
    }

    fn free(&self) -> bool {
        self.free_when_whole && matches!(self.tall, Tall::Part(part) if part >= 1.)
    }
}

impl Tall {
    /// The height drawn at `now`: none where what is held is yet to be laid out, and shows whole.
    fn at(self, measure: Option<&Measure>, now: Instant) -> Option<f32> {
        match (self, measure) {
            (Self::Fit(_), Some(measure)) => Some(measure.height.value(now)),
            (Self::Part(part), Some(measure)) => Some(part * measure.held),
            (Self::Part(part), None) if part < 1. => Some(0.),
            _ => None,
        }
    }

    /// What is known once what is held is laid out `held` high at `now`.
    fn measured(self, measure: Option<Measure>, held: f32, now: Instant) -> Measure {
        match (self, measure) {
            (Self::Fit(timing), Some(mut measure)) => {
                measure.height.set(held, timing, now);
                measure.held = held;
                measure
            }
            (_, Some(measure)) => Measure { held, ..measure },
            (_, None) => Measure {
                held,
                height: Course::at(held),
            },
        }
    }
}

impl Element for Height {
    type RequestLayoutState = (AnyElement, LayoutId);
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
    ) -> (LayoutId, (AnyElement, LayoutId)) {
        let now = cx.background_executor().now();
        let id = id.expect("a height that moves has an id");
        let tall = self.tall;
        let height = window.with_element_state(id, |measure: Option<Option<Measure>>, _| {
            let measure = measure.flatten();
            (tall.at(measure.as_ref(), now), measure)
        });
        let mut child = self.child.take().expect("laid out once");
        let held = child.request_layout(window, cx);
        let free = self.free();
        let mut style = Style {
            display: gpui::Display::Flex,
            flex_direction: FlexDirection::Column,
            ..Style::default()
        };
        if !free {
            style.overflow = point(Overflow::Hidden, Overflow::Hidden);
            if let Some(height) = height {
                style.size.height = px(height.max(0.)).into();
            }
        }
        (window.request_layout(style, [held], cx), (child, held))
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (child, held): &mut (AnyElement, LayoutId),
        window: &mut Window,
        cx: &mut App,
    ) {
        let now = cx.background_executor().now();
        let id = id.expect("a height that moves has an id");
        let tall = self.tall;
        let held = f32::from(window.layout_bounds(*held).size.height);
        let moving = window.with_element_state(id, |measure: Option<Option<Measure>>, _| {
            let measure = tall.measured(measure.flatten(), held, now);
            (measure.height.moving(now), Some(measure))
        });
        if moving {
            window.request_animation_frame();
        }
        let mask = (!self.free()).then_some(ContentMask { bounds });
        window.with_content_mask(mask, |window| child.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (child, _): &mut (AnyElement, LayoutId),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let mask = (!self.free()).then_some(ContentMask { bounds });
        window.with_content_mask(mask, |window| child.paint(window, cx));
    }
}

/// Something that moves to where it is laid out anew, from where it was drawn, each time `generation` changes
/// (framer-motion's `layout`, which moves what a render lays out elsewhere, and not what the window's size moves).
pub(in crate::ui) struct Slide {
    id: ElementId,
    generation: u64,
    timing: Timing,
    child: AnyElement,
}

impl Slide {
    pub(in crate::ui) fn new(
        id: impl Into<ElementId>,
        generation: u64,
        timing: impl Into<Timing>,
        child: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            generation,
            timing: timing.into(),
            child: child.into_any_element(),
        }
    }
}

/// Where a [`Slide`] was laid out, and how far from it it is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Offset {
    generation: u64,
    laid_at: Point<Pixels>,
    x: Course,
    y: Course,
}

impl Offset {
    fn at(generation: u64, laid_at: Point<Pixels>) -> Self {
        Self {
            generation,
            laid_at,
            x: Course::at(0.),
            y: Course::at(0.),
        }
    }

    /// Laid out at `laid_at` at `now`: from where it is drawn, it moves there by `timing` where `generation` has
    /// changed.
    fn laid_out(mut self, generation: u64, laid_at: Point<Pixels>, timing: Timing, now: Instant) -> Self {
        if generation != self.generation && laid_at != self.laid_at {
            let drawn = self.laid_at + self.offset(now);
            let from = drawn - laid_at;
            self.x = Course::at(f32::from(from.x));
            self.x.set(0., timing, now);
            self.y = Course::at(f32::from(from.y));
            self.y.set(0., timing, now);
        }
        Self {
            generation,
            laid_at,
            ..self
        }
    }

    fn offset(&self, now: Instant) -> Point<Pixels> {
        point(px(self.x.value(now)), px(self.y.value(now)))
    }

    fn moving(&self, now: Instant) -> bool {
        self.x.moving(now) || self.y.moving(now)
    }
}

impl Element for Slide {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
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
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let now = cx.background_executor().now();
        let id = id.expect("what slides has an id");
        let (generation, timing) = (self.generation, self.timing);
        let (offset, moving) = window.with_element_state(id, |offset: Option<Offset>, _| {
            let offset = match offset {
                Some(offset) => offset.laid_out(generation, bounds.origin, timing, now),
                None => Offset::at(generation, bounds.origin),
            };
            ((offset.offset(now), offset.moving(now)), offset)
        });
        if moving {
            window.request_animation_frame();
        }
        window.with_element_offset(offset, |window| self.child.prepaint(window, cx));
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

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use gasho_gpui::motion::{DurationSpring, Tween, ease};

    use super::*;

    const MS: Duration = Duration::from_millis(1);

    #[test]
    fn a_height_shows_what_it_holds_whole_at_first_and_then_moves_to_its_height() {
        let start = Instant::now();
        let fit = Tall::Fit(DurationSpring::COMPOSER_HEIGHT.into());
        assert_eq!(
            fit.at(None, start),
            None,
            "as tall as what it holds before it is measured"
        );
        let measure = fit.measured(None, 40., start);
        assert_eq!(fit.at(Some(&measure), start), Some(40.));
        assert!(!measure.height.moving(start), "shown at its height at once");

        let measure = fit.measured(Some(measure), 64., start);
        assert_eq!(fit.at(Some(&measure), start), Some(40.));
        let duration = DurationSpring::COMPOSER_HEIGHT.duration();
        let halfway = fit.at(Some(&measure), start + duration / 2).expect("measured");
        let want = 40. + 24. * DurationSpring::COMPOSER_HEIGHT.run().at(0.5);
        assert!((halfway - want).abs() < 1e-3, "{halfway} for {want}");
        assert!(measure.height.moving(start + duration - MS));
        assert_eq!(fit.at(Some(&measure), start + duration), Some(64.));
    }

    #[test]
    fn a_part_of_a_height_is_cut_from_what_it_holds_as_last_measured() {
        let start = Instant::now();
        assert_eq!(Tall::Part(0.).at(None, start), Some(0.));
        assert_eq!(Tall::Part(1.).at(None, start), None, "whole before it is measured");
        let measure = Tall::Part(0.).measured(None, 56., start);
        assert_eq!(Tall::Part(0.25).at(Some(&measure), start), Some(14.));
        assert_eq!(Tall::Part(1.).at(Some(&measure), start), Some(56.));
    }

    /// A window with a height that moves over what is `held` high, in a box as tall as it is.
    struct Holds {
        part: Option<f32>,
        held: f32,
    }

    impl gpui::Render for Holds {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            let held = div().h(px(self.held));
            div()
                .w(px(100.))
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .debug_selector(|| "height".into())
                        .child(match self.part {
                            Some(part) => part_height("part", part, held),
                            None => fit_height("fit", DurationSpring::COMPOSER_HEIGHT, held),
                        }),
                )
        }
    }

    fn drawn_height(cx: &mut gpui::VisualTestContext) -> f32 {
        f32::from(cx.debug_bounds("height").expect("drawn").size.height)
    }

    #[test]
    fn a_window_draws_a_height_cut_from_what_it_holds_and_moving_to_its_height() {
        let mut cx = gpui::TestAppContext::single();
        let (view, cx) = cx.add_window_view(|_, _| Holds {
            part: Some(0.5),
            held: 56.,
        });
        assert_eq!(drawn_height(cx), 0., "none of it before it is measured");
        view.update(cx, |_, cx| cx.notify());
        assert_eq!(drawn_height(cx), 28.);

        let mut cx = gpui::TestAppContext::single();
        let (view, cx) = cx.add_window_view(|_, _| Holds { part: None, held: 40. });
        assert_eq!(drawn_height(cx), 40., "as tall as what it holds at first");
        view.update(cx, |view, cx| {
            view.held = 64.;
            cx.notify();
        });
        assert_eq!(drawn_height(cx), 40., "it moves once it has measured what it holds");
        cx.executor().advance_clock(DurationSpring::COMPOSER_HEIGHT.duration());
        view.update(cx, |_, cx| cx.notify());
        assert_eq!(drawn_height(cx), 64.);
    }

    #[test]
    fn what_slides_moves_from_where_it_was_drawn_only_when_its_generation_changes() {
        let start = Instant::now();
        let timing = Timing::Tween(Tween::new(100, ease::FRAMER_EASE_IN_OUT));
        let offset = Offset::at(0, point(px(200.), px(0.)));
        // Moved by the window's size, it is drawn where it is laid out.
        let offset = offset.laid_out(0, point(px(180.), px(0.)), timing, start);
        assert_eq!(offset.offset(start), point(px(0.), px(0.)));

        let offset = offset.laid_out(1, point(px(100.), px(56.)), timing, start);
        assert_eq!(offset.offset(start), point(px(80.), px(-56.)), "drawn where it was");
        assert!(offset.moving(start + 99 * MS));
        let halfway = offset.offset(start + 50 * MS);
        let left = 1. - ease::FRAMER_EASE_IN_OUT.at(0.5);
        assert!((f32::from(halfway.x) - 80. * left).abs() < 1e-4, "{halfway:?}");
        assert_eq!(offset.offset(start + 100 * MS), point(px(0.), px(0.)));

        // Laid out anew as it moves, it goes on from where it is drawn.
        let offset = Offset::at(0, point(px(200.), px(0.)))
            .laid_out(1, point(px(100.), px(0.)), timing, start)
            .laid_out(2, point(px(0.), px(0.)), timing, start + 50 * MS);
        let drawn = 100. + 100. * left;
        assert!(
            (f32::from(offset.offset(start + 50 * MS).x) - drawn).abs() < 1e-3,
            "{:?}",
            offset.offset(start + 50 * MS)
        );
    }
}
