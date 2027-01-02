// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! [`super`] on the web: the page is given the lines, where it takes them (docs/web-host.md).

use gasho_log::Level;
use web_sys::console;

use crate::web_host;

/// Whether the page takes the lines. Its panics are told by [`web_host::tell_panics`].
pub(super) fn open() -> bool {
    web_host::takes_log()
}

pub(super) fn write(level: Level, from: &str, text: &str) {
    web_host::log(level.as_str(), from, &super::SECRETS.redact(text));
}

/// Shows `record` on the page's console, as gpui_platform's own logger would, whose place [`super::Crates`] takes.
pub(super) fn show(record: &log::Record) {
    let text = format!("[{}] {}: {}", record.level(), record.target(), record.args()).into();
    match record.level() {
        log::Level::Error => console::error_1(&text),
        log::Level::Warn => console::warn_1(&text),
        log::Level::Info => console::info_1(&text),
        log::Level::Debug | log::Level::Trace => console::log_1(&text),
    }
}
