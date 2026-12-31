// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// What this app tells the plugins since plugin API 2.2, what they keep on this device, and the pictures of a tree
// (crates/core/src/plugin_host.rs): 4rtofl/Gasho.GPUI#861's completion conditions 2, 4 and 9.

// Gasho Canary's alone, as the trial feature wasm-plugins is (docs/canary.md).
#![cfg(feature = "canary")]

use std::collections::BTreeMap;

use gasho_gpui_core::config::{Config, Device};
use gasho_gpui_core::http::block_on;
use gasho_gpui_core::hub;
use gasho_gpui_core::plugin::PluginInfo;
use gasho_gpui_core::plugin_host::{Away, Kept, MOST_KEPT, Now, Ran, asset_of, keep, relays};
use gasho_gpui_core::state::MachineInfo;
use gasho_gpui_test_support::{Reply, Server};
use serde_json::{Value, json};

/// 4rtofl/Gasho.GPUI#861 (4): the minor version is a number, not a text: "2.10" is after "2.2".
#[test]
fn a_gasho_hub_of_2_2_or_later_is_told_of_the_app() {
    for (api, relayed) in [
        (None, false),
        (Some(""), false),
        (Some("1.31"), false),
        (Some("2.0"), false),
        (Some("2.1"), false),
        (Some("2.2"), true),
        (Some("2.10"), true),
        (Some("3.0"), true),
        (Some("2"), false),
        (Some("2.x"), false),
        (Some("2.+2"), false),
        (Some("2.2.0"), false),
    ] {
        assert_eq!(relays(api, 2), relayed, "{api:?}");
    }
}

/// 4rtofl/Gasho.GPUI#861 (4): what is as usual is left out.
#[test]
fn what_the_app_tells_leaves_out_what_is_as_usual() {
    let told = |now: Now| {
        let mut app = json!({"kind": "gpui"});
        now.tell(&mut app);
        app
    };
    let usual = Now {
        utc_offset: 540,
        visible: true,
        kept: Kept::new(),
    };
    assert_eq!(told(usual.clone()), json!({"kind": "gpui", "utcOffset": 540}));
    let hidden = Now {
        utc_offset: -210,
        visible: false,
        kept: [("order".to_owned(), "new".to_owned())].into(),
    };
    assert_eq!(
        told(hidden),
        json!({"kind": "gpui", "utcOffset": -210, "visible": false, "kept": {"order": "new"}})
    );
}

/// 4rtofl/Gasho.GPUI#861 (2): each plugin has its own, up to 16 KiB of UTF-8, the names with the texts.
#[test]
fn a_plugin_keeps_up_to_16_kib_of_its_own() {
    let mut all: BTreeMap<String, Kept> = BTreeMap::new();
    assert!(keep(&mut all, "p", "order", Some("new")));
    assert!(!keep(&mut all, "p", "order", Some("new")), "nothing changed");
    assert!(keep(&mut all, "q", "order", Some("old")));
    assert_eq!((all["p"]["order"].as_str(), all["q"]["order"].as_str()), ("new", "old"));

    // Three bytes each: past the most, it is not kept, and what was there stays.
    assert!(!keep(&mut all, "p", "order", Some(&"あ".repeat(6000))));
    assert_eq!(all["p"]["order"], "new");
    let rest = MOST_KEPT - "ordernew".len() - "b".len();
    assert!(!keep(&mut all, "p", "b", Some(&"x".repeat(rest + 1))));
    assert!(keep(&mut all, "p", "b", Some(&"x".repeat(rest))));

    assert!(keep(&mut all, "p", "b", None) && keep(&mut all, "p", "order", None));
    assert!(!keep(&mut all, "p", "order", None), "nothing is left to forget");
    assert!(!all.contains_key("p"), "nothing is left of it");
}

/// 4rtofl/Gasho.GPUI#861 (2): it is in the saved file, which has nothing of it while nothing is kept.
#[test]
fn what_a_plugin_keeps_is_in_the_saved_file() {
    let mut config: Config = serde_json::from_value(json!({"server": "http://127.0.0.1:7742"})).unwrap();
    assert!(config.plugin_kept.is_empty());
    let saved: Value = serde_json::to_value(&config).unwrap();
    assert_eq!(saved.get("pluginKept"), None);
    keep(&mut config.plugin_kept, "p", "order", Some("new"));
    let saved = serde_json::to_value(&config).unwrap();
    assert_eq!(saved["pluginKept"], json!({"p": {"order": "new"}}));
    let read: Config = serde_json::from_value(saved).unwrap();
    assert_eq!(read.plugin_kept, config.plugin_kept);
}

/// 4rtofl/Gasho.GPUI#861 (9): `gasho-asset:<working server>/<SHA-256>`, and nothing else.
#[test]
fn the_pictures_the_host_gave_are_told_apart() {
    let sha = "a1".repeat(32);
    let of = |src: &str| asset_of(src).map(|(machine, sha)| (machine.to_owned(), sha.to_owned()));
    assert_eq!(of(&format!("gasho-asset:m1/{sha}")), Some(("m1".into(), sha.clone())));
    for src in [
        format!("gasho-asset:/{sha}"),
        format!("gasho-asset:./{sha}"),
        format!("gasho-asset:../{sha}"),
        format!("gasho-asset:m 1/{sha}"),
        format!("gasho-asset:m1/x/{sha}"),
        format!("gasho-asset:{}/{sha}", "m".repeat(201)),
        format!("gasho-asset:m1/{}", sha.to_uppercase()),
        format!("gasho-asset:m1/{sha}0"),
        format!("GASHO-ASSET:m1/{sha}"),
        "gasho-asset:m1".into(),
        "https://example.com/a.png".into(),
    ] {
        assert_eq!(of(&src), None, "{src}");
    }
}

/// 4rtofl/Gasho.GPUI#861 (9): gasho-hub hands it out to this plugin's screens, by the device's cookie.
#[test]
fn a_picture_is_read_from_gasho_hub_with_the_device_cookie() {
    let picture = || Reply {
        status: 200,
        headers: vec![("content-type".into(), "image/png".into())],
        body: "PNGDATA".into(),
    };
    let server = Server::start(move |r| {
        if r.path.contains("/gone/") {
            Reply::json(404, "no such picture")
        } else {
            picture()
        }
    });
    let device = Device {
        device_id: "dev1".into(),
        token: "tok1".into(),
        name: "desk".into(),
    };
    let sha = "0f".repeat(32);
    let read = |plugin: &str| {
        block_on(hub::fetch_plugin_asset(
            &hub::agent(),
            &server.url,
            &device,
            "my machine",
            plugin,
            &sha,
        ))
    };
    let media = read("a b").unwrap();
    assert_eq!(
        (media.mime.as_str(), media.bytes.as_slice()),
        ("image/png", &b"PNGDATA"[..])
    );
    let request = &server.requests()[0];
    assert_eq!(request.route(), format!("GET /plugin-assets/my%20machine/a%20b/{sha}"));
    assert_eq!(request.header("cookie"), Some("gasho_device=dev1.tok1"));
    assert!(read("gone").is_err());
}

/// The plugin p, whose daemon part stands as `daemon` on m1; `web`: it has a web part too.
fn on_m1(daemon: Value, web: bool) -> Vec<PluginInfo> {
    let mut info = json!({"id": "p", "enabled": true, "manifest": {"id": "p", "name": "p"}, "daemon": {"m1": daemon}});
    if web {
        info["manifest"]["web"] = json!({"js": "web.js"});
    }
    vec![serde_json::from_value(info).unwrap()]
}

/// 4rtofl/Gasho.GPUI#861 (7): a component is away while its working server is, and until its gasho-daemon has started it
/// again; one that is not a component any more, or failed, is not.
#[test]
fn a_component_that_ran_is_away_until_it_is_back() {
    let m1 = |connected: bool| -> MachineInfo {
        serde_json::from_value(json!({"id": "m1", "name": "box", "connected": connected, "sessions": []})).unwrap()
    };
    let running = json!({"state": "running", "wasm": true});
    let mut ran = Ran::default();
    let mut stands = |daemon: Value, web: bool, connected: bool| {
        let plugins = on_m1(daemon, web);
        ran.told(&plugins);
        ran.away(&plugins[0], &m1(connected))
    };
    assert!(!stands(running.clone(), true, true));
    // The machine's message comes before the plugins'.
    assert!(stands(running.clone(), true, false));
    for state in ["offline", "old", "stopped"] {
        assert!(stands(json!({"state": state}), true, state != "offline"), "{state}");
    }
    assert!(!stands(running, true, true));
    assert!(!stands(json!({"state": "failed"}), true, true));
    assert!(
        !stands(json!({"state": "stopped"}), true, true),
        "it was not there before"
    );
    // Its daemon.js runs there again.
    assert!(!stands(json!({"state": "running"}), true, true));
    assert!(!stands(json!({"state": "offline"}), true, false));
    // Seen first while it is away, a plugin with no web part has nothing else to run there.
    assert!(stands(json!({"state": "offline"}), false, false));
}

/// 4rtofl/Gasho.GPUI#853 (6): a component is away because its working server is, because it starts there, or because the
/// gasho-daemon there is too old for it: this one once the gasho-daemon has told of its plugins, which start until then.
#[test]
fn a_component_that_is_away_says_why() {
    let running = on_m1(json!({"state": "running", "wasm": true}), true);
    let mut ran = Ran::default();
    let mut why = |state: &str, connected: bool, api: Option<&str>| {
        let machine = json!({"id": "m1", "name": "box", "connected": connected, "sessions": [], "pluginApi": api});
        let plugins = on_m1(json!({"state": state}), true);
        ran.told(&running);
        ran.told(&plugins);
        ran.why_away(&plugins[0], &serde_json::from_value(machine).unwrap())
    };
    for state in ["offline", "old", "stopped"] {
        assert_eq!(why(state, false, None), Some(Away::Offline), "{state}");
    }
    assert_eq!(why("offline", true, Some("1.31")), Some(Away::Offline));
    assert_eq!(why("stopped", true, None), Some(Away::Starting));
    assert_eq!(why("stopped", true, Some("1.31")), Some(Away::Starting));
    assert_eq!(why("old", true, None), Some(Away::Starting));
    assert_eq!(why("old", true, Some("1.31")), Some(Away::Old));
    assert_eq!(why("failed", true, Some("1.31")), None);
}
