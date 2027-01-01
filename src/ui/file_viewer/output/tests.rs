// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Condition 4 of 4rtofl/Gasho.GPUI#729 where Linux has no library to play a sound with, and the device that stands
//! still of 4rtofl/Gasho.GPUI#1244, which the window's tests (`file_viewer/tests.rs`) play on.

use std::ffi::{c_int, c_long, c_ulong, c_void};
use std::sync::atomic::AtomicBool;

use super::super::playback::Shared;
use super::alsa::{Alsa, Pcm};
use crate::ui::sound_output::tests::{
    DEVICE, Device, close, drop, get_params, open, recover, said, set_params, wait, write,
};

unsafe extern "C" fn nonblock(_: Pcm, _: c_int) -> c_int {
    0
}

/// As alsa-lib's, it waits by itself for as long as the device has no room: where that would be without end, the device
/// is given up for the test to end.
unsafe extern "C" fn write_and_wait(pcm: Pcm, from: *const c_void, frames: c_ulong) -> c_long {
    // SAFETY: the functions of the tests take any device, and there are as many frames as it is told.
    unsafe {
        match wait(pcm, -1) {
            0 => -c_long::from(libc::ETIMEDOUT),
            1 => write(pcm, from, frames),
            failed => c_long::from(failed),
        }
    }
}

/// Plays `playback` on `device` until `stop` is set, or that fails.
pub(in crate::ui::file_viewer) fn play_on(
    device: Device,
    playback: &Shared,
    stop: &AtomicBool,
) -> (Result<(), String>, Device) {
    DEVICE.set(device);
    let alsa = Alsa {
        open,
        nonblock,
        set_params,
        get_params,
        write: write_and_wait,
        recover,
        drop,
        close,
        said,
    };
    let played = alsa.play(playback, stop);
    (played, DEVICE.take())
}

#[test]
fn a_computer_without_the_library_that_plays_sounds_is_told_so() {
    let why = Alsa::load(c"libgasho-no-such-library.so.2").err().unwrap();
    assert!(why.contains("ライブラリ"), "{why}");
}
