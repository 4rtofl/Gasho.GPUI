// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A file's bytes are read into its [`Contents`] by another process, this app started again for that file alone: one
//! that a broken file crashes, holds forever or fills the memory of is ended, and the app goes on. It is given the
//! format's name, the most memory it may hold, which part of the file is asked for and the language of the screens, which
//! what it writes on a page itself is in, and the bytes on its standard input, and answers the contents as JSON on its
//! standard output. One that reads pages goes on: `pages.rs`.

use std::borrow::Cow;
use std::ffi::OsString;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use gasho_gpui::i18n;
use gasho_gpui::trial::LANGUAGES;

use super::formats::{Contents, Format, Reads};
use super::{memory, pages};

/// The app's first argument when it is started to read a file, before the format's name, the memory it may hold, the
/// part of the file and the tag of the language of the screens.
const READ_FILE: &str = "--read-file";
/// How long a file is read before it is given up.
pub(super) const WITHIN: Duration = Duration::from_secs(30);
/// The most memory the process that reads a file may hold: 1 GiB.
const MAX_MEMORY: usize = 1024 * 1024 * 1024;
/// The longest answer taken.
pub(super) const MAX_ANSWER: u64 = 64 * 1024 * 1024;
/// How often the process is looked at.
pub(super) const LOOK: Duration = Duration::from_millis(5);

/// Why a file was not read.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Failure {
    /// The process crashed, could not be started, or answered what is no contents.
    Crashed,
    /// It took longer than it was given, and was ended.
    TimedOut,
    /// The Viewer was closed, and it was ended.
    Stopped,
}

impl Failure {
    pub(super) fn said(&self) -> Cow<'static, str> {
        match self {
            Failure::Crashed => i18n::text("viewer-reader-stopped"),
            Failure::TimedOut => i18n::text("viewer-timed-out"),
            Failure::Stopped => i18n::text("viewer-given-up"),
        }
    }
}

#[cfg(test)]
thread_local! {
    /// What reads the files of a test in place of the app, which a test is not. `$PART` tells it the part of the file.
    pub(super) static READER: std::cell::Cell<Option<fn() -> Command>> = const { std::cell::Cell::new(None) };
}

/// What starts this app to read a file of `format`: more than once, for one read as pages. The part `part` of it, from
/// 0, where it is shown a part at a time.
pub(super) fn command(format: &'static Format, part: usize) -> impl Fn() -> Command + Send + 'static {
    #[cfg(test)]
    let reader = READER.get();
    let language = i18n::in_use().tag;
    move || {
        #[cfg(test)]
        if let Some(reader) = reader {
            let mut reader = reader();
            reader.env("PART", part.to_string());
            return reader;
        }
        // On Linux, the file the app runs from, also after an update put another in its place.
        let app: PathBuf = if cfg!(target_os = "linux") {
            "/proc/self/exe".into()
        } else {
            std::env::current_exe().unwrap_or_default()
        };
        let mut command = Command::new(app);
        command
            .arg(READ_FILE)
            .arg(format.id)
            .arg(MAX_MEMORY.to_string())
            .arg(part.to_string())
            .arg(language);
        command
    }
}

/// What `command` ([`command`]) reads `bytes` into, given `within` to do it, and ended once `stop` is set.
pub(super) fn read(
    mut command: Command,
    bytes: Arc<Vec<u8>>,
    within: Duration,
    stop: &AtomicBool,
) -> Result<Contents, Failure> {
    let mut process = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| Failure::Crashed)?;
    let deadline = Instant::now() + within;
    // Each on a thread of its own: a process that does not read, or does not write, holds neither this one nor the
    // other. Both end as the process does.
    if let Some(mut input) = process.stdin.take() {
        std::thread::spawn(move || input.write_all(&bytes));
    }
    let (answered, answer) = mpsc::channel();
    if let Some(output) = process.stdout.take() {
        std::thread::spawn(move || {
            let mut answer = Vec::new();
            // Of a longer one, the rest is not taken: the process then fails to write it.
            if output.take(MAX_ANSWER).read_to_end(&mut answer).is_ok() {
                let _ = answered.send(answer);
            }
        });
    }
    let failed = loop {
        if stop.load(Ordering::Relaxed) {
            break Failure::Stopped;
        }
        match process.try_wait() {
            Ok(Some(status)) if status.success() => {
                // The process is gone, and what it wrote is all there to take.
                let answer = answer.recv_timeout(Duration::from_secs(5)).unwrap_or_default();
                return serde_json::from_slice(&answer).map_err(|_| Failure::Crashed);
            }
            Ok(Some(_)) | Err(_) => break Failure::Crashed,
            Ok(None) if Instant::now() >= deadline => break Failure::TimedOut,
            Ok(None) => std::thread::sleep(LOOK),
        }
    };
    let _ = process.kill();
    let _ = process.wait();
    Err(failed)
}

/// Reads the file on the standard input and ends the process, when the app was started for that ([`command`]).
pub(super) fn run_if_asked() {
    let mut args = std::env::args_os().skip(1);
    if args.next().is_some_and(|first| first == READ_FILE) {
        let (format, max_memory, part) = (args.next(), args.next(), args.next());
        let language = args.next();
        let tag = language.as_ref().and_then(|tag| tag.to_str());
        if let Some(language) = LANGUAGES.iter().copied().find(|its| Some(its.tag) == tag) {
            i18n::use_language(language);
        }
        let read = answer(format, max_memory, part);
        std::process::exit(if read.is_some() { 0 } else { 1 });
    }
}

fn answer(format: Option<OsString>, max_memory: Option<OsString>, part: Option<OsString>) -> Option<()> {
    let format = Format::by_id(format?.to_str()?)?;
    if let Some(within) = ends_within(&format.reads) {
        end_after(within);
    }
    memory::limit(max_memory?.to_str()?.parse().ok()?);
    let read = match format.reads {
        Reads::Whole(read) => read,
        Reads::Pages(to_pdf) => return pages::serve(to_pdf),
    };
    let part = part?.to_str()?.parse().ok()?;
    let mut bytes = Vec::new();
    std::io::stdin().lock().read_to_end(&mut bytes).ok()?;
    let mut output = std::io::stdout().lock();
    serde_json::to_writer(&mut output, &read(bytes, part)).ok()?;
    output.flush().ok()
}

/// How long the process that reads a file may take, whatever it does: the app ends it before that, unless the app itself
/// is gone. One that draws pages ends as the app closes the file, or is gone, and goes on until then (`pages::serve`).
pub(super) fn ends_within(reads: &Reads) -> Option<Duration> {
    match reads {
        Reads::Whole(_) => Some(WITHIN + Duration::from_secs(5)),
        Reads::Pages(_) => None,
    }
}

/// Ends this process once `within` has passed, whatever it does.
pub(super) fn end_after(within: Duration) {
    std::thread::spawn(move || {
        std::thread::sleep(within);
        std::process::exit(1);
    });
}
