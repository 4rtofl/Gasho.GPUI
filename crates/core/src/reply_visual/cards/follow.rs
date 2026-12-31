// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Numbers that go to where they are set little by little: the places and the sizes in a card's drawing and its plots,
//! as a value of the card changes.

/// How long a number takes to come within 1/e of where it goes, in seconds.
const TIME: f64 = 0.09;

/// The numbers of a drawing as they are shown.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Follow {
    /// What the numbers are of: those of another drawing are not gone to, but shown at once.
    of: u64,
    shown: Vec<f64>,
}

impl Follow {
    /// Shows `to`, the numbers of `of`, at once.
    pub fn jump(&mut self, of: u64, to: &[f64]) {
        self.of = of;
        self.shown.clear();
        self.shown.extend_from_slice(to);
    }

    /// Goes on to `to`, the numbers of `of`, for `seconds`. Whether they are still on their way.
    pub fn go(&mut self, of: u64, to: &[f64], seconds: f64) -> bool {
        if self.of != of || self.shown.len() != to.len() {
            self.jump(of, to);
            return false;
        }
        let part = 1. - (-seconds.max(0.) / TIME).exp();
        let mut moving = false;
        for (shown, to) in self.shown.iter_mut().zip(to) {
            let left = to - *shown;
            // One too far to go is there at once: a part of a way without an end is no number.
            if !left.is_finite() || left.abs() <= 1e-3 * to.abs().max(1.) {
                *shown = *to;
            } else {
                *shown += left * part;
                moving = true;
            }
        }
        moving
    }

    pub fn shown(&self) -> &[f64] {
        &self.shown
    }
}
