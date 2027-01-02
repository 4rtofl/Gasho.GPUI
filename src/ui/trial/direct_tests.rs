// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The app on gasho-daemon's direct way (4rtofl/Gasho.Epic#2164): the numbers are of 4rtofl/Gasho.GPUI#1231's completion
//! conditions, and with "#1261" of 4rtofl/Gasho.GPUI#1261's. Its session's commands and its connecting again are in
//! `crates/core/tests/suite/direct.rs`. Those named `monitor_…` are of 4rtofl/Gasho.GPUI#1259.

use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::time::Duration;

use gasho_gpui::direct::is_direct;
use gasho_gpui::i18n;
use gasho_gpui::terminal::Status;
use gasho_gpui::trial::update_together::Stand;
use gpui::{Entity, Modifiers, SharedString, TestAppContext, TestDispatcher, VisualTestContext, px, size};
use serde_json::{Value, json};

use super::super::anim::set_motion_reduced;
use super::super::connection_tests::{online, register, saved, to_register};
use super::super::detail::layer_tests::Written;
use super::super::dialogs::{MenuAction, menu_actions};
use super::super::parts::{run_until, window_for_test};
use super::super::reconnect::tests::{end, started, tried};
use super::super::test_hub::{DirectWay, HubSocket, Reply, Request, Server, health, not_found, temp_dir};
use super::super::tests::root_for_test;
use super::super::{Root, Route, Screen, URL};
use super::{open_devices, server_setup_shown};

const WAIT: Duration = Duration::from_secs(5);

/// What gasho-daemon answers on its direct way: it takes the registration its machine's new id comes with.
pub(super) fn daemon(request: &Request) -> Reply {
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
pub(super) fn gasho(request: &Request) -> Reply {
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
    way: Option<DirectWay>,
}

impl Machine {
    fn new() -> Self {
        let dir = temp_dir("direct");
        let (server, sockets) = Server::start_hub(daemon);
        let way = Some(DirectWay::open(&dir.join("direct.sock"), &server.url));
        Self {
            dir,
            server,
            sockets,
            way,
        }
    }

    /// The connection the app has just opened, which tells it of this machine's session.
    fn accept(&self, root: &Entity<Root>, cx: &mut VisualTestContext) -> HubSocket {
        self.accept_as(&snapshot("old-id"), root, cx)
    }

    fn accept_as(&self, snapshot: &Value, root: &Entity<Root>, cx: &mut VisualTestContext) -> HubSocket {
        let mut socket = self.sockets.recv_timeout(WAIT).expect("the app connects");
        socket.tell(snapshot);
        run_until(cx, |cx| online(root, cx) && !sessions(root, cx).is_empty());
        socket
    }

    /// gasho-daemon ends and starts again, as the app sees it: its way is gone, then there again.
    fn restarts(&mut self, root: &Entity<Root>, cx: &mut VisualTestContext) {
        self.way = None;
        run_until(cx, |cx| !online(root, cx));
        self.way = Some(DirectWay::open(&self.dir.join("direct.sock"), &self.server.url));
    }
}

/// The machine `id`, as its gasho-daemon tells of it alone: nothing of plugins, Senjus nor the latest versions.
pub(super) fn snapshot(id: &str) -> Value {
    json!({
        "type": "snapshot", "heartbeat": true,
        "machines": [{
            "id": id, "name": "desk", "connected": true, "daemonVersion": "1.90.0",
            "update": {"canUpdate": false}, "sessions": [
                {"sessionId": "s1", "cwd": "/w/a", "managed": true, "status": "idle"}],
        }],
        "server": {"version": "1.90.0", "update": {"canUpdate": false}},
    })
}

/// The same of a gasho-daemon `version` that opens terminals and updates itself on its direct way, with 1.91.0 out.
fn newer_snapshot(version: &str) -> Value {
    let mut told = snapshot("old-id");
    let machine = &mut told["machines"][0];
    machine["daemonVersion"] = version.into();
    machine["canTerminal"] = true.into();
    machine["update"] = json!({"canUpdate": true});
    told["server"]["version"] = version.into();
    told["latest"] = json!({"daemon": "1.91.0", "checkedAt": 1});
    told
}

/// What the app sent on `socket` since it was last read.
fn sent(root: &Entity<Root>, socket: &mut HubSocket, cx: &mut VisualTestContext) -> Vec<Value> {
    cx.run_until_parked();
    let marked = root.read_with(cx, |root, _| {
        let Screen::Connected(live) = &root.screen else {
            unreachable!("the app is connected");
        };
        let (client, _) = live.ws.as_ref().expect("its connection is open");
        client.marker()(r#"{"type":"end"}"#)
    });
    assert!(marked, "the connection is open");
    socket.sent_before("end")
}

/// The last message of the type `kind` among those.
#[track_caller]
fn last(sent: &[Value], kind: &str) -> Value {
    let found = sent.iter().rfind(|m| m["type"] == kind);
    found.unwrap_or_else(|| panic!("{kind} in {sent:?}")).clone()
}

/// What was typed into `terminal` by those messages.
fn typed(sent: &[Value], terminal: &str) -> String {
    (sent
        .iter()
        .filter(|m| m["type"] == "terminal.input" && m["terminal"] == terminal))
    .map(|m| m["data"].as_str().expect("a text"))
    .collect()
}

/// Of the terminal beside the conversation: gasho-daemon's ID of it while it is open, and what it shows.
fn terminal(root: &Entity<Root>, cx: &mut VisualTestContext) -> (Option<String>, String) {
    root.read_with(cx, |root, cx| {
        let panel = root.dock.read(cx).terminal.as_ref().expect("a terminal").read(cx);
        let terminal = panel.own.get(cx).expect("it is on the screen");
        (terminal.id().map(str::to_owned), terminal.screen().contents())
    })
}

/// Answers that the terminal asked for last opened as `id`, showing `text`.
fn opens_as(id: &str, text: &str, root: &Entity<Root>, socket: &mut HubSocket, cx: &mut VisualTestContext) -> Value {
    run_until(cx, |cx| {
        root.read_with(cx, |root, cx| {
            let panel = root.dock.read(cx).terminal.as_ref().expect("a terminal").read(cx);
            (panel.own.get(cx)).is_some_and(|terminal| matches!(terminal.status, Status::Opening { .. }))
        })
    });
    let open = last(&sent(root, socket, cx), "terminal.open");
    socket.tell(&json!({
        "type": "terminal.opened", "requestId": open["requestId"], "machine": open["machine"], "terminal": id,
    }));
    socket.tell(&json!({"type": "terminal.output", "terminal": id, "data": text, "reset": true}));
    run_until(cx, |cx| {
        let (open, shown) = terminal(root, cx);
        open.as_deref() == Some(id) && shown.contains(text)
    });
    open
}

fn of_the_session() -> Route {
    Route::Session {
        machine: "old-id".into(),
        session_id: "s1".into(),
    }
}

/// The app as it starts with the settings in `dir`.
pub(super) fn open<'a>(app: &'a mut TestAppContext, dir: &Path) -> (Entity<Root>, &'a mut VisualTestContext) {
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

pub(super) fn sessions(root: &Entity<Root>, cx: &mut VisualTestContext) -> Vec<String> {
    root.read_with(cx, |root, _| match &root.screen {
        Screen::Connected(live) => (live.machines.list.iter().flat_map(|m| &m.sessions))
            .map(|s| s.session_id.clone())
            .collect(),
        _ => Vec::new(),
    })
}

/// Where the app is signed in.
pub(super) fn at(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
    root.read_with(cx, |root, _| root.connection.connected_for_test().server.clone())
}

fn message(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<SharedString> {
    root.read_with(cx, |root, _| root.message.clone())
}

pub(super) fn url_written(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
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
pub(super) fn to_devices(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        open_devices(root, cx);
        cx.notify();
    });
    cx.run_until_parked();
}

fn drawn(cx: &mut VisualTestContext, id: &'static str) -> bool {
    cx.debug_bounds(id).is_some()
}

pub(super) fn click(root: &Entity<Root>, id: &'static str, cx: &mut VisualTestContext) {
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
        of_the_session(),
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
    let mut socket = machine.accept_as(&monitored("old-id"), &root, cx);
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
    let mut socket = machine.accept_as(&monitored("old-id"), &root, cx);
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

/// [`snapshot`] of a gasho-daemon whose log can be read.
fn read(id: &str) -> Value {
    let mut snapshot = snapshot(id);
    snapshot["machines"][0]["canReadLogs"] = json!(true);
    snapshot
}

#[test]
fn the_log_of_gasho_daemon_alone_is_read_from_it() {
    let written = Arc::new(Written::default());
    let mut app = TestAppContext::build_with_text_system(TestDispatcher::new(0), None, written.clone());
    let machine = Machine::new();
    let (root, cx) = open(&mut app, &machine.dir);
    let mut socket = machine.accept_as(&read("old-id"), &root, cx);
    cx.update(|_, cx| set_motion_reduced(cx, true));
    go(&root, Route::Settings, cx);
    settle(&root, cx);
    click(&root, "settings-category:ログ", cx);
    settle(&root, cx);
    let asked = socket.sent("log.get");
    assert_eq!(
        (&asked["target"], &asked["machine"]),
        (&json!("daemon"), &json!("old-id"))
    );
    let line = json!({"at": 0, "level": "info", "text": "first"});
    socket.tell(&json!({"type": "log.page", "requestId": asked["requestId"], "lines": [line]}));
    run_until(cx, |cx| drawn(cx, "logs-line-0"));
    click(&root, "logs-source-field", cx);
    settle(&root, cx);
    assert!(drawn(cx, "logs-source-option-0"));
    assert!(
        !drawn(cx, "logs-source-option-1"),
        "neither gasho-hub nor a gasho-senju"
    );

    // An older one: there is no Gasho server to be updated.
    drop(socket);
    run_until(cx, |cx| !online(&root, cx));
    let _socket = machine.accept(&root, cx);
    settle(&root, cx);
    assert!(written.drew("次を更新すると読めます：gasho-daemon"));
    assert!(!written.says("中継サーバー"));
    end(&root, cx, machine.dir.clone());
}

// #1261, 1 and 2
#[gpui::test]
fn a_terminal_takes_keys_and_its_size_and_is_opened_again_once_gasho_daemon_is_back(app: &mut TestAppContext) {
    let mut machine = Machine::new();
    let (root, cx) = open(app, &machine.dir);
    cx.update(|window, _| window.activate_window());
    let mut socket = machine.accept_as(&newer_snapshot("1.90.0"), &root, cx);
    go(&root, of_the_session(), cx);
    click(&root, "header-terminal-test", cx);
    let open = opens_as("t1", "$ first", &root, &mut socket, cx);
    assert_eq!((&open["machine"], &open["sessionId"]), (&json!("old-id"), &json!("s1")));

    cx.simulate_input("ls");
    assert_eq!(typed(&sent(&root, &mut socket, cx), "t1"), "ls");
    cx.simulate_resize(size(px(1200.), px(700.)));
    for _ in 0..3 {
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }
    let resized = last(&sent(&root, &mut socket, cx), "terminal.resize");
    assert!(
        resized["rows"].as_u64() < open["rows"].as_u64(),
        "{resized} after {open}"
    );

    machine.restarts(&root, cx);
    let mut socket = machine.accept_as(&newer_snapshot("1.90.0"), &root, cx);
    let open = opens_as("t2", "$ first and more", &root, &mut socket, cx);
    assert_eq!(open["sessionId"], "s1");
    cx.simulate_input("pwd");
    assert_eq!(typed(&sent(&root, &mut socket, cx), "t2"), "pwd");
    end(&root, cx, machine.dir.clone());
}

/// What is of a Gasho server alone in 設定 › 端末.
const OF_A_GASHO_SERVER: [&str; 4] = [
    "machine-row-hub",
    "machines-add",
    "machines-devices",
    "machines-add-device",
];

/// What of updates is drawn in the list of the machines.
const OF_UPDATES: [&str; 4] = [
    "machines-checked",
    "machines-updates",
    "machine-update-old-id",
    "settings-update-badge",
];

// #1261, 3
#[gpui::test]
fn a_newer_gasho_daemon_is_offered_followed_as_it_updates_and_connected_to_again(app: &mut TestAppContext) {
    app.update(|cx| set_motion_reduced(cx, true));
    let mut machine = Machine::new();
    let (root, cx) = open(app, &machine.dir);
    let mut socket = machine.accept_as(&newer_snapshot("1.90.0"), &root, cx);
    to_devices(&root, cx);
    for shown in OF_UPDATES.into_iter().chain(["devices-card-direct", "machines-check"]) {
        assert!(drawn(cx, shown), "{shown}");
    }
    for of_a_gasho_server in OF_A_GASHO_SERVER {
        assert!(!drawn(cx, of_a_gasho_server), "{of_a_gasho_server}");
    }

    click(&root, "machine-row-old-id", cx);
    assert!(drawn(cx, "machine-page") && drawn(cx, "machine-version-daemon"));
    // It is registered nowhere, to be renamed or taken away, and has no version to go back to.
    assert!(!drawn(cx, "machine-version-hub") && !drawn(cx, "machine-menu-old-id"));
    click(&root, "machine-update", cx);
    click(&root, "confirm-run", cx);
    let update = last(&sent(&root, &mut socket, cx), "daemon.update");
    assert_eq!(
        (&update["machine"], &update["version"]),
        (&json!("old-id"), &json!("1.91.0"))
    );
    socket.tell(&json!({
        "type": "command.result", "requestId": update["requestId"], "machine": "old-id", "result": {"ok": true},
    }));

    // How far it is, over the window.
    let mut told = newer_snapshot("1.90.0")["machines"][0].clone();
    told["update"]["progress"] = json!({"version": "1.91.0", "step": "install", "at": 1});
    socket.tell(&json!({"type": "machine", "machine": told}));
    let stand = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        root.read_with(cx, |root, _| {
            root.update_lock_for_test()
                .map(|(phase, rows)| (phase, rows[0].1.clone()))
        })
    };
    let installs = i18n::text("devices-step-install");
    run_until(
        cx,
        |cx| matches!(stand(&root, cx), Some(("running", Stand::Running { label, .. })) if label == installs),
    );
    assert!(drawn(cx, "update-lock-panel"));

    machine.restarts(&root, cx);
    let _socket = machine.accept_as(&newer_snapshot("1.91.0"), &root, cx);
    run_until(cx, |cx| matches!(stand(&root, cx), Some(("done", Stand::Done))));
    // It is the newest.
    run_until(cx, |cx| !drawn(cx, "machine-update"));
    assert!(drawn(cx, "machine-page") && !drawn(cx, "settings-update-badge"));
    end(&root, cx, machine.dir.clone());
}

// #1261, 3: what there is to do once it is updated, and while it is not there.
#[gpui::test]
fn an_updated_gasho_daemon_can_be_put_back_and_says_no_more_than_it_knows_while_it_is_gone(app: &mut TestAppContext) {
    app.update(|cx| set_motion_reduced(cx, true));
    let mut machine = Machine::new();
    let (root, cx) = open(app, &machine.dir);
    let mut updated = newer_snapshot("1.91.0");
    updated["machines"][0]["update"]["previous"] = "1.90.0".into();
    let _socket = machine.accept_as(&updated, &root, cx);
    to_devices(&root, cx);
    assert!(drawn(cx, "machines-checked") && !drawn(cx, "machines-updates"));

    click(&root, "machine-row-old-id", cx);
    click(&root, "machine-menu-old-id", cx);
    let offered = root.read_with(cx, |root, _| {
        let Screen::Connected(live) = &root.screen else {
            unreachable!("the app is connected");
        };
        menu_actions(live, &root.menu.as_ref().expect("its menu is open").menu)
    });
    assert!(
        matches!(offered.as_slice(), [Some(MenuAction::DeviceUpdate(to))] if to.back && to.version == "1.90.0"),
        "{offered:?}"
    );
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();

    to_devices(&root, cx);
    assert!(drawn(cx, "machines-checked"));
    // What looks for the versions is gone with it: there is no Gasho server to name.
    machine.way = None;
    run_until(cx, |cx| !online(&root, cx) && !drawn(cx, "machines-checked"));
    assert!(drawn(cx, "devices-card-direct"));
    end(&root, cx, machine.dir.clone());
}

// #1261, 4: what else can be done there is above, and in `crates/core/tests/suite/direct.rs`.
#[gpui::test]
fn a_gasho_daemon_that_has_neither_on_its_direct_way_is_offered_neither(app: &mut TestAppContext) {
    let machine = Machine::new();
    let (root, cx) = open(app, &machine.dir);
    // As 1.184 tells of itself: no `canTerminal`, no `update` and no `latest`.
    let mut before = snapshot("old-id");
    before["machines"][0].as_object_mut().unwrap().remove("update");
    let _socket = machine.accept_as(&before, &root, cx);
    go(&root, of_the_session(), cx);
    assert!(drawn(cx, "session-header") && drawn(cx, "meta-files"));
    assert!(!drawn(cx, "header-terminal-test"));
    to_devices(&root, cx);
    for of_updates in OF_UPDATES {
        assert!(!drawn(cx, of_updates), "{of_updates}");
    }
    click(&root, "machine-row-old-id", cx);
    assert!(drawn(cx, "machine-version-daemon"));
    assert!(!drawn(cx, "machine-update") && !drawn(cx, "machine-menu-old-id"));
    end(&root, cx, machine.dir.clone());
}
