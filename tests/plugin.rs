// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use std::cmp::Ordering;

use std::collections::HashSet;

use gasho_gpui::plugin::{
    ABSORBED_NOTE, ABSORBED_PLUGINS, COMPONENT_VIEWS_NOTE, CatalogPlugin, OLD_MAKE_NOTE, PluginCatalog,
    PluginDaemonState, PluginGenre, PluginInfo, PluginTab, SettingKind, Tone, UpdateAll, UpdateTarget, WASM_API,
    api_supported, available, by_genre, compare_versions, enabled_themes, filter_entries, genre_name, genre_of,
    installed, installed_builtin, monogram, not_in_catalog, old_daemons_note, old_daemons_note_of_all, parse_number,
    permissions_text, plugin_entries, plugin_note, setting_text, setting_value, status_of, step_number, tab_counts,
    update_targets, updates_of,
};
use gasho_gpui::state::{ClientToHub, HubToClient, MachineInfo, Machines};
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

// HTML's `stepUp` and `stepDown`, by which the browser takes ↑ and ↓ in gasho-web's `<input type="number">`.
#[test]
fn an_arrow_steps_a_typed_number_as_a_browser_does() {
    let kind = |bounds: Value| -> SettingKind { serde_json::from_value(bounds).unwrap() };
    // The field, what was saved, what ↑ makes of it and what ↓ does (None: as it is).
    type Case = (&'static str, &'static str, Option<&'static str>, Option<&'static str>);
    let check = |kind: &SettingKind, cases: &[Case]| {
        for (typed, saved, up, down) in cases {
            assert_eq!(step_number(kind, typed, saved, true).as_deref(), *up, "↑ {typed:?}");
            assert_eq!(step_number(kind, typed, saved, false).as_deref(), *down, "↓ {typed:?}");
        }
    };
    check(
        &kind(json!({"type": "number", "min": 100, "max": 1050, "step": 100})),
        &[
            ("800", "800", Some("900"), Some("700")),
            // Between two steps, to the one on that side.
            ("850", "800", Some("900"), Some("800")),
            // None past the least and the most, and the most is not on a step.
            ("1000", "800", None, Some("900")),
            ("100", "800", Some("200"), None),
            ("50", "800", Some("100"), None),
            ("5000", "800", None, Some("1000")),
            // Nothing typed, or no number, is 0.
            ("", "800", Some("100"), None),
            ("x", "800", Some("100"), None),
        ],
    );
    // By 1 where it says none, from the number saved where it has no least.
    check(
        &kind(json!({"type": "number"})),
        &[
            ("5", "5", Some("6"), Some("4")),
            ("2.5", "2.5", Some("3.5"), Some("1.5")),
            ("0", "0", Some("1"), Some("-1")),
        ],
    );
    // No more digits than the step has: 0.2 and 0.1 are 0.3.
    check(
        &kind(json!({"type": "number", "min": 0, "max": 1, "step": 0.1})),
        &[
            ("0.2", "0.2", Some("0.3"), Some("0.1")),
            ("0.9", "0.2", Some("1"), Some("0.8")),
        ],
    );
    check(&kind(json!({"type": "string"})), &[("5", "5", None, None)]);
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
    assert!(api_supported("1.31"));
    assert!(!api_supported("1.32"));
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
    assert_eq!(permissions_text(&[], &[]), None);
    assert_eq!(
        permissions_text(&["session.input".into(), "worktree.remove".into()], &[]).as_deref(),
        Some("権限：セッションに発言を送る、worktree を削除する")
    );
    assert_eq!(
        permissions_text(
            &["session.notification".into(), "terminal".into(), "web.fetch".into()],
            &[]
        )
        .as_deref(),
        Some("権限：セッションの通知を受け取る、ターミナルを開く、web.fetch")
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
    machines.apply(read(&format!(
        r#"{{"type":"snapshot","machines":[],"plugins":[{INSTALLED}],
        "catalog":{{"repo":"r","plugins":[]}}}}"#
    )));
    assert_eq!(machines.plugins.len(), 1);
    assert_eq!(machines.catalog.as_ref().unwrap().repo, "r");

    machines.apply(read(
        r#"{"type":"plugins","plugins":[{"id":"a","manifest":{"name":"A"},"enabled":true}]}"#,
    ));
    assert_eq!(machines.plugins.len(), 1);
    assert_eq!(machines.plugins[0].id, "a");

    machines.apply(read(
        r#"{"type":"plugin.catalog","catalog":{"repo":"r2","loading":true,"plugins":[]}}"#,
    ));
    assert_eq!(machines.catalog.as_ref().unwrap().repo, "r2");

    // A result changes nothing here: the plugins message that follows does.
    machines.apply(read(r#"{"type":"plugin.result","requestId":"r","result":{"ok":true}}"#));
    assert_eq!(machines.plugins.len(), 1);

    // A snapshot from a gasho-hub without plugins: none left.
    machines.apply(read(r#"{"type":"snapshot","machines":[]}"#));
    assert!(machines.plugins.is_empty() && machines.catalog.is_none());
}

fn target(id: &str, to: &str) -> UpdateTarget {
    UpdateTarget {
        id: id.into(),
        name: id.to_uppercase(),
        from: "1.0.0".into(),
        to: to.into(),
        permissions: Vec::new(),
        commands: Vec::new(),
    }
}

#[test]
fn update_all_takes_the_plugins_this_gasho_can_update_by_name_with_the_permissions_they_ask_for() {
    let infos: Vec<PluginInfo> = serde_json::from_value(json!([
        {"id": "b", "manifest": {"name": "Bravo", "version": "1.0.0", "permissions": ["session.input"]}},
        {"id": "a", "manifest": {"name": "Alpha", "version": "2.0.0"}},
        {"id": "c", "manifest": {"name": "Charlie", "version": "1.0.0"}},
        {"id": "d", "dev": true, "manifest": {"name": "Delta", "version": "1.0.0"}},
        {"id": "e", "manifest": {"name": "Echo", "version": "1.0.0"}}]))
    .unwrap();
    let catalog: PluginCatalog = serde_json::from_value(json!({"repo": "r", "checkedAt": 1, "plugins": [
        {"id": "a", "version": "2.1.0", "api": "1.0"},
        {"id": "b", "version": "1.1.0", "api": "1.0", "permissions": ["session.input", "session.launch"]},
        // Not for this Gasho's plugin API.
        {"id": "c", "version": "1.1.0", "api": "9.0"},
        {"id": "d", "version": "1.1.0", "api": "1.0"},
        // Not newer.
        {"id": "e", "version": "1.0.0", "api": "1.0"}]}))
    .unwrap();
    let targets = update_targets(&infos, Some(&catalog));
    assert_eq!(
        targets,
        [
            UpdateTarget {
                id: "a".into(),
                name: "Alpha".into(),
                from: "2.0.0".into(),
                to: "2.1.0".into(),
                permissions: vec![],
                commands: vec![],
            },
            UpdateTarget {
                id: "b".into(),
                name: "Bravo".into(),
                from: "1.0.0".into(),
                to: "1.1.0".into(),
                permissions: vec!["session.input".into(), "session.launch".into()],
                commands: vec![],
            },
        ]
    );
    assert!(update_targets(&infos, None).is_empty());
}

#[test]
fn update_all_updates_one_plugin_at_a_time_in_order() {
    let mut all = UpdateAll::new(vec![target("a", "1.1.0"), target("b", "2.0.0")]);
    assert!(all.progress().is_none() && !all.is_finished());

    assert_eq!(all.begin_next(|_| true).map(|t| t.id), Some("a".into()));
    all.sent("r1".into());
    // The next waits for the answer.
    assert!(all.begin_next(|_| true).is_none());
    let (index, total, running) = all.progress().unwrap();
    assert_eq!((index, total, running.id.as_str()), (1, 2, "a"));
    // Another request's answer is not this one's.
    assert!(!all.answered("other", true, None));

    assert!(all.answered("r1", true, None));
    assert!(all.failures.is_empty());
    assert_eq!(all.begin_next(|_| true).map(|t| t.id), Some("b".into()));
    all.sent("r2".into());
    assert_eq!(all.progress().map(|(i, n, _)| (i, n)), Some((2, 2)));
    assert!(all.answered("r2", true, None));
    assert!(all.is_finished() && all.progress().is_none() && all.failures.is_empty());
}

#[test]
fn update_all_keeps_why_one_failed_and_goes_on_with_the_rest() {
    let mut all = UpdateAll::new(vec![target("a", "1.1.0"), target("b", "2.0.0"), target("c", "3.0.0")]);
    all.begin_next(|_| true);
    all.sent("r1".into());
    assert!(all.answered("r1", false, Some("取れません")));
    assert_eq!(all.failures["a"], "1.1.0 に更新できませんでした。取れません");

    // One that cannot be sent fails too, and the next is started.
    assert_eq!(all.begin_next(|_| true).map(|t| t.id), Some("b".into()));
    all.send_failed("gasho-hub に接続していません");
    assert_eq!(
        all.failures["b"],
        "2.0.0 に更新できませんでした。gasho-hub に接続していません"
    );

    assert_eq!(all.begin_next(|_| true).map(|t| t.id), Some("c".into()));
    all.sent("r3".into());
    assert!(all.answered("r3", false, None));
    assert_eq!(all.failures["c"], "3.0.0 に更新できませんでした。");
    assert!(all.is_finished());

    // Updating one by itself forgets how it went.
    all.forget("a");
    assert!(!all.failures.contains_key("a"));
}

#[test]
fn update_all_skips_what_was_updated_or_removed_meanwhile_and_stops_when_the_screen_is_left() {
    let mut all = UpdateAll::new(vec![target("a", "1.1.0"), target("b", "2.0.0"), target("c", "3.0.0")]);
    assert_eq!(all.begin_next(|t| t.id != "a").map(|t| t.id), Some("b".into()));
    assert_eq!(all.progress().map(|(i, n, _)| (i, n)), Some((2, 3)));
    all.sent("r2".into());

    // Left: the one being updated goes on, the rest are not started.
    all.cancel();
    assert!(!all.is_finished());
    assert!(all.answered("r2", true, None));
    assert!(all.begin_next(|_| true).is_none());
    assert!(all.is_finished());
    assert!(all.failures.is_empty());
}

// 4rtofl/Gasho.Epic#1234 (6-11): one that waits for another command keeps its place, and is updated once it does not.
#[test]
fn update_all_leaves_for_later_what_waits_for_another_command() {
    let mut all = UpdateAll::new(vec![target("a", "1.1.0"), target("b", "2.0.0"), target("c", "3.0.0")]);
    let next = |all: &mut UpdateAll, busy: &[&str]| {
        all.begin_next_free(|t| t.id != "c", |t| busy.contains(&t.id.as_str()))
            .map(|t| t.id)
    };
    assert_eq!(next(&mut all, &["a"]), Some("b".into()));
    assert_eq!(all.progress().map(|(i, n, _)| (i, n)), Some((1, 3)));
    assert!(all.waiting().is_none(), "b is being updated");
    all.sent("r1".into());
    assert!(all.answered("r1", true, None));

    // c was updated meanwhile: a alone is left, and waits.
    assert_eq!(next(&mut all, &["a"]), None);
    assert!(!all.is_finished() && all.progress().is_none() && all.failures.is_empty());
    assert_eq!(all.waiting().map(|(i, n, t)| (i, n, t.id.as_str())), Some((3, 3, "a")));

    assert_eq!(next(&mut all, &[]), Some("a".into()));
    all.sent("r2".into());
    assert!(all.answered("r2", true, None));
    assert!(all.is_finished() && all.waiting().is_none());
}

#[test]
fn a_plugin_gasho_took_in_and_a_second_theme_are_told_on_their_cards() {
    let infos: Vec<PluginInfo> = serde_json::from_value(json!([
        {"id": "pondering", "enabled": true, "manifest": {"name": "Pondering"}},
        {"id": "b-theme", "enabled": true, "hash": "h", "manifest": {"name": "Ayu", "theme": {"background": "#000"}}},
        {"id": "a-theme", "enabled": true, "hash": "h", "manifest": {"name": "Nord", "theme": {"background": "#111"}}},
        // Disabled, or with no files to serve: not a theme in use.
        {"id": "c-theme", "enabled": false, "hash": "h", "manifest": {"name": "Off", "theme": {}}},
        {"id": "d-theme", "enabled": true, "manifest": {"name": "Unread", "theme": {}}}]))
    .unwrap();
    assert_eq!(plugin_note(&infos, &infos[0]).as_deref(), Some(ABSORBED_NOTE));
    let ids: Vec<&str> = enabled_themes(&infos).iter().map(|i| i.id.as_str()).collect();
    assert_eq!(ids, ["a-theme", "b-theme"]);
    // The first by id is the one in use: the other is asked to be disabled.
    assert_eq!(plugin_note(&infos, &infos[2]), None);
    assert_eq!(
        plugin_note(&infos, &infos[1]).as_deref(),
        Some("テーマが2つ以上有効です。当てているのは Nord です。使わないテーマを無効にしてください。")
    );
    assert_eq!(plugin_note(&infos, &infos[3]), None);
}

fn grid_fixture() -> (Vec<PluginInfo>, PluginCatalog) {
    let infos: Vec<PluginInfo> = serde_json::from_value(json!([
        {"id": "git", "enabled": true, "manifest": {"name": "Git", "version": "1.0.0", "genre": "dev",
            "permissions": ["session.input"]}},
        {"id": "old", "enabled": false, "manifest": {"name": "Old", "version": "1.0.0"}}]))
    .unwrap();
    let catalog: PluginCatalog = serde_json::from_value(json!({"repo": "r", "checkedAt": 1,
        "genres": [{"id": "dev", "name": "開発"}, {"id": "look", "name": "見た目"}],
        "plugins": [
            {"id": "git", "name": "Git", "version": "1.1.0", "api": "1.0", "genre": "dev"},
            {"id": "kanban", "name": "Kanban", "version": "2.0.0", "api": "1.0", "genre": "dev",
                "description": "タスクを並べる", "permissions": ["terminal"], "daemon": true},
            {"id": "ayu", "name": "Ayu Dark", "version": "1.0.0", "api": "9.0", "genre": "look"}]}))
    .unwrap();
    (infos, catalog)
}

#[test]
fn the_grid_has_a_card_for_each_plugin_installed_or_in_the_catalog_by_name() {
    let (infos, catalog) = grid_fixture();
    let entries = plugin_entries(&infos, Some(&catalog), &HashSet::new());
    let ids: Vec<&str> = entries.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(ids, ["ayu", "git", "kanban", "old"]);
    let git = &entries[1];
    // The installed version, with the catalog's newer one to update to.
    assert_eq!(git.version.as_deref(), Some("1.0.0"));
    assert!(git.can_update() && git.info.is_some() && git.catalog.is_some());
    let kanban = &entries[2];
    assert!(kanban.info.is_none() && kanban.daemon);
    assert_eq!(kanban.permissions, ["terminal"]);
    // 入れているもの, 探す (installed or not), 更新.
    assert_eq!(tab_counts(&entries), [2, 3, 1]);

    // One being removed shows as not installed.
    let removed: HashSet<String> = ["git".to_owned()].into();
    let entries = plugin_entries(&infos, Some(&catalog), &removed);
    assert!(entries.iter().find(|e| e.id == "git").unwrap().info.is_none());
    assert_eq!(tab_counts(&entries), [1, 3, 0]);
}

// 4rtofl/Gasho.Epic#1234 (6-1), as gasho-web's `pluginEntries`: what a plugin's parts of plugin API 2 (`wasm`) ask of
// Gasho is among what the plugin asks, once; of the version installed, or else of the catalog's.
#[test]
fn a_card_has_what_the_parts_of_plugin_api_2_ask_too() {
    let infos = [
        info(
            json!({"id": "git", "manifest": {"name": "Git", "version": "1.0.0", "permissions": ["session.input"],
            "wasm": {"api": "2.0", "permissions": ["process", "session.input"], "commands": ["git"]}}}),
        ),
        info(json!({"id": "old", "manifest": {"name": "Old", "version": "1.0.0"}})),
    ];
    let catalog: PluginCatalog = serde_json::from_value(json!({"repo": "r", "checkedAt": 1, "plugins": [
        {"id": "git", "version": "1.1.0", "api": "1.0"},
        {"id": "old", "version": "1.1.0", "api": "1.0", "wasm": {"permissions": ["terminal"]}},
        {"id": "word", "version": "1.1.0", "api": "1.0", "wasm": {"api": "2.0", "permissions": ["process"],
            "commands": ["claude"]}},
        {"id": "null", "version": "1.1.0", "api": "1.0", "wasm": {"permissions": null, "commands": null}}]}))
    .unwrap();
    let entries = plugin_entries(&infos, Some(&catalog), &HashSet::new());
    let asks: Vec<(&str, Vec<&str>)> = entries
        .iter()
        .map(|e| (e.id.as_str(), e.permissions.iter().map(String::as_str).collect()))
        .collect();
    assert_eq!(
        asks,
        [
            ("git", vec!["session.input", "process"]),
            ("null", vec![]),
            ("old", vec![]),
            ("word", vec!["process"]),
        ]
    );
    assert_eq!(
        permissions_text(&entries[3].permissions, &[]).as_deref(),
        Some("権限：コマンドを動かす")
    );
}

// 4rtofl/Gasho.GPUI#838, in the same words as gasho-web's `PERMISSION_NAMES`: the permissions of plugin API 2.1 are said
// in words before the plugin is added (CatalogPlugin::asks) and on its card, and one this app does not know as it is.
#[test]
fn the_permissions_of_plugin_api_2_1_are_said_in_words_and_an_unknown_one_as_it_is() {
    let wasm = json!({"api": "2.1", "daemon": "daemon.wasm", "permissions": ["github.read", "github.write", "files.read",
        "session.read", "session.ask", "future.permission"]});
    let said = "権限：GitHub を読む、GitHub に書き込む、リポジトリのファイルを読む、セッションの会話を読む、\
                セッションの写しに質問する、future.permission";
    let catalog: PluginCatalog = serde_json::from_value(json!({"repo": "r", "checkedAt": 1, "plugins": [
        {"id": "reader", "version": "1.0.0", "api": "1.21", "wasm": wasm.clone()}]}))
    .unwrap();
    assert_eq!(
        permissions_text(&catalog.plugins[0].asks(), &[]).as_deref(),
        Some(said),
        "before it is added"
    );
    let infos = [info(
        json!({"id": "reader", "manifest": {"name": "Reader", "version": "1.0.0", "wasm": wasm}}),
    )];
    for (what, infos) in [("in the catalog", &infos[..0]), ("installed", &infos[..])] {
        let entries = plugin_entries(infos, Some(&catalog), &HashSet::new());
        assert_eq!(entries.len(), 1, "{what}");
        assert_eq!(
            permissions_text(&entries[0].permissions, &[]).as_deref(),
            Some(said),
            "{what}"
        );
    }
}

#[test]
fn a_tab_a_genre_and_the_words_of_the_search_box_narrow_the_cards() {
    let (infos, catalog) = grid_fixture();
    let entries = plugin_entries(&infos, Some(&catalog), &HashSet::new());
    let ids = |tab, genre: Option<&str>, query: &str| -> Vec<String> {
        filter_entries(&entries, tab, genre, query, Some(&catalog))
            .into_iter()
            .map(|e| e.id.clone())
            .collect()
    };
    assert_eq!(ids(PluginTab::Find, None, ""), ["ayu", "git", "kanban"]);
    assert_eq!(ids(PluginTab::Find, Some("dev"), ""), ["git", "kanban"]);
    assert_eq!(ids(PluginTab::Installed, None, ""), ["git", "old"]);
    assert_eq!(ids(PluginTab::Updates, None, ""), ["git"]);
    // In the description, the id and the genre's name too, any case.
    assert_eq!(ids(PluginTab::Find, None, "タスク"), ["kanban"]);
    assert_eq!(ids(PluginTab::Find, None, "KANBAN"), ["kanban"]);
    assert_eq!(ids(PluginTab::Find, None, "見た目"), ["ayu"]);
    assert!(ids(PluginTab::Find, None, "nothing").is_empty());
}

#[test]
fn a_card_tile_has_the_letters_of_the_name() {
    assert_eq!(monogram("GitHub Review"), "GR");
    assert_eq!(monogram("Git"), "Git");
    assert_eq!(monogram("GitHub"), "GH");
    assert_eq!(monogram("kanban"), "K");
    assert_eq!(monogram("just-chat"), "JC");
    assert_eq!(monogram("カンバン"), "カ");
    assert_eq!(monogram(""), "");
}

#[test]
fn what_is_to_know_of_a_plugin_comes_most_pressing_first() {
    let (mut infos, catalog) = grid_fixture();
    infos[0].error = Some("読めません".into());
    infos[0].manifest.wasm = serde_json::from_value(json!({"api": "2.0", "daemon": "daemon.wasm"})).unwrap();
    infos[0].daemon = serde_json::from_value(json!({"m1": {"state": "failed"}, "m2": {"state": "old"}})).unwrap();
    infos[0].dev = true;
    let entries = plugin_entries(&infos, Some(&catalog), &HashSet::new());
    let git = entries.iter().find(|e| e.id == "git").unwrap();
    let status = status_of(git, &["m1", "m2"], true, Some("注意"), true);
    assert_eq!(
        status,
        [
            ("読めません".to_owned(), Tone::Error),
            ("working server で動かせていません。".to_owned(), Tone::Error),
            (
                "gasho-daemon が古い working server があります。".to_owned(),
                Tone::Warning
            ),
            ("GashoPlugins の一覧にありません。".to_owned(), Tone::Warning),
            ("注意".to_owned(), Tone::Warning),
            ("開発中（リンクで入れたもの）".to_owned(), Tone::Muted),
            (COMPONENT_VIEWS_NOTE.to_owned(), Tone::Muted),
        ]
    );
    let old = entries.iter().find(|e| e.id == "old").unwrap();
    assert_eq!(
        status_of(old, &[], false, None, false),
        [("無効にしています。".to_owned(), Tone::Muted)]
    );
    // Not installed: only that this Gasho cannot use it.
    let ayu = entries.iter().find(|e| e.id == "ayu").unwrap();
    assert_eq!(
        status_of(ayu, &[], false, None, false),
        [(
            "この Gasho では使えません（プラグインの API 9.0 が要ります）。".to_owned(),
            Tone::Warning
        )]
    );
}

#[test]
fn a_plugin_of_plugin_api_2_is_read_with_its_components_and_contributions() {
    let i = info(json!({
        "id": "word-meaning", "enabled": true,
        "manifest": {"id": "word-meaning", "version": "1.2.0", "api": "1.21",
            "wasm": {"api": "2.0", "daemon": "daemon.wasm", "app": "app.wasm",
                "contributes": {"answerSelection": [{"id": "meaning", "label": "意味を調べる", "icon": "book-open", "parts": ["app", "daemon", "hologram"]}]}}},
        "components": [{"part": "app", "sha256": "ab", "size": 12}],
        "daemon": {"m1": {"state": "running", "wasm": true}},
        "hub": {"state": "running"},
    }));
    let wasm = i.manifest.wasm.as_ref().unwrap();
    assert_eq!(wasm.app.as_deref(), Some("app.wasm"));
    let c = &wasm.contributes["answerSelection"][0];
    assert_eq!(
        c.parts,
        Some(vec![
            gasho_gpui::plugin::PartKind::App,
            gasho_gpui::plugin::PartKind::Daemon,
            gasho_gpui::plugin::PartKind::Unknown
        ])
    );
    assert_eq!(i.components[0].sha256, "ab");
    assert_eq!(i.components[0].size, 12);
    assert!(i.daemon["m1"].wasm);
    assert_eq!(i.hub.as_ref().unwrap().state, PluginDaemonState::Running);
    // A plugin of plugin API 1 only has none of them.
    let old = info(json!({"id": "x", "daemon": {"m1": {"state": "running"}}}));
    assert!(old.manifest.wasm.is_none() && old.components.is_empty() && old.hub.is_none());
    assert!(!old.daemon["m1"].wasm);
}

// 4rtofl/Gasho.Epic#1239 (6-5), as gasho-web's `PLUGIN_API`: a plugin for plugin API 1.31 is added and updated as any
// other, and the card of one for 1.32 says that this Gasho cannot use it.
#[test]
fn a_plugin_for_plugin_api_1_31_can_be_used_and_one_for_1_32_cannot() {
    let catalog: PluginCatalog = serde_json::from_value(json!({"repo": "r", "checkedAt": 1, "plugins": [
        {"id": "new", "version": "1.1.0", "api": "1.31"},
        {"id": "newer", "version": "1.1.0", "api": "1.32"}]}))
    .unwrap();
    let status = |id: &str| {
        let entries = plugin_entries(&[], Some(&catalog), &HashSet::new());
        let entry = entries.iter().find(|e| e.id == id).unwrap();
        status_of(entry, &[], false, None, false)
    };
    assert!(status("new").is_empty());
    assert_eq!(
        status("newer"),
        [(
            "この Gasho では使えません（プラグインの API 1.32 が要ります）。".to_owned(),
            Tone::Warning
        )]
    );
    let infos: Vec<PluginInfo> = serde_json::from_value(json!([
        {"id": "new", "enabled": true, "manifest": {"name": "new", "version": "1.0.0"}},
        {"id": "newer", "enabled": true, "manifest": {"name": "newer", "version": "1.0.0"}}]))
    .unwrap();
    let targets = update_targets(&infos, Some(&catalog));
    assert_eq!(targets.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(), ["new"]);
}

// 4rtofl/Gasho.GPUI#852 (9): a plugin whose screens are all of plugin API 2 names that alone. It is added and updated as
// far as this Gasho draws them, and the card of one for a later one says that this Gasho cannot use it.
#[test]
fn a_plugin_for_plugin_api_2_can_be_used_up_to_the_one_drawn_here() {
    let (major, minor) = WASM_API.split_once('.').unwrap();
    let minor: u32 = minor.parse().unwrap();
    assert_eq!((major, minor), ("2", 2));
    let later = format!("2.{}", minor + 1);
    for api in ["2.0", "2.1", WASM_API] {
        assert!(api_supported(api), "{api}");
    }
    for api in [later.as_str(), "2.10", "2", "2.", "2.2.0", "2.x", "3.0"] {
        assert!(!api_supported(api), "{api}");
    }
    let catalog: PluginCatalog = serde_json::from_value(json!({"repo": "r", "checkedAt": 1, "plugins": [
        {"id": "moved", "version": "2.0.0", "api": WASM_API}, {"id": "later", "version": "2.0.0", "api": later}]}))
    .unwrap();
    let infos: Vec<PluginInfo> = serde_json::from_value(json!([
        {"id": "moved", "enabled": true, "manifest": {"version": "1.0.0", "api": "1.21"}},
        {"id": "later", "enabled": true, "manifest": {"version": "1.0.0", "api": "1.21"}}]))
    .unwrap();
    let targets = update_targets(&infos, Some(&catalog));
    assert_eq!(targets.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(), ["moved"]);
    let entries = plugin_entries(&[], Some(&catalog), &HashSet::new());
    let status = |id: &str| status_of(entries.iter().find(|e| e.id == id).unwrap(), &[], false, None, false);
    assert!(status("moved").is_empty());
    let why = format!("この Gasho では使えません（プラグインの API {later} が要ります）。");
    assert_eq!(status("later"), [(why, Tone::Warning)]);
}

// 4rtofl/Gasho.GPUI#852 (9): the Chat this app has works with just-chat for the plugin API it was made for, and for the
// plugin API 2 as far as this Gasho knows it. What else is built in works for its own alone.
#[test]
fn the_built_in_chat_works_with_just_chat_of_plugin_api_2_too() {
    let of = |id: &str, api: &str| [info(json!({"id": id, "enabled": true, "manifest": {"api": api}}))];
    for api in ["1.30", "2.0", WASM_API] {
        assert!(
            installed_builtin(&of("just-chat", api), "just-chat", "1.30").is_ok(),
            "{api}"
        );
    }
    for api in ["1.29", "1.31", "2.99", "3.0", ""] {
        assert!(
            installed_builtin(&of("just-chat", api), "just-chat", "1.30").is_err(),
            "{api}"
        );
    }
    let test = "gpui-terminal-test";
    assert!(installed_builtin(&of(test, "1.22"), test, "1.22").is_ok());
    assert!(installed_builtin(&of(test, WASM_API), test, "1.22").is_err());
}

// 4rtofl/Gasho.GPUI#631's completion condition 10, as gasho-web's install dialog: the commands the parts of plugin API 2
// may run are said before the plugin is added, and only when they ask to run commands ("process").
#[test]
fn the_commands_of_the_parts_of_plugin_api_2_are_said_only_when_they_ask_to_run_them() {
    let catalog: PluginCatalog = serde_json::from_value(json!({"repo": "r", "checkedAt": 1, "plugins": [
        {"id": "word", "version": "1.2.0", "api": "1.0", "wasm": {"api": "2.0", "permissions": ["process"],
            "commands": ["claude", "git"]}},
        {"id": "quiet", "version": "1.0.0", "api": "1.0", "wasm": {"api": "2.0", "permissions": ["session.input"],
            "commands": ["git"]}},
        {"id": "null", "version": "1.0.0", "api": "1.0", "wasm": {"permissions": ["process"], "commands": null}},
        {"id": "old", "version": "1.0.0", "api": "1.0"}]}))
    .unwrap();
    let runs: Vec<(&str, Vec<&str>)> = catalog
        .plugins
        .iter()
        .map(|p| (p.id.as_str(), p.runs().iter().map(String::as_str).collect()))
        .collect();
    assert_eq!(
        runs,
        [
            ("word", vec!["claude", "git"]),
            ("quiet", vec![]),
            ("null", vec![]),
            ("old", vec![]),
        ]
    );
}

// Gasho Canary draws the views of a plugin's parts of plugin API 2 (the trial feature wasm-plugins): its card does not
// say that what it adds to the screens does not run here. Gasho draws none, and says it (COMPONENT_VIEWS_NOTE).
#[test]
fn only_gasho_canary_draws_the_views_of_the_parts_of_plugin_api_2() {
    let plugin = |wasm: Value| {
        info(
            json!({"id": "word-meaning", "enabled": true, "manifest": {"name": "言葉の意味", "version": "1.2.0",
            "api": "1.21", "web": {"answerSelection": []}, "wasm": wasm}}),
        )
    };
    let drawn = plugin(json!({"api": "2.0", "daemon": "daemon.wasm", "app": "app.wasm",
        "contributes": {"answerSelection": [{"id": "meaning", "label": "意味を調べる", "parts": ["app", "daemon"]}]}}));
    assert_eq!(gasho_gpui::trial::draws_plugin_views(&drawn), cfg!(feature = "canary"));
    // Its list of the sessions is no view, and shows in the sidebar (4rtofl/Gasho.GPUI#845).
    let list = plugin(json!({"api": "2.0", "hub": "hub.wasm",
        "contributes": {"sessionCategories": [{"id": "session-categories"}]}}));
    assert_eq!(gasho_gpui::trial::draws_plugin_views(&list), cfg!(feature = "canary"));
    // Nothing for a place this app draws in (one it does not know), or no parts of plugin API 2: nothing drawn, in either build.
    let elsewhere = plugin(json!({"api": "2.0", "daemon": "daemon.wasm",
        "contributes": {"placeOfANewerGasho": [{"id": "panel", "label": "パネル"}]}}));
    assert!(!gasho_gpui::trial::draws_plugin_views(&elsewhere));
    assert!(!gasho_gpui::trial::draws_plugin_views(&plugin(Value::Null)));
    // A disabled plugin's views are not offered.
    let mut disabled = drawn.clone();
    disabled.enabled = false;
    assert!(!gasho_gpui::trial::draws_plugin_views(&disabled));
}

/// The manifests of the old make (4rtofl/Gasho.GPUI#866, as gasho-hub's `ErrOldMake`): a part of plugin API 1, and no
/// view of a component.
fn of_the_old_make() -> [Value; 5] {
    [
        json!({"version": "1.0.0", "api": "1.7", "web": {"js": "web.js"}}),
        json!({"version": "1.0.0", "api": "1.0", "daemon": {"js": "daemon.js"}}),
        json!({"version": "1.0.0", "api": "1.31", "web": {"js": "web.js"}, "daemon": {"js": "daemon.js"},
            "wasm": {"api": "2.1", "daemon": "daemon.wasm"}}),
        json!({"version": "1.0.0", "api": "1.21", "web": {"js": "web.js"},
            "wasm": {"api": "2.0", "daemon": "daemon.wasm", "contributes": {"page": []}}}),
        json!({"version": "1.0.0", "api": "1.6", "web": {"js": "web.js"}, "theme": {"background": "#000"}}),
    ]
}

/// Those that are not: with no part of plugin API 1, or with one beside the view of a component.
fn not_of_the_old_make() -> [Value; 4] {
    [
        json!({"version": "1.0.0", "api": "1.6", "theme": {"background": "#000"}}),
        json!({"version": "1.0.0", "api": "1.21", "wasm": {"api": "2.0", "daemon": "daemon.wasm"}}),
        json!({"version": "1.0.0", "api": "2.2", "wasm": {"api": "2.2", "hub": "hub.wasm",
            "contributes": {"page": [{"id": "main", "label": "画面"}]}}}),
        json!({"version": "1.1.0", "api": "1.31", "web": {"js": "web.js"}, "daemon": {"js": "daemon.js"},
            "wasm": {"api": "2.1", "hub": "hub.wasm", "contributes": {"sessionCategories": [{"id": "sessions"}]}}}),
    ]
}

/// What the plugins screen tells of the only plugin `info`, with `catalog` read, and whether it offers an update.
fn told(info: &PluginInfo, catalog: Option<&PluginCatalog>) -> (Vec<(String, Tone)>, bool) {
    let infos = std::slice::from_ref(info);
    let entries = plugin_entries(infos, catalog, &HashSet::new());
    let entry = entries.iter().find(|e| e.id == info.id).unwrap();
    let note = plugin_note(infos, info);
    let status = status_of(entry, &["m1"], false, note.as_deref(), false);
    (status, entry.can_update())
}

// 4rtofl/Gasho.GPUI#866 (1): a plugin of the old make says once that it is to be updated: by this app, of a gasho-hub
// that says nothing, whatever its daemon part does; by gasho-hub's words alone, where it says why.
#[test]
fn a_plugin_of_the_old_make_says_once_that_it_is_to_be_updated() {
    assert_eq!(
        OLD_MAKE_NOTE,
        "このプラグインは古い作り（web.js・daemon.js）なので、動かせません。新しいバージョンに更新してください。"
    );
    let once = [(OLD_MAKE_NOTE.to_owned(), Tone::Error)];
    for manifest in of_the_old_make() {
        for daemon in [
            json!({}),
            json!({"m1": {"state": "running"}}),
            json!({"m1": {"state": "failed", "error": "落ちた"}}),
        ] {
            let info = info(json!({"id": "p", "enabled": true, "hash": "a", "manifest": manifest, "daemon": daemon}));
            assert_eq!(told(&info, None).0, once, "{manifest} {daemon}");
        }
    }
    // As the gasho-hub that runs none of them tells of it: with none of its parts, and why.
    let bare = json!({"id": "p", "version": "1.0.0", "api": "1.7"});
    let stopped = |why: &str, manifest: &Value| {
        let info = info(json!({"id": "p", "enabled": true, "manifest": manifest, "error": why}));
        told(&info, None).0
    };
    assert_eq!(stopped(OLD_MAKE_NOTE, &bare), once);
    let other = "gasho-plugin.json が読めません。";
    for manifest in of_the_old_make() {
        assert_eq!(
            stopped(other, &manifest),
            [(other.to_owned(), Tone::Error)],
            "{manifest}"
        );
    }
}

// 4rtofl/Gasho.GPUI#866 (1): the gasho-hub that runs none of the old make lists one with no part and no hash, and with why:
// that is said once. Of one whose parts Gasho took in, which has no newer version, only that it is to be removed.
#[test]
fn what_a_gasho_hub_stopped_says_one_thing_to_do() {
    let stopped = |id: &str| {
        let info = info(json!({"id": id, "enabled": true, "values": {}, "error": OLD_MAKE_NOTE,
            "manifest": {"id": id, "name": id, "version": "1.0.0", "api": "1.7"}}));
        told(&info, None).0
    };
    assert_eq!(stopped("git"), [(OLD_MAKE_NOTE.to_owned(), Tone::Error)]);
    for id in ABSORBED_PLUGINS {
        assert_eq!(stopped(id), [(ABSORBED_NOTE.to_owned(), Tone::Warning)], "{id}");
    }
}

// 4rtofl/Gasho.GPUI#866 (6): the built-in Chat goes on with a just-chat of the old make that gasho-hub runs still: nothing
// tells to update it, and how its daemon part stands is told as before. Stopped by gasho-hub, it says so.
#[test]
fn just_chat_that_gasho_hub_runs_still_is_not_told_to_be_updated() {
    let just_chat = |of: Value| {
        let mut of = of;
        of["id"] = json!("just-chat");
        of["enabled"] = json!(true);
        of["manifest"] = json!({"version": "1.3.0", "api": "1.30", "web": {"js": "web.js"},
            "daemon": {"js": "daemon.js"}, "wasm": {"api": "2.0", "daemon": "daemon.wasm"}});
        told(&info(of), None).0
    };
    let running = json!({"hash": "a", "daemon": {"m1": {"state": "running"}}});
    assert!(just_chat(running).is_empty());
    let failed = json!({"hash": "a", "daemon": {"m1": {"state": "failed", "error": "落ちた"}}});
    assert_eq!(
        just_chat(failed),
        [("working server で動かせていません。".to_owned(), Tone::Error)]
    );
    let stopped = just_chat(json!({"error": OLD_MAKE_NOTE}));
    assert_eq!(stopped, [(OLD_MAKE_NOTE.to_owned(), Tone::Error)]);
}

// 4rtofl/Gasho.GPUI#866 (2): it is updated as any other, and then says nothing.
#[test]
fn a_plugin_of_the_old_make_is_updated_and_says_nothing_then() {
    let newer = PluginCatalog {
        checked_at: Some(1.),
        plugins: vec![CatalogPlugin {
            api: "2.2".into(),
            ..plugin("p", "2.0.0", None)
        }],
        ..PluginCatalog::default()
    };
    for manifest in of_the_old_make() {
        let old = info(json!({"id": "p", "enabled": true, "manifest": manifest}));
        assert!(told(&old, Some(&newer)).1, "{manifest}");
    }
    let updated = info(
        json!({"id": "p", "enabled": true, "manifest": {"version": "2.0.0", "api": "2.2",
        "wasm": {"api": "2.2", "hub": "hub.wasm", "contributes": {"page": [{"id": "main"}]}}}}),
    );
    assert_eq!(told(&updated, Some(&newer)), (vec![], false));
}

// 4rtofl/Gasho.GPUI#866 (3): the others say what they did, and one whose parts Gasho took in is to be removed, not
// updated.
#[test]
fn the_other_plugins_say_what_they_did() {
    for manifest in not_of_the_old_make() {
        let info = info(json!({"id": "p", "enabled": true, "hash": "a", "manifest": manifest}));
        assert!(told(&info, None).0.is_empty(), "{manifest}");
    }
    let absorbed = info(json!({"id": "pondering", "enabled": true, "manifest": of_the_old_make()[0]}));
    assert_eq!(told(&absorbed, None).0, [(ABSORBED_NOTE.to_owned(), Tone::Warning)]);
}

// 4rtofl/Gasho.GPUI#866 (5): none of this repository's plugins is of web.js or daemon.js.
#[test]
fn no_plugin_of_this_repository_is_of_the_old_make() {
    let plugins = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("plugins");
    let mut read = 0;
    for folder in std::fs::read_dir(plugins).unwrap() {
        let folder = folder.unwrap().path();
        for part in ["web.js", "daemon.js"] {
            assert!(!folder.join(part).exists(), "{} has {part}", folder.display());
        }
        let Ok(manifest) = std::fs::read_to_string(folder.join("gasho-plugin.json")) else {
            continue;
        };
        let manifest: Value = serde_json::from_str(&manifest).unwrap();
        assert!(
            manifest.get("web").is_none() && manifest.get("daemon").is_none(),
            "{manifest}"
        );
        for part in ["daemon", "hub", "app"] {
            if let Some(file) = manifest["wasm"].get(part) {
                assert!(
                    folder.join(file.as_str().unwrap()).exists(),
                    "{} has {file}",
                    folder.display()
                );
            }
        }
        read += 1;
    }
    assert!(read > 0);
}

/// The working servers a plugin's newer version is weighed against (4rtofl/Gasho.GPUI#853 (6)).
fn machines(of: Value) -> Vec<MachineInfo> {
    serde_json::from_value(of).unwrap()
}

// 4rtofl/Gasho.GPUI#853 (6): before a plugin is added or updated, it is told which of the working servers connected have
// a gasho-daemon too old for its daemon part, of plugin API 2.2 or later: one that says none, or an older one.
#[test]
fn the_working_servers_too_old_for_a_plugin_are_told_before_it_is_added() {
    let machines = machines(json!([
        {"id": "m1", "name": "linux", "connected": true, "wasmApi": "2.0"},
        {"id": "m2", "name": "mac", "connected": true},
        {"id": "m3", "name": "new", "connected": true, "wasmApi": "2.2"},
        {"id": "m4", "name": "newer", "connected": true, "wasmApi": "2.10"},
        {"id": "m5", "name": "away", "connected": false, "wasmApi": "2.0"}]));
    let note = |daemon: bool, wasm: Value| {
        let plugin = serde_json::from_value(json!({"id": "p", "name": "P", "version": "2.0.0", "api": "2.2",
            "daemon": daemon, "wasm": wasm}))
        .unwrap();
        old_daemons_note(&plugin, &machines)
    };
    assert_eq!(
        note(true, json!({"api": "2.2"})).as_deref(),
        Some(
            "linux・mac の gasho-daemon は古いので、このバージョンは、そこでは動きません。先に gasho-daemon を更新してください。"
        )
    );
    assert_eq!(
        note(true, json!({"api": "2.10"})).as_deref(),
        Some(
            "linux・mac・new の gasho-daemon は古いので、このバージョンは、そこでは動きません。先に gasho-daemon を更新してください。"
        )
    );
    // No daemon part, or none of plugin API 2.2.
    assert_eq!(note(false, json!({"api": "2.2"})), None);
    assert_eq!(note(true, json!({"api": "2.1"})), None);
    assert_eq!(note(true, Value::Null), None);
}

// 4rtofl/Gasho.GPUI#853 (6): 「すべて更新」 tells which of what it updates do not run there. A disabled plugin runs
// nowhere, and is not among them.
#[test]
fn update_all_tells_which_plugins_do_not_run_on_an_old_gasho_daemon() {
    let infos: Vec<PluginInfo> = serde_json::from_value(json!([
        {"id": "a", "enabled": true, "manifest": {"name": "Alpha", "version": "1.0.0"}},
        {"id": "b", "enabled": true, "manifest": {"name": "Bravo", "version": "1.0.0"}},
        {"id": "c", "enabled": false, "manifest": {"name": "Charlie", "version": "1.0.0"}},
        {"id": "d", "enabled": true, "manifest": {"name": "Delta", "version": "1.0.0"}}]))
    .unwrap();
    let newer =
        |id: &str, api: &str| json!({"id": id, "version": "2.0.0", "api": "1.0", "daemon": true, "wasm": {"api": api}});
    let catalog: PluginCatalog = serde_json::from_value(json!({"repo": "r", "checkedAt": 1,
        "plugins": [newer("a", "2.2"), newer("b", "2.1"), newer("c", "2.2"), newer("d", "2.2")]}))
    .unwrap();
    let old = machines(json!([
        {"id": "m1", "name": "linux", "connected": true, "wasmApi": "2.0"},
        {"id": "m2", "name": "mac", "connected": true}]));
    let targets = update_targets(&infos, Some(&catalog));
    assert_eq!(targets.len(), 4, "all of them are updated");
    let note = |targets: &[UpdateTarget], machines: &[MachineInfo]| {
        old_daemons_note_of_all(targets, &infos, Some(&catalog), machines)
    };
    assert_eq!(
        note(&targets, &old).as_deref(),
        Some(
            "linux・mac の gasho-daemon は古いので、次のプラグインの新しいバージョンは、そこでは動きません：Alpha、Delta。先に gasho-daemon を更新してください。"
        )
    );
    let rest: Vec<UpdateTarget> = targets
        .iter()
        .filter(|t| ["b", "c"].contains(&t.id.as_str()))
        .cloned()
        .collect();
    assert_eq!(note(&rest, &old), None);
    let new = machines(json!([{"id": "m1", "name": "linux", "connected": true, "wasmApi": "2.2"}]));
    assert_eq!(note(&targets, &new), None);
}

// 4rtofl/Gasho.GPUI#853 (7): what 「すべて更新」 says each newer version asks is what its card and 「入れる」 say, its parts of
// plugin API 2 included, with the commands it may run after 「コマンドを動かす」. One that asks for nothing says nothing.
#[test]
fn update_all_says_what_the_parts_of_plugin_api_2_ask_too() {
    let infos: Vec<PluginInfo> = serde_json::from_value(json!([
        {"id": "a", "enabled": true, "manifest": {"name": "Alpha", "version": "1.0.0"}},
        {"id": "b", "enabled": true, "manifest": {"name": "Bravo", "version": "1.0.0"}},
        {"id": "c", "enabled": true, "manifest": {"name": "Charlie", "version": "1.0.0"}},
        {"id": "d", "enabled": true, "manifest": {"name": "Delta", "version": "1.0.0"}}]))
    .unwrap();
    let catalog: PluginCatalog = serde_json::from_value(json!({"repo": "r", "checkedAt": 1, "plugins": [
        {"id": "a", "version": "2.0.0", "api": "1.0", "permissions": ["worktree.remove"], "wasm": {"api": "2.2",
            "permissions": ["process", "worktree.remove", "github.read"], "commands": ["git", "gasho-daemon", "ps", "lsof"]}},
        {"id": "b", "version": "2.0.0", "api": "1.0", "wasm": {"api": "2.2", "permissions": ["process"]}},
        {"id": "c", "version": "2.0.0", "api": "1.0", "wasm": {"api": "2.2", "commands": ["unused"]}},
        {"id": "d", "version": "2.0.0", "api": "1.0"}]}))
    .unwrap();
    let said: Vec<Option<String>> = update_targets(&infos, Some(&catalog))
        .iter()
        .map(|t| permissions_text(&t.permissions, &t.commands))
        .collect();
    assert_eq!(
        said,
        [
            Some(
                "権限：worktree を削除する、コマンドを動かす（git・gasho-daemon・ps・lsof）、GitHub を読む".to_owned()
            ),
            Some("権限：コマンドを動かす".to_owned()),
            None,
            None
        ]
    );
}
