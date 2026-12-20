// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A column beside another whose child is `position: sticky`, as gasho-web's pages and screens have them: GPUI lays
//! out no such child, so the column moves it down as its box is scrolled past it.

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, LayoutId, Pixels, ScrollHandle,
    Style, Window, point, px,
};

/// A column laid out by `style` whose `child`, laid out at its own height at the column's top, is `sticky`: as
/// `viewport`, the box it scrolls in, is scrolled past it, it stays `top` under the box's top (`top-*`), down to the
/// bottom of the column (as tall as the row it is in, where that is taller than the child).
pub(super) struct Sticky {
    pub(super) child: AnyElement,
    pub(super) viewport: ScrollHandle,
    pub(super) top: Pixels,
    pub(super) style: Style,
}

impl Element for Sticky {
    type RequestLayoutState = LayoutId;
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
    ) -> (LayoutId, LayoutId) {
        let child = self.child.request_layout(window, cx);
        (window.request_layout(self.style.clone(), [child], cx), child)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        column: Bounds<Pixels>,
        child: &mut LayoutId,
        window: &mut Window,
        cx: &mut App,
    ) {
        let height = window.layout_bounds(*child).size.height;
        let room = (column.size.height - height).max(px(0.));
        let down = (self.viewport.bounds().top() + self.top - column.top()).clamp(px(0.), room);
        window.with_element_offset(point(px(0.), down), |window| self.child.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut LayoutId,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}
