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
use std::time::Duration;

use super::{Shared, Unplayed, lock};

const LIBRARY: &CStr = c"libasound.so.2";

/// `SND_PCM_STREAM_PLAYBACK`, `SND_PCM_NONBLOCK`, `SND_PCM_FORMAT_FLOAT_LE` and `SND_PCM_ACCESS_RW_INTERLEAVED` of
/// alsa-lib's `pcm.h`.
const STREAM_PLAYBACK: c_int = 0;
const NONBLOCK: c_int = 1;
const FORMAT_FLOAT_LE: c_int = 14;
const ACCESS_RW_INTERLEAVED: c_int = 3;
/// How much of the sound the device is asked to hold, in microseconds.
const LATENCY: c_uint = 80_000;
/// How long the device is waited for to have room before it is looked at whether to stop, in milliseconds…
const LOOK: c_int = 20;
/// …and how long in all before it is taken to stand still: one of PulseAudio's may take two seconds as it starts.
const STILL: c_int = 5_000;

/// `snd_pcm_t *`.
pub(super) type Pcm = *mut c_void;
type Open = unsafe extern "C" fn(*mut Pcm, *const c_char, c_int, c_int) -> c_int;
type SetParams = unsafe extern "C" fn(Pcm, c_int, c_int, c_uint, c_uint, c_int, c_uint) -> c_int;
type GetParams = unsafe extern "C" fn(Pcm, *mut c_ulong, *mut c_ulong) -> c_int;
type Wait = unsafe extern "C" fn(Pcm, c_int) -> c_int;
type Write = unsafe extern "C" fn(Pcm, *const c_void, c_ulong) -> c_long;
type Recover = unsafe extern "C" fn(Pcm, c_int, c_int) -> c_int;
type End = unsafe extern "C" fn(Pcm) -> c_int;
type Said = unsafe extern "C" fn(c_int) -> *const c_char;

/// The functions of alsa-lib a sound is played with, and what sleeps between them.
pub(super) struct Alsa {
    pub(super) open: Open,
    pub(super) set_params: SetParams,
    pub(super) get_params: GetParams,
    pub(super) wait: Wait,
    pub(super) write: Write,
    pub(super) recover: Recover,
    pub(super) drop: End,
    pub(super) close: End,
    pub(super) said: Said,
    pub(super) sleep: fn(Duration),
}

impl Alsa {
    pub(super) fn load(library: &CStr) -> Result<Self, Unplayed> {
        // SAFETY: the name is a C string. The library is never unloaded, so that what is found in it stays.
        let library = unsafe { libc::dlopen(library.as_ptr(), libc::RTLD_NOW) };
        if library.is_null() {
            return Err(Unplayed::NoLibrary);
        }
        let find = |name: &CStr| {
            // SAFETY: the library is loaded, and the name is a C string.
            let found = unsafe { libc::dlsym(library, name.as_ptr()) };
            (!found.is_null()).then_some(found).ok_or(Unplayed::NoLibrary)
        };
        // SAFETY: each is the function of that name, whose type is the one alsa-lib's `pcm.h` and `error.h` give it.
        unsafe {
            Ok(Self {
                open: transmute::<*mut c_void, Open>(find(c"snd_pcm_open")?),
                set_params: transmute::<*mut c_void, SetParams>(find(c"snd_pcm_set_params")?),
                get_params: transmute::<*mut c_void, GetParams>(find(c"snd_pcm_get_params")?),
                wait: transmute::<*mut c_void, Wait>(find(c"snd_pcm_wait")?),
                write: transmute::<*mut c_void, Write>(find(c"snd_pcm_writei")?),
                recover: transmute::<*mut c_void, Recover>(find(c"snd_pcm_recover")?),
                drop: transmute::<*mut c_void, End>(find(c"snd_pcm_drop")?),
                close: transmute::<*mut c_void, End>(find(c"snd_pcm_close")?),
                said: transmute::<*mut c_void, Said>(find(c"snd_strerror")?),
                sleep: std::thread::sleep,
            })
        }
    }

    fn why(&self, error: c_int) -> Unplayed {
        match -error {
            libc::ENOENT | libc::ENODEV | libc::ENXIO => Unplayed::NoDevice,
            libc::EBUSY => Unplayed::Busy,
            // SAFETY: it answers a C string for any number, which stays.
            _ => Unplayed::Failed(
                unsafe { CStr::from_ptr((self.said)(error)) }
                    .to_string_lossy()
                    .into_owned(),
            ),
        }
    }

    /// Plays `source` until `stop` is set, or the device fails.
    pub(super) fn play(&self, source: &Shared, stop: &AtomicBool) -> Result<(), Unplayed> {
        let mut pcm: Pcm = null_mut();
        // Without `NONBLOCK`, a device another app has would be waited for, with nothing said of it.
        // SAFETY: the name is a C string, and `pcm` has the room for what is opened.
        let opened = unsafe { (self.open)(&mut pcm, c"default".as_ptr(), STREAM_PLAYBACK, NONBLOCK) };
        if opened < 0 {
            return Err(self.why(opened));
        }
        let played = self.play_on(pcm, source, stop);
        // SAFETY: the device is open, and is not used after.
        unsafe {
            (self.drop)(pcm);
            (self.close)(pcm);
        }
        played
    }

    /// Plays `source` on `pcm`, which is open, until `stop` is set.
    fn play_on(&self, pcm: Pcm, source: &Shared, stop: &AtomicBool) -> Result<(), Unplayed> {
        let mut rate = lock(source).rate();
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
        // 20ms at a time, each once the device has room. A write does not wait for that itself: it would not hear `stop`.
        let mut block = vec![0_f32; (rate as usize / 50 + 1) * 2];
        let mut still = 0;
        while !stop.load(Ordering::Relaxed) {
            lock(source).fill(&mut block, 2, rate, held as usize);
            let mut left = &block[..];
            while !left.is_empty() && !stop.load(Ordering::Relaxed) {
                // SAFETY: the device is open.
                let ready = unsafe { (self.wait)(pcm, LOOK) };
                let written = if ready > 0 {
                    // SAFETY: the device is open, and there are as many frames of two samples in `left` as it is told.
                    unsafe { (self.write)(pcm, left.as_ptr().cast(), (left.len() / 2) as c_ulong) }
                } else {
                    c_long::from(ready)
                };
                if written > 0 {
                    still = 0;
                    left = &left[(written as usize * 2).min(left.len())..];
                    continue;
                }
                if written == 0 || written == -c_long::from(libc::EAGAIN) {
                    // A plugin's may say it has room, and take nothing: the wait was none, then.
                    if ready != 0 {
                        (self.sleep)(Duration::from_millis(LOOK as u64));
                    }
                    still += LOOK;
                    if still >= STILL {
                        return Err(Unplayed::NoAnswer);
                    }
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

/// Plays `source` until `stop` is set, or the device fails.
pub(super) fn play(source: &Shared, stop: &Arc<AtomicBool>) -> Result<(), Unplayed> {
    Alsa::load(LIBRARY)?.play(source, stop)
}
