// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A file saved on this computer for another app to open (「別のアプリで開く」), taken away once it is no longer used, and
//! which files are not opened, since opening them would run them.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use gasho_gpui::hub::STAGED;
use gasho_gpui::i18n;
use gpui::App;

use super::super::default_download_dir;
use super::formats::extension;

/// What the name of each folder a file is saved in begins with ([`new_folder`]).
const FOLDER: &str = "gasho-opened-";

/// The longest name a file is saved by. Linux and macOS take 255 bytes. Windows takes 260 characters for the whole path
/// where it opens a file, of which the folder takes about 100.
const LONGEST: usize = if cfg!(windows) { 150 } else { 250 };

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
    "au3",
    "bat",
    "chm",
    "cmd",
    "com",
    "cpl",
    "deskthemepack",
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
    "ppkg",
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
    "wsb",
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
    "flatpakrepo",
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
    "rbw",
    "sh",
    "tcl",
    "zsh",
];

/// Whether opening the file `name` would run it. It is asked of the name the file is saved by ([`local_name`]).
pub(super) fn is_program(name: &str) -> bool {
    extension(name).is_some_and(|extension| PROGRAMS.iter().any(|program| extension.eq_ignore_ascii_case(program)))
}

/// `name` as every OS can save it: Windows takes neither some characters nor a dot or a space at the end, which it drops
/// (`a.exe.` is then `a.exe`), and has names of its own for its devices. A name too long for one is [`shortened`].
pub(super) fn local_name(name: &str) -> String {
    let name: String = name
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    let name = shortened(name);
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

/// `name` cut to what every OS takes ([`LONGEST`]), before its extension, by which the app that opens it is found.
fn shortened(name: String) -> String {
    let size = |c: char| if cfg!(windows) { c.len_utf16() } else { c.len_utf8() };
    let long = |text: &str| text.chars().map(size).sum::<usize>();
    if long(&name) <= LONGEST {
        return name;
    }
    // What follows the last dot of a sentence is no extension.
    let extension = extension(&name)
        .filter(|extension| long(extension) <= 32)
        .map(|extension| format!(".{extension}"))
        .unwrap_or_default();
    let room = LONGEST - long(&extension);
    let mut taken = 0;
    let start: String = name
        .chars()
        .take_while(|&c| {
            taken += size(c);
            taken <= room
        })
        .collect();
    start + &extension
}

/// Saves the file `name` by `save`, which is told where, for another app to open: where it is. Those saved before go
/// first, once unused.
pub(super) fn keep<E: ToString>(name: &str, save: impl FnOnce(&Path) -> Result<u64, E>) -> Result<PathBuf, String> {
    clear_unused();
    let temp = std::env::temp_dir();
    let place = if cfg!(target_os = "linux") {
        place_among(Path::new("/var/lib/snapd/desktop/applications"), downloads(), temp)
    } else {
        temp
    };
    keep_in(&place, name, save)
}

/// Where a file is kept on Linux: in `temp`, the folder of temporary files, unless `apps`, where the snaps' launchers
/// are, has any. An app installed as a snap has a `/tmp` of its own, and finds only what is in the home folder: a file
/// for it is kept in `downloads`.
pub(super) fn place_among(apps: &Path, downloads: PathBuf, temp: PathBuf) -> PathBuf {
    let mut apps = std::fs::read_dir(apps).into_iter().flatten().flatten();
    if apps.any(|app| app.path().extension().is_some_and(|extension| extension == "desktop")) {
        downloads
    } else {
        temp
    }
}

/// The folder of downloads, on Linux.
fn downloads() -> PathBuf {
    let folder = |name: &str| {
        std::env::var_os(name)
            .map(PathBuf::from)
            .filter(|folder| folder.is_absolute())
    };
    folder("HOME")
        .and_then(|home| {
            let config = folder("XDG_CONFIG_HOME").unwrap_or_else(|| home.join(".config"));
            downloads_of(&std::fs::read_to_string(config.join("user-dirs.dirs")).ok()?, &home)
        })
        .filter(|downloads| downloads.is_dir())
        .unwrap_or_else(default_download_dir)
}

/// The folder of downloads that `dirs` has, the text of `user-dirs.dirs`, for the home folder `home`: a desktop makes it
/// by its name in the person's language.
pub(super) fn downloads_of(dirs: &str, home: &Path) -> Option<PathBuf> {
    let quoted = dirs.lines().find_map(|line| {
        let quoted = line.trim().strip_prefix("XDG_DOWNLOAD_DIR=")?;
        quoted.strip_prefix('"')?.strip_suffix('"')
    })?;
    let (folder, rest) = match quoted.strip_prefix("$HOME") {
        Some(rest) => (home, rest.trim_start_matches('/')),
        None if quoted.starts_with('/') => (Path::new(""), quoted),
        None => return None,
    };
    // As in a shell, a backslash is before what is to be taken as it is.
    let mut chars = rest.chars();
    let mut name = String::new();
    while let Some(c) = chars.next() {
        name.extend(if c == '\\' { chars.next() } else { Some(c) });
    }
    Some(folder.join(name))
}

/// Has the app the OS has for `file` open it.
pub(super) fn open(file: &Path, cx: &App) {
    // Without a desktop environment, `xdg-open` ends only as the app it opened does. gpui's own way has one of the few
    // threads of its background tasks wait for that.
    #[cfg(all(target_os = "linux", not(test)))]
    {
        let mut open = std::process::Command::new("xdg-open");
        open.arg(file);
        if let Some(environment) = cx.graphical_environment() {
            environment.apply_to(&mut open);
        }
        std::thread::spawn(move || open.status());
    }
    #[cfg(not(all(target_os = "linux", not(test))))]
    cx.open_with_system(file);
}

/// Takes away the files kept for other apps, wherever they are, and no longer used.
pub(super) fn clear_unused() {
    let now = SystemTime::now();
    sweep(&std::env::temp_dir(), now);
    // macOS would ask the person whether the app may look there.
    if cfg!(target_os = "linux") {
        sweep(&downloads(), now);
    }
}

/// As [`keep`], in the folder `temp`.
pub(super) fn keep_in<E: ToString>(
    temp: &Path,
    name: &str,
    save: impl FnOnce(&Path) -> Result<u64, E>,
) -> Result<PathBuf, String> {
    let folder =
        new_folder(temp).map_err(|e| i18n::text_with("viewer-folder-not-made", [("error", e.to_string().into())]))?;
    let file = folder.join(local_name(name));
    if let Err(error) = save(&file) {
        let _ = std::fs::remove_dir_all(&folder);
        return Err(error.to_string());
    }
    // By this it is told, once it goes, from what is put beside it or in its place. One it cannot be set on stays.
    if let Some(mark) = mark(&folder) {
        let _ = std::fs::File::options()
            .write(true)
            .open(&file)
            .and_then(|file| file.set_modified(mark));
    }
    // What is changed in it would not go back to the working server: the app that opens it says it cannot save there.
    if let Ok(found) = std::fs::metadata(&file) {
        let mut permissions = found.permissions();
        permissions.set_readonly(true);
        let _ = std::fs::set_permissions(&file, permissions);
    }
    Ok(file)
}

/// Takes away the files saved in the folders in `temp` that [`new_folder`] made, once not used for [`UNUSED`] by `now`.
/// One that cannot be taken away stays for the next time.
pub(super) fn sweep(temp: &Path, now: SystemTime) {
    for entry in std::fs::read_dir(temp).into_iter().flatten().flatten() {
        // A link is not a folder here, wherever it goes.
        if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            continue;
        }
        let folder = entry.path();
        let Some(mark) = mark(&folder) else {
            continue;
        };
        if last_used(&folder).is_ok_and(|last| now.duration_since(last).is_ok_and(|since| since > UNUSED)) {
            take_away(&folder, mark);
        }
    }
}

/// Takes away the file saved in `folder`, which has the time `mark`, or what had come of it as the app ended, and the
/// folder with it unless something else is in it: what an app unpacked there or the person saved there is theirs.
fn take_away(folder: &Path, mark: SystemTime) {
    let (staged, others): (Vec<_>, Vec<_>) = (std::fs::read_dir(folder).into_iter().flatten().flatten())
        .partition(|entry| entry.file_name().to_string_lossy().starts_with(STAGED));
    for entry in staged {
        let _ = std::fs::remove_file(entry.path());
    }
    let saved: Vec<PathBuf> = (others.into_iter())
        .filter(|entry| {
            (entry.metadata()).is_ok_and(|found| found.is_file() && found.modified().is_ok_and(|at| at == mark))
        })
        .map(|entry| entry.path())
        .collect();
    // A copy of it can have its time too, and neither is told from the other.
    if let [file] = &saved[..] {
        let _ = std::fs::remove_file(file);
    }
    // It fails while something is in the folder.
    let _ = std::fs::remove_dir(folder);
}

/// The time given to the file saved in `folder`, for a folder that [`new_folder`] made: when it was made, to the even
/// second, which every file system keeps as it is.
fn mark(folder: &Path) -> Option<SystemTime> {
    let numbers = folder.file_name()?.to_str()?.strip_prefix(FOLDER)?;
    let hex = |number: &str| !number.is_empty() && number.bytes().all(|b| b.is_ascii_hexdigit());
    let numbers: Vec<&str> = numbers.split('-').collect();
    let [process, made, nth] = numbers[..] else {
        return None;
    };
    if ![process, made, nth].into_iter().all(hex) {
        return None;
    }
    let seconds = u128::from_str_radix(made, 16).ok()? / 1_000_000_000;
    UNIX_EPOCH.checked_add(Duration::from_secs(u64::try_from(seconds / 2 * 2).ok()?))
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
