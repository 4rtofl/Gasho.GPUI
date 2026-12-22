// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A file saved on this computer for another app to open (「別のアプリで開く」), and which files are not opened, since
//! opening them would run them.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use super::formats::extension;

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

/// Saves the file `name` by `save`, which is told where, for another app to open: where it is.
pub(super) fn keep<E: ToString>(name: &str, save: impl FnOnce(&Path) -> Result<u64, E>) -> Result<PathBuf, String> {
    let folder = new_folder().map_err(|e| format!("保存するフォルダーを作れませんでした: {e}"))?;
    let file = folder.join(local_name(name));
    save(&file).map_err(|e| e.to_string())?;
    // What is changed in it would not go back to the working server: the app that opens it says it cannot save there.
    if let Ok(found) = std::fs::metadata(&file) {
        let mut permissions = found.permissions();
        permissions.set_readonly(true);
        let _ = std::fs::set_permissions(&file, permissions);
    }
    Ok(file)
}

/// A new folder that only this person can read, in the OS's folder for temporary files, which the OS clears.
fn new_folder() -> io::Result<PathBuf> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    let folder = std::env::temp_dir().join(format!(
        "gasho-{}-{:x}-{}",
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
