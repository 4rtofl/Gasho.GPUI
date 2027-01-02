// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! [`super`] on Android: the app that holds this library shows the notifications ([`crate::android_host`],
//! docs/android-host.md).

use super::{Clicked, Notice};

/// Has the shell show the notifications.
pub struct Desktop {
    told: Box<dyn Fn(Result<(), String>)>,
}

impl Desktop {
    /// `told` is called with what became of each: that it was shown, or why the shell did not.
    pub fn start(told: impl Fn(Result<(), String>) + Clone + Send + 'static) -> Self {
        Self { told: Box::new(told) }
    }

    /// Shows `notice`. The shell says by its id that it was pressed, even once the app started anew
    /// ([`crate::android_host::on_notification_opened`]): `clicked` is let go of.
    pub fn show(&self, notice: Notice, _clicked: Clicked) {
        (self.told)(crate::android_host::notify(&notice));
    }
}
