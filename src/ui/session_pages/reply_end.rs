// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Where the reply of the page shown ends, for the button over the message box that goes there
//! ([`super::super::composer`]): it comes once much of the reply is hidden under the box, and goes near its end
//! (4rtofl/Gasho.Epic#2141). What comes under the reply on its page (the subtasks and the skills it used) is not of it.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{Canvas, Context, Pixels, ScrollHandle, canvas, point, prelude::*, px};

use super::super::detail::Glide;
use super::super::{FOLLOW, Root, anim};
use super::PAGE_END;

#[derive(Default)]
pub(in crate::ui) struct ReplyEnd {
    /// Where [`Self::mark`] was laid out in the window, until [`Self::measure`] takes it in the same frame.
    marked: Rc<Cell<Option<Pixels>>>,
    laid: Rc<Cell<Option<Laid>>>,
    /// The page scrolling smoothly there, while it does.
    pub(super) glide: Rc<Cell<Option<Glide>>>,
}

/// What was told of a page as it was laid out last.
#[derive(Clone, Copy)]
struct Laid {
    page: usize,
    /// Where the page is scrolled for the reply to end as far over the message box as the page itself does.
    to: Pixels,
    far: bool,
}

/// How much of the box the page is scrolled in lies under what is drawn over it, in px.
pub(super) struct Covered {
    /// At its top, under the header.
    pub(super) top: f32,
    /// At its bottom, under the message box.
    pub(super) bottom: f32,
    /// Over that, by the pill back to the latest page: the page is seen beside it.
    pub(super) pill: f32,
}

impl ReplyEnd {
    /// Whether the button shows.
    pub(in crate::ui) fn is_far(&self) -> bool {
        self.laid.get().is_some_and(|laid| laid.far)
    }

    /// Goes right after the reply on its page, and takes no room: the first of those on a page is where it ends.
    pub(super) fn mark(&self) -> Canvas<()> {
        let marked = self.marked.clone();
        canvas(
            move |bounds, _, _| marked.set(marked.get().or(Some(bounds.top()))),
            |_, (), _, _| {},
        )
        .h(px(0.))
    }

    /// Goes after the box `scroll` scrolls `page` in, which is laid out by then: the message box is drawn again as the
    /// button comes or goes, and not as the page is scrolled.
    pub(super) fn measure(
        &self,
        page: usize,
        scroll: &ScrollHandle,
        covered: Covered,
        cx: &Context<Root>,
    ) -> Canvas<()> {
        let (marked, laid, scroll) = (self.marked.clone(), self.laid.clone(), scroll.clone());
        let root = cx.entity().downgrade();
        canvas(
            move |_, _, cx| {
                let Some(end) = marked.take() else { return };
                let room = scroll.bounds();
                let bottom = room.bottom() - px(covered.bottom);
                let hidden = end - bottom;
                let seen = bottom - room.top() - px(covered.top);
                let before = laid.get().filter(|laid| laid.far);
                let far = is_far(hidden, seen, before.is_some_and(|before| before.page == page));
                let to = scroll.offset().y - hidden - px(PAGE_END + covered.pill);
                let to = to.clamp(-scroll.max_offset().y, px(0.));
                laid.set(Some(Laid { page, to, far }));
                if far != before.is_some() {
                    cx.defer(move |cx| {
                        root.update(cx, |root, cx| root.composer_shows(cx)).ok();
                    });
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .size_0()
    }
}

/// Whether the button shows with `hidden` of the reply below the `seen` of its page: from half of that on, until it is
/// near its end. Between the two it stays as it `was`, not to flicker.
fn is_far(hidden: Pixels, seen: Pixels, was: bool) -> bool {
    hidden >= px(FOLLOW) && (was || hidden >= seen / 2.)
}

impl Root {
    /// Scrolls the page shown smoothly to where its reply ends now, or at once where the OS asks for less motion.
    pub(in crate::ui) fn scroll_to_reply_end(&mut self, cx: &mut Context<Self>) {
        let reduced = anim::motion_reduced(cx);
        let Some(paging) = self.detail_ref().map(|detail| &detail.paging) else {
            return;
        };
        let Some(Laid { to, .. }) = paging.reply_end.laid.get() else {
            return;
        };
        let offset = paging.scroll.offset();
        if reduced {
            paging.reply_end.glide.set(None);
            paging.scroll.set_offset(point(offset.x, to));
        } else {
            let now = cx.background_executor().now();
            paging.reply_end.glide.set(Some(Glide::new(offset.y, to, now)));
        }
        self.redraw_conversation(cx);
        // The Reactions' screen draws the page with the message box.
        self.composer_shows(cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn half_of_what_is_seen_brings_it_and_the_last_120px_take_it_away() {
        let seen = px(600.);
        for (hidden, was, far) in [
            (119., true, false),
            (120., true, true),
            (120., false, false),
            (299., false, false),
            (300., false, true),
            (-40., true, false),
        ] {
            assert_eq!(is_far(px(hidden), seen, was), far, "{hidden}, was: {was}");
        }
    }

    // A window so low that half of what is seen is less than 120px: it does not come where it goes.
    #[test]
    fn in_a_low_window_it_comes_from_120px_on() {
        for was in [false, true] {
            assert!(!is_far(px(110.), px(200.), was), "was: {was}");
            assert!(is_far(px(120.), px(200.), was), "was: {was}");
        }
    }
}
