// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! gasho-web's fold of its own (`SmoothAccordionItem`, `components/ui/smooth-accordion.tsx`): it opens and folds its
//! height and opacity by springGentle, and turns its chevron by springSnappy; where the OS asks for less motion, it does
//! so at once.

use std::cell::Cell;

use gasho_gpui::motion::{Spring, Tween};
use gpui::{
    App, ClickEvent, Div, ElementId, FontWeight, Hsla, Stateful, Svg, Transformation, Window, div, prelude::*, px,
    radians,
};

use super::anim::{HoverColorsExt, Timing, Transition, TransitionExt, mix_oklab, motion_reduced, part_height};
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
    let color = mix_oklab(MUTED_FG().into(), FOREGROUND().into(), along);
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
        Hsla::from(FOREGROUND()).opacity(0.04)
    } else {
        SURFACE_HOVER().into()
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
                        .text_color(FOREGROUND())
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
                    .text_color(FOREGROUND())
                    .child(body);
                fold.opacity(part).child(part_height("height", part, content))
            });
    div()
        .id(id)
        .flex()
        .flex_col()
        .when(!bare, |b| {
            b.rounded(px(RADIUS_XL)).border_1().border_color(border()).bg(SURFACE())
        })
        .child(button)
        .child(fold)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use gpui::{Context, Modifiers, Render, TestAppContext};

    use super::super::anim::set_motion_reduced;
    use super::*;

    const MS: Duration = Duration::from_millis(1);

    thread_local! {
        /// The chevron drawn last, and how far it was turned.
        pub(super) static TURNED: std::cell::Cell<Option<(&'static str, f32)>> = const { std::cell::Cell::new(None) };
    }

    // `components/ui/smooth-accordion.tsx`: springSnappy (380/30/0.5), 180°.
    #[test]
    fn a_chevron_turns_by_spring_snappy_or_at_once_where_the_os_asks_for_less_motion() {
        let snappy = |to: f32, ms: u32| Spring::SNAPPY.set_off(0., to, 0.).value(ms as f32 / 1000.);
        let (name, turn) = ("chevron-down", 180.);
        {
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
