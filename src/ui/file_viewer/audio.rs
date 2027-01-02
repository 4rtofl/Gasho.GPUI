// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The sound of an mp3, wav, m4a or flac file, as symphonia reads it, in the process that reads a file (`reader.rs`).
//! Part 0 of the file is how long the sound is and how loud all along; each part after it, [`PART`] frames to be
//! played (`playback.rs`), as the whole of a long one would fill the memory.

use std::cell::OnceCell;
use std::io::Cursor;
use std::ops::Range;
use std::time::{Duration, Instant};

use symphonia::core::codecs::audio::well_known::{CODEC_ID_AAC, CODEC_ID_MP3};
use symphonia::core::codecs::audio::{AudioCodecId, AudioCodecParameters, AudioDecoder, AudioDecoderOptions};
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, FormatReader, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::packet::Packet;
use symphonia::core::units::TimeBase;

use self::mend::mend;
use super::formats::Contents;

mod mend;
#[cfg(test)]
mod tests;

/// The frames of a part: 22 seconds of the 48,000 a second most sounds have at most.
pub(super) const PART: u64 = 1 << 20;
/// How many frames before the first one asked for are decoded: an mp3 and an m4a have in a packet some of what the next
/// ones need.
const LEAD: u64 = 40_000;
/// The most peaks the waveform is drawn from.
const MAX_PEAKS: usize = 2048;
/// How long a sound is decoded for its waveform, which is waited for before it can be played.
const DRAWN_WITHIN: Duration = Duration::from_secs(3);
/// How many frames in a row of one that takes longer are decoded, or are not: more than what an mp3's packets need of
/// those before them.
const RUN: u64 = 20_000;
/// The most frames a second a sound has: a file that tells more is broken, and 20ms of it would fill the app's memory.
pub(super) const MAX_RATE: u32 = 768_000;
/// The frames of each packet of an AAC sound, as an m4a's.
const AAC_FRAMES: u64 = 1024;
/// The ticks a second the packets of an mp3 are measured in: a whole number of them is a frame at any rate of an mp3.
const MP3_TICKS: u32 = 14_112_000;
/// How many frames before a packet its first ones are made of too, where its rate is not the sound's: as many of the
/// highest rate of an mp3 as one of the lowest lasts.
pub(super) const BEFORE: usize = 6;
/// The id of what is said of a sound that cannot be read.
const BROKEN: &str = "viewer-sound-broken";

pub(super) fn read(bytes: Vec<u8>, part: usize) -> Contents {
    let read = match part.checked_sub(1) {
        None => facts(bytes),
        Some(part) => {
            let from = (part as u64).saturating_mul(PART);
            samples(bytes, from..from.saturating_add(PART)).map(Contents::Samples)
        }
    };
    read.unwrap_or_else(|| Contents::Refused(BROKEN.into()))
}

/// All of a short sound, and its frames a second: the left and the right of each.
pub(super) fn whole(bytes: Vec<u8>) -> Option<(u32, Vec<i16>)> {
    let rate = Sound::open(bytes.clone())?.rate;
    Some((rate, samples(bytes, 0..PART)?))
}

/// How long the sound is, and how loud all along; none when nothing of it can be decoded.
fn facts(bytes: Vec<u8>) -> Option<Contents> {
    // From where the first of it is decoded, once all of it is read.
    let started = OnceCell::new();
    drawn(bytes, |from, frames| {
        let until = from.saturating_add(RUN).min(frames);
        started.get_or_init(Instant::now).elapsed() > DRAWN_WITHIN.mul_f64(until as f64 / frames.max(1) as f64)
    })
}

/// [`facts`], but for the runs of [`RUN`] frames there is no time to decode, which are drawn as loud as the one before
/// them: `late` tells one by the frame it starts at, of as many as the sound has.
fn drawn(bytes: Vec<u8>, late: impl Fn(u64, u64) -> bool) -> Option<Contents> {
    let mut sound = Sound::open(bytes)?;
    let mut packets = Vec::new();
    while let Some(packet) = sound.packet() {
        packets.push(packet);
    }
    let frames = sound.frame();
    let mut peaks = Peaks::default();
    let (mut decoded_any, mut next_run, mut left_out) = (false, 0, false);
    // Those left out go on until a packet is decoded: an mp3's may need those before it.
    let (mut in_a_gap, mut loudest) = (false, 0_f32);
    for (at, packet) in packets {
        if at.start >= next_run {
            next_run = at.start.saturating_add(RUN);
            left_out = decoded_any && late(at.start, frames);
            if left_out {
                in_a_gap = true;
            } else if in_a_gap {
                sound.decoder.reset();
            } else {
                loudest = 0.;
            }
        }
        let decoded = if left_out {
            Vec::new()
        } else {
            sound.decode(&at, &packet)
        };
        if !decoded.is_empty() {
            decoded_any = true;
            if in_a_gap {
                (in_a_gap, loudest) = (false, 0.);
            }
        }
        for i in 0..(at.end - at.start) as usize {
            let loud = if in_a_gap {
                loudest
            } else {
                decoded.get(i).map_or(0., |[left, right]| left.abs().max(right.abs()))
            };
            loudest = loudest.max(loud);
            peaks.add(loud);
        }
    }
    decoded_any.then(|| Contents::Sound {
        rate: sound.rate,
        frames,
        peaks: (peaks.heights.iter()).map(|height| (height * 255.) as u8).collect(),
    })
}

/// The frames `frames` of the sound, as many of them as it has: the left and the right of each.
fn samples(bytes: Vec<u8>, frames: Range<u64>) -> Option<Vec<i16>> {
    let mut sound = Sound::open(bytes)?;
    let mut samples = Vec::new();
    let mut ended = true;
    while let Some((at, packet)) = sound.packet() {
        if at.start >= frames.end {
            ended = false;
            break;
        }
        if at.end.saturating_add(LEAD) < frames.start {
            continue;
        }
        let decoded = sound.decode(&at, &packet);
        for (frame, sides) in at.zip(decoded) {
            if !frames.contains(&frame) {
                continue;
            }
            let at = (frame - frames.start) as usize * 2;
            // What could not be decoded before it is silent.
            if samples.len() < at + 2 {
                samples.resize(at + 2, 0);
            }
            samples[at..at + 2].copy_from_slice(&sides.map(|side| (side * 32_768.).round() as i16));
        }
    }
    // As many frames as the sound has to the end of the part, as `facts` tells: a packet that decoded fewer is silent.
    let end = sound.frame().min(frames.end);
    if ended && end > frames.start {
        let all = (end - frames.start) as usize * 2;
        if samples.len() < all {
            samples.resize(all, 0);
        }
    }
    Some(samples)
}

fn decoder(params: &AudioCodecParameters) -> Option<Box<dyn AudioDecoder>> {
    // Not gapless: symphonia 0.6.1 gives an mp3's packets the length of all their frames, and its decoder then trims the
    // delay and the padding from what it decodes, which leaves fewer frames than the packets tell.
    symphonia::default::get_codecs()
        .make_audio_decoder(params, &AudioDecoderOptions::default().gapless(false))
        .ok()
}

/// How many ticks `packet`, of the codec `codec`, lasts.
fn ticks(codec: AudioCodecId, packet: &Packet) -> u64 {
    match codec {
        CODEC_ID_AAC => AAC_FRAMES,
        CODEC_ID_MP3 => told_by_mp3(&packet.data).map_or(0, |(frames, rate)| frames * u64::from(MP3_TICKS / rate)),
        _ => packet.dur.get(),
    }
}

/// How many frames `packet`, of an mp3, has, and how many of them a second lasts, as its header tells.
fn told_by_mp3(packet: &[u8]) -> Option<(u64, u32)> {
    let [_, version, rate, ..] = packet else {
        return None;
    };
    let rate = *[44_100, 48_000, 32_000].get(usize::from((rate >> 2) & 3))?;
    match (version >> 3) & 3 {
        3 => Some((1152, rate)),
        2 => Some((576, rate / 2)),
        0 => Some((576, rate / 4)),
        _ => None,
    }
}

/// `frames`, which go on from those of `before`, made `count` of them that last as long. Each is made of those near it,
/// the nearer the more: of as many of them as it lasts, so that what is too high for fewer frames is left out.
pub(super) fn stretched(before: &[[f32; 2]], frames: &[[f32; 2]], count: usize) -> Vec<[f32; 2]> {
    let all = [before, frames].concat();
    let step = frames.len() as f64 / count as f64;
    let near = step.max(1.);
    (1..=count)
        .map(|i| {
            // So far back that none of those near it is of the next packet.
            let at = before.len() as f64 + i as f64 * step - near;
            let mut sum = [0.; 2];
            let mut weights = 0.;
            let from = (at - near).max(0.) as usize;
            for (i, frame) in all.iter().enumerate().take((at + near) as usize + 1).skip(from) {
                let weight = (1. - (i as f64 - at).abs() / near).max(0.) as f32;
                sum[0] += frame[0] * weight;
                sum[1] += frame[1] * weight;
                weights += weight;
            }
            sum.map(|side| side / weights)
        })
        .collect()
}

/// A sound being read from its start.
struct Sound {
    format: Box<dyn FormatReader>,
    decoder: Box<dyn AudioDecoder>,
    track: u32,
    /// Its frames a second.
    rate: u32,
    /// How long a tick, which its packets are measured in, lasts.
    tick: TimeBase,
    /// The ticks of the packets read.
    ticks: u64,
    /// The last frames decoded, [`BEFORE`] at most.
    before: Vec<[f32; 2]>,
}

impl Sound {
    fn open(mut bytes: Vec<u8>) -> Option<Self> {
        mend(&mut bytes);
        let source = MediaSourceStream::new(Box::new(Cursor::new(bytes)), Default::default());
        let format = symphonia::default::get_probe()
            .probe(
                &Hint::new(),
                source,
                FormatOptions::default(),
                MetadataOptions::default(),
            )
            .ok()?;
        let track = format.default_track(TrackType::Audio)?;
        let params = track.codec_params.as_ref()?.audio()?;
        let decoder = decoder(params)?;
        let rate = (decoder.codec_params().sample_rate)
            .or(params.sample_rate)
            .filter(|rate| (1..=MAX_RATE).contains(rate))?;
        // An m4a tells how long each packet is, in ticks that may be longer than a frame, and some recorders tell it by the
        // clock: a frame more or less than the packet has would be a gap in the sound at each.
        let tick = match params.codec {
            CODEC_ID_AAC => None,
            CODEC_ID_MP3 => TimeBase::try_from_recip(MP3_TICKS),
            _ => track.time_base,
        }
        .or_else(|| TimeBase::try_from_recip(rate))?;
        let track = track.id;
        Some(Self {
            format,
            decoder,
            track,
            rate,
            tick,
            ticks: 0,
            before: Vec::new(),
        })
    }

    /// The frame the next packet starts at.
    fn frame(&self) -> u64 {
        let ticks = u128::from(self.ticks) * u128::from(self.tick.numer.get()) * u128::from(self.rate);
        (ticks / u128::from(self.tick.denom.get())) as u64
    }

    /// The next packet of the sound, and the frames it has. A file cut short ends where it is cut.
    fn packet(&mut self) -> Option<(Range<u64>, Packet)> {
        loop {
            let packet = self.format.next_packet().ok()??;
            if packet.track_id == self.track {
                let from = self.frame();
                let ticks = ticks(self.decoder.codec_params().codec, &packet);
                self.ticks = self.ticks.saturating_add(ticks);
                return Some((from..self.frame(), packet));
            }
        }
    }

    /// The frames of `packet`, which are those `at` of the sound: none of a broken one.
    fn decode(&mut self, at: &Range<u64>, packet: &Packet) -> Vec<[f32; 2]> {
        let decoded = self.decoder.decode(packet).map(|decoded| {
            let channels = decoded.spec().channels().count().max(1);
            let mut samples: Vec<f32> = Vec::new();
            decoded.copy_to_vec_interleaved(&mut samples);
            let frames: Vec<_> = samples.chunks_exact(channels).map(sides).collect();
            (decoded.spec().rate(), frames)
        });
        // The channels and the rate of an mp3 joined from others may change on the way, and its decoder takes only packets
        // of those the first one has: the packets after one it does not take go to another.
        if decoded.is_err()
            && self.decoder.codec_params().codec == CODEC_ID_MP3
            && let Some(another) = decoder(self.decoder.codec_params())
        {
            self.decoder = another;
        }
        let Ok((rate, frames)) = decoded else {
            return Vec::new();
        };
        let last = frames[frames.len().saturating_sub(BEFORE)..].to_vec();
        let before = std::mem::replace(&mut self.before, last);
        if rate == self.rate {
            frames
        } else {
            stretched(&before, &frames, (at.end - at.start) as usize)
        }
    }
}

/// The left and the right of a frame, whatever its channels: those after the first two are in both.
pub(super) fn sides(frame: &[f32]) -> [f32; 2] {
    match frame {
        [] => [0.; 2],
        [one] => [*one; 2],
        [left, right, others @ ..] => {
            const SHARE: f32 = 0.7;
            let both = others.iter().sum::<f32>() * SHARE;
            [left, right].map(|side| (side + both) / (1. + SHARE * others.len() as f32))
        }
    }
}

/// How loud a sound is all along, in [`MAX_PEAKS`] at most, whose number of frames doubles as it goes on.
struct Peaks {
    heights: Vec<f32>,
    /// The frames each is the loudest of, and those the last one has.
    frames: u64,
    last: u64,
}

impl Default for Peaks {
    fn default() -> Self {
        Self {
            heights: Vec::new(),
            frames: 1,
            last: 1,
        }
    }
}

impl Peaks {
    fn add(&mut self, loud: f32) {
        if self.last == self.frames {
            if self.heights.len() == MAX_PEAKS {
                self.heights = self.heights.chunks(2).map(|two| two[0].max(two[1])).collect();
                self.frames *= 2;
            }
            self.heights.push(0.);
            self.last = 0;
        }
        if let Some(last) = self.heights.last_mut() {
            *last = last.max(loud);
        }
        self.last += 1;
    }
}
