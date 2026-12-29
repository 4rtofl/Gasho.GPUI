// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The screens started from another crate, as the app's program and the app of Android start them
//! (4rtofl/Gasho.GPUI#902): on Linux, whose platform opens windows with no display.

#![cfg(target_os = "linux")]

use std::process::Command;
use std::time::Duration;

use gasho_gpui_test_support::temp_dir;

/// Set for the run of the test below that starts the app, which the test reads from outside: the app runs until its
/// process ends.
const STARTS: &str = "GASHO_TEST_STARTS_THE_APP";
const OPENED: &str = "the window is open";

#[test]
fn another_crate_starts_the_screens_on_the_application_it_gives() {
    if std::env::var_os(STARTS).is_some() {
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_secs(60));
            eprintln!("no window was opened");
            std::process::exit(1);
        });
        gasho_gpui::app::run(gpui_platform::headless(), None, || {
            println!("{OPENED}");
            std::process::exit(0);
        });
        panic!("the app ended before its window was open");
    }
    // Nothing of this machine's is read nor written: the settings, the icon and the entry of the desktop.
    let home = temp_dir("app");
    let run = Command::new(std::env::current_exe().unwrap())
        .args([
            "another_crate_starts_the_screens_on_the_application_it_gives",
            "--exact",
            "--nocapture",
        ])
        .env(STARTS, "1")
        .env("HOME", &home)
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_DATA_HOME", home.join("data"))
        .env(gasho_gpui::config::PATH_VAR, home.join("gpui.json"))
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&run.stdout);
    let log = String::from_utf8_lossy(&run.stderr);
    assert!(run.status.success(), "{said}\n{log}");
    assert_eq!(said.matches(OPENED).count(), 1, "{said}\n{log}");
}
