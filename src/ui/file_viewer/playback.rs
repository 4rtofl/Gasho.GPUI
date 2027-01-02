// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A sound as it is played: where it is, and the frames the device is given next (`ui/sound_output.rs`), at the speed
//! picked and as high as it was recorded. The window (`sound.rs`) and the thread that plays it share it.

use std::collections::VecDeque;
use std::f64::consts::PI;
use std::sync::{Arc, Mutex};

use gasho_gpui::i18n;

use super::audio::PART;
use crate::ui::sound_output::{Source, Unplayed};

#[cfg(test)]
mod tests;

pub(super) type Shared = Arc<Mutex<Playback>>;

/// Why a sound stopped by itself: by its kind, as the language changes while the app runs.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Failed {
    Device(Unplayed),
    /// The next part of it is not read: the id of the text that says why.
    Unread(String),
}

impl Failed {
    pub(super) fn text(&self) -> String {
        match self {
            Self::Device(why) => why.text(),
            Self::Unread(id) => i18n::text(id).into_owned(),
        }
    }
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
    /// Until it is paused, or the device has played its end.
    pub(super) playing: bool,
    /// It is being dragged along, silent until it is let go.
    dragged: bool,
    /// It stays where it is while this is set, playing or not: the pictures it goes with are not there yet.
    pub(super) stands: bool,
    /// Why it stopped by itself.
    pub(super) failed: Option<Failed>,
    /// Of 100.
    pub(super) volume: u16,
    pub(super) speed: f64,
    /// The frame it is taken from next, which goes on by the speed.
    at: f64,
    /// The frame that is heard: those between them are ready, or held by the device.
    heard: f64,
    /// The frame after the last one taken: what is taken next goes on from it.
    follows: i64,
    /// What is taken, at the speed picked and at its own frames a second. The device is between its frames `TAPS / 2 - 1`
    /// and `TAPS / 2`, `along` of the way.
    ready: VecDeque<Frame>,
    along: f64,
    /// The silent frames the device was given after its end.
    after: usize,
    /// The frames of the sound the device was given since it was taken elsewhere.
    given: usize,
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
            dragged: false,
            stands: false,
            failed: None,
            volume: 100,
            speed: 1.,
            at: 0.,
            heard: 0.,
            follows: 0,
            ready: VecDeque::new(),
            along: 0.,
            after: 0,
            given: 0,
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

    /// A sound all read, which plays from its start.
    pub(super) fn whole(rate: u32, samples: Vec<i16>) -> Self {
        let frames = samples.len() as u64 / 2;
        let mut playback = Self::in_parts(rate, frames, frames.max(1));
        playback.keep(0, samples);
        playback.play();
        playback
    }

    /// How long it is, in seconds.
    pub(super) fn length(&self) -> f64 {
        self.frames as f64 / f64::from(self.rate)
    }

    /// Where it is, in seconds.
    pub(super) fn at(&self) -> f64 {
        self.heard / f64::from(self.rate)
    }

    /// Plays from what was heard last, or from its start once it ended: what the device had yet to play as it was let go
    /// was not heard.
    pub(super) fn play(&mut self) {
        if self.at >= self.frames as f64 {
            self.go_to(0);
        } else {
            self.go_to(self.heard.round() as u64);
        }
        self.failed = None;
        self.playing = true;
    }

    pub(super) fn pause(&mut self) {
        self.playing = false;
    }

    /// It stops, as the next part of it is not read: `id` is that of the text that says why.
    pub(super) fn is_unread(&mut self, id: &str) {
        self.stop(Failed::Unread(id.to_owned()));
    }

    fn stop(&mut self, why: Failed) {
        self.playing = false;
        self.failed = Some(why);
    }

    /// Goes to `seconds` from its start, or to its nearest end, where it stops at once.
    pub(super) fn seek(&mut self, seconds: f64) {
        self.go_to((seconds * f64::from(self.rate)).round() as u64);
        self.playing &= self.dragged || self.at < self.frames as f64;
    }

    /// Goes to `seconds` from its start until it is let go: silent, and without stopping at its end.
    pub(super) fn drag(&mut self, seconds: f64) {
        self.dragged = true;
        self.seek(seconds);
    }

    /// Goes on from where it was dragged to, or stops at its end.
    pub(super) fn let_go(&mut self) {
        self.dragged = false;
        self.playing &= self.at < self.frames as f64;
    }

    fn go_to(&mut self, frame: u64) {
        let frame = frame.min(self.frames);
        (self.at, self.heard) = (frame as f64, frame as f64);
        self.follows = frame as i64;
        self.along = 0.;
        self.after = 0;
        self.given = 0;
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

    /// The part to be read next: the one it is in, or the one after. None is while it is dragged along.
    pub(super) fn wanted(&self) -> Option<u64> {
        if self.dragged {
            return None;
        }
        let last = self.frames.saturating_sub(1) / self.part_frames;
        (self.part()..=last).take(2).find(|&part| !self.has(part))
    }

    /// Whether it is silent while what it plays next is being read.
    pub(super) fn waits(&self) -> bool {
        self.playing && !self.dragged && self.at < self.frames as f64 && !self.has_next()
    }

    /// Keeps the part `part`, read, and of the others those beside the one it is in.
    pub(super) fn keep(&mut self, part: u64, samples: Vec<i16>) {
        let near = self.part();
        self.parts.retain(|(kept, _)| *kept != part && kept.abs_diff(near) <= 1);
        self.parts.push((part, samples));
    }

    /// Tells what is heard as the device, of `rate` frames a second, has yet to play `held` of those it was given. It does
    /// not go back as the speed changes.
    fn hear(&mut self, rate: u32, held: usize) {
        let held = held.min(self.given + self.after).saturating_sub(self.after);
        let held = held as f64 * f64::from(self.rate) / f64::from(rate.max(1));
        let ready = if self.at < self.frames as f64 {
            self.ready.len() as f64 - (TAPS / 2 - 1) as f64 - self.along
        } else {
            0.
        };
        let heard = self.at.min(self.frames as f64) - (ready + held) * self.speed;
        self.heard = self.heard.max(heard);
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

    /// The frames it takes at once, 20ms of them, and how far from where it is it looks for those that go on best.
    fn counts(&self) -> (i64, i64) {
        let count = i64::from(self.rate / 50).max(1);
        (count, count / 2)
    }

    /// Whether what it takes next is read.
    fn has_next(&self) -> bool {
        let (count, near) = self.counts();
        let last = (self.at as u64 + (2 * count + near) as u64).min(self.frames - 1);
        (self.part()..=last / self.part_frames).all(|part| self.has(part))
    }

    /// Takes the next 20ms to be played: none when it ended, or while they are being read.
    ///
    /// At another speed than its own, what goes on from the last ones fades into the frames near where it is now that are
    /// most like them (WSOLA): its waves are left out or played again whole, and it stays as high as it was.
    fn take(&mut self) -> Option<()> {
        if self.at >= self.frames as f64 {
            self.at = self.frames as f64;
            return None;
        }
        if !self.has_next() {
            return None;
        }
        let (count, near) = self.counts();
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

impl Source for Playback {
    fn rate(&self) -> u32 {
        self.rate
    }

    /// Silence while it is paused, dragged along or stands, while the part it is in is being read, and after its end. It
    /// stops once all the device holds is that last silence.
    fn fill(&mut self, out: &mut [f32], channels: usize, rate: u32, held: usize) {
        out.fill(0.);
        if self.stands {
            return;
        }
        if self.after > 0 && self.after >= held {
            self.playing = false;
            self.heard = self.frames as f64;
        }
        if !self.playing || self.dragged {
            return;
        }
        let volume = f32::from(self.volume) / 100.;
        for frame in out.chunks_exact_mut(channels.max(1)) {
            let Some(sides) = self.next(rate.max(1)) else {
                if self.at < self.frames as f64 {
                    return;
                }
                self.after += 1;
                continue;
            };
            self.given += 1;
            let [left, right] = sides.map(|side| side * volume);
            match frame {
                [one] => *one = (left + right) / 2.,
                [first, second, ..] => (*first, *second) = (left, right),
                [] => {}
            }
        }
        self.hear(rate, held);
    }

    fn fail(&mut self, why: Unplayed) {
        self.stop(Failed::Device(why));
    }
}
