// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The app on gasho-daemon's direct way (4rtofl/Gasho.Epic#2164): the numbers are of 4rtofl/Gasho.GPUI#1231's completion
//! conditions. Its session's commands and its connecting again are in `crates/core/tests/suite/direct.rs`. Those named
//! `monitor_…` are of 4rtofl/Gasho.GPUI#1259.

use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::time::Duration;

use gasho_gpui::direct::is_direct;
use gasho_gpui::i18n;
use gpui::{Entity, Modifiers, SharedString, TestAppContext, TestDispatcher, VisualTestContext, px, size};
use serde_json::{Value, json};

use super::super::anim::set_motion_reduced;
use super::super::connection_tests::{online, register, saved, to_register};
use super::super::detail::layer_tests::Written;
use super::super::parts::{run_until, window_for_test};
use super::super::reconnect::tests::{end, started, tried};
use super::super::test_hub::{DirectWay, HubSocket, Reply, Request, Server, health, not_found, temp_dir};
use super::super::tests::root_for_test;
use super::super::{Root, Route, Screen, URL};
use super::{open_devices, server_setup_shown};

const WAIT: Duration = Duration::from_secs(5);

/// What gasho-daemon answers on its direct way: it takes the registration its machine's new id comes with.
fn daemon(request: &Request) -> Reply {
    match request.path.as_str() {
        "/api/health" => Reply::json(200, r#"{"ok":true,"version":"1.90.0","protocol":1,"direct":true}"#),
        "/api/direct/register" => Reply::json(
            200,
            r#"{"registered":true,"handedOver":true,"machine":"new-id","machineBefore":"old-id"}"#,
        ),
        _ => not_found(),
    }
}

/// A Gasho server that registers the app, and gives it a code for its machine.
fn gasho(request: &Request) -> Reply {
    match request.path.as_str() {
        "/api/health" => health(1),
        "/api/pair" => {
            Reply::json(201, r#"{"deviceId":"dev","name":"desk"}"#).header("set-cookie", "gasho_device=dev.tok; Path=/")
        }
        "/api/pairing-codes" => Reply::json(201, r#"{"code":"WXYZ-2345","expiresAt":1}"#),
        "/api/me" => Reply::json(200, r#"{"id":"dev","name":"desk"}"#),
        _ => not_found(),
    }
}

/// A machine whose gasho-daemon has its direct way open beside the app's settings.
struct Machine {
    dir: PathBuf,
    server: Server,
    sockets: Receiver<HubSocket>,
    _way: DirectWay,
}

impl Machine {
    fn new() -> Self {
        let dir = temp_dir("direct");
        let (server, sockets) = Server::start_hub(daemon);
        let _way = DirectWay::open(&dir.join("direct.sock"), &server.url);
        Self {
            dir,
            server,
            sockets,
            _way,
        }
    }

    /// The connection the app has just opened, which tells it of this machine's session.
    fn accept(&self, root: &Entity<Root>, cx: &mut VisualTestContext) -> HubSocket {
        self.accept_telling(&snapshot("old-id"), root, cx)
    }

    /// [`Self::accept`], which tells `snapshot` of the machine.
    fn accept_telling(&self, snapshot: &Value, root: &Entity<Root>, cx: &mut VisualTestContext) -> HubSocket {
        let mut socket = self.sockets.recv_timeout(WAIT).expect("the app connects");
        socket.tell(snapshot);
        run_until(cx, |cx| online(root, cx) && !sessions(root, cx).is_empty());
        socket
    }
}

/// The machine `id`, as its gasho-daemon tells of it alone: nothing of plugins, Senjus nor the latest versions.
fn snapshot(id: &str) -> Value {
    json!({
        "type": "snapshot", "heartbeat": true,
        "machines": [{
            "id": id, "name": "desk", "connected": true, "daemonVersion": "1.90.0",
            "update": {"canUpdate": false}, "sessions": [{"sessionId": "s1", "cwd": "/w/a", "status": "idle"}],
        }],
        "server": {"version": "1.90.0", "update": {"canUpdate": false}},
    })
}

/// The app as it starts with the settings in `dir`.
fn open<'a>(app: &'a mut TestAppContext, dir: &Path) -> (Entity<Root>, &'a mut VisualTestContext) {
    app.executor().allow_parking();
    let path = dir.join("gpui.json");
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        root.path = Ok(path.clone());
        if let Ok(Some(saved)) = gasho_gpui::config::load(&path) {
            root.restore_sidebar(saved.sidebar, cx);
        }
        root
    });
    cx.simulate_resize(size(px(1200.), px(1400.)));
    root.update(cx, |root, cx| root.connect(cx));
    tried(&root, cx);
    (root, cx)
}

fn sessions(root: &Entity<Root>, cx: &mut VisualTestContext) -> Vec<String> {
    root.read_with(cx, |root, _| match &root.screen {
        Screen::Connected(live) => (live.machines.list.iter().flat_map(|m| &m.sessions))
            .map(|s| s.session_id.clone())
            .collect(),
        _ => Vec::new(),
    })
}

/// Where the app is signed in.
fn at(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
    root.read_with(cx, |root, _| root.connection.connected_for_test().server.clone())
}

fn message(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<SharedString> {
    root.read_with(cx, |root, _| root.message.clone())
}

fn url_written(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
    root.read_with(cx, |root, cx| root.value(URL, cx))
}

fn go(root: &Entity<Root>, route: Route, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        root.go(route, cx);
        cx.notify();
    });
    cx.run_until_parked();
}

/// 設定 › 端末, where the machines are (4rtofl/Gasho.Epic#2165).
fn to_devices(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        open_devices(root, cx);
        cx.notify();
    });
    cx.run_until_parked();
}

fn drawn(cx: &mut VisualTestContext, id: &'static str) -> bool {
    cx.debug_bounds(id).is_some()
}

fn click(root: &Entity<Root>, id: &'static str, cx: &mut VisualTestContext) {
    let at = cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} is drawn")).center();
    cx.simulate_click(at, Modifiers::none());
    tried(root, cx);
    cx.run_until_parked();
}

// 1
#[gpui::test]
fn the_sessions_are_listed_with_no_code_asked_for(app: &mut TestAppContext) {
    let machine = Machine::new();
    let (root, cx) = open(app, &machine.dir);
    let written = url_written(&root, cx);
    let _socket = machine.accept(&root, cx);
    assert_eq!(sessions(&root, cx), ["s1"]);
    assert!(is_direct(&at(&root, cx)));
    assert_eq!(message(&root, cx), None);
    // The way is no server to write.
    assert!(!is_direct(&written), "{written}");
    assert_eq!(saved(&machine.dir).device, None);
    end(&root, cx, machine.dir.clone());
}

// 3
#[gpui::test]
fn what_was_set_is_as_it_was_once_the_app_is_opened_again(app: &mut TestAppContext) {
    let machine = Machine::new();
    let mut other = app.clone();
    {
        let (root, cx) = open(app, &machine.dir);
        let _socket = machine.accept(&root, cx);
        root.update(cx, |root, cx| {
            root.sidebar_view
                .update(cx, |view, _| view.order = vec!["old-id//w/a".into()]);
            root.write_sidebar(cx).unwrap();
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the app is connected");
            };
            let (client, _) = live.ws.take().expect("its connection is open");
            client.join();
        });
    }
    assert_eq!(saved(&machine.dir).sidebar.order, ["old-id//w/a"]);
    let (root, cx) = open(&mut other, &machine.dir);
    let _socket = machine.accept(&root, cx);
    assert_eq!(sessions(&root, cx), ["s1"]);
    let order = root.read_with(cx, |root, cx| root.sidebar_view.read(cx).order.clone());
    assert_eq!(order, ["old-id//w/a"]);
    end(&root, cx, machine.dir.clone());
}

// 5
#[gpui::test]
fn registering_from_the_devices_screen_goes_over_to_the_gasho_server_with_what_was_set(app: &mut TestAppContext) {
    let machine = Machine::new();
    let (hub, hub_sockets) = Server::start_hub(gasho);
    let (root, cx) = open(app, &machine.dir);
    let socket = machine.accept(&root, cx);
    root.update(cx, |root, cx| {
        root.sidebar_view
            .update(cx, |view, _| view.order = vec!["old-id//w/a".into()]);
        root.write_sidebar(cx).unwrap();
    });
    to_devices(&root, cx);
    click(&root, "direct-register", cx);
    assert!(to_register(&root, cx));
    assert!(drawn(cx, "direct-back"));
    assert!(socket.closed_within(WAIT));

    register(&root, &hub.url, cx);
    assert_eq!(message(&root, cx), None);
    assert_eq!(at(&root, cx), hub.url);
    let mut socket = hub_sockets.recv_timeout(WAIT).unwrap();
    socket.tell(&snapshot("new-id"));
    run_until(cx, |cx| online(&root, cx) && !sessions(&root, cx).is_empty());
    let order = root.read_with(cx, |root, cx| root.sidebar_view.read(cx).order.clone());
    assert_eq!(order, ["new-id//w/a"]);
    let kept = saved(&machine.dir);
    assert_eq!((kept.server, kept.sidebar.order), (hub.url.clone(), order));
    assert!(kept.device.is_some());
    end(&root, cx, machine.dir.clone());
}

// 5
#[gpui::test]
fn the_form_to_register_leads_back_to_the_direct_way(app: &mut TestAppContext) {
    let machine = Machine::new();
    let (root, cx) = open(app, &machine.dir);
    let _first = machine.accept(&root, cx);
    to_devices(&root, cx);
    click(&root, "direct-register", cx);
    click(&root, "direct-back", cx);
    let _second = machine.accept(&root, cx);
    assert!(is_direct(&at(&root, cx)));
    end(&root, cx, machine.dir.clone());
}

// 5: `gasho-daemon register` in a terminal.
#[gpui::test]
fn a_machine_registered_elsewhere_is_said_with_its_gasho_server_written(app: &mut TestAppContext) {
    let machine = Machine::new();
    let (root, cx) = open(app, &machine.dir);
    let socket = machine.accept(&root, cx);
    let closing = std::thread::spawn(move || socket.close_handed_over("http://192.0.2.1:7742"));
    run_until(cx, |cx| to_register(&root, cx));
    closing.join().unwrap();
    assert_eq!(url_written(&root, cx), "http://192.0.2.1:7742");
    assert_eq!(message(&root, cx), Some(i18n::text("app-direct-moved").into()));
    end(&root, cx, machine.dir.clone());
}

// 6
#[gpui::test]
fn every_screen_opens_without_plugins_nor_senju(app: &mut TestAppContext) {
    let machine = Machine::new();
    let (root, cx) = open(app, &machine.dir);
    let _socket = machine.accept(&root, cx);
    for route in [
        Route::Plugins,
        Route::Automations,
        Route::JustChat,
        Route::Settings,
        Route::Accounts,
        Route::Session {
            machine: "old-id".into(),
            session_id: "s1".into(),
        },
        Route::Home,
    ] {
        go(&root, route, cx);
        assert!(online(&root, cx));
    }
    assert!(drawn(cx, "home"));

    to_devices(&root, cx);
    assert!(drawn(cx, "devices-card-direct") && drawn(cx, "machine-row-old-id"));
    for of_a_gasho_server in [
        "machine-row-hub",
        "machines-checked",
        "machines-add",
        "machines-devices",
        "machines-add-device",
    ] {
        assert!(!drawn(cx, of_a_gasho_server), "{of_a_gasho_server}");
    }
    click(&root, "machine-row-old-id", cx);
    assert!(drawn(cx, "machine-page") && drawn(cx, "machine-version-daemon"));
    for of_a_gasho_server in ["machine-version-hub", "machine-menu-old-id", "devices-card-direct"] {
        assert!(!drawn(cx, of_a_gasho_server), "{of_a_gasho_server}");
    }
    assert!(!(machine.server.routes()).contains(&"GET /api/devices".to_owned()));
    end(&root, cx, machine.dir.clone());
}

// 1: not the server setup (4rtofl/Gasho.Epic#2166), which a device with nothing saved opens on.
#[gpui::test]
fn an_open_direct_way_is_connected_to_in_place_of_the_setup(app: &mut TestAppContext) {
    let machine = Machine::new();
    assert!(!machine.dir.join("gpui.json").exists(), "nothing is saved");
    let (root, cx) = open(app, &machine.dir);
    let _socket = machine.accept(&root, cx);
    cx.run_until_parked();
    assert!(is_direct(&at(&root, cx)));
    assert!(!root.read_with(cx, |root, _| server_setup_shown(root)));
    go(&root, Route::Home, cx);
    assert!(drawn(cx, "home") && !drawn(cx, "setup"));
    end(&root, cx, machine.dir.clone());
}

// 7: gasho-daemon ended without taking its socket away.
#[gpui::test]
fn a_direct_way_no_one_answers_on_leaves_the_setup_to_a_device_with_nothing_saved(app: &mut TestAppContext) {
    let dir = temp_dir("direct-left");
    drop(UnixListener::bind(dir.join("direct.sock")).unwrap());
    assert!(dir.join("direct.sock").exists());
    let (root, cx) = open(app, &dir);
    cx.run_until_parked();
    assert!(to_register(&root, cx));
    assert!(root.read_with(cx, |root, _| server_setup_shown(root)));
    assert!(drawn(cx, "setup"));
    assert!(!dir.join("gpui.json").exists(), "the next start is a first one too");
    end(&root, cx, dir);
}

// 7: an app that has settings, as one that was on a direct way has, is not led through the setup.
#[gpui::test]
fn without_a_direct_way_the_form_to_register_is_as_before(app: &mut TestAppContext) {
    let dir = temp_dir("direct-none");
    std::fs::write(dir.join("gpui.json"), r#"{"server":"http://localhost:7742"}"#).unwrap();
    let (root, cx) = open(app, &dir);
    cx.run_until_parked();
    assert!(to_register(&root, cx));
    assert!(drawn(cx, "auth-card") && !drawn(cx, "setup"));
    assert_eq!(message(&root, cx), None);
    assert!(!drawn(cx, "direct-back"));
    end(&root, cx, dir);
}

// 7
#[gpui::test]
fn a_registered_app_has_its_gasho_server_s_screens(app: &mut TestAppContext) {
    let (hub, sockets) = Server::start_hub(gasho);
    let (root, cx, dir) = started(app, &hub.url);
    cx.simulate_resize(size(px(1200.), px(1400.)));
    let mut socket = sockets.recv_timeout(WAIT).unwrap();
    socket.tell(&snapshot("m1"));
    run_until(cx, |cx| online(&root, cx) && !sessions(&root, cx).is_empty());
    to_devices(&root, cx);
    assert!(!drawn(cx, "devices-card-direct"));
    for shown in [
        "machine-row-hub",
        "machines-checked",
        "machines-devices",
        "machines-add-device",
    ] {
        assert!(drawn(cx, shown), "{shown}");
    }
    run_until(cx, |_| hub.routes().contains(&"GET /api/devices".to_owned()));
    end(&root, cx, dir);
}

/// [`snapshot`] of a gasho-daemon whose machine can be watched.
fn monitored(id: &str) -> Value {
    let mut snapshot = snapshot(id);
    snapshot["machines"][0]["canMonitor"] = json!(true);
    snapshot
}

/// The window drawn until what opens or closes is in its place.
fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.executor().advance_clock(Duration::from_millis(500));
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }
}

/// 「モニタ」 opened, in the window in front.
fn open_monitor(root: &Entity<Root>, cx: &mut VisualTestContext) {
    cx.update(|_, cx| set_motion_reduced(cx, true));
    root.update(cx, |root, cx| root.window_activation_changed(true, cx));
    go(root, Route::Settings, cx);
    settle(root, cx);
    click(root, "settings-category:モニタ", cx);
    settle(root, cx);
}

#[gpui::test]
fn monitor_values_come_from_gasho_daemon_alone(app: &mut TestAppContext) {
    let machine = Machine::new();
    let (root, cx) = open(app, &machine.dir);
    let mut socket = machine.accept_telling(&monitored("old-id"), &root, cx);
    open_monitor(&root, cx);
    let watched = json!({"type": "monitor.watch", "machine": "old-id"});
    assert_eq!(socket.sent("monitor.watch"), watched);
    assert!(!drawn(cx, "monitor-cpu-value"));
    let told = |sample: Value| json!({"type": "machine.monitor", "machine": "old-id", "sample": sample});
    socket.tell(&told(json!({"at": 0, "cpu": {"usage": 12}})));
    run_until(cx, |cx| drawn(cx, "monitor-cpu-value"));
    assert!(!drawn(cx, "monitor-memory-value"));

    // gasho-daemon starts again: it is told again what is watched.
    drop(socket);
    run_until(cx, |cx| !online(&root, cx));
    let mut socket = machine.accept_telling(&monitored("old-id"), &root, cx);
    assert_eq!(socket.sent("monitor.watch"), watched);
    socket.tell(&told(json!({"at": 60_000, "memory": {"total": 4, "used": 1}})));
    run_until(cx, |cx| drawn(cx, "monitor-memory-value"));

    root.update(cx, |root, cx| root.close_settings(cx));
    settle(&root, cx);
    assert_eq!(socket.sent("monitor.watch"), json!({"type": "monitor.watch"}));
    end(&root, cx, machine.dir.clone());
}

/// There is no Gasho server to be updated.
#[test]
fn monitor_of_an_older_gasho_daemon_alone_says_to_update_it_by_itself() {
    let written = Arc::new(Written::default());
    let mut app = TestAppContext::build_with_text_system(TestDispatcher::new(0), None, written.clone());
    let machine = Machine::new();
    let (root, cx) = open(&mut app, &machine.dir);
    let _socket = machine.accept(&root, cx);
    open_monitor(&root, cx);
    assert!(written.drew("gasho-daemon を更新すると見られます。"));
    assert!(!written.drew("gasho-daemon と Gasho サーバーを更新すると見られます。"));
    end(&root, cx, machine.dir.clone());
}
