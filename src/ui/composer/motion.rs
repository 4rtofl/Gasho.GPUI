//! How gasho-web's message box moves (`ui/prompt-input.tsx`), and the panels over it (`components/panel.tsx`).
//!
//! gpui scales no div. What gasho-web scales is drawn as a face (its background, border, corners and shadow) behind
//! what it holds: the face is drawn in from the sides by the part of its size the scale takes off, about the point
//! the scale keeps, and what it holds keeps its size, so that its text is not laid out again.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gasho_gpui::motion::{DurationSpring, Tween, ease};
use gpui::{
    Animation, AnimationExt as _, AnyElement, App, Bounds, Div, ElementId, ExternalPaths, FileDropEvent, FontWeight,
    GlobalElementId, Hsla, InspectorElementId, LayoutId, Pixels, RenderOnce, Rgba, Svg, Transformation, Window, div,
    percentage, prelude::*, px, relative, rgb, rgba, size,
};

use super::super::anim::{Motion, Timing, Way, presence};
use super::super::icons::icon;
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

impl IntoElement for DropTarget {
    type Element = Self;

    fn into_element(self) -> Self {
        self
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
        .text_color(rgb(0xe5e5e5))
        .child(icon("paperclip", 18., rgb(0xe5e5e5)))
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

/// The send button's face, as large as the button, at `look`: its arrow and the stop button's square in it.
pub(super) fn send_face(look: SendLook) -> Div {
    let bg = mix(mix(rgba(0xffffff14), rgb(0xffffff), look.lit), rgb(0xe5e5e5), look.hot);
    let ink = mix(rgb(NEUTRAL_500), rgb(0x171717), look.lit);
    let (arrow_opacity, arrow_scale, down) = arrow_at(look.arrow);
    let arrow_scale = arrow_scale * look.scale;
    let (square_opacity, square_scale) = square_at(look.square);
    let square_scale = square_scale * look.scale;
    scaled_face(div().bg(bg).overflow_hidden(), look.scale, Origin::Center, look.radius)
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
                    icon("arrow-up", 18., ink)
                        .with_transformation(Transformation::scale(size(arrow_scale, arrow_scale))),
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
}

/// How far the ring round the send button stands out from it, each side (`-inset-[3px]`).
pub(super) const RING_OUT: f32 = 3.;
/// The ring's color (`text-neutral-400`).
const RING_COLOR: u32 = 0xa3a3a3;
/// How long the ring takes to turn once (`{ duration: 1.1, ease: "linear" }`).
const RING_ROUND: Duration = Duration::from_millis(1100);

/// The ring round the send button while the agent works, at `opacity` and `scale` of its size, turned `turn` of a
/// turn.
pub(super) fn send_ring(opacity: f32, scale: f32, turn: f32) -> Svg {
    icon(
        "send-ring",
        40. + 2. * RING_OUT,
        Hsla::from(rgb(RING_COLOR)).opacity(opacity),
    )
    .with_transformation(Transformation::scale(size(scale, scale)).with_rotation(percentage(turn)))
}

/// The ring turning round the send button, at `opacity` and `scale`, and the button's face at `look` over it, as
/// gasho-web draws the button after the ring: laid out where the ring goes, for the window's layer to draw over the
/// message box.
pub(super) fn turning_ring(id: impl Into<ElementId>, (opacity, scale): (f32, f32), look: SendLook) -> Motion {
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
                    .child(send_face(look)),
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
