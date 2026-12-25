// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The sound of a video, a part of it at a time ([`SOUND_PART`] frames), as the parts of a sound's file are read
//! (`audio.rs`): AAC and Vorbis by symphonia, Opus by `opus-pure`. A part after the last one goes on from it, and any
//! other is gone to.

use std::collections::VecDeque;

use opus_pure::{MAX_PACKET_SAMPLES, OpusDecoder};
use symphonia::core::codecs::audio::{AudioCodecParameters, AudioDecoder, AudioDecoderOptions};
use symphonia::core::units::{Duration, Timestamp};

use super::super::audio::{MAX_RATE, sides};
use super::SOUND_PART;

/// How long before a part gone to it is decoded from, in seconds: a packet needs some of what is in the one before.
const LEAD: f64 = 0.1;
/// How far, in seconds, a packet may be told from the end of the one before and go on from it: what it is kept in
/// rounds the times.
const GOES_ON: f64 = 0.02;
const OPUS_RATE: u32 = 48_000;

/// Why the sound `what` is not played.
pub(super) fn not_played(what: &str) -> String {
    format!("音は出ません。{what}には対応していません。")
}

pub(super) struct Packet {
    pub(super) data: Vec<u8>,
    /// When it is heard, in seconds.
    pub(super) at: f64,
}

/// The coded packets of a sound, in their order.
pub(super) trait Packets {
    /// Goes to the one heard at `at`, or to one a little before: to the first, before it.
    fn go_to(&mut self, at: f64);
    fn next(&mut self) -> Option<Packet>;
}

enum Codec {
    Symphonia(Box<dyn AudioDecoder>),
    /// With its channels.
    Opus(Box<OpusDecoder>, usize),
}

pub(super) struct Voice {
    packets: Box<dyn Packets>,
    codec: Codec,
    /// Its frames a second.
    pub(super) rate: u32,
    /// All of them, silence to the end of the video among them.
    frames: u64,
    /// The part after the last one decoded.
    part: Option<u64>,
    /// The frame after the last one decoded.
    follows: Option<i64>,
    /// What was decoded and goes past the end of the last part, with the frame each starts at.
    past: VecDeque<(i64, Vec<[f32; 2]>)>,
}

impl Voice {
    /// The sound symphonia decodes by `params`, called `name` where it cannot, of a video of `length` seconds.
    pub(super) fn by_symphonia(
        params: &AudioCodecParameters,
        name: &str,
        packets: Box<dyn Packets>,
        length: f64,
    ) -> Result<Self, String> {
        let decoder = symphonia::default::get_codecs()
            .make_audio_decoder(params, &AudioDecoderOptions::default().gapless(false))
            .map_err(|_| not_played(name))?;
        let rate = (decoder.codec_params().sample_rate)
            .or(params.sample_rate)
            .filter(|rate| (1..=MAX_RATE).contains(rate))
            .ok_or_else(|| not_played(name))?;
        Ok(Self::new(Codec::Symphonia(decoder), rate, packets, length))
    }

    /// The Opus sound whose head is `head`.
    pub(super) fn opus(head: &[u8], packets: Box<dyn Packets>, length: f64) -> Result<Self, String> {
        let channels = head.get(9).copied().map_or(2, usize::from);
        if !(1..=2).contains(&channels) {
            return Err(not_played("3 チャンネル以上の Opus の音"));
        }
        let decoder = OpusDecoder::new(OPUS_RATE as i32, channels).map_err(|_| not_played("この Opus の音"))?;
        Ok(Self::new(
            Codec::Opus(Box::new(decoder), channels),
            OPUS_RATE,
            packets,
            length,
        ))
    }

    fn new(codec: Codec, rate: u32, packets: Box<dyn Packets>, length: f64) -> Self {
        Self {
            packets,
            codec,
            rate,
            frames: (length * f64::from(rate)).ceil() as u64,
            part: None,
            follows: None,
            past: VecDeque::new(),
        }
    }

    /// The left and the right of each frame of the part `part`, 16 bits each, the low byte first: silent where the sound
    /// has none.
    pub(super) fn part(&mut self, part: u64) -> Vec<u8> {
        let start = part.saturating_mul(SOUND_PART).min(self.frames);
        let end = (start + SOUND_PART).min(self.frames);
        if self.part != Some(part) {
            // Before the start of the video too: a sound may have what is not heard there, for the first of it to need.
            (self.packets).go_to(start as f64 / f64::from(self.rate) - LEAD);
            self.follows = None;
            self.past.clear();
            self.reset();
        }
        self.part = Some(part + 1);
        let mut samples = vec![0; (end - start) as usize * 4];
        let (start, end) = (start as i64, end as i64);
        if start >= end {
            return samples;
        }
        while let Some((from, frames)) = self.past.pop_front().or_else(|| self.decoded()) {
            for (at, sides) in (from..end).zip(&frames).filter(|(at, _)| *at >= start) {
                let at = (at - start) as usize * 4;
                for (side, bytes) in sides.iter().zip(samples[at..at + 4].as_chunks_mut::<2>().0.iter_mut()) {
                    bytes.copy_from_slice(&((side * 32_768.).round() as i16).to_le_bytes());
                }
            }
            if from.saturating_add(frames.len() as i64) >= end {
                self.past.push_front((from, frames));
                break;
            }
        }
        samples
    }

    /// What the next packet is decoded to, and the frame it starts at.
    fn decoded(&mut self) -> Option<(i64, Vec<[f32; 2]>)> {
        let packet = self.packets.next()?;
        let frames = self.decode(&packet.data);
        let told = (packet.at * f64::from(self.rate)).round() as i64;
        let near = (GOES_ON * f64::from(self.rate)) as u64;
        let from = (self.follows)
            .filter(|follows| follows.abs_diff(told) <= near)
            .unwrap_or(told);
        // One that is broken leaves a silence as long as it is told to be by the next.
        self.follows = (!frames.is_empty()).then(|| from + frames.len() as i64);
        Some((from, frames))
    }

    fn decode(&mut self, data: &[u8]) -> Vec<[f32; 2]> {
        let mut samples: Vec<f32> = Vec::new();
        let channels = match &mut self.codec {
            Codec::Symphonia(decoder) => {
                let packet = symphonia::core::packet::Packet::new(0, Timestamp::ZERO, Duration::ZERO, data);
                let Ok(decoded) = decoder.decode(&packet) else {
                    return Vec::new();
                };
                let channels = decoded.spec().channels().count();
                decoded.copy_to_vec_interleaved(&mut samples);
                channels
            }
            Codec::Opus(decoder, channels) => {
                samples.resize(MAX_PACKET_SAMPLES * *channels, 0.);
                let count = decoder.decode(data, MAX_PACKET_SAMPLES, &mut samples).unwrap_or(0);
                samples.truncate(count * *channels);
                *channels
            }
        };
        samples.chunks_exact(channels.max(1)).map(sides).collect()
    }

    fn reset(&mut self) {
        match &mut self.codec {
            Codec::Symphonia(decoder) => decoder.reset(),
            Codec::Opus(decoder, _) => {
                let _ = decoder.reset_state();
            }
        }
    }
}
