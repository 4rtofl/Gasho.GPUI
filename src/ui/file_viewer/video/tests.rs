// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The conditions of 4rtofl/Gasho.GPUI#742, on the files of `tests/fixtures/video`: each is three seconds of 160 by 120,
//! ten pictures a second, a second of red, one of green and one of blue, with a tone of 440 Hz. They are read as the
//! app has its process read them, by a thread; and on Linux, played in Gasho Canary's window through a gasho-hub of the
//! test's own.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use gasho_gpui::i18n;

use super::messages::{Facts, Reason, Shown};
use super::movie::{BROKEN, Decoder, Part, Pictures, Sample, Samples};
use super::picture::{Decoded, Plane, Turn, bgra, fitted};
use super::reading::{By, Picture, Reading, Why};
use super::source::{BLOCK, Parts, Source};
use super::{SOUND_PART, Step, WITHIN, Way, vp9};

const MP4: &[u8] = include_bytes!("../../../../tests/fixtures/video/colors.mp4");
const TURNED: &[u8] = include_bytes!("../../../../tests/fixtures/video/turned.mp4");
const HEVC: &[u8] = include_bytes!("../../../../tests/fixtures/video/hevc.mov");
const OPUS: &[u8] = include_bytes!("../../../../tests/fixtures/video/opus.webm");
/// In fragments of a second, which tell nowhere how long it is; its pictures are VP9's, which every OS plays.
const FRAGMENTS: &[u8] = include_bytes!("../../../../tests/fixtures/video/fragments.mp4");
/// The same, but that its first second is in the tables at its start, and that each picture is shown 0.2 seconds after it
/// is decoded.
const TABLES: &[u8] = include_bytes!("../../../../tests/fixtures/video/tables.mp4");
/// Of one whose sound starts at its third second, what is after 1.5 seconds: what is before is in it all the same, and
/// its list of edits leaves it out.
const CUT: &[u8] = include_bytes!("../../../../tests/fixtures/video/cut.mp4");
/// Its first second is in the tables at its start too, the pictures and the sound of each fragment are by turns, and it
/// has a list of edits: as what records a screen writes it.
const RUNS: &[u8] = include_bytes!("../../../../tests/fixtures/video/runs.mp4");
/// Each picture and each packet of its sound is a fragment, and only the next tells how long some of them are.
const EVERY: &[u8] = include_bytes!("../../../../tests/fixtures/video/every.mp4");
/// Two put together without being coded again: a second of red of one, then the last second, of blue, of another that is
/// wider and whose sound has two sides and 44,100 frames a second. Each has its tone in its second half, and the first
/// second of the other, of green, is in it all the same: its list of edits leaves it out.
const JOINED: &[u8] = include_bytes!("../../../../tests/fixtures/video/joined.mp4");
/// The same, but that its pictures are H.264.
const JOINED_H264: &[u8] = include_bytes!("../../../../tests/fixtures/video/joined-h264.mp4");
/// A red picture, with no sound, which does not tell how long it is.
const ONE: &[u8] = include_bytes!("../../../../tests/fixtures/video/one.webm");
/// One that another is put in the middle of, which has tracks of its own as it is coded otherwise: a second of red, one of
/// blue, 240 by 120 and to be shown turned, then one of green. Each has its tone in its second half.
const TRACKS: &[u8] = include_bytes!("../../../../tests/fixtures/video/apart.mp4");
const VIDEOS: [(&str, &[u8]); 10] = [
    ("colors.mp4", MP4),
    (
        "colors.mov",
        include_bytes!("../../../../tests/fixtures/video/colors.mov"),
    ),
    // Those of its pictures that need no other, but for the first, do not tell what decodes them to forget those before.
    ("open.mp4", include_bytes!("../../../../tests/fixtures/video/open.mp4")),
    // Its second that needs no other is made from the one before it all the same, but that all of it is soon coded anew.
    (
        "refresh.mp4",
        include_bytes!("../../../../tests/fixtures/video/refresh.mp4"),
    ),
    ("fragments.mp4", FRAGMENTS),
    ("runs.mp4", RUNS),
    ("every.mp4", EVERY),
    ("opus.webm", OPUS),
    // Its green and its blue are of one cluster, and only the first picture of it needs no other.
    (
        "keys.webm",
        include_bytes!("../../../../tests/fixtures/video/keys.webm"),
    ),
    (
        "vorbis.webm",
        include_bytes!("../../../../tests/fixtures/video/vorbis.webm"),
    ),
];
/// The size of a video that is not to be read whole before it is played.
const LARGE: u64 = 200 * 1024 * 1024;

/// What reads a file that starts as `start` and has zeros after it, and how many bytes it was asked for.
fn parts(start: Vec<u8>) -> (Parts, Arc<AtomicU64>) {
    let asked = Arc::new(AtomicU64::new(0));
    let counted = asked.clone();
    let parts: Parts = Arc::new(move |from, length, _| {
        counted.fetch_add(length as u64, Ordering::Relaxed);
        let mut part = vec![0; length];
        let known = start.get(from as usize..).unwrap_or_default();
        let known = &known[..known.len().min(length)];
        part[..known.len()].copy_from_slice(known);
        Ok(part)
    });
    (parts, asked)
}

/// What is read of `video`, or why nothing is, as it is said while it opens.
fn read(video: &[u8]) -> Result<(Reading, Facts), String> {
    read_parts(parts(video.to_vec()).0, video.len() as u64)
}

fn read_parts(parts: Parts, size: u64) -> Result<(Reading, Facts), String> {
    let stop = Arc::new(AtomicBool::new(false));
    Reading::start(By::Thread(size), Source::new(parts, size, stop.clone()), stop).map_err(Why::opening)
}

/// What is said of a video that cannot be read.
fn broken() -> Option<String> {
    Some(i18n::text(BROKEN).into())
}

/// The video `read`, unless it is H.264 where there is nothing to decode it, which is then said.
fn played(name: &str, read: Result<(Reading, Facts), String>) -> Option<(Reading, Facts)> {
    match read {
        Ok(read) => Some(read),
        #[cfg(target_os = "linux")]
        Err(why) if why == i18n::text(super::h264::NOT_HERE) && !name.ends_with(".webm") => {
            // Not `eprintln!`, which is kept from the log of a test that passes.
            let _ = std::io::Write::write_all(
                &mut std::io::stderr(),
                format!("{name} is not tried: no H.264 is decoded here\n").as_bytes(),
            );
            None
        }
        Err(why) => panic!("{name}: {why}"),
    }
}

/// What the middle of `picture` is of.
fn color(picture: &Picture) -> &'static str {
    let size = picture.image.size(0);
    let middle = (size.height.0 / 2 * size.width.0 + size.width.0 / 2) as usize * 4;
    let pixels = picture.image.as_bytes(0).expect("it has its pixels");
    match &pixels[middle..middle + 4] {
        [0..=40, 0..=40, 215..=255, 255] => "red",
        [0..=40, 215..=255, 0..=40, 255] => "green",
        [215..=255, 0..=40, 0..=40, 255] => "blue",
        _ => "of no color it has",
    }
}

fn near(one: f64, other: f64) -> bool {
    (one - other).abs() < 0.01
}

// Conditions 1 and 2.
#[test]
fn a_video_shows_the_pictures_and_plays_the_sound_from_where_it_is_gone_to() {
    for (name, video) in VIDEOS {
        let Some((mut reading, facts)) = played(name, read(video)) else {
            continue;
        };
        assert!((2.99..3.1).contains(&facts.length), "{name}: {} s", facts.length);
        assert_eq!((facts.rate, &facts.mute), (Some(48_000), &None), "{name}");

        for (at, shown, of) in [
            (0., 0., "red"),
            (1.55, 1.5, "green"),
            (9., 2.9, "blue"),
            (0.42, 0.4, "red"),
        ] {
            let picture = reading.picture(Some(at), 0., WITHIN).unwrap().expect("a picture");
            assert!(near(picture.at, shown), "{name} at {at}: {}", picture.at);
            assert_eq!(color(&picture), of, "{name} at {at}");
        }
        // It goes on from there to its end.
        let mut next = 0.5;
        while let Some(picture) = reading.picture(None, 0., WITHIN).unwrap() {
            assert!(near(picture.at, next), "{name}: {} after {next}", picture.at);
            next += 0.1;
        }
        assert!(near(next, 3.), "{name} ends at {next}");
        // Those another is already to be shown after are left out, and it goes on from that one.
        reading.picture(Some(1.), 0., WITHIN).unwrap();
        for at in [1.3, 1.4] {
            let late = reading.picture(None, 1.35, WITHIN).unwrap().expect("a picture");
            assert!(near(late.at, at), "{name}: {} for {at}", late.at);
        }

        for part in [0, 1, 0] {
            let sound = reading.sound(part).unwrap();
            assert_eq!(sound.len() as u64, SOUND_PART * 2, "{name}: {part}");
            // A second, away from where it starts.
            let (waves, loudest) = heard(&sound, 8000, 48_000);
            assert!((435..=445).contains(&waves), "{name}: {part}: {waves} Hz");
            assert!((2500..6500).contains(&loudest), "{name}: {part}: {loudest}");
        }
    }
}

/// How many waves the left of `sound` has in the `count` frames from `from` on, and how loud they are.
fn heard(sound: &[i16], from: usize, count: usize) -> (usize, u16) {
    let left: Vec<i16> = sound.iter().copied().step_by(2).skip(from).take(count).collect();
    let waves = left.windows(2).filter(|two| two[0] < 0 && two[1] >= 0).count();
    (waves, left.iter().map(|side| side.unsigned_abs()).max().unwrap())
}

// As AVFoundation writes one whose first part, which has tracks of its own, was taken out: they take no time, and tell no
// edit.
#[test]
fn a_track_all_of_which_was_taken_out_is_not_played() {
    let places = |name: &[u8]| -> Vec<usize> {
        (TRACKS.windows(4).enumerate())
            .filter(|(_, four)| *four == name)
            .map(|(at, _)| at)
            .collect()
    };
    let (headers, edits) = (places(b"tkhd"), places(b"edts"));
    let without = |tracks: [usize; 2]| {
        let mut video = TRACKS.to_vec();
        for track in tracks {
            let (header, edit) = (headers[track], edits[track]);
            video[header + 24..header + 28].fill(0);
            video[edit..edit + 4].copy_from_slice(b"free");
        }
        read(&video).unwrap()
    };
    let (mut reading, facts) = without([0, 1]);
    let picture = reading.picture(Some(0.), 0., WITHIN).unwrap().expect("a picture");
    let size = picture.image.size(0);
    assert_eq!((color(&picture), size.width.0, size.height.0), ("blue", 120, 240));
    let rate = facts.rate.expect("it has a sound") as usize;
    let (waves, _) = heard(&reading.sound(0).unwrap(), rate / 2 + rate / 20, rate * 2 / 5);
    assert!((174..=178).contains(&waves), "{waves} waves");

    let (_, facts) = without([1, 3]);
    assert_eq!((facts.rate, facts.mute), (None, None), "no sound is left");
}

// It tells that its colors are those of BT.601 under the name BT.470BG has: a picture as large as this one was taken for
// one of BT.709, and its green was darker.
#[test]
fn a_large_picture_has_the_colors_it_tells_and_not_those_of_its_size() {
    let video = include_bytes!("../../../../tests/fixtures/video/bt470bg.mp4");
    let Some((mut reading, _)) = played("bt470bg.mp4", read(video)) else {
        return;
    };
    let picture = reading.picture(Some(0.), 0., WITHIN).unwrap().expect("a picture");
    let pixel = &picture.image.as_bytes(0).unwrap()[..4];
    let green = [0_u8, 255, 0, 255];
    assert!(
        pixel.iter().zip(green).all(|(one, other)| one.abs_diff(other) < 10),
        "{pixel:?}"
    );
}

// As ffmpeg makes a webm of PNGs, unless it is told otherwise.
#[test]
fn a_webm_whose_pictures_are_kept_as_green_blue_and_red_has_their_colors() {
    let (mut reading, _) = read(include_bytes!("../../../../tests/fixtures/video/rgb.webm")).unwrap();
    let picture = reading.picture(Some(0.), 0., WITHIN).unwrap().expect("a picture");
    let pixel = &picture.image.as_bytes(0).unwrap()[..4];
    let orange = [64_u8, 128, 192, 255];
    assert!(
        pixel.iter().zip(orange).all(|(one, other)| one.abs_diff(other) < 5),
        "{pixel:?}"
    );
}

#[test]
fn a_video_taken_on_its_side_is_shown_upright() {
    let Some((mut reading, _)) = played("turned.mp4", read(TURNED)) else {
        return;
    };
    let picture = reading.picture(Some(0.), 0., WITHIN).unwrap().expect("a picture");
    let size = picture.image.size(0);
    assert_eq!((size.width.0, size.height.0), (120, 160));
}

#[test]
fn a_webm_that_does_not_tell_how_long_it_is_is_as_long_as_it_goes() {
    // As a browser records one: in place of its `Duration` of 8 bytes, a `Void` of 9.
    let mut video = OPUS.to_vec();
    let duration = (video.windows(3))
        .position(|three| three == [0x44, 0x89, 0x88])
        .expect("ffmpeg writes one");
    video[duration..duration + 2].copy_from_slice(&[0xec, 0x89]);
    let (mut reading, facts) = read(&video).unwrap();
    assert!((2.85..3.1).contains(&facts.length), "{} s", facts.length);
    let picture = reading.picture(Some(2.), 0., WITHIN).unwrap().expect("a picture");
    assert_eq!(color(&picture), "blue");
}

#[test]
fn a_webm_of_one_picture_that_does_not_tell_how_long_it_is_shows_it() {
    let (mut reading, facts) = read(ONE).unwrap();
    assert_eq!((facts.length, facts.rate, &facts.mute), (0., None, &None));
    let picture = reading.picture(Some(0.), 0., WITHIN).unwrap().expect("a picture");
    assert_eq!(color(&picture), "red");
    assert!(reading.picture(None, 0., WITHIN).unwrap().is_none());
}

// What was cut off was shown and heard, and the rest came later than the other track's.
#[test]
fn a_video_cut_without_being_coded_again_starts_and_ends_where_it_was_cut() {
    let (mut reading, facts) = read(CUT).unwrap();
    assert!(near(facts.length, 1.5), "{} s", facts.length);
    for (at, of) in [(0., "green"), (0.45, "green"), (0.55, "blue"), (0.05, "green")] {
        let picture = reading.picture(Some(at), 0., WITHIN).unwrap().expect("a picture");
        assert_eq!(color(&picture), of, "at {at}");
        assert!((0. ..=at + 0.01).contains(&picture.at), "at {at}: {}", picture.at);
    }
    let mut last = 0.;
    while let Some(picture) = reading.picture(None, 0., WITHIN).unwrap() {
        last = picture.at;
    }
    assert!(near(last, 1.4), "it ends at {last}");
    let sound = reading.sound(0).unwrap();
    let heard = sound.iter().position(|side| side.unsigned_abs() > 1500).unwrap() / 2;
    assert!((23_500..24_800).contains(&heard), "from the frame {heard}");
}

// As QuickTime Player leaves one that another was added to, or that something was taken out of: the pictures of the other
// were not shown, and its sound was played at another speed.
#[test]
fn a_video_put_together_without_being_coded_again_shows_and_plays_each_of_its_parts() {
    for (name, video) in [("joined.mp4", JOINED), ("joined-h264.mp4", JOINED_H264)] {
        let Some((mut reading, facts)) = played(name, read(video)) else {
            continue;
        };
        assert!(near(facts.length, 2.), "{name}: {} s", facts.length);
        let mut next = 0.;
        let mut shown = reading.picture(Some(0.), 0., WITHIN).unwrap();
        while let Some(picture) = shown {
            assert!(near(picture.at, next), "{name}: {} for {next}", picture.at);
            let of = if next < 0.95 { ("red", 160) } else { ("blue", 240) };
            assert_eq!((color(&picture), picture.image.size(0).width.0), of, "{name} at {next}");
            next += 0.1;
            shown = reading.picture(None, 0., WITHIN).unwrap();
        }
        assert!(near(next, 2.), "{name} ends at {next}");
        for (at, shown, of) in [
            (1.55, 1.5, "blue"),
            (0.55, 0.5, "red"),
            (1., 1., "blue"),
            (9., 1.9, "blue"),
        ] {
            let picture = reading.picture(Some(at), 0., WITHIN).unwrap().expect("a picture");
            assert!(near(picture.at, shown), "{name} at {at}: {}", picture.at);
            assert_eq!(color(&picture), of, "{name} at {at}");
        }

        let last = reading.sound(1).unwrap();
        let sound = [reading.sound(0).unwrap(), last].concat();
        assert_eq!(sound.len(), 2 * 2 * 48_000, "{name}");
        for (half, heard) in [false, true, false, true].into_iter().enumerate() {
            // Away from where it starts and ends.
            let (waves, loudest) = self::heard(&sound, 24_000 * half + 2400, 19_200);
            if heard {
                assert!((174..=178).contains(&waves), "{name}: {half}: {waves} waves");
                assert!((2500..6500).contains(&loudest), "{name}: {half}: {loudest}");
            } else {
                assert!(loudest < 500, "{name}: {half}: {loudest}");
            }
        }
    }
}

// The picture before the one put in the middle stayed instead of it, with no sound.
#[test]
fn a_video_put_together_from_several_tracks_shows_and_plays_each_in_its_turn() {
    let (mut reading, facts) = read(TRACKS).unwrap();
    assert!(near(facts.length, 3.), "{} s", facts.length);
    let of = |at: f64| [("red", 160, 120), ("blue", 120, 240), ("green", 160, 120)][(at + 0.05) as usize];
    let look = |picture: &Picture| {
        let size = picture.image.size(0);
        (color(picture), size.width.0, size.height.0)
    };
    let mut next = 0.;
    let mut shown = reading.picture(Some(0.), 0., WITHIN).unwrap();
    while let Some(picture) = shown {
        assert!(near(picture.at, next), "{} for {next}", picture.at);
        assert_eq!(look(&picture), of(next), "at {next}");
        next += 0.1;
        shown = reading.picture(None, 0., WITHIN).unwrap();
    }
    assert!(near(next, 3.), "it ends at {next}");
    for (at, shown) in [(1.55, 1.5), (0.55, 0.5), (2.05, 2.), (1., 1.), (9., 2.9)] {
        let picture = reading.picture(Some(at), 0., WITHIN).unwrap().expect("a picture");
        assert!(near(picture.at, shown), "at {at}: {}", picture.at);
        assert_eq!(look(&picture), of(shown), "at {at}");
    }
    let sound = [0, 1, 2].map(|part| reading.sound(part).unwrap()).concat();
    assert_eq!(sound.len(), 2 * 3 * 48_000);
    for half in 0..6 {
        let (waves, loudest) = heard(&sound, 24_000 * half + 2400, 19_200);
        if half % 2 == 1 {
            assert!((174..=178).contains(&waves), "{half}: {waves} waves");
            assert!((2500..6500).contains(&loudest), "{half}: {loudest}");
        } else {
            assert!(loudest < 500, "{half}: {loudest}");
        }
    }

    // As one of two languages, and of two angles: all of it is while the first is, or it ended before where the video was
    // cut from.
    for cut in [false, true] {
        let mut video = TRACKS.to_vec();
        for at in 0..video.len() - 36 {
            // Its type, 4 bytes, how many edits there are, then the first: how long it is, and that it has nothing.
            if &video[at..at + 4] == b"elst" && video[at + 16..at + 20] == [0xff; 4] {
                video[at + 12..at + 16].fill(0);
                if cut {
                    // From where the second takes it: where it ends, a second of pictures or 45 packets on.
                    let from = &mut video[at + 28..at + 32];
                    let ends: u32 = if *from == [0; 4] { 10_240 } else { 45 * 1024 };
                    from.copy_from_slice(&ends.to_be_bytes());
                }
            }
        }
        let (mut reading, facts) = read(&video).unwrap();
        assert!(near(facts.length, 3.), "{cut}: {} s", facts.length);
        let picture = reading.picture(Some(0.5), 0., WITHIN).unwrap().expect("a picture");
        assert_eq!(look(&picture), of(0.5), "{cut}");
        let picture = reading.picture(Some(1.5), 0., WITHIN).unwrap().expect("a picture");
        assert!(near(picture.at, 0.9), "{cut}: {}", picture.at);
        let (waves, _) = heard(&reading.sound(0).unwrap(), 24_000 + 2400, 19_200);
        assert!((174..=178).contains(&waves), "{cut}: {waves} waves");
    }
}

// It stopped at the last picture of the first, and the sound went on.
#[test]
fn a_video_put_together_with_one_that_is_not_played_says_so_before_it_plays() {
    for (name, video) in [("joined.mp4", JOINED), ("apart.mp4", TRACKS)] {
        let mut video = video.to_vec();
        let other = video.windows(4).rposition(|four| four == b"vp09").unwrap();
        video[other..other + 4].copy_from_slice(b"apch");
        assert_eq!(
            read(&video).err().as_deref(),
            Some("この動画は再生できません。ProRes の映像には対応していません。"),
            "{name}"
        );
    }
}

// ffmpeg tells of one that it does not know the length of yet when the next one starts. There was a silence before each of
// the sound, and the next was over it; the picture before stayed, and one was not shown.
#[test]
fn a_video_whose_fragments_are_told_by_when_they_end_is_shown_and_heard_whole() {
    let mut video = EVERY.to_vec();
    let mut late = [0, 0];
    for at in 0..video.len() - 16 {
        // Its type, 4 bytes, the number of its track, then how long its one sample is.
        if &video[at..at + 4] == b"tfhd" && video[at + 12..at + 16] == [0; 4] {
            late[usize::from(video[at + 11]) - 1] += 1;
            let start = at + video[at..].windows(4).position(|four| four == b"tfdt").unwrap() + 8;
            let told = u64::from_be_bytes(video[start..start + 8].try_into().unwrap());
            video[start..start + 8].copy_from_slice(&(told + 1024).to_be_bytes());
        }
    }
    assert!(late[0] > 0 && late[1] > 10, "{late:?}");
    let (mut reading, _) = read(&video).unwrap();
    let mut next = 0.;
    let mut shown = reading.picture(Some(0.), 0., WITHIN).unwrap();
    while let Some(picture) = shown {
        assert!(near(picture.at, next), "{} for {next}", picture.at);
        next += 0.1;
        shown = reading.picture(None, 0., WITHIN).unwrap();
    }
    assert!(near(next, 3.), "it ends at {next}");
    for part in 0..2 {
        let (waves, loudest) = heard(&reading.sound(part).unwrap(), 8000, 48_000);
        assert!(
            (435..=445).contains(&waves) && loudest < 6500,
            "{part}: {waves} Hz, {loudest}"
        );
    }
}

/// The boxes of the mp4 `video`, each whole.
fn boxes(mut video: &[u8]) -> Vec<&[u8]> {
    let mut boxes = Vec::new();
    while let Some(size) = video.first_chunk::<4>() {
        let (one, after) = video.split_at(u32::from_be_bytes(*size) as usize);
        boxes.push(one);
        video = after;
    }
    boxes
}

// As After Effects ends what it tells of a mov for people, which was read on for ever, or past the end of the file.
#[test]
fn a_mov_is_played_whatever_it_tells_for_people() {
    let mut boxes: Vec<Vec<u8>> = boxes(CUT).into_iter().map(<[u8]>::to_vec).collect();
    let moov = boxes.last_mut().unwrap();
    assert_eq!(&moov[4..8], b"moov");
    moov.extend_from_slice(b"\0\0\0\x0cudta\0\0\0\0");
    let size = moov.len() as u32;
    moov[..4].copy_from_slice(&size.to_be_bytes());
    for after in [&b""[..], b"\0\0\0\x08free"] {
        let video = [&boxes.concat()[..], after].concat();
        let (mut reading, facts) = read(&video).unwrap();
        assert!(near(facts.length, 1.5), "{} s", facts.length);
        let picture = reading.picture(Some(0.), 0., WITHIN).unwrap().expect("a picture");
        assert_eq!(color(&picture), "green");
    }
}

// As one that was not written whole: a box that tells that it has nothing was read again and again, for 30 seconds.
#[test]
fn a_mov_whose_tables_stop_short_is_refused_at_once() {
    let boxes: Vec<Vec<u8>> = boxes(CUT).into_iter().map(<[u8]>::to_vec).collect();
    let (moov, before) = boxes.split_last().unwrap();
    let mut longer = moov.clone();
    longer.extend_from_slice(&[0; 16]);
    let size = longer.len() as u32;
    longer[..4].copy_from_slice(&size.to_be_bytes());
    let mut empty = moov.clone();
    assert_eq!(&empty[12..16], b"mvhd");
    empty[8..12].fill(0);
    for moov in [longer, empty] {
        let started = Instant::now();
        let video = [before.concat(), moov].concat();
        assert_eq!(read(&video).err(), broken());
        assert!(started.elapsed() < Duration::from_secs(10));
    }
}

// The second of those it is joined from tells that what is in it takes no room: that was read again and again, too.
#[test]
fn a_video_joined_from_one_that_tells_its_coding_wrong_is_refused_at_once() {
    let mut video = JOINED.to_vec();
    let way = video.windows(4).rposition(|kind| kind == b"vp09").unwrap();
    video[way..way + 4].copy_from_slice(b"avc1");
    assert_eq!(&video[way + 86..way + 90], b"vpcC");
    video[way + 82..way + 86].fill(0);
    let started = Instant::now();
    assert_eq!(read(&video).err(), broken());
    assert!(started.elapsed() < Duration::from_secs(10));
}

// As one that was not downloaded whole: its second fragment is told of, and not there.
#[test]
fn a_video_whose_end_is_missing_shows_its_last_picture_there() {
    let boxes = boxes(FRAGMENTS);
    let mut fragments = (boxes.iter().enumerate()).filter(|(_, one)| &one[4..8] == b"moof");
    let (second, _) = fragments.nth(1).unwrap();
    let (mut reading, facts) = read(&boxes[..=second].concat()).unwrap();
    assert!((1.99..2.1).contains(&facts.length), "{} s", facts.length);
    let picture = reading.picture(Some(1.55), 0., WITHIN).unwrap().expect("a picture");
    assert!(near(picture.at, 0.9) && color(&picture) == "red", "{}", picture.at);
    assert!(reading.picture(None, 0., WITHIN).unwrap().is_none());
    assert!(reading.sound(0).is_ok());
}

// The same, of one that is put together of others, none of the last of which is there. It was said to be broken.
#[test]
fn a_video_whose_last_part_is_missing_shows_the_picture_before_it_there() {
    let mut video = TRACKS.to_vec();
    let of_kind = |kind: &[u8; 4]| -> Vec<usize> {
        let kinds = TRACKS.windows(4).enumerate();
        kinds.filter(|(_, four)| four == kind).map(|(at, _)| at).collect()
    };
    // The green is taken out.
    let edits = of_kind(b"elst")[0] + 8;
    assert_eq!(video[edits..edits + 4], [0, 0, 0, 3]);
    video[edits + 3] = 2;
    // The blue is past the end of the file.
    let blue = of_kind(b"stco")[2] + 12;
    video[blue..blue + 4].copy_from_slice(&(TRACKS.len() as u32).to_be_bytes());
    let (mut reading, _) = read(&video).unwrap();
    let picture = reading.picture(Some(1.55), 0., WITHIN).unwrap().expect("a picture");
    assert!(near(picture.at, 0.9) && color(&picture) == "red", "{}", picture.at);
    assert!(reading.picture(None, 0., WITHIN).unwrap().is_none());
}

// It was all read before it played: what tells of each fragment is before it.
#[test]
fn a_video_in_fragments_is_played_long_before_it_is_all_read() {
    let mut video = Vec::new();
    let mut last = Vec::new();
    for one in boxes(FRAGMENTS) {
        match &one[4..8] {
            b"moof" => last = one.to_vec(),
            b"mdat" => last.extend_from_slice(one),
            _ => {}
        }
        if &one[4..8] != b"mfra" {
            video.extend_from_slice(one);
        }
    }
    let apart: u32 = 1 << 20;
    for _ in 0..100 {
        video.extend_from_slice(&apart.to_be_bytes());
        video.extend_from_slice(b"free");
        video.resize(video.len() + apart as usize - 8, 0);
        video.extend_from_slice(&last);
    }
    let size = video.len() as u64;
    let (parts, asked) = parts(video);
    let (mut reading, facts) = read_parts(parts, size).unwrap();
    assert!((104.5..104.8).contains(&facts.length), "{} s", facts.length);
    let picture = reading.picture(Some(1.55), 0., WITHIN).unwrap().expect("a picture");
    assert_eq!(color(&picture), "green");
    let asked = asked.load(Ordering::Relaxed);
    assert!(asked < size / 8, "{asked} bytes of {size}");
}

// As ffmpeg gives one that is told `frag_keyframe` alone.
#[test]
fn the_fragments_of_a_video_go_on_from_what_its_tables_have() {
    let (mut reading, facts) = read(TABLES).unwrap();
    assert!(near(facts.length, 3.2), "{} s", facts.length);
    let mut next = 0.2;
    let mut shown = reading.picture(Some(0.), 0., WITHIN).unwrap();
    while let Some(picture) = shown {
        assert!(near(picture.at, next), "{} for {next}", picture.at);
        next += 0.1;
        shown = reading.picture(None, 0., WITHIN).unwrap();
    }
    assert!(near(next, 3.2), "it ends at {next}");
}

// As macOS leaves a recording that was stopped halfway: its edits are as long as its tables, and its fragments do not tell
// when they start.
#[test]
fn a_recording_that_was_not_ended_is_played_to_its_last_fragment() {
    let mut video = RUNS.to_vec();
    for at in 0..video.len() - 4 {
        match &video[at..at + 4] {
            b"tfdt" => video[at..at + 4].copy_from_slice(b"free"),
            // Its first edit comes after what is told of the list and how many it has.
            b"elst" => video[at + 12..at + 16].copy_from_slice(&1000_u32.to_be_bytes()),
            _ => {}
        }
    }
    let (mut reading, facts) = read(&video).unwrap();
    assert!((2.99..3.1).contains(&facts.length), "{} s", facts.length);
    let mut shown = reading.picture(Some(0.), 0., WITHIN).unwrap();
    let mut next = 0.;
    while let Some(picture) = shown {
        assert!(near(picture.at, next), "{} for {next}", picture.at);
        next += 0.1;
        shown = reading.picture(None, 0., WITHIN).unwrap();
    }
    assert!(near(next, 3.), "it ends at {next}");
    let sound = reading.sound(2).unwrap();
    let heard = sound.iter().rposition(|side| side.unsigned_abs() > 1500).unwrap() / 2;
    // From 2.73 seconds on.
    assert!(heard > 10_000, "to the frame {heard}");
}

// As a camera that has been on for an hour gives one: nothing was shown for that hour.
#[test]
fn a_video_whose_times_start_late_starts_at_once() {
    let mut video = FRAGMENTS.to_vec();
    let starts: Vec<usize> = (video.windows(4).enumerate())
        .filter_map(|(at, four)| (four == b"tfdt").then_some(at + 8))
        .collect();
    // Its pictures, then its sound, each in ticks of its own.
    for (at, ticks) in starts.into_iter().zip([10_240_u64, 48_000].into_iter().cycle()) {
        let start = u64::from_be_bytes(video[at..at + 8].try_into().unwrap());
        video[at..at + 8].copy_from_slice(&(start + 3600 * ticks).to_be_bytes());
    }
    let (mut reading, facts) = read(&video).unwrap();
    assert!((2.99..3.1).contains(&facts.length), "{} s", facts.length);
    let picture = reading.picture(Some(1.55), 0., WITHIN).unwrap().expect("a picture");
    assert!(near(picture.at, 1.5) && color(&picture) == "green", "{}", picture.at);
    assert!(reading.sound(0).unwrap().iter().any(|side| side.unsigned_abs() > 2500));
}

/// A webm of `seconds` as a browser records one, which tells neither where its clusters are nor how long it is: those of
/// [`OPUS`], a second each, by turns, each with `apart` bytes of nothing after it that start as a cluster does. The first
/// is at `late` seconds.
fn recorded(seconds: usize, apart: usize, late: u32) -> Vec<u8> {
    const CLUSTER: [u8; 4] = [0x1f, 0x43, 0xb6, 0x75];
    let at = |mark: &[u8]| {
        (OPUS.windows(mark.len()).enumerate())
            .filter_map(|(at, bytes)| (bytes == mark).then_some(at))
            .collect::<Vec<_>>()
    };
    let clusters = at(&CLUSTER);
    let index = at(&[0x1c, 0x53, 0xbb, 0x6b]);
    let ends = [clusters[1], clusters[2], *index.last().unwrap()];
    let long = |length: usize| ((1 << 56) | length as u64).to_be_bytes();

    let mut video = OPUS[..clusters[0]].to_vec();
    // Of its `Segment`, the size; and a `Void` in place of its `SeekHead` and of its `Duration`.
    let segment = at(&[0x18, 0x53, 0x80, 0x67])[0] + 4;
    video[segment..segment + 8].copy_from_slice(&[1, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]);
    let seeks = at(&[0x11, 0x4d, 0x9b, 0x74])[0];
    let size = video[seeks + 4] + 3;
    video[seeks..seeks + 2].copy_from_slice(&[0xec, size]);
    let duration = at(&[0x44, 0x89, 0x88])[0];
    video[duration..duration + 2].copy_from_slice(&[0xec, 0x89]);
    for second in 0..seconds {
        let (from, end) = (clusters[second % 3], ends[second % 3]);
        // After its id and its size: when it starts, in 1 or 2 bytes, then its blocks.
        let from = from + OPUS[from..end].iter().position(|&byte| byte == 0xe7).unwrap();
        let blocks = from + 2 + usize::from(OPUS[from + 1] & 0x7f);
        let start = OPUS[from + 2..blocks]
            .iter()
            .fold(0, |start, &byte| (start << 8) | u32::from(byte));
        let start = start + (late + (second - second % 3) as u32) * 1000;
        video.extend_from_slice(&CLUSTER);
        video.extend_from_slice(&long(6 + end - blocks));
        video.extend_from_slice(&[0xe7, 0x84]);
        video.extend_from_slice(&start.to_be_bytes());
        video.extend_from_slice(&OPUS[blocks..end]);
        video.push(0xec);
        video.extend_from_slice(&long(apart));
        video.extend_from_slice(&CLUSTER);
        video.resize(video.len() + apart - CLUSTER.len(), 0);
    }
    video
}

#[test]
fn a_recorded_webm_is_as_long_as_it_goes_whatever_is_after_its_last_picture() {
    for apart in [100, 5 << 20] {
        let (_, facts) = read(&recorded(3, apart, 0)).unwrap();
        assert!((2.85..3.1).contains(&facts.length), "{} s", facts.length);
    }
}

// As a part of a longer one that keeps its times, whatever it tells of how long it is.
#[test]
fn a_webm_whose_times_start_late_starts_at_once() {
    let length = (OPUS.windows(3))
        .position(|three| three == [0x44, 0x89, 0x88])
        .expect("ffmpeg writes one");
    for told in [None, Some(13_008_f64), Some(3008.)] {
        let mut video = recorded(3, 100, 10);
        if let Some(told) = told {
            video[length..length + 2].copy_from_slice(&[0x44, 0x89]);
            video[length + 3..length + 11].copy_from_slice(&told.to_be_bytes());
        }
        let (mut reading, facts) = read(&video).unwrap();
        assert!((2.85..3.1).contains(&facts.length), "{told:?}: {} s", facts.length);
        for (at, shown, of) in [(0., 0., "red"), (1.55, 1.5, "green"), (2.05, 2., "blue")] {
            let picture = reading.picture(Some(at), 0., WITHIN).unwrap().expect("a picture");
            assert!(near(picture.at, shown), "{told:?} at {at}: {}", picture.at);
            assert_eq!(color(&picture), of, "{told:?} at {at}");
        }
        let heard = (reading.sound(0).unwrap().iter()).position(|side| side.unsigned_abs() > 2500);
        assert!(heard.is_some_and(|at| at < 9600), "{told:?}: {heard:?}");
    }
}

// It was read from its start to where it was gone to, some of it many times over.
#[test]
fn a_recorded_webm_is_gone_to_the_end_of_without_what_is_before_being_read() {
    let video = recorded(120, 1 << 20, 0);
    let size = video.len() as u64;
    let (parts, asked) = parts(video);
    let (mut reading, facts) = read_parts(parts, size).unwrap();
    assert!((119.8..120.1).contains(&facts.length), "{} s", facts.length);
    for (at, shown, of) in [
        (110.55, 110.5, "blue"),
        (61.15, 61.1, "green"),
        (90.05, 90., "red"),
        (0., 0., "red"),
    ] {
        let picture = reading.picture(Some(at), 0., WITHIN).unwrap().expect("a picture");
        assert!(near(picture.at, shown), "at {at}: {}", picture.at);
        assert_eq!(color(&picture), of, "at {at}");
    }
    let sound = reading.sound(100 * 48_000 / SOUND_PART).unwrap();
    let silent = sound
        .chunks(9600)
        .filter(|some| some.iter().all(|side| side.unsigned_abs() < 2000));
    assert_eq!(silent.count(), 0, "it is heard all along");
    let asked = asked.load(Ordering::Relaxed);
    assert!(asked < size / 2, "{asked} bytes of {size}");
}

#[test]
fn a_sound_that_tells_a_rate_no_device_has_is_not_played() {
    let (_, vorbis) = VIDEOS.iter().find(|(name, _)| *name == "vorbis.webm").unwrap();
    let mut video = vorbis.to_vec();
    // Its track tells its frames a second, in 8 bytes, after what they are and how many bytes they take.
    let told = [&[0xb5, 0x88][..], &48_000_f64.to_be_bytes()].concat();
    let rate = video.windows(10).position(|ten| ten == told).unwrap() + 2;
    video[rate..rate + 8].copy_from_slice(&f64::from(0x7fff_ffff_u32).to_be_bytes());
    let (_, facts) = read(&video).unwrap();
    assert_eq!(facts.rate, None);
    assert!(facts.mute.is_some());
}

// Condition 2.
#[test]
fn a_video_that_is_not_played_says_why() {
    let why = read(HEVC).err();
    assert_eq!(
        why.as_deref(),
        Some("この動画は再生できません。HEVC の映像には対応していません。")
    );
    #[cfg(target_os = "linux")]
    assert_eq!(read(MP4).err(), Some(i18n::text(super::h264::NOT_HERE).into()));
}

// Condition 3.
#[test]
fn a_large_video_is_played_long_before_it_is_all_read() {
    for (name, video) in VIDEOS {
        let (parts, asked) = parts(large(name, video));
        let Some((mut reading, facts)) = played(name, read_parts(parts, LARGE)) else {
            continue;
        };
        assert!((2.99..3.1).contains(&facts.length), "{name}: {} s", facts.length);
        let picture = reading.picture(Some(0.), 0., WITHIN).unwrap().expect("a picture");
        assert_eq!(color(&picture), "red", "{name}");
        assert!(reading.sound(0).unwrap().iter().any(|side| side.unsigned_abs() > 2500));
        let asked = asked.load(Ordering::Relaxed);
        assert!(asked < LARGE / 20, "{name}: {asked} bytes");
    }
}

/// How `video` starts with, after it, what has nothing to play in it and takes it to [`LARGE`] bytes.
fn large(name: &str, video: &[u8]) -> Vec<u8> {
    let left = LARGE - video.len() as u64;
    let mut large = video.to_vec();
    if name.ends_with(".webm") {
        // A `Void`: its id, then its size in 8 bytes.
        large.push(0xec);
        large.extend_from_slice(&((1 << 56) | (left - 9)).to_be_bytes());
    } else {
        large.extend_from_slice(&(left as u32).to_be_bytes());
        large.extend_from_slice(b"free");
    }
    large
}

#[test]
fn the_parts_of_a_file_are_read_ahead_and_each_of_them_once() {
    let size = BLOCK * 5 + 10;
    let start: Vec<u8> = (0..size).map(|at| (at / 1000) as u8).collect();
    let (parts, asked) = parts(start.clone());
    let mut source = Source::new(parts, size, Arc::default());
    let step: u64 = 100_000;
    for from in (0..size).step_by(step as usize) {
        let length = step.min(size - from);
        let read = source.read(from, length).unwrap();
        assert!(read == start[from as usize..(from + length) as usize], "from {from}");
    }
    assert_eq!(source.read(10, 5).unwrap(), start[10..15], "back in it");
    assert_eq!(asked.load(Ordering::Relaxed), size);
    assert!(source.read(size - 5, 6).is_err(), "there is no more");
}

// Condition 6. What a crash of the process does is tried below and in `file_viewer/tests.rs`.
#[test]
fn a_broken_video_is_refused_or_ends_where_it_is_cut() {
    for video in [&b""[..], b"a", b"PK\x03\x04\x00\x00\x00\x00", &OPUS[..60], &MP4[..60]] {
        assert_eq!(read(video).err(), broken(), "{} bytes", video.len());
    }
    for (name, video) in VIDEOS {
        for length in (100..video.len()).step_by(video.len() / 12) {
            let Ok((mut reading, _)) = read(&video[..length]) else {
                continue;
            };
            let mut pictures = 0;
            if let Ok(Some(_)) = reading.picture(Some(0.), 0., WITHIN) {
                pictures = 1;
                while let Ok(Some(_)) = reading.picture(None, 0., WITHIN) {
                    pictures += 1;
                }
            }
            assert!(pictures <= 30, "{name} cut at {length}: {pictures}");
        }
    }
}

// Conditions 4 and 6.
#[cfg(unix)]
#[test]
fn a_process_that_reads_a_video_is_ended_once_the_viewer_closes_and_its_crash_is_said() {
    use super::super::reader::Failure;
    use std::process::Command;

    let start = |script: &str, stop: Arc<AtomicBool>| {
        let mut command = Command::new("sh");
        command.args(["-c", script]);
        let source = Source::new(parts(Vec::new()).0, 10, stop.clone());
        Reading::start(By::Process(Box::new(command)), source, stop)
            .err()
            .map(Why::opening)
    };
    let crashed = start("kill -SEGV $$", Arc::default());
    assert_eq!(crashed, Some(Failure::Crashed.said().into()));

    let stop = Arc::new(AtomicBool::new(false));
    let closed = stop.clone();
    let closing = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(100));
        closed.store(true, Ordering::Relaxed);
    });
    let started = Instant::now();
    let stopped = start("exec sleep 60", stop);
    assert_eq!(stopped, Some(Failure::Stopped.said().into()));
    assert!(started.elapsed() < Duration::from_secs(10), "it was ended");
    closing.join().unwrap();
}

/// A picture of 4 by 2, with half as many of each color each way.
fn small() -> Decoded {
    let plane = |buffer, stride| Plane {
        buffer,
        from: 0,
        step: 1,
        stride,
    };
    Decoded {
        at: 0.,
        width: 4,
        height: 2,
        buffers: vec![vec![1, 2, 3, 4, 5, 6, 7, 8], vec![10, 20], vec![30, 40]],
        planes: [plane(0, 4), plane(1, 2), plane(2, 2)],
        fewer: (1, 1),
        hd: None,
        full: false,
    }
}

#[test]
fn a_picture_is_turned_and_made_no_larger_than_it_is_shown() {
    for (turn, within, size, planes) in [
        (
            Turn::None,
            (4, 2),
            (4, 2),
            &[1_u8, 2, 3, 4, 5, 6, 7, 8, 10, 20, 30, 40][..],
        ),
        (Turn::Right, (2, 4), (2, 4), &[5, 1, 6, 2, 7, 3, 8, 4, 10, 20, 30, 40]),
        (Turn::Half, (4, 2), (4, 2), &[8, 7, 6, 5, 4, 3, 2, 1, 20, 10, 40, 30]),
        (Turn::Left, (2, 4), (2, 4), &[4, 8, 3, 7, 2, 6, 1, 5, 20, 10, 40, 30]),
        // Each of what is shown is the average of what it is of.
        (Turn::None, (2, 1), (2, 1), &[3, 5, 15, 35]),
        // It is not made smaller than the box.
        (Turn::None, (3, 2), (4, 2), &[1, 2, 3, 4, 5, 6, 7, 8, 10, 20, 30, 40]),
    ] {
        let (shown, made) = fitted(&small(), turn, 1., within);
        assert_eq!((shown.width, shown.height), size, "{turn:?} in {within:?}");
        assert_eq!(made, planes, "{turn:?} in {within:?}");
    }
}

// As one of 1366 by 768 shown half as large. The last color of each line was mixed with the first of the next.
#[test]
fn the_colors_at_the_side_of_a_smaller_picture_of_an_odd_width_are_its_own() {
    let mut picture = small();
    (picture.width, picture.height) = (6, 4);
    picture.buffers = vec![vec![1; 24], vec![10, 10, 200, 10, 10, 200], vec![0, 50, 90, 0, 50, 90]];
    (
        picture.planes[0].stride,
        picture.planes[1].stride,
        picture.planes[2].stride,
    ) = (6, 3, 3);
    let (shown, made) = fitted(&picture, Turn::None, 1., (3, 2));
    assert_eq!((shown.width, shown.height), (3, 2));
    assert_eq!(made, [1, 1, 1, 1, 1, 1, 10, 200, 25, 90]);
}

// As a DVD's, whose pixels are not square.
#[test]
fn a_picture_is_as_wide_as_the_file_tells_and_not_as_it_is_coded() {
    let (shown, made) = fitted(&small(), Turn::None, 2., WITHIN);
    assert_eq!((shown.width, shown.height), (8, 2));
    assert_eq!(made[..8], [1, 1, 1, 2, 2, 3, 3, 4]);
    let (shown, made) = fitted(&small(), Turn::Right, 2., WITHIN);
    assert_eq!((shown.width, shown.height), (2, 8));
    assert_eq!(made.len(), 2 * 8 + 2 * 4);

    // Its track is told to be shown 320 wide, of the 160 its pictures have.
    let mut mp4 = FRAGMENTS.to_vec();
    let track = mp4.windows(4).position(|four| four == b"tkhd").unwrap() + 4;
    mp4[track + 76..track + 80].copy_from_slice(&(320_u32 << 16).to_be_bytes());
    // In place of whether its lines come in turns and of its colors: 320 by 120.
    let mut webm = OPUS.to_vec();
    let other = [0x9a, 0x81, 0x02, 0x55, 0xb0, 0x84, 0x55, 0xb9, 0x81, 0x01];
    let at = webm.windows(other.len()).position(|bytes| bytes == other).unwrap();
    webm[at..at + other.len()].copy_from_slice(&[0x54, 0xb0, 0x82, 0x01, 0x40, 0x54, 0xba, 0x82, 0x00, 0x78]);
    for (name, video) in [("mp4", mp4), ("webm", webm)] {
        let (mut reading, _) = read(&video).unwrap();
        let picture = reading.picture(Some(1.5), 0., WITHIN).unwrap().expect("a picture");
        let size = picture.image.size(0);
        assert_eq!((size.width.0, size.height.0), (320, 120), "{name}");
        assert_eq!(color(&picture), "green", "{name}");
    }
}

/// `count` pictures of a second, of which the first of every `apart` needs no other, by a decoder that cannot decode the
/// sixth nor the one after sixty, nor what needs them.
struct Damaged {
    count: usize,
    apart: usize,
    /// Whether it says that it cannot. What VideoToolbox does shows nothing, and is not said.
    says: bool,
    /// How many of them were taken.
    taken: Rc<Cell<usize>>,
    lost: bool,
}

impl Damaged {
    /// The pictures, and how many of them are taken.
    fn pictures(count: usize, apart: usize, says: bool) -> (Pictures, Rc<Cell<usize>>) {
        let taken = Rc::new(Cell::new(0));
        let damaged = || {
            Box::new(Self {
                count,
                apart,
                says,
                taken: taken.clone(),
                lost: false,
            })
        };
        (Pictures::new(damaged(), damaged(), vec![Part::whole(0.)]), taken)
    }
}

impl Samples for Damaged {
    fn go_to(&mut self, _: usize, _: f64) -> Result<(), Reason> {
        self.taken.set(0);
        Ok(())
    }

    fn next(&mut self) -> Option<Sample> {
        let i = self.taken.get();
        self.taken.set(i + 1);
        (i < self.count).then(|| Sample {
            data: Vec::new(),
            at: i as f64,
            settled: f64::INFINITY,
            key: i.is_multiple_of(self.apart),
            way: 0,
        })
    }
}

impl Decoder for Damaged {
    fn decode(&mut self, sample: &Sample, decoded: &mut Vec<Decoded>) -> Result<(), Reason> {
        self.lost = sample.at == 5. || sample.at == 60. || (self.lost && !sample.key);
        if self.lost {
            return if self.says { Err(BROKEN.into()) } else { Ok(()) };
        }
        decoded.push(Decoded {
            at: sample.at,
            ..small()
        });
        Ok(())
    }

    fn finish(&mut self, _: &mut Vec<Decoded>) -> Result<(), Reason> {
        Ok(())
    }

    fn reset(&mut self) -> Result<(), Reason> {
        Ok(())
    }

    fn needs_key(&self) -> bool {
        self.says
    }
}

#[test]
fn a_picture_that_cannot_be_decoded_ends_no_more_than_those_that_need_it() {
    let told: Vec<f64> = (0..5).chain(50..60).map(f64::from).collect();
    for says in [true, false] {
        let (mut pictures, _) = Damaged::pictures(100, 50, says);
        let mut shown = vec![pictures.at(0.).unwrap().expect("a picture").at];
        while let Some(picture) = pictures.next(0.).unwrap() {
            shown.push(picture.at);
        }
        assert_eq!(shown, told, "says: {says}");
    }
}

// The last picture stayed until all that is after it was read, and nothing said why.
#[test]
fn a_video_that_shows_nothing_more_is_given_up_long_before_its_end() {
    for says in [true, false] {
        let (mut pictures, taken) = Damaged::pictures(10_000, 10_000, says);
        let mut shown = pictures.at(0.);
        while let Ok(Some(_)) = shown {
            shown = pictures.next(0.);
        }
        assert_eq!(shown.err(), Some(BROKEN.into()), "says: {says}");
        assert!(taken.get() < 1000, "says: {says}: {}", taken.get());
    }
}

/// Pictures some of which are coded after one that needs no other and shown before it: those need others coded before that
/// one. What decodes them shows nothing more once it is given one that needs what it was not given or could not decode, as
/// VideoToolbox.
#[derive(Clone)]
struct Open {
    /// When each is shown, as they are coded, and those that need no other.
    shown: &'static [f64],
    keys: &'static [f64],
    /// The one that cannot be decoded.
    broken: f64,
    taken: usize,
    /// The last that needs no other, and whether all before it were decoded.
    key: f64,
    whole: bool,
    lost: bool,
}

impl Samples for Open {
    fn go_to(&mut self, _: usize, _: f64) -> Result<(), Reason> {
        self.taken = 0;
        Ok(())
    }

    fn next(&mut self) -> Option<Sample> {
        let at = *self.shown.get(self.taken)?;
        self.taken += 1;
        Some(Sample {
            data: Vec::new(),
            at,
            settled: self.shown[self.taken..].iter().copied().fold(f64::INFINITY, f64::min),
            key: self.keys.contains(&at),
            way: 0,
        })
    }
}

impl Decoder for Open {
    fn decode(&mut self, sample: &Sample, decoded: &mut Vec<Decoded>) -> Result<(), Reason> {
        if sample.key {
            (self.key, self.whole, self.lost) = (sample.at, !self.lost, false);
        }
        self.lost |= sample.at == self.broken || (sample.at < self.key && !self.whole);
        if !self.lost {
            decoded.push(Decoded {
                at: sample.at,
                ..small()
            });
        }
        Ok(())
    }

    fn finish(&mut self, _: &mut Vec<Decoded>) -> Result<(), Reason> {
        Ok(())
    }

    fn reset(&mut self) -> Result<(), Reason> {
        Ok(())
    }

    fn lost(&self) -> bool {
        self.lost
    }
}

#[test]
fn a_picture_that_needs_those_that_are_not_there_keeps_no_other_from_being_shown() {
    let cut = Open {
        shown: &[3., 1., 2., 6., 4., 5.],
        keys: &[3.],
        broken: f64::NAN,
        taken: 0,
        key: 0.,
        whole: false,
        // What is before its first was cut off.
        lost: true,
    };
    let broken = Open {
        shown: &[0., 1., 2., 5., 3., 4., 6., 9., 7., 8., 10.],
        keys: &[0., 5., 9.],
        broken: 2.,
        ..cut.clone()
    };
    for (coded, told) in [
        (cut, &[3., 4., 5., 6.][..]),
        (broken, &[0., 1., 5., 6., 7., 8., 9., 10.]),
    ] {
        let mut pictures = Pictures::new(Box::new(coded.clone()), Box::new(coded), vec![Part::whole(0.)]);
        let mut shown = vec![pictures.at(0.).unwrap().expect("a picture").at];
        while let Some(picture) = pictures.next(0.).unwrap() {
            shown.push(picture.at);
        }
        assert_eq!(shown, told);
    }
}

/// Ten pictures of a second, each of which is told to need no other, and of which five are coded in one way and five in
/// another. What decodes them shows none before it was given the first of its way, as VideoToolbox those that are coded
/// anew part by part.
#[derive(Default)]
struct Refreshed {
    next: usize,
    /// The way whose first it was given last.
    begun: Option<usize>,
    lost: bool,
}

impl Refreshed {
    fn sample(i: usize) -> Option<Sample> {
        (i < 10).then(|| Sample {
            data: Vec::new(),
            at: i as f64,
            settled: f64::INFINITY,
            key: true,
            way: i / 5,
        })
    }
}

impl Samples for Refreshed {
    fn go_to(&mut self, _: usize, at: f64) -> Result<(), Reason> {
        self.next = at as usize;
        Ok(())
    }

    fn next(&mut self) -> Option<Sample> {
        self.next += 1;
        Self::sample(self.next - 1)
    }

    fn first(&mut self, way: usize) -> Option<Sample> {
        Self::sample(way * 5)
    }
}

impl Decoder for Refreshed {
    fn decode(&mut self, sample: &Sample, decoded: &mut Vec<Decoded>) -> Result<(), Reason> {
        if sample.at == (sample.way * 5) as f64 {
            self.begun = Some(sample.way);
        }
        self.lost = self.begun != Some(sample.way);
        if !self.lost {
            decoded.push(Decoded {
                at: sample.at,
                ..small()
            });
        }
        Ok(())
    }

    fn finish(&mut self, _: &mut Vec<Decoded>) -> Result<(), Reason> {
        Ok(())
    }

    fn reset(&mut self) -> Result<(), Reason> {
        self.begun = None;
        Ok(())
    }

    fn lost(&self) -> bool {
        self.lost
    }
}

#[test]
fn a_picture_that_is_decoded_only_after_another_is_shown_as_it_is_gone_to() {
    let [samples, decoder] = [Refreshed::default(), Refreshed::default()];
    let mut pictures = Pictures::new(Box::new(samples), Box::new(decoder), vec![Part::whole(0.)]);
    for from in [7, 2] {
        let mut shown = vec![pictures.at(f64::from(from)).unwrap().expect("a picture").at];
        while let Some(picture) = pictures.next(0.).unwrap() {
            shown.push(picture.at);
        }
        assert_eq!(shown, (from..10).map(f64::from).collect::<Vec<_>>());
    }
}

/// A window as macOS has it: it is the whole screen from when it starts to go there until it is back, takes a second each
/// way, and takes no notice of what it is asked meanwhile.
struct Slow {
    full: bool,
    /// How many more looks at it it moves for, and whether back.
    moves: usize,
    back: bool,
}

impl Slow {
    fn turn(&mut self) {
        if self.moves == 0 {
            *self = Self {
                full: true,
                moves: 20,
                back: self.full,
            };
        }
    }

    /// Looks at it `looks` times: what came of it, unless it is to be looked at further.
    fn looked(&mut self, way: &mut Way, wanted: bool, looks: usize) -> Step {
        for _ in 0..looks {
            if self.moves > 0 {
                self.moves -= 1;
                self.full = self.moves > 0 || !self.back;
            }
            match way.next(self.full, wanted) {
                Step::Turn => self.turn(),
                Step::Wait => {}
                end => return end,
            }
        }
        Step::Wait
    }
}

#[test]
fn a_window_that_turns_slowly_ends_as_it_was_asked_to_be_last() {
    let there = || {
        let mut window = Slow {
            full: false,
            moves: 0,
            back: false,
        };
        window.turn();
        let way = Way {
            slow: true,
            ..Way::new(false)
        };
        (window, way)
    };
    // Put back while it still goes there.
    let (mut window, mut way) = there();
    assert_eq!(window.looked(&mut way, true, 5), Step::Wait);
    assert_eq!(window.looked(&mut way, false, 100), Step::End);
    assert!(!window.full);
    // Asked for again while it goes back.
    for looks in [1, 10, 20] {
        let (mut window, mut way) = there();
        assert_eq!(window.looked(&mut way, true, 30), Step::Wait);
        assert_eq!(window.looked(&mut way, false, looks), Step::Wait);
        assert_eq!(window.looked(&mut way, true, 90), Step::Wait, "after {looks}");
        assert!(window.full && window.moves == 0, "after {looks}");
    }
    // The person has the OS put it back; also after it was not wanted for a while on its way there.
    for (unwanted, there_for) in [(0, 30), (3, 30), (10, 11)] {
        let (mut window, mut way) = there();
        assert_eq!(window.looked(&mut way, true, 5), Step::Wait);
        assert_eq!(window.looked(&mut way, false, unwanted), Step::Wait);
        assert_eq!(window.looked(&mut way, true, there_for), Step::Wait);
        assert!(window.full && window.moves == 0);
        window.turn();
        assert_eq!(window.looked(&mut way, true, 30), Step::PutBack, "after {unwanted}");
        // It is back, and goes there again for another.
        assert_eq!(way.next(window.full, false), Step::End);
        assert_eq!(way.next(window.full, true), Step::Turn);
    }
    // So it does where it was the whole screen before, and is not any more once that one is left.
    let (mut window, mut way) = there();
    way.already = true;
    assert_eq!(window.looked(&mut way, true, 30), Step::Wait);
    window.turn();
    assert_eq!(window.looked(&mut way, true, 30), Step::PutBack);
    assert_eq!(window.looked(&mut way, true, 60), Step::Wait);
    assert!(window.full && window.moves == 0);
    assert_eq!(window.looked(&mut way, false, 60), Step::End);
    assert!(!window.full);
    // It takes no notice of the first time it is asked to go there.
    let (mut window, mut way) = there();
    (window.full, window.moves) = (false, 0);
    assert_eq!(window.looked(&mut way, true, 90), Step::Wait);
    assert!(window.full);
    // It never goes there, as where nothing can.
    let mut way = Way::new(false);
    let asked = (0..1000).filter(|_| way.next(false, true) == Step::Turn).count();
    assert!(asked < 5, "{asked} times");
    assert_eq!(way.next(false, false), Step::End);
    // It was the whole screen before the video was.
    let (mut window, mut way) = (there().0, Way::new(true));
    assert_eq!(window.looked(&mut way, true, 30), Step::Wait);
    assert_eq!(window.looked(&mut way, false, 30), Step::End);
    assert!(window.full);
}

#[test]
fn a_vp9_picture_tells_which_colors_it_was_made_with() {
    // A key of the profile 0, its mark, then its colors, whether they take all of a byte, and its size.
    let key = |colors: u8, full: u8| vp9::colors(&[0x82, 0x49, 0x83, 0x42, (colors << 5) | (full << 4), 0]);
    assert_eq!(key(0, 0), Some((None, false)));
    assert_eq!(key(1, 0), Some((Some(false), false)), "BT.601");
    assert_eq!(key(2, 1), Some((Some(true), true)), "BT.709");
    assert_eq!(
        key(7, 0),
        Some((Some(true), true)),
        "what is made of green, blue and red"
    );
    assert_eq!(
        vp9::colors(&[0x86, 0x49, 0x83, 0x42, 0x40, 0]),
        None,
        "it goes on from another"
    );
    assert_eq!(vp9::colors(&[0x82, 0x49]), None);

    let shown = |hd| fitted(&Decoded { hd, ..small() }, Turn::None, 1., WITHIN).0.hd;
    assert_eq!([None, Some(false), Some(true)].map(shown), [false, false, true]);
}

#[test]
fn the_colors_of_a_picture_are_those_it_was_made_with() {
    let shown = |hd, full| Shown {
        at: 0.,
        width: 1,
        height: 1,
        whole: (1, 1),
        times: 1,
        hd,
        full,
    };
    for (hd, full, planes, pixel) in [
        (false, false, [16, 128, 128], [0, 0, 0, 255]),
        (false, false, [235, 128, 128], [255, 255, 255, 255]),
        (false, true, [255, 128, 128], [255, 255, 255, 255]),
        (false, true, [16, 128, 128], [16, 16, 16, 255]),
        // Red, by BT.601 and by BT.709.
        (false, false, [81, 90, 240], [0, 0, 254, 255]),
        (true, false, [63, 102, 240], [0, 0, 255, 255]),
    ] {
        let made = bgra(&shown(hd, full), &planes).expect("it is as large as is told");
        for (made, told) in made.iter().zip(pixel) {
            assert!(made.abs_diff(told) <= 1, "{planes:?}: {made} for {told}");
        }
    }
    assert!(bgra(&shown(false, false), &[16, 128]).is_none(), "one is missing");
}

#[cfg(target_os = "linux")]
mod window {
    use std::process::Command;
    use std::time::Duration;

    use gasho_gpui::state::{HubToClient, TranscriptEntry};
    use gasho_gpui::store::conversation::Page;
    use gasho_gpui::ws;
    use gpui::{
        Context, Entity, KeyUpEvent, Keystroke, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, Pixels,
        ScrollHandle, Task, TestAppContext, VisualTestContext, point, px, size,
    };
    use serde_json::json;

    use super::super::super::super::focus_ring::focus_visible;
    use super::super::super::super::just_chat::ChatPage;
    use super::super::super::super::tab_stops::session_tests::{at, press_and_let_go, tab};
    use super::super::super::super::test_hub::{Reply, Request, Server};
    use super::super::super::super::tests::hub_event;
    use super::super::super::super::{Root, Route, Screen, SidePanel, window_controls};
    use super::super::super::output::DEVICE;
    use super::super::super::playback::{Shared, lock};
    use super::super::super::reader::Failure;
    use super::super::super::tests::window::{
        PLAYED, click, close, device, drawn, hear, no_text, redraw, said, sent, stopped, window,
    };
    use super::super::reading::APART;
    use super::super::{LOOK, SLOW, STILL, TICK, TWICE, h264};
    use super::*;

    /// A gasho-hub whose `/media/` has `video` at any path that ends as `name`, `size` bytes in all, and gives as much
    /// of it as is asked for.
    fn hub(name: &'static str, video: Vec<u8>, size: u64) -> Server {
        Server::start(move |request| answered(request, name, &video, size))
    }

    /// What [`hub`] answers.
    fn answered(request: &Request, name: &str, video: &[u8], size: u64) -> Reply {
        let kind = ("content-type".to_owned(), "video/any".to_owned());
        if !(request.path.starts_with("/media/m1/s1?path=") && request.path.ends_with(name)) {
            return Reply {
                status: 404,
                headers: vec![kind],
                body: Vec::new(),
            };
        }
        let range = (request.header("range"))
            .and_then(|range| range.strip_prefix("bytes=")?.split_once('-'))
            .map(|(from, to)| (from.parse::<usize>().unwrap(), to.parse::<usize>().unwrap()));
        match range {
            Some((from, to)) => {
                let mut body = vec![0; to + 1 - from];
                for (at, byte) in body.iter_mut().enumerate() {
                    *byte = video.get(from + at).copied().unwrap_or(0);
                }
                Reply {
                    status: 206,
                    headers: vec![kind],
                    body,
                }
            }
            None => Reply {
                status: 200,
                headers: vec![kind, ("content-length".into(), size.to_string())],
                body: Vec::new(),
            },
        }
    }

    fn webm() -> Server {
        hub("a.webm", OPUS.to_vec(), OPUS.len() as u64)
    }

    /// The bytes of its files `hub` was asked for; none of them was asked for whole.
    fn asked(hub: &Server) -> u64 {
        (hub.requests().iter())
            .filter(|request| request.method == "GET")
            .map(|request| {
                let range = request.header("range").expect("only parts are asked for");
                let (from, to) = range.trim_start_matches("bytes=").split_once('-').unwrap();
                to.parse::<u64>().unwrap() + 1 - from.parse::<u64>().unwrap()
            })
            .sum()
    }

    /// [`asked`], once what is read ahead is read.
    fn asked_in_all(hub: &Server) -> u64 {
        loop {
            let before = asked(hub);
            std::thread::sleep(Duration::from_millis(200));
            if asked(hub) == before {
                return before;
            }
        }
    }

    /// The window with the video at `path`, which Claude sent as a file, open in the Viewer.
    fn viewer<'a>(app: &'a mut TestAppContext, hub: &Server, path: &str) -> (Entity<Root>, &'a mut VisualTestContext) {
        DEVICE.set(Some(device));
        let (root, cx) = window(app, hub, no_text);
        sent(&root, cx, path);
        click(&root, cx, "sent-file-chip");
        (root, cx)
    }

    /// Claude sends the video at `path`, to be shown or, `attach`, as a file.
    fn video_sent(root: &Entity<Root>, cx: &mut VisualTestContext, path: &str, attach: bool) {
        let entry = json!({"uuid": "a", "role": "assistant", "blocks": [{
            "type": "tool_use", "id": "t1", "name": "SendUserFile",
            "sent": {"files": [{"path": path, "kind": "video"}], "attach": attach}
        }]});
        said(
            root,
            cx,
            serde_json::from_value::<TranscriptEntry>(entry).expect("an entry"),
        );
        root.update(cx, |root, cx| root.fetch_media(cx));
        redraw(root, cx);
    }

    /// The conversation has 80 messages of the person's, and the video at `path`, which Claude sent after `place` of them.
    fn among_messages(root: &Entity<Root>, cx: &mut VisualTestContext, path: &str, place: usize) {
        root.update(cx, |root, _| {
            let mut transcript = root.detail_mut().expect("the session is open").transcript_mut();
            let message = |i: usize| {
                let text = json!({"type": "text", "text": format!("{i}")});
                json!({"uuid": format!("t{i}"), "role": "user", "blocks": [text]})
            };
            let mut entries: Vec<_> = (0..80).map(message).collect();
            let sent = json!({"files": [{"path": path, "kind": "video"}]});
            let call = json!({"type": "tool_use", "id": "t1", "name": "SendUserFile", "sent": sent});
            entries.insert(place, json!({"uuid": "v", "role": "assistant", "blocks": [call]}));
            transcript.entries = serde_json::from_value(json!(entries)).expect("entries");
            transcript.revision += 1;
        });
        redraw(root, cx);
    }

    /// The conversation is of one turn, shown by itself: the video at `path`, which Claude sent, and an answer of so many
    /// `paragraphs` under it.
    fn a_turn(root: &Entity<Root>, cx: &mut VisualTestContext, path: &str, paragraphs: usize) {
        root.update(cx, |root, _| {
            let mut transcript = root.detail_mut().expect("the session is open").transcript_mut();
            let answer = vec!["答え。"; paragraphs].join("\n\n");
            let entries = json!([
                {"uuid": "e0", "role": "user", "blocks": [{"type": "text", "text": "録って"}]},
                {"uuid": "e1", "role": "assistant", "blocks": [{
                    "type": "tool_use", "id": "t1", "name": "SendUserFile",
                    "sent": {"files": [{"path": path, "kind": "video"}]}
                }]},
                {"uuid": "e2", "role": "assistant", "blocks": [{"type": "text", "text": answer}]}
            ]);
            transcript.entries = serde_json::from_value(entries).expect("entries");
            let turn = json!({"index": 0, "uuid": "e0", "prompt": "録って", "endTs": "2026-12-13T03:10:00Z"});
            transcript.turns = serde_json::from_value(json!([turn])).expect("turns");
            transcript.revision += 1;
        });
        redraw(root, cx);
    }

    /// Makes the window as high as has `scroll` scroll a little, the video in sight at the end too, and goes to that end.
    fn scrolls_a_little(root: &Entity<Root>, cx: &mut VisualTestContext, scroll: &ScrollHandle) -> Pixels {
        let scrolls = (480_u16..=2000).rev().step_by(20).any(|height| {
            cx.simulate_resize(size(px(1400.), px(f32::from(height))));
            redraw(root, cx);
            scroll.max_offset().y > px(20.)
        });
        assert!(scrolls);
        let end = -scroll.max_offset().y;
        scroll.set_offset(point(px(0.), end));
        redraw(root, cx);
        end
    }

    /// Scrolls the conversation, shown whole, to `down` under its start.
    fn scrolled(root: &Entity<Root>, cx: &mut VisualTestContext, down: f32) {
        root.update(cx, |root, _| {
            let scroll = &root.detail_mut().expect("the session is open").scroll;
            scroll.set_offset(point(px(0.), px(-down)));
        });
        redraw(root, cx);
    }

    /// How far the end of the conversation, shown whole, is from that of what is seen of it.
    fn to_end(root: &Entity<Root>, cx: &mut VisualTestContext) -> f32 {
        root.update(cx, |root, _| {
            let scroll = &root.detail_mut().expect("the session is open").scroll;
            f32::from(scroll.max_offset().y + scroll.offset().y)
        })
    }

    /// What the picture the Viewer shows is of.
    fn shown(root: &Entity<Root>, cx: &mut VisualTestContext) -> &'static str {
        root.update(cx, |root, _| {
            let pane = root.viewed_video().expect("a video is open");
            color(pane.shown.as_ref().expect("it shows a picture"))
        })
    }

    /// Presses the line of how far it is, `along` of the way.
    fn press_line(root: &Entity<Root>, cx: &mut VisualTestContext, along: f32) {
        let line = cx.debug_bounds("file-viewer-progress").expect("the line is drawn");
        let at = point(line.left() + line.size.width * along, line.center().y);
        cx.simulate_click(at, Modifiers::none());
        redraw(root, cx);
    }

    /// Has the window looked at, which is to be as large as the video in it is.
    fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
        cx.executor().advance_clock(LOOK * 3);
        redraw(root, cx);
    }

    fn full(cx: &mut VisualTestContext) -> bool {
        cx.update(|window, _| window.is_fullscreen())
    }

    // Condition 2, and 1 but for its H.264, which Linux does not play.
    #[test]
    fn a_video_opened_plays_pauses_and_goes_where_it_is_pressed() {
        let hub = webm();
        let mut app = TestAppContext::single();
        let (root, cx) = viewer(&mut app, &hub, "/repo/a.webm");
        assert!(drawn(cx, "file-viewer-video"));
        assert!(drawn(cx, "player-time 0:00 / 0:03"));
        assert_eq!(shown(&root, cx), "red");

        assert!(hear(&root, cx, 1.2) > 0.05, "it plays as it opens");
        assert!(drawn(cx, "player-time 0:01 / 0:03"));
        assert_eq!(shown(&root, cx), "green");

        click(&root, cx, "player-play");
        assert!(stopped());
        assert_eq!(hear(&root, cx, 1.), 0., "paused");
        press_line(&root, cx, 0.9);
        assert!(drawn(cx, "player-time 0:02 / 0:03"));
        assert_eq!(shown(&root, cx), "blue");
        press_line(&root, cx, 0.1);
        assert!(drawn(cx, "player-time 0:00 / 0:03"));
        assert_eq!(shown(&root, cx), "red");

        click(&root, cx, "file-viewer-video");
        assert!(hear(&root, cx, 0.9) > 0.05, "pressed, the picture plays it");
        assert_eq!(shown(&root, cx), "green");
        for _ in 0..3 {
            hear(&root, cx, 1.);
        }
        assert!(drawn(cx, "player-time 0:03 / 0:03"));
        assert_eq!(shown(&root, cx), "blue");
        assert!(stopped(), "it ends");
        click(&root, cx, "player-play");
        assert!(drawn(cx, "player-time 0:00 / 0:03"), "from its start again");
        assert_eq!(shown(&root, cx), "red");
        close(&root, cx);
        assert!(asked(&hub) > 0);
    }

    // The mouse opened it, and pressed nothing in it: none of its controls has the keys.
    #[test]
    fn space_pauses_a_video_as_it_opens_and_plays_it_again() {
        let hub = webm();
        let mut app = TestAppContext::single();
        let (root, cx) = viewer(&mut app, &hub, "/repo/a.webm");
        assert_eq!(at(&root, cx), "the window's");
        // Kept down, it is told of on X11 as pressed again.
        for _ in 0..3 {
            cx.simulate_keystrokes("space");
            redraw(&root, cx);
            assert!(drawn(cx, "file-viewer-video") && stopped());
        }
        press_and_let_go(&root, cx, "space");
        press_and_let_go(&root, cx, "space");
        assert!(!stopped());
        for control in ["viewer:close", "viewer:play"] {
            tab(&root, cx, false);
            assert_eq!(at(&root, cx), control);
        }
        press_and_let_go(&root, cx, "space");
        assert!(stopped(), "once, by the button alone");
        close(&root, cx);
    }

    // The first of the two presses opened it, where it is over what was pressed.
    #[test]
    fn a_double_click_that_opens_a_video_does_not_pause_it() {
        let hub = webm();
        let mut app = TestAppContext::single();
        let (root, cx) = viewer(&mut app, &hub, "/repo/a.webm");
        let press = |cx: &mut VisualTestContext, click_count: usize| {
            let position = cx.debug_bounds("file-viewer-video").unwrap().center();
            let (button, modifiers) = (MouseButton::Left, Modifiers::none());
            cx.simulate_event(MouseDownEvent {
                button,
                position,
                modifiers,
                click_count,
                first_mouse: false,
            });
            cx.simulate_event(MouseUpEvent {
                button,
                position,
                modifiers,
                click_count,
            });
            redraw(&root, cx);
        };
        press(cx, 2);
        assert!(!stopped());
        press(cx, 1);
        assert!(stopped());
        press(cx, 2);
        assert!(!stopped(), "both were on it");
    }

    // Condition 2.
    #[test]
    fn a_video_linux_does_not_play_says_so_with_the_way_to_open_it_elsewhere() {
        let hub = hub("a.mp4", MP4.to_vec(), MP4.len() as u64);
        let mut app = TestAppContext::single();
        let (root, cx) = viewer(&mut app, &hub, "/repo/a.mp4");
        let why: &'static str = format!("file-viewer-said {}", i18n::text(h264::NOT_HERE)).leak();
        assert!(drawn(cx, why));
        assert!(drawn(cx, "file-viewer-open-elsewhere"));
        close(&root, cx);
        // In the conversation, it stays the file it was.
        video_sent(&root, cx, "/repo/a.mp4", false);
        assert!(drawn(cx, "sent-file-chip"));
        assert!(!drawn(cx, "sent-video"));
    }

    // Conditions 3 and 4.
    #[test]
    fn a_large_video_plays_before_it_is_all_read_and_is_read_no_more_once_closed() {
        let hub = hub("a.webm", large("a.webm", OPUS), LARGE);
        let mut app = TestAppContext::single();
        let (root, cx) = viewer(&mut app, &hub, "/repo/a.webm");
        assert!(hear(&root, cx, 1.) > 0.05);
        assert!(drawn(cx, "file-viewer-open-elsewhere"), "whatever its size");
        assert!(asked(&hub) < LARGE / 20, "{} bytes", asked(&hub));

        close(&root, cx);
        assert!(stopped());
        let read = asked_in_all(&hub);
        assert_eq!(hear(&root, cx, 1.), 0.);
        assert_eq!(asked_in_all(&hub), read);
    }

    // Condition 5.
    #[test]
    fn a_video_in_the_conversation_shows_its_first_picture_and_its_length_and_plays_once_pressed() {
        let hub = webm();
        let mut app = TestAppContext::single();
        DEVICE.set(Some(device));
        let (root, cx) = window(&mut app, &hub, no_text);
        video_sent(&root, cx, "/repo/a.webm", false);
        assert!(drawn(cx, "sent-video 0:03"));
        assert!(!drawn(cx, "sent-file-chip"));
        cx.executor().advance_clock(Duration::from_secs(5));
        redraw(&root, cx);
        assert!(PLAYED.with_borrow(Option::is_none), "nothing plays");
        let read = asked_in_all(&hub);
        video_sent(&root, cx, "/repo/a.webm", false);
        assert_eq!(asked_in_all(&hub), read, "it is read once");

        click(&root, cx, "sent-video 0:03");
        assert!(drawn(cx, "file-viewer-video"));
        assert!(hear(&root, cx, 1.) > 0.05);
        close(&root, cx);

        video_sent(&root, cx, "/repo/a.webm", true);
        assert!(drawn(cx, "sent-file-chip"), "one sent as a file is one");
        assert!(!drawn(cx, "sent-video 0:03"));
    }

    /// gasho-hub tells of the entry `uuid`, which sends the video at `path` to be shown.
    fn comes(root: &Entity<Root>, cx: &mut VisualTestContext, uuid: &str, path: &str) {
        let event = hub_event(json!({
            "type": "transcript.append", "machine": "m1", "sessionId": "s1",
            "entries": [{"uuid": uuid, "role": "assistant", "blocks": [{
                "type": "tool_use", "name": "SendUserFile",
                "sent": {"files": [{"path": path, "kind": "video"}]}
            }]}]
        }));
        root.update(cx, |root, cx| root.ws_event(event, cx));
    }

    // Claude records it once more after a change, and sends it from where it was.
    #[test]
    fn a_video_sent_again_from_the_same_path_is_read_again() {
        let changed = Arc::new(AtomicBool::new(false));
        let now = changed.clone();
        let hub = Server::start(move |request| {
            let video = if now.load(Ordering::Relaxed) { OPUS } else { &OPUS[..60] };
            answered(request, "a.webm", video, video.len() as u64)
        });
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        let send = |cx: &mut VisualTestContext, uuid: &str| {
            comes(&root, cx, uuid, "/repo/a.webm");
            redraw(&root, cx);
        };
        send(cx, "a");
        assert!(drawn(cx, "sent-file-chip") && !drawn(cx, "sent-video 0:03"));
        changed.store(true, Ordering::Relaxed);
        send(cx, "b");
        assert!(drawn(cx, "sent-video 0:03") && !drawn(cx, "sent-file-chip"));
        let read = asked_in_all(&hub);
        send(cx, "b");
        assert_eq!(asked_in_all(&hub), read, "it is told of again, and not sent again");
    }

    // What reads it went on until it had its first picture, beside what reads it as it is now.
    #[test]
    fn a_video_sent_again_while_it_is_read_is_not_read_twice() {
        let hub = webm();
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        let stop = |cx: &mut VisualTestContext| {
            root.update(cx, |root, _| {
                root.detail_mut().unwrap().file_viewing.covers.stop.clone()
            })
        };
        comes(&root, cx, "a", "/repo/a.webm");
        let first = stop(cx);
        assert!(!first.load(Ordering::Relaxed));
        comes(&root, cx, "b", "/repo/a.webm");
        assert!(first.load(Ordering::Relaxed) && !stop(cx).load(Ordering::Relaxed));
        redraw(&root, cx);
        assert!(drawn(cx, "sent-video 0:03"));
    }

    #[test]
    fn a_short_and_narrow_video_in_the_conversation_has_room_to_say_how_long_it_is() {
        // A picture of 16 by 160.
        let video = include_bytes!("../../../../tests/fixtures/video/narrow.webm");
        let hub = hub("a.webm", video.to_vec(), video.len() as u64);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        video_sent(&root, cx, "/repo/a.webm", false);
        let card = cx.debug_bounds("sent-video 0:00.1").expect("the video is shown");
        assert!(card.size.width >= px(64.), "{:?}", card.size);
    }

    // As a tunnel to the working server that is lost for a moment.
    #[test]
    fn a_video_in_the_conversation_whose_bytes_did_not_come_is_read_again_once_connected() {
        let away = Arc::new(AtomicBool::new(true));
        let now = away.clone();
        let hub = Server::start(move |request| {
            let part = request.header("range").is_some();
            if part && now.load(Ordering::Relaxed) {
                return Reply {
                    status: 502,
                    headers: Vec::new(),
                    body: Vec::new(),
                };
            }
            answered(request, "a.webm", OPUS, OPUS.len() as u64)
        });
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        video_sent(&root, cx, "/repo/a.webm", false);
        assert!(drawn(cx, "sent-file-chip"));
        away.store(false, Ordering::Relaxed);
        root.update(cx, |root, cx| {
            super::super::super::forget_failed_covers(root.detail_mut().unwrap());
            root.fetch_media(cx);
        });
        redraw(&root, cx);
        assert!(drawn(cx, "sent-video 0:03"));
        assert!(!drawn(cx, "sent-file-chip"));
    }

    // It was being read as the connection was lost, and that was told only once there was another.
    #[test]
    fn a_video_in_the_conversation_that_fails_after_it_is_connected_again_is_read_again() {
        let asked = Arc::new(AtomicBool::new(false));
        let hub = Server::start(move |request| {
            if !asked.swap(true, Ordering::Relaxed) {
                return Reply {
                    status: 502,
                    headers: Vec::new(),
                    body: Vec::new(),
                };
            }
            answered(request, "a.webm", OPUS, OPUS.len() as u64)
        });
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        comes(&root, cx, "a", "/repo/a.webm");
        root.update(cx, |root, cx| root.read_failed_media_again(cx));
        redraw(&root, cx);
        assert!(drawn(cx, "sent-video 0:03"));
    }

    // It takes less room as the file it stays than while it is read. In a conversation shown a page at a time, it is over
    // the answer.
    #[test]
    fn a_video_that_is_read_again_does_not_move_the_answer_under_it() {
        let hub = hub("a.mp4", vec![1; 100], 100);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        a_turn(&root, cx, "/repo/a.mp4", 80);
        root.update(cx, |root, _| {
            let scroll = &root.detail_mut().unwrap().paging.scroll;
            scroll.set_offset(point(px(0.), px(-500.)));
        });
        redraw(&root, cx);
        let top = |cx: &mut VisualTestContext| {
            let answer = cx.debug_bounds("page-answer-2").expect("the answer is drawn");
            f32::from(answer.top())
        };
        let before = top(cx);
        assert!(before < 0. && drawn(cx, "sent-file-chip"), "{before}");
        root.update(cx, |root, cx| root.fetch_media(cx));
        assert!(drawn(cx, "sent-video"));
        let read = top(cx);
        assert!((read - before).abs() < 2., "{before}, then {read}");
        redraw(&root, cx);
        assert!(!drawn(cx, "sent-video") && drawn(cx, "sent-file-chip"));
        let after = top(cx);
        assert!((after - before).abs() < 2., "{before}, then {after}");
    }

    // The same, shown whole: here one of an older page, which comes above.
    #[test]
    fn a_video_that_is_not_played_does_not_move_what_is_read_under_it() {
        let hub = hub("a.mp4", vec![1; 100], 100);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        root.update(cx, |root, _| {
            let detail = root.detail_mut().expect("the session is open");
            let mut transcript = detail.transcript_mut();
            transcript.entries = (1..80)
                .map(|i| {
                    let text = json!({"type": "text", "text": format!("{i}")});
                    json!({"uuid": format!("t{i}"), "role": "user", "blocks": [text]})
                })
                .map(|entry| serde_json::from_value(entry).expect("an entry"))
                .collect();
            (transcript.start, transcript.total, transcript.loaded) = (1, 80, true);
            transcript.revision += 1;
        });
        redraw(&root, cx);
        root.update(cx, |root, _| {
            let scroll = &root.detail_mut().unwrap().scroll;
            scroll.set_offset(point(px(0.), px(-1000.)));
        });
        redraw(&root, cx);
        let before = to_end(&root, cx);
        assert!(before > 400., "{before}");
        let page = hub_event(json!({
            "type": "transcript.page", "machine": "m1", "sessionId": "s1", "start": 0, "total": 80,
            "entries": [{"uuid": "v", "role": "assistant", "blocks": [{
                "type": "tool_use", "name": "SendUserFile",
                "sent": {"files": [{"path": "/repo/a.mp4", "kind": "video"}]}
            }]}]
        }));
        root.update(cx, |root, cx| {
            // Not drawn as it is read: a conversation without turns has a page that says so in its place.
            (root.detail_mut().expect("the session is open")).set_awaited(Page::Older);
            root.ws_event(page, cx);
        });
        cx.run_until_parked();
        redraw(&root, cx);
        assert!(drawn(cx, "sent-file-chip"));
        let after = to_end(&root, cx);
        assert!((after - before).abs() < 2., "{before}, then {after}");
    }

    #[test]
    fn the_last_video_of_a_conversation_stays_in_view_as_it_is_read_again() {
        let hub = Server::start(|_| Reply {
            status: 502,
            headers: Vec::new(),
            body: Vec::new(),
        });
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        among_messages(&root, cx, "/repo/a.webm", 80);
        root.update(cx, |root, cx| {
            root.detail_mut().unwrap().scroll_to_bottom();
            root.fetch_media(cx);
        });
        redraw(&root, cx);
        assert!(drawn(cx, "sent-file-chip"));
        assert!(to_end(&root, cx) < 2.);
        root.update(cx, |root, cx| root.read_failed_media_again(cx));
        assert!(drawn(cx, "sent-video"));
        let end = to_end(&root, cx);
        assert!(end < 2., "{end}");
    }

    /// A gasho-hub whose `/media/` has a video at any path that ends as one, but not at `a.webm` while that is `away`.
    fn webms_but_a(away: Arc<AtomicBool>) -> Server {
        Server::start(move |request| {
            if request.path.ends_with("a.webm") && away.load(Ordering::Relaxed) {
                return Reply {
                    status: 502,
                    headers: Vec::new(),
                    body: Vec::new(),
                };
            }
            answered(request, ".webm", OPUS, OPUS.len() as u64)
        })
    }

    /// gasho-hub tells that the working server is away, or `connected` again: its videos are but files meanwhile.
    fn connect(root: &mut Root, cx: &mut Context<Root>, connected: bool) {
        let Screen::Connected(live) = &root.screen else {
            unreachable!("the tests' window is connected")
        };
        let mut machine = live.machines.list[0].clone();
        machine.connected = connected;
        let machine = Box::new(machine);
        root.ws_event(ws::Event::Message(HubToClient::Machine { machine }), cx);
    }

    /// The same, drawn.
    fn connects(root: &Entity<Root>, cx: &mut VisualTestContext, connected: bool) {
        root.update(cx, |root, cx| connect(root, cx, connected));
        redraw(root, cx);
        assert_eq!(drawn(cx, "sent-video 0:03"), connected);
    }

    #[test]
    fn a_conversation_stays_where_it_is_read_as_the_working_server_goes_and_comes_back() {
        // The video is at the end, or above all that is seen.
        for (place, up) in [(80, 0.), (80, 100.), (0, 100.)] {
            let hub = webm();
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, &hub, no_text);
            among_messages(&root, cx, "/repo/a.webm", place);
            root.update(cx, |root, cx| root.fetch_media(cx));
            redraw(&root, cx);
            let all = root.update(cx, |root, _| root.detail_mut().unwrap().scroll.max_offset().y);
            scrolled(&root, cx, f32::from(all) - up);
            for connected in [false, true] {
                connects(&root, cx, connected);
            }
            let end = to_end(&root, cx);
            assert!((end - up).abs() < 2., "after {place}, {up} from the end: then {end}");
        }
    }

    // One is a file before the other, and both have their pictures again at once.
    #[test]
    fn a_conversation_stays_where_it_is_read_as_its_videos_are_files_one_after_the_other() {
        for up in [0., 100., 400.] {
            let hub = webm();
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, &hub, no_text);
            among_messages(&root, cx, "/repo/a.webm", 80);
            comes(&root, cx, "w", "/repo/b/a.webm");
            root.update(cx, |root, cx| root.fetch_media(cx));
            redraw(&root, cx);
            let all = root.update(cx, |root, _| root.detail_mut().unwrap().scroll.max_offset().y);
            scrolled(&root, cx, f32::from(all) - up);
            root.update(cx, |root, _| {
                let detail = root.detail_mut().expect("the session is open");
                detail.file_viewing.covers.forget("/repo/a.webm");
            });
            redraw(&root, cx);
            assert!(drawn(cx, "sent-file-chip") && drawn(cx, "sent-video 0:03"));
            for connected in [false, true] {
                connects(&root, cx, connected);
            }
            assert!(!drawn(cx, "sent-file-chip"));
            let end = to_end(&root, cx);
            assert!((end - up).abs() < 2., "{up} from the end: then {end}");
        }
    }

    // All of it is seen with the video a file, and the reply too.
    #[test]
    fn a_conversation_is_at_its_end_after_a_reply_came_while_the_working_server_was_away() {
        let hub = webm();
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        among_messages(&root, cx, "/repo/a.webm", 0);
        let scroll = root.update(cx, |root, cx| {
            root.fetch_media(cx);
            let detail = root.detail_mut().expect("the session is open");
            detail.transcript_mut().entries.truncate(6);
            detail.transcript_mut().revision += 1;
            detail.scroll.clone()
        });
        redraw(&root, cx);
        scrolls_a_little(&root, cx, &scroll);
        connects(&root, cx, false);
        let reply = hub_event(json!({
            "type": "transcript.append", "machine": "m1", "sessionId": "s1",
            "entries": [{"uuid": "w", "role": "assistant", "blocks": [{"type": "text", "text": "答え。"}]}]
        }));
        root.update(cx, |root, cx| root.ws_event(reply, cx));
        redraw(&root, cx);
        assert_eq!(scroll.max_offset().y, px(0.));
        connects(&root, cx, true);
        assert!(scroll.max_offset().y > px(20.));
        let end = to_end(&root, cx);
        assert!(end < 2., "{end}");
    }

    // All of it is seen until then, the video a file or not.
    #[test]
    fn a_conversation_is_at_its_end_after_an_older_page_came_while_the_working_server_was_away() {
        let hub = webm();
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        cx.simulate_resize(size(px(1400.), px(1000.)));
        among_messages(&root, cx, "/repo/a.webm", 0);
        let scroll = root.update(cx, |root, cx| {
            root.fetch_media(cx);
            let detail = root.detail_mut().expect("the session is open");
            let mut transcript = detail.transcript_mut();
            transcript.entries.truncate(2);
            (transcript.start, transcript.total, transcript.loaded) = (40, 42, true);
            transcript.revision += 1;
            drop(transcript);
            detail.scroll.clone()
        });
        redraw(&root, cx);
        assert_eq!(scroll.max_offset().y, px(0.));
        connects(&root, cx, false);
        let older = (0..40).map(|i| {
            let text = json!({"type": "text", "text": format!("{i}")});
            json!({"uuid": format!("o{i}"), "role": "user", "blocks": [text]})
        });
        let page = hub_event(json!({
            "type": "transcript.page", "machine": "m1", "sessionId": "s1", "start": 0, "total": 42,
            "entries": older.collect::<Vec<_>>()
        }));
        root.update(cx, |root, cx| {
            // Not drawn as it is read: a conversation without turns has a page that says so in its place.
            (root.detail_mut().expect("the session is open")).set_awaited(Page::Older);
            root.ws_event(page, cx);
        });
        redraw(&root, cx);
        assert!(scroll.max_offset().y > px(400.));
        let before = to_end(&root, cx);
        connects(&root, cx, true);
        let after = to_end(&root, cx);
        assert!(before < 2. && after < 2., "{before}, then {after}");
    }

    // The one over it was not read before the working server went, and is as that comes back.
    #[test]
    fn a_conversation_stays_where_it_is_read_as_one_more_video_over_it_is_read() {
        let away = Arc::new(AtomicBool::new(true));
        let hub = webms_but_a(away.clone());
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        among_messages(&root, cx, "/repo/a.webm", 0);
        let scroll = root.update(cx, |root, cx| {
            let detail = root.detail_mut().expect("the session is open");
            let sent = json!({"files": [{"path": "/repo/b.webm", "kind": "video"}]});
            let call = json!({"type": "tool_use", "id": "t2", "name": "SendUserFile", "sent": sent});
            let entry = json!({"uuid": "w", "role": "assistant", "blocks": [call]});
            let entry = serde_json::from_value(entry).expect("an entry");
            detail.transcript_mut().entries.insert(1, entry);
            detail.transcript_mut().revision += 1;
            let scroll = detail.scroll.clone();
            root.fetch_media(cx);
            scroll
        });
        redraw(&root, cx);
        assert!(drawn(cx, "sent-file-chip") && drawn(cx, "sent-video 0:03"));
        // The top of the one read is out of sight.
        scrolled(&root, cx, 200.);
        let message = || scroll.bounds_for_item(20).expect("a message").top() + scroll.offset().y;
        let before = message();
        connects(&root, cx, false);
        away.store(false, Ordering::Relaxed);
        connects(&root, cx, true);
        assert!(!drawn(cx, "sent-file-chip"));
        let after = message();
        assert!((after - before).abs() < px(2.), "{before:?}, then {after:?}");
    }

    // Two sent at once, the second of which turns out not to be played.
    #[test]
    fn a_video_stays_where_it_is_looked_at_as_the_one_under_it_takes_less_room() {
        let away = Arc::new(AtomicBool::new(false));
        let hub = webms_but_a(away.clone());
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        among_messages(&root, cx, "/repo/b.webm", 0);
        let scroll = root.update(cx, |root, cx| {
            let detail = root.detail_mut().expect("the session is open");
            let files = ["b", "a"].map(|name| json!({"path": format!("/repo/{name}.webm"), "kind": "video"}));
            let call = json!({"type": "tool_use", "id": "t1", "name": "SendUserFile", "sent": {"files": files}});
            let entry = json!({"uuid": "v", "role": "assistant", "blocks": [call]});
            detail.transcript_mut().entries[0] = serde_json::from_value(entry).expect("an entry");
            detail.transcript_mut().revision += 1;
            let scroll = detail.scroll.clone();
            root.fetch_media(cx);
            scroll
        });
        redraw(&root, cx);
        assert!(drawn(cx, "sent-video 0:03") && !drawn(cx, "sent-file-chip"));
        // The top of the first is out of sight.
        scrolled(&root, cx, 100.);
        let under = || scroll.bounds_for_item(2).expect("a message").top();
        let before = under();
        away.store(true, Ordering::Relaxed);
        comes(&root, cx, "w", "/repo/a.webm");
        redraw(&root, cx);
        assert!(drawn(cx, "sent-file-chip") && under() < before - px(200.));
        let offset = scroll.offset().y;
        assert!((offset + px(100.)).abs() < px(2.), "{offset:?}");
    }

    #[test]
    fn a_conversation_scrolled_while_the_working_server_is_away_stays_there_as_it_comes_back() {
        let hub = webm();
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        among_messages(&root, cx, "/repo/a.webm", 80);
        root.update(cx, |root, cx| {
            root.detail_mut().unwrap().scroll_to_bottom();
            root.fetch_media(cx);
        });
        redraw(&root, cx);
        connects(&root, cx, false);
        scrolled(&root, cx, 500.);
        connects(&root, cx, true);
        let offset = root.update(cx, |root, _| root.detail_mut().unwrap().scroll.offset().y);
        assert_eq!(offset, px(-500.));
    }

    // The conversation shown a turn at a time.
    #[test]
    fn a_turn_read_to_its_end_stays_there_as_the_working_server_goes_and_comes_back() {
        let hub = webm();
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        a_turn(&root, cx, "/repo/a.webm", 5);
        root.update(cx, |root, cx| root.fetch_media(cx));
        let scroll = root.update(cx, |root, _| root.detail_mut().unwrap().paging.scroll.clone());
        let end = scrolls_a_little(&root, cx, &scroll);
        for comes in [false, true] {
            connects(&root, cx, false);
            root.update(cx, |root, cx| {
                // What comes has the conversation shown whole go to its end, though it is not shown.
                if comes {
                    root.detail_mut().unwrap().scroll_to_bottom();
                }
                connect(root, cx, true);
            });
            redraw(&root, cx);
            let offset = scroll.offset().y;
            assert!((offset - end).abs() < px(2.), "{comes}: {end:?}, then {offset:?}");
        }
    }

    #[test]
    fn a_turn_opened_again_while_the_working_server_is_away_stays_at_its_top_as_it_comes_back() {
        let hub = webm();
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        a_turn(&root, cx, "/repo/a.webm", 5);
        let scroll = root.update(cx, |root, cx| {
            let detail = root.detail_mut().expect("the session is open");
            for (uuid, role) in [("e3", "user"), ("e4", "assistant")] {
                let text = json!({"type": "text", "text": "次"});
                let entry = json!({"uuid": uuid, "role": role, "blocks": [text]});
                (detail.transcript_mut().entries).push(serde_json::from_value(entry).expect("an entry"));
            }
            let turn = json!({"index": 3, "uuid": "e3", "prompt": "次", "endTs": "2026-12-13T03:20:00Z"});
            let turn = serde_json::from_value(turn).expect("a turn");
            (detail.transcript_mut().turns.as_mut().expect("turns")).push(turn);
            detail.transcript_mut().revision += 1;
            let scroll = detail.paging.scroll.clone();
            root.go_page(0, cx);
            root.fetch_media(cx);
            scroll
        });
        redraw(&root, cx);
        scrolls_a_little(&root, cx, &scroll);
        connects(&root, cx, false);
        for page in [1, 0] {
            root.update(cx, |root, cx| root.go_page(page, cx));
            redraw(&root, cx);
            assert_eq!(drawn(cx, "sent-file-chip"), page == 0);
        }
        connects(&root, cx, true);
        assert_eq!(scroll.offset().y, px(0.));
    }

    // One before the other is a file until it is read again.
    #[test]
    fn the_keys_stay_on_a_video_as_another_sent_with_it_is_read() {
        for (place, name) in [("-file-0", "a.webm"), ("-file-1", "b.webm")] {
            let away = Arc::new(AtomicBool::new(true));
            let hub = webms_but_a(away.clone());
            let mut app = TestAppContext::single();
            DEVICE.set(Some(device));
            let (root, cx) = window(&mut app, &hub, no_text);
            let files = ["a", "b"].map(|name| json!({"path": format!("/repo/{name}.webm"), "kind": "video"}));
            let entry = json!({"uuid": "a", "role": "assistant", "blocks": [{
                "type": "tool_use", "id": "t1", "name": "SendUserFile", "sent": {"files": files, "attach": false}
            }]});
            said(&root, cx, serde_json::from_value(entry).expect("an entry"));
            root.update(cx, |root, cx| root.fetch_media(cx));
            redraw(&root, cx);
            assert!(drawn(cx, "sent-file-chip") && drawn(cx, "sent-video 0:03"));
            let come = (0..200).any(|_| {
                tab(&root, cx, false);
                at(&root, cx).ends_with(place)
            });
            assert!(come, "Tab comes to {name}");
            away.store(false, Ordering::Relaxed);
            root.update(cx, |root, cx| root.read_failed_media_again(cx));
            redraw(&root, cx);
            assert!(!drawn(cx, "sent-file-chip"));
            press_and_let_go(&root, cx, "enter");
            let opened = root.update(cx, |root, _| {
                let viewer = root.detail_ref().unwrap().file_viewing.open.as_ref();
                viewer.map(|viewer| viewer.name.clone())
            });
            assert_eq!(opened.as_deref(), Some(name));
            close(&root, cx);
        }
    }

    #[test]
    fn what_is_read_near_the_end_of_a_conversation_stays_as_a_video_is_read() {
        let hub = webm();
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        among_messages(&root, cx, "/repo/a.webm", 0);
        let all = root.update(cx, |root, _| root.detail_mut().unwrap().scroll.max_offset().y);
        scrolled(&root, cx, f32::from(all) - 60.);
        root.update(cx, |root, cx| root.fetch_media(cx));
        redraw(&root, cx);
        assert!(drawn(cx, "sent-video 0:03"));
        let end = to_end(&root, cx);
        assert!((58.0..62.).contains(&end), "{end}");
    }

    // The video is above what is seen as it starts, and is no more a picture then: it goes to the end, or to a message
    // above the video.
    #[test]
    fn the_conversation_glides_on_as_a_video_in_it_takes_less_room() {
        // Near its start, there is less over what is seen of it than the video leaves.
        for (place, message, from) in [(0, None, 1500.), (0, None, 100.), (10, Some(4), 1500.)] {
            let hub = hub("a.mp4", vec![1; 100], 100);
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, &hub, no_text);
            among_messages(&root, cx, "/repo/a.mp4", place);
            scrolled(&root, cx, from);
            assert!(to_end(&root, cx) > 300.);
            root.update(cx, |root, cx| root.fetch_media(cx));
            assert!(drawn(cx, "sent-video"));
            root.update(cx, |root, _| {
                let scroll = &root.detail_mut().expect("the session is open").scroll;
                scroll.set_offset(point(px(0.), px(-from)));
            });
            let glide = |cx: &mut VisualTestContext, reduced: bool| {
                root.update(cx, |root, cx| {
                    let now = cx.background_executor().now();
                    let detail = root.detail_mut().expect("the session is open");
                    match message {
                        Some(row) => detail.scroll_to_sent(row, px(0.), now, reduced),
                        None => detail.glide_to_end(now, reduced),
                    }
                });
                redraw(&root, cx);
            };
            glide(cx, false);
            assert!(!drawn(cx, "sent-video"));
            cx.executor().advance_clock(Duration::from_secs(1));
            redraw(&root, cx);
            let glided = to_end(&root, cx);
            // At once, it is where it is to be.
            glide(cx, true);
            let there = to_end(&root, cx);
            assert!(
                (glided - there).abs() < 2.,
                "{message:?} from {from}: {glided}, not {there}"
            );
        }
    }

    // The message is near the end, which goes further down: over the video, or under it.
    #[test]
    fn the_conversation_glides_to_a_message_sent_as_a_video_by_it_takes_more_room() {
        for (place, row) in [(79, 77), (77, 79)] {
            let hub = webm();
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, &hub, no_text);
            among_messages(&root, cx, "/repo/a.webm", place);
            let scroll = root.update(cx, |root, cx| {
                root.fetch_media(cx);
                root.detail_mut().expect("the session is open").scroll.clone()
            });
            redraw(&root, cx);
            connects(&root, cx, false);
            let glide = |cx: &mut VisualTestContext, reduced: bool| {
                scrolled(&root, cx, 500.);
                root.update(cx, |root, cx| {
                    let now = cx.background_executor().now();
                    let detail = root.detail_mut().expect("the session is open");
                    detail.scroll_to_sent(row, px(0.), now, reduced);
                });
                redraw(&root, cx);
            };
            let seen = || scroll.bounds_for_item(row).expect("it is laid out").top() + scroll.offset().y;
            // At once, it is where it is to be.
            glide(cx, true);
            let there = seen();
            let max = scroll.max_offset().y;
            assert!(scroll.offset().y < px(-1000.) && to_end(&root, cx) < 100.);
            glide(cx, false);
            connects(&root, cx, true);
            cx.executor().advance_clock(Duration::from_secs(1));
            redraw(&root, cx);
            assert!(scroll.max_offset().y > max + px(100.));
            let glided = seen();
            // At the end, it is lower by the room of the note that the working server is offline.
            let there = if place < row {
                glide(cx, true);
                assert!(to_end(&root, cx) < 2.);
                seen()
            } else {
                there
            };
            assert!((glided - there).abs() < px(2.), "{row}: {glided:?}, not {there:?}");
        }
    }

    // As the video is no more a picture, the end comes to where the conversation is on its way there.
    #[test]
    fn the_conversation_stays_at_the_end_it_glided_to_as_the_working_server_goes_and_comes_back() {
        let hub = webm();
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        among_messages(&root, cx, "/repo/a.webm", 79);
        let end = root.update(cx, |root, cx| {
            root.fetch_media(cx);
            root.detail_mut().expect("the session is open").scroll.max_offset().y
        });
        redraw(&root, cx);
        scrolled(&root, cx, f32::from(end) - 250.);
        root.update(cx, |root, cx| {
            let now = cx.background_executor().now();
            (root.detail_mut().expect("the session is open")).glide_to_end(now, false);
        });
        redraw(&root, cx);
        connects(&root, cx, false);
        cx.executor().advance_clock(Duration::from_secs(1));
        redraw(&root, cx);
        // The end has the note that the working server is offline too.
        assert!(to_end(&root, cx) < 100.);
        connects(&root, cx, true);
        let end = to_end(&root, cx);
        assert!(end < 2., "{end}");
    }

    // Another is being read as it is connected again.
    #[test]
    fn a_video_that_failed_is_shown_as_it_waits_to_be_read_again() {
        let hub = Server::start(|_| Reply {
            status: 502,
            headers: Vec::new(),
            body: Vec::new(),
        });
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        video_sent(&root, cx, "/repo/a.webm", false);
        assert!(drawn(cx, "sent-file-chip"));
        comes(&root, cx, "b", "/repo/b.webm");
        assert!(drawn(cx, "sent-video") && drawn(cx, "sent-file-chip"));
        root.update(cx, |root, cx| root.read_failed_media_again(cx));
        assert!(!drawn(cx, "sent-file-chip"));
    }

    #[test]
    fn the_last_video_of_a_conversation_is_read_first() {
        let hub = hub("webm", OPUS.to_vec(), OPUS.len() as u64);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        let files: Vec<_> = (["a", "b", "c"].iter())
            .map(|name| json!({"path": format!("/repo/{name}.webm"), "kind": "video"}))
            .collect();
        let entry = json!({"uuid": "a", "role": "assistant", "blocks": [{
            "type": "tool_use", "id": "t1", "name": "SendUserFile", "sent": {"files": files, "attach": false}
        }]});
        said(&root, cx, serde_json::from_value(entry).expect("an entry"));
        root.update(cx, |root, cx| root.fetch_media(cx));
        redraw(&root, cx);
        let mut read: Vec<String> = hub.requests().iter().map(|request| request.path.clone()).collect();
        read.dedup();
        let names: Vec<&str> = (read.iter())
            .filter_map(|path| path.strip_suffix(".webm")?.get(path.len() - 6..))
            .collect();
        assert_eq!(names, ["c", "b", "a"]);
    }

    // Condition 6.
    #[test]
    fn a_broken_video_says_so_and_the_app_goes_on() {
        let hub = hub("a.webm", OPUS[..60].to_vec(), 60);
        let mut app = TestAppContext::single();
        let (root, cx) = viewer(&mut app, &hub, "/repo/a.webm");
        let why: &'static str = format!("file-viewer-said {}", i18n::text(BROKEN)).leak();
        assert!(drawn(cx, why));
        assert!(drawn(cx, "file-viewer-open-elsewhere"));
        close(&root, cx);
    }

    // Condition 6.
    #[test]
    fn a_crash_of_what_reads_a_video_is_said_and_the_app_goes_on() {
        let hub = webm();
        let mut app = TestAppContext::single();
        APART.set(true);
        DEVICE.set(Some(device));
        let (root, cx) = window(&mut app, &hub, || {
            let mut command = Command::new("sh");
            command.args(["-c", "kill -SEGV $$"]);
            command
        });
        sent(&root, cx, "/repo/a.webm");
        click(&root, cx, "sent-file-chip");
        let why: &'static str = format!("file-viewer-said {}", Failure::Crashed.said()).leak();
        assert!(drawn(cx, why));
        assert!(PLAYED.with_borrow(Option::is_none));
        close(&root, cx);
    }

    #[test]
    fn a_video_that_cannot_be_read_on_says_why_and_goes_on_from_there_once_played_again() {
        let hub = webm();
        let mut app = TestAppContext::single();
        let (root, cx) = viewer(&mut app, &hub, "/repo/a.webm");
        hear(&root, cx, 1.2);
        root.update(cx, |root, cx| {
            let pane = root.viewed_video().unwrap();
            let (stop, gone) = (pane.stop.clone(), pane.gone);
            pane.reading = None;
            root.viewed_video_worked(&stop, gone, Err("つながりません。".into()), cx);
        });
        redraw(&root, cx);
        assert!(drawn(cx, "file-viewer-video-said つながりません。"));
        assert!(stopped());
        assert_eq!(shown(&root, cx), "green", "it stays where it was");

        click(&root, cx, "player-play");
        assert!(!drawn(cx, "file-viewer-video-said つながりません。"));
        assert!(drawn(cx, "player-time 0:01 / 0:03"));
        assert!(hear(&root, cx, 1.) > 0.05);
        assert_eq!(shown(&root, cx), "blue");
    }

    // Paused, it was gone to without its picture, under why it failed.
    #[test]
    fn a_video_that_could_not_be_read_on_is_read_again_where_it_is_gone_to() {
        let hub = webm();
        let mut app = TestAppContext::single();
        let (root, cx) = viewer(&mut app, &hub, "/repo/a.webm");
        for (key, picture) in [(None, "blue"), (Some("left"), "red")] {
            root.update(cx, |root, cx| {
                let pane = root.viewed_video().unwrap();
                let (stop, gone) = (pane.stop.clone(), pane.gone);
                pane.reading = None;
                root.viewed_video_worked(&stop, gone, Err("つながりません。".into()), cx);
            });
            redraw(&root, cx);
            assert!(drawn(cx, "file-viewer-video-said つながりません。"));
            match key {
                Some(key) => cx.simulate_keystrokes(key),
                None => press_line(&root, cx, 0.9),
            }
            redraw(&root, cx);
            assert!(!drawn(cx, "file-viewer-video-said つながりません。"), "{key:?}");
            assert_eq!(shown(&root, cx), picture);
            assert!(stopped(), "{key:?}");
        }
    }

    #[test]
    fn a_paused_video_says_that_it_reads_the_picture_it_was_gone_to() {
        let hub = webm();
        let mut app = TestAppContext::single();
        let (root, cx) = viewer(&mut app, &hub, "/repo/a.webm");
        click(&root, cx, "player-play");
        assert!(stopped());
        // What reads it is at work on something else.
        root.update(cx, |root, _| {
            root.viewed_video().unwrap().working = Some(Task::ready(()));
        });
        press_line(&root, cx, 0.9);
        assert!(!drawn(cx, "file-viewer-video-waits"));
        cx.executor().advance_clock(SLOW + TICK);
        cx.run_until_parked();
        assert!(drawn(cx, "file-viewer-video-waits"));
        root.update(cx, |root, cx| {
            root.viewed_video().unwrap().working = None;
            root.go_on_with_viewed_video(cx);
        });
        cx.run_until_parked();
        assert!(!drawn(cx, "file-viewer-video-waits"));
        assert_eq!(shown(&root, cx), "blue");
        assert!(stopped());
    }

    // Its process is ended while it plays: it was opened.
    #[test]
    fn a_video_whose_process_ends_while_it_plays_is_not_said_not_to_open() {
        let hub = webm();
        let mut app = TestAppContext::single();
        let (root, cx) = viewer(&mut app, &hub, "/repo/a.webm");
        root.update(cx, |root, _| {
            let pane = root.viewed_video().unwrap();
            let mut command = Command::new("sh");
            // Its first message is what is told of a video; it then answers nothing more.
            command.args(["-c", r#"printf '\0\0\0\030\0\0\0\0{"facts":{"length":3.0}}'"#]);
            let source = Source::new(parts(Vec::new()).0, 10, pane.stop.clone());
            pane.reading = Reading::start(By::Process(Box::new(command)), source, pane.stop.clone())
                .ok()
                .map(|(reading, _)| reading);
            assert!(pane.reading.is_some());
        });
        press_line(&root, cx, 0.9);
        assert!(drawn(
            cx,
            "file-viewer-video-said 動画を読み取る処理が、途中で止まりました。"
        ));
    }

    // It was made for less room, and no other comes while it is paused.
    #[test]
    fn a_paused_video_is_made_again_for_more_room() {
        let hub = webm();
        let mut app = TestAppContext::single();
        let (root, cx) = viewer(&mut app, &hub, "/repo/a.webm");
        let wide = |cx: &mut VisualTestContext| {
            root.update(cx, |root, _| {
                let shown = root.viewed_video().unwrap().shown.as_ref().expect("it shows a picture");
                shown.image.size(0).width.0
            })
        };
        click(&root, cx, "player-play");
        assert!(stopped());
        cx.simulate_resize(size(px(400.), px(200.)));
        redraw(&root, cx);
        cx.simulate_keystrokes("right");
        redraw(&root, cx);
        assert!(wide(cx) < 160, "{} wide", wide(cx));
        let coarse = root.update(cx, |root, _| root.viewed_video().unwrap().shown.clone().unwrap());
        // What reads it is at work on something else for a while.
        root.update(cx, |root, _| {
            root.viewed_video().unwrap().working = Some(Task::ready(()));
        });
        cx.simulate_resize(size(px(1400.), px(900.)));
        redraw(&root, cx);
        assert!(!drawn(cx, "file-viewer-video-waits"));
        cx.executor().advance_clock(SLOW + TICK);
        cx.run_until_parked();
        assert!(drawn(cx, "file-viewer-video-waits"));
        root.update(cx, |root, cx| {
            root.viewed_video().unwrap().working = None;
            root.go_on_with_viewed_video(cx);
        });
        redraw(&root, cx);
        assert_eq!(wide(cx), 160);
        assert_eq!(shown(&root, cx), "blue", "where it was");
        assert!(stopped());

        // It is drawn again as it comes, though it is of the same moment.
        let changed = root.update(cx, |root, cx| {
            let now = cx.background_executor().now();
            let pane = root.viewed_video().unwrap();
            let finer = pane.shown.replace(coarse);
            pane.go_on(now);
            pane.shown = finer;
            pane.go_on(now)
        });
        assert!(changed);
    }

    // gpui does not clip it to the round corners of its box.
    #[test]
    fn a_picture_that_comes_to_the_corners_of_its_box_has_round_ones() {
        let hub = webm();
        let mut app = TestAppContext::single();
        let (root, cx) = viewer(&mut app, &hub, "/repo/a.webm");
        click(&root, cx, "player-play");
        let (mut near, mut far) = (0, 0);
        for wide in (320_u16..=640).step_by(8) {
            cx.simulate_resize(size(px(f32::from(wide)), px(600.)));
            redraw(&root, cx);
            let within = cx.debug_bounds("file-viewer-video").expect("it is drawn").size;
            let [width, height] = [within.width, within.height].map(f32::from);
            // How far from the sides of the box those of the picture are, which is 160 by 120.
            let beside = (width - height * 4. / 3.).max(height - width * 3. / 4.) / 2.;
            let round = root.update(cx, |root, _| {
                let pane = root.viewed_video().expect("a video is open");
                pane.drawn.as_ref().expect("it was drawn").corners
            });
            if beside < 12. {
                assert!(round, "{beside} beside it");
                near += usize::from(beside > 7.);
            } else if beside > 14. {
                assert!(!round, "{beside} beside it");
                far += 1;
            }
        }
        assert!(near > 0 && far > 0, "{near} near, {far} far");
    }

    // The settings open over it from the command palette, while it is still read.
    #[test]
    fn a_video_that_opens_under_the_settings_does_not_start() {
        let hub = webm();
        let mut app = TestAppContext::single();
        DEVICE.set(Some(device));
        let (root, cx) = window(&mut app, &hub, no_text);
        root.update(cx, |root, cx| {
            root.open_file_viewer("/repo/a.webm".into(), "a.webm".into(), None, cx);
            root.go(Route::Settings, cx);
        });
        redraw(&root, cx);
        assert!(PLAYED.with_borrow(Option::is_none), "nothing plays");
        root.update(cx, |root, cx| root.close_settings(cx));
        redraw(&root, cx);
        assert!(drawn(cx, "player-time 0:00 / 0:03"));
        assert_eq!(shown(&root, cx), "red");
        click(&root, cx, "player-play");
        assert!(hear(&root, cx, 1.) > 0.05);
    }

    #[test]
    fn a_video_goes_on_without_its_sound_where_no_device_plays_it() {
        fn no_device(playback: Shared, stop: Arc<AtomicBool>) -> Result<(), String> {
            PLAYED.set(Some((playback, stop)));
            Err("音を出す機器が見つかりません。".into())
        }

        let hub = webm();
        let mut app = TestAppContext::single();
        let (root, cx) = viewer(&mut app, &hub, "/repo/a.webm");
        click(&root, cx, "player-play");
        DEVICE.set(Some(no_device));
        click(&root, cx, "player-play");
        assert!(drawn(
            cx,
            "file-viewer-video-said 音を出せません。音を出す機器が見つかりません。"
        ));
        // In the language picked since, too.
        i18n::use_language_on_this_thread(&i18n::ENGLISH);
        redraw(&root, cx);
        assert!(drawn(
            cx,
            "file-viewer-video-said Can’t play the sound. No audio output device was found."
        ));
        i18n::use_language_on_this_thread(&i18n::JAPANESE);
        hear(&root, cx, 1.2);
        assert!(drawn(cx, "player-time 0:01 / 0:03"));
        assert_eq!(shown(&root, cx), "green");
    }

    #[test]
    fn a_video_takes_the_whole_screen_and_esc_puts_it_back_before_it_closes() {
        let hub = webm();
        let mut app = TestAppContext::single();
        let (root, cx) = viewer(&mut app, &hub, "/repo/a.webm");
        click(&root, cx, "player-full-screen");
        assert!(full(cx) && drawn(cx, "file-viewer-full"));
        assert!(!drawn(cx, "file-viewer-close"), "it alone is shown");

        // Its controls go once the mouse is still, and come back as it moves.
        assert!(drawn(cx, "file-viewer-full-controls"));
        cx.executor().advance_clock(STILL);
        redraw(&root, cx);
        assert!(!drawn(cx, "file-viewer-full-controls"));
        let middle = cx.debug_bounds("file-viewer-full").unwrap().center();
        cx.simulate_mouse_move(middle, None, Modifiers::none());
        redraw(&root, cx);
        assert!(drawn(cx, "file-viewer-full-controls"));

        // Pressed there, a control does what it does, and the picture under it nothing.
        click(&root, cx, "player-play");
        assert!(stopped());
        // Kept down, it does not go on to close the Viewer.
        for _ in 0..3 {
            cx.simulate_keystrokes("escape");
            settle(&root, cx);
            assert!(!full(cx) && !drawn(cx, "file-viewer-full"));
            assert!(drawn(cx, "file-viewer-video") && drawn(cx, "file-viewer-close"));
        }
        // Let go, and pressed again.
        cx.simulate_event(KeyUpEvent {
            keystroke: Keystroke::parse("escape").unwrap(),
        });
        settle(&root, cx);
        press_and_let_go(&root, cx, "escape");
        assert!(!drawn(cx, "file-viewer"));

        // The OS puts the window back.
        sent(&root, cx, "/repo/a.webm");
        click(&root, cx, "sent-file-chip");
        click(&root, cx, "player-full-screen");
        cx.executor().advance_clock(TWICE);
        redraw(&root, cx);
        // Paused too, where nothing else draws it again.
        click(&root, cx, "player-play");
        assert!(stopped());
        cx.update(|window, _| window.toggle_fullscreen());
        // Without [`settle`], which has all drawn again.
        cx.executor().advance_clock(LOOK * 3);
        cx.run_until_parked();
        assert!(!drawn(cx, "file-viewer-full") && drawn(cx, "file-viewer-close"));

        // It takes the whole screen again, also before the window is put back, and keeps it.
        click(&root, cx, "player-full-screen");
        cx.executor().advance_clock(TWICE);
        redraw(&root, cx);
        cx.simulate_keystrokes("escape");
        redraw(&root, cx);
        assert!(!drawn(cx, "file-viewer-full"));
        click(&root, cx, "player-full-screen");
        cx.executor().advance_clock(Duration::from_secs(10));
        redraw(&root, cx);
        assert!(full(cx) && drawn(cx, "file-viewer-full"));
    }

    fn resized(root: &Entity<Root>, cx: &mut VisualTestContext, width: f32, height: f32) {
        cx.simulate_resize(size(px(width), px(height)));
        redraw(root, cx);
    }

    /// Opens a video in the Viewer, on the whole screen `meanwhile`, and closes it once it is back in the window, which
    /// tells how large it is after: so `wide` and `high`.
    fn on_the_whole_screen(
        root: &Entity<Root>,
        cx: &mut VisualTestContext,
        (wide, high): (f32, f32),
        meanwhile: impl FnOnce(&mut VisualTestContext),
    ) {
        root.update(cx, |root, cx| {
            root.open_file_viewer("/repo/a.webm".into(), "a.webm".into(), None, cx);
        });
        redraw(root, cx);
        click(root, cx, "player-full-screen");
        resized(root, cx, 1800., 1300.);
        assert!(full(cx) && drawn(cx, "file-viewer-full"));
        meanwhile(cx);
        press_and_let_go(root, cx, "escape");
        settle(root, cx);
        assert!(!full(cx));
        resized(root, cx, wide, high);
        settle(root, cx);
        cx.executor().advance_clock(TWICE);
        close(root, cx);
    }

    // The window is larger meanwhile, and shows more of the conversation.
    #[test]
    fn a_conversation_stays_where_it_is_read_behind_a_video_on_the_whole_screen() {
        DEVICE.set(Some(device));
        let hub = webm();
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        among_messages(&root, cx, "/repo/a.webm", 40);
        let scroll = root.update(cx, |root, _| {
            root.detail_mut().expect("the session is open").scroll.clone()
        });
        scrolled(&root, cx, 100_000.);
        let up = -scroll.max_offset().y + px(200.);
        scroll.set_offset(point(px(0.), up));
        redraw(&root, cx);
        on_the_whole_screen(&root, cx, (1400., 900.), |_| {});
        let offset = scroll.offset().y;
        assert!((offset - up).abs() < px(2.), "{up:?}, then {offset:?}");

        scrolled(&root, cx, 100_000.);
        let end = scroll.max_offset().y;
        on_the_whole_screen(&root, cx, (1400., 900.), |cx| {
            let reply = hub_event(json!({
                "type": "transcript.append", "machine": "m1", "sessionId": "s1",
                "entries": [{"uuid": "w", "role": "assistant", "blocks": [{"type": "text", "text": "答え。"}]}]
            }));
            root.update(cx, |root, cx| root.ws_event(reply, cx));
            redraw(&root, cx);
        });
        assert!(scroll.max_offset().y > end);
        let end = to_end(&root, cx);
        assert!(end < 2., "{end}");

        // It is laid out in the window as that is from then on, also where it is not as large as it was.
        let height = scroll.bounds().size.height;
        resized(&root, cx, 1400., 1000.);
        assert!((scroll.bounds().size.height - height - px(100.)).abs() < px(2.));
        on_the_whole_screen(&root, cx, (1400., 700.), |_| {});
        cx.executor().advance_clock(Duration::from_secs(3));
        redraw(&root, cx);
        assert!((scroll.bounds().size.height - height + px(200.)).abs() < px(2.));
    }

    // The panel is shown in place of the conversation, for which there is room on the whole screen.
    #[test]
    fn a_conversation_under_the_panel_of_a_narrow_window_stays_at_its_end_behind_a_video_on_the_whole_screen() {
        DEVICE.set(Some(device));
        let hub = webm();
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        resized(&root, cx, 760., 900.);
        among_messages(&root, cx, "/repo/a.webm", 40);
        scrolled(&root, cx, 100_000.);
        assert!(drawn(cx, "conversation") && to_end(&root, cx) < 2.);
        root.update(cx, |root, cx| {
            let path = "/repo/a.webm".into();
            root.open_panel(SidePanel::File { path }, cx);
        });
        redraw(&root, cx);
        assert!(!drawn(cx, "conversation"));
        on_the_whole_screen(&root, cx, (760., 900.), |_| {});
        root.update(cx, |root, cx| root.close_panel(cx));
        redraw(&root, cx);
        assert!(drawn(cx, "conversation"));
        let end = to_end(&root, cx);
        assert!(end < 2., "{end}");
    }

    #[test]
    fn a_chat_stays_at_its_end_behind_a_video_on_the_whole_screen() {
        DEVICE.set(Some(device));
        let hub = webm();
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &hub, no_text);
        root.update(cx, |root, cx| {
            root.just_chat.as_mut(cx).page = ChatPage::for_test("m1", "s1");
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.route = Route::JustChat;
            live.machines.list[0].sessions[0].profile = Some(gasho_gpui::state::SessionProfile::Chat);
        });
        among_messages(&root, cx, "/repo/a.webm", 40);
        scrolled(&root, cx, 100_000.);
        let far = root.update(cx, |root, _| {
            let scroll = &root.detail_mut().expect("the chat is open").scroll;
            (scroll.max_offset().y, scroll.bounds().size.height)
        });
        assert!(far.0 > px(1000.) && far.1 > px(500.), "{far:?}");
        assert!(to_end(&root, cx) < 2.);
        on_the_whole_screen(&root, cx, (1400., 900.), |_| {});
        let end = to_end(&root, cx);
        assert!(end < 2., "{end}");
    }

    // It is over all of the screen, and not over what is behind the video, which is no larger than before.
    #[test]
    fn the_command_palette_opens_in_the_middle_of_the_whole_screen_over_a_video() {
        let hub = webm();
        let mut app = TestAppContext::single();
        let (root, cx) = viewer(&mut app, &hub, "/repo/a.webm");
        click(&root, cx, "player-full-screen");
        resized(&root, cx, 1800., 1300.);
        assert!(drawn(cx, "file-viewer-full"));
        cx.simulate_keystrokes("ctrl-k");
        redraw(&root, cx);
        let palette = cx.debug_bounds("palette-frame").expect("it is open").center().x;
        assert!((palette - px(900.)).abs() < px(2.), "{palette:?}");
    }

    // The first press takes the button from under the second, which the OS may not say is one.
    #[test]
    fn a_double_click_on_the_button_of_the_full_screen_does_not_pause_the_video() {
        let hub = webm();
        let mut app = TestAppContext::single();
        let (root, cx) = viewer(&mut app, &hub, "/repo/a.webm");
        let button = cx.debug_bounds("player-full-screen").unwrap().center();
        let press = |cx: &mut VisualTestContext| {
            cx.simulate_click(button, Modifiers::none());
            redraw(&root, cx);
        };
        press(cx);
        // Twice, or more. It is looked at after each: two that came to the picture would undo each other.
        for _ in 0..3 {
            cx.executor().advance_clock(TWICE / 2);
            press(cx);
            assert!(drawn(cx, "file-viewer-full") && !stopped());
        }
        cx.executor().advance_clock(TWICE);
        press(cx);
        assert!(stopped(), "it is of the picture there");
    }

    // Without Esc: its session is left, or another file is opened.
    #[test]
    fn a_window_a_video_took_the_whole_screen_with_is_put_back_however_it_closes() {
        let hub = webm();
        let mut app = TestAppContext::single();
        let (root, cx) = viewer(&mut app, &hub, "/repo/a.webm");
        click(&root, cx, "player-full-screen");
        assert!(full(cx));
        root.update(cx, |root, _| {
            super::super::super::close(root.detail_mut().expect("the session is open"));
        });
        settle(&root, cx);
        assert!(!full(cx) && !drawn(cx, "file-viewer"));

        // One that took the whole screen already keeps it.
        cx.update(|window, _| window.toggle_fullscreen());
        sent(&root, cx, "/repo/a.webm");
        click(&root, cx, "sent-file-chip");
        click(&root, cx, "player-full-screen");
        assert!(drawn(cx, "file-viewer-full"));
        cx.simulate_keystrokes("escape");
        settle(&root, cx);
        assert!(full(cx) && !drawn(cx, "file-viewer-full"));
    }

    #[test]
    fn the_keys_reach_the_controls_of_a_full_screen_that_were_out_of_sight() {
        let hub = webm();
        let mut app = TestAppContext::single();
        let (root, cx) = viewer(&mut app, &hub, "/repo/a.webm");
        click(&root, cx, "player-full-screen");
        let gone = |cx: &mut VisualTestContext| {
            cx.executor().advance_clock(STILL);
            redraw(&root, cx);
            assert!(!drawn(cx, "file-viewer-full-controls"));
        };
        gone(cx);
        cx.simulate_keystrokes("tab");
        redraw(&root, cx);
        assert!(drawn(cx, "file-viewer-full-controls"), "a key shows them");
        assert_eq!(at(&root, cx), "viewer:play");
        cx.simulate_keystrokes("shift-tab");
        assert_eq!(at(&root, cx), "viewer:full-screen", "nothing under it is reached");
        cx.simulate_keystrokes("tab");
        gone(cx);
        assert_eq!(at(&root, cx), "viewer:play", "it keeps the keys");
        cx.simulate_keystrokes("enter");
        redraw(&root, cx);
        assert!(stopped());

        // The mouse over where they are presses the picture, not them.
        click(&root, cx, "player-play");
        assert!(!stopped());
        let speed = cx.debug_bounds("player-speed 2×").unwrap().center();
        gone(cx);
        cx.simulate_click(speed, Modifiers::none());
        redraw(&root, cx);
        assert!(stopped(), "pressed, the picture pauses it");
        assert_eq!(
            root.update(cx, |root, _| lock(&root.viewed_video().unwrap().playback).speed),
            1.
        );
    }

    // As in the Viewer.
    #[test]
    fn what_was_pressed_before_on_a_full_screen_does_not_keep_the_keys() {
        let hub = webm();
        let mut app = TestAppContext::single();
        let (root, cx) = viewer(&mut app, &hub, "/repo/a.webm");
        click(&root, cx, "player-full-screen");
        cx.executor().advance_clock(TWICE);
        for pressed in ["file-viewer-video", "player-time 0:00 / 0:03"] {
            click(&root, cx, "player-volume");
            assert_eq!(at(&root, cx), "viewer:volume");
            click(&root, cx, pressed);
            assert_eq!(at(&root, cx), "the window's", "{pressed}");
        }
        assert!(stopped());
        press_and_let_go(&root, cx, "space");
        assert!(!stopped());
    }

    // As in the Viewer, which hears nothing of what is pressed there.
    #[test]
    fn a_control_of_a_full_screen_pressed_by_the_mouse_after_a_key_has_no_ring() {
        let hub = webm();
        let mut app = TestAppContext::single();
        let (root, cx) = viewer(&mut app, &hub, "/repo/a.webm");
        cx.update(|window, _| window.activate_window());
        click(&root, cx, "player-full-screen");
        cx.executor().advance_clock(TWICE);
        let ringed = |cx: &mut VisualTestContext| {
            cx.update(|window, cx| {
                let focus = window.focused(cx).expect("something has the focus");
                focus_visible(&focus, window, cx)
            })
        };
        tab(&root, cx, false);
        assert!(ringed(cx), "come to by Tab");
        click(&root, cx, "player-volume");
        assert_eq!(at(&root, cx), "viewer:volume");
        assert!(!ringed(cx), "pressed by the mouse");
    }

    #[test]
    fn the_controls_of_a_full_screen_stay_while_it_is_dragged_along() {
        let hub = webm();
        let mut app = TestAppContext::single();
        let (root, cx) = viewer(&mut app, &hub, "/repo/a.webm");
        click(&root, cx, "player-full-screen");
        cx.executor().advance_clock(TWICE);
        let middle = cx.debug_bounds("file-viewer-progress").unwrap().center();
        cx.simulate_mouse_down(middle, MouseButton::Left, Modifiers::none());
        cx.executor().advance_clock(STILL);
        redraw(&root, cx);
        assert!(drawn(cx, "file-viewer-full-controls"));
        cx.simulate_mouse_up(middle, MouseButton::Left, Modifiers::none());
        redraw(&root, cx);
        assert!(hear(&root, cx, 0.5) > 0.05, "let go, it plays on");
        cx.executor().advance_clock(STILL);
        redraw(&root, cx);
        assert!(!drawn(cx, "file-viewer-full-controls"));
    }

    // It is drawn over all the rest, and was as long as the mouse was where the button is.
    #[test]
    fn what_a_control_of_a_full_screen_says_of_itself_goes_with_it() {
        let hub = webm();
        let mut app = TestAppContext::single();
        let (root, cx) = viewer(&mut app, &hub, "/repo/a.webm");
        click(&root, cx, "player-full-screen");
        let play = cx.debug_bounds("player-play").unwrap().center();
        cx.simulate_mouse_move(play, None, Modifiers::none());
        cx.executor().advance_clock(Duration::from_millis(600));
        redraw(&root, cx);
        assert!(drawn(cx, "tooltip"));
        cx.executor().advance_clock(STILL);
        redraw(&root, cx);
        assert!(!drawn(cx, "file-viewer-full-controls") && !drawn(cx, "tooltip"));
    }

    // Windows' own buttons are the app's, over all the rest.
    #[test]
    fn nothing_of_the_window_is_over_a_video_on_the_whole_screen() {
        window_controls::show_for_test(true);
        let hub = webm();
        let mut app = TestAppContext::single();
        let (root, cx) = viewer(&mut app, &hub, "/repo/a.webm");
        assert!(drawn(cx, "window-controls"));
        click(&root, cx, "player-full-screen");
        assert!(drawn(cx, "file-viewer-full") && !drawn(cx, "window-controls"));
        cx.simulate_keystrokes("escape");
        settle(&root, cx);
        assert!(drawn(cx, "window-controls"));

        // The settings, which the command palette opens over it, are over the window as it is without the video: Windows
        // has its buttons do nothing as long as it is the whole screen.
        cx.executor().advance_clock(TWICE);
        click(&root, cx, "player-full-screen");
        settle(&root, cx);
        assert!(full(cx) && drawn(cx, "file-viewer-full"));
        root.update(cx, |root, cx| root.go(Route::Settings, cx));
        redraw(&root, cx);
        assert!(!drawn(cx, "file-viewer-full") && drawn(cx, "window-controls"));
        settle(&root, cx);
        assert!(!full(cx));
        root.update(cx, |root, cx| root.close_settings(cx));
        redraw(&root, cx);
        assert!(!drawn(cx, "file-viewer-full") && drawn(cx, "file-viewer-video"));
        assert!(drawn(cx, "window-controls"));
        window_controls::show_for_test(false);
    }
}
