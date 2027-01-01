// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The conditions of 4rtofl/Gasho.GPUI#788 (完了の条件) on how finely the picture of a card's solids is drawn, beside the
//! window's thread and, on the web, on it. Gasho Canary's.
#![cfg(feature = "canary")]

use gasho_gpui_core::reply_visual::cards::pace::{COARSEST, Pace, frame};

const CARD: [f32; 2] = [800., 600.];
/// How long a picture may take as they move, drawn beside the window's thread, in seconds.
const MOVING: f64 = 0.012;

/// How many samples the picture `step` has.
fn samples(size: [f32; 2], step: usize) -> f64 {
    let frame = frame(size, step).expect("a picture");
    (frame.width * frame.height * frame.smooth * frame.smooth) as f64
}

// 完了の条件 7: as many pixels as the screen has for it, whatever its scale, and with samples between them.
#[test]
fn a_still_scene_has_the_pixels_of_the_screen() {
    for scale in [1., 1.25, 2.] {
        let size = CARD.map(|side| side * scale);
        let fine = frame(size, Pace::beside().still(size)).expect("a picture");
        assert_eq!([fine.width as f32, fine.height as f32], size);
        assert_eq!(fine.smooth, 2);
    }
    for none in [[0., 10.], [10., 0.4], [f32::NAN, 10.], [f32::INFINITY, 10.]] {
        assert_eq!(frame(none, 0), None, "{none:?}");
    }
}

// 完了の条件 6
#[test]
fn no_picture_is_larger_than_is_drawn_at_once() {
    for size in [[1., 4_000_000.], [90_000., 90_000.], [3000., 3000.], [1e30, 1e30]] {
        for step in 0..=COARSEST {
            let frame = frame(size, step).expect("a picture");
            assert!(frame.width.max(frame.height) <= 4096, "{size:?}: {frame:?}");
            assert!(frame.width * frame.height <= 2_010_000, "{size:?}: {frame:?}");
            assert!(frame.width >= 1 && frame.height >= 1);
        }
    }
}

// 完了の条件 5
#[test]
fn a_moving_scene_is_drawn_coarser_until_it_is_in_time_and_finer_again() {
    // As long as its samples say.
    let run = |pace: &mut Pace, each: f64| {
        for _ in 0..10 {
            let step = pace.moving();
            pace.took(CARD, step, samples(CARD, step) * each);
        }
        samples(CARD, pace.moving()) * each
    };
    let mut pace = Pace::beside();
    assert!(run(&mut pace, 1e-9) <= MOVING);
    assert_eq!(pace.moving(), 0, "the finest where it is in time");
    assert!(run(&mut pace, 6e-8) <= MOVING);
    assert!(pace.moving() > 1);
    run(&mut pace, 1.);
    assert_eq!(pace.moving(), COARSEST);
    run(&mut pace, 1e-9);
    assert_eq!(pace.moving(), 0);
    // One that takes long whatever its size does not go back and forth.
    for _ in 0..5 {
        pace.took(CARD, COARSEST, 0.02);
        assert_eq!(pace.moving(), COARSEST);
    }
    assert!(pace.still(CARD) > 0, "nor is it as fine as it can be once still");
    pace.took(CARD, 1, 0.01);
    assert_eq!(pace.still(CARD), 0);
}

// 完了の条件 5, on the web: what draws them is what draws the window and hears the finger, and is not kept long.
#[test]
fn on_the_window_s_own_thread_no_picture_takes_long() {
    // Of an iPhone's card, whose pixels are 3 to a point.
    let size = [1100., 824.];
    let mut pace = Pace::on_the_window_s();
    let first = samples(size, pace.moving());
    assert!(first <= samples(size, 1) / 4., "it is not known yet how long one takes");
    assert_eq!(pace.still(size), pace.moving(), "nor for a still one");
    // From as fast as a computer to far slower than a phone: how long a sample takes.
    for each in [1e-9, 8e-9, 3e-8, 6e-8] {
        for _ in 0..10 {
            let step = pace.moving();
            pace.took(size, step, samples(size, step) * each);
        }
        let took = |step| samples(size, step) * each;
        assert!(took(pace.moving()) <= 0.006, "{each}: {}", took(pace.moving()));
        assert!(took(pace.still(size)) <= 0.08, "{each}: {}", took(pace.still(size)));
        assert!(pace.still(size) <= pace.moving(), "{each}");
    }
    // The clock of a browser says 0 of what took less than a millisecond.
    pace.took(size, COARSEST, 0.);
    let least = 0.001 * samples(size, pace.still(size)) / samples(size, COARSEST);
    assert!(least <= 0.08, "{least}");
}
