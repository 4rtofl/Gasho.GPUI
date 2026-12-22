// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! VP9, the pictures of a webm, by `rusty_vp9`: the same on every OS.

use rusty_vp9::{DecodedFrame, Error, Vp9Decoder};

use super::movie::{BROKEN, Decoder, Sample};
use super::picture::{Decoded, Plane};

pub(super) struct Vp9(Vp9Decoder);

impl Vp9 {
    pub(super) fn new() -> Self {
        Self(Vp9Decoder::new())
    }
}

impl Decoder for Vp9 {
    fn decode(&mut self, sample: &Sample, decoded: &mut Vec<Decoded>) -> Result<(), String> {
        self.0.push(&sample.data, None).map_err(|_| BROKEN)?;
        loop {
            match self.0.next_frame() {
                Ok(frame) => decoded.extend(picture(frame, sample.at)),
                Err(Error::Again | Error::Eof) => return Ok(()),
                Err(_) => return Err(BROKEN.into()),
            }
        }
    }

    fn finish(&mut self, _: &mut Vec<Decoded>) -> Result<(), String> {
        Ok(())
    }

    fn reset(&mut self) -> Result<(), String> {
        self.0 = Vp9Decoder::new();
        Ok(())
    }
}

fn picture(frame: DecodedFrame, at: f64) -> Option<Decoded> {
    let mut buffers = frame.planes;
    let mut strides = frame.strides;
    if frame.bit_depth > 8 {
        for samples in &mut buffers {
            *samples = (samples.chunks_exact(2))
                .map(|two| (u16::from_le_bytes([two[0], two[1]]) >> (frame.bit_depth - 8)) as u8)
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
        full: false,
    })
}

/// Whether the coded picture `data` needs no other, by the first bits of it: a mark of two, a profile of two (and one
/// more of the profile 3), whether it shows one decoded before, and whether it needs others.
pub(super) fn is_key(data: &[u8]) -> bool {
    let Some(&first) = data.first() else {
        return false;
    };
    let more = u8::from((first >> 4) & 0b11 == 0b11);
    first >> 6 == 0b10 && (first >> (2 - more)) & 0b11 == 0
}
