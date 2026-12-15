// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2026 Suraj Maurya
//
// SPDX-License-Identifier: MIT
// SPDX-License-Identifier: MPL-2.0

//! gasho-web's `SpotlightCard` (`components/ui/spotlight-card.tsx`, EasyUI's): a card whose 1px border and face light
//! up around the pointer, in the plugins screen's accent (emerald-400). The card sits in a frame 1px larger, whose
//! background (`bg-border`) is its border; under the pointer, `radial-gradient(260px circle at x y, rgba(52, 211, 153,
//! 0.55), transparent 70%)` lights the frame, and `radial-gradient(320px circle, …0.07…)` the card's face, each fading
//! in over `transition-opacity duration-300`. As the pointer leaves, the lights go to -1000, out of the card, at once.
//!
//! gpui draws no radial gradient. Each light is as bright as the gradient where it falls: the frame's, a 1px ring, is
//! drawn as the ring in short pieces, each in the gradient's color where it lies; the face's, as circles about the
//! pointer, each over the last, which together are as bright as the gradient within a 7px step of it.

use crate::ui::theme::rgb;
use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

use gasho_gpui::motion::Tween;
use gpui::{
    AnyElement, App, Bounds, ContentMask, Corners, Div, ElementId, GlobalElementId, Hitbox, HitboxBehavior, Hsla,
    InspectorElementId, Interactivity, LayoutId, MouseMoveEvent, Pixels, Point, StyleRefinement, Window, div, point,
    prelude::*, px, quad, size, transparent_black,
};

use super::anim::Course;
use super::theme::{EMERALD_400, RADIUS_2XL, SURFACE, border};

/// The frame's corners (`rounded-2xl`).
const FRAME_RADIUS: f32 = RADIUS_2XL;
/// The card's (`rounded-[15px]`).
const CARD_RADIUS: f32 = 15.;
/// The frame's light: how far it reaches (`260px circle`, `transparent 70%`), and how bright it is about the pointer.
const RING: Light = Light {
    reach: 260. * 0.7,
    alpha: 0.55,
};
/// The face's.
const GLOW: Light = Light {
    reach: 320. * 0.7,
    alpha: 0.07,
};
/// How long the pieces of the frame's light are.
const PIECE: f32 = 4.;
/// How many circles draw the face's light.
const CIRCLES: usize = 32;

/// A light about the pointer: emerald-400, `alpha` at the pointer, falling evenly to none `reach` pixels from it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Light {
    reach: f32,
    alpha: f32,
}

impl Light {
    /// How bright it is `distance` from the pointer.
    fn at(self, distance: f32) -> f32 {
        self.alpha * (1. - distance / self.reach).max(0.)
    }
}

/// gasho-web's `ACCENT` (emerald-400, `52, 211, 153`) at `alpha`.
fn accent(alpha: f32) -> Hsla {
    Hsla::from(rgb(EMERALD_400)).opacity(alpha)
}

/// A spotlight card holding `content`: style it as gasho-web's caller does (`className="h-full"`).
pub(super) fn spotlight_card(id: impl Into<ElementId>, content: impl IntoElement) -> SpotlightCard {
    SpotlightCard {
        id: id.into(),
        // `relative rounded-2xl p-px`, the card `relative flex h-full flex-col`, what it holds `relative flex flex-1
        // flex-col`.
        frame: Some(
            div().flex().flex_col().p(px(1.)).child(
                div()
                    .flex()
                    .flex_1()
                    .flex_col()
                    .child(div().flex().flex_1().flex_col().child(content)),
            ),
        ),
    }
}

/// A card that lights up around the pointer ([`spotlight_card`]).
pub(super) struct SpotlightCard {
    id: ElementId,
    frame: Option<Div>,
}

impl SpotlightCard {
    fn frame(&mut self) -> &mut Div {
        self.frame.as_mut().expect("a card is built before it is laid out")
    }
}

impl Styled for SpotlightCard {
    fn style(&mut self) -> &mut StyleRefinement {
        self.frame().style()
    }
}

impl InteractiveElement for SpotlightCard {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.frame().interactivity()
    }
}

/// Whether the pointer is on the card, and how far its lights have faded in (`group-hover:opacity-100`).
pub(super) struct Lit {
    on: bool,
    shown: Course,
}

impl Default for Lit {
    fn default() -> Self {
        Self {
            on: false,
            shown: Course::at(0.),
        }
    }
}

impl Lit {
    /// The pointer is on it or not, as it was drawn `now`: the lights fade in and out over `duration-300`.
    fn set(&mut self, on: bool, now: Instant) {
        if on != self.on {
            self.on = on;
            self.shown
                .set(if on { 1. } else { 0. }, Tween::TRANSITION.lasting(300), now);
        }
    }
}

impl Element for SpotlightCard {
    type RequestLayoutState = (AnyElement, Rc<Cell<Lit>>);
    type PrepaintState = Hitbox;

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
    ) -> (LayoutId, Self::RequestLayoutState) {
        let lit = window.with_element_state(id.expect("a card has an id"), |lit: Option<Rc<Cell<Lit>>>, _| {
            let lit = lit.unwrap_or_default();
            (lit.clone(), lit)
        });
        let mut frame = self.frame.take().expect("a card is laid out once").into_any_element();
        (frame.request_layout(window, cx), (frame, lit))
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (frame, _): &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Hitbox {
        frame.prepaint(window, cx);
        window.insert_hitbox(bounds, HitboxBehavior::Normal)
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (frame, lit): &mut Self::RequestLayoutState,
        hitbox: &mut Hitbox,
        window: &mut Window,
        cx: &mut App,
    ) {
        let now = cx.background_executor().now();
        let on = hitbox.is_hovered(window);
        let shown = {
            let mut state = lit.take();
            state.set(on, now);
            let shown = state.shown.value(now);
            if state.shown.moving(now) {
                window.request_animation_frame();
            }
            lit.set(state);
            shown
        };
        // The lights are out of the card while the pointer is not on it (`x.set(-1000)`).
        let pointer = on.then(|| window.mouse_position()).filter(|_| shown > 0.);
        let card = bounds.inset(px(1.));
        // `bg-border`, then the frame's light; `bg-surface`, then the face's.
        window.paint_quad(quad(
            bounds,
            Corners::all(px(FRAME_RADIUS)),
            border(),
            px(0.),
            transparent_black(),
            Default::default(),
        ));
        if let Some(pointer) = pointer {
            paint_ring(bounds, pointer, shown, window);
        }
        window.paint_quad(quad(
            card,
            Corners::all(px(CARD_RADIUS)),
            SURFACE(),
            px(0.),
            transparent_black(),
            Default::default(),
        ));
        if let Some(pointer) = pointer {
            paint_glow(card, pointer, shown, window);
        }
        frame.paint(window, cx);
        // The lights follow the pointer on the card, and go as it leaves.
        let view = window.current_view();
        let (hitbox, was_on) = (hitbox.clone(), on);
        window.on_mouse_event(move |_: &MouseMoveEvent, _, window, cx| {
            if was_on || hitbox.is_hovered(window) {
                cx.notify(view);
            }
        });
    }
}

/// The point of the outline of the round rectangle `bounds` nearest to `at`, which lies in `bounds` near its edge.
fn outline_near(bounds: Bounds<Pixels>, radius: f32, at: Point<Pixels>) -> Point<Pixels> {
    let middle = bounds.inset(px(radius));
    let held = point(
        at.x.clamp(middle.left(), middle.right()),
        at.y.clamp(middle.top(), middle.bottom()),
    );
    let (dx, dy) = (f32::from(at.x - held.x), f32::from(at.y - held.y));
    let length = dx.hypot(dy);
    if length == 0. {
        return at;
    }
    point(held.x + px(radius * dx / length), held.y + px(radius * dy / length))
}

/// The pieces the frame's ring is drawn in: bands as deep as its corners along each edge, cut every [`PIECE`].
fn pieces(bounds: Bounds<Pixels>) -> Vec<Bounds<Pixels>> {
    let deep = px(FRAME_RADIUS);
    let along = |from: Pixels, to: Pixels| {
        let count = (f32::from(to - from) / PIECE).ceil().max(0.) as usize;
        (0..count).map(move |i| (from + px(PIECE * i as f32), (from + px(PIECE * (i + 1) as f32)).min(to)))
    };
    let across = along(bounds.left(), bounds.right()).flat_map(|(left, right)| {
        [
            (bounds.top(), bounds.top() + deep),
            (bounds.bottom() - deep, bounds.bottom()),
        ]
        .map(|(top, bottom)| Bounds::from_corners(point(left, top), point(right, bottom)))
    });
    let down = along(bounds.top() + deep, bounds.bottom() - deep).flat_map(|(top, bottom)| {
        [
            (bounds.left(), bounds.left() + deep),
            (bounds.right() - deep, bounds.right()),
        ]
        .map(|(left, right)| Bounds::from_corners(point(left, top), point(right, bottom)))
    });
    across.chain(down).collect()
}

/// Paints the frame's light on its 1px ring about `bounds`, `shown` of the way in: each piece of the ring in the light
/// where it lies.
fn paint_ring(bounds: Bounds<Pixels>, pointer: Point<Pixels>, shown: f32, window: &mut Window) {
    for piece in pieces(bounds) {
        let on_ring = outline_near(bounds, FRAME_RADIUS, piece.center());
        let alpha = RING.at((on_ring - pointer).magnitude() as f32) * shown;
        if alpha <= 0. {
            continue;
        }
        #[cfg(test)]
        tests::RING_PIECES.with_borrow_mut(|pieces| pieces.push((piece, alpha)));
        window.with_content_mask(Some(ContentMask { bounds: piece }), |window| {
            window.paint_quad(quad(
                bounds,
                Corners::all(px(FRAME_RADIUS)),
                transparent_black(),
                px(1.),
                accent(alpha),
                Default::default(),
            ));
        });
    }
}

/// The alpha of each circle of the face's light, from the widest in: drawn each over the last, they are together as
/// bright as the light in the middle of each step between them.
fn glow_alphas(shown: f32) -> [f32; CIRCLES] {
    let step = GLOW.reach / CIRCLES as f32;
    // The light in the step inside the `k`th circle from the middle (1 the innermost) and outside the one before.
    let want = |k: usize| GLOW.at(step * (k as f32 - 0.5)) * shown;
    std::array::from_fn(|i| {
        let k = CIRCLES - i;
        let under = if k == CIRCLES { 0. } else { want(k + 1) };
        (want(k) - under) / (1. - under)
    })
}

/// Paints the face's light about `pointer`, `shown` of the way in, on the card at `card`.
fn paint_glow(card: Bounds<Pixels>, pointer: Point<Pixels>, shown: f32, window: &mut Window) {
    let step = GLOW.reach / CIRCLES as f32;
    window.with_content_mask(Some(ContentMask { bounds: card }), |window| {
        for (i, alpha) in glow_alphas(shown).into_iter().enumerate() {
            let radius = px(step * (CIRCLES - i) as f32);
            let circle = Bounds::new(pointer - point(radius, radius), size(radius * 2., radius * 2.));
            window.paint_quad(quad(
                circle,
                Corners::all(radius),
                accent(alpha),
                px(0.),
                transparent_black(),
                Default::default(),
            ));
        }
    });
    #[cfg(test)]
    tests::GLOW_DRAWN.set(Some((pointer, shown)));
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::time::Duration;

    use gasho_gpui::motion::ease;
    use gpui::{Context, Entity, Modifiers, Render, TestAppContext, VisualTestContext};

    use super::*;

    thread_local! {
        /// The pieces of the frame's light drawn last, and their alphas.
        pub(super) static RING_PIECES: RefCell<Vec<(Bounds<Pixels>, f32)>> = const { RefCell::new(Vec::new()) };
        /// Where the face's light was drawn last, and how far it was in.
        pub(super) static GLOW_DRAWN: Cell<Option<(Point<Pixels>, f32)>> = const { Cell::new(None) };
    }

    const MS: Duration = Duration::from_millis(1);

    /// A card 300 by 200 at (40, 40).
    struct Grid;

    impl Render for Grid {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().p_10().child(
                spotlight_card("card", div().debug_selector(|| "card-content".into()).size_full())
                    .debug_selector(|| "card".into())
                    .w(px(300.))
                    .h(px(200.)),
            )
        }
    }

    fn grid(app: &mut TestAppContext) -> (Entity<Grid>, &mut VisualTestContext) {
        let (grid, cx) = app.add_window_view(|_, _| Grid);
        redraw(&grid, cx);
        (grid, cx)
    }

    fn redraw(grid: &Entity<Grid>, cx: &mut VisualTestContext) {
        RING_PIECES.with_borrow_mut(Vec::clear);
        GLOW_DRAWN.set(None);
        grid.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    fn after(millis: u32, grid: &Entity<Grid>, cx: &mut VisualTestContext) {
        cx.executor().advance_clock(MS * millis);
        redraw(grid, cx);
    }

    #[test]
    fn a_light_falls_evenly_from_the_pointer_to_none_at_70_percent_of_its_circle() {
        assert_eq!(RING.at(0.), 0.55);
        assert!((RING.at(91.) - 0.275).abs() < 1e-6);
        assert_eq!(RING.at(182.), 0.);
        assert_eq!(RING.at(400.), 0.);
        assert!((GLOW.at(112.) - 0.035).abs() < 1e-6);
        assert_eq!(accent(0.55), Hsla::from(rgb(0x00d492)).opacity(0.55));
    }

    // Drawn each over the last, the circles are as bright as the light in the middle of each step between them.
    #[test]
    fn the_circles_of_the_face_s_light_add_up_to_the_light() {
        let alphas = glow_alphas(1.);
        let step = GLOW.reach / CIRCLES as f32;
        for k in 1..=CIRCLES {
            // Under the `k`th circle from the middle and those wider.
            let covered = alphas[..=CIRCLES - k]
                .iter()
                .fold(0., |under, a| under + a * (1. - under));
            let want = GLOW.at(step * (k as f32 - 0.5));
            assert!((covered - want).abs() < 1e-6, "step {k}: {covered} not {want}");
        }
        assert!(glow_alphas(0.5).iter().zip(alphas).all(|(half, whole)| *half < whole));
    }

    #[test]
    fn the_ring_s_pieces_find_their_place_on_the_round_outline() {
        let bounds = Bounds::new(point(px(0.), px(0.)), size(px(300.), px(200.)));
        assert_eq!(
            outline_near(bounds, 18., point(px(150.), px(9.))),
            point(px(150.), px(0.))
        );
        assert_eq!(
            outline_near(bounds, 18., point(px(291.), px(100.))),
            point(px(300.), px(100.))
        );
        // In a corner, on its arc about (18, 18).
        let on_arc = outline_near(bounds, 18., point(px(2.), px(2.)));
        assert!(
            ((on_arc - point(px(18.), px(18.))).magnitude() as f32 - 18.).abs() < 1e-4,
            "{on_arc:?}"
        );
        // The pieces cover the bands along the edges, as deep as the corners, and nothing in the middle.
        let pieces = pieces(bounds);
        assert_eq!(pieces.len(), 2 * 75 + 2 * 41);
        assert!(pieces.iter().all(|piece| !piece.intersects(&bounds.inset(px(18.)))));
    }

    // `p-px`: the card and what it holds 1px in from the frame.
    #[gpui::test]
    fn what_it_holds_lies_1px_in_from_its_frame(app: &mut TestAppContext) {
        let (_, cx) = grid(app);
        let (card, content) = (
            cx.debug_bounds("card").expect("drawn"),
            cx.debug_bounds("card-content").expect("drawn"),
        );
        assert_eq!(content, card.inset(px(1.)));
    }

    // `opacity-0 transition-opacity duration-300 group-hover:opacity-100`; `x.set(-1000)` as the pointer leaves.
    #[gpui::test]
    fn the_lights_fade_in_over_300ms_with_the_pointer_on_it_and_go_at_once_as_it_leaves(app: &mut TestAppContext) {
        let (grid, cx) = grid(app);
        assert_eq!(GLOW_DRAWN.get(), None);
        let at = point(px(100.), px(60.));
        cx.simulate_mouse_move(at, None, Modifiers::none());
        redraw(&grid, cx);
        after(150, &grid, cx);
        let (pointer, shown) = GLOW_DRAWN.get().expect("lit");
        assert_eq!(pointer, at);
        assert!((shown - ease::TAILWIND.at(0.5)).abs() < 1e-3, "{shown}");
        after(150, &grid, cx);
        assert_eq!(GLOW_DRAWN.get().map(|(_, shown)| shown), Some(1.));
        // The ring is lit about the pointer: brightest on the top edge just above it.
        let pieces = RING_PIECES.with_borrow(Clone::clone);
        let (brightest, alpha) = pieces.iter().copied().max_by(|a, b| a.1.total_cmp(&b.1)).expect("lit");
        assert!(
            brightest.contains(&point(px(100.), px(40.))) || brightest.contains(&point(px(98.), px(40.))),
            "{brightest:?}"
        );
        assert!((alpha - RING.at(20.)).abs() < 0.02, "{alpha}");
        // It follows the pointer.
        cx.simulate_mouse_move(point(px(250.), px(200.)), None, Modifiers::none());
        redraw(&grid, cx);
        assert_eq!(
            GLOW_DRAWN.get().map(|(pointer, _)| pointer),
            Some(point(px(250.), px(200.)))
        );

        cx.simulate_mouse_move(point(px(500.), px(500.)), None, Modifiers::none());
        redraw(&grid, cx);
        assert_eq!(GLOW_DRAWN.get(), None);
        assert!(RING_PIECES.with_borrow(Vec::is_empty));
    }
}
