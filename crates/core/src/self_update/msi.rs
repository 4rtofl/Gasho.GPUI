// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What an update asks of Windows Installer, where it keeps the app ([`super::place::Package::Msi`]): the release's MSI
//! (scripts/msi.ts) is for the user alone, and no administrator is asked for. It takes back what it did when it fails.

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

use crate::edition;

/// Takes the files out of `msi` into the folder `dir`, and installs nothing: the program among them.
pub fn take_out(msi: &Path, dir: &Path) -> io::Result<PathBuf> {
    msiexec(&["/a".into(), quoted("", msi), "/qn".into(), quoted("TARGETDIR=", dir)])?;
    Ok(dir.join("Programs").join(edition::NAME).join("gasho-gpui.exe"))
}

/// Puts the app in `msi` in the place of the one that is installed, and shows how far it is.
pub fn install(msi: &Path) -> io::Result<()> {
    msiexec(&["/i".into(), quoted("", msi), "/qb!-".into(), "/norestart".into()])
}

/// An argument as msiexec reads it, which takes no quotes around what is before the `=`.
fn quoted(name: &str, path: &Path) -> OsString {
    let mut arg = OsString::from(name);
    arg.push("\"");
    arg.push(path);
    arg.push("\"");
    arg
}

#[cfg(windows)]
fn msiexec(args: &[OsString]) -> io::Result<()> {
    use std::os::windows::process::CommandExt;

    /// Done, and a file that was in use goes once Windows starts again.
    const DONE: [i32; 3] = [0, 1641, 3010];
    let mut command = std::process::Command::new("msiexec.exe");
    for arg in args {
        command.raw_arg(arg);
    }
    let status = command.status()?;
    if status.code().is_some_and(|code| DONE.contains(&code)) {
        return Ok(());
    }
    Err(io::Error::other(format!("msiexec: {status}")))
}

#[cfg(not(windows))]
fn msiexec(_args: &[OsString]) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}
