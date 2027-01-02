// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! [`super`] on a computer: the files of the crate gasho-log, which also writes the panics.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use gasho_log::{Level, Log, Options};

use crate::config;
use crate::edition::APP_ID;

/// Names the folder of the files in place of the system's, or `off` for none.
pub const DIR_VAR: &str = "GASHO_GPUI_RUNLOG";

/// The folder of the files: as `named` ([`DIR_VAR`]) says; else beside the settings, where `config`
/// ([`config::PATH_VAR`]) puts them elsewhere, so that an app that is tried does not write among the lines of the one in
/// use; else `default`, where the system keeps logs.
pub fn folder(named: Option<OsString>, config: Option<OsString>, default: Option<PathBuf>) -> Option<PathBuf> {
    let set = |value: Option<OsString>| value.filter(|value| !value.is_empty());
    match (set(named), set(config)) {
        (Some(off), _) if off == "off" => None,
        (Some(dir), _) => Some(dir.into()),
        (None, Some(file)) => Some(Path::new(&file).parent()?.join("logs").join(APP_ID)),
        (None, None) => default,
    }
}

/// The app's log in `dir`. It says nothing on the standard output nor on the standard error.
pub fn options(dir: PathBuf) -> Options {
    Options {
        redactor: super::SECRETS.clone(),
        ..Options::new(dir)
    }
}

/// Opens the log of this process, which has one: `false` where it has one already, or is to have none.
pub(super) fn open() -> bool {
    let dir = folder(
        std::env::var_os(DIR_VAR),
        std::env::var_os(config::PATH_VAR),
        gasho_log::default_dir(APP_ID),
    );
    let Some(dir) = dir.filter(|_| gasho_log::global().is_none()) else {
        return false;
    };
    let opened = gasho_log::set_global(Log::open(options(dir)));
    if opened {
        gasho_log::install_panic_hook();
    }
    opened
}

pub(super) fn write(level: Level, from: &str, text: &str) {
    if let Some(log) = gasho_log::global() {
        log.write(level, from, text);
    }
}
