// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The bands of a picture where there is one thread alone, as on the web, which can start no other (docs/web-host.md).
//! That their picture is the one several threads draw is tried in `tests/suite/reply_visual_scene.rs`.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use super::*;

#[test]
fn with_one_thread_the_bands_are_drawn_on_it_in_turn() {
    let here = thread::current().id();
    let next = AtomicUsize::new(0);
    let in_turn = |band: usize| thread::current().id() == here && next.fetch_add(1, Ordering::Relaxed) == band;
    assert!(each(1, 0..5, in_turn));
    assert_eq!(next.load(Ordering::Relaxed), 5);
    assert!(each(3, 0..5, |_| thread::current().id() != here), "each on its own");
}

#[test]
fn bands_are_drawn_once_each_of_them_is() {
    for threads in [1, 4] {
        assert!(!each(threads, 0..5, |band| band != 2), "{threads}");
        assert!(each(threads, 0..0, |_: usize| false), "{threads}");
    }
}
