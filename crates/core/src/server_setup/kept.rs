// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The machines added, as this device keeps them: what ssh connects to, and nothing that lets anyone in. They are told to
//! no gasho-hub (4rtofl/Gasho.Epic#2166). The file is beside the app's settings, and not in them: it is written before
//! the app is registered anywhere, and settings there already tell that the app is not new.

use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::hosts::Place;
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
    let read = std::fs::read(path(config)).ok();
    read.and_then(|bytes| serde_json::from_slice::<Kept>(&bytes).ok())
        .unwrap_or_default()
        .machines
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
