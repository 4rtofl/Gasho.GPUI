// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The conditions of 4rtofl/Gasho.GPUI#788 (完了の条件) on how finely the picture of a card's solids is drawn.

use super::*;

const CARD: [f32; 2] = [800., 600.];

// 完了の条件 7: as many pixels as the screen has for it, whatever its scale, and with samples between them.
#[test]
fn a_still_scene_has_the_pixels_of_the_screen() {
    for scale in [1., 1.25, 2.] {
        let size = CARD.map(|side| side * scale);
        let fine = frame(size, Pace::default().still(size)).expect("a picture");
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
        for step in 0..STEPS.len() {
            let frame = frame(size, step).expect("a picture");
            assert!(frame.width.max(frame.height) <= LONGEST as usize, "{size:?}: {frame:?}");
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
    let mut pace = Pace::default();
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
