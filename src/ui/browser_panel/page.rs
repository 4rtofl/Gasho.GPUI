// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The page of the tab shown: its frames, drawn as they come, and the mouse, the wheel, the keys and the IME done in
//! it. One character goes one way alone: a key's own as a key, what an IME commits and a paste as text.

use std::ops::Range;
use std::time::Duration;

use gasho_gpui::browser::input::{Button, Key, KeyAction, Modifier, MouseAction, Pace};
use gasho_gpui::browser::{History, Input, PageSpace, PageWidth, Rect, Request};
use gasho_gpui::i18n;
use gpui::{
    AnyElement, App, Bounds, Context, Corners, CursorStyle, DispatchPhase, ElementInputHandler, EntityInputHandler,
    HitboxBehavior, KeyDownEvent, KeyUpEvent, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    NavigationDirection, Pixels, Point, ScrollEvent, UTF16Selection, Window, canvas, fill, point, prelude::*, px, quad,
    size,
};

use super::super::APPLE;
use super::super::key_bindings::KeyBindings;
use super::super::theme::{RADIUS_XL, SURFACE, border};
use super::super::trail::Way;
use super::{Browser, browser};

/// How often the mouse's moves and the wheel are sent.
const FRAME: Duration = Duration::from_millis(16);
/// What a line of the wheel scrolls, as Chromium's on Windows.
const LINE: Pixels = px(100. / 3.);
/// The most text gasho-hub passes on at once.
const MAX_TEXT: usize = 64 * 1024;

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

pub(super) fn bounds_of(rect: Rect) -> Bounds<Pixels> {
    Bounds::new(point(px(rect.x), px(rect.y)), size(px(rect.width), px(rect.height)))
}

pub(super) fn at(position: Point<Pixels>) -> (f32, f32) {
    (f32::from(position.x), f32::from(position.y))
}

fn held(modifiers: Modifiers) -> Vec<Modifier> {
    [
        (modifiers.alt, Modifier::Alt),
        (modifiers.control, Modifier::Ctrl),
        (modifiers.platform, Modifier::Meta),
        (modifiers.shift, Modifier::Shift),
    ]
    .into_iter()
    .filter_map(|(held, modifier)| held.then_some(modifier))
    .collect()
}

fn button_of(button: MouseButton) -> Option<Button> {
    match button {
        MouseButton::Left => Some(Button::Left),
        MouseButton::Middle => Some(Button::Middle),
        MouseButton::Right => Some(Button::Right),
        MouseButton::Navigate(_) => None,
    }
}

/// The place the page goes in, which it is measured by: the page's frame in it, while the tab shows a page (`shown`).
pub(super) fn render(browser: &Browser, shown: bool, cx: &Context<Browser>) -> AnyElement {
    let entity = cx.entity();
    let open = browser.open();
    let width = browser.width;
    let drawn = (open.filter(|_| shown))
        .and_then(|open| open.frame.as_ref())
        .map(|drawn| (drawn.image.clone(), drawn.css, drawn.taken));
    let caret = open.and_then(|open| open.caret.as_ref()).and_then(|focus| focus.rect);
    let focus = browser.focus.clone();
    let measured = browser.area;
    let cursor = if browser.picking() {
        CursorStyle::Crosshair
    } else {
        CursorStyle::Arrow
    };
    let laid_out = entity.clone();
    canvas(
        move |bounds, window, cx| {
            let now = (bounds, window.scale_factor());
            if measured != Some(now) {
                cx.defer(move |cx| laid_out.update(cx, |browser, cx| browser.measured(now.0, now.1, cx)));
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
                    let browser = entity.clone();
                    cx.defer(move |cx| browser.update(cx, |browser, cx| browser.frame_drawn(cx)));
                }
            }
            // The IME's own window opens by the page's cursor.
            let caret = space
                .zip(caret)
                .map(|(space, rect)| bounds_of(space.rect_to_window(rect)))
                .unwrap_or_else(|| Bounds::new(bounds.origin, size(px(1.), px(20.))));
            if entity.read(cx).caret != Some(caret) {
                entity.update(cx, |browser, _| browser.caret = Some(caret));
                window.invalidate_character_coordinates();
            }
            window.handle_input(&focus, ElementInputHandler::new(caret, entity.clone()), cx);
            window.set_cursor_style(cursor, &hitbox);

            let (browser, over) = (entity.clone(), hitbox.clone());
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble && over.is_hovered(window) {
                    browser.update(cx, |browser, cx| browser.page_pressed(event, window, cx));
                }
            });
            let browser = entity.clone();
            window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                if phase == DispatchPhase::Bubble {
                    browser.update(cx, |browser, cx| browser.page_let_go(event, cx));
                }
            });
            let (browser, over) = (entity.clone(), hitbox.clone());
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble {
                    let over = over.is_hovered(window);
                    browser.update(cx, |browser, cx| browser.page_moved(event, over, cx));
                }
            });
            window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                if phase == DispatchPhase::Bubble && hitbox.should_handle_scroll(window) {
                    entity.update(cx, |browser, cx| browser.page_scrolled(event, cx));
                    cx.stop_propagation();
                }
            });
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

impl Browser {
    /// Where the page is drawn, for the places of the window and of the page to be told from one another.
    pub(in crate::ui) fn space(&self) -> Option<PageSpace> {
        placed(self.area?.0, self.width, self.open()?.frame.as_ref()?.css)
    }

    /// Whether the page has the focus: the keys are its own, unless something open over the screen takes them
    /// ([`super::super::Root::page_focused`]).
    pub(super) fn page_focused(&self, window: &Window) -> bool {
        self.focus.is_focused(window) && self.open().is_some_and(|open| open.page().is_some())
    }

    fn has_keys(&self, window: &Window, cx: &App) -> bool {
        self.page_focused(window) && (self.root).read_with(cx, |root, cx| !root.covered(cx)).unwrap_or(false)
    }

    /// Whether what is typed as text is not for the page: something is open over it, which may leave it the focus. What
    /// an IME was composing in the page before is still ended there.
    fn takes_no_text(&self, cx: &App) -> bool {
        self.composing().is_none() && (self.root).read_with(cx, |root, cx| root.covered(cx)).unwrap_or(true)
    }

    /// Does `input` in the page of the tab shown, unless an agent operates it.
    fn page_input(&mut self, input: Input, cx: &mut Context<Self>) {
        let Some(open) = (self.open_mut()).filter(|open| open.page().is_some() && !open.acts()) else {
            return;
        };
        let now = open.pace.push(input);
        if open.pace.running() && open.pacing.is_none() {
            open.pacing = Some(cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor().timer(FRAME).await;
                    if !this.update(cx, |this, cx| this.page_frame(cx)).unwrap_or(false) {
                        break;
                    }
                }
            }));
        }
        self.send_page_inputs(now, cx);
    }

    fn send_page_inputs(&self, inputs: Vec<Input>, cx: &mut Context<Self>) {
        let Some(open) = self.open() else { return };
        let Some(tab) = open.tab() else { return };
        for input in inputs {
            let request = Request::Input {
                view: open.id.clone(),
                tab: tab.id.clone(),
                input,
            };
            self.send(request, cx);
        }
    }

    /// Sends the moves and the turns of the wheel kept for this frame; whether another is to be waited for.
    fn page_frame(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(open) = self.open_mut() else {
            return false;
        };
        let now = open.pace.tick();
        let running = open.pace.running();
        if !running {
            open.pacing = None;
        }
        self.send_page_inputs(now, cx);
        running
    }

    /// Lets go of what is held in the page, as another tab or none is to have the keys.
    pub(super) fn release_page(&mut self, cx: &mut Context<Self>) {
        let Some(open) = self.open_mut() else { return };
        let mut let_go = Vec::new();
        if open.composing.take().is_some() {
            let_go.push(composed("", 0..0));
        }
        for name in std::mem::take(&mut open.held) {
            let_go.push(key(KeyAction::Up, Key::new(&name, None, &[]), false, vec![]));
        }
        if let Some((button, (x, y))) = open.pressed.take() {
            let_go.push(Input::Mouse {
                action: MouseAction::Up,
                x,
                y,
                button: Some(button),
                clicks: Some(1),
                modifiers: vec![],
            });
        }
        for input in let_go {
            self.page_input(input, cx);
        }
        if let Some(open) = self.open_mut() {
            open.pace = Pace::default();
            open.pacing = None;
        }
    }

    fn page_pressed(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if let MouseButton::Navigate(direction) = event.button {
            let way = match direction {
                NavigationDirection::Back => History::Back,
                NavigationDirection::Forward => History::Forward,
            };
            self.history(way, cx);
            cx.stop_propagation();
            return;
        }
        if self.page_is_held() {
            self.pick_pressed(event, cx);
            return;
        }
        window.focus(&self.focus, cx);
        if self.agent_acts() {
            return;
        }
        let Some(space) = self.space().filter(|space| space.holds(at(event.position))) else {
            return;
        };
        let Some(button) = button_of(event.button) else { return };
        let (x, y) = space.to_page(at(event.position));
        if let Some(open) = self.open_mut() {
            open.pressed = Some((button, (x, y)));
        }
        self.page_input(
            Input::Mouse {
                action: MouseAction::Down,
                x,
                y,
                button: Some(button),
                clicks: Some(event.click_count.clamp(1, 3) as u8),
                modifiers: held(event.modifiers),
            },
            cx,
        );
    }

    /// The button pressed in the page is let go of, wherever that is.
    fn page_let_go(&mut self, event: &MouseUpEvent, cx: &mut Context<Self>) {
        let button = button_of(event.button);
        let space = self.space();
        let Some(open) = self.open_mut() else { return };
        let Some((button, last)) = open.pressed.take_if(|(pressed, _)| Some(*pressed) == button) else {
            return;
        };
        let (x, y) = space.map_or(last, |space| space.to_page(at(event.position)));
        self.page_input(
            Input::Mouse {
                action: MouseAction::Up,
                x,
                y,
                button: Some(button),
                clicks: Some(event.click_count.clamp(1, 3) as u8),
                modifiers: held(event.modifiers),
            },
            cx,
        );
    }

    /// The mouse moved, `over` the page's place or out of it: a drag from the page goes on out of it.
    fn page_moved(&mut self, event: &MouseMoveEvent, over: bool, cx: &mut Context<Self>) {
        if self.page_is_held() {
            self.pick_moved(at(event.position), over, cx);
            return;
        }
        if self.select_open() || self.agent_acts() {
            return;
        }
        let Some(space) = self.space() else { return };
        let over = over && space.holds(at(event.position));
        let (x, y) = space.to_page(at(event.position));
        let Some(open) = self.open_mut() else { return };
        if let Some((_, last)) = &mut open.pressed {
            *last = (x, y);
        }
        let was = std::mem::replace(&mut open.over, over);
        let action = if over || open.pressed.is_some() {
            MouseAction::Move
        } else if was {
            MouseAction::Leave
        } else {
            return;
        };
        self.page_input(
            Input::Mouse {
                action,
                x,
                y,
                button: None,
                clicks: None,
                modifiers: held(event.modifiers),
            },
            cx,
        );
    }

    fn page_scrolled(&mut self, event: &ScrollEvent, cx: &mut Context<Self>) {
        if self.select_open() || self.agent_acts() {
            return;
        }
        let Some(space) = self.space().filter(|space| space.holds(at(event.position))) else {
            return;
        };
        self.pick_scrolled(cx);
        let (x, y) = space.to_page(at(event.position));
        // gpui's are positive to the left and up.
        let (dx, dy) = space.by_page(at(event.delta.pixel_delta(LINE)));
        if dx == 0. && dy == 0. {
            return;
        }
        self.page_input(
            Input::Wheel {
                x,
                y,
                dx: -dx,
                dy: -dy,
                modifiers: held(event.modifiers),
            },
            cx,
        );
    }

    pub(super) fn page_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if !self.has_keys(window, cx) {
            return;
        }
        // While an element is picked, none is the page's: Esc ends it.
        if self.page_is_held() {
            if !event.keystroke.modifiers.platform {
                if event.keystroke.key == "escape" {
                    self.escape(window, cx);
                }
                cx.stop_propagation();
            }
            return;
        }
        // An agent operates the page: none is the page's, but what is selected there can be copied.
        if self.agent_acts() {
            let modifiers = event.keystroke.modifiers;
            let copies = modifiers.secondary(cx) && !modifiers.alt && event.keystroke.key == "c";
            if copies {
                self.copy_selection(false, cx);
            }
            if copies || !modifiers.platform {
                cx.stop_propagation();
            }
            return;
        }
        // The list of a `<select>` has them all, but the app's own.
        if self.select_open() {
            if !event.keystroke.modifiers.platform {
                self.select_key(event, cx);
                cx.stop_propagation();
            }
            return;
        }
        let Some(open) = self.open_mut() else { return };
        // It goes to the IME, or comes back as text (its [`EntityInputHandler`]).
        if open.composing.is_some() || event.prefer_character_input {
            return;
        }
        let keystroke = &event.keystroke;
        let (name, modifiers) = (keystroke.key.as_str(), keystroke.modifiers);
        if let Some(way) = KeyBindings::of(cx).way(keystroke) {
            let way = match way {
                Way::Back => History::Back,
                Way::Forward => History::Forward,
            };
            self.history(way, cx);
            cx.stop_propagation();
            return;
        }
        if modifiers.secondary(cx) && !modifiers.alt && matches!(name, "c" | "x" | "v") {
            match name {
                "v" => self.paste_in_page(cx),
                name => self.copy_selection(name == "x", cx),
            }
            cx.stop_propagation();
            return;
        }
        // ⌘ is the app's and the system's, but for what it does in a text on a Mac.
        let edits = matches!(
            name,
            "a" | "z" | "left" | "right" | "up" | "down" | "backspace" | "delete"
        );
        if modifiers.platform && !(APPLE && edits) {
            return;
        }
        if !open.held.iter().any(|held| held == name) {
            open.held.push(name.to_owned());
        }
        let modifiers = held(modifiers);
        let pressed = Key::new(name, keystroke.key_char.as_deref(), &modifiers);
        self.page_input(key(KeyAction::Down, pressed, event.is_held, modifiers), cx);
        cx.stop_propagation();
    }

    pub(super) fn page_key_up(&mut self, event: &KeyUpEvent, cx: &mut Context<Self>) {
        let name = &event.keystroke.key;
        let Some(open) = self.open_mut() else { return };
        let Some(index) = open.held.iter().position(|held| held == name) else {
            return;
        };
        open.held.remove(index);
        let modifiers = held(event.keystroke.modifiers);
        let let_go = Key {
            text: None,
            ..Key::new(name, event.keystroke.key_char.as_deref(), &modifiers)
        };
        self.page_input(key(KeyAction::Up, let_go, false, modifiers), cx);
        cx.stop_propagation();
    }

    fn paste_in_page(&mut self, cx: &mut Context<Self>) {
        let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
            return;
        };
        let text = text.replace("\r\n", "\n");
        if text.len() > MAX_TEXT {
            self.say(i18n::text("browser-paste-too-long").into(), cx);
        } else {
            self.page_text(text, cx);
        }
    }

    /// The text selected in the page goes, where it can be changed.
    pub(super) fn delete_selection(&mut self, cx: &mut Context<Self>) {
        let editable = (self.open())
            .and_then(|open| open.caret.as_ref())
            .is_some_and(|caret| caret.editable);
        if editable {
            for action in [KeyAction::Down, KeyAction::Up] {
                self.page_input(key(action, Key::new("backspace", None, &[]), false, vec![]), cx);
            }
        }
    }

    /// `text` is put in the page, in place of what an IME composes there; empty, that goes.
    fn page_text(&mut self, text: String, cx: &mut Context<Self>) {
        if self.select_open() || self.page_is_held() || self.agent_acts() {
            return;
        }
        let Some(open) = self.open_mut() else { return };
        let composing = open.composing.take().is_some();
        if !text.is_empty() {
            self.page_input(Input::Text { text }, cx);
        } else if composing {
            self.page_input(composed("", 0..0), cx);
        }
    }

    fn composing(&self) -> Option<&(String, Range<usize>)> {
        self.open()?.composing.as_ref()
    }

    /// What an IME composes in the page, and what it selects of it, in UTF-16 units.
    fn page_compose(&mut self, text: &str, selected: Option<Range<usize>>, cx: &mut Context<Self>) {
        if self.select_open() || self.page_is_held() || self.agent_acts() {
            return;
        }
        let Some(open) = self.open_mut() else { return };
        if text.is_empty() && open.composing.is_none() {
            return;
        }
        let length = text.encode_utf16().count();
        let selected = selected.map_or(length..length, |range| range.start.min(length)..range.end.min(length));
        open.composing = (!text.is_empty()).then(|| (text.to_owned(), selected.clone()));
        self.page_input(composed(text, selected), cx);
    }
}

fn key(action: KeyAction, key: Key, repeat: bool, modifiers: Vec<Modifier>) -> Input {
    Input::Key {
        action,
        key,
        repeat,
        modifiers,
    }
}

fn composed(text: &str, selected: Range<usize>) -> Input {
    Input::Compose {
        text: text.into(),
        selection_start: selected.start,
        selection_end: selected.end,
    }
}

/// What the platform's IME writes into: the page has the text, and here is only what is being composed.
impl EntityInputHandler for Browser {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let (text, _) = self.composing()?;
        let units: Vec<u16> = text.encode_utf16().collect();
        let range = range.start.min(units.len())..range.end.min(units.len());
        let text = String::from_utf16_lossy(units.get(range.clone())?);
        *adjusted = Some(range);
        Some(text)
    }

    fn selected_text_range(&mut self, _: bool, _: &mut Window, _: &mut Context<Self>) -> Option<UTF16Selection> {
        // Without one, the IME would not know where to open its window.
        Some(UTF16Selection {
            range: self.composing().map_or(0..0, |(_, selected)| selected.clone()),
            reversed: false,
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        let (text, _) = self.composing()?;
        Some(0..text.encode_utf16().count())
    }

    fn unmark_text(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        // What was composed stays, as in a field of the app's.
        if let Some((text, _)) = self.composing().cloned() {
            self.page_text(text, cx);
        }
    }

    fn replace_text_in_range(&mut self, _: Option<Range<usize>>, text: &str, _: &mut Window, cx: &mut Context<Self>) {
        if !self.takes_no_text(cx) {
            self.page_text(text.to_owned(), cx);
        }
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        _: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.takes_no_text(cx) {
            self.page_compose(text, selected, cx);
        }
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
    fn accepts_text_input(&self, _: &mut Window, _: &mut Context<Self>) -> bool {
        !self.page_is_held()
            && !self.agent_acts()
            && (self.open())
                .and_then(|open| open.caret.as_ref())
                .is_none_or(|caret| caret.editable)
    }
}
