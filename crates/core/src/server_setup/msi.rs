// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What an app of an MSI (scripts/msi.ts, 4rtofl/Gasho.Epic#2169) does for it with no window: it puts the gasho-daemon
//! that came with it on this machine, and as it is taken away, it takes that one away first ([`ThisMachine::put`],
//! [`ThisMachine::take_away`]).
//!
//! The first is not the MSI's to ask for. Windows Installer keeps the programs it starts, and all they start in turn, from
//! following a link a user made (ProcessRedirectionTrustPolicy), and a gasho-daemon started so could not read many a
//! folder of its sessions. The sign-in asks for it, by what the MSI writes in the registry's Run, and the app as it opens.

use std::fs;
use std::process::Stdio;

use super::ssh::command;
use super::this_machine::ThisMachine;
use crate::self_update::place::{Package, Place};
use crate::{config, edition};

/// At every sign-in, and as the app opens. What goes wrong is for the next of them, or the quick setup, to do again.
pub const PUT: &str = "--msi-put";
/// Before the MSI takes the app away, for good: not as another takes its place. It stays when this fails.
pub const REMOVE: &str = "--msi-remove";

/// Does what the program's arguments ask for of the above, if they do: the exit code.
pub fn done_if_asked() -> Option<u8> {
    let asked = std::env::args_os().nth(1)?;
    let done = if asked == PUT {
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

/// Has gasho-daemon put there as the app opens, if that is yet to be done: after the MSI was installed, and after each
/// update. It is done by another process, which goes on when the app is closed.
pub fn opened() {
    if let (Ok(this), Ok(app)) = (this_machine(), std::env::current_exe())
        && !this.is_put()
    {
        let mut put = command(app);
        put.arg(PUT)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        put.spawn().ok();
    }
}

fn this_machine() -> Result<ThisMachine, String> {
    config::path()
        .map(|config| ThisMachine::of(&config))
        .map_err(|e| e.to_string())
}

/// Takes away what updates left beside the app's folder.
fn clear() {
    if let Ok(place) = Place::here()
        && place.package == Some(Package::Msi)
    {
        fs::remove_dir_all(place.work()).ok();
    }
}
