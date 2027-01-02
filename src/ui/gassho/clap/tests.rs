// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The clap as gasho-web plays it (`soundStart` of `lib/gassho.ts`, and `lib/clap.ts`).

use super::*;

#[test]
fn a_sound_starts_at_a_tenth_of_its_loudest_on_either_side() {
    let frames = [[0., 0.], [0.01, -0.04], [0., -0.05], [0.5, 0.], [0.1, 0.1]];
    assert_eq!(sound_start(&frames), (2, 0.5));
    assert_eq!(sound_start(&[[0.; 2]; 4]), (0, 0.));
    assert_eq!(sound_start(&[]), (0, 0.));
}

#[test]
fn a_quiet_sound_is_made_louder_up_to_four_times_and_a_loud_one_quieter() {
    for (peak, gain) in [(1., 0.7), (0.7, 1.), (0.35, 2.), (0.1, 4.), (0., 1.)] {
        assert!((loudness(peak) - gain).abs() < 1e-6, "{peak}");
    }
}

#[test]
fn what_is_before_the_sound_is_left_out_but_for_two_milliseconds() {
    let mut frames = vec![[0.; 2]; 1000];
    frames.extend([[0.35, 0.35]; 10]);
    let clap = Clap::of(1000, &frames);
    assert_eq!(clap.frames.len(), 12);
    assert_eq!(clap.frames[1], [0.; 2]);
    assert!((clap.frames[2][0] - 0.7).abs() < 0.001);
    // One that starts at once has nothing to leave out.
    assert_eq!(Clap::of(1000, &frames[1000..]).frames.len(), 10);
}

#[test]
fn the_recording_is_read_and_starts_at_once() {
    let clap = Clap::read().expect("the mp3 in the app is read");
    let (start, peak) = sound_start(&clap.frames);
    assert!(start as f32 / clap.rate as f32 <= 0.003, "{start} of {}", clap.rate);
    assert!(peak > 0.1 && peak <= 0.701, "{peak}");
    let length = clap.length().as_secs_f32();
    assert!(length > 0.05 && length < 5., "{length}");
}
