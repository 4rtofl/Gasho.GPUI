// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The waves of a card's sound with no device to play them: conditions 2 to 5 of 4rtofl/Gasho.GPUI#787 (完了の条件).
//! Gasho Canary's.
#![cfg(feature = "canary")]

use g2rusl::limits;
use g2rusl::tree::{Note, Sound, Wave};
use gasho_gpui_core::reply_visual::cards::sound::{LOUDEST, Score, Synth};

const RATE: u32 = 48_000;

fn note(pitch: f64, at: f64, length: f64, wave: Wave) -> Note {
    Note {
        pitch,
        at,
        length,
        wave,
        volume: 0.5,
        fade: false,
    }
}

fn sound(notes: Vec<Note>, repeats: bool, length: Option<f64>) -> Sound {
    Sound {
        name: "playing".into(),
        label: "鳴らす".into(),
        on: true,
        repeats,
        length,
        notes,
        omitted: 0,
    }
}

fn once(notes: Vec<Note>) -> Score {
    Score::of(&sound(notes, false, None))
}

/// The next `seconds` of it, by one channel.
fn hear(synth: &mut Synth, seconds: f64) -> Vec<f32> {
    let mut out = vec![9.; (seconds * f64::from(RATE)).round() as usize];
    synth.fill(&mut out, 1, RATE);
    assert!(out.iter().all(|side| side.abs() <= LOUDEST), "over the limit");
    out
}

fn started(score: Score) -> Synth {
    let mut synth = Synth::default();
    synth.start(score);
    synth
}

fn at(seconds: f64) -> usize {
    (seconds * f64::from(RATE)).round() as usize
}

fn loudest(part: &[f32]) -> f32 {
    part.iter().fold(0., |loudest, side| loudest.max(side.abs()))
}

/// How often a second it goes up through 0.
fn pitch(part: &[f32]) -> f64 {
    let ups = part.windows(2).filter(|two| two[0] < 0. && two[1] >= 0.).count();
    ups as f64 * f64::from(RATE) / part.len() as f64
}

// 完了の条件 3
#[test]
fn a_note_is_as_high_as_it_says_from_when_it_says_for_as_long_as_it_says() {
    for wave in [Wave::Sine, Wave::Triangle, Wave::Square, Wave::Sawtooth] {
        for high in [110., 440., 2000.] {
            let mut synth = started(once(vec![note(high, 0.25, 0.5, wave)]));
            let out = hear(&mut synth, 1.);
            assert_eq!(loudest(&out[..at(0.25)]), 0., "{wave:?}: before it");
            assert!(loudest(&out[at(0.25)..at(0.26)]) > 0.05, "{wave:?}: from its start");
            assert!(loudest(&out[at(0.7)..at(0.73)]) > 0.1, "{wave:?}: to its end");
            assert_eq!(loudest(&out[at(0.75) + 1..]), 0., "{wave:?}: after it");
            let heard = pitch(&out[at(0.3)..at(0.7)]);
            assert!((heard - high).abs() <= 3., "{wave:?}: {heard} for {high}");
        }
    }
}

// 完了の条件 3: the notes of a text, by their names, one after the other.
#[test]
fn the_notes_of_a_text_are_played_one_after_the_other() {
    let text = r#"state on = false
<Card title="音">
  <Sound bind={on} label="鳴らす">
    <Note pitch="A4" length={0.2} />
    <Note pitch="A5" at={0.4} length={0.2} wave="triangle" />
  </Sound>
</Card>"#;
    let program = g2rusl::check(text).program.expect("a card");
    let mut state = program.start();
    let tree = program.run(&mut state, &g2rusl::Now::default()).expect("a tree");
    let sound = tree.nodes.iter().find_map(|node| match &node.part {
        g2rusl::tree::Part::Sound(sound) => Some(sound),
        _ => None,
    });
    let out = hear(&mut started(Score::of(sound.expect("a sound"))), 0.7);
    assert!((pitch(&out[at(0.02)..at(0.18)]) - 440.).abs() <= 7.);
    assert_eq!(loudest(&out[at(0.21)..at(0.4)]), 0.);
    assert!((pitch(&out[at(0.42)..at(0.58)]) - 880.).abs() <= 7.);
}

// 完了の条件 3
#[test]
fn noise_has_no_pitch_and_a_note_that_fades_dies_away() {
    let out = hear(&mut started(once(vec![note(180., 0., 0.4, Wave::Noise)])), 0.4);
    let heard = pitch(&out[at(0.05)..at(0.35)]);
    assert!(heard > 5000., "{heard}");
    let mut fading = note(440., 0., 1., Wave::Sine);
    fading.fade = true;
    let out = hear(&mut started(once(vec![fading])), 1.);
    let (first, last) = (loudest(&out[at(0.01)..at(0.1)]), loudest(&out[at(0.9)..at(0.97)]));
    assert!(last < first * 0.05, "{first} to {last}");
}

// 完了の条件 4: and what is heard is their sum made quieter, not cut at the limit.
#[test]
fn many_notes_at_once_are_made_quieter_and_not_cut() {
    let loud = |pitch| Note {
        volume: 1.,
        ..note(pitch, 0., 1., Wave::Sine)
    };
    let one = hear(&mut started(once(vec![loud(440.)])), 1.);
    let all = hear(&mut started(once(vec![loud(440.); limits::NOTES])), 1.);
    assert!(loudest(&one) > LOUDEST * 0.95);
    // The steepest of the start is the many's: they are past the limit from their first moments.
    for (one, all) in one[at(0.01)..at(0.97)].iter().zip(&all[at(0.01)..at(0.97)]) {
        assert!((one - all).abs() < 0.001, "{one} and {all}");
    }
    let chord = (0..limits::NOTES).map(|i| loud(60. + 25. * i as f64)).collect();
    let chord = hear(&mut started(once(chord)), 1.);
    assert!(loudest(&chord) > 0.02);
    for wave in [Wave::Triangle, Wave::Square, Wave::Sawtooth, Wave::Noise] {
        let notes = (0..40).map(|i| Note {
            volume: 1.,
            ..note(12_000. - 299. * f64::from(i), 0., 0.2, wave)
        });
        hear(&mut started(once(notes.collect())), 0.2);
    }
}

// 完了の条件 5
#[test]
fn a_change_goes_on_from_where_it_was_with_no_gap() {
    let score = |high| Score::of(&sound(vec![note(high, 0., 4., Wave::Sine)], true, None));
    let mut synth = started(score(440.));
    hear(&mut synth, 1.);
    synth.change(score(880.));
    let out = hear(&mut synth, 0.5);
    assert!((synth.at(0.) - 1.5).abs() < 1e-6, "{}", synth.at(0.));
    assert!((pitch(&out[at(0.1)..]) - 880.).abs() <= 3.);
    for part in out.chunks(at(0.02)) {
        assert!(loudest(part) > 0.05, "never silent");
    }
    // The steepest an 880 Hz wave of this size is, and some: no jump, which is heard as a click.
    let jump = out.windows(2).map(|two| (two[1] - two[0]).abs()).fold(0., f32::max);
    assert!(jump < 0.06, "{jump}");
}

// 完了の条件 5: as a slider is dragged, changes come before the last one is all in.
#[test]
fn changes_on_the_heels_of_each_other_have_no_jump_and_the_last_one_stays() {
    let score = |high| Score::of(&sound(vec![note(high, 0., 4., Wave::Sine)], true, None));
    let mut synth = started(score(300.));
    let mut out = hear(&mut synth, 0.5);
    for i in 0..50 {
        synth.change(score(300. + 4. * f64::from(i)));
        out.extend(hear(&mut synth, 0.003));
    }
    out.extend(hear(&mut synth, 0.5));
    let jump = out.windows(2).map(|two| (two[1] - two[0]).abs()).fold(0., f32::max);
    assert!(jump < 0.06, "{jump}");
    assert!((pitch(&out[out.len() - at(0.4)..]) - 496.).abs() <= 3.);
}

// 完了の条件 5: a rhythm played faster goes on from the same beat.
#[test]
fn a_sound_of_another_length_goes_on_from_as_far_along() {
    let score = |length| Score::of(&sound(vec![note(440., 0., 0.1, Wave::Sine)], true, Some(length)));
    let mut synth = started(score(4.));
    hear(&mut synth, 3.);
    synth.change(score(2.));
    hear(&mut synth, 0.1);
    assert!((synth.at(0.) - 1.6).abs() < 1e-6, "{}", synth.at(0.));
}

// 完了の条件 2
#[test]
fn a_sound_ends_once_all_of_it_is_heard_and_one_that_repeats_goes_on() {
    let mut synth = started(once(vec![note(440., 0., 0.5, Wave::Sine)]));
    hear(&mut synth, 0.55);
    assert!(!synth.has_ended(0.1), "the device still has the last of it");
    assert!((synth.at(0.1) - 0.45).abs() < 1e-6);
    hear(&mut synth, 0.1);
    assert!(synth.has_ended(0.1));
    assert_eq!(synth.at(0.1), 0.5);

    let mut synth = started(Score::of(&sound(vec![note(440., 0., 0.5, Wave::Sine)], true, Some(1.))));
    let first = hear(&mut synth, 1.);
    let second = hear(&mut synth, 1.);
    assert!(!synth.has_ended(0.));
    let apart = (first.iter().zip(&second)).fold(0_f32, |most, (a, b)| most.max((a - b).abs()));
    assert!(apart < 0.001, "{apart}");
    // Heard a little after it is given: the end of the time before.
    hear(&mut synth, 0.05);
    assert!((synth.at(0.1) - 0.95).abs() < 1e-6, "{}", synth.at(0.1));
}

// 完了の条件 2
#[test]
fn a_sound_stopped_fades_out_at_once_and_starts_again_from_its_start() {
    let score = || Score::of(&sound(vec![note(440., 0., 4., Wave::Sine)], true, None));
    let mut synth = started(score());
    let before = hear(&mut synth, 0.5);
    synth.stop();
    assert!(!synth.is_silent(0.), "not yet");
    let out = hear(&mut synth, 0.1);
    assert_eq!(loudest(&out[at(0.03)..]), 0.);
    let jump = (before.last().unwrap() - out[0]).abs();
    assert!(jump < 0.03, "{jump}");
    assert!(synth.is_silent(0.05) && !synth.is_silent(0.2));
    synth.start(score());
    assert_eq!(synth.at(0.), 0.);
    hear(&mut synth, 0.2);
    assert!((synth.at(0.) - 0.2).abs() < 1e-6);
    assert!(!synth.is_silent(0.));
}

// 完了の条件 2: what goes out as it stops is no silence, however few of its frames are asked for at once.
#[test]
fn the_silence_after_a_sound_is_counted_from_the_last_of_it() {
    for part in [100, 256, 1000, 4096] {
        let mut synth = started(Score::of(&sound(vec![note(440., 0., 4., Wave::Sine)], true, None)));
        hear(&mut synth, 0.5);
        synth.stop();
        let (mut given, mut last) = (0, 0);
        while !synth.is_silent(0.05) {
            let mut out = vec![0.; part];
            synth.fill(&mut out, 1, RATE);
            last = out.iter().rposition(|side| *side != 0.).map_or(last, |at| given + at);
            given += part;
        }
        assert!(last > 0 && given - last > at(0.05), "{part}: {last} of {given}");
        assert!(given < at(0.05) + 3 * at(0.02) + 2 * part, "{part}: {given}");
    }
}

#[test]
fn every_channel_past_the_second_is_silent() {
    let mut synth = started(once(vec![note(440., 0., 1., Wave::Sine)]));
    let mut out = vec![9.; 6 * 4800];
    synth.fill(&mut out, 6, RATE);
    for frame in out.chunks(6) {
        assert_eq!(frame[0], frame[1]);
        assert_eq!(frame[2..], [0.; 4]);
    }
    assert!(loudest(&out) > 0.1);
}

// The text is an agent's, and is not trusted: whatever its numbers are, what is played is a number within the limit.
#[test]
fn no_numbers_make_a_sound_that_is_none_or_never_ends() {
    let strange = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1., 0., 1e-300, 1e300, 0.3];
    let mut notes = Vec::new();
    for a in strange {
        for b in strange {
            notes.push(note(a, b, 0.1, Wave::Sine));
            notes.push(note(440., a, b, Wave::Square));
            notes.push(Note {
                volume: a,
                fade: true,
                ..note(440., 0., b, Wave::Noise)
            });
        }
    }
    let lengths = strange.map(Some).into_iter().chain([None]);
    for length in lengths {
        for repeats in [true, false] {
            let score = Score::of(&sound(notes.clone(), repeats, length));
            assert!((0.05..=limits::SOUND_SECONDS).contains(&score.seconds()), "{length:?}");
            let mut synth = started(score);
            hear(&mut synth, 0.5);
            synth.change(Score::of(&sound(Vec::new(), repeats, length)));
            hear(&mut synth, 0.1);
            assert!(synth.at(0.08).is_finite());
        }
    }
    // A device of no channels, of no frames and of next to none a second.
    let mut synth = started(once(vec![note(440., 0., 1., Wave::Sine)]));
    synth.fill(&mut [], 0, 0);
    let mut out = [9.; 64];
    synth.fill(&mut out, 0, 0);
    synth.fill(&mut out[..63], 2, 1);
    assert!(out.iter().all(|side| side.abs() <= LOUDEST));
}
