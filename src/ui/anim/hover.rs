// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Colors that change as the pointer comes over an element and leaves it, as gasho-web's `transition-colors` changes
//! them: egpui's (`egpui::hover`), over Tailwind's 150ms, mixed in Oklab as Chromium mixes gasho-web's oklch colors
//! ([`HoverColors::default`]). gpui's `hover` changes them at once.
//!
//! In place of `.hover(|b| b.bg(..))` on an element with an id, give the colors it has at rest and under the pointer
//! (gpui does not let the color an element was given be read back, so the one at rest is given again):
//!
//! ```ignore
//! div()
//!     .id("row")
//!     .when(active, |b| b.bg(rgb(SECONDARY)))
//!     .hover_colors(HoverColors::default().bg(if active { rgb(SECONDARY) } else { transparent }, rgb(SURFACE_HOVER)))
//!     .on_click(..)
//! ```
//!
//! Where it is not to change (a disabled button), give it the same color at rest and under the pointer. Opacity and
//! underlines are not colors: gasho-web changes them at once (`hover:opacity-90`, `hover:underline`), and so does gpui's
//! `hover`.
//!
//! While the colors move, the view the element is drawn in is drawn again on each frame, as for any transition
//! ([`super::TransitionExt`]): in a cached view, that is the whole view.
//!
//! What changes at once, as gpui's `hover` and `group_hover` change it, is given with [`HoverColorsExt::hover_now`],
//! [`HoverColorsExt::hover_group`] and [`GroupHoverExt::group_hover_now`]. gpui's own find nothing under the pointer
//! from a key's press until the pointer moves; Chromium's `:hover` stays on what is under it, and so does all here.

use egpui::motion::ColorSpace;
use gpui::{Hsla, SharedString, StyleRefinement};

pub(in crate::ui) use egpui::hover::{GroupHoverExt, GroupLit, Hovered};
pub(in crate::ui) use egpui::motion::mix_oklab;

/// The colors an element has at rest and under the pointer: each pair `(at rest, under the pointer)`, mixed in Oklab, as
/// Chromium mixes gasho-web's oklch colors.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::ui) struct HoverColors(egpui::hover::HoverColors);

impl Default for HoverColors {
    fn default() -> Self {
        Self(egpui::hover::HoverColors::default().color_space(ColorSpace::Oklab))
    }
}

impl HoverColors {
    /// The background (`hover:bg-*`).
    pub(in crate::ui) fn bg(self, rest: impl Into<Hsla>, hovered: impl Into<Hsla>) -> Self {
        Self(self.0.bg(rest, hovered))
    }

    /// The text's color (`hover:text-*`), which what it holds takes unless given its own.
    pub(in crate::ui) fn text(self, rest: impl Into<Hsla>, hovered: impl Into<Hsla>) -> Self {
        Self(self.0.text(rest, hovered))
    }

    /// The border's color (`hover:border-*`).
    pub(in crate::ui) fn border(self, rest: impl Into<Hsla>, hovered: impl Into<Hsla>) -> Self {
        Self(self.0.border(rest, hovered))
    }
}

/// gpui's `hover`, with the colors changing over time: egpui's [`egpui::hover::HoverColorsExt`], given [`HoverColors`].
pub(in crate::ui) trait HoverColorsExt: egpui::hover::HoverColorsExt {
    /// The element with `colors` at rest, moving to theirs under the pointer and back over Tailwind's
    /// `transition-colors`. It keeps where they are under its id.
    fn hover_colors(self, colors: HoverColors) -> Hovered<Self> {
        egpui::hover::HoverColorsExt::hover_colors(self, colors.0)
    }

    /// gpui's `hover`: the element takes `f`'s style at once under the pointer, and leaves it at once. It keeps under
    /// its id whether the pointer is over it.
    fn hover_now(self, f: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Hovered<Self> {
        egpui::hover::HoverColorsExt::hover_now(self, f)
    }

    /// gpui's `group`: the members of `group` it holds ([`GroupHoverExt::group_hover_now`]) take their style while
    /// the pointer is over it. It keeps under its id whether the pointer is over it.
    fn hover_group(self, group: impl Into<SharedString>) -> Hovered<Self> {
        egpui::hover::HoverColorsExt::hover_group(self, group)
    }

    /// The element as `draw` draws it, `along` of the way from rest (0) to under the pointer (1): what it holds
    /// changes as Tailwind's `group-hover:` changes it over `transition-colors`. It keeps where it is under its id.
    fn hover_along(self, draw: impl FnOnce(Self, f32) -> Self + 'static) -> Hovered<Self> {
        egpui::hover::HoverColorsExt::hover_along(self, draw)
    }
}

impl<E: egpui::hover::HoverColorsExt> HoverColorsExt for E {}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;
    use std::time::{Duration, Instant};

    use egpui::hover::{frames, seen};
    use gasho_gpui::motion::Tween;
    use gpui::{
        Context, Modifiers, Pixels, Render, TestAppContext, VisualTestContext, Window, div, prelude::*, px, rgba,
    };

    use super::*;
    use crate::ui::anim::Course;

    #[test]
    fn colors_are_mixed_in_oklab_as_chromium_mixes_gasho_web_s_oklch_colors() {
        assert_eq!(
            HoverColors::default().0,
            egpui::hover::HoverColors::default().color_space(ColorSpace::Oklab)
        );
        assert_ne!(HoverColors::default().0, egpui::hover::HoverColors::default());
    }

    #[test]
    fn a_hover_asks_for_nine_frames_at_60_hertz_over_tailwind_s_150ms() {
        let start = Instant::now();
        let mut course = Course::at(0.);
        course.set(1., Tween::TRANSITION, start);
        let frame = Duration::from_secs(1) / 60;
        let frames = (0..).take_while(|&i| course.moving(start + frame * i)).count();
        assert_eq!(frames, 9);
    }

    /// A row that lights under the pointer.
    struct Row;

    impl Render for Row {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            // Away from the window's corner, where the pointer is before it moves.
            div().size_full().p_10().child(
                div()
                    .id("row")
                    .debug_selector(|| "row".into())
                    .size_20()
                    .hover_colors(HoverColors::default().bg(rgba(0xffffff00), rgba(0xffffff1a))),
            )
        }
    }

    #[test]
    fn under_the_pointer_and_away_its_view_is_drawn_again_while_the_colors_move_and_then_no_more() {
        let mut app = TestAppContext::single();
        let (view, cx) = app.add_window_view(|_, _| Row);
        let view = view.entity_id();
        assert_eq!(frames::times(view), 0, "at rest, it asks for no frames");
        let row = cx.debug_bounds("row").expect("drawn");

        for at in [
            row.center(),
            row.bottom_right() + gpui::point(gpui::px(20.), gpui::px(20.)),
        ] {
            let before = frames::times(view);
            cx.simulate_mouse_move(at, None, Modifiers::none());
            // The window draws the frame the move asked for.
            cx.update(|_, _| {});
            assert!(
                frames::times(view) > before,
                "the pointer coming or going sets its colors moving"
            );
            // As the window draws the frames asked for at 60 hertz, until the colors are where they go and on.
            let frame = Duration::from_secs(1) / 60;
            for _ in 0..12 {
                cx.executor().advance_clock(frame);
                cx.update(|_, cx| cx.notify(view));
            }
            let still = frames::times(view);
            cx.update(|_, cx| cx.notify(view));
            assert_eq!(frames::times(view), still, "at rest again, it asks for no more");
            assert_eq!(still - before, 9, "frames over tailwind's 150ms");
        }
    }

    /// A tile that draws what it holds along the way to under the pointer, over `millis`, and keeps how far.
    struct Tile {
        millis: u64,
        along: Rc<Cell<f32>>,
    }

    impl Render for Tile {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let along = self.along.clone();
            div().size_full().p_10().child(
                div()
                    .id("tile")
                    .debug_selector(|| "tile".into())
                    .size_20()
                    .hover_along(move |tile, at| {
                        along.set(at);
                        tile
                    })
                    .duration(self.millis as f32 / 1000.),
            )
        }
    }

    #[gpui::test]
    fn what_an_element_holds_is_drawn_along_the_way_to_under_the_pointer_over_its_time(app: &mut TestAppContext) {
        for millis in [150, 200] {
            let along = Rc::new(Cell::new(-1.));
            let tile = {
                let along = along.clone();
                move |_: &mut Window, _: &mut Context<Tile>| Tile { millis, along }
            };
            let (view, cx) = app.add_window_view(tile);
            assert_eq!(along.get(), 0., "at rest");
            let bounds = cx.debug_bounds("tile").expect("drawn");
            for (at, to) in [
                (bounds.center(), 1.),
                (bounds.bottom_right() + gpui::point(gpui::px(20.), gpui::px(20.)), 0.),
            ] {
                cx.simulate_mouse_move(at, None, Modifiers::none());
                cx.update(|_, _| {});
                let after = |ms: u64, cx: &mut VisualTestContext| {
                    cx.executor().advance_clock(Duration::from_millis(ms));
                    cx.update(|_, cx| cx.notify(view.entity_id()));
                };
                after(60, cx);
                let part = Tween::TRANSITION.ease.at(60. / millis as f32);
                let want = if to == 1. { part } else { 1. - part };
                assert!(
                    (along.get() - want).abs() < 1e-4,
                    "on its way after 60ms of {millis}ms: {}, not {want}",
                    along.get()
                );
                after(millis - 60, cx);
                assert_eq!(along.get(), to, "there after {millis}ms");
            }
        }
    }

    /// A box that widens at once under the pointer, and a group whose member widens under it, both of which `away`
    /// moves from where they are.
    struct Keys {
        away: bool,
    }

    impl Render for Keys {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let left = px(if self.away { 300. } else { 0. });
            div()
                .size_full()
                .p_10()
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    div()
                        .id("box")
                        .debug_selector(|| "box".into())
                        // Holding the pointer back from what is under it, not from its own hover.
                        .occlude()
                        .ml(left)
                        .w(px(80.))
                        .h(px(80.))
                        .hover_now(|b| b.w(px(120.))),
                )
                .child(
                    div()
                        .id("group")
                        .debug_selector(|| "group".into())
                        .ml(left)
                        .size(px(80.))
                        .hover_group("g")
                        .child(
                            div()
                                .debug_selector(|| "member".into())
                                .w(px(10.))
                                .h(px(10.))
                                .group_hover_now("g", |b| b.w(px(40.))),
                        ),
                )
        }
    }

    fn width(cx: &mut VisualTestContext, name: &'static str) -> Pixels {
        cx.debug_bounds(name).expect("drawn").size.width
    }

    /// Draws the frame asked for, and the one after it, which runs what waits for a frame drawn.
    fn settle(cx: &mut VisualTestContext) {
        for _ in 0..3 {
            cx.run_until_parked();
            cx.update(|_, _| {});
        }
    }

    #[gpui::test]
    fn what_lights_under_the_pointer_stays_lit_as_keys_are_pressed_until_it_moves_away(app: &mut TestAppContext) {
        let (view, cx) = app.add_window_view(|_, _| Keys { away: false });
        assert_eq!((width(cx, "box"), width(cx, "member")), (px(80.), px(10.)), "at rest");

        let over = cx.debug_bounds("box").expect("drawn").center();
        cx.simulate_mouse_move(over, None, Modifiers::none());
        settle(cx);
        assert_eq!(
            width(cx, "box"),
            px(120.),
            "under the pointer, though it holds the pointer back"
        );
        cx.simulate_keystrokes("a");
        settle(cx);
        assert!(cx.update(|window, _| window.last_input_was_keyboard()));
        assert_eq!(
            width(cx, "box"),
            px(120.),
            "a key leaves it lit, as Chromium's `:hover`"
        );
        let (lit, placed) = seen::get("box").expect("laid out");
        assert!(lit && placed.contains(&over), "seen lit where it is");

        let over = cx.debug_bounds("group").expect("drawn").center();
        cx.simulate_mouse_move(over, None, Modifiers::none());
        settle(cx);
        assert_eq!(
            (width(cx, "box"), width(cx, "member")),
            (px(80.), px(40.)),
            "its group lit"
        );
        cx.simulate_keystrokes("a");
        settle(cx);
        assert_eq!(width(cx, "member"), px(40.), "a key leaves its group lit");

        // Moved from under the pointer that stays, it is no more under it, as Chromium finds once it lays out again.
        view.update(cx, |keys, cx| {
            keys.away = true;
            cx.notify();
        });
        settle(cx);
        assert!(cx.update(|window, _| window.last_input_was_keyboard()));
        assert_eq!(width(cx, "member"), px(10.), "moved away");
    }
}
