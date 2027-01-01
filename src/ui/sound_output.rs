// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What plays a sound ([`Source`]), a card's (`g2rusl/player.rs`) or the Viewer's (`file_viewer/playback.rs`), on the
//! device the OS plays sounds with, from a thread of its own: through ALSA on Linux (`sound_output/alsa.rs`), and cpal on
//! macOS and Windows (`sound_output/system.rs`). On the web, which has one thread, and on Android, whose own player is not
//! asked yet, nothing plays it: it is as on a computer without a device. Gasho Canary's alone.

use std::any::Any;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
#[cfg(not(any(target_family = "wasm", target_os = "android")))]
use std::time::{Duration, Instant};

use gasho_gpui::i18n;

#[cfg(target_os = "linux")]
mod alsa;
#[cfg(target_os = "linux")]
use alsa::play;
#[cfg(not(any(target_os = "linux", target_os = "android", target_family = "wasm")))]
mod system;
#[cfg(not(any(target_os = "linux", target_os = "android", target_family = "wasm")))]
use system::play;
#[cfg(all(test, target_os = "linux"))]
pub(super) mod tests;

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

impl Unplayed {
    /// A sentence that says it, in the language in use.
    pub(super) fn text(&self) -> String {
        match self {
            Self::NoDevice => i18n::text("viewer-sound-no-device"),
            Self::Busy => i18n::text("viewer-sound-device-busy"),
            Self::NoLibrary => i18n::text("viewer-sound-no-library"),
            Self::NoAnswer => i18n::text("g2rusl-sound-no-answer"),
            Self::Failed(error) => {
                return i18n::text_with("viewer-sound-device-failed", [("error", error.clone().into())]);
            }
        }
        .into_owned()
    }
}

/// A sound to be played, which the window and the thread that plays it share. It is `Any` for a test to look at the sound
/// its device was given.
pub(super) trait Source: Any + Send {
    /// The frames a second it is made of: a device that can have as many does.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    fn rate(&self) -> u32;
    /// Fills `out` with what a device of so many `channels` and of `rate` frames a second plays next, after the `held`
    /// frames it was given and has yet to play. A device that is let go plays no more of what it holds.
    #[cfg_attr(any(target_family = "wasm", target_os = "android"), allow(dead_code))]
    fn fill(&mut self, out: &mut [f32], channels: usize, rate: u32, held: usize);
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
        #[cfg(any(target_family = "wasm", target_os = "android"))]
        lock(&source).fail(Unplayed::NoDevice);
        #[cfg(not(any(target_family = "wasm", target_os = "android")))]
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

    /// Has `source` go on as a device would, and plays none of it: a video of the Viewer goes by it with no sound, or no
    /// device.
    #[cfg(not(any(target_family = "wasm", target_os = "android")))]
    pub(super) fn silent(source: Shared) -> Self {
        /// The frames a second taken of it, and how often.
        const RATE: u32 = 1000;
        const EVERY: Duration = Duration::from_millis(5);
        const LONGEST: Duration = Duration::from_secs(1);
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = stop.clone();
        #[cfg(test)]
        if let Some(device) = DEVICE.get() {
            // It has the time go by for this too, where it plays nothing.
            let _ = device(source, stopped);
            return Self { stop };
        }
        std::thread::spawn(move || {
            let mut last = Instant::now();
            let mut due = 0_f64;
            let mut out = Vec::new();
            while !stopped.load(Ordering::Relaxed) {
                std::thread::sleep(EVERY);
                // As many as the time that went by has, however long it slept, but none for the time the computer did,
                // which the clock of Windows counts.
                let now = Instant::now();
                due += now.duration_since(last).min(LONGEST).as_secs_f64() * f64::from(RATE);
                last = now;
                out.resize(due as usize, 0.);
                due -= out.len() as f64;
                lock(&source).fill(&mut out, 1, RATE, 0);
            }
        });
        Self { stop }
    }
}
