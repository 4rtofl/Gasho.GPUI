// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! VP9, the pictures of a webm, by `rusty_vp9`: the same on every OS.

use rusty_vp9::{DecodedFrame, Error, Vp9Decoder};

use super::movie::{BROKEN, Decoder, Sample};
use super::picture::{Decoded, Plane};

pub(super) struct Vp9 {
    decoder: Vp9Decoder,
    /// What the last picture that needs no other told of its [`colors`], which those after it have too.
    colors: (Option<bool>, bool),
}

impl Vp9 {
    pub(super) fn new() -> Self {
        Self {
            decoder: Vp9Decoder::new(),
            colors: (None, false),
        }
    }
}

impl Decoder for Vp9 {
    fn decode(&mut self, sample: &Sample, decoded: &mut Vec<Decoded>) -> Result<(), String> {
        self.colors = colors(&sample.data).unwrap_or(self.colors);
        self.decoder.push(&sample.data, None).map_err(|_| BROKEN)?;
        loop {
            match self.decoder.next_frame() {
                Ok(frame) => decoded.extend(picture(frame, sample.at, self.colors)),
                Err(Error::Again | Error::Eof) => return Ok(()),
                Err(_) => return Err(BROKEN.into()),
            }
        }
    }

    fn finish(&mut self, _: &mut Vec<Decoded>) -> Result<(), String> {
        Ok(())
    }

    fn reset(&mut self) -> Result<(), String> {
        self.decoder = Vp9Decoder::new();
        Ok(())
    }
}

fn picture(frame: DecodedFrame, at: f64, (hd, full): (Option<bool>, bool)) -> Option<Decoded> {
    let mut buffers = frame.planes;
    let mut strides = frame.strides;
    if frame.bit_depth > 8 {
        for samples in &mut buffers {
            *samples = (samples.as_chunks::<2>().0.iter())
                .map(|&two| (u16::from_le_bytes(two) >> (frame.bit_depth - 8)) as u8)
                .collect();
        }
        for stride in &mut strides {
            *stride /= 2;
        }
    }
    let plane = |buffer: usize| {
        Some(Plane {
            buffer,
            from: 0,
            step: 1,
            stride: *strides.get(buffer)?,
        })
    };
    let planes = [plane(0)?, plane(1)?, plane(2)?];
    (buffers.len() >= planes.len()).then_some(Decoded {
        at,
        width: frame.width as usize,
        height: frame.height as usize,
        buffers,
        planes,
        fewer: (frame.subsampling_x, frame.subsampling_y),
        hd,
        full,
    })
}

/// The bits of a coded picture, from its first.
struct Bits<'a> {
    data: &'a [u8],
    at: usize,
}

impl Bits<'_> {
    fn next(&mut self, count: usize) -> Option<u32> {
        (0..count).try_fold(0, |number, _| {
            let bit = (self.data.get(self.at / 8)? >> (7 - self.at % 8)) & 1;
            self.at += 1;
            Some((number << 1) | u32::from(bit))
        })
    }
}

/// The profile of the coded picture `data`, if it needs no other, and the bits after that is told.
fn key(data: &[u8]) -> Option<(u32, Bits<'_>)> {
    let mut bits = Bits { data, at: 0 };
    let mark = bits.next(2)?;
    let profile = bits.next(1)? | (bits.next(1)? << 1);
    if profile == 3 {
        bits.next(1)?;
    }
    // Whether it shows one decoded before, and whether it needs others.
    (mark == 0b10 && bits.next(2)? == 0).then_some((profile, bits))
}

/// Whether the coded picture `data` needs no other.
pub(super) fn is_key(data: &[u8]) -> bool {
    key(data).is_some()
}

/// Whether the colors of the coded picture `data` are those of BT.709, or else of BT.601, where it tells, and whether they
/// take all of a byte: none of one that needs another, whose are those of that one.
pub(super) fn colors(data: &[u8]) -> Option<(Option<bool>, bool)> {
    let (profile, mut bits) = key(data)?;
    // Whether it is shown and what is lost with it, then a mark.
    bits.next(2)?;
    if bits.next(24)? != 0x49_8342 {
        return None;
    }
    if profile >= 2 {
        bits.next(1)?;
    }
    let hd = match bits.next(3)? {
        1 | 3 => Some(false),
        // Those of SMPTE 240 and BT.2020 are nearer to them than to the others.
        2 | 4 | 5 => Some(true),
        _ => None,
    };
    Some((hd, bits.next(1)? == 1))
}
