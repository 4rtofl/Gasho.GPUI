// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Neither Gasho nor Gasho Canary turns Beta features on and off, nor follows gasho-hub's channel
//! (4rtofl/Gasho.GPUI#630): Canary has the trial features built in (src/trial, src/ui/trial), and Gasho has none. The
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
    for path in sources(&root.join("src"))
        .into_iter()
        .chain(sources(&root.join("plugins")))
    {
        let text = fs::read_to_string(&path).unwrap();
        for word in words {
            assert!(!text.contains(word), "{} says {word}", path.display());
        }
    }
}

// The app says what it takes, and nothing of Beta features.
#[test]
fn the_features_said_name_no_beta_features() {
    let said = serde_json::to_value(ClientToHub::Features {
        features: FEATURES.to_vec(),
    })
    .unwrap();
    // Gasho Canary also says it draws plugins' views (the trial feature wasm-plugins, Gasho.Hub#341): not a Beta
    // feature's name.
    let features = if gasho_gpui::trial::WASM_PLUGINS {
        serde_json::json!(["machine.sessions", "plugin.views"])
    } else {
        serde_json::json!(["machine.sessions"])
    };
    assert_eq!(said, serde_json::json!({"type": "features", "features": features}));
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
