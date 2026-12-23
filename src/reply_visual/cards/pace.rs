// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! How finely the picture of a card's solids is drawn: as it moves, as finely as is there in time for the next frame,
//! and once it is still, as finely as the screen shows.

use crate::reply_visual::model::draw::Frame;

#[cfg(test)]
mod tests;

/// The pictures drawn of a scene, the finest first: how many of its pixels one of the screen's is, and how many samples
/// across one is.
const STEPS: [(f32, usize); 6] = [(1., 2), (1., 1), (0.7, 1), (0.5, 1), (0.35, 1), (0.25, 1)];
/// The coarsest of them.
pub const COARSEST: usize = STEPS.len() - 1;
/// How long a picture may take as it moves, and once it is still, in seconds.
const MOVING: f64 = 0.012;
const STILL: f64 = 1.;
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
    /// The picture to draw next as it moves.
    moving: usize,
    /// The one drawn last, and how long it took.
    took: Option<(usize, f64)>,
}

impl Default for Pace {
    /// Nothing is known: with a sample to a pixel.
    fn default() -> Self {
        Self { moving: 1, took: None }
    }
}

impl Pace {
    pub fn moving(&self) -> usize {
        self.moving
    }

    /// The finest picture of a still scene of `size` that is there before long.
    pub fn still(&self, size: [f32; 2]) -> usize {
        let Some((step, seconds)) = self.took else {
            return 0;
        };
        let each = seconds / samples(size, step);
        (0..step)
            .find(|&finer| samples(size, finer) * each <= STILL)
            .unwrap_or(step)
    }

    /// The picture `step` of a scene of `size` took `seconds`, or was left after them: the next one is as much coarser
    /// as it takes to be there in time, or finer by one where that will be too.
    pub fn took(&mut self, size: [f32; 2], step: usize, seconds: f64) {
        self.took = Some((step, seconds));
        let as_step = |to: usize| seconds * samples(size, to) / samples(size, step);
        self.moving = (step..COARSEST)
            .find(|&coarser| as_step(coarser) <= MOVING)
            .unwrap_or(COARSEST);
        if step > 0 && self.moving == step && as_step(step - 1) <= MOVING * 0.8 {
            self.moving = step - 1;
        }
    }
}
