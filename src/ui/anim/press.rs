// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What gasho-web shrinks while it is pressed: `active:scale-[…]` over Tailwind's `transition` (150ms), and
//! framer-motion's `whileTap={{ scale }}` over a spring ([`PressExt::press`]).
//!
//! gpui scales no div. A pressed element's face, its background, border and shadow, is taken off it and drawn at the
//! scale about the element's middle, under what it holds; an icon it holds in [`pressed_icon`] is drawn at the scale.
//! Its text keeps its size: gpui would have to lay it out again, which a transform does not do. Where it is laid out
//! does not change, as with a transform.
//!
//! It is pressed from the left button's press on it until the button is let go anywhere, as Chromium keeps `:active` on
//! a button the pointer has left while the button is held.
//!
//! ```ignore
//! div().id("copy").size(px(32.)).rounded(px(RADIUS_LG)).press(0.94, Tween::TRANSITION).hover_now(…)
//!     .child(pressed_icon(icon("copy", 15., color)))
//! ```
//!
//! Put `press` before what changes the element's colors under the pointer (`hover_now`, `hover_along`), for the face
//! drawn at the scale to take them.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui::{
    AbsoluteLength, AnyElement, App, Bounds, BoxShadow, DispatchPhase, Element, ElementId, GlobalElementId, Hitbox,
    HitboxBehavior, InspectorElementId, InteractiveElement, Interactivity, IntoElement, LayoutId, MouseButton,
    MouseDownEvent, MouseUpEvent, ParentElement, Pixels, Refineable, StatefulInteractiveElement, Style,
    StyleRefinement, Styled, Svg, Transformation, Window, size,
};

use super::{Course, Timing};

/// An element drawn at a smaller scale while it is pressed ([`PressExt::press`]).
pub(in crate::ui) struct Pressed<E> {
    /// The element's own id, under which it keeps whether it is pressed and where its scale is.
    id: Option<ElementId>,
    element: Option<E>,
    /// Its scale while pressed.
    scale: f32,
    timing: Timing,
}

pub(in crate::ui) trait PressExt: Element + Styled + Sized {
    /// The element, drawn at `scale` of its size while it is pressed and back at its own once let go, moving there by
    /// `timing`: a [`gasho_gpui::motion::Tween`] for `active:scale-[…]`, a spring for `whileTap`. It keeps under its
    /// id whether it is pressed.
    fn press(self, scale: f32, timing: impl Into<Timing>) -> Pressed<Self> {
        Pressed {
            id: Element::id(&self),
            element: Some(self),
            scale,
            timing: timing.into(),
        }
    }
}

// Not on what changes its colors under the pointer (`Hovered`): its colors would come on after the face is taken off.
impl PressExt for gpui::Stateful<gpui::Div> {}

impl<E> Pressed<E> {
    fn element(&mut self) -> &mut E {
        self.element
            .as_mut()
            .expect("an element is built before it is laid out")
    }
}

impl<E: Styled> Styled for Pressed<E> {
    fn style(&mut self) -> &mut StyleRefinement {
        self.element().style()
    }
}

impl<E: InteractiveElement> InteractiveElement for Pressed<E> {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.element().interactivity()
    }
}

impl<E: StatefulInteractiveElement> StatefulInteractiveElement for Pressed<E> {}

impl<E: ParentElement> ParentElement for Pressed<E> {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.element().extend(elements);
    }
}

/// Whether the element is pressed, as the mouse last had it, and where its scale is going.
struct PressState {
    pressed: Rc<Cell<bool>>,
    course: Course,
}

/// What [`Pressed`] keeps from its layout to its paint.
pub(in crate::ui) struct Laid {
    element: AnyElement,
    pressed: Rc<Cell<bool>>,
    scale: f32,
    /// The element's face, taken off it, and its own opacity, which the face is drawn at.
    face: StyleRefinement,
    opacity: f32,
}

impl<E: Element + Styled + 'static> Element for Pressed<E> {
    type RequestLayoutState = Laid;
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
    ) -> (LayoutId, Laid) {
        let now = cx.background_executor().now();
        let id = id.expect("a pressed element has an id");
        let (to, timing) = (self.scale, self.timing);
        let (scale, moving, pressed) = window.with_element_state(id, |state: Option<PressState>, _| {
            let mut state = state.unwrap_or_else(|| PressState {
                pressed: Rc::default(),
                course: Course::at(1.),
            });
            state.course.set(if state.pressed.get() { to } else { 1. }, timing, now);
            let drawn = (state.course.value(now), state.course.moving(now), state.pressed.clone());
            (drawn, state)
        });
        if moving {
            window.request_animation_frame();
        }
        let mut element = self.element.take().expect("an element is laid out once");
        let style = element.style();
        // Its borders' widths stay where they are laid out, unpainted.
        let face = StyleRefinement {
            background: style.background.take(),
            border_color: style.border_color.take(),
            box_shadow: style.box_shadow.take(),
            corner_radii: style.corner_radii.clone(),
            border_widths: style.border_widths.clone(),
            border_style: style.border_style,
            ..StyleRefinement::default()
        };
        let opacity = style.opacity.unwrap_or(1.);
        let mut element = element.into_any_element();
        let layout = scales::within(scale, || element.request_layout(window, cx));
        (
            layout,
            Laid {
                element,
                pressed,
                scale,
                face,
                opacity,
            },
        )
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        laid: &mut Laid,
        window: &mut Window,
        cx: &mut App,
    ) -> Hitbox {
        laid.element.prepaint(window, cx);
        window.insert_hitbox(bounds, HitboxBehavior::Normal)
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        laid: &mut Laid,
        hitbox: &mut Hitbox,
        window: &mut Window,
        cx: &mut App,
    ) {
        let face = face_at(&laid.face, bounds, laid.scale, laid.opacity, window.rem_size());
        #[cfg(test)]
        if let Some(id) = &self.id {
            seen::paint(
                id,
                face.1,
                laid.scale,
                face.0.background.as_ref().and_then(|fill| fill.color()),
            );
        }
        face.0.paint(face.1, window, cx, |_, _| {});
        laid.element.paint(window, cx);
        let view = window.current_view();
        let (hitbox, pressed) = (hitbox.clone(), laid.pressed.clone());
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
            // Before what it holds takes the press, as `:active` is on an element whatever in it is pressed.
            if phase == DispatchPhase::Capture
                && event.button == MouseButton::Left
                && hitbox.is_hovered(window)
                && !pressed.get()
            {
                pressed.set(true);
                cx.notify(view);
            }
        });
        let pressed = laid.pressed.clone();
        window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
            if phase == DispatchPhase::Capture && event.button == MouseButton::Left && pressed.get() {
                pressed.set(false);
                cx.notify(view);
            }
        });
    }
}

/// The face `face` of an element laid out at `bounds`, as drawn at `scale` about its middle and at `opacity`: its style,
/// and where it is drawn. A transform scales the corners and the shadows with it.
fn face_at(
    face: &StyleRefinement,
    bounds: Bounds<Pixels>,
    scale: f32,
    opacity: f32,
    rem: Pixels,
) -> (Style, Bounds<Pixels>) {
    let mut style = Style::default();
    style.refine(face);
    let length = |length: AbsoluteLength| AbsoluteLength::Pixels(length.to_pixels(rem) * scale);
    style.corner_radii = style.corner_radii.map(|&radius| length(radius));
    style.background = style
        .background
        .map(|fill| fill.color().map_or(fill, |color| color.opacity(opacity).into()));
    style.border_color = style.border_color.map(|color| color.opacity(opacity));
    style.box_shadow = style
        .box_shadow
        .iter()
        .map(|shadow| BoxShadow {
            color: shadow.color.opacity(opacity),
            offset: shadow.offset * scale,
            blur_radius: shadow.blur_radius * scale,
            spread_radius: shadow.spread_radius * scale,
            inset: shadow.inset,
        })
        .collect();
    let drawn = size(bounds.size.width * scale, bounds.size.height * scale);
    let at = bounds.center() - gpui::point(drawn.width / 2., drawn.height / 2.);
    (style, Bounds::new(at, drawn))
}

/// `icon`, drawn at the scale of the pressed element it is in ([`PressExt::press`]).
pub(in crate::ui) fn pressed_icon(icon: Svg) -> PressedIcon {
    PressedIcon { icon: Some(icon) }
}

/// An icon drawn at the scale of the pressed element it is in ([`pressed_icon`]).
pub(in crate::ui) struct PressedIcon {
    icon: Option<Svg>,
}

impl Element for PressedIcon {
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
        let scale = scales::innermost();
        #[cfg(test)]
        seen::icon(scale);
        let icon = self.icon.take().expect("an icon is laid out once");
        let mut icon = icon
            .with_transformation(Transformation::scale(size(scale, scale)))
            .into_any_element();
        (icon.request_layout(window, cx), icon)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        icon: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        icon.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        icon: &mut AnyElement,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        icon.paint(window, cx);
    }
}

/// The scales of the pressed elements the element being laid out is in, innermost last.
mod scales {
    use super::*;

    thread_local! {
        static SCALES: RefCell<Vec<f32>> = const { RefCell::new(Vec::new()) };
    }

    /// `lay_out`, within a pressed element drawn at `scale`.
    pub(super) fn within<R>(scale: f32, lay_out: impl FnOnce() -> R) -> R {
        SCALES.with_borrow_mut(|scales| scales.push(scale));
        let laid_out = lay_out();
        SCALES.with_borrow_mut(|scales| scales.pop());
        laid_out
    }

    /// The scale of the innermost pressed element the element being laid out is in; 1 in none.
    pub(super) fn innermost() -> f32 {
        SCALES.with_borrow(|scales| scales.last().copied().unwrap_or(1.))
    }
}

/// Where each pressed element's face was last drawn, and at what scale, by its id: what the tests see of it.
#[cfg(test)]
pub(in crate::ui) mod seen {
    use std::cell::RefCell;
    use std::collections::HashMap;

    use gpui::{Background, Bounds, ElementId, Pixels};

    /// Where a face was drawn, at what scale, and in what color.
    pub(in crate::ui) type Face = (Bounds<Pixels>, f32, Option<Background>);

    thread_local! {
        static SEEN: RefCell<HashMap<String, Face>> = RefCell::default();
        static ICON: RefCell<Option<f32>> = const { RefCell::new(None) };
    }

    pub(super) fn paint(id: &ElementId, face: Bounds<Pixels>, scale: f32, color: Option<Background>) {
        SEEN.with_borrow_mut(|seen| seen.insert(id.to_string(), (face, scale, color)));
    }

    pub(super) fn icon(scale: f32) {
        ICON.set(Some(scale));
    }

    /// Where the face of the pressed element of `id` was last drawn, at what scale, and in what color.
    pub(in crate::ui) fn get(id: &str) -> Option<Face> {
        SEEN.with_borrow(|seen| seen.get(id).copied())
    }

    /// The scale the last icon in a pressed element was laid out at.
    pub(in crate::ui) fn icon_scale() -> Option<f32> {
        ICON.with_borrow(|icon| *icon)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use gasho_gpui::motion::Tween;
    use gpui::{
        Background, Context, EntityId, Modifiers, Render, TestAppContext, VisualTestContext, div, point, prelude::*,
        px, rgb,
    };

    use super::super::HoverColorsExt;
    use super::*;
    use crate::ui::icons::icon;

    /// A button 40 by 20 at (40, 40), lit under the pointer, which shrinks to 90% while pressed; at half its opacity
    /// where `faded`.
    struct Button {
        faded: bool,
    }

    impl Render for Button {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size_full().p_10().child(
                div()
                    .id("button")
                    .debug_selector(|| "button".into())
                    .w(px(40.))
                    .h(px(20.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(rgb(0x404040))
                    .bg(rgb(0x262626))
                    .when(self.faded, |b| b.opacity(0.5))
                    .press(0.9, Tween::TRANSITION)
                    .hover_now(|b| b.bg(rgb(0x404040)))
                    .child(pressed_icon(icon("x", 10., rgb(0xffffff)))),
            )
        }
    }

    fn redraw(view: EntityId, cx: &mut VisualTestContext, after: u64) {
        cx.executor().advance_clock(Duration::from_millis(after));
        cx.update(|_, cx| cx.notify(view));
    }

    fn face(cx: &mut VisualTestContext) -> (Bounds<Pixels>, f32, Option<Background>) {
        cx.update(|_, _| {});
        seen::get("button").expect("its face is drawn")
    }

    #[test]
    fn pressed_it_shrinks_about_its_middle_over_150ms_held_off_it_it_stays_so_and_let_go_it_grows_back() {
        let mut app = TestAppContext::single();
        let (view, cx) = app.add_window_view(|_, _| Button { faded: false });
        let view = view.entity_id();
        let laid = cx.debug_bounds("button").expect("drawn");
        assert_eq!(laid, Bounds::new(point(px(40.), px(40.)), size(px(40.), px(20.))));
        let (at_rest, scale, color) = face(cx);
        assert_eq!((at_rest, scale), (laid, 1.));
        assert_eq!(color, Some(rgb(0x262626).into()));

        cx.simulate_mouse_move(laid.center(), None, Modifiers::none());
        cx.simulate_mouse_down(laid.center(), MouseButton::Left, Modifiers::none());
        redraw(view, cx, 75);
        let (_, halfway, lit) = face(cx);
        assert!(0.9 < halfway && halfway < 1., "{halfway}");
        // The face takes the color the pointer gives the button.
        assert_eq!(lit, Some(rgb(0x404040).into()));
        redraw(view, cx, 75);
        let shrunk = Bounds::new(point(px(42.), px(41.)), size(px(36.), px(18.)));
        assert_eq!(face(cx).0, shrunk);
        assert_eq!(face(cx).1, 0.9);
        assert_eq!(seen::icon_scale(), Some(0.9));
        // Where it is laid out does not change.
        assert_eq!(cx.debug_bounds("button"), Some(laid));

        // Held off it, it stays pressed; let go anywhere, it grows back.
        let away = point(px(200.), px(200.));
        cx.simulate_mouse_move(away, Some(MouseButton::Left), Modifiers::none());
        redraw(view, cx, 150);
        assert_eq!(face(cx).0, shrunk);
        cx.simulate_mouse_up(away, MouseButton::Left, Modifiers::none());
        redraw(view, cx, 150);
        assert_eq!(face(cx).0, laid);
        assert_eq!(seen::icon_scale(), Some(1.));
    }

    #[test]
    fn its_face_is_drawn_at_its_own_opacity() {
        let mut app = TestAppContext::single();
        let (_, cx) = app.add_window_view(|_, _| Button { faded: true });
        assert_eq!(face(cx).2, Some(Background::from(rgb(0x262626)).opacity(0.5)));
    }
}
