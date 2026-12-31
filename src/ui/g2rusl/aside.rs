// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The picture of a card beside the rest of it: in the middle, or where it can be seen as the conversation is scrolled
//! past a card much higher than it is ([`layout::picture_top`]).

use gasho_gpui::reply_visual::cards::layout;
use gpui::{
    AlignSelf, AnyElement, App, Bounds, Display, ElementId, FlexDirection, GlobalElementId, InspectorElementId,
    LayoutId, Pixels, Style, Window, point, prelude::*, px,
};

/// `picture` in a column as high as the row it is in, at least `edge` from the edges of what is seen of the card.
pub(super) struct Aside {
    pub(super) picture: AnyElement,
    pub(super) edge: f32,
}

impl Element for Aside {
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
        let picture = self.picture.request_layout(window, cx);
        let column = Style {
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            flex_shrink: 0.,
            align_self: Some(AlignSelf::Stretch),
            ..Style::default()
        };
        (window.request_layout(column, [picture], cx), picture)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        column: Bounds<Pixels>,
        picture: &mut LayoutId,
        window: &mut Window,
        cx: &mut App,
    ) {
        let height = window.layout_bounds(*picture).size.height;
        let seen = window.content_mask().bounds;
        let seen = (seen.top() - column.top(), seen.bottom() - column.top());
        let seen = (seen.0.into(), seen.1.into());
        let top = layout::picture_top(column.size.height.into(), height.into(), seen, self.edge);
        window.with_element_offset(point(px(0.), px(top)), |window| self.picture.prepaint(window, cx));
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
        self.picture.paint(window, cx);
    }
}
