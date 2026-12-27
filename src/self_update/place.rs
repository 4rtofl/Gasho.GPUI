// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Where this app is on the machine, and whether it can be replaced there: a program unpacked from a release's archive,
//! or the whole `.app` on macOS, in a folder this user can write.

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use crate::edition;

/// What a release replaces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    /// The program, or the `.app` it is in.
    pub target: PathBuf,
    /// The program in the `.app` (`Contents/MacOS/gasho-gpui`), when it is in one.
    pub inner: Option<PathBuf>,
}

/// Why this app is got by hand, and not replaced by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ByHand {
    /// Something else put it there, its folder cannot be written, or the release has no archive for it.
    Elsewhere,
    /// macOS runs an app a browser downloaded from a copy that cannot be written, until it is moved.
    Translocated,
}

/// Folders whose programs a package manager puts and replaces.
const MANAGED: &[&str] = &["Cellar", "Caskroom", "scoop", "snap", "WindowsApps"];

impl Place {
    /// Where this app is.
    pub fn here() -> io::Result<Self> {
        let program = std::env::current_exe()?;
        // The command is a link to the program (Gasho.Installer's ~/.local/bin/gasho-gpui). On Windows there is none,
        // and `canonicalize` would give the path another form.
        #[cfg(unix)]
        let program = program.canonicalize()?;
        Ok(Self::of(&program))
    }

    /// The place of the app whose program is at `program`.
    pub fn of(program: &Path) -> Self {
        let app = program.ancestors().nth(3).filter(|app| {
            app.extension() == Some(OsStr::new("app"))
                && program.parent().is_some_and(|dir| dir.ends_with("Contents/MacOS"))
        });
        match app {
            Some(app) => Self {
                target: app.to_owned(),
                inner: program.strip_prefix(app).ok().map(Path::to_owned),
            },
            None => Self {
                target: program.to_owned(),
                inner: None,
            },
        }
    }

    /// The program to run.
    pub fn program(&self) -> PathBuf {
        self.program_in(&self.target)
    }

    /// The program of `target`, another of the same kind.
    pub fn program_in(&self, target: &Path) -> PathBuf {
        match &self.inner {
            Some(inner) => target.join(inner),
            None => target.to_owned(),
        }
    }

    pub fn folder(&self) -> &Path {
        self.target
            .parent()
            .filter(|dir| !dir.as_os_str().is_empty())
            .unwrap_or(Path::new("."))
    }

    /// Where an update is made ready and the version before is kept: beside the app, so that each is only renamed into
    /// the other's place.
    pub fn work(&self) -> PathBuf {
        self.folder().join(format!(".{}-update", edition::APP_ID))
    }

    /// What the app's archive is called in `manifest.json`: `None` on a machine no release is for.
    pub fn platform(&self) -> Option<String> {
        let machine = match (std::env::consts::OS, std::env::consts::ARCH) {
            ("macos", "aarch64") => "darwin-arm64",
            ("linux", "x86_64") => "linux-x64",
            ("windows", "x86_64") => "windows-x64",
            _ => return None,
        };
        Some(format!("{machine}{}", if self.inner.is_some() { "-app" } else { "" }))
    }

    /// Why it cannot be replaced here, if it cannot.
    pub fn by_hand(&self) -> Option<ByHand> {
        let within = |name: &str| self.target.components().any(|c| c == Component::Normal(name.as_ref()));
        if within("AppTranslocation") {
            return Some(ByHand::Translocated);
        }
        if MANAGED.iter().any(|name| within(name)) || self.target.starts_with("/nix/store") || !self.writable() {
            return Some(ByHand::Elsewhere);
        }
        None
    }

    /// Whether the app can be renamed away and another put in its place.
    fn writable(&self) -> bool {
        let probe = self
            .folder()
            .join(format!(".{}-{}.probe", edition::APP_ID, std::process::id()));
        let made = fs::OpenOptions::new().write(true).create_new(true).open(&probe).is_ok();
        made && fs::remove_file(&probe).is_ok() && (self.inner.is_none() || may_write(&self.target))
    }

    /// The file Gasho.Installer holds a lock on while it replaces the app ([`super::replace`]), and has it replaced by
    /// nothing else meanwhile (its `release::gpui_lock`): `<folder>.lock` beside the folder it put the program in, which
    /// has a file with the version ([`INSTALLED_VERSION`]); for a `.app`, the one beside the folder a program would be in.
    pub fn installer_lock(&self) -> Option<PathBuf> {
        if self.inner.is_none() {
            let folder = self.folder();
            let mut name = folder.file_name()?.to_owned();
            name.push(".lock");
            return self.installed_version().is_file().then(|| folder.with_file_name(name));
        }
        if !cfg!(target_os = "macos") {
            return None;
        }
        let gasho = crate::app_icon::data_dir(|name| std::env::var_os(name))?.join("gasho");
        gasho.is_dir().then(|| gasho.join("gpui.lock"))
    }

    /// The file beside the program in which Gasho.Installer says the version it put there.
    pub fn installed_version(&self) -> PathBuf {
        self.folder().join("version")
    }
}

/// Whether this user can write in the folder `dir`, asked without writing in it: a file more in a `.app` breaks its
/// signature.
#[cfg(unix)]
fn may_write(dir: &Path) -> bool {
    use std::os::unix::ffi::OsStrExt;

    let Ok(path) = std::ffi::CString::new(dir.as_os_str().as_bytes()) else {
        return false;
    };
    // SAFETY: `path` is a string that ends in a NUL and lives through the call, which only reads it.
    unsafe { libc::access(path.as_ptr(), libc::W_OK) == 0 }
}

#[cfg(not(unix))]
fn may_write(_dir: &Path) -> bool {
    true
}
