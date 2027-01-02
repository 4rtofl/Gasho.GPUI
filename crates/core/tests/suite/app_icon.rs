// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// The desktop entry and the icon are Linux's, in its paths: on Windows, `/data` is not an absolute path.
#![cfg(unix)]

use gasho_gpui_test_support as common;

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use gasho_gpui_core::app_icon::{
    APP_ID, Installed, LINUX_ICON, MAC_ICON, data_dir, desktop_entry, desktop_entry_path, icon_path, install, make_way,
    notified_as, remove_gone, system_data_dirs,
};
use gasho_gpui_core::edition;

fn env<'a>(vars: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<OsString> + 'a {
    move |name| vars.iter().find(|(n, _)| *n == name).map(|(_, v)| OsString::from(v))
}

/// The value of `key` in the desktop entry `entry`.
fn value<'a>(entry: &'a str, key: &str) -> Option<&'a str> {
    entry.lines().find_map(|line| line.strip_prefix(key)?.strip_prefix('='))
}

#[test]
fn the_data_folder_is_xdg_data_home_when_absolute_else_under_home() {
    assert_eq!(
        data_dir(env(&[("XDG_DATA_HOME", "/data"), ("HOME", "/home/u")])),
        Some(PathBuf::from("/data"))
    );
    for xdg in ["", "relative/data"] {
        assert_eq!(
            data_dir(env(&[("XDG_DATA_HOME", xdg), ("HOME", "/home/u")])),
            Some(PathBuf::from("/home/u/.local/share")),
            "XDG_DATA_HOME={xdg:?}"
        );
    }
    assert_eq!(
        data_dir(env(&[("HOME", "/home/u")])),
        Some(PathBuf::from("/home/u/.local/share"))
    );
    assert_eq!(data_dir(env(&[])), None);
    assert_eq!(data_dir(env(&[("HOME", "")])), None);
}

#[test]
fn the_entry_and_the_icon_go_where_the_shells_look_for_the_app_id() {
    let data = Path::new("/home/u/.local/share");
    assert_eq!(APP_ID, edition::APP_ID);
    assert_eq!(
        desktop_entry_path(data),
        PathBuf::from(format!("/home/u/.local/share/applications/{APP_ID}.desktop"))
    );
    assert_eq!(
        icon_path(data),
        PathBuf::from(format!("/home/u/.local/share/icons/hicolor/256x256/apps/{APP_ID}.png"))
    );
}

#[test]
fn the_entry_starts_the_executable_with_the_app_ids_icon() {
    assert_eq!(
        desktop_entry(Path::new("/opt/gasho/gasho-gpui")),
        Some(format!(
            "[Desktop Entry]\n\
             Type=Application\n\
             Name={name}\n\
             Comment={name} のネイティブアプリ\n\
             Exec=/opt/gasho/gasho-gpui\n\
             TryExec=/opt/gasho/gasho-gpui\n\
             Icon={APP_ID}\n\
             StartupWMClass={APP_ID}\n\
             Terminal=false\n\
             Categories=Development;\n",
            name = edition::NAME,
        ))
    );
}

#[test]
fn a_path_the_spec_reserves_characters_of_is_quoted_and_escaped() {
    let exec = |path: &str| desktop_entry(Path::new(path)).map(|entry| value(&entry, "Exec").unwrap().to_owned());
    assert_eq!(
        exec("/home/u/My Apps/gasho-gpui").as_deref(),
        Some("\"/home/u/My Apps/gasho-gpui\"")
    );
    assert_eq!(
        exec("/home/u/$x/gasho-gpui").as_deref(),
        Some("\"/home/u/\\\\$x/gasho-gpui\"")
    );
    assert_eq!(
        exec("/home/u/a\"b/gasho-gpui").as_deref(),
        Some("\"/home/u/a\\\\\"b/gasho-gpui\"")
    );
    assert_eq!(
        exec("/home/u/a\\b/gasho-gpui").as_deref(),
        Some("\"/home/u/a\\\\\\\\b/gasho-gpui\"")
    );
    assert_eq!(
        exec("/home/u/100%/gasho-gpui").as_deref(),
        Some("/home/u/100%%/gasho-gpui")
    );
    assert_eq!(exec("/home/u/a\nb/gasho-gpui"), None);
}

// 4rtofl/Gasho.GPUI#1270, 12: the menus leave out an entry whose TryExec is not there, so that an app that was taken away
// without a package manager (an AppImage) is not listed any more.
#[test]
fn the_entry_says_plainly_which_file_has_to_be_there() {
    let try_exec = |path: &str| {
        let entry = desktop_entry(Path::new(path)).unwrap();
        value(&entry, "TryExec").unwrap().to_owned()
    };
    assert_eq!(try_exec("/home/u/My Apps/100%/gasho"), "/home/u/My Apps/100%/gasho");
    assert_eq!(try_exec("/home/u/a\\b/gasho"), "/home/u/a\\\\b/gasho");
}

// 4rtofl/Gasho.GPUI#1270, 7: a person's own entry comes before the package's of the same name.
#[test]
fn the_entry_of_an_app_that_is_gone_makes_way_for_a_package_s() {
    let data = common::temp_dir("app-icon-gone");
    let exe = data.join("My Apps").join("gasho-gpui");
    assert!(!remove_gone(&data).unwrap(), "there is none");

    fs::create_dir_all(exe.parent().unwrap()).unwrap();
    fs::write(&exe, "the app").unwrap();
    install(&data, &exe).unwrap();
    assert!(!remove_gone(&data).unwrap(), "another copy of the app keeps its own");
    assert!(desktop_entry_path(&data).exists() && icon_path(&data).exists());

    fs::remove_file(&exe).unwrap();
    assert!(remove_gone(&data).unwrap());
    assert!(!desktop_entry_path(&data).exists() && !icon_path(&data).exists());

    // As the versions before TryExec wrote it.
    fs::write(
        desktop_entry_path(&data),
        "[Desktop Entry]\nExec=/no/such/folder/gasho-gpui\n",
    )
    .unwrap();
    assert!(remove_gone(&data).unwrap());
    // One whose program cannot be told is left.
    fs::write(desktop_entry_path(&data), "[Desktop Entry]\nExec=\"/a b\" c\n").unwrap();
    assert!(!remove_gone(&data).unwrap());
}

// 4rtofl/Gasho.GPUI#1271: of two entries of one name, the menus have the person's own, and none at all once its program is
// gone. A package's has its place from the next start of the app on.
#[test]
fn an_app_outside_a_package_makes_way_for_the_entry_of_a_package() {
    let data = common::temp_dir("app-icon-way");
    let system = common::temp_dir("app-icon-way-system");
    let exe = data.join("gasho-gpui");
    fs::write(&exe, "the app").unwrap();
    install(&data, &exe).unwrap();
    let dirs = [system.to_path_buf()];
    assert!(!make_way(&data, &dirs, &exe).unwrap(), "no package has one");
    assert!(desktop_entry_path(&data).exists());

    fs::create_dir_all(system.join("applications")).unwrap();
    fs::write(
        desktop_entry_path(&system),
        "[Desktop Entry]\nExec=/usr/bin/gasho-canary\n",
    )
    .unwrap();
    // Another copy of the app, and what a person wrote, keep theirs.
    assert!(make_way(&data, &dirs, Path::new("/opt/another/gasho-gpui")).unwrap());
    assert!(desktop_entry_path(&data).exists() && icon_path(&data).exists());

    assert!(make_way(&data, &dirs, &exe).unwrap());
    assert!(!desktop_entry_path(&data).exists() && !icon_path(&data).exists());
    assert!(desktop_entry_path(&system).exists());
}

#[test]
fn the_system_s_data_folders_are_xdg_data_dirs_or_the_spec_s() {
    let of = |vars: &[(&str, &str)]| system_data_dirs(env(vars));
    let usual = [PathBuf::from("/usr/local/share"), PathBuf::from("/usr/share")];
    assert_eq!(of(&[]), usual);
    assert_eq!(of(&[("XDG_DATA_DIRS", "")]), usual);
    assert_eq!(
        of(&[("XDG_DATA_DIRS", "/a:relative::/b")]),
        [PathBuf::from("/a"), PathBuf::from("/b")]
    );
}

// Homebrew's entry and icon have a name of their own (scripts/app.ts, homebrewId): the app's may be there already.
#[test]
fn a_notification_is_of_the_entry_and_the_icon_that_are_there() {
    let data = common::temp_dir("app-icon-notified");
    let system = common::temp_dir("app-icon-notified-system");
    let dirs = [data.to_path_buf(), system.to_path_buf()];
    assert_eq!(notified_as(&dirs), (APP_ID.to_owned(), None));

    let put = |folder: &Path, id: &str| {
        let icon = folder.join(format!("icons/hicolor/256x256/apps/{id}.png"));
        for file in [folder.join(format!("applications/{id}.desktop")), icon.clone()] {
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, "").unwrap();
        }
        icon
    };
    let homebrew = format!("{APP_ID}-homebrew");
    let icon = put(&data, &homebrew);
    assert_eq!(notified_as(&dirs), (homebrew, Some(icon)));
    let icon = put(&system, APP_ID);
    assert_eq!(notified_as(&dirs), (APP_ID.to_owned(), Some(icon)));
    let icon = put(&data, APP_ID);
    assert_eq!(notified_as(&dirs), (APP_ID.to_owned(), Some(icon)));
}

#[test]
fn the_pictures_are_256_px_pngs() {
    for icon in [LINUX_ICON, MAC_ICON] {
        assert_eq!(&icon[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(&icon[12..16], b"IHDR");
        assert_eq!(u32::from_be_bytes(icon[16..20].try_into().unwrap()), 256);
        assert_eq!(u32::from_be_bytes(icon[20..24].try_into().unwrap()), 256);
    }
}

#[test]
fn install_writes_what_is_missing_and_nothing_when_it_is_there() {
    let data = common::temp_dir("app-icon-install");
    let exe = Path::new("/opt/gasho/gasho-gpui");

    let written = install(&data, exe).unwrap();
    assert_eq!(
        written,
        Installed {
            desktop_entry: true,
            icon: true
        }
    );
    let entry = fs::read_to_string(desktop_entry_path(&data)).unwrap();
    assert_eq!(Some(entry.as_str()), desktop_entry(exe).as_deref());
    assert_eq!(fs::read(icon_path(&data)).unwrap(), LINUX_ICON);

    // The same files are left as they are, down to their time.
    let modified = |path: PathBuf| fs::metadata(path).unwrap().modified().unwrap();
    let times = (modified(desktop_entry_path(&data)), modified(icon_path(&data)));
    std::thread::sleep(std::time::Duration::from_millis(20));
    assert_eq!(install(&data, exe).unwrap(), Installed::default());
    assert_eq!((modified(desktop_entry_path(&data)), modified(icon_path(&data))), times);

    // Nothing is left beside them.
    let names = |dir: PathBuf| {
        let mut names: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    };
    assert_eq!(names(data.join("applications")), [format!("{APP_ID}.desktop")]);
    assert_eq!(
        names(icon_path(&data).parent().unwrap().to_owned()),
        [format!("{APP_ID}.png")]
    );
}

#[test]
fn install_rewrites_the_entry_when_the_executable_has_moved() {
    let data = common::temp_dir("app-icon-moved");
    install(&data, Path::new("/opt/gasho/gasho-gpui")).unwrap();

    let moved = Path::new("/home/u/bin/gasho-gpui");
    assert_eq!(
        install(&data, moved).unwrap(),
        Installed {
            desktop_entry: true,
            icon: false
        }
    );
    let entry = fs::read_to_string(desktop_entry_path(&data)).unwrap();
    assert_eq!(value(&entry, "Exec"), Some("/home/u/bin/gasho-gpui"));
}

#[test]
fn install_rewrites_a_file_that_holds_something_else() {
    let data = common::temp_dir("app-icon-other");
    fs::create_dir_all(icon_path(&data).parent().unwrap()).unwrap();
    fs::write(icon_path(&data), b"old picture").unwrap();
    fs::create_dir_all(data.join("applications")).unwrap();
    fs::write(desktop_entry_path(&data), "[Desktop Entry]\nName=Old\n").unwrap();

    let exe = Path::new("/opt/gasho/gasho-gpui");
    assert_eq!(
        install(&data, exe).unwrap(),
        Installed {
            desktop_entry: true,
            icon: true
        }
    );
    assert_eq!(fs::read(icon_path(&data)).unwrap(), LINUX_ICON);
    assert_eq!(fs::read_to_string(desktop_entry_path(&data)).ok(), desktop_entry(exe));
}

#[test]
fn install_refuses_an_executable_no_entry_can_start_and_writes_nothing() {
    let data = common::temp_dir("app-icon-refused");
    assert!(install(&data, Path::new("/opt/a\nb/gasho-gpui")).is_err());
    assert!(!data.join("applications").exists());
    assert!(!data.join("icons").exists());
}

/// Gasho Canary built where Gasho was, from the same executable (the releases before 4rtofl/Gasho.Epic#1017): the
/// entry Gasho wrote for it, which starts this executable, and its icon go, so that the menu lists the app once.
#[cfg(feature = "canary")]
#[test]
fn canary_takes_away_gasho_s_entry_for_the_same_executable() {
    use gasho_gpui_core::app_icon::remove_replaced;

    let data = common::temp_dir("app-icon-replaced");
    let exe = Path::new("/opt/gasho/gasho-gpui");
    let old_entry = data.join("applications").join("gasho-gpui.desktop");
    let old_icon = data.join("icons/hicolor/256x256/apps/gasho-gpui.png");
    fs::create_dir_all(old_entry.parent().unwrap()).unwrap();
    fs::create_dir_all(old_icon.parent().unwrap()).unwrap();
    fs::write(
        &old_entry,
        "[Desktop Entry]\nName=Gasho\nExec=/opt/gasho/gasho-gpui\nIcon=gasho-gpui\n",
    )
    .unwrap();
    fs::write(&old_icon, b"Gasho's picture").unwrap();

    assert!(remove_replaced(&data, exe).unwrap());
    assert!(!old_entry.exists());
    assert!(!old_icon.exists());
    assert!(!remove_replaced(&data, exe).unwrap(), "nothing left to take away");
}

/// Gasho installed elsewhere keeps its entry: Canary takes away none it did not replace.
#[cfg(feature = "canary")]
#[test]
fn canary_leaves_the_entry_of_a_gasho_installed_elsewhere() {
    use gasho_gpui_core::app_icon::remove_replaced;

    let data = common::temp_dir("app-icon-elsewhere");
    let old_entry = data.join("applications").join("gasho-gpui.desktop");
    let old_icon = data.join("icons/hicolor/256x256/apps/gasho-gpui.png");
    fs::create_dir_all(old_entry.parent().unwrap()).unwrap();
    fs::create_dir_all(old_icon.parent().unwrap()).unwrap();
    fs::write(
        &old_entry,
        "[Desktop Entry]\nName=Gasho\nExec=/opt/stable/gasho-gpui\nIcon=gasho-gpui\n",
    )
    .unwrap();
    fs::write(&old_icon, b"Gasho's picture").unwrap();

    assert!(!remove_replaced(&data, Path::new("/opt/canary/gasho-gpui")).unwrap());
    assert!(old_entry.exists());
    assert!(old_icon.exists());
}
