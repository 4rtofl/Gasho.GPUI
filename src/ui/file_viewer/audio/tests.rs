// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Conditions 1 and 5 of 4rtofl/Gasho.GPUI#729, on the files of `tests/fixtures/audio`: each is three seconds of a tone
//! that rises from 200 Hz, at half the loudest, and at a twentieth of it from the middle on.

use super::super::formats::{Contents, Format, Reads};
use super::mend::mend;
use super::{MAX_PEAKS, PART, RUN, drawn, samples};

const FILES: [(&str, &[u8]); 4] = [
    ("tone.mp3", include_bytes!("../../../../tests/fixtures/audio/tone.mp3")),
    ("tone.wav", include_bytes!("../../../../tests/fixtures/audio/tone.wav")),
    ("tone.m4a", include_bytes!("../../../../tests/fixtures/audio/tone.m4a")),
    (
        "tone.flac",
        include_bytes!("../../../../tests/fixtures/audio/tone.flac"),
    ),
];

fn read(name: &str, bytes: &[u8], part: usize) -> Contents {
    let format = Format::of(name).unwrap();
    assert_eq!(format.id, "audio", "{name}");
    let Reads::Whole(read) = format.reads else {
        panic!("{name}: the sound is read at once");
    };
    read(bytes.to_vec(), part)
}

/// The loudest of `peaks` from `from` to `to` percent of the way.
fn loudest(peaks: &[u8], from: usize, to: usize) -> u8 {
    let part = &peaks[peaks.len() * from / 100..peaks.len() * to / 100];
    part.iter().copied().max().unwrap()
}

/// Where `name` is in `bytes`.
fn position(bytes: &[u8], name: &[u8]) -> usize {
    bytes.windows(name.len()).position(|four| four == name).unwrap()
}

/// `bytes` with those from `after` bytes past where `name` is replaced by `with`.
fn patched(bytes: &[u8], name: &[u8], after: usize, with: &[u8]) -> Vec<u8> {
    let at = position(bytes, name) + after;
    let mut patched = bytes.to_vec();
    patched[at..at + with.len()].copy_from_slice(with);
    patched
}

// Condition 1.
#[test]
fn each_format_is_read_into_how_long_it_is_and_how_loud_all_along() {
    for (name, bytes) in FILES {
        let Contents::Sound { rate, frames, peaks } = read(&name.to_uppercase(), bytes, 0) else {
            panic!("{name} is not read");
        };
        let seconds = frames as f64 / f64::from(rate);
        // An m4a has up to three packets of silence around its sound.
        assert!((2.99..3.1).contains(&seconds), "{name}: {seconds} s");
        assert!(
            (MAX_PEAKS / 2..=MAX_PEAKS).contains(&peaks.len()),
            "{name}: {}",
            peaks.len()
        );
        let loudest = |from, to| loudest(&peaks, from, to);
        // An m4a of 48 kbps overshoots a sweep: it reaches 0.86 where the others reach 0.5.
        assert!(
            (110..=230).contains(&loudest(10, 45)),
            "{name}: {} of 255",
            loudest(10, 45)
        );
        assert!(
            (8..=20).contains(&loudest(60, 95)),
            "{name}: {} of 255",
            loudest(60, 95)
        );
    }
}

// A long one is not decoded whole for its waveform: every other run of it is not here.
#[test]
fn a_sound_there_is_no_time_to_decode_whole_is_drawn_as_loud_all_along() {
    for (name, bytes) in FILES {
        let Some(Contents::Sound { peaks, .. }) = drawn(bytes.to_vec(), |from, _| from / RUN % 2 == 1) else {
            panic!("{name} is not read");
        };
        for tenth in (0..100).step_by(10) {
            let loud = loudest(&peaks, tenth, tenth + 10);
            assert!(loud >= 8, "{name}: {loud} of 255 at {tenth}%");
        }
        assert!((110..=230).contains(&loudest(&peaks, 10, 45)), "{name}");
        assert!((8..=20).contains(&loudest(&peaks, 90, 98)), "{name}");
    }
}

// As the recorder of an Android writes one: the packets are told to last a frame more, or less, than they have.
#[test]
fn an_m4a_whose_packets_are_not_as_long_as_it_tells_is_played_without_gaps() {
    let (_, tone) = FILES[2];
    let Contents::Samples(whole) = read("a.m4a", tone, 1) else {
        panic!("it is not read");
    };
    for told in [1023_u32, 1025] {
        // Of the first entry of its table of times: how many packets, and how long each is.
        let bytes = patched(tone, b"stts", 16, &told.to_be_bytes());
        assert_eq!(read("a.m4a", &bytes, 1), Contents::Samples(whole.clone()), "{told}");
    }
}

// Of an hour of such a recording, each packet would be looked for from the start of a table of 150,000.
#[test]
fn an_m4a_that_tells_the_length_of_each_packet_is_read_as_one_that_tells_it_once() {
    const PACKETS: u32 = 131;
    let (_, tone) = FILES[2];
    let lengths: Vec<u8> = (0..PACKETS)
        .flat_map(|packet| [1, 1023 + packet % 3])
        .flat_map(u32::to_be_bytes)
        .collect();
    let mut bytes = patched(tone, b"stts", 8, &PACKETS.to_be_bytes());
    let table = position(&bytes, b"stts") + 12;
    let grown = lengths.len() as u32 - 16;
    for name in [b"moov", b"trak", b"mdia", b"minf", b"stbl", b"stts"] {
        let size = position(&bytes, name) - 4;
        let told = u32::from_be_bytes(bytes[size..size + 4].try_into().unwrap()) + grown;
        bytes[size..size + 4].copy_from_slice(&told.to_be_bytes());
    }
    bytes.splice(table..table + 16, lengths);
    assert_eq!(read("a.m4a", &bytes, 1), read("a.m4a", tone, 1));

    mend(&mut bytes);
    assert_eq!(
        bytes[table - 4..table + 8],
        [1, PACKETS, 1024].map(u32::to_be_bytes).concat(),
        "one entry: how many packets, and how long each is"
    );
}

// As a recorder of a web page writes one, 4 bytes short, and as what speaks as it is asked to sends one, or an app that
// crashed leaves it: with no length, or the most there can be.
#[test]
fn a_wav_that_tells_a_wrong_length_is_played_to_its_end() {
    let (name, tone) = FILES[1];
    let whole = read(name, tone, 1);
    let short = tone.len() as u32 - 8 - 4;
    for (all, sound) in [
        (short, None),
        (36, Some(0)),
        (0, Some(0)),
        (u32::MAX, Some(u32::MAX)),
        (short, Some(u32::MAX)),
    ] {
        let mut bytes = patched(tone, b"RIFF", 4, &all.to_le_bytes());
        if let Some(sound) = sound {
            bytes = patched(&bytes, b"data", 4, &sound.to_le_bytes());
        }
        assert_eq!(read(name, &bytes, 1), whole, "{all} and {sound:?}");
    }
    // One with no sound in it at all, which tells its own length, and has another part after that.
    let head = position(tone, b"data") + 8;
    let none = [&tone[..head], b"LIST\x04\0\0\0INFO"].concat();
    let none = patched(&none, b"RIFF", 4, &(none.len() as u32 - 8).to_le_bytes());
    let none = patched(&none, b"data", 4, &[0; 4]);
    assert!(matches!(read(name, &none, 0), Contents::Refused(_)));
}

// Of an odd length, with an item no byte follows to make it even, and longer than most apps write it.
#[test]
fn a_wav_is_read_whatever_it_has_before_its_sound() {
    let (name, tone) = FILES[1];
    let whole = read(name, tone, 1);
    let [info, sound] = [b"LIST", b"data"].map(|part| position(tone, part));
    for part in [
        &b"LIST\x05\0\0\0adtl\0\0"[..],
        b"LIST\x16\0\0\0INFOINAM\x01\0\0\0aIART\x01\0\0\0b",
        b"fact\x06\0\0\0\0\0\0\0\0\0",
    ] {
        let bytes = [&tone[..info], part, &tone[sound..]].concat();
        assert_eq!(read(name, &bytes, 1), whole, "{part:?}");
    }
}

#[test]
fn a_flac_with_the_tag_of_an_mp3_after_it_is_played_to_its_end() {
    let (name, tone) = FILES[3];
    let tag = [&b"TAG"[..], &[0; 125]].concat();
    assert_eq!(read(name, &[tone, &tag].concat(), 1), read(name, tone, 1));
}

#[test]
fn a_part_of_a_sound_read_by_itself_is_what_the_whole_has_there() {
    for (name, bytes) in FILES {
        let Contents::Samples(whole) = read(name, bytes, 1) else {
            panic!("{name} is not read");
        };
        let frames = whole.len() as u64 / 2;
        let Contents::Sound { frames: told, .. } = read(name, bytes, 0) else {
            unreachable!("it was read")
        };
        assert_eq!(frames, told, "{name}");
        let from = frames * 2 / 3;
        let part = samples(bytes.to_vec(), from..PART).unwrap();
        assert_eq!(part.len() as u64, (frames - from) * 2, "{name}");
        let apart = (whole[from as usize * 2..].iter())
            .zip(&part)
            .map(|(whole, part)| whole.abs_diff(*part))
            .max();
        assert!(apart <= Some(1), "{name}: {apart:?}");
        assert_eq!(
            read(name, bytes, 2),
            Contents::Samples(Vec::new()),
            "{name}: past its end"
        );
    }
}

// As `cat` joins a recording of two channels, a silent one here, and one of one.
#[test]
fn an_mp3_whose_channels_change_on_the_way_is_heard_to_its_end() {
    const PACKET: usize = 1152 * 2;
    let (name, tone) = FILES[0];
    // Of as many bits and frames a second as the tone.
    let mut silent = [0_u8; 182];
    silent[..4].copy_from_slice(&[0xff, 0xfb, 0x40, 0]);
    let joined = [silent.repeat(20), tone.to_vec()].concat();
    let [Contents::Samples(joined), Contents::Samples(alone)] = [&joined[..], tone].map(|bytes| read(name, bytes, 1))
    else {
        panic!("one is not read");
    };
    assert_eq!(joined.len(), alone.len() + 20 * PACKET);
    // The first packets of the tone need those before them.
    let apart = (joined[30 * PACKET..].iter())
        .zip(&alone[10 * PACKET..])
        .map(|(joined, alone)| joined.abs_diff(*alone))
        .max();
    assert!(apart <= Some(1), "{apart:?}");
}

// As it joins one of 22,050 frames a second, a silent one here, and one of 44,100.
#[test]
fn an_mp3_whose_rate_changes_on_the_way_is_as_long_and_as_high_all_along() {
    // Of a packet of the silent one, which has half the frames of one of the tone.
    const FRAMES: usize = 576;
    let (name, tone) = FILES[0];
    let mut silent = [0_u8; 104];
    silent[..4].copy_from_slice(&[0xff, 0xf3, 0x40, 0]);
    let joined = [silent.repeat(20), tone.to_vec()].concat();
    let [Contents::Samples(joined), Contents::Samples(alone)] = [&joined[..], tone].map(|bytes| read(name, bytes, 1))
    else {
        panic!("one is not read");
    };
    assert_eq!(joined.len(), 20 * FRAMES * 2 + alone.len() / 2);
    // Every other frame of the tone with those beside it, so that what is too high for half the frames is not in it. Its
    // first packets need those before them.
    let left = |of: &[i16], frame: usize| i32::from(of[frame * 2]);
    let apart = (10 * FRAMES..alone.len() / 4)
        .map(|frame| {
            let [before, at, after] = [0, 1, 2].map(|i| left(&alone, frame * 2 - 1 + i));
            left(&joined, 20 * FRAMES + frame).abs_diff((before + 2 * at + after) / 4)
        })
        .max();
    assert!(apart <= Some(2), "{apart:?}");
}

// A picture of its album: of an mp3 joined to another, and of one some apps give another kind of tag after it.
#[test]
fn what_looks_like_a_sound_in_a_tag_of_an_mp3_is_not_played() {
    let (name, tone) = FILES[0];
    let mut silent = [0_u8; 182];
    silent[..4].copy_from_slice(&[0xff, 0xfb, 0x40, 0]);
    let picture = silent.repeat(20);
    let length = [picture.len() >> 7, picture.len() & 0x7f].map(|seven_bits| seven_bits as u8);
    let tag = [&b"ID3\x04\0\0\0\0"[..], &length, &picture].concat();
    let [Contents::Samples(joined), Contents::Samples(alone)] =
        [&[tone, &tag, tone].concat()[..], tone].map(|bytes| read(name, bytes, 1))
    else {
        panic!("one is not read");
    };
    assert_eq!(joined.len(), alone.len() * 2);

    // Its head and its foot, which are told apart by `kind`, tell how long the picture and the foot are.
    let length = (picture.len() as u32 + 32).to_le_bytes();
    let end = |kind: u8| {
        [
            &b"APETAGEX\xd0\x07\0\0"[..],
            &length,
            &[1, 0, 0, 0, 0, 0, 0, kind],
            &[0; 8],
        ]
        .concat()
    };
    let tagged = [tone, &end(0xa0), &picture, &end(0x80)].concat();
    assert_eq!(read(name, &tagged, 1), Contents::Samples(alone));
}

// Condition 5.
#[test]
fn a_broken_file_is_refused() {
    for (name, bytes) in FILES {
        for broken in [&b""[..], b"not a sound", &[0; 5000], &bytes[..40]] {
            for part in [0, 1] {
                assert!(
                    matches!(read(name, broken, part), Contents::Refused(_)),
                    "{name}: {} bytes",
                    broken.len()
                );
            }
        }
    }
    // 20ms of it would fill the memory of the app.
    let (name, tone) = FILES[1];
    let bytes = patched(tone, b"fmt ", 12, &u32::MAX.to_le_bytes());
    assert!(
        matches!(read(name, &bytes, 0), Contents::Refused(_)),
        "4,294,967,295 frames a second"
    );
}

#[test]
fn a_file_cut_short_has_the_sound_that_is_left() {
    for (name, bytes) in FILES {
        // An m4a tells what is in it at its end.
        if name == "tone.m4a" {
            continue;
        }
        let Contents::Sound { rate, frames, .. } = read(name, &bytes[..bytes.len() / 2], 0) else {
            panic!("{name} is not read");
        };
        let seconds = frames as f64 / f64::from(rate);
        assert!((0.5..2.9).contains(&seconds), "{name}: {seconds} s");
    }
}
