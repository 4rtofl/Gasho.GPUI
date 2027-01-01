// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A sound played through ALSA, whose default device is also PipeWire's and PulseAudio's. Its library is loaded once a
//! sound is played, and not linked: Gasho starts on a computer that has none.

use std::ffi::{CStr, c_char, c_int, c_long, c_uint, c_ulong, c_void};
use std::mem::transmute;
use std::ptr::null_mut;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use gasho_gpui::i18n;

use super::super::playback::{Shared, lock};
use super::{BUSY, NO_DEVICE, not_played};

const LIBRARY: &CStr = c"libasound.so.2";
/// The id of what is said where there is none.
const NO_LIBRARY: &str = "viewer-sound-no-library";

/// `SND_PCM_STREAM_PLAYBACK`, `SND_PCM_NONBLOCK`, `SND_PCM_FORMAT_FLOAT_LE` and `SND_PCM_ACCESS_RW_INTERLEAVED` of
/// alsa-lib's `pcm.h`.
const STREAM_PLAYBACK: c_int = 0;
const NONBLOCK: c_int = 1;
const FORMAT_FLOAT_LE: c_int = 14;
const ACCESS_RW_INTERLEAVED: c_int = 3;
/// How much of the sound the device is asked to hold, in microseconds.
const LATENCY: c_uint = 80_000;

/// `snd_pcm_t *`.
pub(super) type Pcm = *mut c_void;
type Open = unsafe extern "C" fn(*mut Pcm, *const c_char, c_int, c_int) -> c_int;
type Nonblock = unsafe extern "C" fn(Pcm, c_int) -> c_int;
type SetParams = unsafe extern "C" fn(Pcm, c_int, c_int, c_uint, c_uint, c_int, c_uint) -> c_int;
type GetParams = unsafe extern "C" fn(Pcm, *mut c_ulong, *mut c_ulong) -> c_int;
type Write = unsafe extern "C" fn(Pcm, *const c_void, c_ulong) -> c_long;
type Recover = unsafe extern "C" fn(Pcm, c_int, c_int) -> c_int;
type End = unsafe extern "C" fn(Pcm) -> c_int;
type Said = unsafe extern "C" fn(c_int) -> *const c_char;

/// The functions of alsa-lib a sound is played with.
pub(super) struct Alsa {
    pub(super) open: Open,
    pub(super) nonblock: Nonblock,
    pub(super) set_params: SetParams,
    pub(super) get_params: GetParams,
    pub(super) write: Write,
    pub(super) recover: Recover,
    pub(super) drop: End,
    pub(super) close: End,
    pub(super) said: Said,
}

impl Alsa {
    pub(super) fn load(library: &CStr) -> Result<Self, String> {
        // SAFETY: the name is a C string. The library is never unloaded, so that what is found in it stays.
        let library = unsafe { libc::dlopen(library.as_ptr(), libc::RTLD_NOW) };
        if library.is_null() {
            return Err(i18n::text(NO_LIBRARY).into());
        }
        let find = |name: &CStr| {
            // SAFETY: the library is loaded, and the name is a C string.
            let found = unsafe { libc::dlsym(library, name.as_ptr()) };
            (!found.is_null())
                .then_some(found)
                .ok_or_else(|| i18n::text(NO_LIBRARY))
        };
        // SAFETY: each is the function of that name, whose type is the one alsa-lib's `pcm.h` and `error.h` give it.
        unsafe {
            Ok(Self {
                open: transmute::<*mut c_void, Open>(find(c"snd_pcm_open")?),
                nonblock: transmute::<*mut c_void, Nonblock>(find(c"snd_pcm_nonblock")?),
                set_params: transmute::<*mut c_void, SetParams>(find(c"snd_pcm_set_params")?),
                get_params: transmute::<*mut c_void, GetParams>(find(c"snd_pcm_get_params")?),
                write: transmute::<*mut c_void, Write>(find(c"snd_pcm_writei")?),
                recover: transmute::<*mut c_void, Recover>(find(c"snd_pcm_recover")?),
                drop: transmute::<*mut c_void, End>(find(c"snd_pcm_drop")?),
                close: transmute::<*mut c_void, End>(find(c"snd_pcm_close")?),
                said: transmute::<*mut c_void, Said>(find(c"snd_strerror")?),
            })
        }
    }

    fn why(&self, error: c_int) -> String {
        match -error {
            libc::ENOENT | libc::ENODEV | libc::ENXIO => i18n::text(NO_DEVICE).into(),
            libc::EBUSY => i18n::text(BUSY).into(),
            // SAFETY: it answers a C string for any number, which stays.
            _ => not_played(unsafe { CStr::from_ptr((self.said)(error)) }.to_string_lossy()),
        }
    }

    /// Plays `playback` until `stop` is set, or the device fails.
    pub(super) fn play(&self, playback: &Shared, stop: &AtomicBool) -> Result<(), String> {
        let mut pcm: Pcm = null_mut();
        // Without `NONBLOCK`, one that plays for one app at a time would be waited for until the other lets it go.
        // SAFETY: the name is a C string, and `pcm` has the room for what is opened.
        let opened = unsafe { (self.open)(&mut pcm, c"default".as_ptr(), STREAM_PLAYBACK, NONBLOCK) };
        if opened < 0 {
            return Err(self.why(opened));
        }
        let played = self.play_on(pcm, playback, stop);
        // SAFETY: the device is open, and is not used after.
        unsafe {
            (self.drop)(pcm);
            (self.close)(pcm);
        }
        played
    }

    /// Plays `playback` on `pcm`, which is open, until `stop` is set. What it writes waits for the device.
    fn play_on(&self, pcm: Pcm, playback: &Shared, stop: &AtomicBool) -> Result<(), String> {
        // SAFETY: the device is open.
        let failed = unsafe { (self.nonblock)(pcm, 0) };
        if failed < 0 {
            return Err(self.why(failed));
        }
        let mut rate = lock(playback).rate();
        // SAFETY: the device is open. It is let change the frames a second of a sound to its own.
        let set =
            |rate: u32| unsafe { (self.set_params)(pcm, FORMAT_FLOAT_LE, ACCESS_RW_INTERLEAVED, 2, rate, 1, LATENCY) };
        let mut failed = set(rate);
        if failed < 0 {
            rate = 48_000;
            failed = set(rate);
        }
        if failed < 0 {
            return Err(self.why(failed));
        }
        // The frames it holds at most, which are not always as many as it was asked to.
        let (mut held, mut period) = (0, 0);
        // SAFETY: the device is open and set, and there is the room for both.
        let failed = unsafe { (self.get_params)(pcm, &mut held, &mut period) };
        if failed < 0 {
            return Err(self.why(failed));
        }
        // 20ms at a time: the write waits until the device has room for them.
        let mut block = vec![0_f32; (rate as usize / 50 + 1) * 2];
        while !stop.load(Ordering::Relaxed) {
            lock(playback).fill(&mut block, 2, rate, held as usize);
            let mut left = &block[..];
            while !left.is_empty() && !stop.load(Ordering::Relaxed) {
                // SAFETY: the device is open, and there are as many frames of two samples in `left` as it is told.
                let written = unsafe { (self.write)(pcm, left.as_ptr().cast(), (left.len() / 2) as c_ulong) };
                if written >= 0 {
                    left = &left[(written as usize * 2).min(left.len())..];
                    continue;
                }
                // SAFETY: the device is open.
                let failed = unsafe { (self.recover)(pcm, written as c_int, 1) };
                if failed < 0 {
                    return Err(self.why(failed));
                }
            }
        }
        Ok(())
    }
}

/// Plays `playback` until `stop` is set, or the device fails.
pub(super) fn play(playback: &Shared, stop: &Arc<AtomicBool>) -> Result<(), String> {
    Alsa::load(LIBRARY)?.play(playback, stop)
}
