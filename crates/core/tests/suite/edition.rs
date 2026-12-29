// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The two apps one commit builds (4rtofl/Gasho.GPUI#630, docs/canary.md): Gasho by default, Gasho Canary with the
//! feature `canary`, each with its own name, ids, icon and settings, so that both run side by side on one machine.

use gasho_gpui_test_support as common;

use std::ffi::OsString;
use std::path::PathBuf;

use gasho_gpui_core::{app_icon, config, edition};

fn env<'a>(vars: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<OsString> + 'a {
    move |name| vars.iter().find(|(n, _)| *n == name).map(|(_, v)| OsString::from(v))
}

/// The file of settings on Linux, macOS and Windows, as `config::resolve_path` puts it.
fn config_files() -> [Option<PathBuf>; 3] {
    [
        config::resolve_path("linux", env(&[("HOME", "/home/a")])),
        config::resolve_path("macos", env(&[("HOME", "/Users/a")])),
        config::resolve_path("windows", env(&[("APPDATA", "C:\\AppData")])),
    ]
}

// 「`cargo build` で Gasho が組め、アプリの名前・ID・設定の置き場が Gasho のもの」
#[cfg(not(feature = "canary"))]
#[test]
fn the_default_build_is_gasho() {
    assert_eq!(edition::NAME, "Gasho");
    assert_eq!(edition::APP_ID, "gasho-gpui");
    assert_eq!(edition::BUNDLE_ID, "org.4rtofl.gasho-gpui");
    assert_eq!(edition::TOAST_ACTIVATOR, 0x939e9d7a_4ed2_4587_a0cd_b6ca23f1317a);
    assert_eq!(app_icon::APP_ID, edition::APP_ID);
    assert_eq!(
        config_files(),
        [
            Some(PathBuf::from("/home/a/.config/gasho/gpui.json")),
            Some(PathBuf::from("/Users/a/Library/Application Support/gasho/gpui.json")),
            Some(PathBuf::from("C:\\AppData").join("gasho").join("gpui.json")),
        ]
    );
    assert_eq!(edition::INHERITS, None, "Gasho starts from no other app's settings");
    assert_eq!(edition::REPLACES_APP_ID, None);
}

// 「`cargo build --features canary` で Gasho Canary が組め、アプリの名前・ID・設定の置き場が Gasho と違う」
#[cfg(feature = "canary")]
#[test]
fn the_canary_build_is_gasho_canary() {
    assert_eq!(edition::NAME, "Gasho Canary");
    assert_eq!(edition::APP_ID, "gasho-gpui-canary");
    assert_eq!(edition::BUNDLE_ID, "org.4rtofl.gasho-gpui-canary");
    assert_eq!(edition::TOAST_ACTIVATOR, 0x9c3fc8ae_ebc6_4aca_b800_00956b71a743);
    assert_eq!(app_icon::APP_ID, edition::APP_ID);
    assert_eq!(
        config_files(),
        [
            Some(PathBuf::from("/home/a/.config/gasho/gpui-canary.json")),
            Some(PathBuf::from(
                "/Users/a/Library/Application Support/gasho/gpui-canary.json"
            )),
            Some(PathBuf::from("C:\\AppData").join("gasho").join("gpui-canary.json")),
        ]
    );
    assert_eq!(edition::INHERITS, Some("gpui.json"));
    assert_eq!(edition::REPLACES_APP_ID, Some("gasho-gpui"));
}

// Each has an icon of its own: the Dock's and Linux's pictures differ between the two apps' files.
#[test]
fn the_icon_is_the_build_s_own() {
    let stable = include_bytes!("../../../../assets/icon/icon-256.png").as_slice();
    let canary = include_bytes!("../../../../assets/icon-canary/icon-256.png").as_slice();
    assert_ne!(stable, canary);
    let want = if cfg!(feature = "canary") { canary } else { stable };
    assert_eq!(app_icon::LINUX_ICON, want);
    let mac = if cfg!(feature = "canary") {
        include_bytes!("../../../../assets/icon-canary/icon-mac-256.png").as_slice()
    } else {
        include_bytes!("../../../../assets/icon/icon-mac-256.png").as_slice()
    };
    assert_eq!(app_icon::MAC_ICON, mac);
}

/// Gasho Canary's first run on a machine where Gasho was used: it starts from a copy of Gasho's settings, so that it
/// is paired with the same gasho-hub, once; Gasho's file stays as it was.
#[cfg(feature = "canary")]
#[test]
fn canary_starts_once_from_a_copy_of_gasho_s_settings() {
    let dir = common::temp_dir("edition-inherit");
    let own = dir.join("gasho").join("gpui-canary.json");
    let gasho = dir.join("gasho").join("gpui.json");
    std::fs::create_dir_all(gasho.parent().unwrap()).unwrap();
    std::fs::write(
        &gasho,
        br#"{"server":"http://127.0.0.1:7742","deviceId":"d","token":"t","name":"desk"}"#,
    )
    .unwrap();

    assert!(config::inherit(&own).unwrap(), "copied");
    let loaded = config::load(&own).unwrap().expect("a copy");
    assert_eq!(loaded.server, "http://127.0.0.1:7742");
    assert_eq!(loaded.device.map(|d| d.token).as_deref(), Some("t"));

    // Its own file, once there, is never replaced again.
    std::fs::write(&gasho, br#"{"server":"http://other:7742"}"#).unwrap();
    assert!(!config::inherit(&own).unwrap(), "not copied again");
    assert_eq!(config::load(&own).unwrap().unwrap().server, "http://127.0.0.1:7742");
    assert_eq!(config::load(&gasho).unwrap().unwrap().server, "http://other:7742");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[cfg(feature = "canary")]
#[test]
fn canary_without_gasho_s_settings_starts_with_none() {
    let dir = common::temp_dir("edition-inherit-none");
    let own = dir.join("gasho").join("gpui-canary.json");
    assert!(!config::inherit(&own).unwrap());
    assert_eq!(config::load(&own).unwrap(), None);
    std::fs::remove_dir_all(&dir).ok();
}

/// Gasho copies no file: it has its own settings only.
#[cfg(not(feature = "canary"))]
#[test]
fn gasho_copies_no_settings() {
    let dir = common::temp_dir("edition-inherit-stable");
    let own = dir.join("gasho").join("gpui.json");
    std::fs::create_dir_all(own.parent().unwrap()).unwrap();
    std::fs::write(
        dir.join("gasho").join("gpui-canary.json"),
        br#"{"server":"http://x:1"}"#,
    )
    .unwrap();
    assert!(!config::inherit(&own).unwrap());
    assert_eq!(config::load(&own).unwrap(), None);
    std::fs::remove_dir_all(&dir).unwrap();
}
