// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! When what the mouse, the wheel, the keys and an IME do in the page is told.

pub use gasho_gpui_protocol::browser::input::*;

/// Whether `next`, a move or a turn of the wheel, goes with `waiting`: turns with other keys held do not add up.
fn goes_on(waiting: &Input, next: &Input) -> bool {
    match (waiting, next) {
        (Input::Mouse { .. }, Input::Mouse { .. }) => true,
        (Input::Wheel { modifiers, .. }, Input::Wheel { modifiers: held, .. }) => modifiers == held,
        _ => false,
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
        let same = self.waiting.iter_mut().find(|waiting| goes_on(waiting, &input));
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
