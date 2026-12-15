// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! gasho-web's `Skeleton` (`components/ui/skeleton.tsx`, EasyUI's): a quiet block in place of what is being read, with
//! a light that sweeps across it, in `bg-surface-raised`. Where the OS asks for less motion, the block stands still,
//! with no light.
//!
//! The light is a band as wide as the block (`absolute inset-0`), `linear-gradient(90deg, transparent, rgb(255 255 255
//! / 0.07), transparent)`, that goes from a block's width to its left (`x: "-100%"`) to a block's width to its right
//! (`"100%"`) over 1.6s by framer-motion's `"easeInOut"`, waits 0.2s there (`repeatDelay`), and goes again. The block
//! cuts it (`overflow-hidden`) at its round corners: gpui cuts only to a rectangle, so each half of the band is drawn as
//! the whole block, round as it is, with the half's gradient, cut to the half.

use std::time::Duration;

use gasho_gpui::motion::ease;
use gpui::{
    Animation, Bounds, ContentMask, Corners, ElementId, Hsla, Pixels, Window, canvas, linear_color_stop,
    linear_gradient, prelude::*, px, quad, transparent_black,
};

use super::anim::Motion;
use super::theme::SURFACE_RAISED;

/// How long the light takes to cross the block (`duration: 1.6`).
const SWEEP: Duration = Duration::from_millis(1600);
/// How long it waits past the block before it crosses again (`repeatDelay: 0.2`).
const REST: Duration = Duration::from_millis(200);
/// How bright the middle of the light is (`rgb(255 255 255/0.07)`).
const LIGHT: f32 = 0.07;

/// How round a skeleton's corners are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Round {
    /// A radius, in pixels (`rounded-md` is 8, Gasho's `--radius-md`).
    By(f32),
    /// Half its height or width, whichever is less (`rounded-full`).
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "丸い skeleton（アバターなど）を使う画面はまだ GPUI に無い")
    )]
    Full,
}

impl Round {
    fn radius(self, bounds: Bounds<Pixels>) -> Pixels {
        match self {
            Self::By(radius) => px(radius),
            Self::Full => bounds.size.width.min(bounds.size.height) / 2.,
        }
    }
}

/// A skeleton as large as what it is laid out in, `round` at its corners. In a cached view, lay it out
/// [`Motion::over`] the view's layer.
pub(super) fn skeleton(id: impl Into<ElementId>, round: Round) -> Motion {
    Motion::new(id, sweep(), move |delta| {
        canvas(
            |_, _, _| {},
            move |bounds, (), window, _| paint(bounds, round, band_at(delta), window),
        )
        .size_full()
        .into_any_element()
    })
    .reduced_to(0.)
}

/// A round of the light: across the block, and the rest past it. Its delta goes to [`band_at`].
fn sweep() -> Animation {
    Animation::new(SWEEP + REST).repeat()
}

/// Where the band's left edge is, in widths of the block from its left edge, `delta` of the way through a round: from
/// -1 to 1 by `"easeInOut"` over the sweep, then at 1 for the rest.
fn band_at(delta: f32) -> f32 {
    let round = (SWEEP + REST).as_secs_f32();
    let swept = (delta * round / SWEEP.as_secs_f32()).min(1.);
    -1. + 2. * ease::FRAMER_EASE_IN_OUT.at(swept)
}

/// Paints the block at `bounds` and, over it, the band with its left edge `band` widths of the block from its left.
fn paint(bounds: Bounds<Pixels>, round: Round, band: f32, window: &mut Window) {
    let corners = Corners::all(round.radius(bounds));
    window.paint_quad(quad(
        bounds,
        corners,
        SURFACE_RAISED(),
        px(0.),
        transparent_black(),
        Default::default(),
    ));
    // CSS mixes the gradient's colors premultiplied, and `transparent` has no color: white at no opacity is the same.
    let white = |opacity: f32| Hsla::white().opacity(opacity);
    let at = |widths: f32| bounds.left() + bounds.size.width * widths;
    let middle = band + 0.5;
    // Each half: where it is cut from and to, where its gradient is dim, and where it is lit.
    for (from, to, dim, lit) in [(band, middle, band, middle), (middle, band + 1., band + 1., middle)] {
        let (left, right) = (at(from).max(bounds.left()), at(to).min(bounds.right()));
        if left >= right {
            continue;
        }
        let gradient = linear_gradient(
            90.,
            linear_color_stop(white(0.), dim),
            linear_color_stop(white(LIGHT), lit),
        );
        let half = Bounds::from_corners(gpui::point(left, bounds.top()), gpui::point(right, bounds.bottom()));
        #[cfg(test)]
        tests::HALVES.with_borrow_mut(|halves| halves.push((half, dim, lit)));
        window.with_content_mask(Some(ContentMask { bounds: half }), |window| {
            window.paint_quad(quad(
                bounds,
                corners,
                gradient,
                px(0.),
                transparent_black(),
                Default::default(),
            ));
        });
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use gpui::{Context, Entity, Render, TestAppContext, VisualTestContext, div};

    use super::*;

    thread_local! {
        /// The halves of the band painted, each cut to its bounds: where its gradient is dim, and where it is lit, in
        /// widths of the block from its left edge.
        pub(super) static HALVES: RefCell<Vec<(Bounds<Pixels>, f32, f32)>> = const { RefCell::new(Vec::new()) };
    }

    const MS: Duration = Duration::from_millis(1);

    struct Block;

    impl Render for Block {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .p_10()
                .child(div().w(px(200.)).h(px(30.)).child(skeleton("skeleton", Round::By(7.))))
        }
    }

    fn block(app: &mut TestAppContext) -> (Entity<Block>, &mut VisualTestContext) {
        let (block, cx) = app.add_window_view(|_, _| Block);
        redraw(&block, cx);
        (block, cx)
    }

    fn redraw(block: &Entity<Block>, cx: &mut VisualTestContext) {
        HALVES.with_borrow_mut(Vec::clear);
        block.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    fn close(got: f32, want: f32) -> bool {
        (got - want).abs() < 1e-4
    }

    // `initial={{ x: "-100%" }} animate={{ x: "100%" }}`, `{ duration: 1.6, ease: "easeInOut", repeatDelay: 0.2 }`.
    #[test]
    fn the_band_crosses_the_block_in_1_6s_by_ease_in_out_and_waits_0_2s_past_it() {
        let round = (SWEEP + REST).as_secs_f32();
        let at = |secs: f32| band_at(secs / round);
        assert_eq!(at(0.), -1., "a width to the left as it sets off");
        assert!(close(at(0.8), 0.), "over the block halfway: {}", at(0.8));
        assert!(close(at(0.4), -1. + 2. * ease::FRAMER_EASE_IN_OUT.at(0.25)));
        assert!(close(at(1.6), 1.), "a width to the right once across: {}", at(1.6));
        assert!(close(at(1.75), 1.), "and there while it waits: {}", at(1.75));
        assert_eq!(sweep().duration, Duration::from_millis(1800));
    }

    #[gpui::test]
    fn the_band_is_drawn_in_two_halves_cut_to_the_block_dim_at_its_edges_and_lit_in_its_middle(
        app: &mut TestAppContext,
    ) {
        let (block, cx) = block(app);
        // Off the block at first: only the block is drawn.
        assert_eq!(HALVES.with_borrow(Vec::len), 0);
        cx.executor().advance_clock(MS * 800);
        redraw(&block, cx);
        let halves = HALVES.with_borrow(Clone::clone);
        let [(left, left_dim, left_lit), (right, right_dim, right_lit)] = halves[..] else {
            panic!("two halves: {halves:?}");
        };
        // Over the block: from its left edge to its middle, and from there to its right edge, lit where they meet.
        let (x, y) = (px(40.), px(40.));
        assert_eq!(left, Bounds::new(gpui::point(x, y), gpui::size(px(100.), px(30.))));
        assert_eq!(
            right,
            Bounds::new(gpui::point(x + px(100.), y), gpui::size(px(100.), px(30.)))
        );
        for (got, want) in [(left_dim, 0.), (left_lit, 0.5), (right_dim, 1.), (right_lit, 0.5)] {
            assert!(close(got, want), "{halves:?}");
        }
    }

    // `rounded-full` on the bars of text (`h-2.5 rounded-full`), a radius on the boxes (`rounded-[7px]`).
    #[test]
    fn a_full_round_is_half_the_shorter_side() {
        let bounds =
            |width: f32, height: f32| Bounds::new(gpui::point(px(0.), px(0.)), gpui::size(px(width), px(height)));
        assert_eq!(Round::Full.radius(bounds(120., 10.)), px(5.));
        assert_eq!(Round::Full.radius(bounds(44., 44.)), px(22.));
        assert_eq!(Round::By(7.).radius(bounds(120., 30.)), px(7.));
    }

    #[gpui::test]
    fn where_the_os_asks_for_less_motion_the_block_stands_still_with_no_light(app: &mut TestAppContext) {
        app.update(|cx| super::super::anim::set_motion_reduced(cx, true));
        let (block, cx) = block(app);
        cx.executor().advance_clock(MS * 800);
        redraw(&block, cx);
        assert_eq!(HALVES.with_borrow(Vec::len), 0);
    }
}
