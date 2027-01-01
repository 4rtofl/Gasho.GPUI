// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! [`super`] on Android: the app that holds this library keeps the settings ([`crate::android_host`],
//! docs/android-host.md), as the JSON the file would hold.

use std::io;
use std::path::{Path, PathBuf};

use super::Config;
use crate::android_host;

/// Stands for the shell's settings, whose path is the shell's: nothing reads it.
pub fn path() -> io::Result<PathBuf> {
    Ok(PathBuf::from(crate::edition::CONFIG_FILE))
}

/// The shell has the settings of this app alone: there is nothing to start from a copy of.
pub fn inherit(_own: &Path) -> io::Result<bool> {
    Ok(false)
}

/// `None` when the shell keeps none yet.
pub fn load(_path: &Path) -> io::Result<Option<Config>> {
    match android_host::config().map_err(io::Error::other)? {
        Some(json) => Ok(Some(serde_json::from_str(&json)?)),
        None => Ok(None),
    }
}

/// Has the shell keep `config`: kept on return, or why it could not be.
pub fn save(_path: &Path, config: &Config) -> io::Result<()> {
    let json = serde_json::to_string_pretty(config)?;
    android_host::save_config(&json).map_err(io::Error::other)
}

/// [`save`], for the steps that wait for it on the web.
pub async fn store(path: &Path, config: &Config) -> io::Result<()> {
    save(path, config)
}
