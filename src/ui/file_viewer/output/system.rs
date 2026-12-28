// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A sound played by CoreAudio on macOS and by WASAPI on Windows, through cpal.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, Error, ErrorKind, OutputCallbackInfo};
use gasho_gpui::i18n;

use super::super::playback::{Shared, lock};
use super::{BUSY, NO_DEVICE, not_played};

/// How often it is looked at whether to stop.
const LOOK: Duration = Duration::from_millis(20);
/// How often in a row, and how far apart, the sound goes on on the device that is the OS's now, once the one it was
/// played on is not: one that is taken away and another that comes may take a moment.
const TRIES: u32 = 10;
const AGAIN: Duration = Duration::from_millis(100);

fn why(error: Error) -> String {
    match error.kind() {
        ErrorKind::DeviceNotAvailable => i18n::text(NO_DEVICE).into(),
        ErrorKind::DeviceBusy => i18n::text(BUSY).into(),
        _ => not_played(error),
    }
}

/// Plays `playback` until `stop` is set, or the device fails.
pub(super) fn play(playback: &Shared, stop: &Arc<AtomicBool>) -> Result<(), String> {
    let mut tries = 0;
    loop {
        let opened = Instant::now();
        let error = match play_on_default(playback, stop) {
            Ok(None) => return Ok(()),
            Ok(Some(error)) => {
                if opened.elapsed() > AGAIN * TRIES {
                    tries = 0;
                }
                error
            }
            // It has played on none yet.
            Err(error) if tries == 0 => return Err(why(error)),
            Err(error) => error,
        };
        let gone = matches!(
            error.kind(),
            ErrorKind::DeviceNotAvailable | ErrorKind::StreamInvalidated
        );
        if !gone || tries == TRIES || stop.load(Ordering::Relaxed) {
            return Err(why(error));
        }
        tries += 1;
        thread::sleep(AGAIN);
    }
}

/// The device that is the OS's now. Where macOS has none, cpal gives one that is none of its devices.
fn default_device() -> Option<Device> {
    (cpal::default_host().default_output_device()).filter(|device| device.id().is_ok())
}

/// Plays `playback` on the device that is the OS's now: until `stop` is set, or the device fails as is told. It is an
/// error when it does not play at all.
fn play_on_default(playback: &Shared, stop: &Arc<AtomicBool>) -> Result<Option<Error>, Error> {
    let device = default_device().ok_or(Error::new(ErrorKind::DeviceNotAvailable))?;
    // At the frames a second the device has already: on macOS cpal would set the device itself to others, for every app.
    let config = device.default_output_config()?.config();
    let (failed, failure) = mpsc::channel();
    let (playing, stopped) = (playback.clone(), stop.clone());
    let stream = device.build_output_stream(
        config,
        move |out: &mut [f32], info: &OutputCallbackInfo| {
            if stopped.load(Ordering::Relaxed) {
                out.fill(0.);
            } else {
                let when = info.timestamp();
                let wait = when.playback.duration_since(when.callback).as_secs_f64();
                let held = (wait * f64::from(config.sample_rate)).ceil() as usize;
                lock(&playing).fill(out, usize::from(config.channels), config.sample_rate, held);
            }
        },
        move |error: Error| {
            // It goes on after these.
            if !matches!(error.kind(), ErrorKind::RealtimeDenied | ErrorKind::Xrun) {
                let _ = failed.send(error);
            }
        },
        None,
    )?;
    stream.play()?;
    while !stop.load(Ordering::Relaxed) {
        match failure.recv_timeout(LOOK) {
            // On macOS alone: it goes on by itself on the device that is the OS's in place of its own, if there is one.
            Ok(error) if error.kind() == ErrorKind::DeviceChanged => {
                if default_device().is_none() {
                    return Ok(Some(Error::new(ErrorKind::DeviceNotAvailable)));
                }
            }
            Ok(error) => return Ok(Some(error)),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    Ok(None)
}
