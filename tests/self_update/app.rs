// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The app that tests/self_update.rs updates, and updates to: it takes the arguments the real one does, with the real
//! code, and instead of a window writes a line in `opened.log` beside itself. Which app it is, of which version, and
//! how it behaves is in [`MARK`], which the tests write over in a copy of the program.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::ExitCode;
use std::thread;
use std::time::{Duration, Instant};

use gasho_gpui::self_update::feed::Feed;
use gasho_gpui::self_update::place::Place;
use gasho_gpui::self_update::replace::Limits;
use gasho_gpui::self_update::{self, Command, How, IDENTIFY, Identity};

/// `<mark>|<app>|<version>|<behavior>|`, and spaces up to its length.
#[used]
static MARK: [u8; 96] =
    *b"GASHO-FAKE-APP|gasho-gpui|0.0.0|good|                                                           ";

/// `[app, version, behavior]`, as the program's file says now, whatever the compiler knew.
fn mark() -> [String; 3] {
    // SAFETY: a reference to a static is valid to read. Volatile, as the bytes are not those it was compiled with.
    let bytes = unsafe { std::ptr::read_volatile(&raw const MARK) };
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let mut parts = text.split('|').skip(1).map(str::to_owned);
    std::array::from_fn(|_| parts.next().expect("a part of the mark"))
}

fn main() -> ExitCode {
    let [app, version, behavior] = mark();
    let me = Identity { app, version };
    #[cfg(all(windows, feature = "canary"))]
    if let Some(code) = gasho_gpui::server_setup::msi::done_if_asked() {
        return ExitCode::from(code);
    }
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.first().is_some_and(|arg| arg == IDENTIFY) {
        match behavior.as_str() {
            "mute" => {
                thread::sleep(Duration::from_secs(60));
                return ExitCode::SUCCESS;
            }
            "garbled" => {
                println!("gasho?");
                return ExitCode::SUCCESS;
            }
            _ => {}
        }
    }
    let opening = match self_update::command(args.clone(), &me) {
        Command::Done(code) => return code.into(),
        Command::Open(opening) => opening,
    };
    // Where a test says alone: never this machine's own.
    #[cfg(feature = "canary")]
    if std::env::var_os(gasho_gpui::runlog::DIR_VAR).is_some() {
        gasho_gpui::runlog::start();
    }
    let place = Place::here().expect("where the program is");
    let folder = place.folder().to_owned();
    if behavior == "crash" {
        return ExitCode::from(3);
    }
    if behavior == "silent" {
        thread::sleep(Duration::from_secs(60));
        return ExitCode::SUCCESS;
    }
    log(
        &folder,
        &format!(
            "{} back={:?} config={:?}",
            me.version,
            opening.back.as_ref().map(|back| (&back.version, back.was_put)),
            std::env::var("GASHO_GPUI_CONFIG").unwrap_or_default()
        ),
    );
    opening.opened(&me);
    #[cfg(all(windows, feature = "canary"))]
    gasho_gpui::server_setup::msi::opened();
    if behavior == "late" {
        thread::sleep(Duration::from_millis(300));
        return ExitCode::from(3);
    }
    // The old version updates itself, once: what a press of the button does.
    if let Ok(feed) = std::env::var("GASHO_FAKE_FEED")
        && behavior == "updates"
        && opening.back.is_none()
    {
        let feed = Feed::at(&feed);
        let offer = self_update::look(&feed, Some(&place), &me.version)
            .expect("the feed is read")
            .expect("a newer version");
        let How::Replace(archive) = offer.how else {
            panic!("got by hand");
        };
        let ready = self_update::prepare(
            &feed,
            &place,
            offer.version,
            &archive,
            &me,
            Limits::default(),
            &mut |_| {},
        )
        .expect("the new version is ready");
        ready.hand_over().expect("handed over").until_the_end();
        return ExitCode::SUCCESS;
    }
    // Open until the test closes it.
    let from = Instant::now();
    while !folder.join("close").exists() && from.elapsed() < Duration::from_secs(60) {
        thread::sleep(Duration::from_millis(50));
    }
    ExitCode::SUCCESS
}

fn log(folder: &Path, line: &str) {
    let mut log = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(folder.join("opened.log"))
        .expect("the log");
    writeln!(log, "{line}").expect("the log is written");
}
