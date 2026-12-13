//! gasho-web's folds: a section that unfolds under its title (`AccordionSection`, `components/ui/unfold-accordion.tsx`),
//! as the settings' sections do, and a fold of its own (`SmoothAccordionItem`, `components/ui/smooth-accordion.tsx`).
//! Each opens and folds its height and opacity by springGentle, and turns its chevron by springSnappy; where the OS asks
//! for less motion, they do so at once.

use std::cell::Cell;

use gasho_gpui::motion::{Spring, Tween};
use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, FontWeight, Hsla, SharedString, Stateful, Svg, Transformation, Window,
    div, prelude::*, px, radians, rgb,
};

use super::anim::{HoverColorsExt, Hovered, Timing, Transition, TransitionExt, mix_oklab, motion_reduced, part_height};
use super::icons::icon;
use super::theme::{FOREGROUND, MUTED_FG, RADIUS_LG, RADIUS_XL, SURFACE, SURFACE_HOVER, TwText, border};

/// `timing`, or none where the OS asks for less motion (`reduceMotion ? NONE : ...`).
fn or_at_once(timing: impl Into<Timing>, reduced: bool) -> Timing {
    if reduced {
        Timing::Tween(Tween::TRANSITION.lasting(0))
    } else {
        timing.into()
    }
}

/// Lucide's `name`, 16px across, `along` of the way from `text-muted-foreground` to `text-foreground` as the pointer
/// comes over what it is in (`group-hover:text-foreground`), turned `turn` degrees clockwise by springSnappy while
/// `open`.
fn chevron(name: &'static str, turn: f32, open: bool, along: f32, reduced: bool) -> Transition<Svg> {
    let color = mix_oklab(rgb(MUTED_FG).into(), rgb(FOREGROUND).into(), along);
    icon(name, 16., color).with_transition(
        "chevron",
        if open { turn } else { 0. },
        or_at_once(Spring::SNAPPY, reduced),
        move |chevron, degrees| {
            #[cfg(test)]
            tests::TURNED.set(Some((name, degrees)));
            chevron.with_transformation(Transformation::rotate(radians(degrees.to_radians())))
        },
    )
}

/// The title of a section that unfolds, the button that opens and folds it (`AccordionSection`'s): a chevron turned 90°
/// by springSnappy while it is open, and lit as the pointer comes over the button; `glyph` (if any) and the title,
/// `text-sm font-medium`; and the description under them. It reaches 6px beyond where it is laid out on each side
/// (`-m-1.5 p-1.5`), and is given its `on_click`.
pub(super) fn unfold_title(
    id: impl Into<ElementId>,
    open: bool,
    glyph: Option<&'static str>,
    title: SharedString,
    description: SharedString,
    cx: &App,
) -> Hovered<Stateful<Div>> {
    let reduced = motion_reduced(cx);
    div()
        .id(id)
        .flex()
        .items_start()
        .gap_2()
        .m(px(-6.))
        .p(px(6.))
        .rounded(px(RADIUS_LG))
        .cursor_pointer()
        .hover_along(move |button, along| {
            button
                .child(
                    div()
                        .mt(px(2.))
                        .flex_none()
                        .child(chevron("chevron-right", 90., open, along, reduced)),
                )
                .child(
                    div()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .tw_text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .children(glyph.map(|glyph| icon(glyph, 16., rgb(FOREGROUND))))
                                .child(title),
                        )
                        .child(
                            div()
                                .mt(px(2.))
                                .tw_text_xs()
                                .text_color(rgb(MUTED_FG))
                                .child(description),
                        ),
                )
        })
}

/// What a section that unfolds holds (`body`: once it has first opened, as gasho-web keeps it drawn), unfolding as
/// `open` turns true and folding as it turns false: its height and opacity by springGentle, and what it holds coming
/// 4px down into place and in over [`Tween::UNFOLD_CONTENT`], a little quicker than the height. Folded, it is not drawn.
pub(super) fn unfold_body(
    id: impl Into<ElementId>,
    open: bool,
    body: Option<AnyElement>,
    cx: &App,
) -> Transition<Div, 2> {
    let reduced = motion_reduced(cx);
    let body = Cell::new(body);
    let to = if open { 1. } else { 0. };
    div().flex().flex_col().with_transitions(
        id,
        [to, to],
        [
            or_at_once(Spring::GENTLE, reduced),
            or_at_once(Timing::Tween(Tween::UNFOLD_CONTENT), reduced),
        ],
        move |fold, [part, content]| {
            let Some(body) = body.take().filter(|_| open || part > 0.) else {
                return fold;
            };
            let content = div()
                .flex()
                .flex_col()
                .relative()
                .top(px(-4. * (1. - content)))
                .opacity(content)
                .child(body);
            fold.opacity(part)
                .child(part_height("height", part, content).free_when_whole())
        },
    )
}

/// A fold of its own (`SmoothAccordionItem`): `title` on one line, cut with an ellipsis (`text-sm font-medium` unless
/// it sets its own), and a chevron at its right, turned 180° by springSnappy while it is open; `body`, drawn while it is
/// open and while it folds, opens and folds its height and opacity by springGentle. `bare`, it has no frame, to sit in
/// what holds it. `on_toggle` opens and folds it.
pub(super) fn smooth_accordion(
    id: impl Into<ElementId>,
    title: impl IntoElement,
    open: bool,
    bare: bool,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    body: impl IntoElement,
    cx: &App,
) -> Stateful<Div> {
    let reduced = motion_reduced(cx);
    let title = Cell::new(Some(title.into_any_element()));
    // The frame clips what it holds to its rounded corners in gasho-web: a button lit there has them inside the border.
    let inner = RADIUS_XL - 1.;
    let hovered = if bare {
        Hsla::from(rgb(FOREGROUND)).opacity(0.04)
    } else {
        rgb(SURFACE_HOVER).into()
    };
    let button = div()
        .id("button")
        .debug_selector(|| "accordion-button".into())
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .cursor_pointer()
        .map(|button| {
            if bare {
                // `-mx-1.5 w-[calc(100%+0.75rem)]`: stretched across what holds it, 6px past it on each side.
                button.mx(px(-6.)).px(px(6.)).py_1().rounded(px(RADIUS_LG))
            } else {
                button
                    .w_full()
                    .p_4()
                    .rounded_t(px(inner))
                    .when(!open, |b| b.rounded_b(px(inner)))
            }
        })
        .hover_along(move |button, along| {
            let title = title.take().expect("drawn once");
            button
                .bg(mix_oklab(gpui::transparent_black(), hovered, along))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .tw_text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(FOREGROUND))
                        .child(title),
                )
                .child(
                    div()
                        .flex_none()
                        .child(chevron("chevron-down", 180., open, along, reduced)),
                )
        })
        .on_click(on_toggle);
    let body = Cell::new(Some(body.into_any_element()));
    let to = if open { 1. } else { 0. };
    let fold =
        div()
            .flex()
            .flex_col()
            .with_transition("body", to, or_at_once(Spring::GENTLE, reduced), move |fold, part| {
                let Some(body) = body.take().filter(|_| open || part > 0.) else {
                    return fold;
                };
                let content = div()
                    .flex()
                    .flex_col()
                    .pt_1()
                    .when(!bare, |b| b.px_4().pb_4())
                    .tw_text_sm()
                    .leading_relaxed()
                    .text_color(rgb(FOREGROUND))
                    .child(body);
                fold.opacity(part).child(part_height("height", part, content))
            });
    div()
        .id(id)
        .flex()
        .flex_col()
        .when(!bare, |b| {
            b.rounded(px(RADIUS_XL))
                .border_1()
                .border_color(border())
                .bg(rgb(SURFACE))
        })
        .child(button)
        .child(fold)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use gpui::{Bounds, Context, Entity, Modifiers, Pixels, Render, TestAppContext, VisualTestContext, point};

    use super::super::anim::set_motion_reduced;
    use super::*;

    const MS: Duration = Duration::from_millis(1);

    thread_local! {
        /// The chevron drawn last, and how far it was turned.
        pub(super) static TURNED: std::cell::Cell<Option<(&'static str, f32)>> = const { std::cell::Cell::new(None) };
    }

    /// A section 400px wide: its title, and 200px under it once it has opened.
    #[derive(Default)]
    struct Section {
        open: bool,
        drawn: bool,
    }

    impl Render for Section {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let content = div().h(px(200.)).debug_selector(|| "content".into()).into_any_element();
            let title = unfold_title("title", self.open, Some("gauge"), "題".into(), "説明".into(), cx)
                .debug_selector(|| "button".into())
                .on_click(cx.listener(|this, _, _, cx| {
                    this.open = !this.open;
                    this.drawn |= this.open;
                    cx.notify();
                }));
            let body = unfold_body("body", self.open, (self.open || self.drawn).then_some(content), cx);
            div().size_full().p_10().child(
                div()
                    .w(px(400.))
                    .flex()
                    .flex_col()
                    .child(div().flex().flex_col().debug_selector(|| "heading".into()).child(title))
                    .child(div().flex().flex_col().debug_selector(|| "fold".into()).child(body)),
            )
        }
    }

    fn section(app: &mut TestAppContext, reduced: bool) -> (Entity<Section>, &mut VisualTestContext) {
        let (section, cx) = app.add_window_view(|_, _| Section::default());
        cx.update(|_, cx| set_motion_reduced(cx, reduced));
        redraw(&section, cx);
        (section, cx)
    }

    fn redraw(section: &Entity<Section>, cx: &mut VisualTestContext) {
        section.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    fn bounds(cx: &mut VisualTestContext, name: &'static str) -> Option<Bounds<Pixels>> {
        cx.debug_bounds(name)
    }

    fn toggle(section: &Entity<Section>, cx: &mut VisualTestContext) {
        let at = bounds(cx, "button").expect("the title is drawn").center();
        cx.simulate_click(at, Modifiers::none());
        redraw(section, cx);
    }

    // `components/ui/unfold-accordion.tsx`: `-m-1.5 w-[calc(100%+0.75rem)] p-1.5`, a `text-sm` title over a `mt-0.5
    // text-xs` description.
    #[gpui::test]
    fn a_title_reaches_6px_past_its_place_on_each_side_over_a_title_and_a_description(app: &mut TestAppContext) {
        let (_, cx) = section(app, true);
        let heading = bounds(cx, "heading").expect("drawn");
        let button = bounds(cx, "button").expect("drawn");
        assert_eq!(button.origin, heading.origin - point(px(6.), px(6.)));
        assert_eq!(button.size, gpui::size(px(412.), px(50.)));
        assert_eq!(heading.size.height, px(20. + 2. + 16.), "a 20px line, 2px, a 16px line");
    }

    #[gpui::test]
    fn folded_it_holds_nothing_and_where_the_os_asks_for_less_motion_it_opens_and_folds_at_once(
        app: &mut TestAppContext,
    ) {
        let (section, cx) = section(app, true);
        assert_eq!(bounds(cx, "fold").map(|fold| fold.size.height), Some(px(0.)));
        assert_eq!(bounds(cx, "content"), None);
        assert_eq!(TURNED.get(), Some(("chevron-right", 0.)));
        toggle(&section, cx);
        assert_eq!(TURNED.get(), Some(("chevron-right", 90.)), "turned a quarter, open");
        // Measured as it is first laid out, it is as tall as it from the next frame on.
        redraw(&section, cx);
        let (fold, content) = (
            bounds(cx, "fold").expect("drawn"),
            bounds(cx, "content").expect("drawn"),
        );
        assert_eq!((fold.size.height, content.origin), (px(200.), fold.origin));
        toggle(&section, cx);
        assert_eq!(bounds(cx, "fold").map(|fold| fold.size.height), Some(px(0.)));
        assert_eq!(bounds(cx, "content"), None);
        assert_eq!(TURNED.get(), Some(("chevron-right", 0.)));
    }

    // `components/ui/unfold-accordion.tsx`: the body's height and opacity by springGentle (170/26/0.9), the content's
    // y from -4px and opacity over 0.28s by [0.16, 1, 0.3, 1].
    #[gpui::test]
    fn its_height_and_opacity_move_by_spring_gentle_and_its_content_4px_down_over_280ms(app: &mut TestAppContext) {
        let fold = |open, reduced| {
            app.update(|cx| {
                set_motion_reduced(cx, reduced);
                unfold_body("body", open, None, cx)
            })
        };
        let gentle = Spring::GENTLE.set_off(0., 1., 0.);
        let content = |ms: u64| Tween::UNFOLD_CONTENT.ease.at(ms as f32 / 280.);
        for ms in [50, 140, 280] {
            let [part, inner] = fold(true, false).drawn_after([0., 0.], MS * ms as u32);
            assert_eq!(part, gentle.value(ms as f32 / 1000.), "{ms}ms");
            assert_eq!(inner, content(ms), "{ms}ms");
        }
        assert_eq!(
            fold(false, false).drawn_after([1., 1.], MS * 140),
            [Spring::GENTLE.set_off(1., 0., 0.).value(0.14), 1. - content(140),]
        );
        assert_eq!(fold(true, true).drawn_after([0., 0.], Duration::ZERO), [1., 1.]);
    }

    #[gpui::test]
    fn as_it_unfolds_and_folds_what_it_holds_shows_at_the_height_and_place_its_values_have(app: &mut TestAppContext) {
        let (section, cx) = section(app, false);
        toggle(&section, cx);
        cx.executor().advance_clock(MS * 40);
        redraw(&section, cx);
        let (fold, content) = (
            bounds(cx, "fold").expect("drawn"),
            bounds(cx, "content").expect("drawn"),
        );
        let height = f32::from(fold.size.height);
        assert!(0. < height && height < 200., "part of its height: {height}");
        let up = f32::from(content.top() - fold.top());
        assert!((-4. ..0.).contains(&up), "coming down from 4px up: {up}");

        cx.executor()
            .advance_clock(Spring::GENTLE.set_off(0., 1., 0.).duration());
        redraw(&section, cx);
        let (fold, content) = (
            bounds(cx, "fold").expect("drawn"),
            bounds(cx, "content").expect("drawn"),
        );
        assert_eq!((fold.size.height, content.origin), (px(200.), fold.origin));

        toggle(&section, cx);
        cx.executor().advance_clock(MS * 60);
        redraw(&section, cx);
        let height = bounds(cx, "fold").map(|fold| f32::from(fold.size.height));
        assert!(height.is_some_and(|height| 0. < height && height < 200.), "{height:?}");
        assert!(bounds(cx, "content").is_some(), "drawn as it folds");
        cx.executor()
            .advance_clock(Spring::GENTLE.set_off(1., 0., 0.).duration());
        redraw(&section, cx);
        assert_eq!(bounds(cx, "content"), None, "not drawn, folded");
    }

    // `components/ui/unfold-accordion.tsx` and `smooth-accordion.tsx`: springSnappy (380/30/0.5), 90° and 180°.
    #[test]
    fn a_chevron_turns_by_spring_snappy_or_at_once_where_the_os_asks_for_less_motion() {
        let snappy = |to: f32, ms: u32| Spring::SNAPPY.set_off(0., to, 0.).value(ms as f32 / 1000.);
        for (name, turn) in [("chevron-right", 90.), ("chevron-down", 180.)] {
            for ms in [30, 80, 200] {
                assert_eq!(
                    chevron(name, turn, true, 0., false).drawn_after([0.], MS * ms),
                    [snappy(turn, ms)]
                );
            }
            assert_eq!(
                chevron(name, turn, true, 0., true).drawn_after([0.], Duration::ZERO),
                [turn]
            );
            assert_eq!(
                chevron(name, turn, false, 0., true).drawn_after([turn], Duration::ZERO),
                [0.]
            );
        }
    }

    /// A fold of its own, 400px wide, its title a line of 14px.
    struct Smooth {
        open: bool,
        bare: bool,
    }

    impl Render for Smooth {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let fold = smooth_accordion(
                "smooth",
                "書いた文",
                self.open,
                self.bare,
                cx.listener(|this, _, _, cx| {
                    this.open = !this.open;
                    cx.notify();
                }),
                div().h(px(100.)).debug_selector(|| "content".into()),
                cx,
            );
            div().size_full().p_10().child(
                div()
                    .w(px(400.))
                    .flex()
                    .flex_col()
                    .child(fold.debug_selector(|| "item".into())),
            )
        }
    }

    // `components/ui/smooth-accordion.tsx`: framed, `rounded-xl border` with a `p-4` button over `px-4 pt-1 pb-4`;
    // bare, a `py-1` button 6px past its place on each side over `pt-1`.
    #[gpui::test]
    fn a_fold_of_its_own_opens_under_its_title_framed_or_bare(app: &mut TestAppContext) {
        for (bare, closed, open) in [
            (false, 2. + 16. + 20. + 16., 54. + 4. + 100. + 16.),
            (true, 4. + 20. + 4., 28. + 4. + 100.),
        ] {
            let (smooth, cx) = app.add_window_view(|_, _| Smooth { open: false, bare });
            cx.update(|_, cx| set_motion_reduced(cx, true));
            smooth.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
            let item = cx.debug_bounds("item").expect("drawn");
            assert_eq!(item.size, gpui::size(px(400.), px(closed)), "bare: {bare}");
            // Framed, inside its border; bare, 6px past its place on each side.
            let (x, width) = if bare { (-6., 412.) } else { (1., 398.) };
            let button = cx.debug_bounds("accordion-button").expect("drawn");
            assert_eq!(
                (button.origin.x - item.origin.x, button.size.width),
                (px(x), px(width)),
                "bare: {bare}"
            );
            assert_eq!(cx.debug_bounds("content"), None);
            cx.simulate_click(item.center(), Modifiers::none());
            for _ in 0..2 {
                smooth.update(cx, |_, cx| cx.notify());
                cx.run_until_parked();
            }
            let item = cx.debug_bounds("item").expect("drawn");
            assert_eq!(item.size.height, px(open), "bare: {bare}");
            assert_eq!(TURNED.get(), Some(("chevron-down", 180.)), "turned over, open");
            let content = cx.debug_bounds("content").expect("drawn open");
            assert_eq!(
                content.size.width,
                px(if bare { 400. } else { 400. - 2. - 32. }),
                "bare: {bare}"
            );
        }
    }
}
