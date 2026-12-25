// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A file saved on this computer for another app to open (「別のアプリで開く」), taken away once it is no longer used, and
//! which files are not opened, since opening them would run them.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::formats::extension;

/// What the name of each folder a file is saved in begins with ([`new_folder`]).
const FOLDER: &str = "gasho-opened-";

/// How long a file stays after it was last read, as far as the OS keeps that. No OS tells whether an app is done with a
/// file, and a document stays open for days. On macOS and Linux, an app that has it open for longer goes on with it all
/// the same; on Windows, most apps keep a file they have open from being taken away.
const UNUSED: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// The extensions of the files that some OS runs, or installs something from, as they are opened. They are the same on
/// every OS: a file is no safer to open for being made for another.
const PROGRAMS: &[&str] = &[
    // Windows
    "ahk",
    "appinstaller",
    "application",
    "appref-ms",
    "appx",
    "appxbundle",
    "bat",
    "chm",
    "cmd",
    "com",
    "cpl",
    "diagcab",
    "exe",
    "gadget",
    "hta",
    "inf",
    "jse",
    "library-ms",
    "lnk",
    "msc",
    "msi",
    "msix",
    "msixbundle",
    "msp",
    "mst",
    "msu",
    "pif",
    "ps1",
    "psd1",
    "psm1",
    "reg",
    "scf",
    "scr",
    "sct",
    "search-ms",
    "searchconnector-ms",
    "settingcontent-ms",
    "theme",
    "themepack",
    "url",
    "vb",
    "vbe",
    "vbs",
    "ws",
    "wsc",
    "wsf",
    "wsh",
    "xll",
    // macOS
    "action",
    "app",
    "applescript",
    "command",
    "dmg",
    "fileloc",
    "inetloc",
    "mobileconfig",
    "mpkg",
    "pkg",
    "prefpane",
    "scpt",
    "scptd",
    "terminal",
    "tool",
    "webloc",
    "workflow",
    // Linux
    "appimage",
    "deb",
    "desktop",
    "flatpak",
    "flatpakref",
    "rpm",
    "run",
    "snap",
    // The scripts and the programs of any
    "bash",
    "csh",
    "fish",
    "jar",
    "jnlp",
    "js",
    "ksh",
    "mjs",
    "pl",
    "py",
    "pyc",
    "pyw",
    "pyz",
    "pyzw",
    "rb",
    "sh",
    "tcl",
    "zsh",
];

/// Whether opening the file `name` would run it. It is asked of the name the file is saved by ([`local_name`]).
pub(super) fn is_program(name: &str) -> bool {
    extension(name).is_some_and(|extension| PROGRAMS.iter().any(|program| extension.eq_ignore_ascii_case(program)))
}

/// `name` as every OS can save it: Windows takes neither some characters nor a dot or a space at the end, which it drops
/// (`a.exe.` is then `a.exe`), and has names of its own for its devices.
pub(super) fn local_name(name: &str) -> String {
    let name: String = name
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    let name = name.trim_end_matches(['.', ' ']);
    if name.is_empty() {
        return "file".into();
    }
    let stem = name.split('.').next().unwrap_or_default().trim_end();
    let device = ["con", "prn", "aux", "nul"]
        .iter()
        .any(|d| stem.eq_ignore_ascii_case(d))
        || stem.len() == 4
            && stem.is_ascii()
            && ["com", "lpt"].iter().any(|d| stem[..3].eq_ignore_ascii_case(d))
            && stem.ends_with(|c: char| c.is_ascii_digit());
    if device { format!("_{name}") } else { name.to_owned() }
}

/// Saves the file `name` by `save`, which is told where, for another app to open: where it is. Those saved before go
/// first, once unused.
pub(super) fn keep<E: ToString>(name: &str, save: impl FnOnce(&Path) -> Result<u64, E>) -> Result<PathBuf, String> {
    let temp = std::env::temp_dir();
    sweep(&temp, SystemTime::now());
    keep_in(&temp, name, save)
}

/// As [`keep`], in the folder `temp`.
pub(super) fn keep_in<E: ToString>(
    temp: &Path,
    name: &str,
    save: impl FnOnce(&Path) -> Result<u64, E>,
) -> Result<PathBuf, String> {
    let folder = new_folder(temp).map_err(|e| format!("保存するフォルダーを作れませんでした: {e}"))?;
    let file = folder.join(local_name(name));
    if let Err(error) = save(&file) {
        let _ = std::fs::remove_dir_all(&folder);
        return Err(error.to_string());
    }
    // What is changed in it would not go back to the working server: the app that opens it says it cannot save there.
    if let Ok(found) = std::fs::metadata(&file) {
        let mut permissions = found.permissions();
        permissions.set_readonly(true);
        let _ = std::fs::set_permissions(&file, permissions);
    }
    Ok(file)
}

/// Takes away the folders in `temp` that [`new_folder`] made and whose file has not been used for [`UNUSED`] by `now`.
/// One that cannot be taken away stays for the next time.
pub(super) fn sweep(temp: &Path, now: SystemTime) {
    for entry in std::fs::read_dir(temp).into_iter().flatten().flatten() {
        // A link is not a folder here, wherever it goes.
        let made_here =
            entry.file_type().is_ok_and(|kind| kind.is_dir()) && entry.file_name().to_str().is_some_and(is_folder_name);
        if !made_here {
            continue;
        }
        let path = entry.path();
        if last_used(&path).is_ok_and(|last| now.duration_since(last).is_ok_and(|since| since > UNUSED)) {
            let _ = std::fs::remove_dir_all(path);
        }
    }
}

/// Whether [`new_folder`] gives a folder the name `name`.
fn is_folder_name(name: &str) -> bool {
    let Some(numbers) = name.strip_prefix(FOLDER) else {
        return false;
    };
    let hex = |number: &str| !number.is_empty() && number.bytes().all(|b| b.is_ascii_hexdigit());
    numbers.split('-').count() == 3 && numbers.split('-').all(hex)
}

/// When what is in `folder` was last written or read.
fn last_used(folder: &Path) -> io::Result<SystemTime> {
    let mut last = std::fs::metadata(folder)?.modified()?;
    for entry in std::fs::read_dir(folder)? {
        let file = entry?.metadata()?;
        last = last.max(file.modified()?).max(file.accessed().unwrap_or(last));
    }
    Ok(last)
}

/// A new folder in `temp` that only this person can read.
fn new_folder(temp: &Path) -> io::Result<PathBuf> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    let folder = temp.join(format!(
        "{FOLDER}{}-{:x}-{}",
        std::process::id(),
        now.as_nanos(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    // Both fail when there is one already, which someone else may have put there.
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut std::fs::DirBuilder::new(), 0o700).create(&folder)?;
    #[cfg(not(unix))]
    std::fs::create_dir(&folder)?;
    Ok(folder)
}
