// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A machine to a row in 設定 › 端末 (4rtofl/Gasho.Epic#2165), from what gasho-hub sends.

#![cfg(feature = "canary")]

use gasho_gpui_core::state::{LatestVersions, MachineInfo, Machines, SenjuInfo, ServerInfo};
use gasho_gpui_core::trial::machines::{Line, Machine, Os, Part, can_update, lines, rows, updates, without_hub};
use gasho_gpui_core::trial::update_together::{Kind, Target, targets};
use serde_json::{Value, json};

const MARK: &str = "0123456789abcdef0123456789abcdef";
const OTHER: &str = "fedcba9876543210fedcba9876543210";

fn host(mark: &str, os: &str) -> Value {
    json!({ "mark": mark, "os": os, "osName": if os == "linux" { Some("Ubuntu") } else { None } })
}

fn daemon(id: &str, connected: bool, host: Value) -> MachineInfo {
    serde_json::from_value(json!({
        "id": id, "name": format!("{id} の名前"), "connected": connected, "daemonVersion": "1.10.0",
        "update": { "canUpdate": true }, "host": host,
    }))
    .unwrap()
}

fn senju(id: &str, connected: bool, host: Value) -> SenjuInfo {
    serde_json::from_value(json!({
        "id": id, "name": format!("{id} の名前"), "connected": connected, "version": "0.9.0", "platform": "wayland",
        "update": { "canUpdate": true }, "host": host,
    }))
    .unwrap()
}

fn hub(host: Value) -> Option<ServerInfo> {
    serde_json::from_value(json!({ "version": "1.20.0", "update": { "canUpdate": true }, "host": host })).unwrap()
}

fn machines(list: Vec<MachineInfo>, senju: Vec<SenjuInfo>, server: Option<ServerInfo>) -> Machines {
    let mut machines = Machines::default();
    machines.list = list.into();
    machines.senju = Some(senju);
    machines.server = server;
    machines.latest = Some(LatestVersions {
        daemon: Some("1.11.0".into()),
        hub: Some("1.21.0".into()),
        senju: Some("0.10.0".into()),
        ..LatestVersions::default()
    });
    machines
}

fn parts(row: &Machine) -> (Option<&str>, Option<&str>, bool) {
    (row.daemon.as_deref(), row.senju.as_deref(), row.hub)
}

fn kinds(targets: &[Target]) -> Vec<Kind> {
    targets.iter().map(|t| t.kind.clone()).collect()
}

#[test]
fn what_runs_on_one_machine_is_one_row() {
    let told = machines(
        vec![
            daemon("m1", true, host(MARK, "linux")),
            daemon("m2", true, host(OTHER, "macos")),
        ],
        vec![senju("s1", true, host(MARK, "linux"))],
        hub(host(MARK, "linux")),
    );
    let rows = rows(&told, &[], true);
    assert_eq!(
        rows.iter().map(parts).collect::<Vec<_>>(),
        [(Some("m1"), Some("s1"), true), (Some("m2"), None, false)]
    );
    assert_eq!(rows[0].name, "m1 の名前");
    assert_eq!(rows[0].os, Os::Linux(Some("Ubuntu".into())));
    assert_eq!(rows[1].os, Os::Mac);
    for part in [Part::Daemon("m1".into()), Part::Senju("s1".into()), Part::Hub] {
        assert!(rows[0].has(&part) && !rows[1].has(&part));
    }
}

#[test]
fn a_senju_and_the_relay_on_one_machine_are_one_row_without_a_daemon() {
    let told = machines(
        vec![],
        vec![senju("s1", true, host(MARK, "windows"))],
        hub(host(MARK, "windows")),
    );
    let rows = rows(&told, &[], true);
    assert_eq!(rows.iter().map(parts).collect::<Vec<_>>(), [(None, Some("s1"), true)]);
    assert_eq!(rows[0].os, Os::Windows);
}

#[test]
fn older_ones_that_say_no_machine_have_rows_of_their_own_and_are_updated() {
    let told = machines(
        vec![daemon("m1", true, Value::Null)],
        vec![senju("s1", true, Value::Null)],
        hub(Value::Null),
    );
    let rows = rows(&told, &[], true);
    assert_eq!(
        rows.iter().map(parts).collect::<Vec<_>>(),
        [(Some("m1"), None, false), (None, Some("s1"), false), (None, None, true)]
    );
    // An older Senju tells its desktop.
    assert_eq!(rows[1].os, Os::Linux(None));
    let of = |at: usize| kinds(&updates(&rows[at], &told));
    assert_eq!(of(0), [Kind::Daemon("m1".into())]);
    assert_eq!(of(1), [Kind::Senju("s1".into())]);
    assert_eq!(of(2), [Kind::Hub]);
}

#[test]
fn a_mark_that_cannot_be_read_is_none() {
    for odd in [
        json!("x"),
        json!({ "mark": "", "os": "linux" }),
        json!({ "os": "plan9" }),
        json!(3),
    ] {
        let told = machines(
            vec![daemon("m1", true, odd.clone())],
            vec![senju("s1", true, odd)],
            None,
        );
        assert_eq!(rows(&told, &[], true).len(), 2);
    }
}

#[test]
fn a_machine_copied_with_its_mark_is_not_put_together() {
    let told = machines(
        vec![
            daemon("m1", true, host(MARK, "linux")),
            daemon("m2", true, host(MARK, "linux")),
        ],
        vec![senju("s1", true, host(MARK, "linux"))],
        hub(host(MARK, "linux")),
    );
    assert_eq!(rows(&told, &[], true).len(), 4);
}

#[test]
fn a_machine_registered_twice_is_the_one_connected() {
    let told = machines(
        vec![
            daemon("old", false, host(MARK, "linux")),
            daemon("new", true, host(MARK, "linux")),
        ],
        vec![senju("s1", true, host(MARK, "linux"))],
        hub(host(MARK, "linux")),
    );
    assert_eq!(
        rows(&told, &[], true).iter().map(parts).collect::<Vec<_>>(),
        [(Some("old"), None, false), (Some("new"), Some("s1"), true)]
    );
}

#[test]
fn one_registered_and_never_connected_has_a_row_offline() {
    let told = machines(vec![daemon("m1", true, Value::Null)], vec![], None);
    let rows = rows(&told, &[("m9".into(), "新しいマシン".into())], true);
    assert_eq!(rows[1].name, "新しいマシン");
    assert!(rows[0].connected && !rows[1].connected);
    assert!(updates(&rows[1], &told).is_empty());
}

#[test]
fn nothing_is_connected_while_the_relay_does_not_answer() {
    let told = machines(
        vec![daemon("m1", true, Value::Null)],
        vec![senju("s1", true, Value::Null)],
        hub(Value::Null),
    );
    assert!(rows(&told, &[], false).iter().all(|row| !row.connected));
}

// 直接続（4rtofl/Gasho.Epic#2164）: what a gasho-daemon connected to directly sends as the server's is its own.
#[test]
fn a_gasho_daemon_connected_to_directly_is_one_row_without_a_relay() {
    for of_server in [json!(null), host(MARK, "linux")] {
        let told = machines(vec![daemon("d1", true, host(MARK, "linux"))], vec![], hub(of_server));
        let rows = without_hub(rows(&told, &[], true));
        assert_eq!(rows.iter().map(parts).collect::<Vec<_>>(), [(Some("d1"), None, false)]);
    }
}

#[test]
fn the_update_of_a_row_is_of_what_runs_on_that_machine() {
    let told = machines(
        vec![
            daemon("m1", true, host(MARK, "linux")),
            daemon("m2", true, host(OTHER, "linux")),
        ],
        vec![
            senju("s1", true, host(MARK, "linux")),
            senju("s2", true, host(OTHER, "linux")),
        ],
        hub(host(MARK, "linux")),
    );
    let rows = rows(&told, &[], true);
    assert_eq!(
        kinds(&updates(&rows[0], &told)),
        [Kind::Hub, Kind::Daemon("m1".into()), Kind::Senju("s1".into())]
    );
    assert_eq!(
        kinds(&updates(&rows[1], &told)),
        [Kind::Daemon("m2".into()), Kind::Senju("s2".into())]
    );
}

#[test]
fn one_up_to_date_or_offline_is_not_updated() {
    let mut latest = daemon("m1", true, host(MARK, "linux"));
    latest.daemon_version = Some("1.11.0".into());
    let told = machines(
        vec![latest, daemon("m2", false, host(OTHER, "linux"))],
        vec![senju("s1", true, host(MARK, "linux"))],
        None,
    );
    let rows = rows(&told, &[], true);
    assert_eq!(kinds(&updates(&rows[0], &told)), [Kind::Senju("s1".into())]);
    assert!(updates(&rows[1], &told).is_empty());
}

#[test]
fn what_is_updated_is_said_a_line_to_a_machine() {
    let told = machines(
        vec![
            daemon("m1", true, host(MARK, "linux")),
            daemon("m2", true, host(OTHER, "macos")),
        ],
        vec![senju("s1", true, host(MARK, "linux"))],
        hub(host(MARK, "linux")),
    );
    let rows = rows(&told, &[], true);
    let all = lines(&targets(&told, Some(("2.0.0", "2.1.0"))), &rows);
    let said: Vec<(&str, String)> = all.iter().map(|line| (line.name.as_str(), line.parts())).collect();
    assert_eq!(
        said,
        [
            ("m1 の名前", "中継サーバー、Daemon、Senju".to_owned()),
            ("m2 の名前", "Daemon".into()),
            ("Gasho App", String::new()),
        ]
    );
    let say = |lines: &[Line]| can_update(lines);
    assert_eq!(say(&all).as_deref(), Some("Gasho App とマシン 2 台を更新できます"));
    assert_eq!(say(&all[..2]).as_deref(), Some("マシン 2 台を更新できます"));
    assert_eq!(say(&all[2..]).as_deref(), Some("Gasho App を更新できます"));
    assert_eq!(say(&[]), None);
}
