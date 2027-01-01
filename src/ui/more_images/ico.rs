// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The largest picture of an ICO. gpui draws the one of the most colors, which may be the smallest.

use super::pixels::{MAX_PIXELS, MAX_SIDE};

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";
/// The file's first bytes, and an entry of its list of pictures.
const HEAD: usize = 6;
const ENTRY: usize = 16;

#[derive(Debug, PartialEq)]
pub(super) enum Picture {
    /// An ICO of that picture alone.
    Ico(Vec<u8>),
    Png(Vec<u8>),
}

fn little(bytes: &[u8], at: usize, size: usize) -> Option<usize> {
    let digits = bytes.get(at..at.checked_add(size)?)?;
    Some(digits.iter().rev().fold(0, |n, digit| (n << 8) | usize::from(*digit)))
}

fn big(bytes: &[u8], at: usize) -> Option<usize> {
    let digits = bytes.get(at..at.checked_add(4)?)?;
    Some(digits.iter().fold(0, |n, digit| (n << 8) | usize::from(*digit)))
}

pub(super) fn largest(ico: &[u8]) -> Option<Picture> {
    let pictures = (0..little(ico, 4, 2)?).filter_map(|i| {
        let entry = ico.get(HEAD + ENTRY * i..)?.get(..ENTRY)?;
        let (size, offset) = (little(entry, 8, 4)?, little(entry, 12, 4)?);
        let data = ico.get(offset..offset.checked_add(size)?)?;
        // As the picture itself says: the list has a byte for each side, which 256 and more do not fit in.
        let (width, height, depth) = if data.starts_with(PNG) {
            (big(data, 16)?, big(data, 20)?, 32)
        } else {
            // A bitmap, with its mask under it; from its top down where its height is below 0.
            let height = (little(data, 8, 4)? as u32).cast_signed().unsigned_abs() / 2;
            (little(data, 4, 4)?, height as usize, little(data, 14, 2)?)
        };
        // gpui makes room for all of a picture before it reads any: one that is larger than any drawn is a broken one.
        let fits = width.max(height) <= MAX_SIDE && width * height <= MAX_PIXELS;
        fits.then_some((width, height, depth, data))
    });
    let (width, height, depth, data) = pictures.max_by_key(|(width, height, depth, _)| (width * height, *depth))?;
    if data.starts_with(PNG) {
        return Some(Picture::Png(data.to_vec()));
    }
    // Its entry says what the picture does: gpui draws none whose list differs from it.
    let side = |side: usize| u8::try_from(side).unwrap_or(0);
    let mut alone = vec![0, 0, 1, 0, 1, 0, side(width), side(height), 0, 0, 1, 0];
    alone.extend((depth as u16).to_le_bytes());
    alone.extend((data.len() as u32).to_le_bytes());
    alone.extend(((HEAD + ENTRY) as u32).to_le_bytes());
    alone.extend(data);
    if depth == 32 {
        make_opaque(&mut alone[HEAD + ENTRY..], width * height);
    }
    Some(Picture::Ico(alone))
}

/// Makes the `count` pixels of the bitmap `data` opaque where the alpha of every one is 0: an old ICO's says nothing, and
/// what is see-through is what its mask says.
fn make_opaque(data: &mut [u8], count: usize) {
    /// Where a bitmap says how it is written: 0 when as plain pixels, right after its head.
    const WRITTEN: usize = 16;
    let (Some(head), Some(0)) = (little(data, 0, 4), little(data, WRITTEN, 4)) else {
        return;
    };
    let pixels = (data.get_mut(head..)).and_then(|pixels| pixels.get_mut(..count * 4));
    let Some((pixels, _)) = pixels.map(|pixels| pixels.as_chunks_mut::<4>()) else {
        return;
    };
    if pixels.iter().all(|pixel| pixel[3] == 0) {
        pixels.iter_mut().for_each(|pixel| pixel[3] = 255);
    }
}
