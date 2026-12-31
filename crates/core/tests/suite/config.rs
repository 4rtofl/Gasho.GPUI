// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui_test_support as common;

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use gasho_gpui_core::config::{self, Config, Device, PATH_VAR, PanelFlags, Sidebar, resolve_path};
use gasho_gpui_core::edition;
use gasho_gpui_core::plugin::PluginAt;

fn env<'a>(vars: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<OsString> + 'a {
    move |name| vars.iter().find(|(n, _)| *n == name).map(|(_, v)| OsString::from(v))
}

fn paired() -> Config {
    Config {
        chat_text_size: None,
        sidebar: Default::default(),
        home_tile_order: vec![],
        tab_order: Default::default(),
        panel_width: None,
        settings_open: Vec::new(),
        background_hidden: false,
        outside_dismissed: Default::default(),
        theme: Default::default(),
        picked_theme: None,
        reactions_opened: Default::default(),
        reactions_last: None,
        session_header_hidden: false,
        ctrl_enter_send: false,
        sent_cards: Vec::new(),
        island_header: false,
        github_ref_context: None,
        language: None,
        plugin_kept: Default::default(),
        #[cfg(feature = "canary")]
        plugin_views: Default::default(),
        notify: None,
        panel_flags: Default::default(),
        server: "http://127.0.0.1:7742".into(),
        device: Some(Device {
            device_id: "dev1".into(),
            token: "tok1".into(),
            name: "desk".into(),
        }),
    }
}

#[test]
fn the_variable_names_the_file_on_every_platform() {
    for os in ["linux", "macos", "windows"] {
        let vars = [(PATH_VAR, "/x/gpui.json"), ("HOME", "/home/a"), ("APPDATA", "C:\\A")];
        assert_eq!(resolve_path(os, env(&vars)), Some(PathBuf::from("/x/gpui.json")));
    }
}

#[test]
fn an_empty_variable_is_not_a_path() {
    let vars = [(PATH_VAR, ""), ("HOME", "/home/a")];
    assert_eq!(
        resolve_path("linux", env(&vars)),
        Some(PathBuf::from("/home/a/.config/gasho").join(edition::CONFIG_FILE))
    );
}

#[test]
fn linux_uses_xdg_config_home() {
    let vars = [("XDG_CONFIG_HOME", "/xdg"), ("HOME", "/home/a")];
    assert_eq!(
        resolve_path("linux", env(&vars)),
        Some(PathBuf::from("/xdg/gasho").join(edition::CONFIG_FILE))
    );
}

#[test]
fn linux_falls_back_to_home_without_xdg_config_home() {
    for vars in [
        &[("HOME", "/home/a")][..],
        &[("XDG_CONFIG_HOME", ""), ("HOME", "/home/a")],
    ] {
        assert_eq!(
            resolve_path("linux", env(vars)),
            Some(PathBuf::from("/home/a/.config/gasho").join(edition::CONFIG_FILE))
        );
    }
}

#[test]
fn macos_uses_application_support() {
    let vars = [("HOME", "/Users/a"), ("XDG_CONFIG_HOME", "/xdg")];
    assert_eq!(
        resolve_path("macos", env(&vars)),
        Some(PathBuf::from("/Users/a/Library/Application Support/gasho").join(edition::CONFIG_FILE))
    );
}

#[test]
fn windows_uses_appdata() {
    let vars = [("APPDATA", "C:\\Users\\a\\AppData\\Roaming"), ("HOME", "/home/a")];
    assert_eq!(
        resolve_path("windows", env(&vars)),
        Some(
            PathBuf::from("C:\\Users\\a\\AppData\\Roaming")
                .join("gasho")
                .join(edition::CONFIG_FILE)
        )
    );
}

#[test]
fn no_path_without_the_variables() {
    assert_eq!(resolve_path("linux", env(&[])), None);
    assert_eq!(resolve_path("macos", env(&[])), None);
    assert_eq!(resolve_path("windows", env(&[("HOME", "/home/a")])), None);
}

#[test]
fn a_missing_file_is_no_config() {
    let dir = common::temp_dir("missing");
    assert_eq!(config::load(&dir.join("gpui.json")).unwrap(), None);
}

#[test]
fn a_broken_file_is_an_error() {
    let dir = common::temp_dir("broken");
    let path = dir.join("gpui.json");
    std::fs::write(&path, "{\"server\":").unwrap();
    assert!(config::load(&path).is_err());
}

#[test]
fn saves_and_loads_again() {
    let dir = common::temp_dir("roundtrip");
    let path = dir.join("sub").join("gpui.json");
    config::save(&path, &paired()).unwrap();
    assert_eq!(config::load(&path).unwrap(), Some(paired()));

    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(
        json,
        serde_json::json!({"server":"http://127.0.0.1:7742","deviceId":"dev1","token":"tok1","name":"desk"})
    );

    let unpaired = Config {
        device: None,
        ..paired()
    };
    config::save(&path, &unpaired).unwrap();
    assert_eq!(config::load(&path).unwrap(), Some(unpaired));
    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(json, serde_json::json!({"server":"http://127.0.0.1:7742"}));
}

#[cfg(unix)]
#[test]
fn only_the_user_can_read_it() {
    use std::os::unix::fs::PermissionsExt;
    let mode = |p: &std::path::Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;

    let dir = common::temp_dir("mode");
    let path = dir.join("gasho").join("gpui.json");
    config::save(&path, &paired()).unwrap();
    assert_eq!(mode(path.parent().unwrap()), 0o700);
    assert_eq!(mode(&path), 0o600);

    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
    config::save(&path, &paired()).unwrap();
    assert_eq!(mode(&path), 0o600);
}

#[test]
fn saves_chat_text_size_and_reads_old_configs() {
    let dir = common::temp_dir("chat-text-size");
    let path = dir.join("gpui.json");
    let old = paired();
    config::save(&path, &old).unwrap();
    let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert!(json.get("chatTextSize").is_none());
    assert_eq!(config::load(&path).unwrap(), Some(old.clone()));

    let sized = Config {
        chat_text_size: Some(18),
        sidebar: Default::default(),
        notify: None,
        ..old
    };
    config::save(&path, &sized).unwrap();
    assert_eq!(config::load(&path).unwrap(), Some(sized));
}

// A header shown is not written; one hidden is, and read again.
#[test]
fn saves_the_session_header_hidden_and_reads_old_configs() {
    let dir = common::temp_dir("session-header");
    let path = dir.join("gpui.json");
    let old = paired();
    config::save(&path, &old).unwrap();
    let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert!(json.get("sessionHeaderHidden").is_none());
    assert!(!config::load(&path).unwrap().unwrap().session_header_hidden);

    let hidden = Config {
        session_header_hidden: true,
        ..old
    };
    config::save(&path, &hidden).unwrap();
    assert_eq!(config::load(&path).unwrap(), Some(hidden));
}

// 「テーマ」 (4rtofl/Gasho.Epic#1255): none picked is not written; one is, by its id, and read again on the next run.
#[test]
fn saves_the_theme_picked_and_reads_old_configs() {
    let dir = common::temp_dir("picked-theme");
    let path = dir.join("gpui.json");
    config::save(&path, &paired()).unwrap();
    let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert!(json.get("pickedTheme").is_none());
    assert_eq!(config::load(&path).unwrap().unwrap().picked_theme, None);

    let picked = Config {
        picked_theme: Some("ayu-dark".into()),
        ..paired()
    };
    config::save(&path, &picked).unwrap();
    let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(json["pickedTheme"], "ayu-dark");
    assert_eq!(config::load(&path).unwrap(), Some(picked));
}

// 「Ctrl+Enter で送信する」 (4rtofl/Gasho.Epic#1035): off is not written; on is, and read again on the next run.
#[test]
fn saves_ctrl_enter_send_and_reads_old_configs() {
    let dir = common::temp_dir("ctrl-enter-send");
    let path = dir.join("gpui.json");
    config::save(&path, &paired()).unwrap();
    let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert!(json.get("ctrlEnterSend").is_none());
    assert!(!config::load(&path).unwrap().unwrap().ctrl_enter_send);

    let on = Config {
        ctrl_enter_send: true,
        ..paired()
    };
    config::save(&path, &on).unwrap();
    let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(json["ctrlEnterSend"], true);
    assert_eq!(config::load(&path).unwrap(), Some(on));
}

// 「ヘッダーを Dynamic Island にする」 (4rtofl/Gasho.GPUI#1071 (2)): off is not written, and a file of before is off; on
// is, and read again on the next run.
#[test]
fn saves_the_island_header_and_reads_old_configs() {
    let dir = common::temp_dir("island-header");
    let path = dir.join("gpui.json");
    config::save(&path, &paired()).unwrap();
    let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert!(json.get("islandHeader").is_none());
    assert!(!config::load(&path).unwrap().unwrap().island_header);

    let on = Config {
        island_header: true,
        ..paired()
    };
    config::save(&path, &on).unwrap();
    let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(json["islandHeader"], true);
    assert_eq!(config::load(&path).unwrap(), Some(on));
}

// 4rtofl/Gasho.GPUI#1166 condition 5: context resolution defaults to ON (omitted from old configs), persists OFF
// across restarts, and restores ON.
#[test]
fn saves_github_ref_context_and_defaults_to_on() {
    let dir = common::temp_dir("github-ref-context");
    let path = dir.join("gpui.json");
    config::save(&path, &paired()).unwrap();
    let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert!(json.get("githubRefContext").is_none());
    let loaded = config::load(&path).unwrap().unwrap();
    assert!(loaded.github_ref_context_enabled());

    let off = Config {
        github_ref_context: Some(false),
        ..paired()
    };
    config::save(&path, &off).unwrap();
    let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(json["githubRefContext"], false);
    let loaded = config::load(&path).unwrap().unwrap();
    assert!(!loaded.github_ref_context_enabled());
    assert_eq!(loaded, off);
}

// 「言語」 of 設定 › 表示 (4rtofl/Gasho.Epic#1286): a file without it follows the OS's, with the rest as it was; one picked
// is read again on the next run.
#[test]
fn saves_the_language_picked_and_reads_old_configs() {
    let dir = common::temp_dir("language");
    let path = dir.join("gpui.json");
    let old = Config {
        chat_text_size: Some(18),
        sidebar: arranged(),
        ctrl_enter_send: true,
        ..paired()
    };
    config::save(&path, &old).unwrap();
    let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert!(json.get("language").is_none());
    let loaded = config::load(&path).unwrap().unwrap();
    assert_eq!(loaded.language, None);
    assert_eq!(loaded, old);

    let picked = Config {
        language: Some("en".into()),
        ..old
    };
    config::save(&path, &picked).unwrap();
    let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(json["language"], "en");
    assert_eq!(config::load(&path).unwrap(), Some(picked));
}

fn arranged() -> Sidebar {
    Sidebar {
        width: Some(300),
        repos: vec!["Gasho.GPUI".into()],
        order: vec!["m\u{1f}/b".into(), "m\u{1f}/a".into()],
        folded: vec!["m\u{1f}/a".into()],
        last_opened: [("m\u{1f}/a".to_owned(), "s1".to_owned())].into(),
        selected: Some("m\u{1f}/a".into()),
        ..Sidebar::default()
    }
}

#[test]
fn saves_the_sidebar_and_reads_it_again() {
    let dir = common::temp_dir("sidebar");
    let path = dir.join("gpui.json");
    let config = Config {
        sidebar: arranged(),
        ..paired()
    };
    config::save(&path, &config).unwrap();
    assert_eq!(config::load(&path).unwrap(), Some(config));

    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(
        json["sidebar"],
        serde_json::json!({
            "width": 300,
            "repos": ["Gasho.GPUI"],
            "order": ["m\u{1f}/b", "m\u{1f}/a"],
            "folded": ["m\u{1f}/a"],
            "lastOpened": {"m\u{1f}/a": "s1"},
            "selected": "m\u{1f}/a",
        })
    );
}

#[test]
fn no_worktree_selected_is_not_written_and_a_sidebar_without_it_selects_none() {
    let dir = common::temp_dir("sidebar-selected");
    let path = dir.join("gpui.json");
    let config = Config {
        sidebar: Sidebar {
            selected: None,
            ..arranged()
        },
        ..paired()
    };
    config::save(&path, &config).unwrap();
    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert!(json["sidebar"].get("selected").is_none());
    assert_eq!(config::load(&path).unwrap(), Some(config));

    // A gpui.json from before keeps its last_opened and selects nothing.
    std::fs::write(
        &path,
        r#"{"server":"http://127.0.0.1:7742","sidebar":{"lastOpened":{"m\u001f/a":"s1"}}}"#,
    )
    .unwrap();
    let loaded = config::load(&path).unwrap().unwrap();
    assert_eq!(loaded.sidebar.selected, None);
    assert_eq!(
        loaded.sidebar.last_opened.get("m\u{1f}/a").map(String::as_str),
        Some("s1")
    );
}

/// 4rtofl/Gasho.GPUI#842 (6): the plugin's tab open in the worktree open last is kept with it.
#[test]
fn the_plugin_s_tab_open_last_is_saved_and_read_again() {
    let dir = common::temp_dir("sidebar-selected-tab");
    let path = dir.join("gpui.json");
    let tab = |params: &[(&str, &str)]| PluginAt {
        plugin: "ci".into(),
        id: "runs".into(),
        params: (params.iter())
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect(),
    };
    for (tab, written) in [
        (tab(&[]), serde_json::json!({"plugin": "ci", "id": "runs"})),
        (
            tab(&[("run", "7")]),
            serde_json::json!({"plugin": "ci", "id": "runs", "params": {"run": "7"}}),
        ),
    ] {
        let config = Config {
            sidebar: Sidebar {
                selected_tab: Some(tab),
                ..arranged()
            },
            ..paired()
        };
        config::save(&path, &config).unwrap();
        let json: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(json["sidebar"]["selectedTab"], written);
        assert_eq!(config::load(&path).unwrap(), Some(config));
    }
}

#[test]
fn a_config_without_the_sidebar_opens_with_its_defaults_and_the_rest_as_it_was() {
    let dir = common::temp_dir("sidebar-old");
    let path = dir.join("gpui.json");
    std::fs::write(
        &path,
        r#"{"server":"http://127.0.0.1:7742","deviceId":"dev1","token":"tok1","name":"desk","chatTextSize":18}"#,
    )
    .unwrap();
    let loaded = config::load(&path).unwrap().unwrap();
    assert_eq!(loaded.sidebar, Sidebar::default());
    assert_eq!(loaded.server, "http://127.0.0.1:7742");
    assert_eq!(loaded.device, paired().device);
    assert_eq!(loaded.chat_text_size, Some(18));

    // Nor is it written out while it is the default.
    config::save(&path, &loaded).unwrap();
    let json: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert!(json.get("sidebar").is_none());
}

#[test]
fn a_sidebar_with_only_some_of_its_parts_takes_the_defaults_for_the_rest() {
    let dir = common::temp_dir("sidebar-partial");
    let path = dir.join("gpui.json");
    std::fs::write(
        &path,
        r#"{"server":"http://127.0.0.1:7742","sidebar":{"collapsed":true,"order":["k"]}}"#,
    )
    .unwrap();
    let loaded = config::load(&path).unwrap().unwrap();
    assert_eq!(
        loaded.sidebar,
        Sidebar {
            order: vec!["k".into()],
            ..Sidebar::default()
        }
    );
    assert_eq!(loaded.device, None);
}

#[test]
fn saves_notify_and_reads_old_configs() {
    let dir = common::temp_dir("notify");
    let path = dir.join("gpui.json");
    let old = paired();
    config::save(&path, &old).unwrap();
    let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert!(json.get("notify").is_none());

    let notified = Config {
        notify: Some(config::Notify {
            enabled: true,
            kinds: vec!["permission".into(), "idle".into()],
        }),
        ..old
    };
    config::save(&path, &notified).unwrap();
    let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(
        json["notify"],
        serde_json::json!({"enabled": true, "kinds": ["permission", "idle"]})
    );
    assert_eq!(config::load(&path).unwrap(), Some(notified));
}

// gasho-web's `gasho.backgroundList`: written only once the list was hidden.
#[test]
fn saves_the_background_list_hidden_and_reads_old_configs() {
    let dir = common::temp_dir("background");
    let path = dir.join("gpui.json");
    config::save(&path, &paired()).unwrap();
    let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert!(json.get("backgroundHidden").is_none());
    assert!(!config::load(&path).unwrap().unwrap().background_hidden);

    let hidden = Config {
        background_hidden: true,
        ..paired()
    };
    config::save(&path, &hidden).unwrap();
    let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(json["backgroundHidden"], true);
    assert_eq!(config::load(&path).unwrap(), Some(hidden));
}

// gasho-web's `gasho.files.wrap`, `gasho.files.source` and `gasho.branchList`: written only once one was changed.
#[test]
fn saves_the_panel_flags_and_reads_old_configs() {
    let dir = common::temp_dir("panel-flags");
    let path = dir.join("gpui.json");
    config::save(&path, &paired()).unwrap();
    let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert!(json.get("panelFlags").is_none());
    assert_eq!(config::load(&path).unwrap().unwrap().panel_flags, PanelFlags::default());

    let flagged = Config {
        panel_flags: PanelFlags {
            files_wrap: true,
            files_source: false,
            branches_folded: true,
        },
        ..paired()
    };
    config::save(&path, &flagged).unwrap();
    let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(
        json["panelFlags"],
        serde_json::json!({"filesWrap": true, "branchesFolded": true})
    );
    assert_eq!(config::load(&path).unwrap(), Some(flagged));
}

// gasho-web's `gasho.reactions.opened` and `gasho.reactions.last` (4rtofl/Gasho.Epic#823): written only once a Reaction
// was seen, and read back as they were.
#[test]
fn saves_when_the_reactions_were_opened_and_the_one_opened_last() {
    let dir = common::temp_dir("reactions-opened");
    let path = dir.join("gpui.json");
    config::save(&path, &paired()).unwrap();
    let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert!(json.get("reactionsOpened").is_none());
    assert!(json.get("reactionsLast").is_none());

    let opened = Config {
        reactions_opened: [("m1/a1".to_owned(), 1_765_800_000_000.)].into(),
        reactions_last: Some("m1/a1".into()),
        ..paired()
    };
    config::save(&path, &opened).unwrap();
    let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(
        json["reactionsOpened"],
        serde_json::json!({"m1/a1": 1_765_800_000_000.0})
    );
    assert_eq!(json["reactionsLast"], "m1/a1");
    assert_eq!(config::load(&path).unwrap(), Some(opened));
}

// The cards of G2RUSL a message was sent from (4rtofl/Gasho.GPUI#785): written only once there is one.
#[test]
fn saves_the_cards_a_message_was_sent_from() {
    let dir = common::temp_dir("sent-cards");
    let path = dir.join("gpui.json");
    config::save(&path, &paired()).unwrap();
    let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert!(json.get("sentCards").is_none());

    let sent = Config {
        sent_cards: vec!["m1/s1/a1/6tqf2d".into()],
        ..paired()
    };
    config::save(&path, &sent).unwrap();
    assert_eq!(config::load(&path).unwrap(), Some(sent));
}

/// Longer than the files a process of [`save_without_room`] can write.
fn long() -> Config {
    Config {
        home_tile_order: vec!["tile".repeat(1024)],
        ..paired()
    }
}

/// What the folder `dir` holds.
fn names(dir: &Path) -> Vec<String> {
    let entries = std::fs::read_dir(dir).unwrap();
    let mut names: Vec<String> = entries.map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    names
}

/// Names the file to [`saves_without_room`].
#[cfg(unix)]
const SAVE_TO: &str = "GASHO_TEST_SAVE_TO";

/// Saves [`long`] at `path` in a process of its own, whose files end after a block or two: the write after that kills
/// it, or fails as on a full disk once `trap` ignores the signal.
#[cfg(unix)]
fn save_without_room(path: &Path, trap: &str) -> std::process::Output {
    let saved = std::process::Command::new("sh")
        .arg("-c")
        .arg(format!(
            r#"ulimit -c 0; ulimit -f 1; {trap} exec "$0" --exact config::saves_without_room --ignored"#
        ))
        .arg(std::env::current_exe().unwrap())
        .env(SAVE_TO, path)
        .output()
        .unwrap();
    // With another name than the test's, none runs, and the process ends as if it had saved.
    let said = String::from_utf8_lossy(&saved.stdout);
    assert!(
        said.contains("running 1 test\n"),
        "config::saves_without_room did not run: {said}"
    );
    saved
}

#[cfg(unix)]
#[test]
#[ignore = "save_without_room runs it, in a process of its own"]
fn saves_without_room() {
    let path = std::env::var_os(SAVE_TO).expect("run by save_without_room");
    let error = config::save(Path::new(&path), &long()).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::FileTooLarge, "{error}");
}

// 4rtofl/Gasho.Epic#1246: the file was emptied before it was written.
#[cfg(unix)]
#[test]
fn an_app_killed_as_it_saves_leaves_the_file_as_it_was_and_the_next_save_goes_through() {
    use std::os::unix::{fs::PermissionsExt, process::ExitStatusExt};

    let dir = common::temp_dir("killed");
    let path = dir.join("gpui.json");
    config::save(&path, &paired()).unwrap();
    let killed = save_without_room(&path, "");
    assert_eq!(killed.status.signal(), Some(libc::SIGXFSZ), "{killed:?}");
    assert_eq!(config::load(&path).unwrap(), Some(paired()));

    let mut left = names(&dir);
    left.retain(|name| name != "gpui.json");
    // Linux signals the thread that writes, and it goes no further. macOS signals the process: until that ends it, the
    // thread may go on with the write that failed, and remove what it had written (4rtofl/Gasho.Epic#1719).
    let fewest = if cfg!(target_os = "macos") { 0 } else { 1 };
    assert!(
        (fewest..=1).contains(&left.len()),
        "what it had written, beside the file: {left:?}"
    );
    for name in &left {
        let mode = std::fs::metadata(dir.join(name)).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600, "the token is in it");
    }

    config::save(&path, &long()).unwrap();
    assert_eq!(config::load(&path).unwrap(), Some(long()));
}

#[cfg(unix)]
#[test]
fn a_save_that_fails_says_why_and_leaves_the_file_as_it_was_and_nothing_beside_it() {
    let dir = common::temp_dir("no-room");
    let path = dir.join("gpui.json");
    config::save(&path, &paired()).unwrap();
    let failed = save_without_room(&path, "trap '' XFSZ;");
    assert!(failed.status.success(), "{failed:?}");
    assert_eq!(config::load(&path).unwrap(), Some(paired()));
    assert_eq!(names(&dir), ["gpui.json"]);
}

// As dotfiles are kept: the link is the user's, and the file it leads to is written, made first when it is not there.
#[cfg(unix)]
#[test]
fn a_link_to_the_file_stays_a_link() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    let dir = common::temp_dir("link");
    let (path, kept) = (dir.join("gasho/gpui.json"), dir.join("dotfiles/gpui.json"));
    for file in [&path, &kept] {
        std::fs::create_dir(file.parent().unwrap()).unwrap();
    }
    symlink("../dotfiles/gpui.json", &path).unwrap();
    for config in [paired(), long()] {
        config::save(&path, &config).unwrap();
        assert!(std::fs::symlink_metadata(&path).unwrap().is_symlink());
        let written = std::fs::symlink_metadata(&kept).unwrap();
        assert!(written.is_file());
        assert_eq!(written.permissions().mode() & 0o777, 0o600);
        assert_eq!(config::load(&kept).unwrap(), Some(config));
    }
    assert_eq!(names(path.parent().unwrap()), ["gpui.json"]);
    assert_eq!(names(kept.parent().unwrap()), ["gpui.json"]);

    let around = dir.join("around.json");
    symlink("around.json", &around).unwrap();
    assert!(config::save(&around, &paired()).is_err(), "a link to itself");
}

#[cfg(unix)]
#[test]
fn saves_at_once_never_mix() {
    let dir = common::temp_dir("at-once");
    let path = dir.join("gpui.json");
    let configs: Vec<Config> = (1..=4)
        .map(|n| Config {
            home_tile_order: vec![n.to_string().repeat(n * 2000)],
            ..paired()
        })
        .collect();
    config::save(&path, &configs[0]).unwrap();
    std::thread::scope(|scope| {
        let path = &path;
        let saves: Vec<_> = configs
            .iter()
            .map(|config| scope.spawn(move || (0..25).for_each(|_| config::save(path, config).unwrap())))
            .collect();
        while saves.iter().any(|save| !save.is_finished()) {
            let read = config::load(path).unwrap().expect("always there");
            assert!(configs.contains(&read), "one of them, whole");
        }
    });
    assert_eq!(names(&dir), ["gpui.json"]);
}

#[cfg(windows)]
#[test]
fn a_file_another_program_holds_is_replaced_only_if_that_program_lets_it_be_renamed() {
    use std::os::windows::fs::OpenOptionsExt;
    // FILE_SHARE_READ and FILE_SHARE_WRITE without FILE_SHARE_DELETE, as C's `fopen` opens a file.
    const NOT_RENAMED: u32 = 0x1 | 0x2;

    let dir = common::temp_dir("held");
    let path = dir.join("gpui.json");
    config::save(&path, &paired()).unwrap();
    let held = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(NOT_RENAMED)
        .open(&path)
        .unwrap();
    config::save(&path, &long()).unwrap_err();
    assert_eq!(config::load(&path).unwrap(), Some(paired()));
    assert_eq!(names(&dir), ["gpui.json"]);
    drop(held);

    let _held = std::fs::File::open(&path).unwrap();
    config::save(&path, &long()).unwrap();
    assert_eq!(config::load(&path).unwrap(), Some(long()));
}
