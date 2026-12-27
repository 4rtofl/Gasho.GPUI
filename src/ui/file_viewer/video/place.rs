// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What is read under a video in the conversation stays where it is as the video takes more room or less: the file it
//! stays, where it is not played, is not as high as the picture it may have. It is such a file too while the working
//! server is away.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Canvas, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId,
    Pixels, ScrollHandle, Styled, Window, canvas, px,
};

use super::super::super::FOLLOW;
use super::super::super::detail::Glide;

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
    /// The last time some took more room or less, while nothing has scrolled them since.
    change: Option<Change>,
}

/// Some took more room or less. Once they are again as they were, they are scrolled again to where they were.
struct Change {
    /// How much more each took.
    more: HashMap<String, Pixels>,
    /// Where they were scrolled before, and where they are.
    before: Pixels,
    after: Pixels,
}

impl Places {
    /// Goes before the box `scroll` scrolls, and `glide` too, after what has it glide: it is scrolled before what is in it
    /// is placed.
    pub(super) fn hold(&self, scroll: &ScrollHandle, glide: &Rc<Cell<Option<Glide>>>) -> Canvas<()> {
        {
            let mut drawn = self.0.borrow_mut();
            drawn.scroll = scroll.clone();
            drawn.laid.clear();
        }
        let (places, glide) = (self.clone(), glide.clone());
        canvas(move |_, window, _| places.scroll(&glide, window), |_, (), _, _| {}).absolute()
    }

    fn scroll(&self, glide: &Cell<Option<Glide>>, window: &mut Window) {
        let Drawn {
            scroll,
            laid,
            last,
            change,
        } = &mut *self.0.borrow_mut();
        let mut offset = scroll.offset();
        // Those that take more room or less: their tops, and how much more.
        let mut changed = HashMap::new();
        for (key, id) in laid.drain(..) {
            let Some((top, height)) = last.remove(&key) else {
                continue;
            };
            let more = window.layout_bounds(id).size.height - height;
            // Moved by a part of a pixel, it may be rounded to another height.
            if more.abs() >= px(1.) {
                changed.insert(key, (top, more));
            }
        }
        last.clear();
        if (change.as_ref()).is_some_and(|change| (change.after - offset.y).abs() > px(0.5)) {
            *change = None;
        }
        if changed.is_empty() {
            return;
        }
        let undone = change.take().filter(|change| {
            (change.more.iter())
                .all(|(key, more)| changed.get(key).is_some_and(|(_, back)| (*more + *back).abs() < px(1.)))
        });
        // How far what is seen from `offset` on goes down with `changed`: what is under one whose top is seen goes along
        // with its end, but near the end of it all, which is followed.
        let end = -scroll.max_offset().y;
        let lower = |offset: Pixels, undone: Option<&Change>| -> Pixels {
            let at_end = offset < Pixels::ZERO && offset <= end + px(FOLLOW);
            (changed.iter())
                .filter(|(key, (top, _))| {
                    (at_end || *top + offset < Pixels::ZERO)
                        && undone.is_none_or(|undone| !undone.more.contains_key(*key))
                })
                .map(|(_, (_, more))| *more)
                .sum()
        };
        let before = offset.y;
        let by = undone.as_ref().map_or(Pixels::ZERO, |undone| undone.before - before) - lower(before, undone.as_ref());
        offset.y += by;
        scroll.set_offset(offset);
        glide.set(glide.get().map(|glide| glide.moved(by, |to| to - lower(to, None))));
        if undone.is_none() {
            *change = Some(Change {
                more: changed.iter().map(|(key, (_, more))| (key.clone(), *more)).collect(),
                before,
                after: offset.y.min(Pixels::ZERO),
            });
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
            let Drawn {
                scroll, last, change, ..
            } = &mut *self.places.0.borrow_mut();
            let offset = scroll.offset().y;
            let top = bounds.top() - scroll.bounds().top() - offset;
            last.insert(self.key.clone(), (top, bounds.size.height));
            // The box keeps what it scrolls from going past its end, and goes on to the end where it was told to.
            if (change.as_ref()).is_some_and(|change| offset < change.after - px(0.5)) {
                *change = None;
            } else if let Some(change) = change {
                change.after = offset;
            }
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
