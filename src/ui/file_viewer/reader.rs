// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A file's bytes are read into its [`Contents`] by another process, this app started again for that file alone: one
//! that a broken file crashes, holds forever or fills the memory of is ended, and the app goes on. It is given the
//! format's name, the most memory it may hold, which part of the file is asked for and the language of the screens, which
//! what it says in cells and writes on pages itself is in, and the bytes on its standard input, and answers the contents
//! as JSON on its standard output. One that reads pages goes on: `pages.rs`.
//! A video's is given its size in place of the part, and asks for the bytes it needs (`video/serve.rs`).
//!
//! A file that another holds, as an archive does, is taken out of it the same way ([`take`]): its bytes as they are,
//! which are not all held at once.

use std::borrow::Cow;
use std::ffi::OsString;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{ChildStdout, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use gasho_gpui::i18n;
use gasho_gpui::trial::LANGUAGES;

use super::formats::{self, Contents, Format, Reads};
use super::{memory, pages, video};

/// The app's first argument when it is started to read a file, before the format's name, the memory it may hold, the
/// part of the file and the tag of the language of the screens.
const READ_FILE: &str = "--read-file";
/// As [`READ_FILE`], when it is started to take out the file that a file holds as the part. How many seconds it has to
/// do it comes last.
const TAKE_FILE: &str = "--take-file";
/// What the process ends with when it takes no file out, having written the id of why on its standard error.
const REFUSED: i32 = 4;
/// How long a file is read before it is given up.
pub(super) const WITHIN: Duration = Duration::from_secs(30);
/// The most memory the process that reads a file may hold: 1 GiB.
const MAX_MEMORY: usize = 1024 * 1024 * 1024;
/// The longest answer taken.
pub(super) const MAX_ANSWER: u64 = 64 * 1024 * 1024;
/// The longest reason taken for a file not taken out.
const MAX_REASON: u64 = 4 * 1024;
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
    /// What reads the files of a test in place of the app, which a test is not. It is given the part of the file, and
    /// then `take` and for how many seconds when it is to take the part out.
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
            reader.arg(part.to_string());
            return reader;
        }
        let mut command = this_app(READ_FILE, format, part);
        command.arg(language);
        command
    }
}

/// This app, started to take out the file that a file of `format` holds as its part `part`, given `within` to do it.
pub(super) fn take_command(format: &Format, part: usize, within: Duration) -> Command {
    let within = within.as_secs().to_string();
    #[cfg(test)]
    if let Some(reader) = READER.get() {
        let mut reader = reader();
        reader.arg(part.to_string()).arg("take").arg(within);
        return reader;
    }
    let mut command = this_app(TAKE_FILE, format, part);
    command.arg(within);
    command
}

fn this_app(asked: &str, format: &Format, part: usize) -> Command {
    // On Linux, the file the app runs from, also after an update put another in its place.
    let app: PathBuf = if cfg!(target_os = "linux") {
        "/proc/self/exe".into()
    } else {
        std::env::current_exe().unwrap_or_default()
    };
    let mut command = Command::new(app);
    command
        .arg(asked)
        .arg(format.id)
        .arg(MAX_MEMORY.to_string())
        .arg(part.to_string());
    command
}

/// What `command` ([`command`]) reads `bytes` into, given `within` to do it, and ended once `stop` is set.
pub(super) fn read(
    mut command: Command,
    bytes: Arc<Vec<u8>>,
    within: Duration,
    stop: &AtomicBool,
) -> Result<Contents, Failure> {
    command.stderr(Stdio::null());
    let keep = |output: ChildStdout| {
        let mut answer = Vec::new();
        // Of a longer one, the rest is not taken: the process then fails to write it.
        output
            .take(MAX_ANSWER)
            .read_to_end(&mut answer)
            .is_ok()
            .then_some(answer)
    };
    let ended = run(command, bytes, keep, within, stop)?;
    if !ended.status.success() {
        return Err(Failure::Crashed);
    }
    let answer = ended.output.flatten().unwrap_or_default();
    serde_json::from_slice(&answer).map_err(|_| Failure::Crashed)
}

/// Why a file was not taken out of the one that holds it.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Untaken {
    /// Why, in words: by what the process answered, or by what was to keep the file.
    Refused(String),
    Failed(Failure),
}

/// How long to wait for stdout/stderr draining once the child process has exited.
pub(super) fn drain_timeout(deadline: Instant, now: Instant, grace: Duration) -> Duration {
    deadline.saturating_duration_since(now).max(grace)
}

/// Minimum grace period to finish draining stdout/stderr after the child process has already exited.
const DRAIN_GRACE: Duration = Duration::from_secs(5);

/// What `keep` makes of the file that `command` ([`take_command`]) takes out of `bytes`. `keep` is given the file as it
/// comes, and may leave the rest of it: the process then ends. Given `within` to do it, and ended once `stop` is set.
pub(super) fn take<T: Send + 'static>(
    command: Command,
    bytes: Arc<Vec<u8>>,
    keep: impl FnOnce(ChildStdout) -> Result<T, String> + Send + 'static,
    within: Duration,
    stop: &AtomicBool,
) -> Result<T, Untaken> {
    take_with_grace(command, bytes, keep, within, DRAIN_GRACE, stop)
}

pub(super) fn take_with_grace<T: Send + 'static>(
    mut command: Command,
    bytes: Arc<Vec<u8>>,
    keep: impl FnOnce(ChildStdout) -> Result<T, String> + Send + 'static,
    within: Duration,
    grace: Duration,
    stop: &AtomicBool,
) -> Result<T, Untaken> {
    command.stderr(Stdio::piped());
    let ended = run_with_grace(command, bytes, keep, within, grace, stop).map_err(Untaken::Failed)?;
    match (ended.output, ended.status.code()) {
        (Some(Err(why)), _) => Err(Untaken::Refused(why)),
        (_, Some(REFUSED)) => Err(Untaken::Refused(i18n::text(&ended.reason).into_owned())),
        (Some(Ok(kept)), Some(0)) => Ok(kept),
        _ => Err(Untaken::Failed(Failure::Crashed)),
    }
}

/// How a process ended by itself.
struct Ended<T> {
    status: ExitStatus,
    /// What was made of its standard output.
    output: Option<T>,
    /// What it said on its standard error, when that is piped.
    reason: String,
}

/// Has `command` read `bytes`, and `keep` make something of what it writes.
fn run<T: Send + 'static>(
    command: Command,
    bytes: Arc<Vec<u8>>,
    keep: impl FnOnce(ChildStdout) -> T + Send + 'static,
    within: Duration,
    stop: &AtomicBool,
) -> Result<Ended<T>, Failure> {
    run_with_grace(command, bytes, keep, within, DRAIN_GRACE, stop)
}

fn run_with_grace<T: Send + 'static>(
    mut command: Command,
    bytes: Arc<Vec<u8>>,
    keep: impl FnOnce(ChildStdout) -> T + Send + 'static,
    within: Duration,
    grace: Duration,
    stop: &AtomicBool,
) -> Result<Ended<T>, Failure> {
    let mut process = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|_| Failure::Crashed)?;
    let deadline = Instant::now() + within;
    // Each on a thread of its own: a process that does not read, or does not write, holds neither this one nor the
    // others. They end as the process does.
    if let Some(mut input) = process.stdin.take() {
        std::thread::spawn(move || input.write_all(&bytes));
    }
    let output = process.stdout.take().map(|output| on_a_thread(move || keep(output)));
    let reason = process.stderr.take().map(|error| {
        on_a_thread(move || {
            let mut reason = String::new();
            let _ = error.take(MAX_REASON).read_to_string(&mut reason);
            reason
        })
    });
    let failed = loop {
        if stop.load(Ordering::Relaxed) {
            break Failure::Stopped;
        }
        match process.try_wait() {
            Ok(Some(status)) => {
                // The process is gone, and what it wrote is all there to take. A slow disk may still be writing it.
                let rest = drain_timeout(deadline, Instant::now(), grace);
                return Ok(Ended {
                    status,
                    output: output.and_then(|output| output.recv_timeout(rest).ok()),
                    reason: reason
                        .and_then(|reason| reason.recv_timeout(rest).ok())
                        .unwrap_or_default(),
                });
            }
            Err(_) => break Failure::Crashed,
            Ok(None) if Instant::now() >= deadline => break Failure::TimedOut,
            Ok(None) => std::thread::sleep(LOOK),
        }
    };
    let _ = process.kill();
    let _ = process.wait();
    Err(failed)
}

fn on_a_thread<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> mpsc::Receiver<T> {
    let (done, result) = mpsc::channel();
    std::thread::spawn(move || done.send(work()));
    result
}

/// Reads the file on the standard input, or takes one out of it, and ends the process, when the app was started for that
/// ([`command`], [`take_command`]).
pub(super) fn run_if_asked() {
    let mut args = std::env::args_os().skip(1);
    let Some(first) = args.next() else {
        return;
    };
    let ended = if first == READ_FILE {
        answer(args.next(), args.next(), args.next(), args.next(), WITHIN)
    } else if first == TAKE_FILE {
        give(args.next(), args.next(), args.next(), args.next())
    } else {
        return;
    };
    std::process::exit(ended.unwrap_or(1));
}

/// The format of the file the process was started for, which it has `within` for, once the process is ended after that
/// and limited in memory.
fn begun(format: Option<OsString>, max_memory: Option<OsString>, within: Duration) -> Option<&'static Format> {
    let format = Format::by_id(format?.to_str()?)?;
    // The app ends it before that, unless the app itself is gone.
    if ends_within(&format.reads).is_some() {
        end_after(within + Duration::from_secs(5));
    }
    memory::limit(max_memory?.to_str()?.parse().ok()?);
    Some(format)
}

/// The part and the bytes of the file on the standard input.
fn input(part: Option<OsString>) -> Option<(usize, Vec<u8>)> {
    let part = part?.to_str()?.parse().ok()?;
    let mut bytes = Vec::new();
    std::io::stdin().lock().read_to_end(&mut bytes).ok()?;
    Some((part, bytes))
}

fn answer(
    format: Option<OsString>,
    max_memory: Option<OsString>,
    part: Option<OsString>,
    language: Option<OsString>,
    within: Duration,
) -> Option<i32> {
    let format = begun(format, max_memory, within)?;
    if let Some(tag) = language {
        i18n::use_language(i18n::resolve(&LANGUAGES, tag.to_str(), None));
    }
    let read = match format.reads {
        Reads::Whole(read) => read,
        Reads::Pages(to_pdf) => return pages::serve(to_pdf).map(|()| 0),
        Reads::Video => {
            let size = part?.to_str()?.parse().ok()?;
            return video::serve(size, std::io::stdin(), std::io::stdout()).ok().map(|()| 0);
        }
    };
    let (part, bytes) = input(part)?;
    let mut output = std::io::stdout().lock();
    serde_json::to_writer(&mut output, &read(bytes, part)).ok()?;
    output.flush().ok()?;
    Some(0)
}

fn give(
    format: Option<OsString>,
    max_memory: Option<OsString>,
    part: Option<OsString>,
    within: Option<OsString>,
) -> Option<i32> {
    let within = Duration::from_secs(within?.to_str()?.parse().ok()?);
    let format = begun(format, max_memory, within)?;
    let (part, bytes) = input(part)?;
    let mut output = std::io::stdout().lock();
    if let Err(why) = formats::take(format, &bytes, part, &mut output) {
        std::io::stderr().write_all(why.as_bytes()).ok()?;
        return Some(REFUSED);
    }
    output.flush().ok()?;
    Some(0)
}

/// How long the process that reads a file may take, whatever it does: the app ends it before that, unless the app itself
/// is gone. One that draws pages or reads a video ends as the app closes the file, or is gone, and goes on until then
/// (`pages::serve`, `video::serve`).
pub(super) fn ends_within(reads: &Reads) -> Option<Duration> {
    match reads {
        Reads::Whole(_) => Some(WITHIN + Duration::from_secs(5)),
        Reads::Pages(_) | Reads::Video => None,
    }
}

/// Ends this process once `within` has passed, whatever it does.
pub(super) fn end_after(within: Duration) {
    std::thread::spawn(move || {
        std::thread::sleep(within);
        std::process::exit(1);
    });
}
