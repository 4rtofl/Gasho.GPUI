// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! How finely the picture of a card's solids is drawn: as it moves, as finely as is there in time for the next frame,
//! and once it is still, as finely as the screen shows.

use crate::reply_visual::model::draw::Frame;

/// The pictures drawn of a scene, the finest first: how many of its pixels one of the screen's is, and how many samples
/// across one is.
const STEPS: [(f32, usize); 6] = [(1., 2), (1., 1), (0.7, 1), (0.5, 1), (0.35, 1), (0.25, 1)];
/// The coarsest of them.
pub const COARSEST: usize = STEPS.len() - 1;

/// What drawing them may take, in seconds.
#[derive(Debug, PartialEq)]
struct Budget {
    /// How long a picture may take as they move, and once they are still.
    moving: f64,
    still: f64,
    /// The pictures drawn while it is not known how long one takes.
    first_moving: usize,
    first_still: usize,
    /// The shortest time that the clock tells.
    least: f64,
}

/// On threads of its own, beside the window's: the window waits for none of it.
const BESIDE: Budget = Budget {
    moving: 0.012,
    still: 1.,
    // A sample to a pixel.
    first_moving: 1,
    first_still: 0,
    least: 0.,
};
/// On the window's own, the web's only one: nothing else is drawn, and no finger heard, until a picture is there. As
/// they move, it takes about a third of a frame (60 a second), and leaves the rest to the window; once they are still,
/// less than is felt as a wait.
const ON_THE_WINDOW_S: Budget = Budget {
    moving: 0.006,
    still: 0.08,
    // A quarter of the samples.
    first_moving: 3,
    first_still: 3,
    // WebKit's clock goes by milliseconds.
    least: 0.001,
};

/// The most pixels a picture has, and the most on a side: what a GPU takes as one.
const MOST: f32 = 2_000_000.;
const LONGEST: f32 = 4096.;

/// The picture `step` of a scene that takes `size` pixels of the screen; none where it takes none.
pub fn frame(size: [f32; 2], step: usize) -> Option<Frame> {
    let [width, height] = size;
    if !(width >= 1. && height >= 1. && width.is_finite() && height.is_finite()) {
        return None;
    }
    let (part, smooth) = STEPS[step.min(COARSEST)];
    let fits = (LONGEST / width.max(height))
        .min((MOST / width / height).sqrt())
        .min(1.);
    let [width, height] = size.map(|side| ((side * fits * part).round() as usize).max(1));
    Some(Frame { width, height, smooth })
}

fn samples(size: [f32; 2], step: usize) -> f64 {
    frame(size, step).map_or(1., |frame| {
        (frame.width * frame.height * frame.smooth * frame.smooth) as f64
    })
}

/// What the pictures of a scene took so far.
#[derive(Clone, Debug, PartialEq)]
pub struct Pace {
    budget: &'static Budget,
    /// The picture to draw next as it moves.
    moving: usize,
    /// The one drawn last, and how long it took.
    took: Option<(usize, f64)>,
}

impl Default for Pace {
    /// Nothing is known yet.
    fn default() -> Self {
        if cfg!(target_family = "wasm") {
            Self::on_the_window_s()
        } else {
            Self::beside()
        }
    }
}

impl Pace {
    /// Of pictures drawn on threads of their own.
    pub fn beside() -> Self {
        Self::of(&BESIDE)
    }

    /// Of those drawn on the window's thread, as on the web.
    pub fn on_the_window_s() -> Self {
        Self::of(&ON_THE_WINDOW_S)
    }

    fn of(budget: &'static Budget) -> Self {
        Self {
            budget,
            moving: budget.first_moving,
            took: None,
        }
    }

    pub fn moving(&self) -> usize {
        self.moving
    }

    /// The finest picture of a still scene of `size` that is there before long.
    pub fn still(&self, size: [f32; 2]) -> usize {
        let Some((step, seconds)) = self.took else {
            return self.budget.first_still;
        };
        let each = seconds / samples(size, step);
        (0..step)
            .find(|&finer| samples(size, finer) * each <= self.budget.still)
            .unwrap_or(step)
    }

    /// The picture `step` of a scene of `size` took `seconds`, or was left after them: the next one is as much coarser
    /// as it takes to be there in time, or finer by one where that will be too.
    pub fn took(&mut self, size: [f32; 2], step: usize, seconds: f64) {
        let (seconds, moving) = (seconds.max(self.budget.least), self.budget.moving);
        self.took = Some((step, seconds));
        let as_step = |to: usize| seconds * samples(size, to) / samples(size, step);
        self.moving = (step..COARSEST)
            .find(|&coarser| as_step(coarser) <= moving)
            .unwrap_or(COARSEST);
        if step > 0 && self.moving == step && as_step(step - 1) <= moving * 0.8 {
            self.moving = step - 1;
        }
    }
}
