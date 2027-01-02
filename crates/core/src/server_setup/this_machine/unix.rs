// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What is of macOS and Linux in [`ThisMachine`].

use std::io::Read;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use super::super::install::{LINGER, RELEASES, START_AGAIN};
use super::ThisMachine;

pub(super) const PROGRAM: &str = "gasho-daemon";
/// Names the folder of the programs' data of this user, and what it is in the home where it is not set.
pub(super) const DATA_VAR: &str = "XDG_DATA_HOME";
pub(super) const DATA: &str = ".local/share";
/// How long the person's shell may take to say its PATH.
const SHELL_WITHIN: Duration = Duration::from_secs(10);
/// What the shell's own words end with, before its environment.
const ENV_MARK: &str = "gasho-env-follows";

pub(super) fn service_file(this: &ThisMachine) -> PathBuf {
    if cfg!(target_os = "macos") {
        this.home.join("Library/LaunchAgents/local.gasho.daemon.plist")
    } else {
        this.units.join("systemd/user/gasho-daemon.service")
    }
}

fn sh(this: &ThisMachine, path: &str, script: &str) -> Result<String, String> {
    this.run(path, Path::new("/bin/sh"), &["-c", script])
}

/// Installs the release install.sh downloads.
pub(super) fn install(this: &ThisMachine, path: &str) -> Result<String, String> {
    let url = format!("{RELEASES}/daemon/install.sh");
    // Fetched whole before it runs, as on the machines of the server setup.
    let script = format!(
        "f=$(mktemp) || exit 1\ntrap 'rm -f \"$f\"' EXIT\n\
         curl -fsSL '{url}' -o \"$f\" || {{ echo \"could not fetch {url}\" >&2; exit 1; }}\nsh \"$f\"\n"
    );
    sh(this, path, &script)
}

/// Starts the service that is there, and does not run.
pub(super) fn start_again(this: &ThisMachine, path: &str) -> Result<String, String> {
    sh(this, path, START_AGAIN)
}

/// Without it, gasho-daemon starts as the person logs in, which a desktop can do with.
pub(super) fn keep(this: &ThisMachine, path: &str) {
    sh(this, path, LINGER).ok();
}

/// The PATH of the person's shell, and what this app's own has beside it. gasho-daemon's service keeps the one it is
/// installed with and finds the agents on it, and that of an app opened from the desktop has few folders.
pub(super) fn path(this: &ThisMachine) -> String {
    let own = std::env::var("PATH").unwrap_or_default();
    let shell = this.shell.as_deref().and_then(|shell| asked_of_shell(this, shell));
    let mut folders: Vec<&str> = Vec::new();
    for folder in shell.iter().flat_map(|path| path.split(':')).chain(own.split(':')) {
        if !folder.is_empty() && !folders.contains(&folder) {
            folders.push(folder);
        }
    }
    folders.join(":")
}

fn asked_of_shell(this: &ThisMachine, shell: &Path) -> Option<String> {
    let mut command = Command::new(shell);
    command
        .args(["-l", "-i", "-c", &format!("echo {ENV_MARK}; /usr/bin/env")])
        .env("HOME", &this.home)
        .envs(this.env.iter().map(|(name, value)| (name, value)))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    // SAFETY: setsid is async-signal-safe and touches no memory. An interactive shell would take the terminal the app
    // was started from, and the app would be stopped for it.
    unsafe {
        command.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    let mut child = command.spawn().ok()?;
    let mut out = child.stdout.take()?;
    // What the shell started may keep its output open: it is read no longer than the shell may take.
    let (tell, told) = mpsc::channel();
    std::thread::spawn(move || {
        let mut said = Vec::new();
        out.read_to_end(&mut said).ok();
        tell.send(said).ok();
    });
    let said = told.recv_timeout(SHELL_WITHIN);
    child.kill().ok();
    child.wait().ok();
    let said = String::from_utf8(said.ok()?).ok()?;
    let (_, env) = said.split_once(ENV_MARK)?;
    env.lines()
        .find_map(|line| line.strip_prefix("PATH="))
        .map(str::to_owned)
}

/// Whether this machine is one with a lid, for its picture.
pub fn is_laptop() -> bool {
    if cfg!(target_os = "macos") {
        return true;
    }
    // SMBIOS's types of chassis: portable, laptop, notebook, sub notebook, tablet, convertible and detachable.
    std::fs::read_to_string("/sys/class/dmi/id/chassis_type")
        .is_ok_and(|kind| matches!(kind.trim(), "8" | "9" | "10" | "14" | "30" | "31" | "32"))
}
