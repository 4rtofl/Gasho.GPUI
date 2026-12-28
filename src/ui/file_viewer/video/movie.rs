// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A video as the process that reads it goes through it: its pictures in the order they are shown, whatever the order
//! they are coded in, from any place. What it is kept in (`mp4.rs`, `webm.rs`) gives the coded pictures, and a decoder
//! (`h264.rs`, `vp9.rs`) what they show.

use std::collections::VecDeque;

use super::file::File;
use super::messages::Reason;
use super::picture::{Decoded, Turn};
use super::voice::Voice;
use super::{mp4, webm};

/// The ids of what is said of a video that cannot be read, and of one that has only a sound.
pub(super) const BROKEN: &str = "viewer-video-broken";
pub(super) const NO_PICTURE: &str = "viewer-video-no-picture";

/// How far apart, in seconds, two times may be told and be the same: a decoder rounds those it is given.
pub(super) const SAME: f64 = 0.000_5;
/// The coded pictures in a row that cannot be decoded before the video is given up; and those that show nothing, as where
/// they need one that could not be, 20 seconds of most videos.
const GIVEN_UP_AFTER: u32 = 30;
const NOTHING_AFTER: u32 = 600;
/// The late pictures left out at once before one is shown all the same.
const LEFT_OUT: usize = 8;

/// Why a video whose pictures are coded as `codec` is not played.
pub(super) fn not_played(codec: &str) -> Reason {
    Reason::naming("viewer-video-codec", codec)
}

/// A coded picture.
pub(super) struct Sample {
    pub(super) data: Vec<u8>,
    /// When it is shown, in seconds.
    pub(super) at: f64,
    /// No picture coded after it is shown before this.
    pub(super) settled: f64,
    /// It is told to need no other to be decoded.
    pub(super) key: bool,
    /// Which of the ways its track tells it is coded in, from 0.
    pub(super) way: usize,
}

/// A part of a track, as the video has it: what is edited without being coded again has several, and leaves out what is
/// between them. Those of a video that has several tracks one after another are in its order.
#[derive(Clone, Copy, Debug)]
pub(super) struct Part {
    /// When it starts and ends in the video, in seconds.
    pub(super) start: f64,
    pub(super) end: f64,
    /// How much later it is shown or heard in the video than its own times tell: earlier when negative.
    pub(super) late: f64,
    /// Which of the tracks it is of, from 0.
    pub(super) track: usize,
}

impl Part {
    /// All of a track, `late` seconds later than it tells.
    pub(super) fn whole(late: f64) -> Self {
        Self {
            start: 0.,
            end: f64::INFINITY,
            late,
            track: 0,
        }
    }
}

/// The coded pictures of a video, in the order they are decoded.
pub(super) trait Samples {
    /// Goes to the last one of the track `track` shown at `at` or before that needs no other to be decoded, or else to
    /// its first.
    fn go_to(&mut self, track: usize, at: f64) -> Result<(), Reason>;
    /// None at the end, and where the file is cut.
    fn next(&mut self) -> Option<Sample>;
    /// The first one coded in the way `way` of the track it is in, without going there: none where what decodes them has
    /// no need of it.
    fn first(&mut self, _way: usize) -> Option<Sample> {
        None
    }
}

pub(super) trait Decoder {
    /// Adds to `decoded` what comes out as `sample` goes in, which may be of samples before it.
    fn decode(&mut self, sample: &Sample, decoded: &mut Vec<Decoded>) -> Result<(), Reason>;
    /// Adds what it still holds: no sample comes after.
    fn finish(&mut self, decoded: &mut Vec<Decoded>) -> Result<(), Reason>;
    /// The next sample does not go on from the last.
    fn reset(&mut self) -> Result<(), Reason>;
    /// After a sample it cannot decode, it decodes no other until one that needs none.
    fn needs_key(&self) -> bool {
        false
    }
    /// It could not decode the last sample, which it may not have said.
    fn lost(&self) -> bool {
        false
    }
}

/// How the pictures of a track are to be shown.
#[derive(Clone, Copy)]
pub(super) struct Look {
    pub(super) turn: Turn,
    /// How many times wider than high their pixels are, before they are turned.
    pub(super) pixel: f64,
}

/// A video as it was opened.
pub(super) struct Movie {
    /// In seconds.
    pub(super) length: f64,
    /// Of each of its tracks.
    pub(super) looks: Vec<Look>,
    /// Its sound, or why it is not played; none of a video that has none.
    pub(super) voice: Option<Result<Voice, Reason>>,
    pub(super) pictures: Pictures,
}

/// Opens the video `file`, told by its first bytes, whatever its name.
pub(super) fn open(mut file: File) -> Result<Movie, Reason> {
    let start = file.part(0, 4).ok_or(BROKEN)?;
    if start == [0x1a, 0x45, 0xdf, 0xa3] {
        webm::open(&file)
    } else {
        mp4::open(&file)
    }
}

/// The pictures of a video, in the order they are shown.
pub(super) struct Pictures {
    samples: Box<dyn Samples>,
    decoder: Box<dyn Decoder>,
    /// Where they are in the video, in its order, and which of these it is in. The decoder is told the times of the
    /// samples: some take none before 0.
    parts: Vec<Part>,
    part: usize,
    /// Those decoded and not given yet, in the order they are shown.
    ready: Vec<Decoded>,
    /// Every picture shown before this is decoded.
    settled: f64,
    /// Those shown before this need others that were not decoded.
    from: f64,
    /// No more of the part are to come.
    ended: bool,
    /// The samples that could not be decoded since one last was, and those that showed nothing since one last did.
    failed: u32,
    nothing: u32,
    /// Those after the last given, decoded to tell it was the last.
    after: VecDeque<Decoded>,
}

impl Pictures {
    /// Those of `samples` that are in `parts`, of which there is one at least.
    pub(super) fn new(samples: Box<dyn Samples>, decoder: Box<dyn Decoder>, parts: Vec<Part>) -> Self {
        Self {
            samples,
            decoder,
            parts,
            part: 0,
            ready: Vec::new(),
            settled: 0.,
            from: 0.,
            ended: false,
            failed: 0,
            nothing: 0,
            after: VecDeque::new(),
        }
    }

    /// The picture shown at `at`: the first one, before it.
    pub(super) fn at(&mut self, at: f64) -> Result<Option<Decoded>, Reason> {
        let part = self.part_at(at + SAME);
        let mut shown = self.go_to(part, at)?;
        if shown.is_none() {
            shown = self.following()?;
        }
        // Cut short, it has nothing from there on: the last there is.
        for before in (0..part).rev() {
            if shown.is_some() {
                break;
            }
            shown = self.go_to(before, at)?;
        }
        Ok(shown)
    }

    fn part_at(&self, at: f64) -> usize {
        self.parts.iter().rposition(|part| part.start <= at).unwrap_or(0)
    }

    /// The track the picture given for `at` is of.
    pub(super) fn track_at(&self, at: f64) -> usize {
        self.parts[self.part_at(at)].track
    }

    /// The picture of the part `part` shown at `at`: its first one, before it.
    fn go_to(&mut self, part: usize, at: f64) -> Result<Option<Decoded>, Reason> {
        let Part {
            start,
            end,
            late,
            track,
        } = self.parts[part];
        let at = at.max(start);
        self.part = part;
        self.samples.go_to(track, at.min(end - 2. * SAME) - late)?;
        self.decoder.reset()?;
        self.ready.clear();
        self.after.clear();
        self.settled = f64::NEG_INFINITY;
        self.from = f64::NEG_INFINITY;
        self.ended = false;
        (self.failed, self.nothing) = (0, 0);
        let mut shown = self.decoded()?;
        while let Some(next) = self.decoded()? {
            if next.at > at + SAME {
                self.after.push_back(next);
                break;
            }
            shown = Some(next);
        }
        Ok(shown)
    }

    /// The next one: of those shown at `late` or before, the last.
    pub(super) fn next(&mut self, late: f64) -> Result<Option<Decoded>, Reason> {
        let Some(mut shown) = self.following()? else {
            return Ok(None);
        };
        for _ in 0..LEFT_OUT {
            if shown.at > late {
                break;
            }
            match self.following()? {
                Some(next) if next.at <= late => shown = next,
                Some(next) => {
                    // Before the one after it, which is known where it is the first of its part.
                    self.after.push_front(next);
                    break;
                }
                None => break,
            }
        }
        Ok(Some(shown))
    }

    fn following(&mut self) -> Result<Option<Decoded>, Reason> {
        if let Some(next) = self.after.pop_front() {
            return Ok(Some(next));
        }
        let mut next = self.decoded()?;
        while next.is_none() && self.part + 1 < self.parts.len() {
            let part = self.part + 1;
            next = self.go_to(part, self.parts[part].start)?;
        }
        Ok(next)
    }

    /// The next one of the part, as it is in the video: those before its start are all shown at it.
    fn decoded(&mut self) -> Result<Option<Decoded>, Reason> {
        let Part { start, end, late, .. } = self.parts[self.part];
        loop {
            if (self.ready.first()).is_some_and(|first| self.ended || first.at + SAME < self.settled) {
                let first = self.ready.remove(0);
                let at = first.at + late;
                if at + SAME < end {
                    return Ok(Some(Decoded {
                        at: at.max(start),
                        ..first
                    }));
                }
                self.ended = true;
                self.ready.clear();
            }
            if self.ended {
                return Ok(None);
            }
            let mut decoded = Vec::new();
            let done = match self.samples.next() {
                Some(sample) => {
                    if self.from == f64::NEG_INFINITY {
                        self.from = sample.at - SAME;
                    }
                    self.settled = sample.settled;
                    self.nothing += 1;
                    if self.nothing > NOTHING_AFTER {
                        return Err(BROKEN.into());
                    }
                    if sample.key && self.decoder.lost() {
                        self.from = sample.at - SAME;
                    }
                    // VideoToolbox decodes nothing more once it was given one that needs others it was not, or could not
                    // decode.
                    if sample.at < self.from {
                        continue;
                    }
                    if self.failed > 0 && !sample.key && self.decoder.needs_key() {
                        continue;
                    }
                    let done = self.decoder.decode(&sample, &mut decoded);
                    if sample.key && self.decoder.lost() {
                        self.decode_after_first(&sample, &mut decoded)
                    } else {
                        done
                    }
                }
                None => {
                    self.ended = true;
                    self.decoder.finish(&mut decoded)
                }
            };
            match done {
                Ok(()) => self.failed = 0,
                Err(why) => {
                    self.failed += 1;
                    if self.failed == GIVEN_UP_AFTER {
                        return Err(why);
                    }
                }
            }
            if !decoded.is_empty() {
                self.nothing = 0;
            }
            self.ready
                .extend(decoded.into_iter().filter(|picture| picture.at >= self.from));
            self.ready.sort_by(|one, other| one.at.total_cmp(&other.at));
        }
    }

    /// Decodes `sample`, told to need no other, once more, now after the first coded as it is. It needs some picture before
    /// it all the same, whatever that shows, where each picture has only a part of it coded anew (x264's `intra-refresh`):
    /// all of it is as it should be once every part was.
    fn decode_after_first(&mut self, sample: &Sample, decoded: &mut Vec<Decoded>) -> Result<(), Reason> {
        if let Some(first) = self.samples.first(sample.way) {
            self.decoder.decode(&first, &mut Vec::new())?;
        }
        self.decoder.decode(sample, decoded)
    }
}
