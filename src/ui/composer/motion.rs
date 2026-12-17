// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! How gasho-web's message box moves (`ui/prompt-input.tsx`), and the panels over it (`components/panel.tsx`).
//!
//! gpui scales no div. What gasho-web scales is drawn as a face (its background, border, corners and shadow) behind
//! what it holds: the face is drawn in from the sides by the part of its size the scale takes off, about the point
//! the scale keeps, and what it holds keeps its size, so that its text is not laid out again.

use crate::ui::theme::rgb;
use crate::ui::theme::{NEUTRAL_200, NEUTRAL_900};
use std::cell::Cell;
use std::f32::consts::TAU;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gasho_gpui::motion::{DurationSpring, Tween, ease};
use gpui::{
    Animation, AnimationExt as _, AnyElement, App, Bounds, BoxShadow, Corners, Div, ElementId, ExternalPaths,
    FileDropEvent, FontWeight, GlobalElementId, Hsla, InspectorElementId, LayoutId, Pixels, RenderOnce, Rgba, Svg,
    Transformation, Window, canvas, div, percentage, point, prelude::*, px, relative, rgba, size,
};

use super::super::anim::{Motion, Slots, Timing, Way, presence};
use super::super::focus_ring::{FocusRingExt, Ringed};
use super::super::icons::icon;
use super::super::theme::{NEUTRAL_400, alpha};
use super::NEUTRAL_500;

/// framer-motion's `{ duration }` without an `ease`, for opacity: easeOut, by which the browser runs it.
pub(super) const fn fade(millis: u64) -> Timing {
    Timing::Tween(Tween::new(millis, ease::FRAMER_EASE_OUT))
}

/// framer-motion's `{ duration }` without an `ease`, for a transform: easeInOut, by which framer-motion runs it.
pub(super) const fn shift(millis: u64) -> Timing {
    Timing::Tween(Tween::new(millis, ease::FRAMER_EASE_IN_OUT))
}

/// The model list (`ModelPicker`): its opacity, its scale about its bottom left, and how far below its place it is.
pub(super) const MODEL_LIST: [Way; 3] = {
    let enter = Timing::Tween(Tween::new(160, ease::WEB_EASE_OUT));
    [
        Way {
            from: 0.,
            to: 1.,
            gone: 0.,
            enter,
            exit: fade(120),
        },
        Way {
            from: 0.96,
            to: 1.,
            gone: 0.97,
            enter,
            exit: shift(120),
        },
        Way {
            from: 6.,
            to: 0.,
            gone: 0.,
            enter,
            exit: shift(120),
        },
    ]
};

/// The "/" and ":" lists (`Suggestions`): their opacity, and how far below their place they are.
pub(super) const SUGGESTIONS: [Way; 2] = {
    let enter = Timing::Tween(Tween::new(140, ease::WEB_EASE_OUT));
    [
        Way {
            from: 0.,
            to: 1.,
            gone: 0.,
            enter,
            exit: fade(100),
        },
        Way {
            from: 6.,
            to: 0.,
            gone: 4.,
            enter,
            exit: shift(100),
        },
    ]
};

/// The row of attached files: the part of its height shown, and its opacity.
pub(super) const ATTACHMENTS: [Way; 2] = {
    let spring = Timing::DurationSpring(DurationSpring::ATTACHMENTS);
    [
        Way {
            from: 0.,
            to: 1.,
            gone: 0.,
            enter: spring,
            exit: spring,
        },
        Way {
            from: 0.,
            to: 1.,
            gone: 0.,
            enter: spring,
            exit: spring,
        },
    ]
};

/// An attached file's chip: its opacity, and its scale about its middle.
pub(super) const ATTACHMENT: [Way; 2] = {
    let spring = Timing::DurationSpring(DurationSpring::ATTACHMENT);
    [
        Way {
            from: 0.,
            to: 1.,
            gone: 0.,
            enter: spring,
            exit: fade(140),
        },
        Way {
            from: 0.9,
            to: 1.,
            gone: 0.9,
            enter: spring,
            exit: shift(140),
        },
    ]
};

/// The opacity of what shows where dragged files can be dropped.
const DROP: [Way; 1] = [Way {
    from: 0.,
    to: 1.,
    gone: 0.,
    enter: fade(120),
    exit: fade(120),
}];

/// The point a scale keeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Origin {
    Center,
    BottomLeft,
}

/// `face`, drawn as a frame's face at `scale` of the frame's size about `origin`, its corners `radius` round at full
/// size: put it first in the frame, before what the frame holds. The frame keeps room for the face's border, by
/// padding as wide.
pub(super) fn scaled_face(face: Div, scale: f32, origin: Origin, radius: f32) -> Div {
    let off = 1. - scale;
    let face = face.absolute().rounded(px(radius * scale));
    match origin {
        Origin::Center => face.inset(relative(off / 2.)),
        Origin::BottomLeft => face.left_0().bottom_0().top(relative(off)).right(relative(off)),
    }
}

/// How far below its place a panel enters from, and from what scale (`Panel`).
const PANEL_RISE: f32 = 6.;
const PANEL_SCALE: f32 = 0.98;

/// A panel over the message box, gliding in from below each time it is shown, as gasho-web's `Panel` does: `frame`
/// lays it out, `face` is drawn behind `body`, with corners `radius` round. It goes at once, as gasho-web's does.
pub(super) fn panel(
    id: impl Into<ElementId>,
    frame: Div,
    face: Div,
    radius: f32,
    body: impl IntoElement,
) -> impl IntoElement {
    Panel {
        frame,
        face,
        radius,
        body: body.into_any_element(),
        delta: 0.,
    }
    .with_animation(id, Tween::new(160, ease::WEB_EASE_OUT).animation(), |panel, delta| {
        Panel { delta, ..panel }
    })
}

#[derive(IntoElement)]
struct Panel {
    frame: Div,
    face: Div,
    radius: f32,
    body: AnyElement,
    delta: f32,
}

impl RenderOnce for Panel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let delta = self.delta;
        let scale = PANEL_SCALE + (1. - PANEL_SCALE) * delta;
        self.frame
            .relative()
            .top(px(PANEL_RISE * (1. - delta)))
            .opacity(delta)
            .child(scaled_face(self.face, scale, Origin::BottomLeft, self.radius))
            .child(self.body)
    }
}

/// The send button's arrow, `shown` of the way to showing (1) from going as the stop button comes (0): its opacity,
/// scale and how far down it is.
pub(super) fn arrow_at(shown: f32) -> (f32, f32, f32) {
    (shown.clamp(0., 1.), 0.4 + 0.6 * shown, 8. * (1. - shown))
}

/// The stop button's square, `shown` of the way to showing: its opacity and scale.
pub(super) fn square_at(shown: f32) -> (f32, f32) {
    (shown.clamp(0., 1.), 0.3 + 0.7 * shown)
}

/// The message box, over which a file dragged from outside shows where it can be dropped, fading in and out
/// (`prompt-input.tsx`'s drop zone overlay). `target` is the box, with corners `radius` round.
pub(super) struct DropTarget {
    id: ElementId,
    target: Option<Div>,
    radius: f32,
}

impl DropTarget {
    pub(super) fn new(id: impl Into<ElementId>, target: Div, radius: f32) -> Self {
        Self {
            id: id.into(),
            target: Some(target),
            radius,
        }
    }
}

impl Element for DropTarget {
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
        let id = id.expect("a drop target has an id");
        let over = window.with_element_state(id, |over: Option<Rc<Cell<bool>>>, _| {
            let over = over.unwrap_or_default();
            (over.clone(), over)
        });
        // A drag that is let go or leaves the window ends without moving over the box again.
        let shown = over.get() && cx.has_active_drag();
        let radius = self.radius;
        let target = self.target.take().expect("laid out once");
        let mut element = target
            .on_drag_move::<ExternalPaths>(move |event, _, _| over.set(event.bounds.contains(&event.event.position)))
            .child(presence(
                "drop-overlay",
                shown.then_some(()),
                DROP,
                move |(), [opacity]| drop_overlay(radius).opacity(opacity).into_any_element(),
            ))
            .into_any_element();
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
        // gpui draws nothing anew as a drag leaves the window.
        window.on_mouse_event(|event: &FileDropEvent, _, window, _| {
            if matches!(event, FileDropEvent::Exited) {
                window.refresh();
            }
        });
    }
}

/// What shows over the message box where dragged files can be dropped.
fn drop_overlay(radius: f32) -> Div {
    div()
        .absolute()
        .inset_0()
        .rounded(px(radius))
        .bg(rgba(0x000000bf))
        .border_2()
        .border_dashed()
        .border_color(rgba(0xffffff66))
        .flex()
        .items_center()
        .justify_center()
        .gap_2()
        .text_size(px(13.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(NEUTRAL_200())
        .child(icon("paperclip", 18., NEUTRAL_200()))
        .child("ドロップして添付")
}

/// What the send button shows, as its values have it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct SendLook {
    /// Its size, of its own (framer-motion's `whileHover` and `whileTap`).
    pub scale: f32,
    pub radius: f32,
    /// How far it is lit, as it can send or stop (`transition-colors`).
    pub lit: f32,
    /// How far it is lit as the pointer is over the stop button (`hover:bg-neutral-200`).
    pub hot: f32,
    /// How far its arrow ([`arrow_at`]) and its square ([`square_at`]) are shown.
    pub arrow: f32,
    pub square: f32,
}

/// The send button's face, as large as the button, at `look`: its arrow and the stop button's square in it. While
/// `ring` has the focus by the keys, the ring round it (`focus-visible:ring-2 dark:focus-visible:ring-white/40`), drawn
/// as a box-shadow is: round its corners, and its size.
pub(super) fn send_face(look: SendLook, ring: Option<&gpui::FocusHandle>) -> Ringed<Div> {
    let bg = mix(mix(rgba(0xffffff14), rgb(0xffffff), look.lit), NEUTRAL_200(), look.hot);
    let ink = mix(NEUTRAL_500(), NEUTRAL_900(), look.lit);
    let (arrow_opacity, arrow_scale, down) = arrow_at(look.arrow);
    let arrow_scale = arrow_scale * look.scale;
    let (square_opacity, square_scale) = square_at(look.square);
    let square_scale = square_scale * look.scale;
    scaled_face(
        div().debug_selector(|| "send-face".into()).bg(bg).overflow_hidden(),
        look.scale,
        Origin::Center,
        look.radius,
    )
    .child(
        div()
            .absolute()
            .left_0()
            .top(px(down * look.scale))
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .opacity(arrow_opacity)
            .child(
                icon("arrow-up", 18., ink).with_transformation(Transformation::scale(size(arrow_scale, arrow_scale))),
            ),
    )
    .child(
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .opacity(square_opacity)
            .child(
                div()
                    .size(px(12. * square_scale))
                    .rounded(px(3. * square_scale))
                    .bg(ink),
            ),
    )
    .focus_ring(ring)
    .ring_color(alpha(0xffffff, 0x66))
}

/// How far the ring round the send button stands out from it, each side (`-inset-[3px]`).
pub(super) const RING_OUT: f32 = 3.;
/// The ring's color (`text-neutral-400`).
fn ring_color() -> gpui::Rgba {
    NEUTRAL_400()
}
/// How long the ring takes to turn once (`{ duration: 1.1, ease: "linear" }`).
const RING_ROUND: Duration = Duration::from_millis(1100);

/// The ring round the send button while the agent works, at `opacity` and `scale` of its size, turned `turn` of a
/// turn.
pub(super) fn send_ring(opacity: f32, scale: f32, turn: f32) -> Svg {
    icon(
        "send-ring",
        40. + 2. * RING_OUT,
        Hsla::from(ring_color()).opacity(opacity),
    )
    .with_transformation(Transformation::scale(size(scale, scale)).with_rotation(percentage(turn)))
}

/// The ring turning round the send button, at `opacity` and `scale`, and the button's face at `look` over it, as
/// gasho-web draws the button after the ring: laid out where the ring goes, for the window's layer to draw over the
/// message box. The face is ringed as [`send_face`]'s, by `ring`.
pub(super) fn turning_ring(
    id: impl Into<ElementId>,
    (opacity, scale): (f32, f32),
    look: SendLook,
    ring: Option<gpui::FocusHandle>,
) -> Motion {
    Motion::new(id, Animation::new(RING_ROUND).repeat(), move |turn| {
        div()
            .relative()
            .size(px(40. + 2. * RING_OUT))
            .child(send_ring(opacity, scale, turn))
            .child(
                div()
                    .absolute()
                    .left(px(RING_OUT))
                    .top(px(RING_OUT))
                    .size(px(40.))
                    .child(send_face(look, ring.as_ref())),
            )
            .into_any_element()
    })
}

/// `from` mixed with `to`, `along` of the way: as CSS mixes colors in a transition (premultiplied sRGB).
fn mix(from: Rgba, to: Rgba, along: f32) -> Rgba {
    let a = from.a + (to.a - from.a) * along;
    let channel = |from_c: f32, to_c: f32| (from_c * from.a + (to_c * to.a - from_c * from.a) * along) / a;
    Rgba {
        r: channel(from.r, to.r),
        g: channel(from.g, to.g),
        b: channel(from.b, to.b),
        a,
    }
}

/// The opacity the glow round the message box rests at while the agent works, and the one it pulses to.
const GLOW_REST: f32 = 0.35;
const GLOW_HIGH: f32 = 0.7;
/// How long the glow takes to pulse once (`{ repeat: Infinity, duration: 2.4 }`).
const GLOW_ROUND: Duration = Duration::from_millis(2400);
/// How the glow fades out once the agent stops (`{ duration: 0.3 }`: an opacity, eased out).
const GLOW_FADE: Tween = Tween::new(300, ease::FRAMER_EASE_OUT);
/// `blur-xl`: `filter: blur(24px)`, whose length is the Gaussian's σ itself (Filter Effects 1), as gpui's
/// `blur_radius` is; not a `box-shadow`'s blur, which [`super::super::theme::css_shadow`] halves.
const GLOW_BLUR: f32 = 24.;
/// How far the glow stands out from the message box, each side (`-inset-1`), and how round its corners are.
const GLOW_OUT: f32 = 4.;
const GLOW_RADIUS: f32 = 28.;
/// About how large a part of the glow is painted in one color: under the blur, for the colors to run into one another
/// as the gradient's do.
const GLOW_TILE: f32 = 48.;
/// gasho-web's `conic-gradient(from 180deg at 50% 50%, …)`: its colors from the bottom round by the left, the top and
/// the right back to the bottom.
const GLOW_COLORS: [u32; 5] = [0x6d7cff55, 0x34d1bf55, 0xffb44c44, 0xff6b8b44, 0x6d7cff55];

/// The glow's opacity `delta` of the way through a pulse. framer-motion hands an opacity to the browser, which eases the
/// whole of the round (`easeInOut`) and goes through the keyframes `[0.35, 0.7, 0.35]` evenly.
pub(super) fn glow_at(delta: f32) -> f32 {
    let eased = ease::FRAMER_EASE_IN_OUT.at(delta);
    GLOW_REST + (GLOW_HIGH - GLOW_REST) * (1. - (2. * eased - 1.).abs())
}

/// The glow's color in the direction `(x, y)` from its middle: `y` down.
fn glow_color(x: f32, y: f32) -> Rgba {
    let turn = (f32::atan2(x, -y) / TAU - 0.5).rem_euclid(1.);
    let at = turn * 4.;
    // `rem_euclid` rounds a turn just short of 0 up to 1.
    let index = (at as usize).min(3);
    mix(
        rgba(GLOW_COLORS[index]),
        rgba(GLOW_COLORS[index + 1]),
        at - index as f32,
    )
}

/// Paints the glow over `bounds` at `opacity`: gpui blurs no gradient, so each part of the glow is painted as a blurred
/// shadow of the gradient's color in its direction.
fn paint_glow(bounds: Bounds<Pixels>, opacity: f32, window: &mut Window) {
    if opacity <= 0. {
        return;
    }
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let (columns, rows) = (
        (width / GLOW_TILE).ceil() as usize,
        (height / GLOW_TILE).ceil() as usize,
    );
    let tile = size(px(width / columns as f32), px(height / rows as f32));
    let round = px(GLOW_RADIUS
        .min(width / columns as f32 / 2.)
        .min(height / rows as f32 / 2.));
    let middle = bounds.center();
    for row in 0..rows {
        for column in 0..columns {
            let at = Bounds::new(
                bounds.origin + point(tile.width * column as f32, tile.height * row as f32),
                tile,
            );
            let from_middle = at.center() - middle;
            let mut color = glow_color(f32::from(from_middle.x), f32::from(from_middle.y));
            color.a *= opacity;
            let corner = |is: bool| if is { round } else { px(0.) };
            let (top, bottom, left, right) = (row == 0, row + 1 == rows, column == 0, column + 1 == columns);
            let corners = Corners {
                top_left: corner(top && left),
                top_right: corner(top && right),
                bottom_right: corner(bottom && right),
                bottom_left: corner(bottom && left),
            };
            let shadow = BoxShadow {
                inset: false,
                color: color.into(),
                offset: point(px(0.), px(0.)),
                blur_radius: px(GLOW_BLUR),
                spread_radius: px(0.),
            };
            window.paint_drop_shadows(at, corners, &[shadow]);
        }
    }
}

/// The glow at `opacity`, as large as what holds it.
fn glow(opacity: f32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| paint_glow(bounds, opacity, window),
    )
    .size_full()
}

/// Where the glow is.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Shine {
    Still(f32),
    /// Pulsing since then.
    Pulsing(Instant),
    /// Fading out from there since then.
    Fading {
        from: f32,
        since: Instant,
    },
}

impl Shine {
    fn at(self, now: Instant) -> f32 {
        let secs = |since: Instant| now.saturating_duration_since(since).as_secs_f32();
        match self {
            Self::Still(opacity) => opacity,
            Self::Pulsing(since) => glow_at((secs(since) / GLOW_ROUND.as_secs_f32()).fract()),
            Self::Fading { from, since } => {
                let progress = (secs(since) / GLOW_FADE.duration.as_secs_f32()).min(1.);
                from * (1. - GLOW_FADE.ease.at(progress))
            }
        }
    }

    /// What the glow shows at `now`, as the agent works (`busy`) or not, from what it showed while the agent worked or
    /// not (`was`). First drawn, it rests where it is set and does not pulse (gasho-web's `initial={false}`).
    fn next(was: Option<(bool, Self)>, busy: bool, now: Instant) -> Self {
        match was {
            None => Self::Still(if busy { GLOW_REST } else { 0. }),
            Some((false, _)) if busy => Self::Pulsing(now),
            Some((true, shine)) if !busy => Self::Fading {
                from: shine.at(now),
                since: now,
            },
            Some((_, Self::Fading { since, .. })) if now.saturating_duration_since(since) >= GLOW_FADE.duration => {
                Self::Still(0.)
            }
            Some((_, shine)) => shine,
        }
    }
}

/// The glow round the message box while the agent works (`prompt-input.tsx`): it pulses, under the window's state, over
/// `layer`, its frames drawing that layer and not the window's state; and it fades out there once the agent stops.
/// Put it before the message box, in what holds the box.
pub(super) struct Glow {
    busy: bool,
    layer: Slots,
}

impl Glow {
    pub(super) fn new(busy: bool, layer: &Slots) -> Self {
        Self {
            busy,
            layer: layer.clone(),
        }
    }
}

impl Element for Glow {
    type RequestLayoutState = AnyElement;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some("composer-glow".into())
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
        let id = id.expect("the glow has an id");
        let busy = self.busy;
        let shine = window.with_element_state(id, |was: Option<(bool, Shine)>, _| {
            let shine = Shine::next(was, busy, now);
            (shine, (busy, shine))
        });
        let drawn = match shine {
            Shine::Pulsing(_) => Motion::new("composer-glow-pulse", Animation::new(GLOW_ROUND).repeat(), |delta| {
                glow(glow_at(delta)).into_any_element()
            })
            .over(&self.layer)
            .into_any_element(),
            Shine::Fading { .. } => {
                window.request_animation_frame();
                glow(shine.at(now)).into_any_element()
            }
            Shine::Still(opacity) => glow(opacity).into_any_element(),
        };
        let mut element = div()
            .absolute()
            .top(px(-GLOW_OUT))
            .bottom(px(-GLOW_OUT))
            .left(px(-GLOW_OUT))
            .right(px(-GLOW_OUT))
            .child(drawn)
            .into_any_element();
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
    use super::*;

    const MS: Duration = Duration::from_millis(1);

    #[test]
    fn the_arrow_goes_down_and_shrinks_as_the_square_grows_in() {
        assert_eq!(arrow_at(1.), (1., 1., 0.));
        assert_eq!(arrow_at(0.), (0., 0.4, 8.));
        assert_eq!(square_at(1.), (1., 1.));
        assert_eq!(square_at(0.), (0., 0.3));
        // Past where it is set, as the springs bounce, it is no more than opaque.
        assert_eq!(arrow_at(1.1).0, 1.);
        assert_eq!(square_at(-0.05).0, 0.);
    }

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn the_glow_pulses_from_35_to_70_percent_and_back_each_round_eased_as_a_whole() {
        assert!(near(glow_at(0.), 0.35) && near(glow_at(0.5), 0.7) && near(glow_at(1.), 0.35));
        // The browser eases the round, and goes through the keyframes evenly.
        let quarter = ease::FRAMER_EASE_IN_OUT.at(0.25);
        assert!(near(glow_at(0.25), 0.35 + 0.35 * 2. * quarter), "{}", glow_at(0.25));
        assert!(near(glow_at(0.25), glow_at(0.75)));
    }

    #[test]
    fn the_glow_is_blue_below_teal_on_the_left_orange_above_and_pink_on_the_right() {
        let is = |color: Rgba, want: u32| {
            let want = rgba(want);
            [color.r - want.r, color.g - want.g, color.b - want.b, color.a - want.a]
                .iter()
                .all(|d| d.abs() < 1e-3)
        };
        assert!(is(glow_color(0., 10.), 0x6d7cff55));
        assert!(is(glow_color(-10., 0.), 0x34d1bf55));
        assert!(is(glow_color(0., -10.), 0xffb44c44));
        assert!(is(glow_color(10., 0.), 0xff6b8b44));
        assert!(is(glow_color(-1e-9, 10.), 0x6d7cff55), "just left of the bottom");
    }

    #[test]
    fn colors_mix_as_a_css_transition_mixes_them() {
        // A white of 8% halfway to white is white of 54%: premultiplied, its color does not darken on the way.
        let half = mix(rgba(0xffffff14), rgb(0xffffff), 0.5);
        assert!(
            near(half.r, 1.) && near(half.a, (0x14 as f32 / 255. + 1.) / 2.),
            "{half:?}"
        );
        let ink = mix(rgb(0x737373), rgb(0x171717), 1.);
        assert!(near(ink.r, rgb(0x171717).r) && near(ink.a, 1.), "{ink:?}");
    }

    #[test]
    fn the_glow_pulses_once_its_session_works_and_fades_out_over_300ms_from_where_it_is_once_it_stops() {
        let start = Instant::now();
        assert_eq!(Shine::next(None, false, start), Shine::Still(0.));
        assert_eq!(
            Shine::next(None, true, start),
            Shine::Still(GLOW_REST),
            "first drawn, it does not pulse"
        );

        let pulsing = Shine::next(Some((false, Shine::Still(0.))), true, start);
        assert_eq!(pulsing, Shine::Pulsing(start));
        assert_eq!(Shine::next(Some((true, pulsing)), true, start + MS), pulsing);

        let stopped = start + GLOW_ROUND / 2;
        let fading = Shine::next(Some((true, pulsing)), false, stopped);
        assert!(
            matches!(fading, Shine::Fading { from, .. } if near(from, GLOW_HIGH)),
            "{fading:?}"
        );
        assert!(fading.at(stopped + GLOW_FADE.duration / 2) < GLOW_HIGH / 2.);
        assert_eq!(Shine::next(Some((false, fading)), false, stopped + MS), fading);
        assert_eq!(
            Shine::next(Some((false, fading)), false, stopped + GLOW_FADE.duration),
            Shine::Still(0.)
        );
    }
}
