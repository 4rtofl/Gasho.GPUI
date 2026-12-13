//! gasho-web's tabs (`AnimatedTabs`, `components/ui/animated-tabs.tsx`): a bar of tabs that picks one, with a pill
//! under the one picked that slides to the next one picked by springMorph (framer-motion's `layoutId`). gasho-web sets
//! no `MotionConfig`, so the pill slides where the OS asks for less motion too.
//!
//! Its pill look as tabs that switch a panel (`AnimatedTabList`, `components/ui/animated-tab-list.tsx`) is
//! [`animated_tab_list`]: round tabs with a count beside their names, which ← → Home End move between.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

use gasho_gpui::motion::{Spring, Tween};
use gpui::{
    AnyElement, App, Bounds, Div, Element, ElementId, FocusHandle, FontWeight, GlobalElementId, InspectorElementId,
    KeyDownEvent, LayoutId, Pixels, Position, SharedString, Style, Window, div, fill, prelude::*, px, rgb,
};

use super::anim::{Course, HoverColorsExt, TransitionExt, mix_oklab};
use super::focus_ring::FocusRingExt;
use super::gauge::Pick;
use super::theme::{
    EMERALD_400, FOREGROUND, MUTED_FG, PRIMARY, PRIMARY_FG, RADIUS_LG, RADIUS_XL, SURFACE, SURFACE_RAISED, TwText,
    border,
};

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

/// The pill under the tab picked (`absolute inset-0`), drawn before the tabs, over the bar: `rounded-lg bg-primary`
/// under [`animated_tabs`], `rounded-full bg-surface-raised` under [`animated_tab_list`].
struct Pill {
    id: ElementId,
    spot: Spot,
    color: u32,
    /// Its corners' radius; none for round ends.
    radius: Option<f32>,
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
            let radius = self
                .radius
                .map_or_else(|| bounds.size.width.min(bounds.size.height) / 2., px);
            window.paint_quad(fill(bounds, rgb(self.color)).corner_radii(radius));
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
        color: PRIMARY,
        radius: Some(RADIUS_LG),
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

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "4rtofl/Gasho.GPUI#394 のプラグインのカードの一覧が使う")
)]
/// A tab of [`animated_tab_list`]: its name, and a count beside it, in the accent while it is not 0 where `accent`.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct ListTab {
    pub(super) label: SharedString,
    pub(super) count: Option<usize>,
    pub(super) accent: bool,
}

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "4rtofl/Gasho.GPUI#394 のプラグインのカードの一覧が使う")
)]
/// A bar of round `tabs` that switch a panel, `at` the one picked, `pick` picking another. With `focus`, the tab picked
/// takes it (`tabIndex={on ? 0 : -1}`), and ← → Home End pick the next, the last, the first and the last of them, which
/// takes it then.
pub(super) fn animated_tab_list(
    id: &'static str,
    tabs: Vec<ListTab>,
    at: usize,
    pick: Pick,
    focus: Option<&FocusHandle>,
) -> Div {
    let spot = Spot::default();
    let pill = Pill {
        id: (id, usize::MAX).into(),
        spot: spot.clone(),
        color: SURFACE_RAISED,
        radius: None,
    };
    let count = tabs.len();
    let focus = focus.cloned();
    let tabs = tabs.into_iter().enumerate().map(move |(i, tab)| {
        let active = at == i;
        // `transition-colors`: muted, and the foreground under the pointer or picked.
        let label = move |hovered: f32| {
            let ListTab { label, count, accent } = tab.clone();
            div()
                .debug_selector(move || format!("{id}-{i}-label"))
                .relative()
                .flex()
                .items_center()
                .gap(px(6.))
                .child(label)
                .when_some(count, |label, count| {
                    label.child(
                        div()
                            .debug_selector(move || format!("{id}-{i}-count"))
                            .tw_text_xs()
                            .tabular_nums()
                            .text_color(rgb(count_color(count, accent)))
                            .child(count.to_string()),
                    )
                })
                .with_transition(
                    "color",
                    if active { 1. } else { 0. },
                    Tween::TRANSITION,
                    move |label, picked| {
                        let rest = mix_oklab(rgb(MUTED_FG).into(), rgb(FOREGROUND).into(), hovered);
                        let color = mix_oklab(rest, rgb(FOREGROUND).into(), picked);
                        #[cfg(test)]
                        tests::COLORS.with_borrow_mut(|colors| colors.push((i, color)));
                        label.text_color(color)
                    },
                )
        };
        let pick = pick.clone();
        let by_key = pick.clone();
        // `relative flex h-[30px] items-center rounded-full px-3.5 text-[13px] font-medium whitespace-nowrap`.
        let tab = div()
            .id((id, i))
            .debug_selector(move || format!("{id}-{i}"))
            .relative()
            .flex()
            .flex_none()
            .h(px(30.))
            .items_center()
            .px(px(14.))
            .rounded_full()
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .cursor_pointer()
            .on_click(move |_, window, cx| pick(&i, window, cx))
            .when_some(focus.clone().filter(|_| active), |tab, focus| {
                tab.track_focus(&focus)
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        let Some(next) = next_tab(i, count, event) else {
                            return;
                        };
                        cx.stop_propagation();
                        by_key(&next, window, cx);
                    })
            })
            .hover_along(move |tab, hovered| tab.child(label(hovered)))
            .focus_ring(focus.as_ref().filter(|_| active));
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
    // `flex shrink-0 items-center gap-0.5 self-start rounded-full border border-border bg-surface p-[3px]`.
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(2.))
        .self_start()
        .rounded_full()
        .border_1()
        .border_color(border())
        .bg(rgb(SURFACE))
        .p(px(3.))
        .child(pill)
        .children(tabs)
}

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "4rtofl/Gasho.GPUI#394 のプラグインのカードの一覧が使う")
)]
/// A tab's count's color: the accent while it is not 0 where `accent`, muted otherwise.
fn count_color(count: usize, accent: bool) -> u32 {
    if accent && count > 0 { EMERALD_400 } else { MUTED_FG }
}

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "4rtofl/Gasho.GPUI#394 のプラグインのカードの一覧が使う")
)]
/// The tab a key on the tab `at` of `count` goes to: ← and → the one before and after it, round the ends, Home the
/// first, End the last; none for another key, or one held with a modifier.
fn next_tab(at: usize, count: usize, event: &KeyDownEvent) -> Option<usize> {
    if count == 0 || event.keystroke.modifiers.modified() {
        return None;
    }
    match event.keystroke.key.as_str() {
        "right" => Some((at + 1) % count),
        "left" => Some((at + count - 1) % count),
        "home" => Some(0),
        "end" => Some(count - 1),
        _ => None,
    }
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

    /// Three round tabs that switch a panel, `at` the one picked, holding the focus for the keys.
    struct List {
        at: usize,
        focus: FocusHandle,
    }

    impl Render for List {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let pick = Rc::new(cx.listener(|this, &i: &usize, _, cx| {
                this.at = i;
                cx.notify();
            })) as Pick;
            let tab = |label: &'static str, count: Option<usize>, accent: bool| ListTab {
                label: label.into(),
                count,
                accent,
            };
            let tabs = vec![
                tab("すべて", Some(20), false),
                tab("オン", Some(3), true),
                tab("オフ", None, false),
            ];
            div().size_full().p_10().flex().flex_col().child(
                animated_tab_list("list", tabs, self.at, pick, Some(&self.focus)).debug_selector(|| "list".into()),
            )
        }
    }

    fn list(app: &mut TestAppContext, at: usize) -> (Entity<List>, &mut VisualTestContext) {
        let (list, cx) = app.add_window_view(|_, cx| List {
            at,
            focus: cx.focus_handle(),
        });
        redraw_list(&list, cx);
        (list, cx)
    }

    fn redraw_list(list: &Entity<List>, cx: &mut VisualTestContext) {
        PILL.set(None);
        COLORS.with_borrow_mut(Vec::clear);
        list.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    fn list_tab(cx: &mut VisualTestContext, i: usize) -> Bounds<Pixels> {
        cx.debug_bounds(["list-0", "list-1", "list-2"][i]).expect("drawn")
    }

    // `components/ui/animated-tab-list.tsx`: `rounded-full border p-[3px] gap-0.5` round `h-[30px] px-3.5` tabs, a
    // count `gap-1.5` after a tab's name, the pill `inset-0 rounded-full bg-surface-raised` in the one picked.
    #[gpui::test]
    fn round_tabs_sit_in_a_round_bar_with_their_counts_beside_their_names(app: &mut TestAppContext) {
        let (_, cx) = list(app, 1);
        let (bar, first, second) = (
            cx.debug_bounds("list").expect("drawn"),
            list_tab(cx, 0),
            list_tab(cx, 1),
        );
        assert_eq!(bar.size.height, px(1. + 3. + 30. + 3. + 1.));
        assert_eq!(first.origin, bar.origin + gpui::point(px(4.), px(4.)));
        assert_eq!(second.left() - first.right(), px(2.));
        let label = cx.debug_bounds("list-1-label").expect("drawn");
        assert_eq!(
            (label.left() - second.left(), second.right() - label.right()),
            (px(14.), px(14.))
        );
        let count = cx.debug_bounds("list-1-count").expect("drawn");
        assert_eq!(count.right(), label.right(), "after the name");
        assert!(
            cx.debug_bounds("list-2-count").is_none(),
            "a tab with no count has none"
        );
        assert_eq!(PILL.get(), Some(second), "under the one picked");
        // `text-foreground` picked, `text-muted-foreground` not.
        assert_eq!(
            colors_of(3),
            [MUTED_FG, FOREGROUND, MUTED_FG].map(|color| Hsla::from(rgb(color)))
        );
    }

    // `tab.accent && tab.count > 0 ? "text-emerald-400" : "text-muted-foreground"`.
    #[test]
    fn a_count_is_in_the_accent_only_where_it_is_not_0_and_the_tab_asks_for_it() {
        assert_eq!(count_color(3, true), EMERALD_400);
        assert_eq!(count_color(0, true), MUTED_FG);
        assert_eq!(count_color(3, false), MUTED_FG);
    }

    // `onKeyDown`: ← → round the ends, Home End; the tab picked takes the focus.
    #[gpui::test]
    fn the_keys_pick_the_next_tab_round_the_ends_and_the_focus_goes_with_it(app: &mut TestAppContext) {
        let (list, cx) = list(app, 0);
        let focus = list.read_with(cx, |list, _| list.focus.clone());
        cx.update(|window, cx| focus.focus(window, cx));
        let at = |cx: &mut VisualTestContext| list.read_with(cx, |list, _| list.at);
        for (key, want) in [
            ("right", 1),
            ("right", 2),
            ("right", 0),
            ("left", 2),
            ("home", 0),
            ("end", 2),
        ] {
            cx.simulate_keystrokes(key);
            redraw_list(&list, cx);
            assert_eq!(at(cx), want, "after {key}");
            assert!(
                cx.update(|window, _| focus.is_focused(window)),
                "the tab picked keeps the focus"
            );
        }
        cx.simulate_keystrokes("shift-right");
        redraw_list(&list, cx);
        assert_eq!(at(cx), 2, "not with a modifier");
    }

    #[gpui::test]
    fn a_click_picks_a_round_tab_and_the_pill_slides_to_it(app: &mut TestAppContext) {
        let (list, cx) = list(app, 0);
        let (first, third) = (list_tab(cx, 0), list_tab(cx, 2));
        cx.simulate_click(third.center(), Modifiers::none());
        redraw_list(&list, cx);
        assert_eq!(list.read_with(cx, |list, _| list.at), 2);
        cx.executor().advance_clock(MS * 40);
        redraw_list(&list, cx);
        let sliding = PILL.get().expect("drawn");
        assert!(
            first.left() < sliding.left() && sliding.left() < third.left(),
            "{sliding:?}"
        );
        cx.executor()
            .advance_clock(Spring::MORPH.set_off(0., PROGRESS, 0.).duration());
        redraw_list(&list, cx);
        assert_eq!(PILL.get(), Some(third));
    }

    /// The text colors of the first `count` tabs drawn last.
    fn colors_of(count: usize) -> Vec<Hsla> {
        COLORS.with_borrow(|colors| {
            (0..count)
                .map(|i| colors.iter().rev().find(|(tab, _)| *tab == i).expect("drawn").1)
                .collect()
        })
    }
}
