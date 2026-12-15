// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What comes and goes as framer-motion's `AnimatePresence` lets it: each of its values moves in from where it enters
//! (`initial`) to where it shows (`animate`) as it is shown, and on to where it goes (`exit`) once it no longer is. What
//! goes is drawn from what it last showed until it has gone, as `AnimatePresence` keeps what it last rendered.
//!
//! So what a presence shows is drawn from data, by a function that it runs as it lays itself out, after the view's
//! `render`: the function reaches the view by [`Listeners`] where what it draws handles input.

use std::time::Instant;

use gpui::{
    AnyElement, App, Bounds, Context, Div, ElementId, GlobalElementId, InspectorElementId, LayoutId, Pixels, Point,
    Position, Style, WeakEntity, Window, div, prelude::*,
};

use super::{Course, Timing, layout::Slide};

/// One value of what comes and goes: where it enters from, where it shows and where it goes, and how it moves in and
/// how it moves out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::ui) struct Way {
    pub from: f32,
    pub to: f32,
    pub gone: f32,
    pub enter: Timing,
    pub exit: Timing,
}

/// `Context::listener` for what a presence draws as it lays itself out, after the view's `render`: listeners of the
/// view `V`, through a weak handle to it.
pub(in crate::ui) struct Listeners<V>(WeakEntity<V>);

impl<V> Clone for Listeners<V> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<V: 'static> Listeners<V> {
    pub(in crate::ui) fn of(cx: &Context<V>) -> Self {
        Self(cx.weak_entity())
    }

    pub(in crate::ui) fn listener<E: ?Sized>(
        &self,
        f: impl Fn(&mut V, &E, &mut Window, &mut Context<V>) + 'static,
    ) -> impl Fn(&E, &mut Window, &mut App) + 'static {
        let view = self.0.clone();
        move |event, window, cx| {
            // A view that has gone has nothing to handle.
            view.update(cx, |view, cx| f(view, event, window, cx)).ok();
        }
    }
}

/// What shows of a presence, and where its values are.
struct Present<T, const N: usize> {
    last: T,
    values: [Course; N],
    leaving: bool,
}

impl<T, const N: usize> Present<T, N> {
    fn moving(&self, now: Instant) -> bool {
        self.values.iter().any(|value| value.moving(now))
    }

    fn at(&self, now: Instant) -> [f32; N] {
        self.values.map(|value| value.value(now))
    }
}

/// What shows at `now` of what was shown (`present`), as `shown` shows or no longer does. What is first shown enters
/// from `from` where `enters`, and shows at once where not (framer-motion's `initial={false}`).
fn step<T, const N: usize>(
    present: Option<Present<T, N>>,
    shown: Option<T>,
    ways: &[Way; N],
    enters: bool,
    now: Instant,
) -> Option<Present<T, N>> {
    match (present, shown) {
        (None, None) => None,
        (None, Some(last)) => Some(Present {
            last,
            values: ways.map(|way| {
                if enters {
                    let mut value = Course::at(way.from);
                    value.set(way.to, way.enter, now);
                    value
                } else {
                    Course::at(way.to)
                }
            }),
            leaving: false,
        }),
        (Some(mut present), Some(last)) => {
            if present.leaving {
                for (value, way) in present.values.iter_mut().zip(ways) {
                    value.set(way.to, way.enter, now);
                }
                present.leaving = false;
            }
            present.last = last;
            Some(present)
        }
        (Some(mut present), None) => {
            if !present.leaving {
                for (value, way) in present.values.iter_mut().zip(ways) {
                    value.set(way.gone, way.exit, now);
                }
                present.leaving = true;
            }
            present.moving(now).then_some(present)
        }
    }
}

/// What a presence draws: from what it shows, at where its values are.
type Draw<T, const N: usize> = Box<dyn Fn(&T, [f32; N]) -> AnyElement>;

/// What `draw` draws of what `shown` shows, coming and going by `ways`.
pub(in crate::ui) fn presence<T: 'static, const N: usize>(
    id: impl Into<ElementId>,
    shown: Option<T>,
    ways: [Way; N],
    draw: impl Fn(&T, [f32; N]) -> AnyElement + 'static,
) -> Presence<T, N> {
    Presence {
        id: id.into(),
        shown,
        ways,
        enters: true,
        draw: Box::new(draw),
    }
}

/// Something that comes and goes ([`presence`]).
pub(in crate::ui) struct Presence<T, const N: usize> {
    id: ElementId,
    shown: Option<T>,
    ways: [Way; N],
    enters: bool,
    draw: Draw<T, N>,
}

impl<T, const N: usize> Presence<T, N> {
    /// What shows as it is first drawn shows at once (framer-motion's `initial={false}`): only what is shown later
    /// enters.
    pub(in crate::ui) fn still_at_first(mut self) -> Self {
        self.enters = false;
        self
    }
}

impl<T: 'static, const N: usize> Element for Presence<T, N> {
    type RequestLayoutState = Option<AnyElement>;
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
    ) -> (LayoutId, Option<AnyElement>) {
        let now = cx.background_executor().now();
        let id = id.expect("a presence has an id");
        let shown = self.shown.take();
        let drawn = window.with_element_state(id, |present: Option<Option<Present<T, N>>>, _| {
            let enters = self.enters || present.is_some();
            let present = step(present.flatten(), shown, &self.ways, enters, now);
            let drawn = present
                .as_ref()
                .map(|present| ((self.draw)(&present.last, present.at(now)), present.moving(now)));
            (drawn, present)
        });
        match drawn {
            Some((mut element, moving)) => {
                if moving {
                    window.request_animation_frame();
                }
                (element.request_layout(window, cx), Some(element))
            }
            None => (nothing(window, cx), None),
        }
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        element: &mut Option<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(element) = element {
            element.prepaint(window, cx);
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        element: &mut Option<AnyElement>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(element) = element {
            element.paint(window, cx);
        }
    }
}

/// What shows of what gives way to another ([`swap`]): its key, and how it shows.
struct Swapping<T, const N: usize> {
    key: usize,
    present: Present<T, N>,
}

/// What shows at `now` of what showed (`swapping`), as `shown` is shown under `key`: shown at once at first; under
/// another key, what showed goes, and once it has gone, what is shown comes.
fn step_swap<T, const N: usize>(
    swapping: Option<Swapping<T, N>>,
    key: usize,
    shown: T,
    ways: &[Way; N],
    now: Instant,
) -> Swapping<T, N> {
    let Some(mut swapping) = swapping else {
        return Swapping {
            key,
            present: Present {
                last: shown,
                values: ways.map(|way| Course::at(way.to)),
                leaving: false,
            },
        };
    };
    if swapping.key == key {
        swapping.present = step(Some(swapping.present), Some(shown), ways, true, now).expect("shown");
        return swapping;
    }
    match step(Some(swapping.present), None, ways, true, now) {
        Some(present) => Swapping { present, ..swapping },
        None => Swapping {
            key,
            present: step(None, Some(shown), ways, true, now).expect("shown"),
        },
    }
}

/// What `draw` draws of `shown`, under `key`, giving way to what is shown under another as framer-motion's
/// `AnimatePresence mode="wait"` lets it: what showed goes by `ways`, and only then does the new one come. Shown at once
/// as it is first drawn (`initial={false}`).
pub(in crate::ui) fn swap<T: 'static, const N: usize>(
    id: impl Into<ElementId>,
    key: usize,
    shown: T,
    ways: [Way; N],
    draw: impl Fn(&T, [f32; N]) -> AnyElement + 'static,
) -> Swap<T, N> {
    Swap {
        id: id.into(),
        key,
        shown: Some(shown),
        ways,
        draw: Box::new(draw),
    }
}

/// What gives way to another ([`swap`]).
pub(in crate::ui) struct Swap<T, const N: usize> {
    id: ElementId,
    key: usize,
    shown: Option<T>,
    ways: [Way; N],
    draw: Draw<T, N>,
}

impl<T: 'static, const N: usize> Element for Swap<T, N> {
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
        let id = id.expect("what gives way has an id");
        let (key, shown) = (self.key, self.shown.take().expect("laid out once"));
        let (mut element, moving) = window.with_element_state(id, |swapping: Option<Swapping<T, N>>, _| {
            let swapping = step_swap(swapping, key, shown, &self.ways, now);
            let present = &swapping.present;
            let drawn = ((self.draw)(&present.last, present.at(now)), present.moving(now));
            (drawn, swapping)
        });
        if moving {
            window.request_animation_frame();
        }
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

/// The layout of nothing shown: out of the flow, taking no room.
fn nothing(window: &mut Window, cx: &mut App) -> LayoutId {
    let style = Style {
        position: Position::Absolute,
        ..Style::default()
    };
    window.request_layout(style, [], cx)
}

/// One of a list that comes and goes.
struct Keyed<T, const N: usize> {
    key: usize,
    present: Present<T, N>,
}

/// What shows at `now` of the list that showed (`list`), as it shows `shown` now: what is new enters (where `enters`,
/// or once the list was drawn), what is no longer shown goes where it was among the rest, until it has gone.
fn step_list<T, const N: usize>(
    list: Option<Vec<Keyed<T, N>>>,
    shown: Vec<(usize, T)>,
    ways: &[Way; N],
    enters: bool,
    now: Instant,
) -> Vec<Keyed<T, N>> {
    let enters = enters || list.is_some();
    let mut old: Vec<(usize, Option<Present<T, N>>)> = list
        .unwrap_or_default()
        .into_iter()
        .map(|item| (item.key, Some(item.present)))
        .collect();
    let mut next: Vec<Keyed<T, N>> = shown
        .into_iter()
        .filter_map(|(key, last)| {
            let was = old
                .iter_mut()
                .find(|(was, _)| *was == key)
                .and_then(|(_, present)| present.take());
            let present = step(was, Some(last), ways, enters, now)?;
            Some(Keyed { key, present })
        })
        .collect();
    // What goes stays after what it came after.
    let mut after = None;
    for (key, present) in old {
        if let Some(present) = present.and_then(|present| step(Some(present), None, ways, enters, now)) {
            let at = after.map_or(0, |after| {
                next.iter()
                    .position(|item| item.key == after)
                    .map_or(next.len(), |i| i + 1)
            });
            next.insert(at, Keyed { key, present });
        }
        after = Some(key);
    }
    next
}

/// What `draw` draws of each of `shown` (keyed, in order), in `frame`, each coming and going by `ways`.
pub(in crate::ui) fn presence_list<T: 'static, const N: usize>(
    id: impl Into<ElementId>,
    frame: Div,
    shown: Vec<(usize, T)>,
    ways: [Way; N],
    draw: impl Fn(&T, [f32; N]) -> AnyElement + 'static,
) -> PresenceList<T, N> {
    PresenceList {
        id: id.into(),
        frame: Some(frame),
        shown,
        ways,
        enters: true,
        slide: None,
        pop: None,
        draw: Box::new(draw),
    }
}

/// A list that comes and goes ([`presence_list`]).
pub(in crate::ui) struct PresenceList<T, const N: usize> {
    id: ElementId,
    frame: Option<Div>,
    shown: Vec<(usize, T)>,
    ways: [Way; N],
    enters: bool,
    slide: Option<Timing>,
    pop: Option<Point<Pixels>>,
    draw: Draw<T, N>,
}

impl<T, const N: usize> PresenceList<T, N> {
    /// What shows as the list is first drawn shows at once (framer-motion's `initial={false}`).
    pub(in crate::ui) fn still_at_first(mut self) -> Self {
        self.enters = false;
        self
    }

    /// Each moves to where the list lays it out anew, by `timing`, as what comes or goes moves it (framer-motion's
    /// `layout`).
    pub(in crate::ui) fn sliding(mut self, timing: impl Into<Timing>) -> Self {
        self.slide = Some(timing.into());
        self
    }

    /// What goes is drawn out of the list's layout, at `at` in the frame, so that what comes takes its room at once
    /// (framer-motion's `mode="popLayout"`): for a list that shows one at a time, laid out at `at`.
    pub(in crate::ui) fn popping(mut self, at: Point<Pixels>) -> Self {
        self.pop = Some(at);
        self
    }
}

/// What a list showed, and how many times what it holds has changed.
struct Shown<T, const N: usize> {
    items: Vec<Keyed<T, N>>,
    generation: u64,
}

impl<T: 'static, const N: usize> Element for PresenceList<T, N> {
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
        let id = id.expect("a list that comes and goes has an id");
        let shown = std::mem::take(&mut self.shown);
        let (children, moving) = window.with_element_state(id, |was: Option<Shown<T, N>>, _| {
            let (items, generation) = match was {
                Some(was) => {
                    let keys: Vec<usize> = was.items.iter().map(|item| item.key).collect();
                    let items = step_list(Some(was.items), shown, &self.ways, self.enters, now);
                    let changed = !items.iter().map(|item| item.key).eq(keys);
                    (items, was.generation + u64::from(changed))
                }
                None => (step_list(None, shown, &self.ways, self.enters, now), 0),
            };
            let children: Vec<AnyElement> = items
                .iter()
                .map(|item| {
                    let drawn = (self.draw)(&item.present.last, item.present.at(now));
                    let drawn = match self.pop {
                        Some(at) if item.present.leaving => {
                            div().absolute().left(at.x).top(at.y).child(drawn).into_any_element()
                        }
                        _ => drawn,
                    };
                    match self.slide {
                        Some(timing) => Slide::new(item.key, generation, timing, drawn).into_any_element(),
                        None => drawn,
                    }
                })
                .collect();
            let moving = items.iter().any(|item| item.present.moving(now));
            ((children, moving), Shown { items, generation })
        });
        if moving {
            window.request_animation_frame();
        }
        let frame = self.frame.take().expect("a list is laid out once");
        let mut element = frame.children(children).into_any_element();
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

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use gasho_gpui::motion::{Tween, ease};
    use gpui::px;

    use super::*;

    const MS: Duration = Duration::from_millis(1);

    /// A fade in over 100ms, and out over 50ms, by a framer-motion tween.
    fn fade() -> [Way; 1] {
        [Way {
            from: 0.,
            to: 1.,
            gone: 0.,
            enter: Timing::Tween(Tween::new(100, ease::FRAMER_EASE_OUT)),
            exit: Timing::Tween(Tween::new(50, ease::FRAMER_EASE_OUT)),
        }]
    }

    #[test]
    fn what_is_shown_enters_and_what_is_no_longer_shown_goes_from_what_it_last_showed() {
        let start = Instant::now();
        let shown = step(None, Some("a"), &fade(), true, start);
        let present = shown.expect("shown");
        assert_eq!(present.at(start), [0.]);
        assert!(present.moving(start));
        let present = step(Some(present), Some("b"), &fade(), true, start + 100 * MS).expect("shown");
        assert_eq!((present.last, present.at(start + 100 * MS)), ("b", [1.]));
        assert!(!present.moving(start + 100 * MS));

        let gone_at = start + 200 * MS;
        let present = step(Some(present), None, &fade(), true, gone_at).expect("going");
        assert_eq!(present.last, "b", "drawn from what it last showed");
        let halfway = present.at(gone_at + 25 * MS)[0];
        assert!(
            (halfway - (1. - ease::FRAMER_EASE_OUT.at(0.5))).abs() < 1e-6,
            "{halfway}"
        );
        assert!(present.moving(gone_at + 49 * MS));
        assert!(step(Some(present), None, &fade(), true, gone_at + 50 * MS).is_none());
    }

    #[test]
    fn what_shows_again_as_it_goes_comes_back_from_where_it_is() {
        let start = Instant::now();
        let present = step(None, Some(()), &fade(), false, start).expect("shown");
        assert_eq!(present.at(start), [1.], "shown at once where it does not enter");
        let present = step(Some(present), None, &fade(), false, start).expect("going");
        let back_at = start + 25 * MS;
        let there = present.at(back_at)[0];
        let present = step(Some(present), Some(()), &fade(), false, back_at).expect("shown");
        assert_eq!(present.at(back_at), [there]);
        assert!(present.moving(back_at + 99 * MS), "the whole time of entering");
        assert_eq!(present.at(back_at + 100 * MS), [1.]);
    }

    #[test]
    fn a_value_not_moved_out_goes_on_moving_in() {
        let start = Instant::now();
        let ways = [
            fade()[0],
            Way {
                from: 6.,
                to: 0.,
                gone: 0.,
                enter: Timing::Tween(Tween::new(100, ease::FRAMER_EASE_OUT)),
                exit: Timing::Tween(Tween::new(50, ease::FRAMER_EASE_OUT)),
            },
        ];
        let present = step(None, Some(()), &ways, true, start).expect("shown");
        let present = step(Some(present), None, &ways, true, start + 30 * MS).expect("going");
        let y = present.at(start + 60 * MS)[1];
        assert!((y - 6. * (1. - ease::FRAMER_EASE_OUT.at(0.6))).abs() < 1e-5, "{y}");
    }

    /// A window that shows `shown`, and what the presence drew, in order.
    struct Shows {
        shown: Option<&'static str>,
        drawn: std::rc::Rc<std::cell::RefCell<Vec<&'static str>>>,
    }

    impl gpui::Render for Shows {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let drawn = self.drawn.clone();
            gpui::div()
                .size(gpui::px(100.))
                .child(presence("shown", self.shown, fade(), move |shown, _| {
                    drawn.borrow_mut().push(shown);
                    gpui::div().size(gpui::px(10.)).into_any_element()
                }))
        }
    }

    #[test]
    fn a_window_draws_what_goes_from_what_it_last_showed_until_it_has_gone() {
        let mut cx = gpui::TestAppContext::single();
        let drawn = std::rc::Rc::default();
        let (view, cx) = cx.add_window_view(|_, _| Shows {
            shown: Some("a"),
            drawn: std::rc::Rc::clone(&drawn),
        });
        let set = |cx: &mut gpui::VisualTestContext, shown| {
            view.update(cx, |view, cx| {
                view.shown = shown;
                cx.notify();
            });
        };
        // On its way in, it goes from where it has come to.
        cx.executor().advance_clock(10 * MS);
        set(cx, Some("b"));
        set(cx, None);
        assert_eq!(*drawn.borrow(), ["a", "b", "b"]);
        cx.executor().advance_clock(60 * MS);
        set(cx, None);
        assert_eq!(*drawn.borrow(), ["a", "b", "b"], "gone once it has gone out");
    }

    fn keys<T, const N: usize>(list: &[Keyed<T, N>]) -> Vec<usize> {
        list.iter().map(|item| item.key).collect()
    }

    #[test]
    fn of_a_list_what_goes_stays_where_it_was_until_it_has_gone_and_only_what_is_new_enters() {
        let start = Instant::now();
        let list = step_list(None, vec![(1, 'a'), (2, 'b'), (3, 'c')], &fade(), false, start);
        assert!(
            list.iter().all(|item| item.present.at(start) == [1.]),
            "shown at once at first"
        );

        let later = start + 10 * MS;
        let list = step_list(Some(list), vec![(1, 'a'), (3, 'c'), (4, 'd')], &fade(), false, later);
        assert_eq!(keys(&list), [1, 2, 3, 4]);
        assert_eq!(list[1].present.last, 'b');
        assert!(list[1].present.leaving);
        assert_eq!(list[3].present.at(later), [0.], "what is new enters");

        let list = step_list(Some(list), vec![(3, 'c'), (4, 'd')], &fade(), false, later + 50 * MS);
        assert_eq!(keys(&list), [1, 3, 4], "gone once it has gone out");
        let list = step_list(Some(list), vec![(3, 'c'), (4, 'd')], &fade(), false, later + 100 * MS);
        assert_eq!(keys(&list), [3, 4]);

        // Going before all the rest, it stays first.
        let list = step_list(Some(list), vec![(4, 'd')], &fade(), false, later + 200 * MS);
        assert_eq!(keys(&list), [3, 4]);
    }

    /// One box at a time, as wide as its key, in a frame with a padding of 4 that pops what goes.
    struct Popped(usize);

    impl Render for Popped {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let frame = div().flex().p(px(4.)).debug_selector(|| "frame".into());
            let list = presence_list("boxes", frame, vec![(self.0, self.0)], fade(), |&wide, _| {
                div()
                    .debug_selector(move || format!("box-{wide}"))
                    .w(px(wide as f32))
                    .h(px(10.))
                    .into_any_element()
            });
            div()
                .flex()
                .child(list.still_at_first().popping(gpui::point(px(4.), px(4.))))
        }
    }

    #[test]
    fn a_list_that_pops_draws_what_goes_where_it_was_and_out_of_its_layout() {
        let mut app = gpui::TestAppContext::single();
        let (view, cx) = app.add_window_view(|_, _| Popped(30));
        view.update(cx, |view, cx| {
            view.0 = 50;
            cx.notify();
        });
        cx.run_until_parked();
        let frame = cx.debug_bounds("frame").expect("the frame is drawn");
        let going = cx.debug_bounds("box-30").expect("what goes is drawn as it goes");
        let coming = cx.debug_bounds("box-50").expect("what comes is drawn");
        let at = gpui::point(px(4.), px(4.));
        assert_eq!((going.origin - frame.origin, coming.origin - frame.origin), (at, at));
        assert_eq!(frame.size.width, px(58.), "what goes takes no room");
    }

    // framer-motion's `AnimatePresence mode="wait"`, as semi-gauge.tsx's names give way: 4px up and out, then 4px
    // down and in.
    #[test]
    fn what_gives_way_goes_first_and_only_then_does_what_is_shown_come() {
        let start = Instant::now();
        let at = |ms: u32| start + MS * ms;
        let fade = Timing::Tween(Tween::GAUGE_FADE);
        let ways = [Way {
            from: 4.,
            to: 0.,
            gone: -4.,
            enter: fade,
            exit: fade,
        }];
        let half = Tween::GAUGE_FADE.ease.at(0.5);

        let shown = step_swap(None, 0, "A", &ways, at(0));
        assert_eq!(
            (shown.present.last, shown.present.at(at(0))),
            ("A", [0.]),
            "shown at once at first"
        );
        let shown = step_swap(Some(shown), 0, "A2", &ways, at(0));
        assert_eq!(
            shown.present.last, "A2",
            "under its key, what is shown changes in place"
        );

        let shown = step_swap(Some(shown), 1, "B", &ways, at(0));
        assert_eq!((shown.key, shown.present.last), (0, "A2"), "what showed goes first");
        assert_eq!(shown.present.at(at(80)), [-4. * half]);
        let shown = step_swap(Some(shown), 1, "B", &ways, at(80));
        assert_eq!(shown.present.last, "A2", "until it has gone");

        let shown = step_swap(Some(shown), 1, "B", &ways, at(160));
        assert_eq!((shown.key, shown.present.last), (1, "B"), "then what is shown comes");
        assert_eq!(shown.present.at(at(160)), [4.]);
        assert_eq!(shown.present.at(at(240)), [4. - 4. * half]);

        let shown = step_swap(Some(shown), 2, "C", &ways, at(240));
        let shown = step_swap(Some(shown), 1, "B", &ways, at(260));
        assert_eq!(
            (shown.key, shown.present.last),
            (1, "B"),
            "back under its key as it goes, it stays"
        );
        assert!(shown.present.moving(at(260)), "and comes back");
    }
}
