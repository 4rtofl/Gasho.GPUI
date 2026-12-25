// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A video as the process that reads it goes through it: its pictures in the order they are shown, whatever the order
//! they are coded in, from any place. What it is kept in (`mp4.rs`, `webm.rs`) gives the coded pictures, and a decoder
//! (`h264.rs`, `vp9.rs`) what they show.

use super::file::File;
use super::picture::{Decoded, Turn};
use super::voice::Voice;
use super::{mp4, webm};

pub(super) const BROKEN: &str = "この動画は再生できません。ファイルが壊れているか、対応していない形式です。";
pub(super) const NO_PICTURE: &str = "このファイルには、映像がありません。";

/// How far apart, in seconds, two times may be told and be the same: a decoder rounds those it is given.
pub(super) const SAME: f64 = 0.000_5;
/// The coded pictures in a row that cannot be decoded before the video is given up; and those left out because they need
/// one that could not be, 20 seconds of most videos.
const GIVEN_UP_AFTER: u32 = 30;
const LEFT_AFTER: u32 = 600;
/// The late pictures left out at once before one is shown all the same.
const LEFT_OUT: usize = 8;

/// Why a video whose pictures are coded as `codec` is not played.
pub(super) fn not_played(codec: &str) -> String {
    format!("この動画は再生できません。{codec} の映像には対応していません。")
}

/// A coded picture.
pub(super) struct Sample {
    pub(super) data: Vec<u8>,
    /// When it is shown, in seconds.
    pub(super) at: f64,
    /// No picture coded after it is shown before this.
    pub(super) settled: f64,
    /// It needs no other to be decoded.
    pub(super) key: bool,
}

/// The coded pictures of a video, in the order they are decoded.
pub(super) trait Samples {
    /// Goes to the last one shown at `at` or before that needs no other to be decoded, or else to the first.
    fn go_to(&mut self, at: f64) -> Result<(), String>;
    /// None at the end, and where the file is cut.
    fn next(&mut self) -> Option<Sample>;
}

pub(super) trait Decoder {
    /// Adds to `decoded` what comes out as `sample` goes in, which may be of samples before it.
    fn decode(&mut self, sample: &Sample, decoded: &mut Vec<Decoded>) -> Result<(), String>;
    /// Adds what it still holds: no sample comes after.
    fn finish(&mut self, decoded: &mut Vec<Decoded>) -> Result<(), String>;
    /// The next sample does not go on from the last.
    fn reset(&mut self) -> Result<(), String>;
    /// After a sample it cannot decode, it decodes no other until one that needs none.
    fn needs_key(&self) -> bool {
        false
    }
}

/// A video as it was opened.
pub(super) struct Movie {
    /// In seconds.
    pub(super) length: f64,
    pub(super) turn: Turn,
    /// How many times wider than high its pixels are, before they are turned.
    pub(super) pixel: f64,
    /// Its sound, or why it is not played; none of a video that has none.
    pub(super) voice: Option<Result<Voice, String>>,
    pub(super) pictures: Pictures,
}

/// Opens the video `file`, told by its first bytes, whatever its name.
pub(super) fn open(mut file: File) -> Result<Movie, String> {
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
    /// Those decoded and not given yet, in the order they are shown.
    ready: Vec<Decoded>,
    /// Every picture shown before this is decoded.
    settled: f64,
    /// Those shown before this need others that were not decoded.
    from: f64,
    ended: bool,
    /// Those that could not be decoded since one last was, and those left out since.
    failed: u32,
    left: u32,
    /// The one after the last given, decoded to tell it was the last.
    after: Option<Decoded>,
    /// How much later they are shown than their samples tell, and when no more of them are. The decoder is told the times
    /// of the samples: some take none before 0.
    late: f64,
    end: f64,
}

impl Pictures {
    pub(super) fn new(samples: Box<dyn Samples>, decoder: Box<dyn Decoder>) -> Self {
        Self {
            samples,
            decoder,
            ready: Vec::new(),
            settled: 0.,
            from: 0.,
            ended: false,
            failed: 0,
            left: 0,
            after: None,
            late: 0.,
            end: f64::INFINITY,
        }
    }

    /// The same, shown `late` seconds later than their samples tell, and none from `end` on.
    pub(super) fn placed(self, late: f64, end: f64) -> Self {
        Self { late, end, ..self }
    }

    /// The picture shown at `at`: the first one, before it.
    pub(super) fn at(&mut self, at: f64) -> Result<Option<Decoded>, String> {
        let at = at.min(self.end - 2. * SAME) - self.late;
        self.samples.go_to(at)?;
        self.decoder.reset()?;
        self.ready.clear();
        self.after = None;
        self.settled = f64::NEG_INFINITY;
        self.from = f64::NEG_INFINITY;
        self.ended = false;
        (self.failed, self.left) = (0, 0);
        let mut shown = self.decoded()?;
        while let Some(next) = self.decoded()? {
            if next.at > at + SAME {
                self.after = Some(next);
                break;
            }
            shown = Some(next);
        }
        Ok(shown.map(|shown| self.told(shown)))
    }

    /// The next one: of those shown at `late` or before, the last.
    pub(super) fn next(&mut self, late: f64) -> Result<Option<Decoded>, String> {
        let late = late - self.late;
        let Some(mut shown) = self.following()? else {
            return Ok(None);
        };
        for _ in 0..LEFT_OUT {
            if shown.at > late {
                break;
            }
            match self.following()? {
                Some(next) if next.at <= late => shown = next,
                next => {
                    self.after = next;
                    break;
                }
            }
        }
        Ok(Some(self.told(shown)))
    }

    /// `picture`, as it is in the video.
    fn told(&self, picture: Decoded) -> Decoded {
        Decoded {
            at: (picture.at + self.late).max(0.),
            ..picture
        }
    }

    fn following(&mut self) -> Result<Option<Decoded>, String> {
        match self.after.take() {
            Some(next) => Ok(Some(next)),
            None => self.decoded(),
        }
    }

    fn decoded(&mut self) -> Result<Option<Decoded>, String> {
        loop {
            if (self.ready.first()).is_some_and(|first| self.ended || first.at + SAME < self.settled) {
                let first = self.ready.remove(0);
                if first.at + self.late + SAME < self.end {
                    return Ok(Some(first));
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
                    if self.failed > 0 && !sample.key && self.decoder.needs_key() {
                        self.left += 1;
                        if self.left == LEFT_AFTER {
                            return Err(BROKEN.into());
                        }
                        continue;
                    }
                    self.decoder.decode(&sample, &mut decoded)
                }
                None => {
                    self.ended = true;
                    self.decoder.finish(&mut decoded)
                }
            };
            match done {
                Ok(()) if self.ended && self.left >= GIVEN_UP_AFTER => return Err(BROKEN.into()),
                Ok(()) => (self.failed, self.left) = (0, 0),
                Err(why) => {
                    self.failed += 1;
                    if self.failed == GIVEN_UP_AFTER {
                        return Err(why);
                    }
                }
            }
            self.ready
                .extend(decoded.into_iter().filter(|picture| picture.at >= self.from));
            self.ready.sort_by(|one, other| one.at.total_cmp(&other.at));
        }
    }
}
