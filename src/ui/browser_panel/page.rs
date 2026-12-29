// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The page of the tab shown: its frames, drawn as they come, and the mouse, the wheel, the keys and the IME done in
//! it ([`super::hands`]).

use std::ops::Range;

use gasho_gpui::browser::{History, Input, PageSpace, PageWidth, Rect, Request};
use gasho_gpui::i18n;
use gpui::{
    AnyElement, App, Bounds, Context, Corners, CursorStyle, DispatchPhase, ElementInputHandler, Entity,
    EntityInputHandler, HitboxBehavior, KeyDownEvent, KeyUpEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, NavigationDirection, Pixels, Point, ScrollEvent, UTF16Selection, WeakEntity, Window, canvas, fill,
    point, prelude::*, px, quad, size,
};

use super::super::theme::{RADIUS_XL, SURFACE, border};
use super::super::trail::Way;
use super::super::{Root, secondary_modifier};
use super::hands::{self, Does, FRAME, at};
use super::{Browser, Host, browser};

/// The page's place in `area`, a page of `css` being as wide as `width` has it.
pub(super) fn placed(area: Bounds<Pixels>, width: PageWidth, css: (f32, f32)) -> Option<PageSpace> {
    let margin = width.device().map_or(0., |_| browser::DEVICE_MARGIN);
    PageSpace::fit(
        (f32::from(area.left()) + margin, f32::from(area.top()) + margin),
        (
            f32::from(area.size.width) - margin * 2.,
            f32::from(area.size.height) - margin * 2.,
        ),
        css,
    )
}

pub(in crate::ui) fn bounds_of(rect: Rect) -> Bounds<Pixels> {
    Bounds::new(point(px(rect.x), px(rect.y)), size(px(rect.width), px(rect.height)))
}

impl Browser {
    fn places(&self, css: (f32, f32)) -> Option<PageSpace> {
        placed(self.area?.0, self.width, css)
    }
}

/// The place the page goes in, which it is measured by: the page's frame in it, while the tab shows a page (`shown`).
pub(super) fn render(root: &Root, shown: bool, cx: &Context<Root>) -> AnyElement {
    let entity = cx.entity();
    let open = root.browser.open();
    let width = root.browser.width;
    let drawn = (open.filter(|_| shown))
        .and_then(|open| open.frame.as_ref())
        .map(|drawn| (drawn.image.clone(), drawn.css, drawn.taken));
    let caret = open.and_then(|open| open.caret.as_ref()).and_then(|focus| focus.rect);
    let (page, focus) = (root.browser.page.clone(), root.browser.focus.clone());
    let measured = root.browser.area;
    let cursor = if root.picking() {
        CursorStyle::Crosshair
    } else {
        CursorStyle::Arrow
    };
    let laid_out = entity.clone();
    canvas(
        move |bounds, window, cx| {
            let now = (bounds, window.scale_factor());
            if measured != Some(now) {
                cx.defer(move |cx| laid_out.update(cx, |root, cx| root.browser_measured(now.0, now.1, cx)));
            }
            shown.then(|| window.insert_hitbox(bounds, HitboxBehavior::Normal))
        },
        move |bounds, hitbox, window, cx| {
            let Some(hitbox) = hitbox else { return };
            let device = width.device().is_some();
            if device {
                window.paint_quad(fill(bounds, SURFACE()));
            }
            let space = drawn.as_ref().and_then(|(_, css, _)| placed(bounds, width, *css));
            if let (Some((image, _, taken)), Some(space)) = (drawn, space) {
                let at = Bounds::new(
                    point(px(space.origin.0), px(space.origin.1)),
                    size(px(space.size.0), px(space.size.1)),
                );
                let corners = Corners::all(px(if device { RADIUS_XL } else { 0. }));
                window.paint_image(at, at, corners, image, 0, false).ok();
                if device {
                    window.paint_quad(quad(
                        at,
                        corners,
                        gpui::transparent_black(),
                        px(1.),
                        border(),
                        gpui::BorderStyle::Solid,
                    ));
                }
                if !taken {
                    let root = entity.clone();
                    cx.defer(move |cx| root.update(cx, |root, _| root.browser_frame_drawn()));
                }
            }
            // The IME's own window opens by the page's cursor.
            let caret = space
                .zip(caret)
                .map(|(space, rect)| bounds_of(space.rect_to_window(rect)))
                .unwrap_or_else(|| Bounds::new(bounds.origin, size(px(1.), px(20.))));
            PageInput::caret_at(&page, caret, window, cx);
            window.handle_input(&focus, ElementInputHandler::new(caret, page.clone()), cx);
            window.set_cursor_style(cursor, &hitbox);

            let (root, over) = (entity.clone(), hitbox.clone());
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble && over.is_hovered(window) {
                    root.update(cx, |root, cx| root.page_pressed(event, window, cx));
                }
            });
            let root = entity.clone();
            window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                if phase == DispatchPhase::Bubble {
                    root.update(cx, |root, cx| root.page_let_go(event, cx));
                }
            });
            let (root, over) = (entity.clone(), hitbox.clone());
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble {
                    let over = over.is_hovered(window);
                    root.update(cx, |root, cx| root.page_moved(event, over, cx));
                }
            });
            window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble && hitbox.should_handle_scroll(window) {
                    entity.update(cx, |root, cx| root.page_scrolled(event, cx));
                    cx.stop_propagation();
                }
            });
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

impl Root {
    /// Where the page is drawn, for the places of the window and of the page to be told from one another.
    pub(in crate::ui) fn browser_space(&self) -> Option<PageSpace> {
        self.browser.places(self.browser.open()?.frame.as_ref()?.css)
    }

    /// Whether the keys go to the page of the browser beside the conversation.
    pub(in crate::ui) fn page_focused(&self, window: &Window) -> bool {
        self.browser_shown()
            && self.palette.is_none()
            && !self.modal_open()
            && self.detail_ref().is_none_or(|detail| !detail.viewing())
            && self.browser.focus.is_focused(window)
            && self.browser.open().is_some_and(|open| open.page().is_some())
    }

    /// Does `input` in the page of the tab shown, unless an agent operates it.
    fn page_input(&mut self, input: Input, cx: &mut Context<Self>) {
        let Some(open) = (self.browser.open_mut()).filter(|open| open.page().is_some() && !open.acts()) else {
            return;
        };
        let now = open.hands.pace.push(input);
        if open.hands.pace.running() && open.hands.pacing.is_none() {
            open.hands.pacing = Some(cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor().timer(FRAME).await;
                    if !this.update(cx, |this, _| this.page_frame()).unwrap_or(false) {
                        break;
                    }
                }
            }));
        }
        self.send_page_inputs(now);
    }

    fn send_page_inputs(&self, inputs: Vec<Input>) {
        let Some(open) = self.browser.open() else { return };
        let Some(tab) = open.tab() else { return };
        for input in inputs {
            self.browser_send(Request::Input {
                view: open.id.clone(),
                tab: tab.id.clone(),
                input,
            });
        }
    }

    /// Sends the moves and the turns of the wheel kept for this frame; whether another is to be waited for.
    fn page_frame(&mut self) -> bool {
        let Some(open) = self.browser.open_mut() else {
            return false;
        };
        let now = open.hands.pace.tick();
        let running = open.hands.pace.running();
        if !running {
            open.hands.pacing = None;
        }
        self.send_page_inputs(now);
        running
    }

    /// Lets go of what is held in the page, as another tab or none is to have the keys.
    pub(super) fn release_page(&mut self, cx: &mut Context<Self>) {
        let Some(open) = self.browser.open_mut() else { return };
        for input in open.hands.let_go() {
            self.page_input(input, cx);
        }
        if let Some(open) = self.browser.open_mut() {
            open.hands.elsewhere();
        }
    }

    fn page_pressed(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if let MouseButton::Navigate(direction) = event.button {
            self.browser_history(match direction {
                NavigationDirection::Back => History::Back,
                NavigationDirection::Forward => History::Forward,
            });
            cx.stop_propagation();
            return;
        }
        if self.page_is_held() {
            self.pick_pressed(event, cx);
            return;
        }
        window.focus(&self.browser.focus, cx);
        if self.browser.agent_acts() {
            return;
        }
        let Some(space) = self.browser_space().filter(|space| space.holds(at(event.position))) else {
            return;
        };
        let pressed = (self.browser.open_mut()).and_then(|open| open.hands.mouse_down(event, &space));
        if let Some(input) = pressed {
            self.page_input(input, cx);
        }
    }

    /// The button pressed in the page is let go of, wherever that is.
    fn page_let_go(&mut self, event: &MouseUpEvent, cx: &mut Context<Self>) {
        let space = self.browser_space();
        let let_go = (self.browser.open_mut()).and_then(|open| open.hands.mouse_up(event, space));
        if let Some(input) = let_go {
            self.page_input(input, cx);
        }
    }

    /// The mouse moved, `over` the page's place or out of it: a drag from the page goes on out of it.
    fn page_moved(&mut self, event: &MouseMoveEvent, over: bool, cx: &mut Context<Self>) {
        if self.page_is_held() {
            self.pick_moved(at(event.position), over, cx);
            return;
        }
        if self.page_select_open() || self.browser.agent_acts() {
            return;
        }
        let Some(space) = self.browser_space() else { return };
        let over = over && space.holds(at(event.position));
        let moved = (self.browser.open_mut()).and_then(|open| open.hands.mouse_moved(event, over, &space));
        if let Some(input) = moved {
            self.page_input(input, cx);
        }
    }

    fn page_scrolled(&mut self, event: &ScrollEvent, cx: &mut Context<Self>) {
        if self.page_select_open() || self.browser.agent_acts() {
            return;
        }
        let Some(space) = self.browser_space().filter(|space| space.holds(at(event.position))) else {
            return;
        };
        self.pick_scrolled(cx);
        if let Some(input) = hands::scrolled(event, &space) {
            self.page_input(input, cx);
        }
    }

    pub(super) fn page_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if !self.page_focused(window) {
            return;
        }
        // While an element is picked, none is the page's: Esc ends it.
        if self.page_is_held() {
            if !event.keystroke.modifiers.platform {
                if event.keystroke.key == "escape" {
                    self.browser_escape(window, cx);
                }
                cx.stop_propagation();
            }
            return;
        }
        // An agent operates the page: none is the page's, but what is selected there can be copied.
        if self.browser.agent_acts() {
            let modifiers = event.keystroke.modifiers;
            let copies = secondary_modifier(modifiers) && !modifiers.alt && event.keystroke.key == "c";
            if copies {
                self.copy_page_selection(false, cx);
            }
            if copies || !modifiers.platform {
                cx.stop_propagation();
            }
            return;
        }
        // The list of a `<select>` has them all, but the app's own.
        if self.page_select_open() {
            if !event.keystroke.modifiers.platform {
                self.select_key(Host::Browser, event, cx);
                cx.stop_propagation();
            }
            return;
        }
        let Some(open) = self.browser.open_mut() else { return };
        // It goes to the IME, or comes back as text ([`PageInput`]).
        if open.hands.composing.is_some() || event.prefer_character_input {
            return;
        }
        if let Some(way) = Way::of_key(&event.keystroke) {
            self.browser_history(match way {
                Way::Back => History::Back,
                Way::Forward => History::Forward,
            });
            cx.stop_propagation();
            return;
        }
        match open.hands.key_does(event) {
            Does::Nothing => return,
            Does::Copy { cut } => self.copy_page_selection(cut, cx),
            Does::Paste => self.paste_in_page(cx),
            Does::Pressed => {
                let input = open.hands.key_down(event);
                self.page_input(input, cx);
            }
        }
        cx.stop_propagation();
    }

    pub(super) fn page_key_up(&mut self, event: &KeyUpEvent, cx: &mut Context<Self>) {
        let let_go = (self.browser.open_mut()).and_then(|open| open.hands.key_up(event));
        if let Some(input) = let_go {
            self.page_input(input, cx);
            cx.stop_propagation();
        }
    }

    fn paste_in_page(&mut self, cx: &mut Context<Self>) {
        let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
            return;
        };
        match hands::pasted(&text) {
            Ok(text) => self.page_text(text, cx),
            Err(error) => {
                self.notice = Some(i18n::text(error).into());
                cx.notify();
            }
        }
    }

    /// The text selected in the page goes, where it can be changed.
    pub(super) fn delete_page_selection(&mut self, cx: &mut Context<Self>) {
        let editable = (self.browser.open())
            .and_then(|open| open.caret.as_ref())
            .is_some_and(|caret| caret.editable);
        if editable {
            for input in hands::deletes() {
                self.page_input(input, cx);
            }
        }
    }

    /// `text` is put in the page, in place of what an IME composes there; empty, that goes.
    fn page_text(&mut self, text: String, cx: &mut Context<Self>) {
        if self.page_select_open() || self.page_is_held() || self.browser.agent_acts() {
            return;
        }
        let input = (self.browser.open_mut()).and_then(|open| open.hands.text(text));
        if let Some(input) = input {
            self.page_input(input, cx);
        }
    }

    /// What an IME composes in the page, and what it selects of it, in UTF-16 units.
    fn page_compose(&mut self, text: &str, selected: Option<Range<usize>>, cx: &mut Context<Self>) {
        if self.page_select_open() || self.page_is_held() || self.browser.agent_acts() {
            return;
        }
        let input = (self.browser.open_mut()).and_then(|open| open.hands.compose(text, selected));
        if let Some(input) = input {
            self.page_input(input, cx);
        }
    }
}

/// What the platform's IME writes into: the page has the text, and here is only what is being composed. It is apart
/// from [`Root`], which is the terminal's.
pub(in crate::ui) struct PageInput {
    root: WeakEntity<Root>,
    host: Host,
    /// Where the page's cursor was drawn last, by which the IME opens its window.
    caret: Option<Bounds<Pixels>>,
}

impl PageInput {
    pub(in crate::ui) fn new(root: WeakEntity<Root>, host: Host) -> Self {
        Self {
            root,
            host,
            caret: None,
        }
    }

    /// The page's cursor is at `caret`, by which the IME opens its window.
    pub(in crate::ui) fn caret_at(page: &Entity<Self>, caret: Bounds<Pixels>, window: &Window, cx: &mut App) {
        if page.read(cx).caret != Some(caret) {
            page.update(cx, |page, _| page.caret = Some(caret));
            window.invalidate_character_coordinates();
        }
    }

    #[cfg(all(test, target_os = "linux"))]
    pub(super) fn caret_for_test(&self) -> Option<Bounds<Pixels>> {
        self.caret
    }

    fn composing(&self, cx: &Context<Self>) -> Option<(String, Range<usize>)> {
        let root = self.root.upgrade()?;
        let root = root.read(cx);
        match self.host {
            Host::Browser => root.browser.open()?.hands.composing.clone(),
            Host::Html => root.html_composing(),
        }
    }

    fn text(&self, text: String, cx: &mut Context<Self>) {
        let host = self.host;
        self.root
            .update(cx, |root, cx| match host {
                Host::Browser => root.page_text(text, cx),
                Host::Html => root.html_text(text, cx),
            })
            .ok();
    }
}

impl EntityInputHandler for PageInput {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted: &mut Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        let (text, _) = self.composing(cx)?;
        let units: Vec<u16> = text.encode_utf16().collect();
        let range = range.start.min(units.len())..range.end.min(units.len());
        let text = String::from_utf16_lossy(units.get(range.clone())?);
        *adjusted = Some(range);
        Some(text)
    }

    fn selected_text_range(&mut self, _: bool, _: &mut Window, cx: &mut Context<Self>) -> Option<UTF16Selection> {
        // Without one, the IME would not know where to open its window.
        Some(UTF16Selection {
            range: self.composing(cx).map_or(0..0, |(_, selected)| selected),
            reversed: false,
        })
    }

    fn marked_text_range(&self, _: &mut Window, cx: &mut Context<Self>) -> Option<Range<usize>> {
        let (text, _) = self.composing(cx)?;
        Some(0..text.encode_utf16().count())
    }

    fn unmark_text(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        // What was composed stays, as in a field of the app's.
        if let Some((text, _)) = self.composing(cx) {
            self.text(text, cx);
        }
    }

    fn replace_text_in_range(&mut self, _: Option<Range<usize>>, text: &str, _: &mut Window, cx: &mut Context<Self>) {
        self.text(text.to_owned(), cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let host = self.host;
        self.root
            .update(cx, |root, cx| match host {
                Host::Browser => root.page_compose(text, selected, cx),
                Host::Html => root.html_compose(text, selected, cx),
            })
            .ok();
    }

    fn bounds_for_range(
        &mut self,
        _: Range<usize>,
        caret: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        Some(caret)
    }

    fn character_index_for_point(&mut self, _: Point<Pixels>, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        None
    }

    /// Whether an IME is of use: only while the page has a field with the keys, once it told.
    fn accepts_text_input(&self, _: &mut Window, cx: &mut Context<Self>) -> bool {
        self.root.upgrade().is_none_or(|root| {
            let root = root.read(cx);
            if self.host == Host::Html {
                return root.html_takes_text();
            }
            !root.page_is_held()
                && !root.browser.agent_acts()
                && (root.browser.open())
                    .and_then(|open| open.caret.as_ref())
                    .is_none_or(|caret| caret.editable)
        })
    }
}
