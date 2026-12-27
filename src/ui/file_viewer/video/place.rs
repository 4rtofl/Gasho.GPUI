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

/// Where the videos are in the conversation.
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
    /// The page they are in; none of the conversation shown whole.
    page: Option<String>,
    /// How many times what scrolls them was told to go to its end, and whether it is for this frame.
    to_end: (u64, bool),
    /// What has the conversation shown whole glide: none has a page.
    glide: Option<Rc<Cell<Option<Glide>>>>,
    /// The row of the message sent it glides to: none, to its end.
    to_message: Option<usize>,
    held: Option<Held>,
    /// Where they had it scrolled in this frame.
    put: Option<Pixels>,
}

/// Where what they are in was scrolled last by anything but them, and what they did to it since. It is scrolled from
/// there each time: as high again as they were, they leave it where it was, whatever came between.
struct Held {
    /// Where it would be, were they all as high as then.
    offset: Pixels,
    /// Whether that is near its end.
    near: bool,
    moved: HashMap<String, Moved>,
    /// Where it was as it was drawn last.
    drawn: Pixels,
}

struct Moved {
    before: Pixels,
    more: Pixels,
    /// Whether what is read is under it.
    over: bool,
}

impl Held {
    fn scrolled(&self) -> Pixels {
        let over = self.moved.values().filter(|moved| moved.over);
        self.offset - over.map(|moved| moved.more).sum::<Pixels>()
    }
}

impl Places {
    /// Goes before the box `scroll` scrolls, and `glide` too, after what has it glide: it is scrolled before what is in it
    /// is placed. The box is of `page`, and was told to go to its end `to_end` times; it glides to the row `to_message`, or
    /// to its end.
    pub(super) fn hold(
        &self,
        scroll: &ScrollHandle,
        page: Option<String>,
        to_end: u64,
        glide: &Rc<Cell<Option<Glide>>>,
        to_message: Option<usize>,
    ) -> Canvas<()> {
        {
            let mut drawn = self.0.borrow_mut();
            drawn.scroll = scroll.clone();
            drawn.laid.clear();
            if drawn.page != page {
                drawn.page = page;
                drawn.last.clear();
                drawn.held = None;
            }
            drawn.to_end = (to_end, drawn.to_end.0 != to_end);
            drawn.glide = drawn.page.is_none().then(|| glide.clone());
            drawn.to_message = to_message;
        }
        let places = self.clone();
        canvas(move |_, window, _| places.scroll(window), |_, (), _, _| {}).absolute()
    }

    fn scroll(&self, window: &mut Window) {
        let Drawn {
            scroll,
            laid,
            last,
            page,
            to_end: (_, to_end),
            glide,
            to_message,
            held,
            put,
        } = &mut *self.0.borrow_mut();
        *put = None;
        let mut offset = scroll.offset();
        // The top of each that was drawn before, and how high it was and is.
        let drawn: Vec<_> = (laid.drain(..))
            .filter_map(|(key, id)| {
                let (top, before) = last.remove(&key)?;
                Some((key, top, before, window.layout_bounds(id).size.height))
            })
            .collect();
        last.clear();
        // Moved by a part of a pixel, one may be rounded to another height.
        let changed: Vec<_> = (drawn.iter())
            .filter(|(_, _, before, height)| (*height - *before).abs() >= px(1.))
            .collect();
        if *to_end || (held.as_ref()).is_some_and(|held| (held.drawn - offset.y).abs() > px(0.5)) {
            *held = None;
        }
        if changed.is_empty() {
            return;
        }
        let end = -scroll.max_offset().y;
        // The end of the conversation is followed, all of it seen or not; a page is read from its top.
        let near =
            |offset: Pixels, end: Pixels| offset <= end + px(FOLLOW) && (page.is_none() || offset < Pixels::ZERO);
        let now = held.get_or_insert_with(|| Held {
            offset: offset.y,
            near: near(offset.y, end),
            moved: HashMap::new(),
            drawn: offset.y,
        });
        // More may have come at the end since. With all of it seen, how far the end was cannot be told.
        if end < Pixels::ZERO {
            let more = now.moved.values().map(|moved| moved.more).sum::<Pixels>();
            now.near = near(now.offset, end + more);
        }
        // What is under one whose top was seen goes along with its end, but near the end of it all.
        let over: Vec<_> = (changed.iter())
            .map(|(_, top, ..)| {
                let above = drawn.iter().filter(|(_, other, ..)| other < top);
                let more = above.filter_map(|(key, ..)| now.moved.get(key)).map(|moved| moved.more);
                now.near || *top - more.sum::<Pixels>() + now.offset < Pixels::ZERO
            })
            .collect();
        for ((key, _, before, height), over) in changed.iter().zip(over) {
            let moved = now.moved.entry(key.clone()).or_insert(Moved {
                before: *before,
                more: Pixels::ZERO,
                over,
            });
            moved.more = *height - moved.before;
        }
        offset.y = now.scrolled();
        scroll.set_offset(offset);
        *put = Some(offset.y);
        let gliding = glide.as_ref().and_then(|glide| Some((glide, glide.get()?)));
        if let Some((glide, gliding)) = gliding {
            // Where it is to be seen, the message stays.
            let message = to_message
                .and_then(|row| scroll.bounds_for_item(row))
                .map(|row| row.top() - scroll.bounds().top());
            let lower = |to: Pixels| {
                let over = (changed.iter()).filter(|(_, top, ..)| match message {
                    Some(message) => *top < message,
                    None => near(to, end) || *top + to < Pixels::ZERO,
                });
                to - over.map(|(_, _, before, height)| *height - *before).sum::<Pixels>()
            };
            glide.set(Some(gliding.moved(offset.y, lower)));
        }
        // It is at its end once it is drawn, or is read where it glides to.
        if *to_end || gliding.is_some() {
            *held = None;
        }
    }

    /// `child`, which shows the video sent as `key`.
    pub(super) fn place(&self, key: &str, child: impl IntoElement) -> Placed {
        Placed {
            places: self.clone(),
            key: key.to_owned(),
            child: child.into_any_element(),
        }
    }
}

pub(super) struct Placed {
    places: Places,
    key: String,
    child: AnyElement,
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
                scroll,
                last,
                glide,
                held,
                put,
                ..
            } = &mut *self.places.0.borrow_mut();
            let offset = scroll.offset().y;
            let top = bounds.top() - scroll.bounds().top() - offset;
            last.insert(self.key.clone(), (top, bounds.size.height));
            // gpui keeps it between its start and its end.
            let kept = put
                .take()
                .map(|put| (put, put.clamp(-scroll.max_offset().y, Pixels::ZERO)));
            if let Some((put, kept)) = kept
                && let Some(glide) = glide
                && offset == kept
                && offset != put
            {
                glide.set(glide.get().map(|glide| glide.moved(offset, |to| to)));
            }
            if let Some(now) = held {
                let to = kept.map_or(now.drawn, |(_, kept)| kept);
                // More came above, or something else takes less room and the end is above where it was.
                if (offset - to).abs() > px(0.5) {
                    *held = None;
                } else {
                    now.drawn = offset;
                }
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
