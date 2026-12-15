// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What changes as a field takes the focus and loses it, as gasho-web's `transition-colors` changes it when the field's
//! focus changes the classes it has. A focus that changes draws the window again (`Window::focus`, `Window::blur`), so
//! whether the field has it is read as this is laid out.

use gasho_gpui::motion::Tween;
use gpui::{
    AnyElement, App, Bounds, ElementId, FocusHandle, GlobalElementId, InspectorElementId, LayoutId, Pixels, Window,
    prelude::*,
};

use super::Course;

/// What draws as a field has the focus or not, how far along the way to having it.
type Draw = Box<dyn FnOnce(bool, f32) -> AnyElement>;

/// What is drawn as `focus` is had ([`focus_along`]).
pub(in crate::ui) struct FocusAlong {
    id: ElementId,
    /// Had with the focus of this, or, without it, as `lit` says.
    focus: Option<FocusHandle>,
    lit: bool,
    tween: Tween,
    draw: Option<Draw>,
}

/// What `draw` draws, given whether `focus` is had and how far its colors have gone from those without it (0) to those
/// with it (1), over `tween`. It keeps where they are under `id`.
pub(in crate::ui) fn focus_along(
    id: impl Into<ElementId>,
    focus: FocusHandle,
    tween: Tween,
    draw: impl FnOnce(bool, f32) -> AnyElement + 'static,
) -> FocusAlong {
    FocusAlong {
        id: id.into(),
        focus: Some(focus),
        lit: false,
        tween,
        draw: Some(Box::new(draw)),
    }
}

/// As [`focus_along`], what is had being `lit` in place of a field's focus.
pub(in crate::ui) fn lit_along(
    id: impl Into<ElementId>,
    lit: bool,
    tween: Tween,
    draw: impl FnOnce(bool, f32) -> AnyElement + 'static,
) -> FocusAlong {
    FocusAlong {
        id: id.into(),
        focus: None,
        lit,
        tween,
        draw: Some(Box::new(draw)),
    }
}

impl Element for FocusAlong {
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
        let now = cx.background_executor().now();
        let id = id.expect("what changes with the focus has an id");
        let focused = self.focus.as_ref().map_or(self.lit, |focus| focus.is_focused(window));
        let tween = self.tween;
        let (along, moving) = window.with_element_state(id, |course: Option<Course>, _| {
            let mut course = course.unwrap_or(Course::at(if focused { 1. } else { 0. }));
            course.set(if focused { 1. } else { 0. }, tween, now);
            ((course.value(now), course.moving(now)), course)
        });
        if moving {
            window.request_animation_frame();
        }
        let mut element = (self.draw.take().expect("laid out once"))(focused, along);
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
