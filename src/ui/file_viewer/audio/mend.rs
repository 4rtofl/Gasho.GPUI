// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What symphonia 0.6.1 does not read, or not well, of the sounds other apps write, changed to what it reads.

use std::ops::Range;

/// How many lengths an m4a may tell of its packets before they are told as one: symphonia looks for that of each packet
/// from the first one on.
const MAX_LENGTHS: usize = 100;

/// Changes `bytes`, a file, to what symphonia reads as it is meant.
pub(super) fn mend(bytes: &mut Vec<u8>) {
    const FLAC_OR_MP3: [&[u8]; 3] = [b"fLaC", b"ID3", b"\xff"];
    if bytes.starts_with(b"RIFF") {
        tell_lengths(bytes);
    } else if FLAC_OR_MP3.iter().any(|start| bytes.starts_with(start)) {
        drop_last_tag(bytes);
        blank_tags(bytes);
    } else {
        tell_one_length(bytes);
    }
}

/// Tells how long a wav and the sound in it are, where it tells otherwise: some apps leave some bytes of its head out of
/// its length, and one that is sent as it is made, or was not finished, tells that no sound is in it, or the most there
/// can be. Its parts before the sound, but for its format, get a name symphonia skips: it loses its place after a list of
/// an odd length, and takes some for broken.
fn tell_lengths(bytes: &mut [u8]) {
    let part = |bytes: &[u8], at: usize| {
        let [name @ .., a, b, c, d] = *bytes.get(at..)?.first_chunk::<8>()?;
        Some((name, u32::from_le_bytes([a, b, c, d]) as usize))
    };
    let Some((_, told)) = part(bytes, 0) else {
        return;
    };
    let all = bytes.len() - 8;
    // After its head, each part of it is a name of four bytes, a length, and as many bytes, to an even one.
    let mut at = 12;
    while let Some((name, length)) = part(bytes, at) {
        if name == *b"data" {
            let rest = all - at;
            // One that has no sound and tells its own length may have more parts after that.
            if length > rest || (length == 0 && told != all) {
                bytes[at + 4..at + 8].copy_from_slice(&(rest as u32).to_le_bytes());
            }
            bytes[4..8].copy_from_slice(&(all as u32).to_le_bytes());
            return;
        }
        if name != *b"fmt " {
            bytes[at..at + 4].copy_from_slice(b"JUNK");
        }
        at += 8 + length.next_multiple_of(2);
    }
}

/// Drops the ID3v1 tag, of an mp3, that some apps put after any sound: a flac's last packet would be let go with it.
fn drop_last_tag(bytes: &mut Vec<u8>) {
    const TAG: usize = 128;
    if let Some(sound) = bytes.len().checked_sub(TAG)
        && bytes[sound..].starts_with(b"TAG")
    {
        bytes.truncate(sound);
    }
}

/// Blanks the tags after the first packet of an mp3: those one joined from others has on the way, and an APE one at its
/// end. What looks like a packet in a picture there would be played.
fn blank_tags(bytes: &mut [u8]) {
    let mut at = 0;
    while let Some(end) = tag_end(bytes, at) {
        at = end;
    }
    while let Some(on) = (bytes[at..].windows(3)).position(|three| three == b"ID3" || three == b"APE") {
        let from = at + on;
        at = from + 3;
        if let Some(end) = tag_end(bytes, from) {
            bytes[from..end].fill(0);
            at = end;
        }
    }
}

/// Where the ID3v2 or the APE tag that starts at `at` of `bytes` ends, if there is one.
fn tag_end(bytes: &[u8], at: usize) -> Option<usize> {
    let tag = bytes.get(at..)?;
    let length = if tag.starts_with(b"APETAGEX") {
        let [a, b, c, d, _, _, _, _, _, _, _, flags] = *tag.get(12..)?.first_chunk()?;
        // Of all but its head: its foot starts as its head does, but for this flag.
        (flags & 0x20 != 0).then_some(32 + u32::from_le_bytes([a, b, c, d]) as usize)?
    } else {
        let [b'I', b'D', b'3', 2..=4, _, flags, a, b, c, d] = *tag.first_chunk()? else {
            return None;
        };
        // Of what is in it, in seven bits of each byte: its head, and its foot if it has one, are 10 bytes each.
        if (a | b | c | d) & 0x80 != 0 {
            return None;
        }
        let inside = [a, b, c, d]
            .iter()
            .fold(0, |length, part| (length << 7) | usize::from(*part));
        inside + if flags & 0x10 == 0 { 10 } else { 20 }
    };
    Some(at + length).filter(|end| *end <= bytes.len())
}

/// What is in the boxes named `name`, of an m4a, that lie one after another in `within`.
fn boxes(bytes: &[u8], within: &Range<usize>, name: &[u8; 4]) -> Vec<Range<usize>> {
    let mut found = Vec::new();
    let mut at = within.start;
    while let Some([a, b, c, d, named @ ..]) = bytes.get(at..at + 8) {
        let size = u32::from_be_bytes([*a, *b, *c, *d]) as usize;
        // One of the size 0 goes on to the end, and one of the size 1 tells it after its name.
        let (inside, end) = match size {
            0 => (at + 8, within.end),
            1 => {
                let size =
                    (bytes.get(at + 8..).and_then(|rest| rest.first_chunk())).map(|size| u64::from_be_bytes(*size));
                (at + 16, at.saturating_add(size.unwrap_or(0) as usize))
            }
            _ => (at + 8, at + size),
        };
        if end < inside || end > within.end {
            break;
        }
        if named == name {
            found.push(inside..end);
        }
        at = end;
    }
    found
}

/// Tells once, in an m4a, how long each of its packets is on the average, where it is told more than [`MAX_LENGTHS`] times:
/// a recorder that tells it by the clock tells it of about each.
fn tell_one_length(bytes: &mut [u8]) {
    let mut tables = boxes(bytes, &(0..bytes.len()), b"moov");
    for name in [b"trak", b"mdia", b"minf", b"stbl"] {
        tables = (tables.iter()).flat_map(|within| boxes(bytes, within, name)).collect();
    }
    for table in tables {
        let first = |name| boxes(bytes, &table, name).into_iter().next();
        let (Some(kinds), Some(lengths)) = (first(b"stsd"), first(b"stts")) else {
            continue;
        };
        // Both start with 4 bytes of their version and how many entries they have. An entry of the kinds is a box, and one
        // of the lengths is how many packets, and how long each of them is.
        let is_mp4a = bytes[kinds].get(12..16) == Some(&b"mp4a"[..]);
        let lengths = &mut bytes[lengths];
        if !is_mp4a || lengths.len() <= 8 + 8 * MAX_LENGTHS {
            continue;
        }
        let (head, entries) = lengths.split_at_mut(8);
        let told = u32::from_be_bytes([head[4], head[5], head[6], head[7]]) as usize;
        let (mut packets, mut ticks) = (0_u64, 0_u64);
        for &[a, b, c, d, length @ ..] in entries.as_chunks::<8>().0.iter().take(told) {
            let count = u64::from(u32::from_be_bytes([a, b, c, d]));
            packets += count;
            ticks = ticks.saturating_add(count * u64::from(u32::from_be_bytes(length)));
        }
        let length = (ticks as f64 / packets.max(1) as f64).round() as u32;
        head[4..].copy_from_slice(&1_u32.to_be_bytes());
        entries[..4].copy_from_slice(&(packets as u32).to_be_bytes());
        entries[4..8].copy_from_slice(&length.to_be_bytes());
    }
}
