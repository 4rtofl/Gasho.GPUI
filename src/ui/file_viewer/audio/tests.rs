// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Conditions 1 and 5 of 4rtofl/Gasho.GPUI#729, on the files of `tests/fixtures/audio`: each is three seconds of a tone
//! that rises from 200 Hz, at half the loudest, and at a twentieth of it from the middle on.

use super::super::formats::{Contents, Format};
use super::{MAX_PEAKS, PART, samples};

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
    (format.read)(bytes.to_vec(), part)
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
        let loudest = |from: usize, to: usize| {
            let part = &peaks[peaks.len() * from / 100..peaks.len() * to / 100];
            part.iter().copied().max().unwrap()
        };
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
