// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A sound as it is played: where it is, and the frames the device is given next (`output.rs`), at the speed picked and
//! as high as it was recorded. The window (`sound.rs`) and the thread that plays it share it.

use std::collections::VecDeque;
use std::f64::consts::PI;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::audio::PART;

#[cfg(test)]
mod tests;

pub(super) type Shared = Arc<Mutex<Playback>>;

pub(super) fn lock(playback: &Mutex<Playback>) -> MutexGuard<'_, Playback> {
    playback.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The left and the right.
type Frame = [f32; 2];

/// The frames of the sound a frame of the device is made of when it has other frames a second.
const TAPS: usize = 16;

pub(super) struct Playback {
    /// Its frames a second, and all of them.
    rate: u32,
    frames: u64,
    /// The frames of each part it is read by.
    part_frames: u64,
    /// The parts of it read that are near where it is, by their numbers from 0.
    parts: Vec<(u64, Vec<i16>)>,
    pub(super) playing: bool,
    /// It stays where it is while this is set, playing or not: the pictures it goes with are not there yet.
    pub(super) waits: bool,
    /// Why it stopped by itself.
    pub(super) failed: Option<String>,
    /// Of 100.
    pub(super) volume: u16,
    pub(super) speed: f64,
    /// The frame it is at, which goes on by the speed.
    at: f64,
    /// The frame after the last one taken: what is taken next goes on from it.
    follows: i64,
    /// What is taken, at the speed picked and at its own frames a second. The device is between its frames `TAPS / 2 - 1`
    /// and `TAPS / 2`, `along` of the way.
    ready: VecDeque<Frame>,
    along: f64,
}

impl Playback {
    pub(super) fn new(rate: u32, frames: u64) -> Self {
        Self::in_parts(rate, frames, PART)
    }

    /// A sound read by parts of `part_frames` frames.
    pub(super) fn in_parts(rate: u32, frames: u64, part_frames: u64) -> Self {
        let mut playback = Self {
            rate,
            frames,
            part_frames,
            parts: Vec::new(),
            playing: false,
            waits: false,
            failed: None,
            volume: 100,
            speed: 1.,
            at: 0.,
            follows: 0,
            ready: VecDeque::new(),
            along: 0.,
        };
        playback.go_to(0);
        playback
    }

    /// `seconds` of silence, all read: what goes by its time has no sound.
    pub(super) fn silent(seconds: f64) -> Self {
        const RATE: u32 = 1000;
        let frames = (seconds * f64::from(RATE)).ceil() as u64;
        let mut playback = Self::in_parts(RATE, frames, frames.max(1));
        playback.keep(0, Vec::new());
        playback
    }

    #[cfg(target_os = "linux")]
    pub(super) fn rate(&self) -> u32 {
        self.rate
    }

    /// How long it is, in seconds.
    pub(super) fn length(&self) -> f64 {
        self.frames as f64 / f64::from(self.rate)
    }

    /// Where it is, in seconds.
    pub(super) fn at(&self) -> f64 {
        self.at / f64::from(self.rate)
    }

    /// Plays from where it is, or from its start once it ended.
    pub(super) fn play(&mut self) {
        if self.at >= self.frames as f64 {
            self.go_to(0);
        }
        self.failed = None;
        self.playing = true;
    }

    pub(super) fn pause(&mut self) {
        self.playing = false;
    }

    pub(super) fn fail(&mut self, why: String) {
        self.playing = false;
        self.failed = Some(why);
    }

    /// Goes to `seconds` from its start, or to its nearest end.
    pub(super) fn seek(&mut self, seconds: f64) {
        self.go_to((seconds * f64::from(self.rate)).round() as u64);
    }

    fn go_to(&mut self, frame: u64) {
        let frame = frame.min(self.frames);
        self.at = frame as f64;
        self.follows = frame as i64;
        self.along = 0.;
        self.ready.clear();
        self.ready.extend([[0.; 2]; TAPS / 2 - 1]);
    }

    /// The part it is in.
    pub(super) fn part(&self) -> u64 {
        self.at as u64 / self.part_frames
    }

    fn has(&self, part: u64) -> bool {
        self.parts.iter().any(|(kept, _)| *kept == part)
    }

    /// The part to be read next: the one it is in, or the one after.
    pub(super) fn wanted(&self) -> Option<u64> {
        let last = self.frames.saturating_sub(1) / self.part_frames;
        (self.part()..=last).take(2).find(|&part| !self.has(part))
    }

    /// Keeps the part `part`, read, and of the others those beside the one it is in.
    pub(super) fn keep(&mut self, part: u64, samples: Vec<i16>) {
        let near = self.part();
        self.parts.retain(|(kept, _)| *kept != part && kept.abs_diff(near) <= 1);
        self.parts.push((part, samples));
    }

    /// Fills `out` with what a device of so many `channels` and of `rate` frames a second plays next: silence while it is
    /// paused or waits, and while the part it is in is being read.
    pub(super) fn fill(&mut self, out: &mut [f32], channels: usize, rate: u32) {
        out.fill(0.);
        let volume = f32::from(self.volume) / 100.;
        for frame in out.chunks_exact_mut(channels.max(1)) {
            if !self.playing || self.waits {
                return;
            }
            let Some(sides) = self.next(rate.max(1)) else {
                return;
            };
            let [left, right] = sides.map(|side| side * volume);
            match frame {
                [one] => *one = (left + right) / 2.,
                [first, second, ..] => (*first, *second) = (left, right),
                [] => {}
            }
        }
    }

    fn next(&mut self, rate: u32) -> Option<Frame> {
        loop {
            if self.ready.len() < TAPS {
                self.take()?;
            } else if self.along >= 1. {
                self.ready.pop_front();
                self.along -= 1.;
            } else {
                break;
            }
        }
        let frame = if rate == self.rate {
            self.ready[TAPS / 2 - 1]
        } else {
            self.between(f64::from(rate) / f64::from(self.rate))
        };
        self.along += f64::from(self.rate) / f64::from(rate);
        Some(frame)
    }

    /// The sound where the device is between two of its frames, by a windowed sinc. `rates` is the device's frames a
    /// second over its own: what is too high for a device of fewer is left out.
    fn between(&self, rates: f64) -> Frame {
        let mut sum = [0.; 2];
        let mut weights = 0.;
        for (i, frame) in self.ready.iter().take(TAPS).enumerate() {
            let away = i as f64 - (TAPS / 2 - 1) as f64 - self.along;
            let turn = PI * away * rates.min(1.);
            let sinc = if turn.abs() < 1e-9 { 1. } else { turn.sin() / turn };
            let window = 0.5 + 0.5 * (PI * away / (TAPS / 2) as f64).cos();
            let weight = (sinc * window) as f32;
            sum[0] += frame[0] * weight;
            sum[1] += frame[1] * weight;
            weights += weight;
        }
        sum.map(|side| side / weights)
    }

    /// Takes the next 20ms to be played: none when it ended, which stops it, or while they are being read.
    ///
    /// At another speed than its own, what goes on from the last ones fades into the frames near where it is now that are
    /// most like them (WSOLA): its waves are left out or played again whole, and it stays as high as it was.
    fn take(&mut self) -> Option<()> {
        if self.at >= self.frames as f64 {
            self.at = self.frames as f64;
            self.playing = false;
            return None;
        }
        let count = i64::from(self.rate / 50).max(1);
        let near = count / 2;
        let last = (self.at as u64 + (2 * count + near) as u64).min(self.frames - 1);
        if !(self.part()..=last / self.part_frames).all(|part| self.has(part)) {
            return None;
        }
        let from = if self.speed == 1. {
            self.at = self.follows as f64;
            self.follows
        } else {
            self.most_alike(count, near)
        };
        for i in 0..count {
            let mut frame = self.frame(from + i);
            if from != self.follows {
                let before = self.frame(self.follows + i);
                let share = (0.5 - 0.5 * (PI * (i as f64 + 0.5) / count as f64).cos()) as f32;
                for (side, before) in frame.iter_mut().zip(before) {
                    *side = before + (*side - before) * share;
                }
            }
            self.ready.push_back(frame);
        }
        self.follows = from + count;
        self.at += count as f64 * self.speed;
        Some(())
    }

    /// The frame, `near` where it is or nearer, from which `count` frames are most like those that go on from the last
    /// ones taken.
    fn most_alike(&self, count: i64, near: i64) -> i64 {
        // Eight frames a millisecond tell how a sound goes. The best of them is then looked for more closely.
        let step = (self.rate / 8000).max(1) as usize;
        let alike = |from: i64| {
            let (mut both, mut own) = (0_f32, 1e-9_f32);
            for i in (0..count).step_by(step) {
                let [goes_on, other] = [self.follows, from].map(|from| self.frame(from + i).iter().sum::<f32>());
                both += goes_on * other;
                own += other * other;
            }
            both / own.sqrt()
        };
        let best = |around: i64, away: i64, step: usize| {
            (around - away..=around + away)
                .step_by(step)
                .map(|from| (alike(from), from))
                .max_by(|one, other| one.0.total_cmp(&other.0))
                .map_or(around, |(_, from)| from)
        };
        best(best(self.at as i64, near, step), step as i64, 1)
    }

    /// The frame `frame` of the sound, silent where it has none or none is read.
    fn frame(&self, frame: i64) -> Frame {
        let Ok(frame) = u64::try_from(frame) else {
            return [0.; 2];
        };
        let at = (frame % self.part_frames) as usize * 2;
        let part = (self.parts.iter()).find(|(part, _)| *part == frame / self.part_frames);
        match part.and_then(|(_, samples)| samples.get(at..at + 2)) {
            Some(&[left, right]) => [left, right].map(|side| f32::from(side) / 32_768.),
            _ => [0.; 2],
        }
    }
}
