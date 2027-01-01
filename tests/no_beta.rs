// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Neither Gasho nor Gasho Canary turns Beta features on and off, nor follows gasho-hub's channel
//! (4rtofl/Gasho.GPUI#630): Canary has the trial features built in (crates/core/src/trial, src/ui/trial), and Gasho has none. The
//! app says nothing of them to gasho-hub, and reads none of what gasho-hub tells of them.

use std::fs;
use std::path::{Path, PathBuf};

use gasho_gpui::state::{ClientToHub, FEATURES, HubToClient, Machines};

/// Every `.rs` file under `dir`.
fn sources(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(sources(&path));
        } else if path.extension().is_some_and(|e| e == "rs") {
            found.push(path);
        }
    }
    found
}

/// The sources of the app under `root`, each file that says a word of Beta features, with the word.
fn saying_beta(root: &Path) -> Vec<(PathBuf, &'static str)> {
    let words = [
        "beta_enabled",
        "beta_features",
        "\"beta.set\"",
        "\"server.channel.set\"",
        "BetaInfo",
        "StableConfirm",
        "release_channel",
        "Beta 機能",
    ];
    let mut found = Vec::new();
    for path in ["src", "plugins", "crates"]
        .iter()
        .flat_map(|dir| sources(&root.join(dir)))
    {
        let text = fs::read_to_string(&path).unwrap();
        found.extend(
            words
                .iter()
                .filter(|word| text.contains(**word))
                .map(|word| (path.clone(), *word)),
        );
    }
    found
}

// 「Stable と Canary のどちらにも、`beta_enabled` の分岐と『Beta 機能』の画面、Beta・Stable の切り替えが無い」
#[test]
fn no_source_turns_on_beta_features_nor_switches_the_channel() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for gone in [
        "src/ui/beta.rs",
        "src/release_channel.rs",
        "src/ui/dialogs/stable_confirm.rs",
    ] {
        assert!(!root.join(gone).exists(), "{gone} is gone");
    }
    assert_eq!(saying_beta(root), []);
}

// 4rtofl/Gasho.GPUI#877, 7.
#[test]
fn a_word_of_beta_features_is_found_in_every_folder_of_the_apps_sources() {
    let root = std::env::temp_dir().join(format!("gasho-gpui-no-beta-{}", std::process::id()));
    for dir in ["src", "plugins/a/src", "crates/a/src"] {
        fs::create_dir_all(root.join(dir)).unwrap();
        fs::write(root.join(dir).join("lib.rs"), "// Nothing.\n").unwrap();
    }
    assert_eq!(saying_beta(&root), []);
    for dir in ["src", "plugins/a/src", "crates/a/src"] {
        let file = root.join(dir).join("lib.rs");
        fs::write(&file, "fn beta_enabled() {}\n").unwrap();
        assert_eq!(saying_beta(&root), [(file.clone(), "beta_enabled")]);
        fs::write(&file, "// Nothing.\n").unwrap();
    }
    fs::remove_dir_all(&root).unwrap();
}

// The app says what it takes, and nothing of Beta features: Gasho Canary also the card it has built in
// (4rtofl/Gasho.GPUI#1221).
#[test]
fn the_features_said_name_no_beta_features() {
    let taken: &[&str] = if cfg!(feature = "canary") {
        &["machine.sessions", "session.trustFolder"]
    } else {
        &["machine.sessions"]
    };
    let said = serde_json::to_value(ClientToHub::Features {
        features: FEATURES.to_vec(),
    })
    .unwrap();
    assert_eq!(
        said,
        serde_json::json!({"type": "features", "features": taken})
    );
}

// What gasho-hub still tells of the Beta features and the channel, for the apps that read them (Gasho.Mobile), is
// read as nothing: the snapshot is taken in, and a `beta` message is let go.
#[test]
fn what_gasho_hub_tells_of_beta_features_and_the_channel_is_let_go() {
    let snapshot: HubToClient = serde_json::from_value(serde_json::json!({
        "type": "snapshot",
        "machines": [],
        "beta": {"channel": "beta", "features": [], "concluded": []},
        "server": {"version": "1.99.0", "releaseChannel": "stable"},
        "latest": {"hub": "1.99.0", "channel": "stable", "hubAhead": true},
    }))
    .unwrap();
    let mut machines = Machines::default();
    assert!(machines.apply(snapshot).is_none());
    assert!(machines.received);
    assert_eq!(machines.latest.as_ref().and_then(|l| l.hub.as_deref()), Some("1.99.0"));

    let beta: Result<HubToClient, _> =
        serde_json::from_value(serde_json::json!({"type": "beta", "beta": {"channel": "beta", "features": []}}));
    if let Ok(message) = beta {
        let mut before = Machines::default();
        before.received = true;
        let mut after = before.clone();
        after.apply(message);
        assert_eq!(after, before, "a beta message changes nothing");
    }
}
