// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What a release has to pass before it takes this app's place, in two lists: of the archive as it was downloaded, and
//! of the app unpacked from it. None of the app's code runs before the first list is passed.
//!
//! A signature is checked by one more function in a list (4rtofl/Gasho.Epic#1333): one of the archive or of the manifest
//! in [`OF_THE_ARCHIVE`], the program's own (Windows' `WinVerifyTrust`, macOS' `codesign`) in [`OF_THE_APP`] before
//! [`is_this_app`], which runs it.

use std::fs::{self, File};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use super::feed::Archive;
use super::{IDENTIFY, Identity, run};

/// An archive as it was downloaded.
pub struct Downloaded<'a> {
    pub path: &'a Path,
    /// What the manifest says it is.
    pub told: &'a Archive,
    /// What came.
    pub size: u64,
    pub sha256: String,
}

/// The app unpacked from an archive that passed [`OF_THE_ARCHIVE`].
pub struct Unpacked<'a> {
    pub program: &'a Path,
    /// Which app, of which version, it has to be.
    pub told: &'a Identity,
    /// A folder for what a check writes.
    pub scratch: &'a Path,
    /// How long it has to say which app it is.
    pub limit: Duration,
}

type CheckArchive = for<'a, 'b> fn(&'a Downloaded<'b>) -> Result<(), String>;
type CheckApp = for<'a, 'b> fn(&'a Unpacked<'b>) -> Result<(), String>;

pub const OF_THE_ARCHIVE: &[CheckArchive] = &[is_the_size, is_the_sha256];
pub const OF_THE_APP: &[CheckApp] = &[can_run, is_this_app];

fn is_the_size(got: &Downloaded<'_>) -> Result<(), String> {
    if got.size == got.told.size {
        return Ok(());
    }
    Err(format!(
        "{} の大きさが {} バイトで、配布元の {} バイトと違います",
        got.told.file, got.size, got.told.size
    ))
}

fn is_the_sha256(got: &Downloaded<'_>) -> Result<(), String> {
    if got.sha256.eq_ignore_ascii_case(&got.told.sha256) {
        return Ok(());
    }
    Err(format!("{} の SHA-256 が配布元のものと違います", got.told.file))
}

fn can_run(app: &Unpacked<'_>) -> Result<(), String> {
    let file = fs::metadata(app.program).ok().filter(fs::Metadata::is_file);
    #[cfg(unix)]
    let file = file.filter(|f| std::os::unix::fs::PermissionsExt::mode(&f.permissions()) & 0o100 != 0);
    file.map(drop)
        .ok_or_else(|| "アーカイブに、動かせる実行ファイルがありません".to_owned())
}

/// The program says it is this app, Gasho or Gasho Canary, and of the version told: one of the other app, or one that
/// does not run on this machine or does not answer, is not put in.
fn is_this_app(app: &Unpacked<'_>) -> Result<(), String> {
    let said = app.scratch.join("identity.json");
    let out = File::create(&said).map_err(|e| e.to_string())?;
    let mut identify = Command::new(app.program);
    identify
        .arg(IDENTIFY)
        .stdin(Stdio::null())
        .stdout(out)
        .stderr(Stdio::null());
    let mut child = run::patiently(|| identify.spawn()).map_err(|e| format!("新しい版を動かせません: {e}"))?;
    let Some(status) = run::wait(&mut child, app.limit) else {
        run::end(&mut child);
        return Err("新しい版が、どのアプリかを答えません".into());
    };
    if !status.success() {
        return Err(format!("新しい版を動かせません（{status}）"));
    }
    let said: Identity = fs::read(&said)
        .ok()
        .and_then(|said| serde_json::from_slice(&said).ok())
        .ok_or("新しい版の答えが読めません")?;
    if said == *app.told {
        return Ok(());
    }
    Err(format!(
        "中身が {} {} で、{} {} ではありません",
        said.app, said.version, app.told.app, app.told.version
    ))
}
