use std::cmp::Ordering;

use gasho_gpui::plugin::{
    CatalogPlugin, PluginCatalog, PluginDaemonState, PluginGenre, PluginInfo, SettingKind, api_supported, available,
    by_genre, compare_versions, genre_name, genre_of, installed, not_in_catalog, parse_number, permissions_text,
    setting_text, setting_value, updates_of,
};
use gasho_gpui::state::{ClientToHub, HubToClient, Machines};
use serde_json::{Value, json};

fn read(json: &str) -> HubToClient {
    serde_json::from_str(json).unwrap()
}

fn sent(message: &ClientToHub) -> Value {
    serde_json::to_value(message).unwrap()
}

fn info(json: Value) -> PluginInfo {
    serde_json::from_value(json).unwrap()
}

fn plugin(id: &str, version: &str, genre: Option<&str>) -> CatalogPlugin {
    serde_json::from_value(
        json!({"id": id, "name": id, "version": version, "api": "1.0", "daemon": false,
        "genre": genre, "release": "r", "file": "f", "sha256": "0", "size": 1}),
    )
    .unwrap()
}

fn catalog(plugins: Vec<CatalogPlugin>, genres: Option<Vec<PluginGenre>>) -> PluginCatalog {
    PluginCatalog {
        repo: "4rtofl/Gasho.Plugins".into(),
        checked_at: Some(1.0),
        plugins,
        genres,
        ..PluginCatalog::default()
    }
}

fn genre(id: &str, name: &str) -> PluginGenre {
    PluginGenre {
        id: id.into(),
        name: name.into(),
    }
}

const INSTALLED: &str = r#"{"id":"github","manifest":{"id":"github","name":"GitHub","version":"1.2.0","api":"1.4",
    "description":"PR を出す","genre":"git","permissions":["session.input","worktree.remove"],
    "daemon":{"js":"daemon.js"},
    "settings":{
        "token":{"label":"トークン","scope":"server","type":"string","maxLength":40},
        "notify":{"label":"通知","scope":"server","type":"boolean","default":true},
        "limit":{"label":"件数","scope":"server","type":"number","default":5,"min":1,"max":50},
        "sort":{"label":"並び","scope":"server","type":"select","default":"new",
            "options":[{"value":"new","label":"新しい順"},{"value":"old","label":"古い順"}]},
        "theme":{"label":"色","scope":"browser","type":"string"},
        "future":{"label":"未来","scope":"server","type":"colorPicker"}}},
    "dev":false,"enabled":true,"hash":"abc","web":{"js":"/p/github/web.js"},
    "values":{"token":"secret","limit":8,"notify":true},"shared":{"big":[1,2,3]},
    "daemon":{"m1":{"state":"running"},"m2":{"state":"failed","error":"落ちた"},"m3":{"state":"newState"}}}"#;

#[test]
fn reads_an_installed_plugin_with_its_settings_in_the_manifest_order() {
    let info: PluginInfo = serde_json::from_str(INSTALLED).unwrap();
    assert_eq!(info.name(), "GitHub");
    assert!(info.enabled && !info.dev);
    assert_eq!(info.manifest.genre.as_deref(), Some("git"));
    assert!(info.manifest.daemon.is_some());
    let keys: Vec<&str> = info.manifest.settings.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(keys, ["token", "notify", "limit", "sort", "theme", "future"]);
    assert_eq!(
        info.manifest.settings[0].1.kind,
        SettingKind::String {
            default: None,
            max_length: Some(40)
        }
    );
    assert!(matches!(info.manifest.settings[3].1.kind, SettingKind::Select { ref options, .. } if options.len() == 2));
    assert_eq!(info.manifest.settings[5].1.kind, SettingKind::Unknown);
    assert_eq!(info.daemon["m1"].state, PluginDaemonState::Running);
    assert_eq!(info.daemon["m2"].error.as_deref(), Some("落ちた"));
    assert_eq!(info.daemon["m3"].state, PluginDaemonState::Unknown);
}

#[test]
fn only_the_known_server_settings_can_be_changed_from_here() {
    let info: PluginInfo = serde_json::from_str(INSTALLED).unwrap();
    let keys: Vec<&str> = info.server_settings().map(|(k, _)| k.as_str()).collect();
    assert_eq!(keys, ["token", "notify", "limit", "sort"]);
}

#[test]
fn a_setting_takes_the_value_gasho_hub_keeps_or_else_its_default() {
    let info: PluginInfo = serde_json::from_str(INSTALLED).unwrap();
    let setting = |key: &str| &info.manifest.settings.iter().find(|(k, _)| k == key).unwrap().1;
    assert_eq!(setting_value(&info, "token", setting("token")), Some(json!("secret")));
    assert_eq!(setting_value(&info, "limit", setting("limit")), Some(json!(8)));
    assert_eq!(setting_value(&info, "sort", setting("sort")), Some(json!("new")));
    assert_eq!(setting_value(&info, "theme", setting("theme")), None);
    assert_eq!(setting_text(Some(&json!(8))), "8");
    assert_eq!(setting_text(Some(&json!("x"))), "x");
    assert_eq!(setting_text(None), "");
}

#[test]
fn a_typed_number_is_sent_as_a_whole_number_when_it_is_one() {
    assert_eq!(parse_number(" 12 "), Ok(json!(12)));
    assert_eq!(parse_number("2.5"), Ok(json!(2.5)));
    assert_eq!(parse_number("-3"), Ok(json!(-3)));
    assert!(parse_number("").is_err());
    assert!(parse_number("abc").is_err());
    assert!(parse_number("NaN").is_err());
    assert!(parse_number("inf").is_err());
}

#[test]
fn a_plugin_that_names_little_is_still_read() {
    let info = info(
        json!({"id":"bare","enabled":false,"dev":true,"values":null,"manifest":{"settings":null,"permissions":null}}),
    );
    assert_eq!(info.name(), "bare");
    assert!(info.dev && info.values.is_empty() && info.manifest.settings.is_empty());
}

#[test]
fn compares_versions_as_gasho_hub_does() {
    assert_eq!(compare_versions("1.2.0", "1.2.0"), Ordering::Equal);
    assert_eq!(compare_versions("1.10.0", "1.9.9"), Ordering::Greater);
    assert_eq!(compare_versions("1.2.0-beta.1", "1.2.0"), Ordering::Less);
    assert_eq!(compare_versions("1.2.0", "1.2.0-beta.1"), Ordering::Greater);
    assert_eq!(compare_versions("1.2.0-beta.1", "1.2.0-beta.2"), Ordering::Less);
    assert_eq!(compare_versions("1.2.0+build", "1.2.0"), Ordering::Equal);
    // Not a version: 0.0.0, older than any.
    assert_eq!(compare_versions("x", "0.0.1"), Ordering::Less);
}

#[test]
fn the_plugin_api_must_have_the_same_major_and_a_minor_up_to_ours() {
    assert!(api_supported("1.0"));
    assert!(api_supported("1.21"));
    assert!(api_supported("1.24"));
    assert!(api_supported("1.28"));
    assert!(!api_supported("1.29"));
    assert!(!api_supported("2.0"));
    assert!(!api_supported("1"));
    assert!(!api_supported("x.y"));
}

#[test]
fn updates_are_the_newer_catalog_versions_of_plugins_not_being_developed() {
    let infos = [
        info(json!({"id":"a","manifest":{"version":"1.0.0"}})),
        info(json!({"id":"b","manifest":{"version":"2.0.0"}})),
        info(json!({"id":"c","manifest":{"version":"1.0.0"},"dev":true})),
        info(json!({"id":"d","manifest":{}})),
        info(json!({"id":"e","manifest":{"version":"1.0.0"}})),
    ];
    let catalog = catalog(
        vec![
            plugin("a", "1.1.0", None),
            plugin("b", "2.0.0", None),
            plugin("c", "9.0.0", None),
            plugin("d", "0.1.0", None),
        ],
        None,
    );
    let updates = updates_of(&infos, Some(&catalog));
    let mut ids: Vec<&str> = updates.keys().map(String::as_str).collect();
    ids.sort();
    assert_eq!(ids, ["a", "d"]);
    assert_eq!(updates["a"].version, "1.1.0");
    assert!(updates_of(&infos, None).is_empty());
}

#[test]
fn plugins_the_catalog_lacks_are_noted_only_after_a_good_reading() {
    let infos = [
        info(json!({"id":"a","manifest":{}})),
        info(json!({"id":"gone","manifest":{}})),
        info(json!({"id":"mine","manifest":{},"dev":true})),
    ];
    let mut catalog = catalog(vec![plugin("a", "1.0.0", None)], None);
    assert_eq!(not_in_catalog(&infos, Some(&catalog)), ["gone".to_owned()].into());
    catalog.error = Some("読めない".into());
    assert!(not_in_catalog(&infos, Some(&catalog)).is_empty());
    catalog.error = None;
    catalog.checked_at = None;
    assert!(not_in_catalog(&infos, Some(&catalog)).is_empty());
    assert!(not_in_catalog(&infos, None).is_empty());
}

#[test]
fn the_catalog_lists_plugins_under_its_genres_in_its_order() {
    let genres = vec![genre("tools", "ツール"), genre("git", "Git")];
    let plugins = [
        plugin("a", "1.0.0", Some("git")),
        plugin("b", "1.0.0", Some("tools")),
        plugin("c", "1.0.0", Some("unlisted")),
        plugin("d", "1.0.0", None),
        plugin("e", "1.0.0", Some("git")),
    ];
    let refs: Vec<&CatalogPlugin> = plugins.iter().collect();
    let groups = by_genre(&refs, Some(&genres)).unwrap();
    let shown: Vec<(Option<&str>, Vec<&str>)> = groups
        .iter()
        .map(|g| {
            (
                g.genre.map(|g| g.id.as_str()),
                g.plugins.iter().map(|p| p.id.as_str()).collect(),
            )
        })
        .collect();
    assert_eq!(
        shown,
        [
            (Some("tools"), vec!["b"]),
            (Some("git"), vec!["a", "e"]),
            (None, vec!["c", "d"])
        ]
    );
    // A genre with none of them is left out; no genres at all leaves the list as it is.
    let one: Vec<&CatalogPlugin> = vec![&plugins[1]];
    assert_eq!(by_genre(&one, Some(&genres)).unwrap().len(), 1);
    assert!(by_genre(&refs, Some(&[])).is_none());
    assert!(by_genre(&refs, None).is_none());
}

#[test]
fn an_installed_plugin_takes_its_own_genre_or_the_catalogs() {
    let own = info(json!({"id":"a","manifest":{"genre":"git"}}));
    let bare = info(json!({"id":"b","manifest":{}}));
    let catalog = catalog(
        vec![plugin("a", "1.0.0", Some("tools")), plugin("b", "1.0.0", Some("tools"))],
        Some(vec![genre("tools", "ツール")]),
    );
    assert_eq!(genre_of(&own, Some(&catalog)), Some("git"));
    assert_eq!(genre_of(&bare, Some(&catalog)), Some("tools"));
    assert_eq!(genre_of(&bare, None), None);
    assert_eq!(genre_name(Some(&catalog), Some("tools")), Some("ツール"));
    assert_eq!(genre_name(Some(&catalog), Some("git")), None);
    assert_eq!(genre_name(Some(&catalog), None), None);
}

#[test]
fn the_catalog_search_skips_installed_plugins_and_matches_every_word() {
    let infos = [info(json!({"id":"a","manifest":{}}))];
    let mut found = plugin("zeta", "1.0.0", Some("git"));
    found.description = Some("Pull Request を出す".into());
    let catalog = catalog(
        vec![plugin("a", "1.0.0", None), found, plugin("beta", "1.0.0", None)],
        Some(vec![genre("git", "Git 連携")]),
    );
    let ids = |query: &str| -> Vec<&str> {
        available(&infos, Some(&catalog), query)
            .iter()
            .map(|p| p.id.as_str())
            .collect()
    };
    assert_eq!(ids(""), ["beta", "zeta"]);
    assert_eq!(ids("pull request"), ["zeta"]);
    assert_eq!(ids("ＧＩＴ"), ["zeta"]);
    assert_eq!(ids("pull nothing"), Vec::<&str>::new());
    assert!(available(&infos, None, "").is_empty());
}

#[test]
fn installed_plugins_are_listed_by_name() {
    let infos = [
        info(json!({"id":"x","manifest":{"name":"beta"}})),
        info(json!({"id":"y","manifest":{"name":"Alpha"}})),
        info(json!({"id":"c","manifest":{}})),
    ];
    let ids: Vec<&str> = installed(&infos).iter().map(|i| i.id.as_str()).collect();
    assert_eq!(ids, ["y", "x", "c"]);
}

#[test]
fn permissions_are_said_in_words_and_an_unknown_one_as_it_is() {
    assert_eq!(permissions_text(&[]), None);
    assert_eq!(
        permissions_text(&["session.input".into(), "worktree.remove".into()]).as_deref(),
        Some("権限：セッションに発言を送る、worktree.remove")
    );
}

#[test]
fn writes_the_plugin_commands() {
    for (command, expected) in [
        (
            ClientToHub::PluginCatalogGet { refresh: false },
            json!({"type":"plugin.catalog.get"}),
        ),
        (
            ClientToHub::PluginCatalogGet { refresh: true },
            json!({"type":"plugin.catalog.get","refresh":true}),
        ),
        (
            ClientToHub::PluginEnable {
                request_id: "r".into(),
                plugin: "github".into(),
                enabled: false,
            },
            json!({"type":"plugin.enable","requestId":"r","plugin":"github","enabled":false}),
        ),
        (
            ClientToHub::PluginSetting {
                request_id: "r".into(),
                plugin: "github".into(),
                key: "limit".into(),
                value: Some(json!(8)),
            },
            json!({"type":"plugin.setting","requestId":"r","plugin":"github","key":"limit","value":8}),
        ),
        (
            ClientToHub::PluginSetting {
                request_id: "r".into(),
                plugin: "github".into(),
                key: "limit".into(),
                value: None,
            },
            json!({"type":"plugin.setting","requestId":"r","plugin":"github","key":"limit"}),
        ),
        (
            ClientToHub::PluginInstall {
                request_id: "r".into(),
                plugin: "github".into(),
            },
            json!({"type":"plugin.install","requestId":"r","plugin":"github"}),
        ),
        (
            ClientToHub::PluginUpdate {
                request_id: "r".into(),
                plugin: "github".into(),
            },
            json!({"type":"plugin.update","requestId":"r","plugin":"github"}),
        ),
        (
            ClientToHub::PluginRemove {
                request_id: "r".into(),
                plugin: "github".into(),
            },
            json!({"type":"plugin.remove","requestId":"r","plugin":"github"}),
        ),
    ] {
        assert_eq!(sent(&command), expected);
    }
}

#[test]
fn reads_the_plugin_messages() {
    let HubToClient::Plugins { plugins } = read(&format!(r#"{{"type":"plugins","plugins":[{INSTALLED}]}}"#)) else {
        panic!("plugins");
    };
    assert_eq!(plugins[0].id, "github");

    let HubToClient::PluginCatalog { catalog } = read(
        r#"{"type":"plugin.catalog","catalog":{"repo":"4rtofl/Gasho.Plugins","checkedAt":1700000000000,
        "updatedAt":"2026-01-01T00:00:00Z","loading":true,"error":"失敗",
        "genres":[{"id":"git","name":"Git"}],
        "plugins":[{"id":"github","name":"GitHub","version":"1.3.0","api":"1.4","daemon":true,"genre":"git",
        "permissions":["session.input"],"release":"github-v1.3.0","file":"github-1.3.0.tgz","sha256":"00","size":10}]}}"#,
    ) else {
        panic!("catalog");
    };
    assert_eq!(catalog.checked_at, Some(1_700_000_000_000.0));
    assert!(catalog.loading);
    assert_eq!(catalog.error.as_deref(), Some("失敗"));
    assert_eq!(catalog.genres.as_deref().unwrap()[0].name, "Git");
    assert!(catalog.plugins[0].daemon);

    let HubToClient::PluginResult { request_id, result } =
        read(r#"{"type":"plugin.result","requestId":"r1","result":{"ok":false,"error":"入れられません"}}"#)
    else {
        panic!("result");
    };
    assert_eq!(request_id, "r1");
    assert!(!result.ok);
    assert_eq!(result.error.as_deref(), Some("入れられません"));
}

#[test]
fn keeps_the_plugins_and_the_catalog_as_the_messages_leave_them() {
    let mut machines = Machines::default();
    assert!(machines.plugins.is_empty() && machines.catalog.is_none());
    machines.apply(&read(&format!(
        r#"{{"type":"snapshot","machines":[],"plugins":[{INSTALLED}],
        "catalog":{{"repo":"r","plugins":[]}}}}"#
    )));
    assert_eq!(machines.plugins.len(), 1);
    assert_eq!(machines.catalog.as_ref().unwrap().repo, "r");

    machines.apply(&read(
        r#"{"type":"plugins","plugins":[{"id":"a","manifest":{"name":"A"},"enabled":true}]}"#,
    ));
    assert_eq!(machines.plugins.len(), 1);
    assert_eq!(machines.plugins[0].id, "a");

    machines.apply(&read(
        r#"{"type":"plugin.catalog","catalog":{"repo":"r2","loading":true,"plugins":[]}}"#,
    ));
    assert_eq!(machines.catalog.as_ref().unwrap().repo, "r2");

    // A result changes nothing here: the plugins message that follows does.
    machines.apply(&read(
        r#"{"type":"plugin.result","requestId":"r","result":{"ok":true}}"#,
    ));
    assert_eq!(machines.plugins.len(), 1);

    // A snapshot from a gasho-hub without plugins: none left.
    machines.apply(&read(r#"{"type":"snapshot","machines":[]}"#));
    assert!(machines.plugins.is_empty() && machines.catalog.is_none());
}
