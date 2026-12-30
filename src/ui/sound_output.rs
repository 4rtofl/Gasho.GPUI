// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What plays a sound ([`Source`]) on the device the OS plays sounds with, from a thread of its own: through ALSA on
//! Linux (`sound_output/alsa.rs`), and cpal on macOS and Windows (`sound_output/system.rs`). On the web, which has one
//! thread, nothing plays it: it is as on a computer without a device. Gasho Canary's alone.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

#[cfg(target_os = "linux")]
mod alsa;
#[cfg(target_os = "linux")]
use alsa::play;
#[cfg(not(any(target_os = "linux", target_family = "wasm")))]
mod system;
#[cfg(not(any(target_os = "linux", target_family = "wasm")))]
use system::play;
#[cfg(all(test, target_os = "linux"))]
mod tests;

/// How long before it is heard a sound is asked for at most, in seconds: what the device holds of it.
pub(super) const AHEAD: f64 = if cfg!(target_os = "linux") { 0.1 } else { 0.03 };

/// Why a sound is not played: by its kind, as the language changes while the app runs.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Unplayed {
    NoDevice,
    /// Another app has the device for itself.
    Busy,
    /// Linux has none of ALSA's library.
    NoLibrary,
    /// The device is open, and takes nothing.
    NoAnswer,
    /// As the device says it.
    Failed(String),
}

/// A sound to be played, which the window and the thread that plays it share.
pub(super) trait Source: Send {
    /// The frames a second it is made of: a device that can have as many does.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    fn rate(&self) -> u32;
    /// Fills `out` with what a device of so many `channels` and of `rate` frames a second plays next.
    #[cfg_attr(target_family = "wasm", allow(dead_code))]
    fn fill(&mut self, out: &mut [f32], channels: usize, rate: u32);
    /// It is played no more, for `why`.
    fn fail(&mut self, why: Unplayed);
}

pub(super) type Shared = Arc<Mutex<dyn Source>>;

pub(super) fn lock<T: ?Sized>(source: &Mutex<T>) -> MutexGuard<'_, T> {
    source.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
type Device = fn(Shared, Arc<AtomicBool>) -> Result<(), Unplayed>;

#[cfg(test)]
thread_local! {
    /// What plays the sounds of a test in place of a device, or why nothing does.
    pub(super) static DEVICE: std::cell::Cell<Option<Device>> = const { std::cell::Cell::new(None) };
}

/// A sound being played, until this is dropped.
pub(super) struct Output {
    stop: Arc<AtomicBool>,
}

impl Drop for Output {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl Output {
    /// Plays `source`, which is told why when it cannot be.
    pub(super) fn open(source: Shared) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        #[cfg(test)]
        if let Some(device) = DEVICE.get() {
            if let Err(why) = device(source.clone(), stop.clone()) {
                lock(&source).fail(why);
            }
            return Self { stop };
        }
        #[cfg(target_family = "wasm")]
        lock(&source).fail(Unplayed::NoDevice);
        #[cfg(not(target_family = "wasm"))]
        {
            let stopped = stop.clone();
            std::thread::spawn(move || {
                // One that is stopped has another in its place, which goes on.
                if let Err(why) = play(&source, &stopped)
                    && !stopped.load(Ordering::Relaxed)
                {
                    lock(&source).fail(why);
                }
            });
        }
        Self { stop }
    }
}
