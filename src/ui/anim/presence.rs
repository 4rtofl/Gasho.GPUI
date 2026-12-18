// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What gives way to another as framer-motion's `AnimatePresence` lets it: each of its values moves in from where it
//! enters (`initial`) to where it shows (`animate`) as it is shown, and on to where it goes (`exit`) once it no longer
//! is. What goes is drawn from what it last showed until it has gone, as `AnimatePresence` keeps what it last rendered.
//!
//! So what it shows is drawn from data, by a function that it runs as it lays itself out, after the view's `render`:
//! the function reaches the view by [`Listeners`] where what it draws handles input.

use std::time::Instant;

use gpui::{
    AnyElement, App, Bounds, Context, ElementId, GlobalElementId, InspectorElementId, LayoutId, Pixels, WeakEntity,
    Window, prelude::*,
};

use super::{Course, Timing};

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

    /// The weak handle to the view, for what takes more than an event (the row of a list a click was on).
    pub(in crate::ui) fn weak(&self) -> WeakEntity<V> {
        self.0.clone()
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

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use gasho_gpui::motion::{Tween, ease};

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
