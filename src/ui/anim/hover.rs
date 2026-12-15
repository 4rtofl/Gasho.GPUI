// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Colors that change as the pointer comes over an element and leaves it, as gasho-web's `transition-colors` changes
//! them: over 150ms by Tailwind's curve ([`Tween::TRANSITION`]), mixed in Oklab as Chromium mixes gasho-web's oklch
//! colors. gpui's `hover` changes them at once.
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

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gasho_gpui::motion::Tween;
use gpui::{
    AnyElement, App, Bounds, DispatchPhase, Element, ElementId, GlobalElementId, Hitbox, HitboxBehavior, Hsla,
    InspectorElementId, InteractiveElement, Interactivity, IntoElement, LayoutId, MouseMoveEvent, ParentElement,
    Pixels, Refineable, Rgba, SharedString, StatefulInteractiveElement, StyleRefinement, Styled, Window,
};

use super::Course;

/// The colors an element has at rest and under the pointer: each pair `(at rest, under the pointer)`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(in crate::ui) struct HoverColors {
    bg: Option<(Hsla, Hsla)>,
    text: Option<(Hsla, Hsla)>,
    border: Option<(Hsla, Hsla)>,
}

impl HoverColors {
    /// The background (`hover:bg-*`).
    pub(in crate::ui) fn bg(self, rest: impl Into<Hsla>, hovered: impl Into<Hsla>) -> Self {
        Self {
            bg: Some((rest.into(), hovered.into())),
            ..self
        }
    }

    /// The text's color (`hover:text-*`), which what it holds takes unless given its own.
    pub(in crate::ui) fn text(self, rest: impl Into<Hsla>, hovered: impl Into<Hsla>) -> Self {
        Self {
            text: Some((rest.into(), hovered.into())),
            ..self
        }
    }

    /// The border's color (`hover:border-*`).
    pub(in crate::ui) fn border(self, rest: impl Into<Hsla>, hovered: impl Into<Hsla>) -> Self {
        Self {
            border: Some((rest.into(), hovered.into())),
            ..self
        }
    }

    /// Whether any of them changes under the pointer.
    fn change(&self) -> bool {
        [self.bg, self.text, self.border]
            .into_iter()
            .flatten()
            .any(|(rest, hovered)| rest != hovered)
    }

    /// Sets `style`'s colors `along` of the way from rest to under the pointer.
    fn put(&self, style: &mut StyleRefinement, along: f32) {
        let at = |(rest, hovered): (Hsla, Hsla)| mix_oklab(rest, hovered, along);
        if let Some(bg) = self.bg {
            style.background = Some(at(bg).into());
        }
        if let Some(text) = self.text {
            style.text.color = Some(at(text));
        }
        if let Some(border) = self.border {
            style.border_color = Some(at(border));
        }
    }
}

/// What an element holds, drawn `along` of the way from rest to under the pointer.
type DrawAlong<E> = Box<dyn FnOnce(E, f32) -> E>;

/// An element whose colors change as the pointer comes over it and leaves it ([`HoverColorsExt::hover_colors`]), or
/// what it holds ([`HoverColorsExt::hover_along`]).
pub(in crate::ui) struct Hovered<E> {
    /// The element's own id, under which it keeps where its colors are.
    id: Option<ElementId>,
    element: Option<E>,
    colors: HoverColors,
    draw: Option<DrawAlong<E>>,
    /// Whether it was given `draw`, which is taken as it is laid out.
    draws: bool,
    tween: Tween,
    /// The style it takes at once under the pointer ([`HoverColorsExt::hover_now`]).
    now: Option<Box<StyleRefinement>>,
    /// The group whose members it lights under the pointer ([`HoverColorsExt::hover_group`]).
    group: Option<SharedString>,
}

/// gpui's `hover`, with the colors changing over time.
pub(in crate::ui) trait HoverColorsExt: Element + Styled + Sized {
    /// The element with `colors` at rest, moving to theirs under the pointer and back over Tailwind's
    /// `transition-colors`. It keeps where they are under its id.
    fn hover_colors(self, colors: HoverColors) -> Hovered<Self> {
        Hovered {
            id: Element::id(&self),
            element: Some(self),
            colors,
            draw: None,
            draws: false,
            tween: Tween::TRANSITION,
            now: None,
            group: None,
        }
    }

    /// gpui's `hover`: the element takes `f`'s style at once under the pointer, and leaves it at once. It keeps under
    /// its id whether the pointer is over it.
    fn hover_now(self, f: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Hovered<Self> {
        self.hover_colors(HoverColors::default()).hover_now(f)
    }

    /// gpui's `group`: the members of `group` it holds ([`GroupHoverExt::group_hover_now`]) take their style while
    /// the pointer is over it. It keeps under its id whether the pointer is over it.
    fn hover_group(self, group: impl Into<SharedString>) -> Hovered<Self> {
        self.hover_colors(HoverColors::default()).hover_group(group)
    }

    /// The element as `draw` draws it, `along` of the way from rest (0) to under the pointer (1): what it holds
    /// changes as Tailwind's `group-hover:` changes it over `transition-colors`. It keeps where it is under its id.
    fn hover_along(self, draw: impl FnOnce(Self, f32) -> Self + 'static) -> Hovered<Self> {
        Hovered {
            draw: Some(Box::new(draw)),
            draws: true,
            ..self.hover_colors(HoverColors::default())
        }
    }
}

impl<E: StatefulInteractiveElement + Element + Styled> HoverColorsExt for E {}

impl<E> Hovered<E> {
    /// Whether anything of it moves as the pointer comes and goes.
    fn moves(&self) -> bool {
        self.draws || self.colors.change()
    }

    /// Whether anything of it, or of what it holds, changes under the pointer.
    fn change(&self) -> bool {
        self.moves() || self.now.is_some() || self.group.is_some()
    }

    /// As [`HoverColorsExt::hover_now`], along with its colors.
    pub(in crate::ui) fn hover_now(mut self, f: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Self {
        self.now = Some(Box::new(f(StyleRefinement::default())));
        self
    }

    /// As [`HoverColorsExt::hover_group`], along with its colors.
    pub(in crate::ui) fn hover_group(mut self, group: impl Into<SharedString>) -> Self {
        self.group = Some(group.into());
        self
    }

    /// Changing over `millis` (`duration-200` and its like) in place of Tailwind's 150ms.
    pub(in crate::ui) fn lasting(mut self, millis: u64) -> Self {
        self.tween = self.tween.lasting(millis);
        self
    }

    fn element(&mut self) -> &mut E {
        self.element
            .as_mut()
            .expect("an element is built before it is laid out")
    }
}

impl<E: Styled> Styled for Hovered<E> {
    fn style(&mut self) -> &mut StyleRefinement {
        self.element().style()
    }
}

impl<E: InteractiveElement> InteractiveElement for Hovered<E> {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.element().interactivity()
    }
}

impl<E: StatefulInteractiveElement> StatefulInteractiveElement for Hovered<E> {}

impl<E: ParentElement> ParentElement for Hovered<E> {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.element().extend(elements);
    }
}

/// Whether the pointer is over the element, as its last frame found, and where its colors are going.
struct HoverState {
    hovered: Rc<Cell<bool>>,
    course: Course,
}

impl Default for HoverState {
    fn default() -> Self {
        Self {
            hovered: Rc::default(),
            course: Course::at(0.),
        }
    }
}

impl<E: Element + Styled + 'static> Element for Hovered<E> {
    type RequestLayoutState = (AnyElement, Rc<Cell<bool>>);
    type PrepaintState = Hitbox;

    fn id(&self) -> Option<ElementId> {
        self.id.clone()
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
        let now = cx.background_executor().now();
        let id = id.expect("an element with hover colors has an id");
        let tween = self.tween;
        let (along, moving, hovered) = window.with_element_state(id, |state: Option<HoverState>, _| {
            let mut state = state.unwrap_or_default();
            let to = if state.hovered.get() { 1. } else { 0. };
            state.course.set(to, tween, now);
            let drawn = (state.course.value(now), state.course.moving(now), state.hovered.clone());
            (drawn, state)
        });
        if moving && self.moves() {
            #[cfg(test)]
            frames::count(window.current_view());
            window.request_animation_frame();
        }
        let mut element = self.element.take().expect("an element is laid out once");
        if let Some(draw) = self.draw.take() {
            element = draw(element, along);
        }
        self.colors.put(element.style(), along);
        // Not while something is dragged, as gpui's `hover` and `group_hover`.
        let lit = hovered.get() && !cx.has_active_drag();
        #[cfg(test)]
        if let Some(id) = &self.id {
            seen::lay(id, lit);
        }
        if lit && let Some(now) = &self.now {
            element.style().refine(now);
        }
        let mut element = element.into_any_element();
        let layout = groups::within(self.group.clone(), lit, || element.request_layout(window, cx));
        (layout, (element, hovered))
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        (element, _): &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Hitbox {
        #[cfg(test)]
        if let Some(id) = &self.id {
            seen::place(id, bounds);
        }
        element.prepaint(window, cx);
        // Over what it holds, as `:hover` is on an element while the pointer is over anything in it, though what
        // holds the pointer back (`occlude`) is; under what is drawn after it.
        window.insert_hitbox(bounds, HitboxBehavior::Normal)
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (element, hovered): &mut Self::RequestLayoutState,
        hitbox: &mut Hitbox,
        window: &mut Window,
        cx: &mut App,
    ) {
        element.paint(window, cx);
        if !self.change() {
            return;
        }
        let view = window.current_view();
        if window.last_input_was_keyboard() {
            // From a key's press until the pointer moves, gpui's `is_hovered` finds nothing under the pointer. What is
            // under it whatever the keys did, gpui finds in a frame drawn: in this one, once it is, as gpui's
            // `on_hover` does.
            let (hitbox, hovered) = (hitbox.clone(), hovered.clone());
            window.defer(cx, move |window, cx| {
                if hitbox.is_hovered_at(window.mouse_position(), window) != hovered.get() {
                    hovered.set(!hovered.get());
                    cx.notify(view);
                }
            });
        } else if hitbox.is_hovered(window) != hovered.get() {
            // Drawn under the pointer, or away from it, without the pointer moving.
            hovered.set(!hovered.get());
            window.request_animation_frame();
        }
        let (hitbox, hovered) = (hitbox.clone(), hovered.clone());
        window.on_mouse_event(move |_: &MouseMoveEvent, phase, window, cx| {
            if phase == DispatchPhase::Capture && hitbox.is_hovered(window) != hovered.get() {
                hovered.set(!hovered.get());
                cx.notify(view);
            }
        });
    }
}

/// An element that takes a style at once while the pointer is over the element of its group it is in
/// ([`GroupHoverExt::group_hover_now`]).
pub(in crate::ui) struct GroupLit<E> {
    element: Option<E>,
    group: SharedString,
    style: Box<StyleRefinement>,
}

/// gpui's `group_hover`, which keeps the style while keys are pressed.
pub(in crate::ui) trait GroupHoverExt: Element + Styled + Sized {
    /// The element with `f`'s style while the pointer is over the element it is in that names `group`
    /// ([`HoverColorsExt::hover_group`]), as gpui's `group_hover`.
    fn group_hover_now(
        self,
        group: impl Into<SharedString>,
        f: impl FnOnce(StyleRefinement) -> StyleRefinement,
    ) -> GroupLit<Self> {
        GroupLit {
            element: Some(self),
            group: group.into(),
            style: Box::new(f(StyleRefinement::default())),
        }
    }
}

impl<E: Element + Styled> GroupHoverExt for E {}

impl<E> GroupLit<E> {
    /// What it holds, as `f` changes it.
    pub(in crate::ui) fn map_element(mut self, f: impl FnOnce(E) -> E) -> Self {
        self.element = self.element.map(f);
        self
    }

    fn element(&mut self) -> &mut E {
        self.element
            .as_mut()
            .expect("an element is built before it is laid out")
    }
}

impl<E: Styled> Styled for GroupLit<E> {
    fn style(&mut self) -> &mut StyleRefinement {
        self.element().style()
    }
}

impl<E: InteractiveElement> InteractiveElement for GroupLit<E> {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.element().interactivity()
    }
}

impl<E: StatefulInteractiveElement> StatefulInteractiveElement for GroupLit<E> {}

impl<E: ParentElement> ParentElement for GroupLit<E> {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.element().extend(elements);
    }
}

impl<E: Element + Styled + 'static> Element for GroupLit<E> {
    type RequestLayoutState = AnyElement;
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
    ) -> (LayoutId, AnyElement) {
        let mut element = self.element.take().expect("an element is laid out once");
        if groups::lit(&self.group) {
            element.style().refine(&self.style);
        }
        let mut element = element.into_any_element();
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

/// The groups the element being laid out is in, innermost last, each with whether the pointer is over it: what an
/// element of a group lays out is laid out within it.
mod groups {
    use super::*;

    thread_local! {
        static GROUPS: RefCell<Vec<(SharedString, bool)>> = const { RefCell::new(Vec::new()) };
    }

    /// `lay_out`, within `group` (if any), which the pointer is over if `lit`.
    pub(super) fn within<R>(group: Option<SharedString>, lit: bool, lay_out: impl FnOnce() -> R) -> R {
        let Some(group) = group else {
            return lay_out();
        };
        GROUPS.with_borrow_mut(|groups| groups.push((group, lit)));
        let laid_out = lay_out();
        GROUPS.with_borrow_mut(|groups| groups.pop());
        laid_out
    }

    /// Whether the pointer is over the innermost element named `group` that the element being laid out is in.
    pub(super) fn lit(group: &SharedString) -> bool {
        GROUPS.with_borrow(|groups| {
            groups
                .iter()
                .rev()
                .find(|(name, _)| name == group)
                .is_some_and(|&(_, lit)| lit)
        })
    }
}

/// The color `along` of the way from `from` to `to`, as CSS Color 4 mixes colors that are not legacy sRGB ones in a
/// transition: in Oklab, with premultiplied alpha.
pub(in crate::ui) fn mix_oklab(from: Hsla, to: Hsla, along: f32) -> Hsla {
    if along <= 0. {
        return from;
    }
    if along >= 1. {
        return to;
    }
    let (from, to) = (oklab(from), oklab(to));
    let alpha = from[3] + (to[3] - from[3]) * along;
    if alpha <= 0. {
        return Hsla::transparent_black();
    }
    let channel = |i: usize| (from[i] * from[3] + (to[i] * to[3] - from[i] * from[3]) * along) / alpha;
    srgb([channel(0), channel(1), channel(2), alpha])
}

/// `color` in Oklab, with its alpha: `[L, a, b, alpha]`.
fn oklab(color: Hsla) -> [f32; 4] {
    let Rgba { r, g, b, a: alpha } = color.to_rgb();
    let [r, g, b] = [r, g, b].map(|c| to_linear(f64::from(c)));
    let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b).cbrt();
    let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
    let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
    let [lightness, a, b] = [
        0.210_454_255_3 * l + 0.793_617_785 * m - 0.004_072_046_8 * s,
        1.977_998_495_1 * l - 2.428_592_205 * m + 0.450_593_709_9 * s,
        0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766 * s,
    ]
    .map(|c| c as f32);
    [lightness, a, b, alpha]
}

/// The sRGB color of `[L, a, b, alpha]` in Oklab.
fn srgb([lightness, a, b, alpha]: [f32; 4]) -> Hsla {
    let [lightness, a, b] = [lightness, a, b].map(f64::from);
    let l = (lightness + 0.396_337_777_4 * a + 0.215_803_757_3 * b).powi(3);
    let m = (lightness - 0.105_561_345_8 * a - 0.063_854_172_8 * b).powi(3);
    let s = (lightness - 0.089_484_177_5 * a - 1.291_485_548 * b).powi(3);
    let [r, g, b] = [
        4.076_741_662_1 * l - 3.307_711_591_3 * m + 0.230_969_929_2 * s,
        -1.268_438_004_6 * l + 2.609_757_401_1 * m - 0.341_319_396_5 * s,
        -0.004_196_086_3 * l - 0.703_418_614_7 * m + 1.707_614_701 * s,
    ]
    .map(|c| from_linear(c).clamp(0., 1.) as f32);
    Rgba { r, g, b, a: alpha }.into()
}

fn to_linear(c: f64) -> f64 {
    if c <= 0.040_45 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn from_linear(c: f64) -> f64 {
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1. / 2.4) - 0.055
    }
}

/// Whether each element with hover parts was lit as it was last laid out, and where it was placed, by its id: what the
/// tests see of its colors, and where they put the pointer over it.
#[cfg(test)]
pub(in crate::ui) mod seen {
    use std::cell::RefCell;
    use std::collections::HashMap;

    use gpui::{Bounds, ElementId, Pixels};

    thread_local! {
        static SEEN: RefCell<HashMap<String, (bool, Bounds<Pixels>)>> = RefCell::default();
    }

    pub(super) fn lay(id: &ElementId, lit: bool) {
        SEEN.with_borrow_mut(|seen| seen.entry(id.to_string()).or_default().0 = lit);
    }

    pub(super) fn place(id: &ElementId, bounds: Bounds<Pixels>) {
        SEEN.with_borrow_mut(|seen| seen.entry(id.to_string()).or_default().1 = bounds);
    }

    /// Whether the element of `id` was lit, and where it was.
    pub(in crate::ui) fn get(id: &str) -> Option<(bool, Bounds<Pixels>)> {
        SEEN.with_borrow(|seen| seen.get(id).copied())
    }
}

/// How many frames each view was asked to draw for colors moving: the tests' measure of what a hover costs.
#[cfg(test)]
pub(in crate::ui) mod frames {
    use std::cell::RefCell;
    use std::collections::HashMap;

    use gpui::EntityId;

    thread_local! {
        static TIMES: RefCell<HashMap<EntityId, usize>> = RefCell::default();
    }

    pub(super) fn count(view: EntityId) {
        TIMES.with_borrow_mut(|times| *times.entry(view).or_default() += 1);
    }

    pub(in crate::ui) fn times(view: EntityId) -> usize {
        TIMES.with_borrow(|times| times.get(&view).copied().unwrap_or(0))
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use gpui::{
        AppContext, Context, Empty, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext, div, point, px,
        rgb, rgba,
    };

    use super::*;
    use crate::ui::theme::{CARD, FOREGROUND, MUTED_FG, SECONDARY};

    #[test]
    fn colors_are_mixed_halfway_in_oklab_and_a_color_comes_out_of_transparent_by_its_alpha_alone() {
        // gasho-web's card (oklch 0.205) to its secondary (oklch 0.269): halfway is oklch 0.237, which sRGB's halfway
        // is not.
        let (card, hover) = (Hsla::from(CARD()), Hsla::from(SECONDARY()));
        let half = mix_oklab(card, hover, 0.5);
        let lightness = |color: Hsla| oklab(color)[0];
        let want = (lightness(card) + lightness(hover)) / 2.;
        assert!((lightness(half) - want).abs() < 1e-4, "{half:?}");
        assert!((want - 0.237).abs() < 1e-3, "{want}");
        assert_ne!(half.to_rgb(), mix_srgb(card, hover, 0.5).to_rgb());
        assert_eq!(mix_oklab(card, hover, 0.), card);
        assert_eq!(mix_oklab(card, hover, 1.), hover);

        // `hover:bg-white/10` from nothing: white all along, at 10% of the way's alpha.
        let white = Hsla::from(rgba(0xffffff1a));
        let quarter = mix_oklab(Hsla::transparent_black(), white, 0.25).to_rgb();
        assert!((quarter.r - 1.).abs() < 1e-4 && (quarter.g - 1.).abs() < 1e-4 && (quarter.b - 1.).abs() < 1e-4);
        assert!((quarter.a - white.a * 0.25).abs() < 1e-6, "{quarter:?}");
    }

    fn mix_srgb(from: Hsla, to: Hsla, along: f32) -> Hsla {
        let (from, to) = (from.to_rgb(), to.to_rgb());
        let at = |a: f32, b: f32| a + (b - a) * along;
        Rgba {
            r: at(from.r, to.r),
            g: at(from.g, to.g),
            b: at(from.b, to.b),
            a: at(from.a, to.a),
        }
        .into()
    }

    #[test]
    fn the_colors_set_are_those_along_the_way_and_the_rest_are_left() {
        let colors = HoverColors::default()
            .bg(CARD(), SECONDARY())
            .border(rgba(0xffffff1a), rgba(0xffffff38));
        let mut style = StyleRefinement::default();
        colors.put(&mut style, 0.3);
        assert_eq!(
            style.background,
            Some(mix_oklab(CARD().into(), SECONDARY().into(), 0.3).into())
        );
        assert_eq!(
            style.border_color,
            Some(mix_oklab(rgba(0xffffff1a).into(), rgba(0xffffff38).into(), 0.3))
        );
        assert_eq!(style.text.color, None, "its text keeps the color it was given");
        assert!(colors.change());

        let mut style = StyleRefinement::default();
        HoverColors::default()
            .text(MUTED_FG(), FOREGROUND())
            .put(&mut style, 1.);
        assert_eq!(style.text.color, Some(FOREGROUND().into()));
        assert!(!HoverColors::default().bg(rgb(0x262626), rgb(0x262626)).change());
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
                    .lasting(self.millis),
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
        let tile = div().id("tile").hover_along(|tile, _| tile);
        assert_eq!(tile.tween, Tween::TRANSITION, "Tailwind's `transition-colors`");
        assert_eq!(
            tile.lasting(200).tween,
            Tween::TRANSITION.lasting(200),
            "`duration-200`"
        );
    }

    /// A box that widens at once under the pointer, a group whose member widens under it, both of which `away`
    /// moves from where they are, and a handle to drag.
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
                .child(
                    div()
                        .id("handle")
                        .debug_selector(|| "handle".into())
                        .size(px(80.))
                        .on_drag((), |_, _, _, cx| cx.new(|_| Empty)),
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

    #[gpui::test]
    fn nothing_lights_at_once_while_something_is_dragged_as_with_gpui_s_hover(app: &mut TestAppContext) {
        let (_, cx) = app.add_window_view(|_, _| Keys { away: false });
        let handle = cx.debug_bounds("handle").expect("drawn").center();
        let over = cx.debug_bounds("box").expect("drawn").center();
        cx.simulate_mouse_down(handle, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(handle + point(px(10.), px(0.)), MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(over, MouseButton::Left, Modifiers::none());
        settle(cx);
        assert!(cx.update(|_, cx| cx.has_active_drag()));
        assert_eq!(width(cx, "box"), px(80.), "not lit while dragged over");
        cx.simulate_mouse_up(over, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(over + point(px(1.), px(0.)), None, Modifiers::none());
        settle(cx);
        assert_eq!(width(cx, "box"), px(120.), "lit once dropped");
    }
}
