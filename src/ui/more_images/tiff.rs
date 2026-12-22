// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! How many pages a TIFF has. gpui draws the first.

use std::collections::HashSet;

/// `NewSubfileType`: what an image of the file is.
const KIND: u64 = 254;
/// Of its bits, a smaller copy of another image (1), and a mask of another (4): neither is a page.
const NO_PAGE: u64 = 1 | 4;

pub(super) fn pages(bytes: &[u8]) -> usize {
    count(bytes).unwrap_or(0).max(1)
}

/// The images of the file that are pages, along the chain from each to the next, up to where it ends or breaks.
fn count(bytes: &[u8]) -> Option<usize> {
    let little = match bytes.get(..2)? {
        b"II" => true,
        b"MM" => false,
        _ => return None,
    };
    let number = |at: usize, size: usize| {
        let digits = bytes.get(at..at.checked_add(size)?)?;
        let join = |n: u64, digit: &u8| (n << 8) | u64::from(*digit);
        Some(if little {
            digits.iter().rev().fold(0, join)
        } else {
            digits.iter().fold(0, join)
        })
    };
    // Where the numbers are in a TIFF, and in a BigTIFF.
    let big = number(2, 2)? == 43;
    let (first, offset, entries, entry, value) = if big { (8, 8, 8, 20, 12) } else { (4, 4, 2, 12, 8) };
    let mut at = usize::try_from(number(first, offset)?).ok()?;
    let mut seen = HashSet::new();
    let mut pages = 0;
    while at != 0 && seen.insert(at) {
        let Some(tags) = number(at, entries).and_then(|n| usize::try_from(n).ok()) else {
            break;
        };
        let start = at + entries;
        let Some(end) = tags.checked_mul(entry).and_then(|size| start.checked_add(size)) else {
            break;
        };
        let Some(next) = number(end, offset).and_then(|n| usize::try_from(n).ok()) else {
            break;
        };
        let kind = (start..end)
            .step_by(entry)
            .find(|&tag| number(tag, 2) == Some(KIND))
            .and_then(|tag| number(tag + value, 4));
        if kind.unwrap_or(0) & NO_PAGE == 0 {
            pages += 1;
        }
        at = next;
    }
    Some(pages)
}
