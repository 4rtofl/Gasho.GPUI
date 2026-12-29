// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the mouse, the wheel, the keys and an IME do in the page, as `browser.input` tells it.

use serde::Serialize;

#[derive(Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Input {
    Mouse {
        action: MouseAction,
        x: f32,
        y: f32,
        #[serde(skip_serializing_if = "Option::is_none")]
        button: Option<Button>,
        #[serde(skip_serializing_if = "Option::is_none")]
        clicks: Option<u8>,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        modifiers: Vec<Modifier>,
    },
    /// Right and down are positive.
    Wheel {
        x: f32,
        y: f32,
        dx: f32,
        dy: f32,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        modifiers: Vec<Modifier>,
    },
    Key {
        action: KeyAction,
        #[serde(flatten)]
        key: Key,
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        repeat: bool,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        modifiers: Vec<Modifier>,
    },
    /// Text put in: an IME's, or a paste.
    Text { text: String },
    /// All an IME is composing; empty, it gives it up. The offsets are in UTF-16 units of `text`.
    #[serde(rename_all = "camelCase")]
    Compose {
        text: String,
        selection_start: usize,
        selection_end: usize,
    },
}

// Its kind alone: what is typed may be a password, and no log keeps it.
impl std::fmt::Debug for Input {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Mouse { .. } => "Mouse",
            Self::Wheel { .. } => "Wheel",
            Self::Key { .. } => "Key",
            Self::Text { .. } => "Text",
            Self::Compose { .. } => "Compose",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum MouseAction {
    Move,
    Down,
    Up,
    Leave,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum KeyAction {
    Down,
    Up,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Button {
    Left,
    Middle,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Modifier {
    Alt,
    Ctrl,
    Meta,
    Shift,
}

/// A key as the DOM's `KeyboardEvent` names it, and the text it types.
#[derive(Clone, PartialEq, Eq, Serialize)]
pub struct Key {
    pub key: String,
    pub code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

impl Key {
    /// The key `name` (gpui's: "a", "enter", "left") typing `typed`, with `modifiers` held.
    pub fn new(name: &str, typed: Option<&str>, modifiers: &[Modifier]) -> Self {
        let held = |modifier| modifiers.contains(&modifier);
        let named = |key: &str, code: &str, text: Option<&str>| Self {
            key: key.into(),
            code: code.into(),
            text: text
                .filter(|_| !held(Modifier::Ctrl) && !held(Modifier::Meta) && !held(Modifier::Alt))
                .map(Into::into),
        };
        let same = |key: &str| named(key, key, None);
        match name {
            "enter" => return named("Enter", "Enter", Some("\r")),
            "space" => return named(" ", "Space", Some(" ")),
            "tab" => return same("Tab"),
            "escape" => return same("Escape"),
            "backspace" => return same("Backspace"),
            "delete" => return same("Delete"),
            "insert" => return same("Insert"),
            "home" => return same("Home"),
            "end" => return same("End"),
            "pageup" => return same("PageUp"),
            "pagedown" => return same("PageDown"),
            "left" => return same("ArrowLeft"),
            "right" => return same("ArrowRight"),
            "up" => return same("ArrowUp"),
            "down" => return same("ArrowDown"),
            "menu" => return same("ContextMenu"),
            _ => {}
        }
        if name.len() > 1 && name.starts_with('f') && name[1..].bytes().all(|b| b.is_ascii_digit()) {
            return same(&name.to_uppercase());
        }
        let plain = if held(Modifier::Shift) {
            name.to_uppercase()
        } else {
            name.to_owned()
        };
        // A control character is no text.
        let typed = typed.filter(|text| !text.is_empty() && !text.chars().any(char::is_control));
        // Alt alone types nothing in Chromium, but for the characters a Mac's Option gives.
        let text = typed
            .filter(|text| !held(Modifier::Ctrl) && !held(Modifier::Meta) && (!held(Modifier::Alt) || **text != plain));
        Self {
            key: typed.map_or_else(|| plain.clone(), Into::into),
            code: code(name).to_owned(),
            text: text.map(Into::into),
        }
    }
}

/// The key of a US keyboard that types `name`, with Shift or without it.
fn code(name: &str) -> &'static str {
    const LETTERS: [&str; 26] = [
        "KeyA", "KeyB", "KeyC", "KeyD", "KeyE", "KeyF", "KeyG", "KeyH", "KeyI", "KeyJ", "KeyK", "KeyL", "KeyM", "KeyN",
        "KeyO", "KeyP", "KeyQ", "KeyR", "KeyS", "KeyT", "KeyU", "KeyV", "KeyW", "KeyX", "KeyY", "KeyZ",
    ];
    let mut chars = name.chars();
    let (Some(char), None) = (chars.next(), chars.next()) else {
        return "Unidentified";
    };
    match char {
        'a'..='z' => LETTERS[usize::from(char as u8 - b'a')],
        'A'..='Z' => LETTERS[usize::from(char as u8 - b'A')],
        '1' | '!' => "Digit1",
        '2' | '@' => "Digit2",
        '3' | '#' => "Digit3",
        '4' | '$' => "Digit4",
        '5' | '%' => "Digit5",
        '6' | '^' => "Digit6",
        '7' | '&' => "Digit7",
        '8' | '*' => "Digit8",
        '9' | '(' => "Digit9",
        '0' | ')' => "Digit0",
        '-' | '_' => "Minus",
        '=' | '+' => "Equal",
        '[' | '{' => "BracketLeft",
        ']' | '}' => "BracketRight",
        '\\' | '|' => "Backslash",
        ';' | ':' => "Semicolon",
        '\'' | '"' => "Quote",
        '`' | '~' => "Backquote",
        ',' | '<' => "Comma",
        '.' | '>' => "Period",
        '/' | '?' => "Slash",
        _ => "Unidentified",
    }
}

impl Input {
    /// Whether `next`, a move or a turn of the wheel, goes with this one that waits: turns with other keys held do not
    /// add up.
    fn follows(&self, next: &Self) -> bool {
        match (self, next) {
            (Self::Mouse { .. }, Self::Mouse { .. }) => true,
            (Self::Wheel { modifiers, .. }, Self::Wheel { modifiers: held, .. }) => modifiers == held,
            _ => false,
        }
    }
}

/// Sends the mouse's moves and the wheel once a frame, and all the rest at once, in the order they came.
#[derive(Debug, Default)]
pub struct Pace {
    /// The frame's have gone: what comes waits for [`Self::tick`].
    running: bool,
    waiting: Vec<Input>,
}

impl Pace {
    /// `input` came: what goes now.
    pub fn push(&mut self, input: Input) -> Vec<Input> {
        let paced = matches!(
            input,
            Input::Mouse {
                action: MouseAction::Move,
                ..
            } | Input::Wheel { .. }
        );
        if !paced {
            let mut now = std::mem::take(&mut self.waiting);
            now.push(input);
            return now;
        }
        if !self.running {
            self.running = true;
            return vec![input];
        }
        let same = self.waiting.iter_mut().find(|waiting| waiting.follows(&input));
        match (same, input) {
            (
                Some(Input::Wheel { x, y, dx, dy, .. }),
                Input::Wheel {
                    x: to_x,
                    y: to_y,
                    dx: by_x,
                    dy: by_y,
                    ..
                },
            ) => {
                (*x, *y) = (to_x, to_y);
                *dx += by_x;
                *dy += by_y;
            }
            (Some(waiting), input) => *waiting = input,
            (None, input) => self.waiting.push(input),
        }
        Vec::new()
    }

    /// Whether [`Self::tick`] is to be called a frame from now.
    pub fn running(&self) -> bool {
        self.running
    }

    /// A frame went by: what goes now. With nothing, the next that comes goes at once.
    pub fn tick(&mut self) -> Vec<Input> {
        self.running = !self.waiting.is_empty();
        std::mem::take(&mut self.waiting)
    }
}
