// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A bubble over what it tells of, with an arrow at it: the one of the 「i」 beside a title ([`super::info_tip`],
//! 4rtofl/Gasho.Epic#1754), and any other that is to look and move as it does. It is a child of what it tells of, over
//! which it is drawn, over the window ([`Bubble`] is laid out in no room of its own):
//!
//! ```ignore
//! div()
//!     .relative()
//!     .child(bubble("notice", shown, "送れませんでした。").max_width(380.))
//! ```
//!
//! It keeps within the window, and goes under what it tells of where there is no room over it. It comes 4px up as it
//! fades in, and goes as it came; with less motion, it is there or not. What it says is given while it goes too: `shown`
//! says that it does.

use std::cell::Cell;
use std::f32::consts::SQRT_2;
use std::rc::Rc;

use egpui::motion;
use gasho_gpui::motion::{Tween, ease};
use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Div, FontWeight, MouseDownEvent, PathBuilder, Pixels, RenderOnce,
    SharedString, Window, canvas, deferred, div, point, prelude::*, px, rgba,
};

use super::anim;
use super::dialogs::MENU_PRIORITY;
use super::theme::{RADIUS_MD, TwShadow, rgb};

/// `bg-[#121214]`.
pub(super) const GROUND: u32 = 0x121214;
/// `border-white/10`.
pub(super) const EDGE: u32 = 0xffffff1a;
/// The bubble's border: its arrow is placed from inside it.
const BORDER: f32 = 1.;
/// The gap between a bubble and what it tells of (the arrow's tip is in it).
pub(super) const GAP: f32 = 6.;
/// The room a bubble keeps from the window's edges.
const MARGIN: f32 = 8.;
/// How far the arrow keeps from the bubble's ends.
const ARROW_INSET: f32 = 10.;
/// How far a bubble is from its place as it starts to come, and once it has gone.
const RISE: f32 = 4.;
/// How it comes, and how it goes.
const COMES: Tween = Tween::new(160, ease::FRAMER_EASE_OUT);
const GOES: Tween = Tween::new(120, ease::FRAMER_EASE_IN);
/// As wide as a bubble is, if nothing else is said ([`Bubble::max_width`]).
const MAX_WIDTH: f32 = 380.;

/// What a press of the mouse outside a bubble does, told where what it tells of is.
type PressOutside = Box<dyn Fn(&MouseDownEvent, Bounds<Pixels>, &mut Window, &mut App)>;
/// What is done once what a bubble tells of is out of view.
type OutOfView = Box<dyn Fn(&mut App)>;

/// The bubble `id`, there while `shown`, that `says` something of the element it is a child of.
pub(super) fn bubble(id: impl Into<SharedString>, shown: bool, says: impl IntoElement) -> Bubble {
    Bubble {
        id: id.into(),
        shown,
        says: says.into_any_element(),
        max_width: MAX_WIDTH,
        lead: None,
        on_press_outside: None,
        on_out_of_view: None,
    }
}

/// [`bubble`].
#[derive(IntoElement)]
pub(super) struct Bubble {
    id: SharedString,
    shown: bool,
    says: AnyElement,
    max_width: f32,
    lead: Option<f32>,
    on_press_outside: Option<PressOutside>,
    on_out_of_view: Option<OutOfView>,
}

impl Bubble {
    /// At most `width` wide, and never wider than the window: what it says goes on in more lines.
    pub(super) fn max_width(mut self, width: f32) -> Self {
        self.max_width = width;
        self
    }

    /// Its arrow `lead` from its left where the window has the room, rather than at its middle.
    pub(super) fn lead(mut self, lead: f32) -> Self {
        self.lead = Some(lead);
        self
    }

    /// What a press outside it does while it shows, wherever that is; the press goes on to what is under it.
    pub(super) fn on_press_outside(
        mut self,
        f: impl Fn(&MouseDownEvent, Bounds<Pixels>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_press_outside = Some(Box::new(f));
        self
    }

    /// What is done once what it tells of is scrolled out of view, where it is not drawn.
    pub(super) fn on_out_of_view(mut self, f: impl Fn(&mut App) + 'static) -> Self {
        self.on_out_of_view = Some(Box::new(f));
        self
    }
}

impl RenderOnce for Bubble {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            shown,
            says,
            max_width,
            lead,
            on_press_outside,
            on_out_of_view,
        } = self;
        let holder = div().absolute().top_0().left_0().size_full();
        let Some(look) = coming(window, cx, SharedString::from(format!("bubble-{id}")), shown) else {
            return holder;
        };
        // Where what it tells of was laid out in the frame being drawn, while that is in view.
        let seen: Rc<Cell<Option<Bounds<Pixels>>>> = Rc::default();
        let read = canvas(
            {
                let seen = seen.clone();
                move |of, window, cx| {
                    let in_view = window.content_mask().bounds.contains(&of.center());
                    seen.set(in_view.then_some(of));
                    if let Some(gone) = on_out_of_view.filter(|_| shown && !in_view) {
                        cx.defer(move |cx| gone(cx));
                    }
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .size_full();
        let place_face = move |window: &mut Window, cx: &mut App| -> Option<AnyElement> {
            let of = seen.get()?;
            let room = super::touch::visible(window);
            let widest = max_width.min(f32::from(room.size.width) - 2. * MARGIN);
            let arrow = Rc::new(Cell::new(Arrow { at: 0., up: false }));
            let face = div()
                .debug_selector(move || id.to_string())
                .relative()
                .whitespace_normal()
                .max_w(px(widest))
                .rounded(px(RADIUS_MD))
                .border_1()
                .border_color(rgba(EDGE))
                .bg(rgb(GROUND))
                .px(px(12.))
                .py(px(6.))
                .text_size(px(12.))
                .line_height(px(16.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(0xffffff))
                .shadow(TwShadow::Xl.layers())
                .opacity(look.opacity)
                .when(shown, |b| b.occlude())
                .when_some(on_press_outside.filter(|_| shown), |b, outside| {
                    b.on_mouse_down_out(move |event, window, cx| outside(event, of, window, cx))
                })
                .child(says)
                .child(pointer(1., arrow.clone()));
            // In a box of its own, which takes the face's width: the face alone goes on in lines at its widest.
            let mut face = div().child(face).into_any_element();
            let laid = face.layout_as_root(AvailableSpace::min_size(), window, cx);
            let (width, height) = (f32::from(laid.width), f32::from(laid.height));
            let (left, at) = place(
                f32::from(of.center().x),
                lead.unwrap_or(width / 2.),
                width,
                f32::from(room.right()),
            );
            let over = f32::from(of.top()) - GAP - height;
            let up = over < f32::from(room.top()) + MARGIN;
            arrow.set(Arrow { at, up });
            // It comes from what it tells of.
            let top = if up {
                f32::from(of.bottom()) + GAP - look.away
            } else {
                over + look.away
            };
            face.prepaint_at(point(px(left), px(top)), window, cx);
            Some(face)
        };
        holder.child(read).child(
            deferred(
                canvas(
                    move |_, window, cx| place_face(window, cx),
                    |_, face, window, cx| {
                        if let Some(mut face) = face {
                            face.paint(window, cx);
                        }
                    },
                )
                .absolute(),
            )
            .with_priority(MENU_PRIORITY),
        )
    }
}

/// How a bubble looks on its way: how far it is from its place, towards what it tells of, and its opacity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Look {
    pub(super) away: f32,
    pub(super) opacity: f32,
}

impl Look {
    /// `progress` of the way from gone (0) to there (1).
    fn at(progress: f32) -> Self {
        Self {
            away: motion::lerp(RISE, 0., progress),
            opacity: progress.clamp(0., 1.),
        }
    }
}

/// How the bubble kept by `key` looks now, `shown` or on its way out; `None` once it is gone. A bubble laid out in the
/// flow of the screen, which [`bubble`] is not, comes and goes by it alike.
pub(super) fn coming(window: &mut Window, cx: &mut App, key: SharedString, shown: bool) -> Option<Look> {
    if anim::motion_reduced(cx) {
        return shown.then(|| Look::at(1.));
    }
    let tween = motion::Tween::from(if shown { COMES } else { GOES });
    motion::presence(window, cx, key, shown, tween).map(Look::at)
}

/// Where a bubble's arrow is: how far from its left, and whether it points up from its top, or down from its bottom.
#[derive(Clone, Copy)]
pub(super) struct Arrow {
    pub(super) at: f32,
    pub(super) up: bool,
}

/// The arrow (`absolute -top-1 h-2 w-2 -translate-x-1/2 rotate-45 border-t border-l border-white/10 bg-[#121214]`): an
/// 8px square turned 45°, at `k` of its size, its middle on the bubble's edge inside the border, and its two outer edges
/// bordered: drawn over the bubble's border, it points at what the bubble tells of.
pub(super) fn pointer(k: f32, arrow: Rc<Cell<Arrow>>) -> Div {
    let drawn = canvas(
        |_, _, _| {},
        move |inside, (), window, _| {
            let Arrow { at, up } = arrow.get();
            let x = f32::from(inside.left()) - BORDER + at;
            // `out`: which way it points.
            let (y, out) = if up {
                (f32::from(inside.top()), -1.)
            } else {
                (f32::from(inside.bottom()), 1.)
            };
            let half = 4. * SQRT_2 * k;
            let corner = |x: f32, y: f32| point(px(x), px(y));
            let mut fill = PathBuilder::fill();
            fill.move_to(corner(x, y - half));
            fill.line_to(corner(x + half, y));
            fill.line_to(corner(x, y + half));
            fill.line_to(corner(x - half, y));
            fill.close();
            if let Ok(path) = fill.build() {
                window.paint_path(path, rgb(GROUND));
            }
            // A border is drawn inside the edge: its middle is half its width in.
            let inset = BORDER / 2. * SQRT_2;
            let mut edge = PathBuilder::stroke(px(BORDER));
            edge.move_to(corner(x - half + inset, y));
            edge.line_to(corner(x, y + out * (half - inset)));
            edge.line_to(corner(x + half - inset, y));
            if let Ok(path) = edge.build() {
                window.paint_path(path, rgba(EDGE));
            }
        },
    )
    .size_full();
    // Without its insets, it would be laid out under the text, where it would be in the bubble's flow.
    div().absolute().top_0().left_0().size_full().child(drawn)
}

/// Where a bubble `width` wide goes across, for its arrow to be `lead` from its left at the point `x` of a window
/// `window` wide: its left, within the window [`MARGIN`] off its edges, and how far from it its arrow points,
/// [`ARROW_INSET`] at least from its ends.
pub(super) fn place(x: f32, lead: f32, width: f32, window: f32) -> (f32, f32) {
    let left = (x - lead).min(window - MARGIN - width).max(MARGIN);
    let at = (x - left).min(width - ARROW_INSET).max(ARROW_INSET);
    (left, at)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bubble_led_by_its_arrow_keeps_within_the_window() {
        // Room on its right: its arrow 22px from its left, at the point.
        assert_eq!(place(500., 22., 380., 1200.), (478., 22.));
        // By the right edge: 8px off it, the arrow still at the point.
        assert_eq!(place(1100., 22., 380., 1200.), (812., 288.));
        // By the left edge, alike.
        assert_eq!(place(20., 22., 380., 1200.), (8., 12.));
        // Nearer to an edge than the arrow goes: it keeps 10px from the bubble's end.
        assert_eq!(place(1195., 22., 380., 1200.), (812., 370.));
    }

    #[test]
    fn a_bubble_comes_4px_as_it_fades_in() {
        assert_eq!(Look::at(0.), Look { away: 4., opacity: 0. });
        assert_eq!(Look::at(0.5), Look { away: 2., opacity: 0.5 });
        assert_eq!(Look::at(1.), Look { away: 0., opacity: 1. });
    }
}
