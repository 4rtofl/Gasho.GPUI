// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Condition 7 of 4rtofl/Gasho.GPUI#787 where Linux has no library to play a sound with.

use super::alsa::Alsa;

#[test]
fn a_computer_without_the_library_that_plays_sounds_is_told_so() {
    let why = Alsa::load(c"libgasho-no-such-library.so.2").err().unwrap();
    assert!(why.contains("ライブラリ"), "{why}");
}
