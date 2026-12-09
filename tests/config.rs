mod common;

use std::ffi::OsString;
use std::path::PathBuf;

use gasho_gpui::config::{self, Config, Device, PATH_VAR, resolve_path};

fn env<'a>(vars: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<OsString> + 'a {
    move |name| vars.iter().find(|(n, _)| *n == name).map(|(_, v)| OsString::from(v))
}

fn paired() -> Config {
    Config {
        chat_text_size: None,
        notify: None,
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
        Some(PathBuf::from("/home/a/.config/gasho/gpui.json"))
    );
}

#[test]
fn linux_uses_xdg_config_home() {
    let vars = [("XDG_CONFIG_HOME", "/xdg"), ("HOME", "/home/a")];
    assert_eq!(
        resolve_path("linux", env(&vars)),
        Some(PathBuf::from("/xdg/gasho/gpui.json"))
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
            Some(PathBuf::from("/home/a/.config/gasho/gpui.json"))
        );
    }
}

#[test]
fn macos_uses_application_support() {
    let vars = [("HOME", "/Users/a"), ("XDG_CONFIG_HOME", "/xdg")];
    assert_eq!(
        resolve_path("macos", env(&vars)),
        Some(PathBuf::from("/Users/a/Library/Application Support/gasho/gpui.json"))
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
                .join("gpui.json")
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
        notify: None,
        ..old
    };
    config::save(&path, &sized).unwrap();
    assert_eq!(config::load(&path).unwrap(), Some(sized));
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
