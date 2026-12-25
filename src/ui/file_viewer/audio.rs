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
use symphonia::core::codecs::audio::{AudioCodecParameters, AudioDecoder, AudioDecoderOptions};
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, FormatReader, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::packet::Packet;
use symphonia::core::units::TimeBase;

use super::formats::Contents;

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
const MAX_RATE: u32 = 768_000;
/// The frames of each packet of an AAC sound, as an m4a's.
const AAC_FRAMES: u64 = 1024;
/// How many lengths an m4a may tell of its packets before they are told as one: symphonia looks for that of each packet
/// from the first one on.
const MAX_LENGTHS: usize = 100;
const BROKEN: &str = "この音声は再生できません。ファイルが壊れているか、対応していない形式です。";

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
    while let Some((from, packet)) = sound.packet() {
        packets.push((from, sound.frame(), packet));
    }
    let frames = sound.frame();
    let mut peaks = Peaks::default();
    let (mut decoded_any, mut next_run, mut left_out) = (false, 0, false);
    // Those left out go on until a packet is decoded: an mp3's may need those before it.
    let (mut in_a_gap, mut loudest) = (false, 0_f32);
    for (from, until, packet) in packets {
        if from >= next_run {
            next_run = from.saturating_add(RUN);
            left_out = decoded_any && late(from, frames);
            if left_out {
                in_a_gap = true;
            } else if in_a_gap {
                sound.decoder.reset();
            } else {
                loudest = 0.;
            }
        }
        let decoded = if left_out { Vec::new() } else { sound.decode(&packet) };
        if !decoded.is_empty() {
            decoded_any = true;
            if in_a_gap {
                (in_a_gap, loudest) = (false, 0.);
            }
        }
        for i in 0..(until - from) as usize {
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
    while let Some((from, packet)) = sound.packet() {
        let until = sound.frame();
        if from >= frames.end {
            ended = false;
            break;
        }
        if until.saturating_add(LEAD) < frames.start {
            continue;
        }
        for (frame, sides) in (from..until).zip(sound.decode(&packet)) {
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

/// What is in the boxes named `name`, of an m4a, that lie one after another in `within`.
fn boxes(bytes: &[u8], within: &Range<usize>, name: &[u8; 4]) -> Vec<Range<usize>> {
    let mut found = Vec::new();
    let mut at = within.start;
    while let Some([a, b, c, d, named @ ..]) = bytes.get(at..at + 8) {
        let size = u32::from_be_bytes([*a, *b, *c, *d]) as usize;
        // One of the size 0 goes on to the end, and one of the size 1 tells it after its name.
        let (inside, end) = match size {
            0 => (at + 8, within.end),
            1 => {
                let size =
                    (bytes.get(at + 8..).and_then(|rest| rest.first_chunk())).map(|size| u64::from_be_bytes(*size));
                (at + 16, at.saturating_add(size.unwrap_or(0) as usize))
            }
            _ => (at + 8, at + size),
        };
        if end < inside || end > within.end {
            break;
        }
        if named == name {
            found.push(inside..end);
        }
        at = end;
    }
    found
}

/// Tells once, in an m4a, how long each of its packets is on the average, where it is told more than [`MAX_LENGTHS`] times:
/// a recorder that tells it by the clock tells it of about each.
fn tell_one_length(bytes: &mut [u8]) {
    let mut tables = boxes(bytes, &(0..bytes.len()), b"moov");
    for name in [b"trak", b"mdia", b"minf", b"stbl"] {
        tables = (tables.iter()).flat_map(|within| boxes(bytes, within, name)).collect();
    }
    for table in tables {
        let first = |name| boxes(bytes, &table, name).into_iter().next();
        let (Some(kinds), Some(lengths)) = (first(b"stsd"), first(b"stts")) else {
            continue;
        };
        // Both start with 4 bytes of their version and how many entries they have. An entry of the kinds is a box, and one
        // of the lengths is how many packets, and how long each of them is.
        let is_mp4a = bytes[kinds].get(12..16) == Some(&b"mp4a"[..]);
        let lengths = &mut bytes[lengths];
        if !is_mp4a || lengths.len() <= 8 + 8 * MAX_LENGTHS {
            continue;
        }
        let (head, entries) = lengths.split_at_mut(8);
        let told = u32::from_be_bytes([head[4], head[5], head[6], head[7]]) as usize;
        let (mut packets, mut ticks) = (0_u64, 0_u64);
        for &[a, b, c, d, length @ ..] in entries.as_chunks::<8>().0.iter().take(told) {
            let count = u64::from(u32::from_be_bytes([a, b, c, d]));
            packets += count;
            ticks = ticks.saturating_add(count * u64::from(u32::from_be_bytes(length)));
        }
        let length = (ticks as f64 / packets.max(1) as f64).round() as u32;
        head[4..].copy_from_slice(&1_u32.to_be_bytes());
        entries[..4].copy_from_slice(&(packets as u32).to_be_bytes());
        entries[4..8].copy_from_slice(&length.to_be_bytes());
    }
}

fn decoder(params: &AudioCodecParameters) -> Option<Box<dyn AudioDecoder>> {
    // Not gapless: symphonia 0.6.1 gives an mp3's packets the length of all their frames, and its decoder then trims the
    // delay and the padding from what it decodes, which leaves fewer frames than the packets tell.
    symphonia::default::get_codecs()
        .make_audio_decoder(params, &AudioDecoderOptions::default().gapless(false))
        .ok()
}

/// A sound being read from its start.
struct Sound {
    format: Box<dyn FormatReader>,
    decoder: Box<dyn AudioDecoder>,
    track: u32,
    /// Its frames a second.
    rate: u32,
    /// The ticks each of its packets lasts, where it is not as the file tells.
    packet_ticks: Option<u64>,
    /// How long a tick, which its packets are measured in, lasts.
    tick: TimeBase,
    /// The ticks of the packets read.
    ticks: u64,
}

impl Sound {
    fn open(mut bytes: Vec<u8>) -> Option<Self> {
        tell_one_length(&mut bytes);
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
        let packet_ticks = (params.codec == CODEC_ID_AAC).then_some(AAC_FRAMES);
        let tick = (track.time_base.filter(|_| packet_ticks.is_none())).or_else(|| TimeBase::try_from_recip(rate))?;
        let track = track.id;
        Some(Self {
            format,
            decoder,
            track,
            rate,
            packet_ticks,
            tick,
            ticks: 0,
        })
    }

    /// The frame the next packet starts at.
    fn frame(&self) -> u64 {
        let ticks = u128::from(self.ticks) * u128::from(self.tick.numer.get()) * u128::from(self.rate);
        (ticks / u128::from(self.tick.denom.get())) as u64
    }

    /// The next packet of the sound, and the frame it starts at. A file cut short ends where it is cut.
    fn packet(&mut self) -> Option<(u64, Packet)> {
        loop {
            let packet = self.format.next_packet().ok()??;
            if packet.track_id == self.track {
                let from = self.frame();
                let ticks = self.packet_ticks.unwrap_or(packet.dur.get());
                self.ticks = self.ticks.saturating_add(ticks);
                return Some((from, packet));
            }
        }
    }

    /// The frames of `packet`, none of a broken one.
    fn decode(&mut self, packet: &Packet) -> Vec<[f32; 2]> {
        let frames = self.decoder.decode(packet).map(|decoded| {
            let channels = decoded.spec().channels().count().max(1);
            let mut samples: Vec<f32> = Vec::new();
            decoded.copy_to_vec_interleaved(&mut samples);
            samples.chunks_exact(channels).map(sides).collect::<Vec<_>>()
        });
        // The channels of an mp3 joined from others may change on the way, and its decoder takes only packets of as many as
        // the first one has: those after one it does not take go to another.
        if frames.is_err()
            && self.decoder.codec_params().codec == CODEC_ID_MP3
            && let Some(another) = decoder(self.decoder.codec_params())
        {
            self.decoder = another;
        }
        frames.unwrap_or_default()
    }
}

/// The left and the right of a frame, whatever its channels: those after the first two are in both.
fn sides(frame: &[f32]) -> [f32; 2] {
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
