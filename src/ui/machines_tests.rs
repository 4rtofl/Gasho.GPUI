// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What gasho-hub tells of the working servers, from its connection to what the screen has of them and what it asks for
//! in turn (4rtofl/Gasho.Epic#2031).

use std::sync::Arc;
use std::time::Duration;

use gasho_gpui::config;
use gasho_gpui::state::{ClientToHub, HubToClient, Machines};
use gasho_gpui::store::{Reducer, machines::Effect};
use gasho_gpui::worktree::Checks;
use gpui::{AppContext, Entity, TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use super::connection_tests::{busy, connected, hub, online, register, saved, to_register};
use super::parts::run_until;
use super::reconnect::tests::{end, tried};
use super::sidebar::heading::tests::{connect_to, live};
use super::test_hub::{HubSocket, Server};
use super::tests::{hub_event, root_for_test};
use super::{Root, Screen};

const WAIT: Duration = Duration::from_secs(5);

fn session(id: &str, status: &str) -> Value {
    json!({"sessionId": id, "cwd": "/repo", "managed": true, "status": status})
}

fn machine(name: &str) -> Value {
    json!({
        "id": "m1", "name": name, "connected": true, "sessionsSeq": 1,
        "sessions": [session("s1", "idle"), session("s2", "idle")]
    })
}

fn snapshot(name: &str) -> Value {
    json!({
        "type": "snapshot", "machines": [machine(name)],
        "notifications": [{"id": "n1", "machine": "m1", "sessionId": "s1", "at": 1, "kind": "done", "read": true}],
        "plugins": [{"id": "p", "enabled": true}]
    })
}

fn message(json: &Value) -> HubToClient {
    serde_json::from_value(json.clone()).expect("a message this app reads")
}

fn machines(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<Machines> {
    root.read_with(cx, |root, _| match &root.screen {
        Screen::Connected(live) => Some(live.machines.clone()),
        _ => None,
    })
}

fn names(root: &Entity<Root>, cx: &mut VisualTestContext) -> Vec<String> {
    let machines = machines(root, cx).expect("the device is signed in");
    machines.list.iter().map(|machine| machine.name.clone()).collect()
}

/// The types of what the app sent so far on the connection `socket`.
fn sent(root: &Entity<Root>, cx: &mut VisualTestContext, socket: &mut HubSocket) -> Vec<String> {
    root.update(cx, |root, _| {
        let last = ClientToHub::PluginCatalogGet { refresh: true };
        live(root).send(&last).expect("connected");
    });
    let sent = socket.sent_before("plugin.catalog.get");
    let types = sent.iter().map(|message| message["type"].as_str().unwrap_or_default());
    types.map(str::to_owned).collect()
}

fn count(sent: &[String], kind: &str) -> usize {
    sent.iter().filter(|sent| *sent == kind).count()
}

// The conditions 1 and 2 of 4rtofl/Gasho.GPUI#1115. Not a `#[gpui::test]`, nor are the others: the app icon's badge
// connects to D-Bus on a thread of its own, which that one takes for a test that is not deterministic.
#[test]
fn each_connection_brings_the_working_servers_and_asks_once_for_the_tokens_of_the_year() {
    let mut app = TestAppContext::single();
    let (root, cx, dir, mut socket, sockets) = connected(&mut app, hub);
    for name in ["box", "renamed while away"] {
        assert_eq!(
            count(&sent(&root, cx, &mut socket), "token.days.get"),
            0,
            "not told yet"
        );
        socket.tell(&snapshot(name));
        run_until(cx, |cx| names(&root, cx) == [name]);
        socket.tell(&json!({"type": "token.days", "days": {"m1": [["2026-12-30", 5]]}, "reported": true}));
        run_until(cx, |cx| {
            machines(&root, cx).is_some_and(|machines| machines.token_days_reported)
        });
        assert_eq!(count(&sent(&root, cx, &mut socket), "token.days.get"), 1, "{name}");

        // Cut, the app connects again by itself.
        drop(socket);
        socket = sockets.recv_timeout(WAIT).expect("another connection");
        run_until(cx, |cx| online(&root, cx));
    }
    end(&root, cx, dir);
}

// The condition 1.
#[test]
fn what_gasho_hub_tells_leaves_the_screen_with_what_the_reducer_makes_of_it() {
    const ASKED: [&str; 2] = ["machine.get", "token.days.get"];
    let sessions = |seq: u64| {
        json!({
            "type": "machine.sessions", "machine": "m1", "seq": seq, "ids": ["s1", "s2"],
            "sessions": [session("s1", "busy")]
        })
    };
    let told = [
        snapshot("box"),
        sessions(2),
        // The third did not come: the whole is asked for, once until it is told.
        sessions(4),
        sessions(5),
        json!({"type": "machine", "machine": machine("renamed")}),
        sessions(3),
        json!({"type": "machine", "machine": {"id": "m2", "name": "another", "connected": false}}),
        json!({"type": "notification", "notification":
            {"id": "n2", "machine": "m1", "sessionId": "s2", "at": 2, "kind": "done", "read": false}}),
        json!({"type": "notification.read", "ids": ["n2"]}),
        json!({"type": "token.days", "days": {"m1": [["2026-12-30", 5]]}, "reported": true}),
        json!({"type": "token.days.update", "machine": "m1", "days": [["2026-12-30", 8]]}),
        json!({"type": "plugins", "plugins": []}),
        json!({"type": "machine.removed", "id": "m2"}),
        json!({"type": "pong"}),
        // As on a connection made again.
        snapshot("back"),
    ];
    let mut expected = Machines::default();
    let mut asks = Vec::new();
    for message in told.iter().map(message) {
        let next = expected.reduce(message);
        expected = next.state;
        asks.extend(next.effects.into_iter().filter_map(|effect| match effect {
            Effect::Send(ask) => Some(serde_json::to_value(ask).expect("a message of gasho-hub's")),
            Effect::PassOn(_) => None,
        }));
    }
    assert_eq!(asks.len(), 4, "{asks:?}");

    let mut app = TestAppContext::single();
    app.executor().allow_parking();
    let root = app.new(|cx| root_for_test("m1", "s1", cx));
    root.update(&mut app, |root, cx| {
        let sent = connect_to(root, ASKED.to_vec(), cx);
        for message in &told {
            root.ws_event(hub_event(message.clone()), cx);
        }
        assert_eq!(live(root).machines, expected);
        let sent: Vec<_> = std::iter::from_fn(sent).collect();
        assert_eq!(sent, asks);
    });
}

// What is worked out of the list, as the sidebar, is kept by where it is and its version.
#[test]
fn a_message_that_changes_no_working_server_leaves_their_list_where_it_is() {
    let mut app = TestAppContext::single();
    let root = app.new(|cx| root_for_test("m1", "s1", cx));
    root.update(&mut app, |root, cx| {
        root.ws_event(hub_event(snapshot("box")), cx);
        let of = |root: &mut Root| {
            let list = &live(root).machines.list;
            (list.as_ptr(), list.version(), Arc::clone(list.shared_worktrees()))
        };
        let before = of(root);
        for message in [
            json!({"type": "notification.read", "ids": ["n1"]}),
            json!({"type": "transcript.append", "machine": "m1", "sessionId": "s1", "entries": [
                {"uuid": "a", "role": "user", "blocks": []}
            ]}),
            json!({"type": "command.result", "requestId": "r1", "machine": "m1", "result": {"ok": true}}),
        ] {
            root.ws_event(hub_event(message.clone()), cx);
            let after = of(root);
            assert_eq!((after.0, after.1), (before.0, before.1), "{message}");
            assert!(Arc::ptr_eq(&after.2, &before.2), "{message}");
        }
    });
}

/// What of this machine's the app keeps whoever is signed in, as it has it and as it is saved but for the registration.
fn of_the_app(
    root: &Entity<Root>,
    cx: &mut VisualTestContext,
    dir: &std::path::Path,
) -> impl PartialEq + std::fmt::Debug + use<> {
    let has = root.read_with(cx, |root, cx| {
        (
            root.notify.clone(),
            root.panel_width,
            root.sidebar.width,
            root.background_open,
            root.sidebar_view.read(cx).order.clone(),
        )
    });
    let kept = config::Config {
        server: String::new(),
        device: None,
        ..saved(dir)
    };
    (has, kept)
}

// The condition 4: what is told of the working servers goes with the sign-in, and only with it.
#[test]
fn the_working_servers_go_with_the_sign_in_and_the_app_s_settings_stay() {
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum End {
        LogOut,
        LogOutFailed,
        /// A 4401.
        Revoked,
    }
    for end_by in [End::LogOut, End::LogOutFailed, End::Revoked] {
        let mut app = TestAppContext::single();
        let (root, cx, dir, mut socket, sockets) = connected(&mut app, move |request| match request.path.as_str() {
            "/api/logout" if end_by == End::LogOutFailed => busy(),
            _ => hub(request),
        });
        let path = dir.join("gpui.json");
        let config = config::Config {
            notify: Some(config::Notify {
                enabled: true,
                ..config::Notify::default()
            }),
            panel_width: Some(512),
            background_hidden: true,
            home_tile_order: vec!["usage".into()],
            ..saved(&dir)
        };
        config::save(&path, &config).unwrap();
        root.update(cx, |root, cx| {
            root.notify.enabled = true;
            root.panel_width = Some(512.);
            root.sidebar.width = 300.;
            root.background_open = false;
            root.sidebar_view.as_mut(cx).order = vec!["m1:/repo".into()];
        });
        socket.tell(&snapshot("box"));
        run_until(cx, |cx| names(&root, cx) == ["box"]);
        let app_s = of_the_app(&root, cx, &dir);
        let known = machines(&root, cx);

        if end_by == End::Revoked {
            socket.close_4401();
            run_until(cx, |cx| to_register(&root, cx));
        } else {
            root.update(cx, |root, cx| root.logout(false, cx));
            tried(&root, cx);
        }
        assert_eq!(app_s, of_the_app(&root, cx, &dir), "{end_by:?}");

        if end_by == End::LogOutFailed {
            // Signed in still: they show until the connection made again tells of them anew. Only what was asked about
            // their worktrees on the one before is over.
            let _again = sockets.recv_timeout(WAIT).expect("it connects again");
            run_until(cx, |cx| online(&root, cx));
            let mut known = known.expect("signed in");
            known.checks = Checks::default();
            assert_eq!(machines(&root, cx), Some(known));
        } else {
            assert!(to_register(&root, cx), "{end_by:?}");
            let (other, others) = Server::start_hub(hub);
            register(&root, &other.url, cx);
            let _socket = others.recv_timeout(WAIT).unwrap();
            run_until(cx, |cx| online(&root, cx));
            assert_eq!(machines(&root, cx), Some(Machines::default()), "{end_by:?}");
            assert_eq!(app_s, of_the_app(&root, cx, &dir), "{end_by:?}");
        }
        end(&root, cx, dir);
    }
}
