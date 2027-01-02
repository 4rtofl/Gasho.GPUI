// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The gasho-daemon of this very machine, made ready for the quick setup (4rtofl/Gasho.Epic#2167): its direct way
//! ([`crate::direct`]) is open once [`ThisMachine::ready`] says so, and no Gasho server has a part in it. What is there is
//! used as it is: gasho-daemon is installed only where there is none, or one too old to have the way, and one registered
//! with a Gasho server is not touched.
//!
//! It runs programs of this machine and waits for them, so it is called on a thread of its own ([`super::ssh::aside`]).

use std::ffi::{OsStr, OsString};
use std::io::{self, Read};
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde::Deserialize;
use serde::de::DeserializeOwned;

use super::install::{LINGER, RELEASES, START_AGAIN};
use crate::config;

const PROGRAM: &str = "gasho-daemon";
/// How long the direct way may take to open once gasho-daemon is started.
const OPENS_WITHIN: Duration = Duration::from_secs(30);
const LOOK_EVERY: Duration = Duration::from_millis(50);
/// How long the person's shell may take to say its PATH.
const SHELL_WITHIN: Duration = Duration::from_secs(10);
/// What the shell's own words end with, before its environment.
const ENV_MARK: &str = "gasho-env-follows";

/// Where the app can go on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ready {
    /// The direct way is open.
    Open,
    /// gasho-daemon is registered with the Gasho server at this URL, and was left so: the app is to register there too.
    Registered(String),
}

/// Where gasho-daemon is on this machine, and what it is run with.
#[derive(Debug, Clone)]
pub struct ThisMachine {
    pub home: PathBuf,
    /// gasho-daemon's file of its registration, in the folder of its state.
    pub registration: PathBuf,
    /// The folder of its versions, and of `current`.
    pub root: PathBuf,
    /// The folder systemd's units of this user are under.
    pub units: PathBuf,
    /// The folder of the release that came with the app.
    pub bundled: Option<PathBuf>,
    /// The PATH programs are run with: that of the person's shell where it is None.
    pub path: Option<String>,
    pub shell: Option<PathBuf>,
    pub env: Vec<(String, OsString)>,
    pub waits: Duration,
}

impl ThisMachine {
    /// That of the app whose settings are at `config`: this machine's own, or, for settings elsewhere (a test's), one in
    /// their folder.
    pub fn of(config: &Path) -> Self {
        if !config::path().is_ok_and(|own| own == config) {
            return Self::beside(config);
        }
        let var = |name: &str| std::env::var_os(name).filter(|value| !value.is_empty());
        let folder = |name: &str| var(name).map(PathBuf::from);
        let home = folder("HOME").unwrap_or_default();
        Self {
            registration: folder("GASHO_DAEMON_CONFIG")
                .unwrap_or_else(|| home.join(".config").join("gasho").join("daemon.json")),
            root: folder("GASHO_DAEMON_HOME").unwrap_or_else(|| {
                let data = folder("XDG_DATA_HOME").unwrap_or_else(|| home.join(".local").join("share"));
                data.join("gasho").join("daemon")
            }),
            units: folder("XDG_CONFIG_HOME").unwrap_or_else(|| home.join(".config")),
            bundled: std::env::current_exe().ok().and_then(|app| came_with(&app)),
            path: None,
            shell: folder("SHELL"),
            env: Vec::new(),
            waits: OPENS_WITHIN,
            home,
        }
    }

    /// One whose home is the folder `config` is in.
    pub fn beside(config: &Path) -> Self {
        let home = config.parent().unwrap_or(Path::new("")).to_owned();
        Self {
            registration: home.join("daemon.json"),
            root: home.join("gasho-daemon"),
            units: home.join(".config"),
            bundled: None,
            path: None,
            shell: None,
            env: Vec::new(),
            waits: OPENS_WITHIN,
            home,
        }
    }

    /// What the system starts gasho-daemon by, as `gasho-daemon install` writes it.
    pub fn service_file(&self) -> PathBuf {
        if cfg!(target_os = "macos") {
            self.home.join("Library/LaunchAgents/local.gasho.daemon.plist")
        } else {
            self.units.join("systemd/user/gasho-daemon.service")
        }
    }

    fn program(&self) -> PathBuf {
        self.root.join("current").join(PROGRAM)
    }

    fn is_open(&self) -> bool {
        UnixStream::connect(self.registration.with_file_name("direct.sock")).is_ok()
    }

    /// Whether gasho-daemon is to have its direct way open while it runs.
    fn is_enabled(&self) -> bool {
        #[derive(Deserialize)]
        struct Record {
            #[serde(default)]
            enabled: bool,
        }
        let record = read::<Record>(&self.registration.with_file_name("direct.json"));
        matches!(record, Ok(Some(Record { enabled: true })))
    }

    /// The Gasho server it is registered with. Err: there is a registration that cannot be read.
    fn registered(&self) -> Result<Option<String>, String> {
        #[derive(Deserialize)]
        struct Registration {
            server: String,
        }
        Ok(read::<Registration>(&self.registration)?.map(|registration| registration.server))
    }

    /// Whether the app was to connect to it directly, and it does not run.
    pub fn is_stopped(&self) -> bool {
        self.is_enabled() && !self.is_open()
    }

    /// Sees to it that the direct way is open, in the order 4rtofl/Gasho.GPUI#1268 has. Err: why it is not, to be tried
    /// again from the start.
    pub fn ready(&self) -> Result<Ready, String> {
        if self.is_open() {
            return Ok(Ready::Open);
        }
        // Registered and still enabled, it is on its way to that Gasho server: it goes on with it once it runs.
        if !self.is_enabled()
            && let Some(server) = self.registered()?
        {
            return Ok(Ready::Registered(server));
        }
        let path = self.path.clone().unwrap_or_else(|| self.path_of_shell());
        if self.daemon(&path, &["direct", "status"]).is_err() {
            self.install(&path)?;
        }
        let was_enabled = self.is_enabled();
        if !was_enabled {
            // It starts the service too, where there is one and gasho-daemon does not run.
            self.daemon(&path, &["direct", "enable"])?;
        }
        if !self.is_open() {
            if !self.service_file().exists() {
                self.daemon(&path, &["service", "install"])?;
            } else if was_enabled {
                self.sh(&path, START_AGAIN)?;
            }
        }
        // Without it, gasho-daemon starts as the person logs in, which a desktop can do with.
        self.sh(&path, LINGER).ok();
        let asked = Instant::now();
        while !self.is_open() {
            if asked.elapsed() > self.waits {
                return Err(self.daemon(&path, &["direct", "status"])?);
            }
            std::thread::sleep(LOOK_EVERY);
        }
        Ok(Ready::Open)
    }

    /// Installs gasho-daemon, registered nowhere: the release that came with the app, unless it is no newer than the one
    /// there, or else the one install.sh downloads.
    fn install(&self, path: &str) -> Result<(), String> {
        let there = self.version_of(path, &self.program());
        let bundled = (self.bundled.as_ref())
            .map(|folder| folder.join(PROGRAM))
            .filter(|program| self.version_of(path, program) > there);
        match bundled {
            Some(program) => self.run(path, program.as_os_str(), &["install"])?,
            None => {
                let url = format!("{RELEASES}/daemon/install.sh");
                // Fetched whole before it runs, as on the machines of the server setup.
                let script = format!(
                    "f=$(mktemp) || exit 1\ntrap 'rm -f \"$f\"' EXIT\n\
                     curl -fsSL '{url}' -o \"$f\" || {{ echo \"could not fetch {url}\" >&2; exit 1; }}\nsh \"$f\"\n"
                );
                self.sh(path, &script)?
            }
        };
        Ok(())
    }

    /// None where it does not run.
    fn version_of(&self, path: &str, program: &Path) -> Option<Vec<u64>> {
        let said = self.run(path, program.as_os_str(), &["version"]).ok()?;
        said.split('.').map(|part| part.parse().ok()).collect()
    }

    fn daemon(&self, path: &str, args: &[&str]) -> Result<String, String> {
        self.run(path, self.program().as_os_str(), args)
    }

    fn sh(&self, path: &str, script: &str) -> Result<String, String> {
        self.run(path, OsStr::new("/bin/sh"), &["-c", script])
    }

    /// What `program` says, or, where it fails, what was wrong.
    fn run(&self, path: &str, program: &OsStr, args: &[&str]) -> Result<String, String> {
        let output = Command::new(program)
            .args(args)
            .env("PATH", path)
            .env("HOME", &self.home)
            .env("GASHO_DAEMON_CONFIG", &self.registration)
            .env("GASHO_DAEMON_HOME", &self.root)
            // A code of someone's environment would register it.
            .env_remove("GASHO_CODE")
            .envs(self.env.iter().map(|(name, value)| (name, value)))
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("{}: {e}", Path::new(program).display()))?;
        let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).trim().to_owned();
        let said = text(&output.stdout);
        if output.status.success() {
            return Ok(said);
        }
        let wrong = text(&output.stderr);
        Err(match (wrong.is_empty(), said.is_empty()) {
            (false, _) => wrong,
            (true, false) => said,
            (true, true) => output.status.to_string(),
        })
    }

    /// The PATH of the person's shell, and what this app's own has beside it. gasho-daemon's service keeps the one it is
    /// installed with and finds the agents on it, and that of an app opened from the desktop has few folders.
    fn path_of_shell(&self) -> String {
        let own = std::env::var("PATH").unwrap_or_default();
        let shell = self.shell.as_deref().and_then(|shell| self.asked_of_shell(shell));
        let mut folders: Vec<&str> = Vec::new();
        for folder in shell.iter().flat_map(|path| path.split(':')).chain(own.split(':')) {
            if !folder.is_empty() && !folders.contains(&folder) {
                folders.push(folder);
            }
        }
        folders.join(":")
    }

    fn asked_of_shell(&self, shell: &Path) -> Option<String> {
        let mut command = Command::new(shell);
        command
            .args(["-l", "-i", "-c", &format!("echo {ENV_MARK}; /usr/bin/env")])
            .env("HOME", &self.home)
            .envs(self.env.iter().map(|(name, value)| (name, value)))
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
}

/// The folder of the gasho-daemon release that came with the app whose program is `app` (4rtofl/Gasho.Epic#2168), as its
/// tarball has it: the one place that says where it is. It is beside the program (scripts/packages.ts), and in a Mac's .app
/// among the resources (scripts/app.ts), as macOS has only programs beside the program. None where none came with it:
/// Gasho, and one that was built by hand.
pub fn came_with(app: &Path) -> Option<PathBuf> {
    let folder = app.parent()?;
    let folder = match folder.parent() {
        Some(contents) if folder.ends_with("Contents/MacOS") => contents.join("Resources"),
        _ => folder.to_owned(),
    };
    let release = folder.join(PROGRAM);
    release.join(PROGRAM).is_file().then_some(release)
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

/// What is in the JSON file at `path`: None where there is none.
fn read<T: DeserializeOwned>(path: &Path) -> Result<Option<T>, String> {
    let wrong = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
    match std::fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes).map(Some).map_err(|e| wrong(&e)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(wrong(&e)),
    }
}
