// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Unpacks a release's archive into an empty folder. It has files and folders alone (scripts/pack.ts, scripts/app.ts):
//! one with a link, or with a path that leaves the folder, is refused.

use std::fs::{self, File};
use std::io::{self, BufReader, Read, Seek};
use std::path::{Path, PathBuf};

use crate::i18n;

/// Unpacks `archive` (a `.zip`, else a `.tar.gz`) into `dir`, which is empty.
pub fn unpack(archive: &Path, dir: &Path) -> io::Result<()> {
    let file = BufReader::new(File::open(archive)?);
    if archive.extension().is_none_or(|e| e != "zip") {
        return unpack_tar(flate2::read::GzDecoder::new(file), dir);
    }
    let mut zip = zip::ZipArchive::new(file)?;
    check_zip(&mut zip)?;
    // As it was zipped, with what macOS keeps beside the files: the `.app` stays as it was signed.
    #[cfg(target_os = "macos")]
    if (0..zip.len()).any(|i| {
        zip.name_for_index(i)
            .is_some_and(|n| n.is_ok_and(|n| n.contains(".app/")))
    }) {
        return ditto(archive, dir);
    }
    unpack_zip(&mut zip, dir)
}

/// The path `name` says inside the folder, of plain names alone.
fn inside(name: &str) -> io::Result<PathBuf> {
    let plain = |part: &str| !matches!(part, "" | "." | "..") && !part.contains(['\\', ':', '\0']);
    let path = name.strip_suffix('/').unwrap_or(name);
    if path.split('/').all(plain) {
        Ok(path.split('/').collect())
    } else {
        Err(refused(name))
    }
}

fn refused(name: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        i18n::text_with("app-update-bad-path", [("path", name.into())]),
    )
}

/// Refuses a zip with anything but files and folders inside the folder it is unpacked into.
fn check_zip<R: Read + Seek>(zip: &mut zip::ZipArchive<R>) -> io::Result<()> {
    for at in 0..zip.len() {
        let entry = zip.by_index(at)?;
        let name = entry.name()?.into_owned();
        inside(&name)?;
        // The kind of file in the Unix mode, when the zip says one: a file (0o100000) or a folder (0o040000).
        let kind = entry.unix_mode().unwrap_or_default() & 0o170000;
        if entry.is_symlink() || !matches!(kind, 0 | 0o100000 | 0o040000) {
            return Err(refused(&name));
        }
    }
    Ok(())
}

fn unpack_zip<R: Read + Seek>(zip: &mut zip::ZipArchive<R>, dir: &Path) -> io::Result<()> {
    for at in 0..zip.len() {
        let mut entry = zip.by_index(at)?;
        let path = dir.join(inside(&entry.name()?)?);
        if entry.is_dir() {
            fs::create_dir_all(path)?;
        } else {
            let mode = entry.unix_mode();
            write(&mut entry, &path, mode)?;
        }
    }
    Ok(())
}

fn unpack_tar(archive: impl Read, dir: &Path) -> io::Result<()> {
    let mut archive = tar::Archive::new(archive);
    for entry in archive.entries()? {
        let mut entry = entry?;
        let name = String::from_utf8_lossy(&entry.path_bytes()).into_owned();
        let path = dir.join(inside(&name)?);
        let kind = entry.header().entry_type();
        if kind.is_dir() {
            fs::create_dir_all(path)?;
        } else if kind.is_file() {
            let mode = entry.header().mode()?;
            write(&mut entry, &path, Some(mode))?;
        } else {
            return Err(refused(&name));
        }
    }
    Ok(())
}

/// Writes a file that is not there yet: two of one name are refused.
fn write(from: &mut impl Read, path: &Path, mode: Option<u32>) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut file = fs::OpenOptions::new().write(true).create_new(true).open(path)?;
    io::copy(from, &mut file)?;
    #[cfg(unix)]
    if let Some(mode) = mode {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(fs::Permissions::from_mode(mode & 0o755))?;
    }
    #[cfg(not(unix))]
    let _ = mode;
    file.sync_all()
}

#[cfg(target_os = "macos")]
fn ditto(archive: &Path, dir: &Path) -> io::Result<()> {
    let out = std::process::Command::new("/usr/bin/ditto")
        .args(["-x", "-k"])
        .args([archive, dir])
        .stdin(std::process::Stdio::null())
        .output()?;
    if out.status.success() {
        return Ok(());
    }
    Err(io::Error::other(String::from_utf8_lossy(&out.stderr).trim().to_owned()))
}
