//! gasho-web's tabs (`AnimatedTabs`, `components/ui/animated-tabs.tsx`): a bar of tabs that picks one, with a pill
//! under the one picked that slides to the next one picked by springMorph (framer-motion's `layoutId`). gasho-web sets
//! no `MotionConfig`, so the pill slides where the OS asks for less motion too.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

use gasho_gpui::motion::{Spring, Tween};
use gpui::{
    AnyElement, App, Bounds, Div, Element, ElementId, FontWeight, GlobalElementId, InspectorElementId, LayoutId,
    Pixels, Position, SharedString, Style, Window, div, fill, prelude::*, px, rgb,
};

use super::anim::{Course, HoverColorsExt, TransitionExt, mix_oklab};
use super::gauge::Pick;
use super::theme::{FOREGROUND, MUTED_FG, PRIMARY, PRIMARY_FG, RADIUS_LG, RADIUS_XL, SURFACE, TwText, border};

/// How far a layout animation's progress runs: framer-motion moves what is laid out anew from 0 to 1000
/// (`animateSingleValue(0, 1000)`, projection `create-projection-node.mjs`), which sets when its spring comes to rest.
const PROGRESS: f32 = 1000.;

/// Where the tab picked is laid out this frame, for the pill to go to.
type Spot = Rc<Cell<Option<LayoutId>>>;

/// The tab picked, which tells the pill where it is laid out.
struct Marked {
    spot: Spot,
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
        self.spot.set(Some(id));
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

/// The pill under the tab picked (`absolute inset-0 rounded-lg bg-primary`), drawn before the tabs, over the bar.
struct Pill {
    id: ElementId,
    spot: Spot,
}

/// Where the pill is going: from where it was drawn to where the tab picked is laid out.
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
            origin: gpui::point(
                mix(self.from.origin.x, self.to.origin.x),
                mix(self.from.origin.y, self.to.origin.y),
            ),
            size: gpui::size(
                mix(self.from.size.width, self.to.size.width),
                mix(self.from.size.height, self.to.size.height),
            ),
        }
    }
}

/// Where the pill is drawn at `now`, as the tab picked is laid out at `to`: there at once at first, and sliding there
/// from where it is drawn by springMorph, set off from rest, each time it is laid out elsewhere.
fn slide(slide: Option<Slide>, to: Bounds<Pixels>, now: Instant) -> Slide {
    match slide {
        Some(slide) if slide.to == to => slide,
        Some(slide) => {
            let mut progress = Course::at(0.);
            progress.set(PROGRESS, Spring::MORPH, now);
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
        let style = Style {
            position: Position::Absolute,
            ..Style::default()
        };
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Bounds<Pixels>> {
        let now = cx.background_executor().now();
        let id = id.expect("a pill has an id");
        // None picked, there is no pill, and the next one picked has it at once.
        let to = self.spot.get().map(|tab| window.layout_bounds(tab));
        let (drawn, moving) = window.with_element_state(id, |was: Option<Option<Slide>>, _| {
            let now_slide = to.map(|to| slide(was.flatten(), to, now));
            let drawn = now_slide.map(|slide| (slide.at(now), slide.progress.moving(now)));
            (drawn.unzip(), now_slide)
        });
        if moving == Some(true) {
            window.request_animation_frame();
        }
        drawn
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
            tests::PILL.set(Some(bounds));
            window.paint_quad(fill(bounds, rgb(PRIMARY)).corner_radii(px(RADIUS_LG)));
        }
    }
}

/// A bar of `tabs`, `at` the one picked (none of them where none is), `pick` picking another (none while it cannot be
/// changed).
pub(super) fn animated_tabs(id: &'static str, tabs: Vec<SharedString>, at: Option<usize>, pick: Option<Pick>) -> Div {
    let spot = Spot::default();
    let pill = Pill {
        id: (id, usize::MAX).into(),
        spot: spot.clone(),
    };
    let tabs = tabs.into_iter().enumerate().map(move |(i, label)| {
        let active = at == Some(i);
        // `transition-colors`: muted, the foreground under the pointer, and the primary's foreground picked.
        let label = move |hovered: f32| {
            div()
                .debug_selector(move || format!("{id}-{i}-label"))
                .child(label.clone())
                .with_transition(
                    "color",
                    if active { 1. } else { 0. },
                    Tween::TRANSITION,
                    move |label, picked| {
                        let rest = mix_oklab(rgb(MUTED_FG).into(), rgb(FOREGROUND).into(), hovered);
                        let color = mix_oklab(rest, rgb(PRIMARY_FG).into(), picked);
                        #[cfg(test)]
                        tests::COLORS.with_borrow_mut(|colors| colors.push((i, color)));
                        label.text_color(color)
                    },
                )
        };
        let tab = div()
            .id((id, i))
            .debug_selector(move || format!("{id}-{i}"))
            .relative()
            .flex()
            .h_8()
            .items_center()
            .px(px(14.))
            .rounded(px(RADIUS_LG))
            .tw_text_sm()
            .font_weight(FontWeight::MEDIUM)
            .cursor_pointer()
            .when_some(pick.clone().filter(|_| !active), |tab, pick| {
                tab.on_click(move |_, window, cx| pick(&i, window, cx))
            })
            .hover_along(move |tab, hovered| tab.child(label(hovered)));
        if active {
            Marked {
                spot: spot.clone(),
                child: tab.into_any_element(),
            }
            .into_any_element()
        } else {
            tab.into_any_element()
        }
    });
    div()
        .flex()
        .max_w_full()
        .flex_wrap()
        .items_center()
        .gap_1()
        .self_start()
        .rounded(px(RADIUS_XL))
        .border_1()
        .border_color(border())
        .bg(rgb(SURFACE))
        .p_1()
        .child(pill)
        .children(tabs)
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::time::Duration;

    use gpui::{Context, Entity, Hsla, Modifiers, Render, TestAppContext, VisualTestContext};

    use super::*;

    thread_local! {
        /// The pill painted last.
        pub(super) static PILL: Cell<Option<Bounds<Pixels>>> = const { Cell::new(None) };
        /// Each tab's text color as drawn, in order.
        pub(super) static COLORS: RefCell<Vec<(usize, Hsla)>> = const { RefCell::new(Vec::new()) };
    }

    const MS: Duration = Duration::from_millis(1);

    /// Three tabs, `at` the one picked.
    struct Bar {
        at: Option<usize>,
    }

    impl Render for Bar {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let pick = Rc::new(cx.listener(|this, &i: &usize, _, cx| {
                this.at = Some(i);
                cx.notify();
            })) as Pick;
            let tabs = ["既定", "Low", "Medium"].map(SharedString::from).to_vec();
            div()
                .size_full()
                .p_10()
                .flex()
                .flex_col()
                .child(animated_tabs("tabs", tabs, self.at, Some(pick)).debug_selector(|| "bar".into()))
        }
    }

    fn bar(app: &mut TestAppContext, at: Option<usize>) -> (Entity<Bar>, &mut VisualTestContext) {
        let (bar, cx) = app.add_window_view(|_, _| Bar { at });
        redraw(&bar, cx);
        (bar, cx)
    }

    fn redraw(bar: &Entity<Bar>, cx: &mut VisualTestContext) {
        PILL.set(None);
        COLORS.with_borrow_mut(Vec::clear);
        bar.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    fn tab(cx: &mut VisualTestContext, i: usize) -> Bounds<Pixels> {
        cx.debug_bounds(["tabs-0", "tabs-1", "tabs-2"][i]).expect("drawn")
    }

    /// Each tab's text color drawn last.
    fn colors() -> Vec<Hsla> {
        COLORS.with_borrow(|colors| {
            (0..3)
                .map(|i| colors.iter().rev().find(|(tab, _)| *tab == i).expect("drawn").1)
                .collect()
        })
    }

    // `components/ui/animated-tabs.tsx`: `rounded-xl border p-1 gap-1` round `h-8 px-3.5 text-sm` tabs, the pill
    // `inset-0` in the one picked.
    #[gpui::test]
    fn tabs_sit_in_a_bar_and_the_pill_lies_under_the_one_picked(app: &mut TestAppContext) {
        let (_, cx) = bar(app, Some(1));
        let (bar, first, second) = (cx.debug_bounds("bar").expect("drawn"), tab(cx, 0), tab(cx, 1));
        assert_eq!(bar.size.height, px(1. + 4. + 32. + 4. + 1.));
        assert_eq!(first.origin, bar.origin + gpui::point(px(5.), px(5.)));
        assert_eq!(second.left() - first.right(), px(4.));
        let label = cx.debug_bounds("tabs-1-label").expect("drawn");
        assert_eq!(
            (label.left() - second.left(), second.right() - label.right()),
            (px(14.), px(14.))
        );
        assert_eq!(PILL.get(), Some(second), "under the one picked");
        assert_eq!(
            colors(),
            [MUTED_FG, PRIMARY_FG, MUTED_FG].map(|color| Hsla::from(rgb(color)))
        );
    }

    #[gpui::test]
    fn with_none_picked_there_is_no_pill_and_the_first_one_picked_has_it_at_once(app: &mut TestAppContext) {
        let (bar, cx) = bar(app, None);
        assert_eq!(PILL.get(), None);
        bar.update(cx, |bar, _| bar.at = Some(2));
        redraw(&bar, cx);
        assert_eq!(PILL.get(), Some(tab(cx, 2)));
    }

    // framer-motion's `layoutId`, by `motionTransitions.springMorph` (220/32/1) from rest over its 0 to 1000.
    #[test]
    fn the_pill_slides_from_where_it_is_drawn_by_spring_morph_set_off_from_rest() {
        let start = Instant::now();
        let at = |x: f32, width: f32| Bounds::new(gpui::point(px(x), px(5.)), gpui::size(px(width), px(32.)));
        let first = slide(None, at(5., 60.), start);
        assert_eq!(first.at(start), at(5., 60.), "there at once at first");
        let next = slide(Some(first), at(69., 50.), start);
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
        let again = slide(Some(next), at(123., 70.), then);
        assert_eq!(again.at(then), next.at(then));
        assert_eq!(again.progress.value(then + MS * 60), morph.value(0.06));
        assert_eq!(PROGRESS, 1000., "framer-motion's `animateSingleValue(0, 1000)`");
    }

    #[gpui::test]
    fn a_click_on_a_tab_picks_it_and_the_pill_slides_to_it(app: &mut TestAppContext) {
        let (bar, cx) = bar(app, Some(0));
        let (first, third) = (tab(cx, 0), tab(cx, 2));
        cx.simulate_click(third.center(), Modifiers::none());
        redraw(&bar, cx);
        assert_eq!(bar.read_with(cx, |bar, _| bar.at), Some(2));
        cx.executor().advance_clock(MS * 40);
        redraw(&bar, cx);
        let sliding = PILL.get().expect("drawn");
        assert!(
            first.left() < sliding.left() && sliding.left() < third.left(),
            "{sliding:?}"
        );
        cx.executor()
            .advance_clock(Spring::MORPH.set_off(0., PROGRESS, 0.).duration());
        redraw(&bar, cx);
        assert_eq!(PILL.get(), Some(third));
        assert_eq!(
            colors(),
            [MUTED_FG, MUTED_FG, PRIMARY_FG].map(|color| Hsla::from(rgb(color)))
        );
    }

    // `hover:text-foreground` on a tab not picked, over `transition-colors`.
    #[gpui::test]
    fn a_tab_not_picked_lights_under_the_pointer(app: &mut TestAppContext) {
        let (bar, cx) = bar(app, Some(0));
        for i in [1, 0] {
            let over = tab(cx, i).center();
            cx.simulate_mouse_move(over, None, Modifiers::none());
            redraw(&bar, cx);
            cx.executor().advance_clock(Tween::TRANSITION.duration);
            redraw(&bar, cx);
            let want = if i == 0 { PRIMARY_FG } else { FOREGROUND };
            assert_eq!(colors()[i], Hsla::from(rgb(want)), "tab {i}");
        }
    }
}
