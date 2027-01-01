// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What plays a sound (`playback.rs`) on the device the OS plays sounds with, from a thread of its own: through ALSA on
//! Linux (`output/alsa.rs`), and cpal on macOS and Windows (`output/system.rs`).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use gasho_gpui::i18n;

use super::playback::{Shared, lock};

#[cfg(target_os = "linux")]
mod alsa;
#[cfg(target_os = "linux")]
use alsa::play;
#[cfg(not(target_os = "linux"))]
mod system;
#[cfg(not(target_os = "linux"))]
use system::play;
#[cfg(all(test, target_os = "linux"))]
pub(super) mod tests;

/// The ids of what is said where there is no device, and of one another app keeps for itself.
const NO_DEVICE: &str = "viewer-sound-no-device";
const BUSY: &str = "viewer-sound-device-busy";

/// Why a device there is does not play, as it says it.
fn not_played(why: impl std::fmt::Display) -> String {
    i18n::text_with("viewer-sound-device-failed", [("error", why.to_string().into())])
}

#[cfg(test)]
type Device = fn(Shared, Arc<AtomicBool>) -> Result<(), String>;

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
    /// Plays `playback`, which is told why when it cannot be.
    pub(super) fn open(playback: Shared) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = stop.clone();
        #[cfg(test)]
        if let Some(device) = DEVICE.get() {
            if let Err(why) = device(playback.clone(), stopped) {
                lock(&playback).fail(why);
            }
            return Self { stop };
        }
        std::thread::spawn(move || {
            // One that is stopped has another in its place, which goes on.
            if let Err(why) = play(&playback, &stopped)
                && !stopped.load(Ordering::Relaxed)
            {
                lock(&playback).fail(why);
            }
        });
        Self { stop }
    }

    /// Has `playback` go on as a device would, and plays none of it: a video goes by it with no sound, or no device.
    pub(super) fn silent(playback: Shared) -> Self {
        /// The frames a second taken of it, and how often.
        const RATE: u32 = 1000;
        const EVERY: Duration = Duration::from_millis(5);
        const LONGEST: Duration = Duration::from_secs(1);
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = stop.clone();
        #[cfg(test)]
        if let Some(device) = DEVICE.get() {
            // It has the time go by for this too, where it plays nothing.
            let _ = device(playback, stopped);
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
                lock(&playback).fill(&mut out, 1, RATE, 0);
            }
        });
        Self { stop }
    }
}
