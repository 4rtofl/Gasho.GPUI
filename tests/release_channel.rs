// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui::release_channel::{BETA, STABLE, channel_of, daemon_ahead, hub_ahead, latest_on_stable};
use gasho_gpui::state::{ClientToHub, HubToClient, LatestVersions, MachineInfo, Machines, ServerInfo};
use serde_json::json;

fn server(json: serde_json::Value) -> ServerInfo {
    serde_json::from_value(json).unwrap()
}

fn latest(json: serde_json::Value) -> LatestVersions {
    serde_json::from_value(json).unwrap()
}

fn machine(version: Option<&str>) -> MachineInfo {
    MachineInfo {
        id: "m1".into(),
        name: "build".into(),
        daemon_version: version.map(str::to_owned),
        ..MachineInfo::default()
    }
}

#[test]
fn the_channel_is_gasho_hubs_and_unknown_to_an_older_one() {
    assert_eq!(
        channel_of(Some(&server(json!({"version": "1.40.0", "releaseChannel": "beta"})))),
        Some(BETA)
    );
    assert_eq!(
        channel_of(Some(&server(json!({"version": "1.40.0", "releaseChannel": "stable"})))),
        Some(STABLE)
    );
    // An older gasho-hub says none: the setting is not shown.
    assert_eq!(channel_of(Some(&server(json!({"version": "1.30.0"})))), None);
    assert_eq!(channel_of(Some(&server(json!({"releaseChannel": "nightly"})))), None);
    assert_eq!(channel_of(None), None);
}

#[test]
fn the_channel_and_its_versions_come_with_server_and_latest() {
    let mut machines = Machines::default();
    machines.apply(
        serde_json::from_value::<HubToClient>(json!({
            "type": "server", "server": {"version": "1.41.0", "releaseChannel": "stable"}
        }))
        .unwrap(),
    );
    machines.apply(
        serde_json::from_value::<HubToClient>(json!({
            "type": "latest",
            "latest": {"channel": "stable", "hub": "1.40.0", "daemon": "1.20.0", "hubAhead": true, "checkedAt": 1.0}
        }))
        .unwrap(),
    );
    assert_eq!(channel_of(machines.server.as_ref()), Some(STABLE));
    let told = machines.latest.as_ref().unwrap();
    assert_eq!(told.channel.as_deref(), Some(STABLE));
    assert!(told.hub_ahead);
    // From an older gasho-hub, the versions are Beta's and nothing is ahead.
    let older = latest(json!({"hub": "1.40.0", "hubAhead": null}));
    assert_eq!(older.channel, None);
    assert!(!older.hub_ahead);
}

#[test]
fn switching_the_channel_is_sent_as_server_channel_set() {
    let message = ClientToHub::ServerChannelSet {
        request_id: "r1".into(),
        channel: STABLE,
    };
    assert_eq!(
        serde_json::to_value(&message).unwrap(),
        json!({"type": "server.channel.set", "requestId": "r1", "channel": "stable"})
    );
}

#[test]
fn on_stable_a_newer_gasho_hub_stays_until_stable_catches_up() {
    let running = server(json!({"version": "1.41.0", "releaseChannel": "stable"}));
    let stable = latest(json!({"channel": "stable", "hub": "1.40.0"}));
    assert!(latest_on_stable(Some(&stable)));
    assert!(hub_ahead(Some(&running), Some(&stable)));
    // gasho-hub says so itself.
    let said = latest(json!({"channel": "stable", "hub": "1.42.0", "hubAhead": true}));
    assert!(hub_ahead(Some(&running), Some(&said)));
    // The same, or an older one, is not ahead.
    assert!(!hub_ahead(
        Some(&running),
        Some(&latest(json!({"channel": "stable", "hub": "1.41.0"})))
    ));
    assert!(!hub_ahead(
        Some(&running),
        Some(&latest(json!({"channel": "stable", "hub": "1.42.0"})))
    ));
    // Stable's version is not published yet.
    assert!(!hub_ahead(Some(&running), Some(&latest(json!({"channel": "stable"})))));
    // On Beta, nothing is ahead.
    let beta = latest(json!({"channel": "beta", "hub": "1.40.0", "hubAhead": true}));
    assert!(!latest_on_stable(Some(&beta)));
    assert!(!hub_ahead(Some(&running), Some(&beta)));
    assert!(!latest_on_stable(None));
    assert!(!hub_ahead(None, Some(&stable)));
}

#[test]
fn on_stable_each_newer_gasho_daemon_stays_until_stable_catches_up() {
    let stable = latest(json!({"channel": "stable", "daemon": "1.20.0"}));
    assert!(daemon_ahead(&machine(Some("1.21.0")), Some(&stable)));
    assert!(daemon_ahead(&machine(Some("1.20.10")), Some(&stable)));
    assert!(!daemon_ahead(&machine(Some("1.20.0")), Some(&stable)));
    assert!(!daemon_ahead(&machine(Some("1.9.0")), Some(&stable)));
    assert!(!daemon_ahead(&machine(None), Some(&stable)));
    assert!(!daemon_ahead(
        &machine(Some("1.21.0")),
        Some(&latest(json!({"channel": "stable"})))
    ));
    assert!(!daemon_ahead(
        &machine(Some("1.21.0")),
        Some(&latest(json!({"channel": "beta", "daemon": "1.20.0"})))
    ));
}
