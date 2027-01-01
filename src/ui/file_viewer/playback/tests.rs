// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Condition 2 of 4rtofl/Gasho.GPUI#729 on the sound a device is given; the window's buttons are tried in
//! `file_viewer/tests.rs`.

use std::collections::VecDeque;
use std::f64::consts::TAU;

use super::super::audio::PART;
use super::Playback;
use crate::ui::sound_output::Source as _;

/// A tone of 440 Hz at half the loudest, of so many seconds at `rate`, read and being played.
fn tone(rate: u32, seconds: u64) -> Playback {
    let frames = u64::from(rate) * seconds;
    let mut playback = Playback::new(rate, frames);
    let samples = (0..frames)
        .flat_map(|i| {
            let side = (TAU * 440. * i as f64 / f64::from(rate)).sin() * 16_384.;
            [side as i16; 2]
        })
        .collect();
    playback.keep(0, samples);
    playback.play();
    playback
}

/// What a device of two channels at `rate` plays of it on its left until it ends, or for `seconds`.
fn heard(playback: &mut Playback, rate: u32, seconds: f64) -> Vec<f32> {
    let mut left = Vec::new();
    let mut block = [0.; 256];
    while playback.playing && (left.len() as f64) < seconds * f64::from(rate) {
        playback.fill(&mut block, 2, rate, 0);
        left.extend(block.chunks(2).map(|frame| frame[0]));
    }
    left
}

/// How many waves a second `sound` has.
fn pitch(sound: &[f32], rate: u32) -> f64 {
    let waves = sound.windows(2).filter(|two| two[0] < 0. && two[1] >= 0.).count();
    waves as f64 / (sound.len() as f64 / f64::from(rate))
}

fn loudest(sound: &[f32]) -> f32 {
    sound.iter().fold(0_f32, |loudest, side| loudest.max(side.abs()))
}

#[test]
fn a_sound_is_played_as_it_is_from_where_it_was_left() {
    let mut playback = tone(8000, 4);
    let mut out = vec![0.; 16_000];
    playback.fill(&mut out, 2, 8000, 0);
    for (i, frame) in out.chunks(2).enumerate() {
        let side = ((TAU * 440. * i as f64 / 8000.).sin() * 0.5) as f32;
        assert!((frame[0] - side).abs() < 0.001 && frame[0] == frame[1], "frame {i}");
    }
    assert!((playback.at() - 1.).abs() < 0.05, "{}", playback.at());

    playback.pause();
    let at = playback.at();
    playback.fill(&mut out, 2, 8000, 0);
    assert_eq!(loudest(&out), 0.);
    assert_eq!(playback.at(), at);

    playback.seek(3.);
    assert_eq!(playback.at(), 3.);
    playback.play();
    assert_eq!(playback.at(), 3.);
    playback.volume = 50;
    let rest = heard(&mut playback, 8000, 10.);
    assert!((rest.len() as f64 / 8000. - 1.).abs() < 0.05, "{} frames", rest.len());
    assert!((loudest(&rest) - 0.25).abs() < 0.01, "at half the volume");
    assert!(!playback.playing, "it ends");
    assert_eq!(playback.at(), 4.);
    playback.play();
    assert_eq!(playback.at(), 0., "it starts again");
}

/// How many frames of a sound of 8,000, none of them silent, are heard from a device that holds 640 of them (80ms) and is
/// let go once the sound no longer plays: it ended, or `then` was done to it with half of them given.
fn heard_from_a_device(then: Option<fn(&mut Playback)>) -> usize {
    let mut playback = Playback::new(8000, 8000);
    playback.keep(0, vec![16_384; 16_000]);
    playback.play();
    let mut held = VecDeque::from([0.; 640]);
    let mut block = [0.; 160 * 2];
    let mut heard = 0;
    for given in 0..100 {
        if let Some(then) = then.filter(|_| given == 25) {
            then(&mut playback);
        }
        playback.fill(&mut block, 2, 8000, held.len());
        if !playback.playing {
            return heard;
        }
        held.extend(block.chunks(2).map(|frame| frame[0]));
        heard += held.drain(..160).filter(|side| *side != 0.).count();
    }
    panic!("it still plays");
}

#[test]
fn a_sound_plays_until_the_device_has_played_its_end_and_stops_at_once_when_told_to() {
    let whole = heard_from_a_device(None);
    assert!((7980..=8000).contains(&whole), "{whole} frames");
    // What the device holds is not waited for.
    assert_eq!(heard_from_a_device(Some(Playback::pause)), 4000 - 640);
    assert_eq!(heard_from_a_device(Some(|playback| playback.seek(1.))), 4000 - 640);
}

#[test]
fn a_sound_paused_goes_on_from_what_was_heard_last() {
    // Each frame is its own number.
    let mut playback = Playback::new(8000, 8000);
    playback.keep(0, (0..8000).flat_map(|frame| [frame; 2]).collect());
    playback.play();
    let mut block = [0.; 160 * 2];
    let next = |playback: &mut Playback, block: &mut [f32]| {
        playback.fill(block, 2, 8000, 640);
        (block[0] * 32_768.).round() as i32
    };
    for given in 0..10 {
        assert_eq!(next(&mut playback, &mut block), given * 160);
    }
    // The last 640 are lost with the device let go, and where it is told to be is where it was heard.
    playback.pause();
    assert_eq!(playback.at(), 0.12);
    playback.play();
    assert_eq!(playback.at(), 0.12);
    assert_eq!(next(&mut playback, &mut block), 1600 - 640);

    // Never from before where it was taken to.
    playback.seek(0.5);
    for _ in 0..2 {
        next(&mut playback, &mut block);
    }
    playback.pause();
    playback.play();
    let from = next(&mut playback, &mut block);
    assert!((4000..4320).contains(&from), "{from}");
}

#[test]
fn a_sound_dragged_along_is_silent_and_goes_on_from_where_it_is_let_go() {
    let mut playback = tone(8000, 1);
    let mut out = vec![0.; 1600];
    playback.play();
    for to in [0.2, 1., 0.5] {
        playback.drag(to);
        playback.fill(&mut out, 2, 8000, 0);
        assert_eq!((loudest(&out), playback.at()), (0., to));
        assert!(playback.playing, "it does not end at its end");
    }
    playback.let_go();
    playback.fill(&mut out, 2, 8000, 0);
    assert!(loudest(&out) > 0.4);

    playback.drag(1.);
    playback.let_go();
    assert!(!playback.playing, "let go at its end, it ends");
}

#[test]
fn a_faster_or_a_slower_sound_is_as_high_and_as_loud() {
    for speed in [0.5, 0.75, 1.25, 1.5, 2.] {
        let mut playback = tone(16_000, 2);
        playback.speed = speed;
        let sound = heard(&mut playback, 16_000, 10.);
        let seconds = sound.len() as f64 / 16_000.;
        assert!((seconds - 2. / speed).abs() < 0.1, "{speed}: {seconds} s");
        let hertz = pitch(&sound, 16_000);
        assert!((430. ..450.).contains(&hertz), "{speed}: {hertz} Hz");
        // Neither fades where its pieces are joined.
        for block in sound[..sound.len() - 1000].chunks(320) {
            assert!((0.45..0.55).contains(&loudest(block)), "{speed}: {}", loudest(block));
        }
    }
}

#[test]
fn a_device_plays_a_sound_of_other_frames_a_second_as_high_and_as_long() {
    for (rate, device) in [(8000, 48_000), (44_100, 48_000), (48_000, 44_100)] {
        let mut playback = tone(rate, 1);
        let sound = heard(&mut playback, device, 10.);
        let seconds = sound.len() as f64 / f64::from(device);
        assert!((seconds - 1.).abs() < 0.05, "{rate} on {device}: {seconds} s");
        let hertz = pitch(&sound, device);
        assert!((430. ..450.).contains(&hertz), "{rate} on {device}: {hertz} Hz");
        assert!((0.49..0.51).contains(&loudest(&sound)), "{rate} on {device}");
    }
    // A device of one speaker, and one of six.
    for channels in [1, 6] {
        let mut playback = tone(8000, 1);
        let mut out = vec![0.; 800 * channels];
        playback.fill(&mut out, channels, 8000, 0);
        assert!((0.49..0.51).contains(&loudest(&out)), "{channels}");
    }
}

#[test]
fn a_sound_waits_for_a_part_still_being_read_and_keeps_few_of_them() {
    let mut playback = Playback::new(PART as u32, PART * 5);
    let part = || vec![16_384_i16; PART as usize * 2];
    let mut out = vec![0.; 2000];
    playback.play();
    assert_eq!(playback.wanted(), Some(0));
    playback.fill(&mut out, 2, PART as u32, 0);
    assert_eq!((loudest(&out), playback.at()), (0., 0.), "it waits");
    assert!(playback.waits());
    playback.keep(0, part());
    assert!(!playback.waits());
    playback.fill(&mut out, 2, PART as u32, 0);
    assert_eq!(loudest(&out), 0.5);
    assert_eq!(playback.wanted(), Some(1), "the next is read ahead");
    playback.keep(1, part());
    assert_eq!(playback.wanted(), None);

    playback.seek(3.5);
    assert_eq!(playback.wanted(), Some(3));
    assert!(playback.waits());
    playback.pause();
    assert!(!playback.waits(), "nothing is waited for while it is paused");
    playback.keep(3, part());
    assert_eq!(playback.wanted(), Some(4));
    playback.keep(4, part());
    assert_eq!(playback.wanted(), None, "there is no other");
    assert_eq!(playback.parts.len(), 2, "those far from it are let go");
}
