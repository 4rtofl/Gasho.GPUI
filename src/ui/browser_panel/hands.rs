// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the mouse, the keys and an IME do in a page drawn as an image, told as gasho-daemon takes it: of the
//! IntegratedBrowser's, and of the HTML in a reply ([`super::super::reply_html`]). One character goes one way alone: a
//! key's own as a key, what an IME commits and a paste as text.

use std::ops::Range;
use std::time::Duration;

use gasho_gpui::browser::input::{Button, Key, KeyAction, Modifier, MouseAction, Pace};
use gasho_gpui::browser::{Input, PageSpace};
use gpui::{
    KeyDownEvent, KeyUpEvent, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point,
    ScrollEvent, Task, px,
};

use super::super::{APPLE, secondary_modifier};

/// How often the mouse's moves and the wheel are sent.
pub(in crate::ui) const FRAME: Duration = Duration::from_millis(16);
/// What a line of the wheel scrolls, as Chromium's on Windows.
const LINE: Pixels = px(100. / 3.);
/// The most text gasho-hub passes on at once.
const MAX_TEXT: usize = 64 * 1024;

pub(in crate::ui) fn at(position: Point<Pixels>) -> (f32, f32) {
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

fn mouse(action: MouseAction, (x, y): (f32, f32), pressed: Option<(Button, usize)>, modifiers: Vec<Modifier>) -> Input {
    Input::Mouse {
        action,
        x,
        y,
        button: pressed.map(|(button, _)| button),
        clicks: pressed.map(|(_, clicks)| clicks.clamp(1, 3) as u8),
        modifiers,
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

/// The text pasted from the clipboard, as it goes to a page; the text of why it does not.
pub(in crate::ui) fn pasted(text: &str) -> Result<String, &'static str> {
    let text = text.replace("\r\n", "\n");
    if text.len() > MAX_TEXT {
        Err("browser-paste-too-long")
    } else {
        Ok(text)
    }
}

/// What takes the text selected in a page away.
pub(in crate::ui) fn deletes() -> [Input; 2] {
    [KeyAction::Down, KeyAction::Up].map(|action| key(action, Key::new("backspace", None, &[]), false, vec![]))
}

/// What a key that goes down while a page has the keys does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::ui) enum Does {
    /// It is not the page's: the app's, the system's, or the IME's, which gives it back as text.
    Nothing,
    /// The text selected in the page is copied; `cut`, it goes from it.
    Copy {
        cut: bool,
    },
    Paste,
    /// It is pressed in the page ([`Hands::key_down`]).
    Pressed,
}

/// What is held in a page, and what done in it is still to be sent.
#[derive(Default)]
pub(in crate::ui) struct Hands {
    pub(in crate::ui) pace: Pace,
    pub(in crate::ui) pacing: Option<Task<()>>,
    /// What an IME composes in the page, and what it selects of it, in UTF-16 units.
    pub(in crate::ui) composing: Option<(String, Range<usize>)>,
    /// The keys held in the page, by gpui's name.
    held: Vec<String>,
    /// The button held in the page, and where it was last.
    pressed: Option<(Button, (f32, f32))>,
    /// The mouse is over the page.
    over: bool,
}

impl Hands {
    /// The page is another: nothing is held in it.
    pub(in crate::ui) fn elsewhere(&mut self) {
        *self = Self {
            over: self.over,
            ..Self::default()
        };
    }

    /// What lets go of all that is held in the page.
    pub(in crate::ui) fn let_go(&mut self) -> Vec<Input> {
        let mut let_go = Vec::new();
        if self.composing.take().is_some() {
            let_go.push(composed("", 0..0));
        }
        for name in std::mem::take(&mut self.held) {
            let_go.push(key(KeyAction::Up, Key::new(&name, None, &[]), false, vec![]));
        }
        if let Some((button, place)) = self.pressed.take() {
            let_go.push(mouse(MouseAction::Up, place, Some((button, 1)), vec![]));
        }
        let_go
    }

    pub(in crate::ui) fn mouse_down(&mut self, event: &MouseDownEvent, space: &PageSpace) -> Option<Input> {
        let button = button_of(event.button)?;
        let place = space.to_page(at(event.position));
        self.pressed = Some((button, place));
        Some(mouse(
            MouseAction::Down,
            place,
            Some((button, event.click_count)),
            held(event.modifiers),
        ))
    }

    /// The button pressed in the page is let go of, wherever that is.
    pub(in crate::ui) fn mouse_up(&mut self, event: &MouseUpEvent, space: Option<PageSpace>) -> Option<Input> {
        let button = button_of(event.button);
        let (button, last) = self.pressed.take_if(|(pressed, _)| Some(*pressed) == button)?;
        let place = space.map_or(last, |space| space.to_page(at(event.position)));
        Some(mouse(
            MouseAction::Up,
            place,
            Some((button, event.click_count)),
            held(event.modifiers),
        ))
    }

    /// The mouse moved, `over` the page or out of it: a drag from the page goes on out of it.
    pub(in crate::ui) fn mouse_moved(
        &mut self,
        event: &MouseMoveEvent,
        over: bool,
        space: &PageSpace,
    ) -> Option<Input> {
        let place = space.to_page(at(event.position));
        if let Some((_, last)) = &mut self.pressed {
            *last = place;
        }
        let was = std::mem::replace(&mut self.over, over);
        let action = if over || self.pressed.is_some() {
            MouseAction::Move
        } else if was {
            MouseAction::Leave
        } else {
            return None;
        };
        Some(mouse(action, place, None, held(event.modifiers)))
    }

    pub(in crate::ui) fn key_does(&self, event: &KeyDownEvent) -> Does {
        // It goes to the IME, or comes back as text.
        if self.composing.is_some() || event.prefer_character_input {
            return Does::Nothing;
        }
        let (name, modifiers) = (event.keystroke.key.as_str(), event.keystroke.modifiers);
        if secondary_modifier(modifiers) && !modifiers.alt {
            match name {
                "v" => return Does::Paste,
                "c" | "x" => return Does::Copy { cut: name == "x" },
                _ => {}
            }
        }
        // ⌘ is the app's and the system's, but for what it does in a text on a Mac.
        let edits = matches!(
            name,
            "a" | "z" | "left" | "right" | "up" | "down" | "backspace" | "delete"
        );
        if modifiers.platform && !(APPLE && edits) {
            Does::Nothing
        } else {
            Does::Pressed
        }
    }

    pub(in crate::ui) fn key_down(&mut self, event: &KeyDownEvent) -> Input {
        let keystroke = &event.keystroke;
        if !self.held.contains(&keystroke.key) {
            self.held.push(keystroke.key.clone());
        }
        let modifiers = held(keystroke.modifiers);
        let pressed = Key::new(&keystroke.key, keystroke.key_char.as_deref(), &modifiers);
        key(KeyAction::Down, pressed, event.is_held, modifiers)
    }

    pub(in crate::ui) fn key_up(&mut self, event: &KeyUpEvent) -> Option<Input> {
        let name = &event.keystroke.key;
        let index = self.held.iter().position(|held| held == name)?;
        self.held.remove(index);
        let modifiers = held(event.keystroke.modifiers);
        let let_go = Key {
            text: None,
            ..Key::new(name, event.keystroke.key_char.as_deref(), &modifiers)
        };
        Some(key(KeyAction::Up, let_go, false, modifiers))
    }

    /// `text` is put in the page, in place of what an IME composes there; empty, that goes.
    pub(in crate::ui) fn text(&mut self, text: String) -> Option<Input> {
        let composing = self.composing.take().is_some();
        if !text.is_empty() {
            Some(Input::Text { text })
        } else {
            composing.then(|| composed("", 0..0))
        }
    }

    /// What an IME composes in the page, and what it selects of it, in UTF-16 units.
    pub(in crate::ui) fn compose(&mut self, text: &str, selected: Option<Range<usize>>) -> Option<Input> {
        if text.is_empty() && self.composing.is_none() {
            return None;
        }
        let length = text.encode_utf16().count();
        let selected = selected.map_or(length..length, |range| range.start.min(length)..range.end.min(length));
        self.composing = (!text.is_empty()).then(|| (text.to_owned(), selected.clone()));
        Some(composed(text, selected))
    }
}

/// A turn of the wheel in the page.
pub(in crate::ui) fn scrolled(event: &ScrollEvent, space: &PageSpace) -> Option<Input> {
    let (x, y) = space.to_page(at(event.position));
    // gpui's are positive to the left and up.
    let (dx, dy) = space.by_page(at(event.delta.pixel_delta(LINE)));
    (dx != 0. || dy != 0.).then(|| Input::Wheel {
        x,
        y,
        dx: -dx,
        dy: -dy,
        modifiers: held(event.modifiers),
    })
}
