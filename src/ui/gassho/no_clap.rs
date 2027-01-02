// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The web and Android, where the app plays no sound (`ui/sound_output.rs`): nothing is heard as the hands meet.

use std::time::Duration;

use crate::ui::sound_output::Output;

pub(super) enum Clap {}

impl Clap {
    pub(super) fn read() -> Option<Self> {
        None
    }

    pub(super) fn length(&self) -> Duration {
        match *self {}
    }

    pub(super) fn play(&self) -> Output {
        match *self {}
    }
}
