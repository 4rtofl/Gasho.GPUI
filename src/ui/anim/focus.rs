// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What changes as something lights, as gasho-web's `transition-colors` changes it when a field's focus changes the
//! classes it has.

use gasho_gpui::motion::Tween;
use gpui::{
    AnyElement, App, Bounds, ElementId, GlobalElementId, InspectorElementId, LayoutId, Pixels, Window, prelude::*,
};

use super::Course;

/// What draws as it is lit or not, how far along the way to being lit.
type Draw = Box<dyn FnOnce(bool, f32) -> AnyElement>;

/// What is drawn as it is lit ([`lit_along`]).
pub(in crate::ui) struct FocusAlong {
    id: ElementId,
    lit: bool,
    tween: Tween,
    draw: Option<Draw>,
}

/// What `draw` draws, given whether it is `lit` and how far its colors have gone from those without it (0) to those
/// with it (1), over `tween`. It keeps where they are under `id`.
pub(in crate::ui) fn lit_along(
    id: impl Into<ElementId>,
    lit: bool,
    tween: Tween,
    draw: impl FnOnce(bool, f32) -> AnyElement + 'static,
) -> FocusAlong {
    FocusAlong {
        id: id.into(),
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
        let id = id.expect("what lights has an id");
        let lit = self.lit;
        let tween = self.tween;
        let (along, moving) = window.with_element_state(id, |course: Option<Course>, _| {
            let mut course = course.unwrap_or(Course::at(if lit { 1. } else { 0. }));
            course.set(if lit { 1. } else { 0. }, tween, now);
            ((course.value(now), course.moving(now)), course)
        });
        if moving {
            window.request_animation_frame();
        }
        let mut element = (self.draw.take().expect("laid out once"))(lit, along);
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
