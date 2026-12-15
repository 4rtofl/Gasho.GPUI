// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The release channel of gasho-hub (4rtofl/Gasho.Epic#261), as gasho-web's `lib/channel.ts` has it: Beta, the latest
//! releases (the default), or Stable, the set of them raised by hand (4rtofl/Gasho.Epic's stable.json). gasho-hub
//! keeps it, the same for every client, and looks the latest versions up on it. No version is taken back on Stable: a
//! program newer than Stable's version stays as it is until Stable catches up, and an older version is never offered
//! as an update (`bulk_update` offers one only when it is newer).

use crate::bulk_update::version_key;
use crate::state::{LatestVersions, MachineInfo, ServerInfo};

pub const BETA: &str = "beta";
pub const STABLE: &str = "stable";

/// What a row says of a program newer than Stable's version.
pub const AHEAD_TEXT: &str = "Stable が追いつくまで、今の版のままです。";

/// What is said before turning Beta off (switching to Stable).
pub const STABLE_CONFIRM_LINES: [&str; 3] = [
    "Stable に切り替わります。",
    "バージョンは、Stable が追いつくまで今のままです。",
    "Beta 機能は Off になり、サイドバーの「Beta 機能」も消えます。",
];

/// The channel gasho-hub is on: `None` from an older one, which knows none (it is on Beta), and for one it does not
/// say as "beta" or "stable".
pub fn channel_of(server: Option<&ServerInfo>) -> Option<&'static str> {
    match server?.release_channel.as_deref()? {
        BETA => Some(BETA),
        STABLE => Some(STABLE),
        _ => None,
    }
}

/// Whether the latest versions gasho-hub looked up are Stable's.
pub fn latest_on_stable(latest: Option<&LatestVersions>) -> bool {
    latest.is_some_and(|l| l.channel.as_deref() == Some(STABLE))
}

fn newer(running: &str, stable: &str) -> bool {
    version_key(running) > version_key(stable)
}

/// On Stable: gasho-hub runs a newer version than Stable's.
pub fn hub_ahead(server: Option<&ServerInfo>, latest: Option<&LatestVersions>) -> bool {
    let (Some(server), Some(latest)) = (server, latest.filter(|l| latest_on_stable(Some(l)))) else {
        return false;
    };
    latest.hub_ahead || latest.hub.as_deref().is_some_and(|hub| newer(&server.version, hub))
}

/// On Stable: the working server runs a newer gasho-daemon than Stable's.
pub fn daemon_ahead(machine: &MachineInfo, latest: Option<&LatestVersions>) -> bool {
    let Some(stable) = latest
        .filter(|l| latest_on_stable(Some(l)))
        .and_then(|l| l.daemon.as_deref())
    else {
        return false;
    };
    machine
        .daemon_version
        .as_deref()
        .is_some_and(|running| newer(running, stable))
}
