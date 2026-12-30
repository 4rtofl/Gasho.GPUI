// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A sound played by CoreAudio on macOS and by WASAPI on Windows, through cpal.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Error, ErrorKind, OutputCallbackInfo};

use super::{Shared, Unplayed, lock};

/// How often it is looked at whether to stop.
const LOOK: Duration = Duration::from_millis(20);

fn why(error: Error) -> Unplayed {
    match error.kind() {
        ErrorKind::DeviceNotAvailable => Unplayed::NoDevice,
        ErrorKind::DeviceBusy => Unplayed::Busy,
        _ => Unplayed::Failed(error.to_string()),
    }
}

/// Plays `source` until `stop` is set, or the device fails.
pub(super) fn play(source: &Shared, stop: &Arc<AtomicBool>) -> Result<(), Unplayed> {
    let device = cpal::default_host().default_output_device().ok_or(Unplayed::NoDevice)?;
    // At the frames a second the device has already: on macOS cpal would set the device itself to others, for every app.
    let config = device.default_output_config().map_err(why)?.config();
    let (failed, failure) = mpsc::channel();
    let (playing, stopped) = (source.clone(), stop.clone());
    let stream = device
        .build_output_stream(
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
                if !matches!(
                    error.kind(),
                    ErrorKind::DeviceChanged | ErrorKind::RealtimeDenied | ErrorKind::Xrun
                ) {
                    let _ = failed.send(error);
                }
            },
            None,
        )
        .map_err(why)?;
    stream.play().map_err(why)?;
    while !stop.load(Ordering::Relaxed) {
        match failure.recv_timeout(LOOK) {
            Ok(error) => return Err(why(error)),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    Ok(())
}
