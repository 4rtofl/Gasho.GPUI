// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The machines added, as this device keeps them: what ssh connects to, and nothing that lets anyone in. They are told to
//! no gasho-hub (4rtofl/Gasho.Epic#2166). The file is beside the app's settings, and not in them: it is written before
//! the app is registered anywhere, and settings there already tell that the app is not new.

use std::io;
use std::ops::Deref;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::hosts::Place;
use super::machines::Machines;
#[cfg(not(any(target_family = "wasm", target_os = "android")))]
use crate::config;

#[derive(Debug, Default, Serialize, Deserialize)]
struct Kept {
    #[serde(default)]
    machines: Vec<Place>,
}

/// The file beside the settings at `config`: `gpui-canary.machines.json` for `gpui-canary.json`.
pub fn path(config: &Path) -> PathBuf {
    config.with_extension("machines.json")
}

/// The machines kept beside the settings at `config`: none where there is no file, or none that can be read.
pub fn load(config: &Path) -> Vec<Place> {
    read(config).unwrap_or_default()
}

fn read(config: &Path) -> Option<Vec<Place>> {
    let bytes = std::fs::read(path(config)).ok()?;
    Some(serde_json::from_slice::<Kept>(&bytes).ok()?.machines)
}

#[cfg(not(any(target_family = "wasm", target_os = "android")))]
pub fn save(config: &Path, machines: Vec<Place>) -> io::Result<()> {
    let json = serde_json::to_vec_pretty(&Kept { machines })?;
    config::write_for_the_user(&path(config), &json)
}

/// No machine is added where there is no ssh, and so none is kept.
#[cfg(any(target_family = "wasm", target_os = "android"))]
pub fn save(_config: &Path, _machines: Vec<Place>) -> io::Result<()> {
    Ok(())
}

/// The machines a setup lists, kept as they change. There may be two setups at a time, each with a list of its own beside
/// the one file: what the other has kept is taken in before a change, and what is changed here alone is written.
#[derive(Debug, Default)]
pub struct KeptMachines {
    list: Machines,
    config: PathBuf,
    /// What the file held as it was last read or written.
    seen: Vec<Place>,
}

impl Deref for KeptMachines {
    type Target = Machines;

    fn deref(&self) -> &Machines {
        &self.list
    }
}

impl KeptMachines {
    /// The machines kept beside the settings at `config`.
    pub fn open(config: &Path) -> Self {
        let seen = load(config);
        Self {
            list: Machines::new(seen.clone()),
            config: config.to_owned(),
            seen,
        }
    }

    /// Takes in what the other setup has kept since.
    pub fn read(&mut self) {
        // Nothing is given up for a file that is gone.
        let Some(kept) = read(&self.config) else {
            return;
        };
        let news = kept.iter().filter(|place| !self.seen.contains(place));
        self.list.take_in(news.cloned());
        self.seen = kept;
    }

    /// Changes the list, and keeps what came of it.
    pub fn change<T>(&mut self, change: impl FnOnce(&mut Machines) -> T) -> T {
        self.read();
        let before = self.list.clone();
        let changed = change(&mut self.list);
        let kept = self.list.kept_since(&before, &self.seen);
        // The list is only longer to make again where it cannot be kept.
        if kept != self.seen && save(&self.config, kept.clone()).is_ok() {
            self.seen = kept;
        }
        changed
    }
}
