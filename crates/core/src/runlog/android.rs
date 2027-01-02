// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! [`super`] on Android: the app that holds this library is given the lines ([`crate::android_host::Host::log`],
//! docs/android-host.md).

use std::sync::Once;

use gasho_log::Level;

use crate::android_host;

pub(super) fn open() -> bool {
    // Once, however often Android starts the screens in the same process.
    static HOOK: Once = Once::new();
    HOOK.call_once(|| {
        let before = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            before(info);
            super::panicked(info);
        }));
    });
    true
}

pub(super) fn write(level: Level, from: &str, text: &str) {
    android_host::log(level.as_str(), from, &super::SECRETS.redact(text));
}
