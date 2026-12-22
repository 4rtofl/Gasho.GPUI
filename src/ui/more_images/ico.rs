// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The largest picture of an ICO. gpui draws the one of the most colors, which may be the smallest.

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
            // A bitmap, with its mask under it.
            (little(data, 4, 4)?, little(data, 8, 4)? / 2, little(data, 14, 2)?)
        };
        Some((width.saturating_mul(height), depth, entry, data))
    });
    let (_, _, entry, data) = pictures.max_by_key(|(area, depth, ..)| (*area, *depth))?;
    if data.starts_with(PNG) {
        return Some(Picture::Png(data.to_vec()));
    }
    let mut alone = vec![0, 0, 1, 0, 1, 0];
    alone.extend(&entry[..12]);
    alone.extend(((HEAD + ENTRY) as u32).to_le_bytes());
    alone.extend(data);
    Some(Picture::Ico(alone))
}
