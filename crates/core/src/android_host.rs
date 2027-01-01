// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The app of Android that holds this library (the shell), which does what only an app of Android can: it names the
//! phone, keeps the settings, and shows the notifications and the badge. It gives its [`Host`] with [`set`] before it
//! starts the screens (`gasho_gpui::app::run`, src/app.rs); docs/android-host.md is what the two agreed on. The library knows neither
//! gpui-mobile nor JNI.
//!
//! Built on the other platforms for its tests alone.

use std::cell::Cell;
use std::pin::Pin;
use std::sync::{Arc, PoisonError, RwLock};

use crate::i18n;
use crate::notify::Notice;

#[cfg(test)]
mod tests;

/// The person's answer to whether the notifications are allowed: why not, once they are not.
pub type Allowed = Pin<Box<dyn Future<Output = Result<(), String>> + Send>>;

/// Called with the id of each notification pressed ([`Notice::id`]).
pub type Opened = Box<dyn Fn(String) + Send + Sync>;

/// What the shell does for the app. Every method is called off Android's main thread, most of them on the thread the
/// screens run on, which waits for all but [`Self::allow_notifications`].
///
/// Each error is why it could not be done, as a text the person reads.
pub trait Host: Send + Sync {
    /// The phone's name, which gasho-hub lists the device by until it is renamed ("Pixel 11").
    fn device_name(&self) -> String;

    /// The JSON given to [`Self::save_config`] last, `None` before the first. It holds the device's token.
    fn config(&self) -> Result<Option<String>, String>;

    /// Keeps `json`, where no other app reads it: kept once this returns, or what was kept before is still there.
    fn save_config(&self, json: &str) -> Result<(), String>;

    /// Asks the person to allow the notifications, and answers without asking where that is settled already.
    fn allow_notifications(&self) -> Allowed;

    /// Shows `notice`, in the place of the last one of its [`Notice::tag`].
    fn notify(&self, notice: &Notice) -> Result<(), String>;

    /// Has `opened` called as a notification is pressed, from any thread, in the place of the one given before: at once
    /// with one pressed before the app started.
    fn on_notification_opened(&self, opened: Opened);

    /// How many sessions wait for a confirmation, on the app's icon: none for 0.
    fn set_badge(&self, count: usize) -> Result<(), String>;

    /// Keeps a line of the app's log ([`crate::runlog`]), which has no secrets: of the `level` "error", "warn", "info" or
    /// "debug", said by the part `from` of the app. Called on any thread, one that panicked too: it neither waits nor
    /// panics. What it tells by the crate `log` meanwhile is not given to it. Nothing is kept unless the shell does.
    fn log(&self, level: &str, from: &str, text: &str) {
        let _ = (level, from, text);
    }
}

static HOST: RwLock<Option<Arc<dyn Host>>> = RwLock::new(None);

/// Gives the app its host, before the screens start. One given later takes its place: Android may start the screens
/// anew in the same process, with another activity.
pub fn set(host: impl Host + 'static) {
    *HOST.write().unwrap_or_else(PoisonError::into_inner) = Some(Arc::new(host));
}

fn host() -> Result<Arc<dyn Host>, String> {
    HOST.read()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
        .ok_or_else(|| i18n::text("app-shell-no-host").into())
}

pub fn device_name() -> Option<String> {
    host().ok().map(|host| host.device_name())
}

/// The settings the shell keeps, as they were saved last.
pub fn config() -> Result<Option<String>, String> {
    host()?.config()
}

pub fn save_config(json: &str) -> Result<(), String> {
    host()?.save_config(json)
}

pub fn allow_notifications() -> Allowed {
    match host() {
        Ok(host) => host.allow_notifications(),
        Err(why) => Box::pin(std::future::ready(Err(why))),
    }
}

pub fn notify(notice: &Notice) -> Result<(), String> {
    host()?.notify(notice)
}

/// Has `opened` called with the id of each notification pressed, for as long as the screens run.
pub fn on_notification_opened(opened: impl Fn(String) + Send + Sync + 'static) {
    if let Ok(host) = host() {
        host.on_notification_opened(Box::new(opened));
    }
}

pub fn set_badge(count: usize) -> Result<(), String> {
    host()?.set_badge(count)
}

/// Gives the shell a line of the app's log ([`crate::runlog`]).
pub fn log(level: &str, from: &str, text: &str) {
    thread_local! {
        /// Whether this thread is giving the host a line: what is told of as it takes one would come back here.
        static GIVING: Cell<bool> = const { Cell::new(false) };
    }
    if GIVING.replace(true) {
        return;
    }
    if let Ok(host) = host() {
        host.log(level, from, text);
    }
    GIVING.set(false);
}
