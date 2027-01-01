// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A machine added from 設定 › 端末 (4rtofl/Gasho.Epic#2165) that has had a gasho-daemon: it is registered and connected
//! while its install still waits for the new version's trial to end.

use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::Receiver;

use gpui::{TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};

use super::tests::{is_drawn, place, program, tell};
use super::*;
use crate::ui::Route;
use crate::ui::anim::set_motion_reduced;
use crate::ui::connection_tests::{connected, hub};
use crate::ui::parts::run_until;
use crate::ui::reconnect::tests::end;
use crate::ui::test_hub::{HubSocket, Reply, Request};

/// An `ssh` whose gasho-daemon is registered as `m9` at once, and installed once `on-trial` is gone: not, where `fails` is
/// there.
const SSH: &str = r#"#!/bin/sh
dir=${0%/*}
script=$(cat)
case "$script" in
  */daemon/install.sh*)
    echo 'registered "build" (m9) with http://192.0.2.1:7742'
    while [ -e "$dir/on-trial" ]; do sleep 0.05; done
    if [ -e "$dir/fails" ]; then echo "it did not start well" >&2; exit 1; fi ;;
  *SSH_CONNECTION*) echo "192.0.2.1 50000 192.0.2.9 22" ;;
  *) echo reached ;;
esac
"#;

/// A Gasho server that knows `m9`.
fn knows(request: &Request) -> Reply {
    match request.path.as_str() {
        "/api/pairing-codes" => Reply::json(201, r#"{"code":"WXYZ-2345","expiresAt":1}"#),
        "/api/devices" => Reply::json(
            200,
            r#"[{"id":"m9","kind":"machine","name":"build","createdAt":1,"lastSeenAt":1}]"#,
        ),
        _ => hub(request),
    }
}

/// The machines the Gasho server tells of, each by its id and its name.
fn machines(known: &[(&str, &str)]) -> Value {
    let machine =
        |(id, name): &(&str, &str)| json!({"id": id, "name": name, "connected": true, "sessions": [], "accounts": {}});
    json!({"type": "snapshot", "machines": known.iter().map(machine).collect::<Vec<_>>()})
}

struct TakingIn<'a> {
    root: Entity<Root>,
    setup: Entity<Setup>,
    cx: &'a mut VisualTestContext,
    dir: PathBuf,
    /// The Gasho server's end of the connection, and of those after it.
    _kept: (HubSocket, Receiver<HubSocket>),
}

/// `build` being taken in from 設定 › 端末, its install waiting.
fn taking_in(app: &mut TestAppContext) -> TakingIn<'_> {
    app.update(|cx| set_motion_reduced(cx, true));
    let (root, cx, dir, socket, sockets) = connected(app, knows);
    cx.simulate_resize(size(px(1200.), px(1200.)));
    fs::write(dir.join("on-trial"), "").unwrap();
    let ssh = program(&dir, "ssh", SSH);
    tell(&root, machines(&[("m1", "desk")]), cx);
    let setup = root.update(cx, |root, cx| {
        root.go(Route::Settings, cx);
        root.show_machines(cx);
        setup_over(root).expect("the settings have one").clone()
    });
    setup.update(cx, |setup, cx| {
        setup.ssh.program = ssh;
        let joins = Joins::New { for_relay: false };
        setup.joined_over(joins, place("build", ""), "Ubuntu 24.04".into(), cx);
    });
    assert_eq!(rows(&setup, cx), [None], "its row says that it is being installed");
    TakingIn {
        root,
        setup,
        cx,
        dir,
        _kept: (socket, sockets),
    }
}

/// The rows of the machines being taken in, each with why it was not.
fn rows(setup: &Entity<Setup>, cx: &mut VisualTestContext) -> Vec<Option<String>> {
    setup.read_with(cx, |setup, _| {
        setup.coming().into_iter().map(|row| row.failed).collect()
    })
}

#[gpui::test]
fn a_machine_that_connected_is_one_row_while_its_install_goes_on(app: &mut TestAppContext) {
    let TakingIn {
        root,
        setup,
        cx,
        dir,
        _kept,
    } = taking_in(app);
    // Another machine of that name is another machine.
    tell(&root, machines(&[("m1", "desk"), ("m8", "build")]), cx);
    assert_eq!(rows(&setup, cx), [None]);

    tell(&root, machines(&[("m1", "desk"), ("m8", "build"), ("m9", "build")]), cx);
    run_until(cx, |cx| rows(&setup, cx).is_empty());
    assert!(is_drawn("machine-row-m9", cx));
    assert!(dir.join("on-trial").exists(), "its install goes on");
    fs::remove_file(dir.join("on-trial")).unwrap();
    run_until(cx, |cx| {
        setup.read_with(cx, |setup, _| {
            setup.place_of("m9").is_some_and(|place| place.host == "build")
        })
    });
    assert!(rows(&setup, cx).is_empty() && is_drawn("machine-row-m9", cx));
    end(&root, cx, dir);
}

#[gpui::test]
fn why_the_install_of_a_machine_that_connected_failed_is_told(app: &mut TestAppContext) {
    let TakingIn {
        root,
        setup,
        cx,
        dir,
        _kept,
    } = taking_in(app);
    fs::write(dir.join("fails"), "").unwrap();
    tell(&root, machines(&[("m1", "desk"), ("m9", "build")]), cx);
    run_until(cx, |cx| rows(&setup, cx).is_empty());
    fs::remove_file(dir.join("on-trial")).unwrap();
    run_until(cx, |cx| rows(&setup, cx) == [Some("it did not start well".to_owned())]);
    end(&root, cx, dir);
}
