// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Where this app is on the machine, and whether it can be replaced there: a program unpacked from a release's archive,
//! or the whole `.app` on macOS, in a folder this user can write, or the file of an AppImage. What a package manager put
//! there is its own to replace (4rtofl/Gasho.Epic#2168), and so is what Windows Installer did, which the app asks to
//! (4rtofl/Gasho.Epic#2169).

use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::edition;

/// What a release replaces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    /// The program, or the `.app` it is in.
    pub target: PathBuf,
    /// The program in the `.app` (`Contents/MacOS/gasho-gpui`), when it is in one.
    pub inner: Option<PathBuf>,
    /// The package it came in, as [`INSTALLED_BY`] says: none for what was unpacked from a release's archive.
    pub package: Option<Package>,
}

/// The file beside the program in which a package says what it is (scripts/packages.ts): `apt`, `dnf`, `pacman` or
/// `brew`, `msi` (scripts/msi.ts), or `appimage` with the id of the AppImage in hex.
pub const INSTALLED_BY: &str = "installed-by";

/// How much of an AppImage's start its id is looked for in: its runtime, which has it, is smaller.
const RUNTIME: u64 = 2 << 20;

/// What the app was installed as on Linux, or on Windows by Windows Installer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Package {
    /// It runs from the AppImage that is the [`Place::target`].
    AppImage,
    Apt,
    Dnf,
    Pacman,
    Brew,
    /// Windows Installer put it there, and is given the next MSI ([`super::msi`]).
    Msi,
    /// An AppImage's files run from elsewhere than its file, or a package this version does not know.
    Unknown,
}

impl Package {
    /// What [`INSTALLED_BY`] says beside `program`, if it is there.
    fn of(program: &Path) -> Option<Self> {
        let said = fs::read_to_string(program.with_file_name(INSTALLED_BY)).ok()?;
        Some(match said.trim() {
            "apt" => Self::Apt,
            "dnf" => Self::Dnf,
            "pacman" => Self::Pacman,
            "brew" => Self::Brew,
            "msi" => Self::Msi,
            // Of an AppImage, more has to be known ([`Place::started`]).
            _ => Self::Unknown,
        })
    }

    /// The command that gets the newer version, where a package manager keeps the app.
    pub fn command(self) -> Option<String> {
        let name = edition::PACKAGE;
        Some(match self {
            Self::Apt => format!("sudo apt update && sudo apt install --only-upgrade {name}"),
            Self::Dnf => format!("sudo dnf upgrade --refresh {name}"),
            // Arch Linux has no upgrade of one package alone.
            Self::Pacman => "sudo pacman -Syu".into(),
            Self::Brew => format!("brew update && brew upgrade --cask {name}"),
            Self::AppImage | Self::Msi | Self::Unknown => return None,
        })
    }
}

/// Why this app is got by hand, and not replaced by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ByHand {
    /// Something else put it there, its folder cannot be written, or the release has no archive for it.
    Elsewhere,
    /// macOS runs an app a browser downloaded from a copy that cannot be written, until it is moved.
    Translocated,
    /// A package manager keeps it, and replaces it by its own command ([`Package::command`]).
    Package(Package),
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
        Ok(Self::started(&program, |name| std::env::var_os(name)))
    }

    /// The place of the app that runs as `program`, started with the environment `var`: [`Self::of`], or the file of the
    /// AppImage `program` is in. That is the one `APPIMAGE` names, when it is what the program runs from indeed, and not
    /// an AppImage that started it: `APPDIR`, where its files are, is the program's folder, and the file has the id near
    /// its start that [`INSTALLED_BY`] says.
    pub fn started(program: &Path, var: impl Fn(&str) -> Option<OsString>) -> Self {
        appimage(program, var).map_or_else(
            || Self::of(program),
            |target| Self {
                target,
                inner: None,
                package: Some(Package::AppImage),
            },
        )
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
                package: None,
            },
            None => Self {
                target: program.to_owned(),
                inner: None,
                package: Package::of(program),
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
    /// the other's place. Of an MSI's, beside the folder, which Windows Installer takes away only when it is empty.
    pub fn work(&self) -> PathBuf {
        let folder = match self.package {
            Some(Package::Msi) => self.folder().parent().unwrap_or(self.folder()),
            _ => self.folder(),
        };
        folder.join(format!(".{}-update", edition::APP_ID))
    }

    /// What the app's archive is called in `manifest.json`: `None` on a machine no release is for.
    pub fn platform(&self) -> Option<String> {
        let machine = match (std::env::consts::OS, std::env::consts::ARCH) {
            ("macos", "aarch64") => "darwin-arm64",
            ("linux", "x86_64") => "linux-x64",
            ("windows", "x86_64") => "windows-x64",
            _ => return None,
        };
        let kind = match (&self.inner, self.package) {
            (Some(_), _) => "-app",
            (None, Some(Package::AppImage)) => "-appimage",
            (None, Some(Package::Msi)) => "-msi",
            (None, _) => "",
        };
        Some(format!("{machine}{kind}"))
    }

    /// The program the person's own desktop entry is to start: none where the package has an entry of its own.
    pub fn menu_program(&self) -> Option<&Path> {
        matches!(self.package, None | Some(Package::AppImage)).then_some(&self.target)
    }

    /// Why it cannot be replaced here, if it cannot.
    pub fn by_hand(&self) -> Option<ByHand> {
        match self.package {
            None | Some(Package::AppImage) => {}
            Some(Package::Msi) => return None,
            Some(Package::Unknown) => return Some(ByHand::Elsewhere),
            Some(package) => return Some(ByHand::Package(package)),
        }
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
        // The folder an AppImage is in is the person's own.
        if self.package.is_some() {
            return None;
        }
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

/// The file of the AppImage that `program` runs from ([`Place::started`]).
fn appimage(program: &Path, var: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let said = fs::read_to_string(program.with_file_name(INSTALLED_BY)).ok()?;
    let id = said.trim().strip_prefix("appimage ")?;
    let id: Vec<u8> = (0..id.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(id.get(at..at + 2)?, 16).ok())
        .collect::<Option<_>>()
        .filter(|id: &Vec<u8>| id.len() == 16)?;
    let folder = PathBuf::from(var("APPDIR")?).canonicalize().ok()?;
    if program.parent() != Some(&folder) {
        return None;
    }
    let file = PathBuf::from(var("APPIMAGE")?).canonicalize().ok()?;
    let mut start = Vec::new();
    fs::File::open(&file).ok()?.take(RUNTIME).read_to_end(&mut start).ok()?;
    start.windows(id.len()).any(|bytes| bytes == id).then_some(file)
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
