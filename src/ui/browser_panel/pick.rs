// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Picking the element a comment is for. Which one is at a place, gasho-daemon tells: it is asked for the one under the
//! mouse as that moves, and for the one pressed. While one is picked, and while a comment is written, the page has
//! neither the mouse, but for its wheel, nor the keys: they are this module's.
//!
//! The list of a `<select>` and what an IME composes in the page are given up as the picking begins, and a list that
//! comes meanwhile at once, so that the three are never there together.

use gasho_gpui::browser::{Element, Found, Request, same_page};
use gpui::{Context, MouseButton, MouseDownEvent};

use super::super::Root;
use super::ANSWERED;
use super::page::at;

#[derive(Default)]
pub(super) struct Pick {
    /// The place asked about: one at a time.
    asked: Option<Asked>,
    /// The place to ask about next: the last the mouse was at meanwhile, or the one pressed, which stays.
    next: Option<Place>,
    /// The element under the mouse.
    pub(super) over: Option<Element>,
    /// Where the mouse is over the page, in the window.
    mouse: Option<(f32, f32)>,
    /// The page was scrolled under the mouse: another element may be there in the next frame.
    scrolled: bool,
}

struct Asked {
    request: String,
    tab: String,
    pressed: bool,
}

/// A place of the page.
#[derive(Clone, Copy)]
struct Place {
    at: (f32, f32),
    pressed: bool,
}

impl Root {
    pub(super) fn picking(&self) -> bool {
        self.browser.open().is_some_and(|open| open.pick.is_some())
    }

    /// Whether the mouse and the keys are kept from the page.
    pub(super) fn page_is_held(&self) -> bool {
        self.picking() || self.browser.comments.bubble.is_some()
    }

    /// 「コメントを追加」: an element is to be picked, or no more.
    pub(super) fn toggle_picking(&mut self, cx: &mut Context<Self>) {
        if self.keep_writing(cx) {
            return;
        }
        if self.browser.comments.bubble.is_some() {
            self.close_comment_bubble(cx);
        }
        if self.picking() {
            self.end_picking(cx);
            return;
        }
        if self.browser.open().and_then(|open| open.page()).is_none() {
            return;
        }
        self.release_page(cx);
        self.end_select(false, cx);
        self.browser.menu = None;
        self.browser.editing = false;
        self.browser.focus_page = true;
        if let Some(open) = self.browser.open_mut() {
            open.pick = Some(Pick::default());
        }
        self.browser_changed(cx);
    }

    pub(super) fn end_picking(&mut self, cx: &mut Context<Self>) {
        if let Some(open) = self.browser.open_mut() {
            open.pick = None;
        }
        self.browser.focus_page = true;
        self.browser_changed(cx);
    }

    fn pick_mut(&mut self) -> Option<&mut Pick> {
        self.browser.open_mut()?.pick.as_mut()
    }

    /// The mouse is at `at` of the window, `over` the page's place or out of it.
    pub(super) fn pick_moved(&mut self, at: (f32, f32), over: bool, cx: &mut Context<Self>) {
        // The element a comment is written on keeps its edge.
        if self.browser.comments.bubble.is_some() {
            return;
        }
        let place = (self.browser_space())
            .filter(|space| over && space.holds(at))
            .map(|space| space.to_page(at));
        let Some(pick) = self.pick_mut() else { return };
        pick.mouse = place.map(|_| at);
        match place {
            Some(at) => self.ask_element(Place { at, pressed: false }, cx),
            None => {
                pick.next.take_if(|next| !next.pressed);
                if pick.over.take().is_some() {
                    self.browser_changed(cx);
                }
            }
        }
    }

    /// The page was pressed: the element there is picked. Not while a comment not kept yet is written on another, which
    /// a press beside it does not lose.
    pub(super) fn pick_pressed(&mut self, event: &MouseDownEvent, cx: &mut Context<Self>) {
        if event.button != MouseButton::Left || self.keep_writing(cx) {
            return;
        }
        if self.browser.comments.bubble.is_some() {
            self.close_comment_bubble(cx);
        }
        self.browser.focus_page = true;
        let place = (self.browser_space())
            .filter(|space| space.holds(at(event.position)))
            .map(|space| space.to_page(at(event.position)));
        if let Some(at) = place
            && self.picking()
        {
            self.ask_element(Place { at, pressed: true }, cx);
        }
        self.browser_changed(cx);
    }

    /// The page is scrolled: which element is under the mouse is asked again as it is drawn.
    pub(super) fn pick_scrolled(&mut self, cx: &mut Context<Self>) {
        if let Some(pick) = self.pick_mut() {
            pick.scrolled = true;
            if pick.over.take().is_some() {
                self.browser_changed(cx);
            }
        }
    }

    pub(super) fn pick_in_frame(&mut self, cx: &mut Context<Self>) {
        if let Some(pick) = self.pick_mut()
            && std::mem::take(&mut pick.scrolled)
            && let Some(mouse) = pick.mouse
        {
            self.pick_moved(mouse, true, cx);
        }
    }

    fn ask_element(&mut self, place: Place, cx: &mut Context<Self>) {
        let Some(tab) = (self.browser.open())
            .and_then(|open| open.page())
            .map(|tab| tab.id.clone())
        else {
            return;
        };
        let request = self.request_id();
        let Some(open) = self.browser.open_mut() else { return };
        let view = open.id.clone();
        let Some(pick) = &mut open.pick else { return };
        if pick.asked.is_some() {
            if place.pressed || pick.next.is_none_or(|next| !next.pressed) {
                pick.next = Some(place);
            }
            return;
        }
        pick.asked = Some(Asked {
            request: request.clone(),
            tab: tab.clone(),
            pressed: place.pressed,
        });
        self.browser_send(Request::ElementGet {
            view,
            request_id: request.clone(),
            tab,
            x: place.at.0,
            y: place.at.1,
        });
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(ANSWERED).await;
            this.update(cx, |this, cx| {
                if this.element_answered(&request).is_some() {
                    this.ask_next_element(cx);
                }
            })
            .ok();
        })
        .detach();
    }

    /// What was asked about in `request`, if it is what is waited for: it is no more.
    fn element_answered(&mut self, request: &str) -> Option<Asked> {
        self.pick_mut()?.asked.take_if(|asked| asked.request == request)
    }

    fn ask_next_element(&mut self, cx: &mut Context<Self>) {
        if let Some(next) = self.pick_mut().and_then(|pick| pick.next.take()) {
            self.ask_element(next, cx);
        }
    }

    pub(super) fn element_found(&mut self, found: Found, cx: &mut Context<Self>) {
        if self.browser.view_mut(&found.view).is_none() {
            return;
        }
        let Some(asked) = self.element_answered(&found.request_id) else {
            return;
        };
        // Of the page shown now: the tab may have gone to another since it was asked.
        let element = found.element.filter(|element| {
            (self.browser.open().and_then(|open| open.page()))
                .is_some_and(|tab| tab.id == asked.tab && found.tab == asked.tab && same_page(&tab.url, &element.url))
        });
        if asked.pressed {
            if let Some(element) = element {
                self.element_picked(element, cx);
                return;
            }
            if let Some(error) = found.error {
                self.notice = Some(error.into());
                cx.notify();
            }
        } else if let Some(pick) = self.pick_mut() {
            pick.over = element.filter(|_| pick.mouse.is_some() && !pick.scrolled);
            self.browser_changed(cx);
        }
        self.ask_next_element(cx);
    }

    pub(super) fn element_refused(&mut self, request: &str, error: String, cx: &mut Context<Self>) {
        let Some(asked) = self.element_answered(request) else {
            return;
        };
        if asked.pressed {
            self.notice = Some(error.into());
            cx.notify();
        }
        self.ask_next_element(cx);
    }

    /// A comment is written: what is asked about, and the edge of what is under the mouse, are of no use meanwhile.
    pub(super) fn rest_picking(&mut self) {
        if let Some(pick) = self.pick_mut() {
            *pick = Pick::default();
        }
    }
}
