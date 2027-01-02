// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The course of the easter egg, at times of the tests' own: a test named `cN_…` is of 完了の条件 N of
//! 4rtofl/Gasho.GPUI#1279. What the keys and the mouse do with it is tried in `settings/machines/tests/gassho.rs`.

use super::*;

const fn ms(millis: u64) -> Duration {
    Duration::from_millis(millis)
}

/// How many taps in a row there are after one at each of `gaps` (ms) after the one before, and one at first.
fn taps(gaps: &[u64]) -> Vec<u8> {
    let mut now = Instant::now();
    let mut last = count_tap(None, now);
    let mut counts = vec![last.count];
    for gap in gaps {
        now += ms(*gap);
        last = count_tap(Some(last), now);
        counts.push(last.count);
    }
    counts
}

/// An egg whose 🙏 is in the middle, and when it came there.
fn ready() -> (Egg, Instant) {
    let start = Instant::now();
    let mut egg = Egg::new(start, false);
    let now = start + FLIGHT;
    assert!(!egg.tick(now));
    assert_eq!(egg.phase(), Phase::Ready);
    (egg, now)
}

fn near(one: f32, other: f32) -> bool {
    (one - other).abs() < 0.001
}

#[test]
fn c1_three_taps_one_to_three_seconds_apart_start_it() {
    for gaps in [[1000, 1000], [2000, 1500], [2999, 2999]] {
        assert_eq!(taps(&gaps), [1, 2, TAPS], "{gaps:?}");
    }
}

#[test]
fn c1_a_tap_too_soon_or_too_late_is_the_first_of_a_new_run() {
    for gap in [0, 300, 999, 3000, 10_000] {
        assert_eq!(taps(&[gap]), [1, 1], "{gap}");
        assert_eq!(taps(&[1500, gap]), [1, 2, 1], "{gap}");
        // The tap that broke the run is counted in the next.
        assert_eq!(taps(&[1500, gap, 1000, 1000]), [1, 2, 1, 2, TAPS], "{gap}");
    }
    // One after the third begins anew.
    assert_eq!(taps(&[1000, 1000, 1000]), [1, 2, 3, 1]);
}

#[test]
fn c2_held_for_half_a_second_it_claps_once_as_the_hands_meet() {
    for held in [500, 501, 2500, 5000, 60_000] {
        let (mut egg, now) = ready();
        assert!(egg.press(Holder::Pointer, now));
        let let_go = now + ms(held);
        assert!(!egg.tick(let_go));
        let spread = egg.spread(let_go);
        egg.release(Holder::Pointer, let_go);
        assert_eq!(egg.phase(), Phase::Clapping, "{held}");
        let meet = let_go + clap_time(spread);
        assert!(!egg.tick(meet - ms(1)), "{held}");
        assert!(egg.tick(meet), "{held}");
        assert!(!egg.tick(meet), "once: {held}");
        assert!(!egg.tick(meet + ms(10_000)), "once: {held}");
        assert_eq!(egg.phase(), Phase::Gone);
    }
}

#[test]
fn c2_let_go_sooner_the_hands_only_go_back() {
    for held in [0, 1, 200, 499] {
        let (mut egg, now) = ready();
        egg.press(Holder::Key, now);
        let let_go = now + ms(held);
        egg.release(Holder::Key, let_go);
        assert_eq!(egg.phase(), Phase::Ready, "{held}");
        // They go on from where they were, and come together.
        assert!(near(egg.spread(let_go), held as f32 / 5000.), "{held}");
        assert!(!egg.tick(let_go + ms(5000)), "{held}");
        assert_eq!(egg.spread(let_go + ms(5000)), 0., "{held}");
        // It can be held again.
        assert!(egg.press(Holder::Key, let_go + ms(5000)));
    }
}

#[test]
fn c2_left_at_any_point_before_the_clap_it_does_not_clap() {
    let (holding, now) = {
        let (mut egg, now) = ready();
        egg.press(Holder::Pointer, now);
        (egg, now)
    };
    let mut clapping = holding;
    clapping.release(Holder::Pointer, now + ms(3000));
    let flying = Egg::new(now, false);
    for (mut egg, at) in [
        (flying, now),
        (ready().0, now),
        (holding, now + ms(3000)),
        (clapping, now + ms(3001)),
    ] {
        let phase = egg.phase();
        egg.leave(at);
        assert_eq!(egg.phase(), Phase::Leaving, "{phase:?}");
        // Let go after that, it is no clap either.
        egg.release(Holder::Pointer, at + ms(10));
        assert!(!egg.press(Holder::Pointer, at + ms(20)));
        assert!(!egg.tick(at + LEAVE), "{phase:?}");
        assert_eq!(egg.phase(), Phase::Gone, "{phase:?}");
    }
}

#[test]
fn it_is_held_once_the_hands_are_in_the_middle_and_by_one_holder() {
    let start = Instant::now();
    let mut egg = Egg::new(start, false);
    assert!(!egg.press(Holder::Pointer, start), "they are on their way");
    egg.tick(start + FLIGHT);
    assert!(egg.press(Holder::Pointer, start + FLIGHT));
    assert!(!egg.press(Holder::Key, start + FLIGHT));
    egg.release(Holder::Key, start + FLIGHT + ms(1000));
    assert_eq!(egg.phase(), Phase::Holding, "the key does not hold them");
}

#[test]
fn the_hands_reach_the_edges_after_five_seconds_at_one_speed() {
    let (mut egg, now) = ready();
    egg.press(Holder::Pointer, now);
    for (held, spread) in [(0, 0.), (1250, 0.25), (2500, 0.5), (5000, 1.), (9000, 1.)] {
        assert!(near(egg.spread(now + ms(held)), spread), "{held}");
    }
}

#[test]
fn the_screen_is_dimmed_once_the_hands_are_there() {
    let start = Instant::now();
    let mut egg = Egg::new(start, false);
    assert_eq!(egg.dim(start + ms(700)), 0.);
    egg.tick(start + FLIGHT);
    assert!(near(egg.dim(start + FLIGHT + ms(150)), 0.5));
    assert_eq!(egg.dim(start + FLIGHT + DIM), 1.);
    // Held at once, it goes on dimming.
    egg.press(Holder::Key, start + FLIGHT + ms(10));
    assert!(near(egg.dim(start + FLIGHT + ms(150)), 0.5));
}

/// As `lib/gassho.ts` of gasho-web.
#[test]
fn the_sizes_and_the_times_are_gasho_web_s() {
    assert_eq!(centre_size(1200., 800.), 200.);
    assert_eq!(centre_size(390., 844.), 140.);
    assert_eq!(edge_distance(1200., 200.), 500.);
    assert_eq!(edge_distance(100., 200.), 0.);
    for (spread, seconds) in [(0., 0.08), (0.5, 0.14), (1., 0.2), (2., 0.2)] {
        assert!(near(clap_time(spread).as_secs_f32(), seconds), "{spread}");
    }
    for (spread, shift) in [(0., 2.), (0.5, 5.), (1., 8.)] {
        assert!(near(shake_shift(spread, 200.), shift), "{spread}");
    }
}

#[test]
fn the_hands_tremble_within_bounds_and_not_where_motion_is_reduced() {
    let (mut egg, now) = ready();
    assert_eq!(egg.shake(now, 200.), [[0.; 2]; 2], "only while they are held");
    egg.press(Holder::Pointer, now);
    let mut seen = Vec::new();
    for n in 1..100 {
        let at = now + SHAKE * n;
        let most = shake_shift(egg.spread(at), 200.);
        let shake = egg.shake(at, 200.);
        assert!(shake.iter().flatten().all(|shift| shift.abs() <= most), "{n}");
        seen.push(shake);
    }
    seen.dedup();
    assert!(seen.len() > 90, "another each time");

    let mut still = Egg::new(now, true);
    still.tick(now + DIM);
    assert!(still.press(Holder::Pointer, now + DIM));
    assert_eq!(still.shake(now + DIM + ms(1000), 200.), [[0.; 2]; 2]);
}

#[test]
fn with_reduced_motion_the_hands_fade_in_where_they_are() {
    let start = Instant::now();
    let (moves, fades) = (Egg::new(start, false), Egg::new(start, true));
    assert_eq!((moves.flown(start), moves.shown(start)), (0., 1.));
    assert_eq!((fades.flown(start), fades.shown(start)), (1., 0.));
    assert!(near(fades.shown(start + DIM / 2), 0.5));
    assert!(near(moves.flown(start + FLIGHT / 2), 0.5));
}
