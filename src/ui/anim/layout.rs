// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! framer-motion's move of what is laid out anew: something moving to where it is laid out (`layout`).

use std::time::Instant;

use gpui::{
    AnyElement, App, Bounds, ElementId, GlobalElementId, InspectorElementId, LayoutId, Pixels, Point, Window, point,
    prelude::*, px,
};

use super::{Course, Timing};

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

    use gasho_gpui::motion::{Tween, ease};

    use super::*;

    const MS: Duration = Duration::from_millis(1);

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
