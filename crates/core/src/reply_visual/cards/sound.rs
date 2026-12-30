// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The waves of a card's sound (`Sound` and its `Note`s), a few frames at a time as a device asks for them. No device is
//! known here.
//!
//! The notes are an agent's, and are not trusted: a [`Score`] has none that is no number, too high, too many or too
//! long, and what a frame takes is so bounded.

use std::f64::consts::TAU;

use g2rusl::limits::{NOTES, SOUND_SECONDS};
use g2rusl::tree::{Note, Sound, Wave};

/// The furthest from 0 a sample is, of 1.
pub const LOUDEST: f32 = 0.5;
/// How long a note takes to come in and to go out, in seconds: at once is heard as a click.
const COMES: f64 = 0.006;
const GOES: f64 = 0.02;
/// How long one sound takes to turn into another.
const TURN: f64 = 0.012;
/// The shortest a sound is, for one that repeats.
const SHORTEST: f64 = 0.05;
/// How many frames are made at once.
const CHUNK: usize = 256;

/// A sound to be played.
#[derive(Clone, Debug)]
pub struct Score {
    tones: Vec<Tone>,
    seconds: f64,
    repeats: bool,
}

#[derive(Clone, Debug)]
struct Tone {
    pitch: f64,
    /// In seconds from the start of the sound.
    from: f64,
    until: f64,
    wave: Wave,
    volume: f64,
    /// How fast it dies away: to 1/e in 1/`fades` of a second.
    fades: f64,
    /// Which of the sound's it is: another noise than the others'.
    order: u64,
}

impl Score {
    pub fn of(sound: &Sound) -> Self {
        let given = |note: &&Note| {
            [note.pitch, note.at, note.length, note.volume]
                .iter()
                .all(|n| n.is_finite())
                && note.pitch > 0.
        };
        let notes: Vec<&Note> = sound.notes.iter().filter(given).take(NOTES).collect();
        let ends = notes.iter().map(|note| note.at.max(0.) + note.length.max(0.));
        let seconds = (sound.length)
            .filter(|length| length.is_finite() && *length > 0.)
            .unwrap_or_else(|| ends.fold(0., f64::max))
            .clamp(SHORTEST, SOUND_SECONDS);
        let tones = notes.iter().zip(0..).map(|(note, order)| {
            let from = note.at.max(0.);
            Tone {
                pitch: note.pitch,
                from,
                // One that is cut by the end of the sound goes out before it.
                until: (from + note.length).min(seconds),
                wave: note.wave,
                volume: note.volume.clamp(0., 1.),
                fades: if note.fade { 6. / note.length.max(0.15) } else { 0. },
                order,
            }
        });
        Self {
            tones: tones.filter(|tone| tone.from < tone.until).collect(),
            seconds,
            repeats: sound.repeats,
        }
    }

    pub fn seconds(&self) -> f64 {
        self.seconds
    }

    /// Fills `out`, a [`CHUNK`] or less, with the sound from `at` on.
    ///
    /// Notes at once are made quieter by as much as they could be past the limit together, and are not cut at it.
    fn mix(&self, at: f64, rate: f64, out: &mut [f32]) {
        let mut mixed = [[0.; 2]; CHUNK];
        let frame = |seconds: f64| (((seconds - at) * rate).ceil().max(0.) as usize).min(out.len());
        for tone in &self.tones {
            let (first, end) = (frame(tone.from), frame(tone.until));
            // A wave too high for the device is heard as another.
            if first < end && tone.pitch * 2. < rate {
                tone.add(at + first as f64 / rate - tone.from, rate, &mut mixed[first..end]);
            }
        }
        for (out, [sum, most]) in out.iter_mut().zip(mixed) {
            *out = ((sum / most.max(1.)) as f32).clamp(-1., 1.) * LOUDEST;
        }
    }
}

impl Tone {
    /// Adds the note from `at` after its start on to the sums of `mixed`, and to how far they could be from 0 at most.
    fn add(&self, at: f64, rate: f64, mixed: &mut [[f64; 2]]) {
        let step = self.pitch / rate;
        let mut phase = (self.pitch * at).rem_euclid(1.);
        let (mut sin, mut cos) = (TAU * phase).sin_cos();
        let (sin_step, cos_step) = (TAU * step).sin_cos();
        let mut faded = (-self.fades * at).exp();
        let fading = (-self.fades / rate).exp();
        let long = self.until - self.from;
        let first = (at * rate).round() as u64;
        // As loud as each other to the ear.
        let volume = self.volume
            * match self.wave {
                Wave::Sine | Wave::Triangle => 1.,
                Wave::Square | Wave::Sawtooth => 0.6,
                Wave::Noise => 0.7,
            };
        for (i, [sum, most]) in mixed.iter_mut().enumerate() {
            let along = at + i as f64 / rate;
            let shape = match self.wave {
                Wave::Sine => sin,
                Wave::Triangle => 4. * ((phase + 0.75).fract() - 0.5).abs() - 1.,
                Wave::Square => {
                    let side = if phase < 0.5 { 1. } else { -1. };
                    side + rounded(phase, step) - rounded((phase + 0.5).fract(), step)
                }
                Wave::Sawtooth => 2. * phase - 1. - rounded(phase, step),
                Wave::Noise => noise(self.order, first + i as u64),
            };
            let loud = volume * faded * (along / COMES).min((long - along) / GOES).clamp(0., 1.);
            *sum += shape.clamp(-1., 1.) * loud;
            *most += loud;
            phase = (phase + step).fract();
            (sin, cos) = (sin * cos_step + cos * sin_step, cos * cos_step - sin * sin_step);
            faded *= fading;
        }
    }
}

/// What a wave that goes up from -1 to 1 at once at `phase` 0 is rounded by there (PolyBLEP): it has waves too high for
/// the device, which are heard as others.
fn rounded(phase: f64, step: f64) -> f64 {
    if phase < step {
        let along = phase / step;
        2. * along - along * along - 1.
    } else if phase > 1. - step {
        let along = (phase - 1.) / step;
        along * along + 2. * along + 1.
    } else {
        0.
    }
}

/// The frame `frame` of the noise `order` (SplitMix64), from -1 to 1.
fn noise(order: u64, frame: u64) -> f64 {
    let mut n = (frame ^ (order << 32))
        .wrapping_add(1)
        .wrapping_mul(0x9e37_79b9_7f4a_7c15);
    n = (n ^ (n >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    n = (n ^ (n >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    n ^= n >> 31;
    (n >> 11) as f64 / (1_u64 << 52) as f64 - 1.
}

/// A sound that is played.
struct Playing {
    score: Score,
    /// How far it is, in seconds: past its end, one that does not repeat is silent.
    at: f64,
    /// It was at its end before.
    again: bool,
}

impl Playing {
    fn fill(&mut self, rate: f64, out: &mut [f32]) {
        let mut from = 0;
        while from < out.len() {
            let mut count = out.len() - from;
            if self.score.repeats {
                if self.at >= self.score.seconds {
                    self.at = self.at.rem_euclid(self.score.seconds);
                    self.again = true;
                }
                let left = ((self.score.seconds - self.at) * rate).ceil() as usize;
                count = count.min(left.max(1));
            }
            self.score.mix(self.at, rate, &mut out[from..from + count]);
            self.at += count as f64 / rate;
            from += count;
        }
    }
}

/// What comes in place of what is played.
enum Next {
    Start(Score),
    /// From as far along as the one before it is.
    Change(Score),
    Stop,
}

/// What a device plays: one sound, which another takes the place of little by little.
#[derive(Default)]
pub struct Synth {
    now: Option<Playing>,
    /// What goes out as `now` comes in, and how far that is, of 1.
    before: Option<Playing>,
    turned: f64,
    next: Option<Next>,
    /// How long nothing has been played, in seconds.
    silent: f64,
}

impl Synth {
    /// Plays `score` from its start.
    pub fn start(&mut self, score: Score) {
        self.next = Some(Next::Start(score));
    }

    /// Plays `score` in place of what is played, from as far along.
    pub fn change(&mut self, score: Score) {
        self.next = match self.next.take() {
            // Not begun yet.
            Some(Next::Start(_)) => Some(Next::Start(score)),
            Some(Next::Stop) => Some(Next::Stop),
            Some(Next::Change(_)) | None => Some(Next::Change(score)),
        };
    }

    pub fn stop(&mut self) {
        self.next = Some(Next::Stop);
    }

    /// Where the sound heard now is, in seconds, which is given to the device `ahead` of that.
    pub fn at(&self, ahead: f64) -> f64 {
        let Some(playing) = self.now.as_ref().filter(|_| !matches!(self.next, Some(Next::Start(_)))) else {
            return 0.;
        };
        let (at, seconds) = (playing.at - ahead, playing.score.seconds);
        if at < 0. && playing.again {
            at.rem_euclid(seconds)
        } else {
            at.clamp(0., seconds)
        }
    }

    /// Whether the last of a sound that does not repeat was heard.
    pub fn has_ended(&self, ahead: f64) -> bool {
        self.next.is_none()
            && (self.now.as_ref())
                .is_some_and(|playing| !playing.score.repeats && playing.at - ahead >= playing.score.seconds)
    }

    /// Whether nothing is played, and the last of what was is heard.
    pub fn is_silent(&self, ahead: f64) -> bool {
        self.next.is_none() && self.now.is_none() && self.before.is_none() && self.silent >= ahead
    }

    /// Fills `out` with what a device of so many `channels` and of `rate` frames a second plays next: the first two of
    /// them have the sound.
    pub fn fill(&mut self, out: &mut [f32], channels: usize, rate: u32) {
        out.fill(0.);
        let (channels, rate) = (channels.max(1), f64::from(rate.max(1)));
        for part in out.chunks_mut(CHUNK * channels) {
            let mut mixed = [0.; CHUNK];
            let mixed = &mut mixed[..part.len().div_ceil(channels)];
            self.next(rate, mixed);
            for (frame, side) in part.chunks_mut(channels).zip(mixed) {
                frame.iter_mut().take(2).for_each(|out| *out = *side);
            }
        }
    }

    fn next(&mut self, rate: f64, out: &mut [f32]) {
        self.turn();
        let is_silent = self.now.is_none() && self.before.is_none();
        if let Some(now) = &mut self.now {
            now.fill(rate, out);
        }
        let seconds = out.len() as f64 / rate;
        if let Some(before) = &mut self.before {
            let mut old = [0.; CHUNK];
            let old = &mut old[..out.len()];
            before.fill(rate, old);
            for (i, (out, old)) in out.iter_mut().zip(old).enumerate() {
                let share = (self.turned + i as f64 / rate / TURN).min(1.) as f32;
                *out = *old + (*out - *old) * share;
            }
            self.turned += seconds / TURN;
            if self.turned >= 1. {
                self.before = None;
            }
        }
        if is_silent {
            self.silent += seconds;
        }
    }

    /// Begins with what comes next, once what is played has come in: of what is asked for as it does, the last.
    fn turn(&mut self) {
        if self.before.is_some() {
            return;
        }
        let Some(next) = self.next.take() else { return };
        self.before = self.now.take();
        self.turned = 0.;
        self.silent = 0.;
        self.now = match next {
            Next::Stop => None,
            Next::Start(score) => Some(Playing {
                score,
                at: 0.,
                again: false,
            }),
            Next::Change(score) => self.before.as_ref().map(|before| Playing {
                at: before.at / before.score.seconds * score.seconds,
                again: before.again,
                score,
            }),
        };
    }
}
