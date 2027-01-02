// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The gasho-daemon of this very machine, made ready for the quick setup (4rtofl/Gasho.Epic#2167): its direct way
//! ([`crate::direct`]) is open once [`ThisMachine::ready`] says so, and no Gasho server has a part in it. What is there is
//! used as it is: gasho-daemon is installed only where there is none, or one too old to have the way, and one registered
//! with a Gasho server is not touched.
//!
//! It runs programs of this machine and waits for them, so it is called on a thread of its own ([`super::ssh::aside`]).

use std::ffi::OsString;
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde::Deserialize;
use serde::de::DeserializeOwned;

use super::ssh::command;
use crate::self_update::place::{Package, Place};
use crate::{config, daemon_socket, edition};

/// What is of the system's own: where things are, and what installs and starts a program.
#[cfg_attr(unix, path = "this_machine/unix.rs")]
#[cfg_attr(windows, path = "this_machine/windows.rs")]
mod system;

pub use system::is_laptop;

/// The folder beside the app that its release of gasho-daemon is in.
const BUNDLED: &str = "gasho-daemon";
/// The file beside an app of an MSI that says it brought this machine its gasho-daemon, and takes that one away with it
/// ([`super::msi`]). Where it is not, gasho-daemon is the person's own. In it is what is still to be done of that, which
/// was cut off or failed: [`TO_INSTALL`], [`TO_START`], or nothing.
const BROUGHT: &str = "brought-gasho-daemon";
/// It is written before gasho-daemon is installed: one that was cut off is not taken for the person's own.
pub const TO_INSTALL: &str = "install";
/// It is there, and is to be started, now and as the person signs in.
const TO_START: &str = "service install";
/// The file beside it that says the gasho-daemon in this MSI has been seen to ([`ThisMachine::put`]). The MSI takes it
/// away, and the next one's is seen to again.
pub const DONE: &str = "put-gasho-daemon";
/// How long the direct way may take to open once gasho-daemon is started.
const OPENS_WITHIN: Duration = Duration::from_secs(30);
const LOOK_EVERY: Duration = Duration::from_millis(50);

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
    /// The folder systemd's units of this user are under, on Linux.
    pub units: PathBuf,
    /// The folder of the release that came with the app.
    pub bundled: Option<PathBuf>,
    /// [`BROUGHT`], for an app of an MSI.
    pub brought: Option<PathBuf>,
    /// The key of this user's registry that has what the sign-in starts.
    #[cfg(windows)]
    pub sign_in: String,
    /// The PATH programs are run with: where it is None, that of the person's shell, and on Windows the app's own.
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
        let home = folder(daemon_socket::HOME_VAR).unwrap_or_default();
        let app = std::env::current_exe().ok();
        Self {
            registration: folder("GASHO_DAEMON_CONFIG")
                .unwrap_or_else(|| home.join(".config").join("gasho").join("daemon.json")),
            root: folder("GASHO_DAEMON_HOME").unwrap_or_else(|| {
                let data = folder(system::DATA_VAR).unwrap_or_else(|| home.join(system::DATA));
                data.join("gasho").join("daemon")
            }),
            units: folder("XDG_CONFIG_HOME").unwrap_or_else(|| home.join(".config")),
            bundled: app.as_deref().and_then(came_with),
            brought: app
                .filter(|app| Place::of(app).package == Some(Package::Msi))
                .map(|app| app.with_file_name(BROUGHT)),
            #[cfg(windows)]
            sign_in: system::SIGN_IN.into(),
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
            brought: None,
            #[cfg(windows)]
            sign_in: system::SIGN_IN.into(),
            path: None,
            shell: None,
            env: Vec::new(),
            waits: OPENS_WITHIN,
            home,
        }
    }

    /// What the system starts gasho-daemon by, as `gasho-daemon install` writes it.
    pub fn service_file(&self) -> PathBuf {
        system::service_file(self)
    }

    /// The PATH its programs are run with.
    fn path(&self) -> String {
        self.path.clone().unwrap_or_else(|| system::path(self))
    }

    fn program(&self) -> PathBuf {
        self.root.join("current").join(system::PROGRAM)
    }

    fn is_open(&self) -> bool {
        daemon_socket::connect(&self.registration.with_file_name(daemon_socket::SOCKET)).is_ok()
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
        let _alone = self.alone();
        if self.is_open() {
            return Ok(Ready::Open);
        }
        // Registered and still enabled, it is on its way to that Gasho server: it goes on with it once it runs.
        if !self.is_enabled()
            && let Some(server) = self.registered()?
        {
            return Ok(Ready::Registered(server));
        }
        let path = self.path();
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
                system::start_again(self, &path)?;
            }
        }
        system::keep(self, &path);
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
    /// there, or else the one its installer downloads.
    fn install(&self, path: &str) -> Result<(), String> {
        let was_there = self.program().exists();
        if !was_there {
            self.mark(TO_INSTALL)?;
        }
        let done = match self.newer(path) {
            Some(program) => self.run(path, &program, &["install"]),
            None => system::install(self, path),
        };
        if !was_there && self.program().exists() {
            self.mark(TO_START)?;
        } else if !was_there && let Some(brought) = &self.brought {
            // What the person may install now is theirs.
            std::fs::remove_file(brought).ok();
        }
        done.map(|_| ())
    }

    /// Writes [`BROUGHT`], with what is still `to_do`, for an app of an MSI.
    fn mark(&self, to_do: &str) -> Result<(), String> {
        let Some(brought) = &self.brought else { return Ok(()) };
        std::fs::write(brought, to_do).map_err(|e| format!("{}: {e}", brought.display()))
    }

    /// Keeps another process of an app of an MSI from installing gasho-daemon at the same time: one is at the sign-in, and
    /// one as the app opens. None where there is no other, or it cannot be known.
    fn alone(&self) -> Option<File> {
        self.brought.as_ref()?;
        let file = File::create(std::env::temp_dir().join(format!("{}-msi.lock", edition::PACKAGE))).ok()?;
        file.lock().ok()?;
        Some(file)
    }

    /// The gasho-daemon that came with the app, where it is newer than the one there.
    fn newer(&self, path: &str) -> Option<PathBuf> {
        let there = self.version_of(path, &self.program()).ok();
        let program = self.bundled.as_ref()?.join(system::PROGRAM);
        (self.version_of(path, &program).ok() > there).then_some(program)
    }

    /// Err where it does not run.
    fn version_of(&self, path: &str, program: &Path) -> Result<Vec<u64>, String> {
        let said = self.run(path, program, &["version"])?;
        let parts = said.split('.').map(|part| part.parse().ok()).collect::<Option<_>>();
        parts.ok_or_else(|| format!("{}: {said}", program.display()))
    }

    fn daemon(&self, path: &str, args: &[&str]) -> Result<String, String> {
        self.run(path, &self.program(), args)
    }

    /// What `program` says, or, where it fails, what was wrong.
    fn run(&self, path: &str, program: &Path, args: &[&str]) -> Result<String, String> {
        self.said(path, command(program).args(args))
    }

    /// Has `command` be about this machine's gasho-daemon.
    fn about_this<'a>(&self, path: &str, command: &'a mut Command) -> &'a mut Command {
        command
            .env("PATH", path)
            .env(daemon_socket::HOME_VAR, &self.home)
            .env("GASHO_DAEMON_CONFIG", &self.registration)
            .env("GASHO_DAEMON_HOME", &self.root)
            // A code of someone's environment would register it.
            .env_remove("GASHO_CODE")
            .envs(self.env.iter().map(|(name, value)| (name, value)))
            .stdin(Stdio::null())
    }

    /// As [`Self::run`], of a command that may have more set.
    fn said(&self, path: &str, command: &mut Command) -> Result<String, String> {
        let output = (self.about_this(path, command).output())
            .map_err(|e| format!("{}: {e}", Path::new(command.get_program()).display()))?;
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
    let release = folder.join(BUNDLED);
    release.join(system::PROGRAM).is_file().then_some(release)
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
