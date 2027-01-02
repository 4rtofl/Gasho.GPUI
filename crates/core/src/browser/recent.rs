// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The pages opened of late, by working server, kept on this device beside its settings.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde::{Deserialize, Serialize};
use url::Url;

/// How many are kept of a working server, and of all of them.
const OF_ONE: usize = 10;
const OF_ALL: usize = 100;
const MAX_TITLE: usize = 300;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recent {
    pub machine: String,
    /// Without what follows `?` or `#`, or who signs in with it.
    pub url: String,
    #[serde(default)]
    pub title: String,
}

/// Puts the page `address` of `machine` first; whether that changed `list`.
pub fn remember(list: &mut Vec<Recent>, machine: &str, address: &str, title: &str) -> bool {
    let Some(url) = bare(address) else {
        return false;
    };
    let page = Recent {
        machine: machine.to_owned(),
        url,
        title: title.chars().take(MAX_TITLE).collect(),
    };
    if list.iter().find(|recent| recent.machine == machine) == Some(&page) {
        return false;
    }
    list.retain(|recent| recent.machine != machine || recent.url != page.url);
    list.insert(0, page);
    let mut of_one = 0;
    list.retain(|recent| {
        of_one += usize::from(recent.machine == machine);
        recent.machine != machine || of_one <= OF_ONE
    });
    list.truncate(OF_ALL);
    true
}

/// The address without what may hold a secret: what follows `?` or `#`, and the name and password in it.
fn bare(address: &str) -> Option<String> {
    let mut url = Url::parse(address).ok()?;
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    url.set_query(None);
    url.set_fragment(None);
    url.set_username("").ok()?;
    url.set_password(None).ok()?;
    Some(url.into())
}

/// Where they are kept, by the settings at `config`.
pub fn path(config: &Path) -> PathBuf {
    let name = config.file_stem().unwrap_or_default().to_string_lossy();
    config.with_file_name(format!("{name}-browser.json"))
}

/// Those kept at `path`: none where it cannot be read.
pub fn load(path: &Path) -> Vec<Recent> {
    std::fs::read(path)
        .ok()
        .and_then(|json| serde_json::from_slice(&json).ok())
        .unwrap_or_default()
}

#[cfg(not(any(target_family = "wasm", target_os = "android")))]
pub fn save(path: &Path, list: &[Recent]) -> io::Result<()> {
    crate::config::write_for_the_user(path, &serde_json::to_vec_pretty(list)?)
}

/// The web has no files, and its page keeps the settings alone, as what holds the app on Android does
/// (docs/android-host.md): the pages are offered while the app runs, and [`load`] finds none as it starts.
#[cfg(any(target_family = "wasm", target_os = "android"))]
pub fn save(_path: &Path, _list: &[Recent]) -> io::Result<()> {
    Ok(())
}

/// The list on its way to its file. The window's thread only puts it here, and [`Keeper::write`] writes it off it.
#[derive(Default)]
pub struct Keeper {
    /// The newest list, until it is written.
    newest: Mutex<Option<(PathBuf, Vec<Recent>)>>,
    /// Held as a list is written: an older one is never written after a newer.
    writing: Mutex<()>,
}

impl Keeper {
    /// `list` is to be written at `path`, in place of one that was not yet.
    pub fn put(&self, path: PathBuf, list: Vec<Recent>) {
        *self.newest.lock().unwrap_or_else(PoisonError::into_inner) = Some((path, list));
    }

    /// Writes the newest list, unless it was; first waits for one being written.
    pub fn write(&self) -> io::Result<()> {
        let _writing = self.writing.lock().unwrap_or_else(PoisonError::into_inner);
        let newest = self.newest.lock().unwrap_or_else(PoisonError::into_inner).take();
        newest.map_or(Ok(()), |(path, list)| save(&path, &list))
    }
}
