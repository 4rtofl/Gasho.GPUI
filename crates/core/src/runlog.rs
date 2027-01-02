// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The log of what happens as the app runs (4rtofl/Gasho.Epic#2232, docs/run-log.md): its start and its end, why the
//! connection to gasho-hub was lost, a panic, and the warnings of the crates it is built on. Gasho Canary's alone: Gasho
//! has `runlog/none.rs` in its place, which writes nothing.
//!
//! On a computer the lines go to files (`runlog/files.rs`), which the crate gasho-log writes. A page (`runlog/page.rs`)
//! and the app of Android (`runlog/android.rs`) are given them, without the secrets, where they take them.
//!
//! What a person wrote or was answered is never passed to it: no rule could tell it from the rest.

use std::sync::{LazyLock, Mutex, PoisonError};

pub use gasho_log::Level;
use gasho_log::{Redactor, without_quoted};

use crate::edition::APP_ID;
use crate::ws::Event;

// Where the lines go.
#[cfg(target_os = "android")]
#[path = "runlog/android.rs"]
mod kept;
#[cfg(not(any(target_family = "wasm", target_os = "android")))]
#[path = "runlog/files.rs"]
mod kept;
#[cfg(target_family = "wasm")]
#[path = "runlog/page.rs"]
mod kept;
#[cfg(not(any(target_family = "wasm", target_os = "android")))]
pub use kept::{DIR_VAR, folder, options};

const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Hides the secrets this app knows, wherever the lines go.
static SECRETS: LazyLock<Redactor> = LazyLock::new(Redactor::new);

/// Begins the log, as the app opens: not in the processes that only say or read something, whose standard output is read
/// by who started them. Where there is nowhere to write, nothing is.
pub fn start() {
    if !kept::open() {
        return;
    }
    // Another's stays: the app of Android has its own, which calls [`forward`].
    if log::set_logger(&Crates).is_ok() {
        log::set_max_level(log::LevelFilter::Warn);
    }
    write(
        Level::Info,
        "start",
        &format!("{APP_ID} {VERSION} started ({})", place()),
    );
}

/// Which process it is, and of what: a page has no number of it.
#[cfg(not(target_family = "wasm"))]
fn place() -> String {
    use std::env::consts::{ARCH, OS};
    format!("pid {}, {OS}-{ARCH}", std::process::id())
}

#[cfg(target_family = "wasm")]
fn place() -> &'static str {
    "web"
}

/// The app ends, as it was told to.
pub fn stopped() {
    write(Level::Info, "stop", &format!("{APP_ID} {VERSION} stopped"));
}

/// Hides `secret` from here on, wherever a line has it.
pub fn hide(secret: &str) {
    SECRETS.add_secret(secret);
}

/// Writes a line, if the log has begun. `from` is the part of the app that says it.
pub fn write(level: Level, from: &str, text: &str) {
    kept::write(level, from, text);
}

/// Why the connection to gasho-hub is gone, as it was told last, until it is back.
static LOST: Mutex<Option<String>> = Mutex::new(None);

/// Writes what `event` says of the connection to gasho-hub. Why it is gone is [`lost`]'s.
pub fn link(event: &Event) {
    match event {
        Event::Connected => {
            *LOST.lock().unwrap_or_else(PoisonError::into_inner) = None;
            write(Level::Info, "hub", "connected");
        }
        Event::Protocol(Some(mismatch)) => write(Level::Warn, "hub", &mismatch.to_string()),
        // Of what came, nothing: it may be a conversation's.
        _ => {}
    }
}

/// Writes why the connection to gasho-hub is gone: once, while it is tried again. `why` has nothing that gasho-hub wrote.
pub fn lost(why: &str) {
    let before = (LOST.lock().unwrap_or_else(PoisonError::into_inner)).replace(why.to_owned());
    // No longer locked: a page or the app of Android is called with the line.
    if before.as_deref() != Some(why) {
        write(Level::Warn, "hub", &format!("disconnected: {why}"));
    }
}

/// Writes where and why the app panicked, for the hook of a page and of Android: on a computer gasho-log has its own.
/// The text that std quotes where it could not be cut is left out, as there: it may be a conversation's.
pub fn panicked(info: &std::panic::PanicHookInfo) {
    let place = info.location().map_or_else(|| "?".into(), ToString::to_string);
    let payload = info.payload();
    let why = payload.downcast_ref::<&str>().copied();
    let why = why.or_else(|| payload.downcast_ref::<String>().map(String::as_str));
    let why = without_quoted(why.unwrap_or("?"));
    write(Level::Error, "panic", &format!("panicked at {place}: {why}"));
}

/// Writes what a crate told by the crate `log`, if it is a warning or an error: what is less may hold anything. So may
/// the values in one of another crate, as of a file or a URL it reads: only where it was told is kept of that.
pub fn forward(record: &log::Record) {
    let level = match record.level() {
        log::Level::Error => Level::Error,
        log::Level::Warn => Level::Warn,
        _ => return,
    };
    let text = match record.args().as_str() {
        None if !record.target().starts_with("gasho_gpui") => {
            format!("at {}:{}", record.file().unwrap_or("?"), record.line().unwrap_or(0))
        }
        _ => record.args().to_string(),
    };
    write(level, record.target(), &text);
}

/// What the crates tell by the crate `log`, gpui among them.
struct Crates;

impl log::Log for Crates {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        // A page's console shows the rest, as without this.
        cfg!(target_family = "wasm") || metadata.level() <= log::Level::Warn
    }

    fn log(&self, record: &log::Record) {
        #[cfg(target_family = "wasm")]
        kept::show(record);
        forward(record);
    }

    fn flush(&self) {}
}
