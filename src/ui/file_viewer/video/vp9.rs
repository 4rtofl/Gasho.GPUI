// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! VP9, the pictures of a webm, by `rusty_vp9`: the same on every OS.

use rusty_vp9::{DecodedFrame, Error, Vp9Decoder};

use super::messages::Reason;
use super::movie::{BROKEN, Decoder, Sample};
use super::picture::{Decoded, Plane};

/// The number of the colors that are kept as they are: the planes are the green, the blue and the red.
const RGB: u32 = 7;

pub(super) struct Vp9 {
    decoder: Vp9Decoder,
    /// What the last picture that needs no other told of its [`colors`], which those after it have too, and whether they
    /// are [`RGB`].
    colors: (Option<bool>, bool),
    rgb: bool,
}

impl Vp9 {
    pub(super) fn new() -> Self {
        Self {
            decoder: Vp9Decoder::new(),
            colors: (None, false),
            rgb: false,
        }
    }
}

impl Decoder for Vp9 {
    fn decode(&mut self, sample: &Sample, decoded: &mut Vec<Decoded>) -> Result<(), Reason> {
        if let Some(told) = colors(&sample.data) {
            self.colors = told;
            self.rgb = space(&sample.data).is_some_and(|(space, _)| space == RGB);
        }
        self.decoder.push(&sample.data, None).map_err(|_| BROKEN)?;
        loop {
            match self.decoder.next_frame() {
                Ok(frame) => decoded.extend(picture(frame, sample.at, self.colors, self.rgb)),
                Err(Error::Again | Error::Eof) => return Ok(()),
                Err(_) => return Err(BROKEN.into()),
            }
        }
    }

    fn finish(&mut self, _: &mut Vec<Decoded>) -> Result<(), Reason> {
        Ok(())
    }

    fn reset(&mut self) -> Result<(), Reason> {
        self.decoder = Vp9Decoder::new();
        Ok(())
    }
}

fn picture(frame: DecodedFrame, at: f64, (hd, full): (Option<bool>, bool), rgb: bool) -> Option<Decoded> {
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
    if rgb {
        luma_and_chromas(&mut buffers);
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

/// Makes the green, the blue and the red of a picture its luma and its chromas, by BT.709 and taking all of a byte.
fn luma_and_chromas(planes: &mut [Vec<u8>]) {
    let [greens, blues, reds] = planes else {
        return;
    };
    for ((green, blue), red) in greens.iter_mut().zip(blues).zip(reds) {
        let [g, b, r] = [*green, *blue, *red].map(f32::from);
        let luma = 0.7152 * g + 0.0722 * b + 0.2126 * r;
        *green = luma.round() as u8;
        *blue = ((b - luma) / 1.8556 + 128.).round() as u8;
        *red = ((r - luma) / 1.5748 + 128.).round() as u8;
    }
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

/// The number the coded picture `data` tells its colors by, and the bits after that: none of one that needs another,
/// whose are those of that one.
fn space(data: &[u8]) -> Option<(u32, Bits<'_>)> {
    let (profile, mut bits) = key(data)?;
    // Whether it is shown and what is lost with it, then a mark.
    bits.next(2)?;
    if bits.next(24)? != 0x49_8342 {
        return None;
    }
    if profile >= 2 {
        bits.next(1)?;
    }
    Some((bits.next(3)?, bits))
}

/// Whether the colors of the coded picture `data` are those of BT.709, or else of BT.601, where it tells, and whether they
/// take all of a byte: none of one that needs another.
pub(super) fn colors(data: &[u8]) -> Option<(Option<bool>, bool)> {
    let (space, mut bits) = space(data)?;
    let hd = match space {
        // As [`luma_and_chromas`] makes them.
        RGB => return Some((Some(true), true)),
        1 | 3 => Some(false),
        // Those of SMPTE 240 and BT.2020 are nearer to them than to the others.
        2 | 4 | 5 => Some(true),
        _ => None,
    };
    Some((hd, bits.next(1)? == 1))
}
