// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! framer-motion's `layoutId` on a mark under the one picked of several parts, as a tab's pill (`AnimatedTabs`) or the
//! lit row of a list (`beta-columns.tsx`): there at once at first, and each time the one picked is laid out elsewhere in
//! their parent, sliding there from where it is drawn, by a spring set off from rest over framer-motion's progress of
//! 0 to 1000. Where the parent moves as a whole (scrolled), the mark moves with it.
//!
//! ```ignore
//! let mark = Mark::default();
//! div().relative().child(mark.drawn("pill", PRIMARY, Some(RADIUS_LG), Spring::MORPH)).child(mark.under(picked))
//! ```

use crate::ui::theme::rgb;
use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

use gasho_gpui::motion::Spring;
use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels,
    Position, Style, Window, fill, point, px, size,
};

use super::anim::Course;

/// How far a layout animation's progress runs: framer-motion moves what is laid out anew from 0 to 1000
/// (`animateSingleValue(0, 1000)`, projection `create-projection-node.mjs`), which sets when its spring comes to rest.
pub(super) const PROGRESS: f32 = 1000.;

/// A mark under the one picked of the parts of a parent: [`Self::drawn`] draws it, first in the parent, and
/// [`Self::under`] holds the part picked, which tells it where it is laid out this frame.
#[derive(Clone, Default)]
pub(super) struct Mark(Rc<Cell<Option<LayoutId>>>);

impl Mark {
    /// The part the mark lies under, as it is laid out.
    pub(super) fn under(&self, part: impl IntoElement) -> AnyElement {
        Marked {
            spot: self.clone(),
            child: part.into_any_element(),
        }
        .into_any_element()
    }

    /// The mark, `color` with corners of `radius` (round ends with none), sliding by `spring`; none drawn while no
    /// part is under it.
    pub(super) fn drawn(
        &self,
        id: impl Into<ElementId>,
        color: gpui::Rgba,
        radius: Option<f32>,
        spring: Spring,
    ) -> AnyElement {
        Pill {
            id: id.into(),
            spot: self.clone(),
            color,
            radius,
            spring,
        }
        .into_any_element()
    }
}

/// The part picked, which tells the mark where it is laid out.
struct Marked {
    spot: Mark,
    child: AnyElement,
}

impl Element for Marked {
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
        let id = self.child.request_layout(window, cx);
        self.spot.0.set(Some(id));
        (id, ())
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
        self.child.paint(window, cx);
    }
}

/// The mark (`absolute inset-0` in the part picked), drawn over the whole parent (`absolute inset-0`), before the
/// parts, at where the part picked is in it.
struct Pill {
    id: ElementId,
    spot: Mark,
    color: gpui::Rgba,
    /// Its corners' radius; none for round ends.
    radius: Option<f32>,
    spring: Spring,
}

/// Where the mark is going, in its parent: from where it was drawn to where the part picked is laid out.
#[derive(Clone, Copy)]
struct Slide {
    from: Bounds<Pixels>,
    to: Bounds<Pixels>,
    progress: Course,
}

impl Slide {
    fn at(&self, now: Instant) -> Bounds<Pixels> {
        let along = self.progress.value(now) / PROGRESS;
        let mix = |from: Pixels, to: Pixels| from + (to - from) * along;
        Bounds {
            origin: point(
                mix(self.from.origin.x, self.to.origin.x),
                mix(self.from.origin.y, self.to.origin.y),
            ),
            size: size(
                mix(self.from.size.width, self.to.size.width),
                mix(self.from.size.height, self.to.size.height),
            ),
        }
    }
}

/// Where the mark is drawn at `now`, as the part picked is laid out at `to`: there at once at first, and sliding there
/// from where it is drawn by `spring`, set off from rest, each time it is laid out elsewhere.
fn slide(slide: Option<Slide>, to: Bounds<Pixels>, spring: Spring, now: Instant) -> Slide {
    match slide {
        Some(slide) if slide.to == to => slide,
        Some(slide) => {
            let mut progress = Course::at(0.);
            progress.set(PROGRESS, spring, now);
            Slide {
                from: slide.at(now),
                to,
                progress,
            }
        }
        None => Slide {
            from: to,
            to,
            progress: Course::at(PROGRESS),
        },
    }
}

impl Element for Pill {
    type RequestLayoutState = ();
    type PrepaintState = Option<Bounds<Pixels>>;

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
        let mut style = Style {
            position: Position::Absolute,
            ..Style::default()
        };
        style.inset.top = px(0.).into();
        style.inset.right = px(0.).into();
        style.inset.bottom = px(0.).into();
        style.inset.left = px(0.).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        parent: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Bounds<Pixels>> {
        let now = cx.background_executor().now();
        let id = id.expect("a mark has an id");
        // In the parent: its moving as a whole moves no part in it.
        let to = self.spot.0.get().map(|part| {
            let part = window.layout_bounds(part);
            Bounds::new(part.origin - parent.origin, part.size)
        });
        let spring = self.spring;
        let (drawn, moving) = window.with_element_state(id, |was: Option<Option<Slide>>, _| {
            let now_slide = to.map(|to| slide(was.flatten(), to, spring, now));
            let drawn = now_slide.map(|slide| (slide.at(now), slide.progress.moving(now)));
            (drawn.unzip(), now_slide)
        });
        if moving == Some(true) {
            window.request_animation_frame();
        }
        drawn.map(|drawn| Bounds::new(parent.origin + drawn.origin, drawn.size))
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        drawn: &mut Option<Bounds<Pixels>>,
        window: &mut Window,
        _: &mut App,
    ) {
        if let Some(bounds) = *drawn {
            #[cfg(test)]
            {
                tests::MARK.set(Some(bounds));
                tests::COLOR.set(Some(self.color));
            }
            let radius = self
                .radius
                .map_or_else(|| bounds.size.width.min(bounds.size.height) / 2., px);
            window.paint_quad(fill(bounds, rgb(self.color)).corner_radii(radius));
        }
    }
}

#[cfg(test)]
pub(super) mod tests {
    use std::time::Duration;

    use gpui::{Context, Entity, Render, ScrollHandle, TestAppContext, VisualTestContext, div, prelude::*};

    use super::*;

    thread_local! {
        /// The mark painted last.
        pub(in crate::ui) static MARK: Cell<Option<Bounds<Pixels>>> = const { Cell::new(None) };
        /// Its color.
        pub(in crate::ui) static COLOR: Cell<Option<gpui::Rgba>> = const { Cell::new(None) };
    }

    const MS: Duration = Duration::from_millis(1);

    // framer-motion's `layoutId`, by `motionTransitions.springMorph` (220/32/1) from rest over its 0 to 1000.
    #[test]
    fn the_mark_slides_from_where_it_is_drawn_by_its_spring_set_off_from_rest() {
        let start = Instant::now();
        let at = |x: f32, width: f32| Bounds::new(point(px(x), px(5.)), size(px(width), px(32.)));
        let first = slide(None, at(5., 60.), Spring::MORPH, start);
        assert_eq!(first.at(start), at(5., 60.), "there at once at first");
        let next = slide(Some(first), at(69., 50.), Spring::MORPH, start);
        let morph = Spring::MORPH.set_off(0., PROGRESS, 0.);
        for ms in [0, 60, 200] {
            let along = morph.value(ms as f32 / 1000.) / PROGRESS;
            let drawn = next.at(start + MS * ms);
            assert!(
                (f32::from(drawn.left()) - (5. + 64. * along)).abs() < 1e-3,
                "{ms}ms: {drawn:?}"
            );
            assert!(
                (f32::from(drawn.size.width) - (60. - 10. * along)).abs() < 1e-3,
                "{ms}ms: {drawn:?}"
            );
        }
        // Laid out elsewhere again as it slides, it sets off from where it is drawn, from rest.
        let then = start + MS * 60;
        let again = slide(Some(next), at(123., 70.), Spring::MORPH, then);
        assert_eq!(again.at(then), next.at(then));
        let slid = again.progress.value(then + MS * 60);
        assert!((slid - morph.value(0.06)).abs() < 1e-2, "{slid}");
        assert_eq!(PROGRESS, 1000., "framer-motion's `animateSingleValue(0, 1000)`");
    }

    /// Rows 30 high in a list that scrolls, the mark under `at`.
    struct List {
        at: usize,
        scroll: ScrollHandle,
    }

    impl Render for List {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let mark = Mark::default();
            div().size_full().child(
                div()
                    .id("scroller")
                    .h(px(100.))
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .child(
                        div()
                            .relative()
                            .flex()
                            .flex_col()
                            .child(mark.drawn("mark", rgb(0x2f6fde), Some(8.), Spring::SMOOTH))
                            .children((0..10).map(|i| {
                                let row = div().debug_selector(move || format!("row-{i}")).h(px(30.));
                                if i == self.at {
                                    mark.under(row)
                                } else {
                                    row.into_any_element()
                                }
                            })),
                    ),
            )
        }
    }

    fn list(app: &mut TestAppContext) -> (Entity<List>, &mut VisualTestContext) {
        let (list, cx) = app.add_window_view(|_, _| List {
            at: 1,
            scroll: ScrollHandle::new(),
        });
        redraw(&list, cx);
        (list, cx)
    }

    fn redraw(list: &Entity<List>, cx: &mut VisualTestContext) {
        MARK.set(None);
        list.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    fn row(cx: &mut VisualTestContext, i: usize) -> Bounds<Pixels> {
        cx.debug_bounds(format!("row-{i}").leak()).expect("drawn")
    }

    #[gpui::test]
    fn scrolled_the_mark_stays_under_its_part_at_once(app: &mut TestAppContext) {
        let (list, cx) = list(app);
        assert_eq!(MARK.get(), Some(row(cx, 1)));
        list.read_with(cx, |list, _| list.scroll.set_offset(point(px(0.), px(-45.))));
        redraw(&list, cx);
        assert_eq!(row(cx, 1).top(), px(30. - 45.), "scrolled");
        assert_eq!(MARK.get(), Some(row(cx, 1)), "no slide");
    }

    #[gpui::test]
    fn picked_elsewhere_it_slides_there_by_its_spring(app: &mut TestAppContext) {
        let (list, cx) = list(app);
        let from = row(cx, 1);
        list.update(cx, |list, _| list.at = 3);
        redraw(&list, cx);
        cx.executor().advance_clock(MS * 50);
        redraw(&list, cx);
        let along = Spring::SMOOTH.set_off(0., PROGRESS, 0.).value(0.05) / PROGRESS;
        let drawn = MARK.get().expect("drawn");
        assert!(
            (f32::from(drawn.top() - from.top()) - 60. * along).abs() < 0.05,
            "{drawn:?}, {along}"
        );
        cx.executor()
            .advance_clock(Spring::SMOOTH.set_off(0., PROGRESS, 0.).duration());
        redraw(&list, cx);
        assert_eq!(MARK.get(), Some(row(cx, 3)));
    }
}
