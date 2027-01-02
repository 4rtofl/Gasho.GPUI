// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What is of Windows in [`ThisMachine`] (4rtofl/Gasho.Epic#2169). All of it is this user's own: no administrator has a
//! part in it.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use windows::Win32::System::Power::{
    POWER_PLATFORM_ROLE_V2, PlatformRoleMobile, PlatformRoleSlate, PowerDeterminePlatformRoleEx,
};

use super::super::install::RELEASES;
use super::super::ssh::command;
use super::ThisMachine;

pub(super) const PROGRAM: &str = "gasho-daemon.exe";
/// Names the folder of the programs' data of this user, and what it is in the home where it is not set.
pub(super) const DATA_VAR: &str = "LOCALAPPDATA";
pub(super) const DATA: &str = r"AppData\Local";

/// Runs the script GASHO_INSTALLER names, and says in UTF-8 what it threw, without where.
const RUN_INSTALLER: &str = "try { [Console]::OutputEncoding = [Text.UTF8Encoding]::new($false) } catch {}
try { & $env:GASHO_INSTALLER } catch { [Console]::Error.WriteLine($_.Exception.Message); exit 1 }";

/// What the registry's Run has gasho-daemon started with, as the person signs in.
pub(super) fn service_file(this: &ThisMachine) -> PathBuf {
    this.root.join("service.json")
}

/// Installs the release install.ps1 downloads.
pub(super) fn install(this: &ThisMachine, path: &str) -> Result<String, String> {
    /// Gone once it has run.
    struct Script(PathBuf);
    impl Drop for Script {
        fn drop(&mut self) {
            std::fs::remove_file(&self.0).ok();
        }
    }
    static COUNT: AtomicU32 = AtomicU32::new(0);

    let url = format!("{RELEASES}/daemon/install.ps1");
    let count = COUNT.fetch_add(1, Ordering::Relaxed);
    let name = format!("gasho-install-{}-{count}.ps1", std::process::id());
    let script = Script(std::env::temp_dir().join(name));
    // Fetched whole before it runs, as on macOS and Linux.
    let fetch = this.said(path, command("curl.exe").args(["-fsSL", &url, "-o"]).arg(&script.0));
    fetch.map_err(|e| format!("{e}\ncould not fetch {url}"))?;
    let run = [
        "-NoProfile",
        "-NonInteractive",
        "-ExecutionPolicy",
        "Bypass",
        "-Command",
        RUN_INSTALLER,
    ];
    this.said(
        path,
        command("powershell.exe")
            .args(run)
            .env("GASHO_INSTALLER", &script.0)
            // That of a PowerShell 7 the app was started from has modules this one cannot load.
            .env_remove("PSModulePath"),
    )
}

/// Starts the one that is there, and does not run: there is no service manager to ask.
pub(super) fn start_again(this: &ThisMachine, path: &str) -> Result<String, String> {
    this.daemon(path, &["service", "install"])
}

/// It starts as the person signs in, and there is no more to ask for.
pub(super) fn keep(_this: &ThisMachine, _path: &str) {}

/// Every program of the desktop has the person's PATH.
pub(super) fn path(_this: &ThisMachine) -> String {
    std::env::var("PATH").unwrap_or_default()
}

/// Whether this machine is one with a lid, for its picture.
pub fn is_laptop() -> bool {
    // SAFETY: it only returns a number.
    let role = unsafe { PowerDeterminePlatformRoleEx(POWER_PLATFORM_ROLE_V2) };
    role == PlatformRoleMobile || role == PlatformRoleSlate
}
