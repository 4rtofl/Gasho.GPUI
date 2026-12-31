// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The programs an update starts, and how long they are waited for.

use std::ffi::OsStr;
use std::io;
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

/// How often what is waited for is looked at.
pub const EVERY: Duration = Duration::from_millis(50);

/// `program`, to go on after this one ends, with its environment: the settings `GASHO_GPUI_CONFIG` names stay the same.
pub fn on_its_own<S: AsRef<OsStr>>(program: &Path, args: impl IntoIterator<Item = S>) -> Command {
    let mut command = Command::new(program);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // Not in this one's group, so that what ends a terminal's program does not end it.
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    command
}

/// How `child` ended, or `None` when it still runs after `limit`.
pub fn wait(child: &mut Child, limit: Duration) -> Option<ExitStatus> {
    let from = Instant::now();
    loop {
        if let Ok(Some(status)) = child.try_wait() {
            return Some(status);
        }
        if from.elapsed() >= limit {
            return None;
        }
        thread::sleep(EVERY);
    }
}

/// Ends `child` and waits until it has.
pub fn end(child: &mut Child) {
    child.kill().ok();
    child.wait().ok();
}

/// Does `f` until it is done, for two seconds at most, while a file it is about is in use. On Windows, what checks a new
/// file for viruses holds it for a moment, and it cannot be renamed; on Linux, a program just written does not run while
/// a process started meanwhile has not let go of it.
pub fn patiently<T>(mut f: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    let from = Instant::now();
    loop {
        match f() {
            Err(e) if in_use(&e) && from.elapsed() < Duration::from_secs(2) => {
                thread::sleep(EVERY);
            }
            done => return done,
        }
    }
}

fn in_use(e: &io::Error) -> bool {
    const SHARING_VIOLATION: i32 = 32;
    e.kind() == io::ErrorKind::ExecutableFileBusy
        || (cfg!(windows)
            && (e.kind() == io::ErrorKind::PermissionDenied || e.raw_os_error() == Some(SHARING_VIOLATION)))
}
