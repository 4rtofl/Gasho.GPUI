// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What plays a sound (`playback.rs`) on the device the OS plays sounds with, from a thread of its own: through ALSA on
//! Linux (`output/alsa.rs`), and cpal on macOS and Windows (`output/system.rs`).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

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
mod tests;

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
}
