// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A machine added from 設定 › 端末 (4rtofl/Gasho.Epic#2165) that has had a gasho-daemon: it is registered and connected
//! while its install still waits for the new version's trial to end. And that setup beside the one opened from there, which
//! lists the same machines.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;

use gasho_gpui::server_setup::kept;
use gasho_gpui::server_setup::software::At;
use gasho_gpui::trial::machines::Part as MachinePart;
use gpui::{TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};

use super::tests::{KINDS, answer, installed_on_m1, is_drawn, place, press, program, setup_of, tell, tool};
use super::*;
use crate::ui::Route;
use crate::ui::anim::set_motion_reduced;
use crate::ui::connection_tests::{connected, hub};
use crate::ui::parts::{run_until, window_for_test};
use crate::ui::reconnect::tests::end;
use crate::ui::sidebar::heading::tests::connect_to;
use crate::ui::test_hub::{HubSocket, Reply, Request, temp_dir};
use crate::ui::tests::root_for_test;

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

/// The machines kept beside the settings in `dir`, each with what the Gasho server knows it as.
fn kept_in(dir: &Path) -> Vec<(String, Option<String>)> {
    let kept = kept::load(&dir.join("gpui.json")).into_iter();
    kept.map(|place| (place.host, place.device)).collect()
}

fn join(setup: &Entity<Setup>, host: &str, cx: &mut VisualTestContext) {
    setup.update(cx, |setup, cx| {
        let joins = Joins::New { for_relay: false };
        setup.joined(joins, place(host, ""), "Ubuntu 24.04".into(), cx);
    });
}

// 4rtofl/Gasho.GPUI#1268, 7
#[gpui::test]
fn machines_added_in_the_setup_and_in_the_settings_are_all_kept(app: &mut TestAppContext) {
    let TakingIn {
        root,
        setup: over,
        cx,
        dir,
        _kept,
    } = taking_in(app);
    // The setup is opened while the install from the settings goes on, and the same machine is added there too.
    root.update(cx, |root, cx| open_setup_from_app(root, cx));
    let setup = setup_of(&root, cx);
    for host in ["nas", "build"] {
        join(&setup, host, cx);
    }
    fs::remove_file(dir.join("on-trial")).unwrap();
    run_until(cx, |cx| over.read_with(cx, |over, _| over.place_of("m9").is_some()));
    let known = |host: &str, device: Option<&str>| (host.to_owned(), device.map(str::to_owned));
    assert_eq!(kept_in(&dir), [known("build", Some("m9")), known("nas", None)]);

    // The setup is over, and one more is added from the settings there were.
    press("setup-back-to-choose", cx);
    assert!(!is_drawn("setup", cx), "it leads back to the settings");
    over.read_with(cx, |over, _| {
        let mut listed = over.machines.shown();
        assert!(
            listed.any(|machine| machine.place.host == "nas"),
            "they know what was added"
        );
    });
    join(&over, "gpu-01", cx);
    let all = [known("build", Some("m9")), known("nas", None), known("gpu-01", None)];
    assert_eq!(kept_in(&dir), all);
    end(&root, cx, dir);
}

#[gpui::test]
fn what_the_settings_asked_is_answered_to_them_while_the_setup_is_open(app: &mut TestAppContext) {
    app.update(|cx| set_motion_reduced(cx, true));
    let (root, cx) = window_for_test(app, |cx| root_for_test("m1", "s1", cx));
    cx.simulate_resize(size(px(1200.), px(1200.)));
    let dir = temp_dir("setup-beside");
    let sent = root.update(cx, |root, cx| {
        root.path = Ok(dir.join("gpui.json"));
        connect_to(root, KINDS.to_vec(), cx)
    });
    let machine = json!({"id": "m1", "name": "build", "connected": true, "canSetUpTools": true, "sessions": []});
    let snapshot = json!({"type": "snapshot", "machines": [machine]});
    tell(&root, snapshot.clone(), cx);
    let over = root.update(cx, |root, cx| {
        root.go(Route::Settings, cx);
        root.open_machine(Some(MachinePart::Daemon("m1".into())), cx);
        setup_over(root).expect("the settings have one").clone()
    });
    cx.run_until_parked();
    let of_settings = sent().expect("the settings ask for the tools");

    root.update(cx, |root, cx| open_setup_from_app(root, cx));
    let setup = setup_of(&root, cx);
    setup.update(cx, |setup, _| installed_on_m1(setup));
    tell(&root, snapshot, cx);
    let of_setup = sent().expect("the setup asks for them too");
    assert_eq!(
        (&of_settings["type"], &of_setup["type"]),
        (&json!("setup.get"), &json!("setup.get"))
    );
    assert_ne!(of_settings["requestId"], of_setup["requestId"]);

    let at = |setup: &Entity<Setup>, cx: &mut VisualTestContext| {
        setup.read_with(cx, |setup, _| setup.product_at("m1", Product::Codex))
    };
    let codex = |installed: bool| tool("codex", installed, installed.then_some("available"));
    let told = json!({"ok": true, "setupTools": [codex(false)]});
    answer(&root, &of_settings, told.clone(), cx);
    assert_eq!((at(&over, cx), at(&setup, cx)), (Some(At::Missing), None));
    answer(&root, &of_setup, told, cx);
    assert_eq!(at(&setup, cx), Some(At::Missing));

    // What a machine tells of itself is for both.
    tell(
        &root,
        json!({"type": "setup.tool", "machine": "m1", "tool": codex(true)}),
        cx,
    );
    assert_eq!((at(&over, cx), at(&setup, cx)), (Some(At::Done), Some(At::Done)));
    fs::remove_dir_all(dir).ok();
}
