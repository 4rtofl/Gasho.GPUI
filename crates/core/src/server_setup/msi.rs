// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the app does for its MSI (scripts/msi.ts, 4rtofl/Gasho.Epic#2169), which runs it with no window: as it is
//! installed or updated, it puts the gasho-daemon that came with it on this machine, and as it is taken away, it takes that
//! one away first ([`ThisMachine::put`], [`ThisMachine::take_away`]).

use std::fs;

use windows_registry::CURRENT_USER;

use super::this_machine::ThisMachine;
use crate::self_update::place::{Package, Place};
use crate::{config, edition};

/// Once the MSI has put the app in place, with its ProductCode. What goes wrong is for the quick setup to do again.
pub const PUT: &str = "--msi-put";
/// Before the MSI takes the app away, for good: not as another takes its place. It stays when this fails.
pub const REMOVE: &str = "--msi-remove";

/// Does what the MSI of the app, which is of `version`, asks for in the program's arguments, if it does: the exit code.
pub fn done_if_asked(version: &str) -> Option<u8> {
    let mut args = std::env::args_os().skip(1);
    let asked = args.next()?;
    let done = if asked == PUT {
        if let Some(product) = args.next().and_then(|product| product.into_string().ok()) {
            show_version(&product, version);
        }
        this_machine().and_then(|this| this.put())
    } else if asked == REMOVE {
        this_machine().and_then(|this| this.take_away()).map(|()| clear())
    } else {
        return None;
    };
    // Nothing shows what it says: it is for who looks into why gasho-daemon is not as it should be.
    let log = std::env::temp_dir().join(format!("{}-msi.log", edition::PACKAGE));
    match done {
        Ok(()) => {
            fs::remove_file(log).ok();
            Some(0)
        }
        Err(why) => {
            fs::write(log, format!("{why}\n")).ok();
            Some(1)
        }
    }
}

fn this_machine() -> Result<ThisMachine, String> {
    config::path()
        .map(|config| ThisMachine::of(&config))
        .map_err(|e| e.to_string())
}

/// Has Windows show the app's own version among what is installed: the MSI's is another (scripts/msi.ts, msiVersion).
fn show_version(product: &str, version: &str) {
    let key = format!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{product}");
    let key = CURRENT_USER.options().read().write().open(key);
    key.and_then(|key| key.set_string("DisplayVersion", version)).ok();
}

/// Takes away what updates left beside the app's folder.
fn clear() {
    if let Ok(place) = Place::here()
        && place.package == Some(Package::Msi)
    {
        fs::remove_dir_all(place.work()).ok();
    }
}
