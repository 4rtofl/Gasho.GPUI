// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What is read under a video in the conversation stays where it is as the video takes more room or less: the file it
//! stays, where it is not played, is not as high as the picture it may have.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Canvas, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId,
    Pixels, ScrollHandle, Styled, Window, canvas, px,
};

/// Where the videos sent together are in the conversation.
#[derive(Clone, Default)]
pub(super) struct Places(Rc<RefCell<Drawn>>);

#[derive(Default)]
struct Drawn {
    /// What scrolls them.
    scroll: ScrollHandle,
    /// Those of the frame being drawn, by their keys.
    laid: Vec<(String, LayoutId)>,
    /// The top of each in what scrolls it, and its height, as it was drawn last.
    last: HashMap<String, (Pixels, Pixels)>,
}

impl Places {
    /// Goes before the box `scroll` scrolls, which it scrolls before what is in it is placed.
    pub(super) fn hold(&self, scroll: &ScrollHandle) -> Canvas<()> {
        {
            let mut drawn = self.0.borrow_mut();
            drawn.scroll = scroll.clone();
            drawn.laid.clear();
        }
        let places = self.clone();
        canvas(move |_, window, _| places.scroll(window), |_, (), _, _| {}).absolute()
    }

    fn scroll(&self, window: &mut Window) {
        let Drawn { scroll, laid, last } = &mut *self.0.borrow_mut();
        let mut offset = scroll.offset();
        let mut more = Pixels::ZERO;
        for (key, id) in laid.drain(..) {
            // What is under one whose top is seen goes along with its end.
            let Some((_, height)) = last.get(&key).filter(|(top, _)| *top + offset.y < Pixels::ZERO) else {
                continue;
            };
            let by = window.layout_bounds(id).size.height - *height;
            // Moved by a part of a pixel, it may be rounded to another height.
            if by.abs() >= px(1.) {
                more += by;
            }
        }
        last.clear();
        if more != Pixels::ZERO {
            offset.y -= more;
            scroll.set_offset(offset);
        }
    }

    /// `child`, which shows the videos sent as `key`.
    pub(super) fn place(&self, key: &str, child: impl IntoElement) -> Placed {
        Placed {
            places: self.clone(),
            key: key.to_owned(),
            child: child.into_any_element(),
        }
    }
}

pub(in crate::ui) struct Placed {
    places: Places,
    key: String,
    child: AnyElement,
}

impl IntoElement for Placed {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for Placed {
    type RequestLayoutState = ();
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
    ) -> (LayoutId, ()) {
        let id = self.child.request_layout(window, cx);
        self.places.0.borrow_mut().laid.push((self.key.clone(), id));
        (id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        {
            let Drawn { scroll, last, .. } = &mut *self.places.0.borrow_mut();
            let top = bounds.top() - scroll.bounds().top() - scroll.offset().y;
            last.insert(self.key.clone(), (top, bounds.size.height));
        }
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}
