// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A webm, by symphonia. It goes on from a place in the file, and does not tell which coded pictures need no other: those
//! are looked for from a little before the place gone to, and from further before it while there is none.

use std::io::{Seek, SeekFrom};

use symphonia::core::codecs::CodecParameters;
use symphonia::core::codecs::audio::well_known::{CODEC_ID_OPUS, CODEC_ID_VORBIS};
use symphonia::core::codecs::video::well_known::{
    CODEC_ID_AV1, CODEC_ID_H264, CODEC_ID_HEVC, CODEC_ID_VP8, CODEC_ID_VP9,
};
use symphonia::core::formats::{FormatOptions, FormatReader, SeekMode, SeekTo};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::packet::Packet;
use symphonia::core::units::{TimeBase, Timestamp};
use symphonia::default::formats::MkvReader;

use super::file::File;
use super::movie::{self, BROKEN, Movie, NO_PICTURE, Pictures, SAME, not_played};
use super::picture::Turn;
use super::voice::{self, Packets, Voice};
use super::vp9::{Vp9, is_key};

/// How far back, in seconds, a picture that needs no other is looked for at first.
const BACK: f64 = 2.;
/// How much of the end of a file is looked at for how long it is.
const END: u64 = 4 * 1024 * 1024;

pub(super) fn open(file: &File) -> Result<Movie, String> {
    let reader = reader(file).ok_or(BROKEN)?;
    let mut pictures = Err(NO_PICTURE.to_owned());
    let mut sound = None;
    for track in reader.tracks() {
        let coded = || {
            Some(Coded {
                file: file.clone(),
                track: track.id,
                tick: track.time_base?,
                reader: None,
                held: None,
            })
        };
        match &track.codec_params {
            Some(CodecParameters::Video(params)) if pictures.is_err() => {
                pictures = match params.codec {
                    CODEC_ID_VP9 => coded().ok_or_else(|| BROKEN.to_owned()),
                    CODEC_ID_VP8 => Err(not_played("VP8")),
                    CODEC_ID_AV1 => Err(not_played("AV1")),
                    CODEC_ID_H264 => Err(not_played("webm の中の H.264")),
                    CODEC_ID_HEVC => Err(not_played("webm の中の HEVC")),
                    _ => Err(BROKEN.to_owned()),
                };
            }
            Some(CodecParameters::Audio(params)) if sound.is_none() => sound = Some((params, coded().ok_or(BROKEN)?)),
            _ => {}
        }
    }
    let pictures = pictures?;
    let info = reader.media_info();
    let tick = info.time_base.unwrap_or(pictures.tick);
    let length = (info.duration)
        .map(|duration| seconds(duration.get() as i64, tick))
        .filter(|length| *length > 0.)
        .or_else(|| {
            let ticks = end(&mut file.clone());
            eprintln!("webm end: {ticks:?} tick {tick:?}");
            ticks.map(|ticks| seconds(ticks, tick))
        })
        .ok_or(BROKEN)?;
    let voice = sound.map(|(params, packets)| {
        let packets = Box::new(packets);
        match params.codec {
            CODEC_ID_OPUS => Voice::opus(params.extra_data.as_deref().unwrap_or_default(), packets, length),
            CODEC_ID_VORBIS => Voice::by_symphonia(params, "この Vorbis の音", packets, length),
            _ => Err(voice::not_played("Opus でも Vorbis でもない音")),
        }
    });
    Ok(Movie {
        length,
        turn: Turn::None,
        voice,
        pictures: Pictures::new(Box::new(pictures), Box::new(Vp9::new())),
    })
}

fn reader(file: &File) -> Option<MkvReader<'static>> {
    let mut file = file.clone();
    file.seek(SeekFrom::Start(0)).ok()?;
    let source = MediaSourceStream::new(Box::new(file), Default::default());
    MkvReader::try_new(source, FormatOptions::default())
        .map_err(|error| eprintln!("webm reader: {error}"))
        .ok()
}

fn seconds(ticks: i64, tick: TimeBase) -> f64 {
    ticks as f64 * f64::from(tick.numer.get()) / f64::from(tick.denom.get())
}

/// What a track has coded.
struct Coded {
    file: File,
    track: u32,
    /// How long a tick, which its times are told in, lasts.
    tick: TimeBase,
    /// What reads it from where it was gone to.
    reader: Option<MkvReader<'static>>,
    /// Read from it, and not given yet.
    held: Option<Packet>,
}

impl Coded {
    fn ticks(&self, seconds: f64) -> i64 {
        (seconds * f64::from(self.tick.denom.get()) / f64::from(self.tick.numer.get())).floor() as i64
    }

    /// Goes to the first packet that ends at `ticks` or after. Symphonia goes by the index of the clusters when there is
    /// one, which is not trusted to come to a packet at or before `ticks`: from the start of the file, the packets are
    /// gone through to it.
    fn read_from(&mut self, ticks: i64) {
        self.held = None;
        self.reader = reader(&self.file).and_then(|mut opened| {
            if ticks <= 0 {
                return Some(opened);
            }
            let to = SeekTo::Timestamp {
                ts: Timestamp::new(ticks),
                track_id: self.track,
            };
            if matches!(opened.seek(SeekMode::Accurate, to), Ok(at) if at.actual_ts.get() <= ticks) {
                return Some(opened);
            }
            let mut started = reader(&self.file)?;
            self.held = loop {
                let packet = started.next_packet().ok()??;
                if packet.track_id == self.track && packet.pts.get() + packet.dur.get() as i64 >= ticks {
                    break Some(packet);
                }
            };
            Some(started)
        });
    }

    /// The next packet of the track: none at its end, and where the file is cut.
    fn packet(&mut self) -> Option<Packet> {
        if self.held.is_some() {
            return self.held.take();
        }
        let reader = self.reader.as_mut()?;
        loop {
            let packet = reader.next_packet().ok()??;
            if packet.track_id == self.track {
                return Some(packet);
            }
        }
    }

    /// When the last picture that needs no other is shown, of those at `at` or before and after `from`; from the start
    /// of the file, the first one when there is none before `at`.
    fn key(&mut self, from: i64, at: i64) -> Option<i64> {
        self.read_from(from);
        let mut key = None;
        while let Some(packet) = self.packet() {
            let shown = packet.pts.get();
            if shown > at && (key.is_some() || from > 0) {
                break;
            }
            if is_key(&packet.data) {
                key = Some(shown);
            }
        }
        key
    }
}

impl movie::Samples for Coded {
    fn go_to(&mut self, at: f64) -> Result<(), String> {
        let wanted = self.ticks(at + SAME);
        let mut back = 0.;
        let key = loop {
            let from = self.ticks(at - back).max(0);
            match self.key(from, wanted) {
                Some(key) => break key,
                None if from == 0 => return Err(BROKEN.into()),
                None => back = if back == 0. { BACK } else { back * 2. },
            }
        };
        eprintln!("webm go_to {at}: key {key}");
        self.read_from(key);
        while let Some(packet) = self.packet() {
            if packet.pts.get() >= key {
                self.held = Some(packet);
                break;
            }
        }
        Ok(())
    }

    fn next(&mut self) -> Option<movie::Sample> {
        let packet = self.packet()?;
        Some(movie::Sample {
            at: seconds(packet.pts.get(), self.tick),
            data: packet.data.into_vec(),
            // A webm has its pictures in the order they are shown.
            settled: f64::INFINITY,
        })
    }
}

impl Packets for Coded {
    fn go_to(&mut self, at: f64) {
        self.read_from(self.ticks(at));
    }

    fn next(&mut self) -> Option<voice::Packet> {
        let packet = self.packet()?;
        Some(voice::Packet {
            at: seconds(packet.pts.get(), self.tick),
            data: packet.data.into_vec(),
        })
    }
}

/// The ticks at which the last picture or packet is, of a file that does not tell how long it is, as a browser records
/// one: looked for in its last cluster.
fn end(file: &mut File) -> Option<i64> {
    const CLUSTER: [u8; 4] = [0x1f, 0x43, 0xb6, 0x75];
    let length = file.size().min(END);
    let bytes = file.part(file.size() - length, length)?;
    let cluster = bytes.windows(CLUSTER.len()).rposition(|four| four == CLUSTER)?;
    let mut rest = &bytes[cluster + CLUSTER.len()..];
    number(&mut rest, true)?;
    let mut start = 0;
    let mut last = None;
    // Its elements: an id, a size, and what is in it.
    while let Some((id, size)) = number(&mut rest, false).zip(number(&mut rest, true)) {
        // A group of blocks: they are in it as they are in a cluster.
        if id == 0xa0 {
            continue;
        }
        let Some((element, after)) = usize::try_from(size).ok().and_then(|size| rest.split_at_checked(size)) else {
            break;
        };
        rest = after;
        match id {
            // When the cluster starts.
            0xe7 => start = (element.iter()).fold(0_i64, |start, &byte| (start << 8) | i64::from(byte)),
            // A block: its track, and when it is from there.
            0xa3 | 0xa1 => {
                let mut block = element;
                number(&mut block, true)?;
                let &[high, low, ..] = block else { break };
                last = last.max(Some(start.saturating_add(i64::from(i16::from_be_bytes([high, low])))));
            }
            _ => {}
        }
    }
    last
}

/// The next number of `bytes`, whose first byte tells how many it takes by the first bit set, which is no part of a
/// `size`.
fn number(bytes: &mut &[u8], size: bool) -> Option<u64> {
    let first = *bytes.first()?;
    let length = first.leading_zeros() as usize + 1;
    let (number, rest) = bytes.split_at_checked(length)?;
    *bytes = rest;
    let first = if size {
        u64::from(first) & (0xff >> length)
    } else {
        u64::from(first)
    };
    Some((number[1..].iter()).fold(first, |number, &byte| (number << 8) | u64::from(byte)))
}
