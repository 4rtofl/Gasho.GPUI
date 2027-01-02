// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The app's icon (Gasho's or Gasho Canary's, [`crate::edition`]) where the OS shows the running app: the Dock and the app switcher on macOS, the taskbar and the app
//! switcher on Linux. Windows takes it from the exe (assets/windows/gasho.rc), and needs nothing here.
//!
//! On macOS, the Dock tile is given the picture at launch (`-[NSApplication setApplicationIconImage:]`). On Linux, the
//! shells find the icon by the desktop entry named as the windows' `app_id` (Wayland) and `WM_CLASS` (X11): the app
//! puts `<APP_ID>.desktop` and its icon under the user's data folder, `$XDG_DATA_HOME` or `~/.local/share`, writing
//! each only when it is missing or holds something else, as when the executable has moved. Where a package put the app,
//! the entry is the package's, and the app writes none (4rtofl/Gasho.Epic#2168); nor does another copy of it on that
//! machine ([`make_way`]).

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::{i18n, not_shown};

/// The windows' `app_id`, and the name of the desktop entry and of its icon: the build's own.
pub const APP_ID: &str = crate::edition::APP_ID;

/// The picture for Linux: `icon-512.png` cut to the hands, as gasho.ico is, at 256 px (REUSE.toml says how).
pub const LINUX_ICON: &[u8] = crate::edition::LINUX_ICON;

/// The picture for the Dock: the same hands at about 80% of the side, in the margin Apple's icons keep.
pub const MAC_ICON: &[u8] = crate::edition::MAC_ICON;

/// The icon's folder in the hicolor theme, by `LINUX_ICON`'s size.
const ICON_SIZE_DIR: &str = "256x256";

/// Gives the running app its icon, where the OS needs the app to do it: on macOS at once, on the main thread; on Linux
/// on a thread of its own, so that the files never hold up the window. What fails is told on stderr, and the app goes
/// on with the OS's own icon. On Linux, the entry starts `program`; without one, what installed the app has its own.
pub fn show(program: Option<PathBuf>) {
    #[cfg(not(target_os = "linux"))]
    drop(program);
    #[cfg(target_os = "macos")]
    show_on_dock();
    #[cfg(target_os = "linux")]
    std::thread::Builder::new()
        .name("app-icon".into())
        .spawn(move || {
            if let Err(e) = install_here(program.as_deref()) {
                eprintln!("アプリのアイコンをデスクトップに登録できませんでした: {e}");
            }
        })
        .map(drop)
        .unwrap_or_else(|e| eprintln!("アプリのアイコンをデスクトップに登録できませんでした: {e}"));
}

/// The user's data folder, as the XDG Base Directory spec has it, reading the environment through `var`: `$XDG_DATA_HOME`
/// when it is an absolute path, else `$HOME/.local/share`. `None` when neither is there.
pub fn data_dir(var: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let var = |name: &str| var(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    var("XDG_DATA_HOME")
        .filter(|dir| dir.is_absolute())
        .or_else(|| Some(var("HOME")?.join(".local").join("share")))
}

/// Where the desktop entry goes under the data folder `data`.
pub fn desktop_entry_path(data: &Path) -> PathBuf {
    entry_path_of(data, APP_ID)
}

/// Where the icon goes under the data folder `data`.
pub fn icon_path(data: &Path) -> PathBuf {
    icon_path_of(data, APP_ID)
}

fn entry_path_of(data: &Path, app_id: &str) -> PathBuf {
    data.join("applications").join(format!("{app_id}.desktop"))
}

fn icon_path_of(data: &Path, app_id: &str) -> PathBuf {
    data.join("icons")
        .join("hicolor")
        .join(ICON_SIZE_DIR)
        .join("apps")
        .join(format!("{app_id}.png"))
}

/// Gasho Canary where Gasho's executable was replaced by it (the releases before 4rtofl/Gasho.Epic#1017 build one
/// app): takes away the desktop entry and the icon Gasho wrote under the data folder `data`, when that entry starts
/// `exe`, so that the menu lists the app once. A Gasho installed elsewhere keeps its own. Gasho takes away nothing.
/// Whether it took the entry away.
pub fn remove_replaced(data: &Path, exe: &Path) -> io::Result<bool> {
    let Some(old) = crate::edition::REPLACES_APP_ID else {
        return Ok(false);
    };
    remove_entry_of(data, old, exe)
}

/// Takes away the desktop entry of `app_id` under `data`, and its icon, if it starts `exe`. Whether it did.
fn remove_entry_of(data: &Path, app_id: &str, exe: &Path) -> io::Result<bool> {
    let Some(exec) = exe.to_str().and_then(exec_value) else {
        return Ok(false);
    };
    let entry = entry_path_of(data, app_id);
    let text = match fs::read_to_string(&entry) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e),
    };
    if !text
        .lines()
        .any(|line| line.strip_prefix("Exec=") == Some(exec.as_str()))
    {
        return Ok(false);
    }
    fs::remove_file(&entry)?;
    if let Err(e) = fs::remove_file(icon_path_of(data, app_id))
        && e.kind() != io::ErrorKind::NotFound
    {
        return Err(e);
    }
    Ok(true)
}

/// Takes away the desktop entry and the icon the app wrote under the data folder `data` when the program that entry starts
/// is gone: it would come before the one a package has of the same name, and start nothing. Whether it took it away.
pub fn remove_gone(data: &Path) -> io::Result<bool> {
    let entry = desktop_entry_path(data);
    let text = match fs::read_to_string(&entry) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e),
    };
    let value = |key: &str| text.lines().find_map(|line| line.strip_prefix(key)?.strip_prefix('='));
    // The versions before had no `TryExec`; an `Exec` with a character that is quoted is not told apart.
    let program = value("TryExec")
        .map(|path| path.replace("\\\\", "\\"))
        .or_else(|| value("Exec").map(|path| path.replace("%%", "%")))
        .map(PathBuf::from)
        .filter(|path| path.is_absolute());
    if program.is_none_or(|path| path.exists()) {
        return Ok(false);
    }
    fs::remove_file(&entry)?;
    match fs::remove_file(icon_path(data)) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(true),
    }
}

/// The system's data folders, as the XDG Base Directory spec has them, reading the environment through `var`.
pub fn system_data_dirs(var: impl Fn(&str) -> Option<OsString>) -> Vec<PathBuf> {
    let dirs = var("XDG_DATA_DIRS")
        .filter(|dirs| !dirs.is_empty())
        .unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    std::env::split_paths(&dirs).filter(|dir| dir.is_absolute()).collect()
}

/// Where a package of the system (apt, dnf, pacman) has an entry of the app, in one of the folders `system`: takes away the
/// one the app wrote under `data` for `exe`, or for a program that is gone. Of the two, which have one name, the menus show
/// the person's own alone, and neither once its program is gone. Another copy's is left to that copy. Whether a package
/// has one: `exe` then writes none.
pub fn make_way(data: &Path, system: &[PathBuf], exe: &Path) -> io::Result<bool> {
    if !system.iter().any(|dir| desktop_entry_path(dir).is_file()) {
        return Ok(false);
    }
    if !remove_entry_of(data, APP_ID, exe)? {
        remove_gone(data)?;
    }
    Ok(true)
}

/// The name of the desktop entry to show a notification by, and the icon's file if there is one: the first there is in the
/// data folders `dirs`, by the app's own name, then by the one Homebrew's have (scripts/app.ts, `homebrewId`).
pub fn notified_as(dirs: &[PathBuf]) -> (String, Option<PathBuf>) {
    let homebrew = format!("{APP_ID}-homebrew");
    [APP_ID, homebrew.as_str()]
        .into_iter()
        .find_map(|id| {
            let icon = dirs
                .iter()
                .map(|dir| icon_path_of(dir, id))
                .find(|icon| icon.is_file())?;
            Some((id.to_owned(), Some(icon)))
        })
        .unwrap_or_else(|| (APP_ID.to_owned(), None))
}

/// The desktop entry that starts `exe`, listed while `exe` is there. `None` when `exe` cannot be written in one (not UTF-8, or a control character).
pub fn desktop_entry(exe: &Path) -> Option<String> {
    let exec = exec_value(exe.to_str()?)?;
    let there = exe.to_str()?.replace('\\', "\\\\");
    let name = crate::edition::NAME;
    Some(format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name={name}\n\
         Comment={comment}\n\
         Exec={exec}\n\
         TryExec={there}\n\
         Icon={APP_ID}\n\
         StartupWMClass={APP_ID}\n\
         Terminal=false\n\
         Categories=Development;\n",
        comment = i18n::text_with("app-desktop-comment", [("name", name.into())]),
    ))
}

/// `path` as the program of an `Exec` key: quoted when it holds a character the Desktop Entry spec reserves, with `"`,
/// `` ` ``, `$` and `\` escaped by a `\` inside the quotes, and each `\` then doubled as in any string value (a `$` is
/// `\\$`, a `\` is `\\\\`, as the spec spells them); `%` doubled for the field codes. `None` for a control character,
/// which a value cannot hold.
fn exec_value(path: &str) -> Option<String> {
    const RESERVED: &[char] = &[
        ' ', '\t', '"', '\'', '\\', '>', '<', '~', '|', '&', ';', '$', '*', '?', '#', '(', ')', '`',
    ];
    if path.chars().any(char::is_control) {
        return None;
    }
    let path = path.replace('%', "%%");
    if !path.contains(RESERVED) {
        return Some(path);
    }
    let mut quoted = String::from("\"");
    for c in path.chars() {
        match c {
            '"' | '`' | '$' => quoted.extend(['\\', '\\', c]),
            '\\' => quoted.push_str("\\\\\\\\"),
            c => quoted.push(c),
        }
    }
    quoted.push('"');
    Some(quoted)
}

/// What [`install`] wrote.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Installed {
    pub desktop_entry: bool,
    pub icon: bool,
}

/// Puts the icon and the desktop entry that starts `exe` under the data folder `data`, each only when it is missing or
/// holds something else. The icon goes first, so that the shell finds it once it reads the entry.
pub fn install(data: &Path, exe: &Path) -> io::Result<Installed> {
    let entry = desktop_entry(exe).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            not_shown!(format!(
                "実行ファイルの場所をデスクトップのエントリーに書けません: {}",
                exe.display()
            )),
        )
    })?;
    let icon = write_if_changed(&icon_path(data), LINUX_ICON)?;
    let desktop_entry = write_if_changed(&desktop_entry_path(data), entry.as_bytes())?;
    Ok(Installed { desktop_entry, icon })
}

/// Writes `bytes` to `path` unless it holds them already, through a file beside it renamed over it, so that a reader
/// never sees half of it. Whether it wrote.
pub(crate) fn write_if_changed(path: &Path, bytes: &[u8]) -> io::Result<bool> {
    match fs::read(path) {
        Ok(old) if old == bytes => return Ok(false),
        Ok(_) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    let dir = path
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(dir)?;
    let mut name = OsString::from(".");
    name.push(path.file_name().unwrap_or_default());
    name.push(format!(".{}.tmp", std::process::id()));
    let temp = dir.join(name);
    fs::write(&temp, bytes)
        .and_then(|()| fs::rename(&temp, path))
        .inspect_err(|_| {
            fs::remove_file(&temp).ok();
        })?;
    Ok(true)
}

/// [`install`] for `program`, under this user's data folder, unless it is to [`make_way`]; without one, [`remove_gone`].
#[cfg(target_os = "linux")]
fn install_here(program: Option<&Path>) -> io::Result<()> {
    let data = data_dir(|name| std::env::var_os(name)).ok_or_else(|| {
        let error = not_shown!("XDG_DATA_HOME も HOME もありません");
        io::Error::new(io::ErrorKind::NotFound, error)
    })?;
    let Some(exe) = program else {
        return remove_gone(&data).map(drop);
    };
    // Replaced while it runs, the executable is named " (deleted)" by Linux: the entry would start nothing.
    if !exe.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            not_shown!(format!("実行ファイルが見つかりません: {}", exe.display())),
        ));
    }
    if !make_way(&data, &system_data_dirs(|name| std::env::var_os(name)), exe)? {
        install(&data, exe)?;
    }
    remove_replaced(&data, exe)?;
    Ok(())
}

/// Gives the Dock tile and the app switcher `MAC_ICON`, for as long as the app runs.
#[cfg(target_os = "macos")]
#[expect(
    unexpected_cfgs,
    reason = "objc 0.2's `class!` and `msg_send!` test `feature = \"cargo-clippy\"`, which Cargo no longer sets"
)]
fn show_on_dock() {
    use objc::runtime::{NO, Object};
    use objc::{class, msg_send, sel, sel_impl};

    // SAFETY: the data wraps `MAC_ICON`, which is static and never freed by it (`freeWhenDone: NO`); the image reads it
    // and is released after `setApplicationIconImage:`, which retains it. `+[NSApplication sharedApplication]` returns
    // the app, which gpui has made and never releases. Each message is sent with the types AppKit declares, on the main
    // thread, where gpui calls the app's start.
    unsafe {
        let data: *mut Object = msg_send![class!(NSData), alloc];
        let data: *mut Object = msg_send![data, initWithBytesNoCopy: MAC_ICON.as_ptr() as *mut std::ffi::c_void
            length: MAC_ICON.len()
            freeWhenDone: NO];
        let image: *mut Object = msg_send![class!(NSImage), alloc];
        let image: *mut Object = msg_send![image, initWithData: data];
        let _: () = msg_send![data, release];
        if image.is_null() {
            eprintln!("Dock のアイコンの絵を読めませんでした");
            return;
        }
        let app: *mut Object = msg_send![class!(NSApplication), sharedApplication];
        let _: () = msg_send![app, setApplicationIconImage: image];
        let _: () = msg_send![image, release];
    }
}
