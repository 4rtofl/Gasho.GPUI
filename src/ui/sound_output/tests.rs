// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Condition 7 of 4rtofl/Gasho.GPUI#787, and condition 4 of 4rtofl/Gasho.GPUI#729, on Linux: where it has no library to
//! play a sound with, and with a device that is another app's, is taken away or stands still, which functions of the tests
//! stand in for alsa-lib's. The Viewer's own sound is played on one that stands still in `file_viewer/tests.rs`.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::ffi::{c_char, c_int, c_long, c_uint, c_ulong, c_void};
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::alsa::{Alsa, Pcm};
use super::{Shared, Source, Unplayed, lock};

/// `SND_PCM_NONBLOCK` of alsa-lib's `pcm.h`.
const NONBLOCK: c_int = 1;

/// The device of a test, and what was asked of it.
#[derive(Default)]
pub(in crate::ui) struct Device {
    is_busy: bool,
    /// How many frames it holds, whatever it is asked to.
    holds: c_ulong,
    /// How many waits say first that it has room as it takes nothing, as a plugin of alsa-lib's may.
    takes_nothing: usize,
    /// How many frames it has room for at each wait: 0 where that ended with none, and below that what failed.
    rooms: VecDeque<c_int>,
    /// Told once there are no more of `rooms`. A device without it never has room again.
    stop: Option<Arc<AtomicBool>>,
    /// What is done, once, while it is waited for after the last of `rooms`.
    meanwhile: Option<Box<dyn FnOnce()>>,
    room: usize,
    mode: Option<c_int>,
    /// How long each wait was let be, in milliseconds.
    pub(in crate::ui) waits: Vec<c_int>,
    waits_once_stopped: usize,
    /// How long was slept, a time each.
    slept: Vec<Duration>,
    heard: Vec<f32>,
    recovered: usize,
    pub(in crate::ui) ended: Vec<&'static str>,
}

impl Device {
    /// One that takes `first` frames, and then stands still: `meanwhile` is done as it is waited for.
    pub(in crate::ui) fn stands_still(first: c_int, meanwhile: Option<Box<dyn FnOnce()>>) -> Self {
        Self {
            rooms: [first].into(),
            meanwhile,
            ..Self::default()
        }
    }
}

thread_local! {
    static DEVICE: RefCell<Device> = RefCell::default();
}

unsafe extern "C" fn open(pcm: *mut Pcm, _: *const c_char, _: c_int, mode: c_int) -> c_int {
    // SAFETY: it is given the room for what is opened.
    unsafe { *pcm = null_mut() };
    DEVICE.with_borrow_mut(|device| {
        device.mode = Some(mode);
        if device.is_busy { -libc::EBUSY } else { 0 }
    })
}

unsafe extern "C" fn set_params(_: Pcm, _: c_int, _: c_int, _: c_uint, _: c_uint, _: c_int, _: c_uint) -> c_int {
    0
}

unsafe extern "C" fn get_params(_: Pcm, held: *mut c_ulong, _: *mut c_ulong) -> c_int {
    // SAFETY: it is given the room for how many it holds.
    unsafe { *held = DEVICE.with_borrow(|device| device.holds) };
    0
}

unsafe extern "C" fn wait(_: Pcm, timeout: c_int) -> c_int {
    let (ready, meanwhile) = DEVICE.with_borrow_mut(|device| {
        device.waits.push(timeout);
        let stopped = device.stop.as_ref().is_some_and(|stop| stop.load(Ordering::Relaxed));
        device.waits_once_stopped += usize::from(stopped);
        if device.takes_nothing > 0 {
            device.takes_nothing -= 1;
            device.room = 0;
            return (1, None);
        }
        let Some(room) = device.rooms.pop_front() else {
            if let Some(stop) = &device.stop {
                stop.store(true, Ordering::Relaxed);
            }
            return (0, device.meanwhile.take());
        };
        device.room = usize::try_from(room).unwrap_or(0);
        (room.min(1), None)
    });
    if let Some(meanwhile) = meanwhile {
        meanwhile();
    }
    ready
}

unsafe extern "C" fn write(_: Pcm, from: *const c_void, frames: c_ulong) -> c_long {
    DEVICE.with_borrow_mut(|device| {
        let taken = device.room.min(frames as usize);
        if taken == 0 {
            return -c_long::from(libc::EAGAIN);
        }
        device.room -= taken;
        // SAFETY: there are as many frames of two samples there as it is told.
        let from = unsafe { std::slice::from_raw_parts(from.cast::<f32>(), taken * 2) };
        device.heard.extend_from_slice(from);
        taken as c_long
    })
}

unsafe extern "C" fn recover(_: Pcm, error: c_int, _: c_int) -> c_int {
    if error != -libc::EPIPE {
        return error;
    }
    DEVICE.with_borrow_mut(|device| device.recovered += 1);
    0
}

unsafe extern "C" fn drop(_: Pcm) -> c_int {
    DEVICE.with_borrow_mut(|device| device.ended.push("drop"));
    0
}

unsafe extern "C" fn close(_: Pcm) -> c_int {
    DEVICE.with_borrow_mut(|device| device.ended.push("close"));
    0
}

unsafe extern "C" fn said(_: c_int) -> *const c_char {
    c"Device or resource busy".as_ptr()
}

fn sleep(time: Duration) {
    DEVICE.with_borrow_mut(|device| device.slept.push(time));
}

/// Each of its frames is one more than the one before. It keeps how many the device was said to hold each time.
#[derive(Default)]
struct Steps {
    next: f32,
    held: Vec<usize>,
}

impl Source for Steps {
    fn rate(&self) -> u32 {
        48_000
    }

    fn fill(&mut self, out: &mut [f32], channels: usize, _: u32, held: usize) {
        self.held.push(held);
        for frame in out.chunks_mut(channels) {
            frame.fill(self.next);
            self.next += 1.;
        }
    }

    fn fail(&mut self, _: Unplayed) {}
}

/// Plays on `device` until it stops that, or fails.
fn play(device: Device) -> (Result<(), Unplayed>, Device) {
    let (played, device, _) = play_steps(device);
    (played, device)
}

/// Plays `source` on `device` until `stop` is set, or that fails.
pub(in crate::ui) fn play_on(device: Device, source: &Shared, stop: &AtomicBool) -> (Result<(), Unplayed>, Device) {
    DEVICE.set(device);
    let alsa = Alsa {
        open,
        set_params,
        get_params,
        wait,
        write,
        recover,
        drop,
        close,
        said,
        sleep,
    };
    let played = alsa.play(source, stop);
    (played, DEVICE.take())
}

/// As [`play`], with how many frames the device was said to hold each time it was given more.
fn play_steps(device: Device) -> (Result<(), Unplayed>, Device, Vec<usize>) {
    let stop = device.stop.clone().unwrap_or_default();
    let steps = Arc::new(Mutex::new(Steps::default()));
    let source: Shared = steps.clone();
    let (played, device) = play_on(device, &source, &stop);
    let held = std::mem::take(&mut lock(&steps).held);
    (played, device, held)
}

// It may hold more than it is asked to, and what it holds is not played once it is let go.
#[test]
fn what_is_played_is_told_how_much_the_device_holds() {
    let (played, _, held) = play_steps(Device {
        holds: 24_000,
        rooms: [961, 961].into(),
        stop: Some(Arc::default()),
        ..Device::default()
    });
    assert_eq!(played, Ok(()));
    assert_eq!(held, [24_000; 3]);
}

#[test]
fn a_computer_without_the_library_that_plays_sounds_is_told_so() {
    let why = Alsa::load(c"libgasho-no-such-library.so.2").err();
    assert_eq!(why, Some(Unplayed::NoLibrary));
    let said = Unplayed::NoLibrary.text();
    assert!(said.contains("ライブラリ"), "{said}");
}

#[test]
fn a_device_another_app_has_is_not_waited_for_and_is_said_to_be_so() {
    let (played, device) = play(Device {
        is_busy: true,
        ..Device::default()
    });
    assert_eq!(device.mode, Some(NONBLOCK), "opened without a wait");
    assert_eq!(played, Err(Unplayed::Busy));
    assert!(device.ended.is_empty(), "there is none to close");
}

#[test]
fn a_sound_is_written_as_the_device_has_room_and_stopped_while_it_has_none() {
    let (played, device) = play(Device {
        takes_nothing: 2,
        // Less than what is written at a time, none, one that ran out of the sound, more, and none until it is stopped.
        rooms: [500, 0, 0, -libc::EPIPE, 700, 961].into(),
        stop: Some(Arc::default()),
        ..Device::default()
    });
    assert_eq!(played, Ok(()));
    assert_eq!(device.recovered, 1);
    let frames: Vec<f32> = device.heard.chunks(2).map(|frame| frame[0]).collect();
    let all: Vec<f32> = (0..500 + 461 + 961_u16).map(f32::from).collect();
    assert_eq!(frames, all, "each frame once, one after the other");
    assert!(
        device.waits.iter().all(|wait| (1..=100).contains(wait)),
        "{:?}",
        device.waits
    );
    assert_eq!(device.waits_once_stopped, 0);
    assert_eq!(device.slept.len(), 2, "only where it said it had room and took nothing");
    assert_eq!(
        device.ended,
        ["drop", "close"],
        "let go, with the rest of it not waited for"
    );
}

#[test]
fn a_device_that_stands_still_or_is_taken_away_is_said_to_be_so_and_let_go() {
    let (played, device) = play(Device {
        rooms: [961].into(),
        ..Device::default()
    });
    assert_eq!(played, Err(Unplayed::NoAnswer));
    // A device of PulseAudio's may have no room for two seconds as it starts.
    let waited: c_int = device.waits.iter().sum();
    assert!((3_000..=10_000).contains(&waited), "{waited}");
    assert_eq!(device.ended, ["drop", "close"]);

    let (played, device) = play(Device {
        rooms: [961, -libc::ENODEV].into(),
        ..Device::default()
    });
    assert_eq!(played, Err(Unplayed::NoDevice));
    assert_eq!(device.ended, ["drop", "close"]);
}

#[test]
fn a_device_that_says_it_has_room_and_takes_nothing_is_not_asked_without_a_rest_and_is_let_go() {
    let (played, device) = play(Device {
        takes_nothing: 100_000,
        ..Device::default()
    });
    assert_eq!(played, Err(Unplayed::NoAnswer));
    let rests = Duration::from_millis(1)..=Duration::from_millis(100);
    assert!(device.slept.iter().all(|time| rests.contains(time)));
    let slept: Duration = device.slept.iter().sum();
    assert!((3..=10).contains(&slept.as_secs()), "{slept:?}");
    assert!(device.waits.len() <= device.slept.len() + 1, "a rest after each");
    assert!(device.heard.is_empty());
    assert_eq!(device.ended, ["drop", "close"]);
}
