// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A webm. Symphonia tells its tracks and takes the packets out of its clusters, each of which has a few seconds of them.
//! The cluster it goes on from is found here, by the index of the file or by what its clusters tell: symphonia takes the
//! times in the one it goes to for times from the start of the file, and without an index goes through all that is
//! before. Which coded pictures need no other is not told: they are looked for in the cluster gone to, and in those
//! before it while there is none.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use symphonia::core::codecs::CodecParameters;
use symphonia::core::codecs::audio::well_known::{CODEC_ID_OPUS, CODEC_ID_VORBIS};
use symphonia::core::codecs::video::well_known::{
    CODEC_ID_AV1, CODEC_ID_H264, CODEC_ID_HEVC, CODEC_ID_VP8, CODEC_ID_VP9,
};
use symphonia::core::formats::{FormatOptions, FormatReader};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::packet::Packet;
use symphonia::core::units::TimeBase;
use symphonia::default::formats::MkvReader;

use super::file::File;
use super::messages::Reason;
use super::movie::{self, BROKEN, Look, Movie, NO_PICTURE, Part, Pictures, SAME, not_played};
use super::picture::{Turn, pixel};
use super::voice::{self, Codec, Packets, Voice};
use super::vp9::{Vp9, is_key};

/// The ids of its elements that are looked for in the file.
const SEGMENT: u64 = 0x1853_8067;
const PLACES: u64 = 0x114d_9b74;
const INFO: u64 = 0x1549_a966;
const TRACKS: u64 = 0x1654_ae6b;
const INDEX: u64 = 0x1c53_bb6b;
const CLUSTER: u64 = 0x1f43_b675;
/// A segment that does not tell how long it is.
const ENDLESS: [u8; 12] = [0x18, 0x53, 0x80, 0x67, 0x01, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff];
/// The bytes a cluster tells when it starts in, at most.
const START: u64 = 32;
/// How many bytes are looked for a cluster in at once.
const LOOKED: u64 = 64 * 1024;
/// A cluster this near in the file before the one looked for does as well: what is between them is gone through.
const NEAR: u64 = 4 * 1024 * 1024;
/// How far back, in seconds, a picture that needs no other is looked for once it is not in the cluster before.
const BACK: f64 = 2.;
/// How far apart in time, in seconds, a sound and the pictures beside it in the file may be.
const APART: f64 = 0.5;
/// How much of the end of a file is looked at first for how long it is.
const END: u64 = 4 * 1024 * 1024;

pub(super) fn open(file: &File) -> Result<Movie, Reason> {
    let mut webm = Webm::open(file.clone()).ok_or(BROKEN)?;
    let reader = webm.reader(webm.known[0]).ok_or(BROKEN)?;
    let info = reader.media_info();
    webm.tick = info.time_base.ok_or(BROKEN)?;
    let told = (info.duration)
        .map(|duration| duration.get() as i64)
        .filter(|&end| end > 0);
    let first = webm.known[0].start;
    // A part of a longer one that keeps its times starts at once all the same. What it tells is either its length or when
    // it ends: which of them, it does not tell.
    let (first, end) = if seconds(first, webm.tick) > APART {
        (first, webm.last().unwrap_or(first).max(first))
    } else {
        (0, told.or_else(|| webm.last()).ok_or(BROKEN)?)
    };
    webm.end = end;
    let length = seconds(webm.end - first, webm.tick);
    let late = -seconds(first, webm.tick);
    let webm = Rc::new(RefCell::new(webm));
    let mut pictures = Err(Reason::from(NO_PICTURE));
    let mut sound = None;
    for track in reader.tracks() {
        let coded = || {
            Some(Coded {
                webm: webm.clone(),
                track: track.id,
                tick: track.time_base?,
                late,
                reader: None,
                held: None,
            })
        };
        match &track.codec_params {
            Some(CodecParameters::Video(params)) if pictures.is_err() => {
                pictures = match params.codec {
                    CODEC_ID_VP9 => coded().ok_or_else(|| BROKEN.into()),
                    CODEC_ID_VP8 => Err(not_played("VP8")),
                    CODEC_ID_AV1 => Err(not_played("AV1")),
                    CODEC_ID_H264 => Err(Reason::naming("viewer-video-codec-in-webm", "H.264")),
                    CODEC_ID_HEVC => Err(Reason::naming("viewer-video-codec-in-webm", "HEVC")),
                    _ => Err(BROKEN.into()),
                };
            }
            Some(CodecParameters::Audio(params)) if sound.is_none() => sound = Some((params, coded().ok_or(BROKEN)?)),
            _ => {}
        }
    }
    let pictures = pictures?;
    let pixel = webm.borrow().pixel(pictures.track);
    let voice = sound.map(|(params, packets)| {
        let codec = match params.codec {
            CODEC_ID_OPUS => Codec::opus(params.extra_data.as_deref().unwrap_or_default()),
            CODEC_ID_VORBIS => Codec::by_symphonia(params, "viewer-video-sound-vorbis"),
            _ => Err("viewer-video-sound-in-webm".into()),
        };
        codec.map(|codec| Voice::new(codec, [], Box::new(packets), length))
    });
    Ok(Movie {
        length,
        looks: vec![Look {
            turn: Turn::None,
            pixel,
        }],
        voice,
        pictures: Pictures::new(Box::new(pictures), Box::new(Vp9::new()), vec![Part::whole(late)]),
    })
}

fn seconds(ticks: i64, tick: TimeBase) -> f64 {
    ticks as f64 * f64::from(tick.numer.get()) / f64::from(tick.denom.get())
}

fn ticks(seconds: f64, tick: TimeBase) -> i64 {
    (seconds * f64::from(tick.denom.get()) / f64::from(tick.numer.get())).floor() as i64
}

/// Where a cluster is in the file, and when it starts, in the ticks of the file: that of an index is told when a picture
/// in it is shown.
#[derive(Clone, Copy)]
struct Cluster {
    from: u64,
    start: i64,
}

/// The file, and where in it its clusters are.
struct Webm {
    file: File,
    /// What symphonia is to have read before a cluster.
    head: Arc<[u8]>,
    /// What it tells of its tracks.
    tracks: Vec<u8>,
    /// Where what is in its segment starts: the places it tells of are from there.
    segment: u64,
    /// Where its index is, until it is read.
    index: Option<u64>,
    /// The first cluster, then those of the index and those found, by when they start.
    known: Vec<Cluster>,
    /// How long a tick of the file lasts, and the one it ends at.
    tick: TimeBase,
    end: i64,
}

impl Webm {
    fn open(mut file: File) -> Option<Self> {
        let header = element(&mut file, 0)?.end?;
        let segment = element(&mut file, header).filter(|segment| segment.id == SEGMENT)?;
        // What is in it before its clusters, then what it tells is somewhere else.
        let (mut here, mut told) = (Vec::new(), Vec::new());
        let mut at = segment.from;
        let first = loop {
            let next = element(&mut file, at)?;
            if next.id == CLUSTER {
                break at;
            }
            let end = next.end?;
            if next.id == PLACES {
                let mut of = 0;
                for (id, value) in elements(&file.part(next.from, end - next.from)?, &[0x4dbb]) {
                    match id {
                        0x53ab => of = whole(value),
                        0x53ac => told.push((of as u64, segment.from.saturating_add(whole(value) as u64))),
                        _ => {}
                    }
                }
            }
            here.push((next.id, at));
            at = end;
        };
        here.append(&mut told);
        let place = |id: u64| here.iter().find(|(of, _)| *of == id).map(|(_, at)| *at);

        let mut head = file.part(0, header)?;
        head.extend_from_slice(&ENDLESS);
        let mut whole = |id: u64| {
            let at = place(id)?;
            let end = element(&mut file, at).filter(|found| found.id == id)?.end?;
            file.part(at, end.checked_sub(at)?)
        };
        let (info, tracks) = (whole(INFO)?, whole(TRACKS)?);
        head.extend_from_slice(&info);
        head.extend_from_slice(&tracks);
        let index = place(INDEX);
        let mut webm = Self {
            file,
            head: head.into(),
            tracks,
            segment: segment.from,
            index,
            known: Vec::new(),
            tick: TimeBase::default(),
            end: 0,
        };
        let start = webm.start(first).unwrap_or(0);
        webm.known.push(Cluster { from: first, start });
        Some(webm)
    }

    /// How many times wider than high the pixels of the track `track` are: it tells how large it is coded and shown.
    fn pixel(&self, track: u32) -> f64 {
        let told = |track: &[u8], id: u64| {
            let (_, told) = elements(track, &[0xe0]).find(|(of, _)| *of == id)?;
            Some(whole(told) as f64)
        };
        (elements(&self.tracks, &[TRACKS]))
            .filter(|(id, _)| *id == 0xae)
            .map(|(_, track)| track)
            .find(|of| told(of, 0xd7) == Some(f64::from(track)))
            .and_then(|track| {
                let coded = (told(track, 0xb0)?, told(track, 0xba)?);
                let shown = (told(track, 0x54b0), told(track, 0x54ba));
                Some(pixel((shown.0.unwrap_or(coded.0), shown.1.unwrap_or(coded.1)), coded))
            })
            .unwrap_or(1.)
    }

    /// Reads it from `cluster` on.
    fn reader(&self, cluster: Cluster) -> Option<MkvReader<'static>> {
        let file = self.file.after(self.head.clone(), cluster.from);
        let source = MediaSourceStream::new(Box::new(file), Default::default());
        MkvReader::try_new(source, FormatOptions::default()).ok()
    }

    /// When the cluster at `from` starts, if there is one.
    fn start(&mut self, from: u64) -> Option<i64> {
        let left = self.file.size().checked_sub(from)?;
        start(&self.file.part(from, left.min(START))?)
    }

    /// The first cluster from `from` on, before `until`.
    fn next(&mut self, mut from: u64, until: u64) -> Option<Cluster> {
        while from < until {
            let left = self.file.size().checked_sub(from)?;
            let bytes = self.file.part(from, left.min(LOOKED + START))?;
            let looked = LOOKED.min(until - from).min(bytes.len() as u64);
            let found = (0..looked).find_map(|at| Some((at, start(&bytes[at as usize..])?)));
            if let Some((at, start)) = found {
                return Some(Cluster { from: from + at, start });
            }
            from += LOOKED;
        }
        None
    }

    /// The last cluster that starts at `ticks` or before, or one before it and near it in the file: the first one when
    /// there is none.
    fn cluster(&mut self, ticks: i64) -> Cluster {
        self.read_index();
        let after = (self.known.partition_point(|known| known.start <= ticks)).max(1);
        let mut last = self.known[after - 1];
        if after > 1 && self.start(last.from).is_none() {
            // The index is not of this file, as after it was cut.
            self.known.truncate(1);
            return self.cluster(ticks);
        }
        // It is before this place, where one starts then.
        let (mut until, mut then) =
            (self.known.get(after)).map_or((self.file.size(), self.end), |next| (next.from, next.start));
        let mut tries = 0;
        while until.saturating_sub(last.from) > NEAR {
            let across = until - last.from;
            tries += 1;
            let along = if tries % 3 == 0 || then <= last.start {
                // Whatever the times tell, what is left is halved in the end.
                across / 2
            } else {
                // As far along as it is in time, and a little before.
                let share = (ticks as f64 - last.start as f64) / (then as f64 - last.start as f64);
                ((share.clamp(0., 1.) * across as f64) as u64).saturating_sub(NEAR)
            };
            let from = last.from + along.max(1);
            match self.next(from, until) {
                Some(found) => {
                    self.keep(found);
                    if found.start <= ticks {
                        last = found;
                    } else {
                        (until, then) = (from, found.start);
                    }
                }
                None => until = from,
            }
        }
        last
    }

    fn keep(&mut self, found: Cluster) {
        if !self.known.iter().any(|known| known.from == found.from) {
            let after = self.known.partition_point(|known| known.start <= found.start);
            self.known.insert(after.max(1), found);
        }
    }

    /// Adds the clusters of its index to those known.
    fn read_index(&mut self) {
        let Some(index) = (self.index.take()).and_then(|at| element(&mut self.file, at)) else {
            return;
        };
        let bytes = (index.end)
            .filter(|_| index.id == INDEX)
            .and_then(|end| self.file.part(index.from, end - index.from));
        let first = self.known[0];
        let mut shown = 0;
        for (id, value) in elements(&bytes.unwrap_or_default(), &[0xbb, 0xb7]) {
            match id {
                0xb3 => shown = whole(value),
                0xf1 => self.known.push(Cluster {
                    from: self.segment.saturating_add(whole(value) as u64),
                    start: shown,
                }),
                _ => {}
            }
        }
        self.known
            .retain(|known| known.from >= first.from && known.start >= first.start);
        // The first one stays so: those that start as it does were after it.
        self.known.sort_by_key(|known| known.start);
    }

    /// The tick the last of what is in it is at, for one that does not tell how long it is, as a browser records one:
    /// looked for in its last cluster.
    fn last(&mut self) -> Option<i64> {
        let size = self.file.size();
        let mut looked = END;
        loop {
            let from = size.saturating_sub(looked);
            let bytes = self.file.part(from, size - from)?;
            let last = (0..bytes.len()).rev().find_map(|at| last(&bytes[at..]));
            if last.is_some() || from == 0 {
                return last;
            }
            looked = looked.saturating_mul(4);
        }
    }
}

/// What a track has coded.
struct Coded {
    webm: Rc<RefCell<Webm>>,
    track: u32,
    /// How long a tick, which its times are told in, lasts.
    tick: TimeBase,
    /// How much later, in seconds, it is shown or heard in the video than its own times tell: negative where those start
    /// late.
    late: f64,
    /// What reads it from where it was gone to.
    reader: Option<MkvReader<'static>>,
    /// Read from it, and not given yet.
    held: Option<Packet>,
}

impl Coded {
    /// Goes to the first packet of `cluster` or after it that is `to` be.
    fn start(&mut self, cluster: Cluster, to: impl Fn(&Packet) -> bool) {
        self.held = None;
        self.reader = self.webm.borrow().reader(cluster);
        let first = std::iter::from_fn(|| self.packet()).find(to);
        self.held = first;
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

    /// When the last picture that needs no other is shown, of those up to `until`, or else, of the `whole` of the file,
    /// the first one after it; and when the first of all those is.
    fn key(&mut self, until: i64, whole: bool) -> (Option<i64>, Option<i64>) {
        let (mut key, mut first) = (None, None);
        while let Some(packet) = self.packet() {
            let shown = packet.pts.get();
            if shown > until && (key.is_some() || !whole) {
                break;
            }
            first = first.or(Some(shown));
            if is_key(&packet.data) {
                key = Some(shown);
            }
        }
        (key, first)
    }
}

impl movie::Samples for Coded {
    fn go_to(&mut self, _track: usize, at: f64) -> Result<(), Reason> {
        let (tick, start) = {
            let webm = self.webm.borrow();
            (webm.tick, webm.known[0].from)
        };
        let mut until = ticks(at + SAME, self.tick);
        let mut from = ticks(at + SAME, tick);
        let mut back = 0.;
        let (cluster, key) = loop {
            let cluster = self.webm.borrow_mut().cluster(from);
            let whole = cluster.from == start;
            self.start(cluster, |_| true);
            match self.key(until, whole) {
                (Some(key), _) => break (cluster, key),
                (None, _) if whole => return Err(BROKEN.into()),
                (None, first) => {
                    until = first.map_or(until, |first| first.saturating_sub(1));
                    from = cluster.start.saturating_sub(1).saturating_sub(ticks(back, tick));
                    back = (back * 2.).max(BACK);
                }
            }
        };
        self.start(cluster, |packet| packet.pts.get() >= key);
        Ok(())
    }

    fn next(&mut self) -> Option<movie::Sample> {
        let packet = self.packet()?;
        Some(movie::Sample {
            at: seconds(packet.pts.get(), self.tick),
            key: is_key(&packet.data),
            data: packet.data.into_vec(),
            // A webm has its pictures in the order they are shown.
            settled: f64::INFINITY,
            way: 0,
        })
    }
}

impl Packets for Coded {
    fn go_to(&mut self, at: f64) {
        let cluster = {
            let mut webm = self.webm.borrow_mut();
            let from = ticks(at - self.late - APART, webm.tick);
            webm.cluster(from)
        };
        let whole = at <= 0.;
        let at = ticks(at - self.late, self.tick);
        self.start(cluster, |packet| {
            whole || packet.pts.get().saturating_add_unsigned(packet.dur.get()) >= at
        });
    }

    fn next(&mut self) -> Option<voice::Packet> {
        let packet = self.packet()?;
        Some(voice::Packet {
            at: seconds(packet.pts.get(), self.tick) + self.late,
            heard: 0. ..f64::INFINITY,
            way: 0,
            data: packet.data.into_vec(),
        })
    }
}

/// An element of the file: where what is in it starts, and where it ends, unless that is not told.
struct Element {
    id: u64,
    from: u64,
    end: Option<u64>,
}

/// The element at `at` in `file`.
fn element(file: &mut File, at: u64) -> Option<Element> {
    // The id takes 4 bytes at most, and the size 8.
    let bytes = file.part(at, file.size().checked_sub(at)?.min(12))?;
    let mut rest = &bytes[..];
    let id = number(&mut rest, false)?;
    let told = rest.len();
    let size = number(&mut rest, true)?;
    let from = at + (bytes.len() - rest.len()) as u64;
    let not_told = size + 1 == 1 << (7 * (told - rest.len()));
    Some(Element {
        id,
        from,
        end: if not_told { None } else { from.checked_add(size) },
    })
}

/// The elements in `bytes`, up to where they are cut, with those in each of `groups` in its place: the id of each, and
/// what is in it.
fn elements<'a>(mut bytes: &'a [u8], groups: &'a [u64]) -> impl Iterator<Item = (u64, &'a [u8])> {
    std::iter::from_fn(move || {
        loop {
            let (id, size) = (number(&mut bytes, false)?, number(&mut bytes, true)?);
            if groups.contains(&id) {
                continue;
            }
            let (element, after) = bytes.split_at_checked(usize::try_from(size).ok()?)?;
            bytes = after;
            return Some((id, element));
        }
    })
}

/// When the cluster `bytes` start with starts, in the file's ticks: none when they start with none, as where what is
/// coded only has the same bytes as its id.
fn start(bytes: &[u8]) -> Option<i64> {
    // A sum of what is in it may come before.
    let (id, start) = in_cluster(bytes)?.find(|(id, _)| *id != 0xbf)?;
    (id == 0xe7 && (1..=8).contains(&start.len())).then(|| whole(start))
}

/// The tick the last block of the cluster `bytes` start with is at.
fn last(bytes: &[u8]) -> Option<i64> {
    let start = start(bytes)?;
    (in_cluster(bytes)?.filter(|(id, _)| matches!(*id, 0xa3 | 0xa1)))
        .filter_map(|(_, mut block)| {
            // Its track, then when it is from the start of the cluster.
            number(&mut block, true)?;
            let from_start = i16::from_be_bytes(*block.first_chunk::<2>()?);
            Some(start.saturating_add(i64::from(from_start)))
        })
        .max()
}

/// What is in the cluster `bytes` start with, a group of blocks being those in it.
fn in_cluster(bytes: &[u8]) -> Option<impl Iterator<Item = (u64, &[u8])>> {
    let mut rest = bytes.strip_prefix(&(CLUSTER as u32).to_be_bytes())?;
    number(&mut rest, true)?;
    Some(elements(rest, &[0xa0]))
}

/// The whole number `bytes` are.
fn whole(bytes: &[u8]) -> i64 {
    (bytes.iter()).fold(0, |number, &byte| (number << 8) | i64::from(byte))
}

/// The next number of `bytes`, whose first byte tells how many it takes by the first bit set, which is no part of a
/// `size`.
fn number(bytes: &mut &[u8], size: bool) -> Option<u64> {
    let first = *bytes.first().filter(|first| **first != 0)?;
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
