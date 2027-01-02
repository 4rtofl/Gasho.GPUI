// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The clap of the easter egg, as gasho-web plays it (`lib/clap.ts`): the recording is "HandClap1.wav" by Landau00 on
//! Freesound (CC0; <https://freesound.org/people/Landau00/sounds/463687/>), its MP3 preview as it is. The silence it starts
//! with is left out, and its loudness evened out, as it is read.

use std::time::Duration;

use crate::ui::file_viewer;
use crate::ui::sound_output::Output;

#[cfg(test)]
mod tests;

const RECORDING: &[u8] = include_bytes!("../../../assets/sounds/clap.mp3");
/// How loud its loudest sample is played (1: as loud as can be), made at most this many times louder than recorded.
const LOUDNESS: f32 = 0.7;
const MAX_GAIN: f32 = 4.;
/// Played from this long (in seconds) before the sound starts, so that its attack is not cut.
const LEAD_IN: f32 = 0.002;

pub(super) struct Clap {
    rate: u32,
    /// The left and the right.
    frames: Vec<[f32; 2]>,
}

/// Where the sound of `frames` starts (the first at a tenth of the loudest or more, on either side), and its loudest.
fn sound_start(frames: &[[f32; 2]]) -> (usize, f32) {
    let loud = |[left, right]: &[f32; 2]| left.abs().max(right.abs());
    let peak = frames.iter().map(loud).fold(0., f32::max);
    let start = (frames.iter())
        .position(|frame| peak > 0. && loud(frame) >= peak / 10.)
        .unwrap_or(0);
    (start, peak)
}

/// How many times louder than recorded a sound whose loudest is `peak` is played.
fn loudness(peak: f32) -> f32 {
    if peak > 0. { (LOUDNESS / peak).min(MAX_GAIN) } else { 1. }
}

impl Clap {
    /// Takes a moment: not on the window's thread.
    pub(super) fn read() -> Option<Self> {
        let (rate, samples) = file_viewer::whole_sound(RECORDING.to_vec())?;
        let frames: Vec<[f32; 2]> = (samples.as_chunks().0.iter())
            .map(|sides: &[i16; 2]| sides.map(|side| f32::from(side) / 32_768.))
            .collect();
        Some(Self::of(rate, &frames))
    }

    fn of(rate: u32, frames: &[[f32; 2]]) -> Self {
        let (start, peak) = sound_start(frames);
        let from = start.saturating_sub((LEAD_IN * rate as f32) as usize);
        let gain = loudness(peak);
        Self {
            rate,
            frames: frames[from..]
                .iter()
                .map(|frame| frame.map(|side| side * gain))
                .collect(),
        }
    }

    pub(super) fn length(&self) -> Duration {
        Duration::from_secs_f32(self.frames.len() as f32 / self.rate as f32)
    }

    /// Plays it, until what is returned is dropped. Where nothing can play it, it is not heard, and nothing else happens.
    pub(super) fn play(&self) -> Output {
        let samples = (self.frames.iter().flatten())
            .map(|side| (side * 32_767.) as i16)
            .collect();
        Output::open(file_viewer::played_once(self.rate, samples))
    }
}
