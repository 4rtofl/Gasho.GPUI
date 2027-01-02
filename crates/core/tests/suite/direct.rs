// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! gasho-daemon's direct way (4rtofl/Gasho.Epic#2164), outside the screens: the numbers are of 4rtofl/Gasho.GPUI#1231's
//! completion conditions. On Windows, where the way is a named pipe (4rtofl/Gasho.Epic#2169), the same tests are those of
//! 4rtofl/Gasho.GPUI#1274's condition 1, with what only a pipe has in `pipes`.

#[cfg(unix)]
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use gasho_gpui_core::config::{self, Config};
use gasho_gpui_core::connection_controller::{HubEndpoint, check};
use gasho_gpui_core::direct;
use gasho_gpui_core::http::block_on;
use gasho_gpui_core::hub::{self, Error};
use gasho_gpui_core::session::Connected;
use gasho_gpui_core::state::{ClientToHub, HubToClient, PermissionDecision};
use gasho_gpui_core::ws::{Client, Event, Options};
use gasho_gpui_test_support::{DirectWay, HubSocket, Reply, Request, Server, health, not_found, temp_dir};
use serde_json::{Value, json};

const WAIT: Duration = Duration::from_secs(5);

/// What gasho-daemon answers on its direct way.
fn daemon(request: &Request) -> Reply {
    match request.path.as_str() {
        "/api/health" => Reply::json(200, r#"{"ok":true,"version":"1.90.0","protocol":1,"direct":true}"#),
        path if path.starts_with("/media/") => Reply::json(200, "read"),
        _ => not_found(),
    }
}

/// A folder of the app's settings, with the direct way `handler` answers on beside them.
struct Machine {
    dir: PathBuf,
    server: Server,
    sockets: Receiver<HubSocket>,
    way: Option<DirectWay>,
}

impl Machine {
    fn new(name: &str, handler: impl Fn(&Request) -> Reply + Send + 'static) -> Self {
        let dir = temp_dir(name);
        let (server, sockets) = Server::start_hub(handler);
        let way = Some(DirectWay::open(&dir.join("direct.sock"), &server.url));
        Self {
            dir,
            server,
            sockets,
            way,
        }
    }

    fn config(&self) -> PathBuf {
        self.dir.join("gpui-canary.json")
    }

    fn close(&mut self) {
        self.way = None;
    }

    fn open_again(&mut self) {
        self.way = Some(DirectWay::open(&self.dir.join("direct.sock"), &self.server.url));
    }

    fn accept(&self) -> HubSocket {
        self.sockets.recv_timeout(WAIT).expect("the app connects")
    }
}

fn started(config: &Path) -> Result<Option<Connected>, Error> {
    block_on(check(&hub::agent(), config, &HubEndpoint::Saved))
}

fn connected(machine: &Machine) -> Connected {
    started(&machine.config()).unwrap().expect("the direct way is open")
}

fn saved(config: &Path) -> Config {
    config::load(config).unwrap().expect("the settings are kept")
}

fn open(connected: &Connected) -> (Client, Receiver<Event>) {
    let options = Options {
        min_backoff: Duration::from_millis(20),
        max_backoff: Duration::from_millis(100),
        poll: Duration::from_millis(10),
        ..Options::default()
    };
    let (tx, rx) = mpsc::channel();
    let client = Client::start_checked(
        &connected.server,
        &connected.device,
        options,
        hub::agent(),
        move |event| {
            tx.send(event).ok();
        },
    )
    .unwrap();
    (client, rx)
}

/// The events until the first that `want` takes, which it returns.
#[track_caller]
fn until<T>(events: &Receiver<Event>, mut want: impl FnMut(&Event) -> Option<T>) -> T {
    let deadline = Instant::now() + WAIT;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        let event = events.recv_timeout(left).expect("the event comes");
        if let Some(found) = want(&event) {
            return found;
        }
    }
}

#[track_caller]
fn online(events: &Receiver<Event>) {
    until(events, |event| (*event == Event::Connected).then_some(()));
}

/// As gasho-daemon sends it on its direct way: nothing of plugins, Senjus, nor the latest versions.
fn snapshot(status: &str) -> Value {
    json!({
        "type": "snapshot", "heartbeat": true,
        "machines": [{"id": "m1", "name": "desk", "connected": true, "sessions": [
            {"sessionId": "s1", "cwd": "/w/a", "status": status}]}],
        "server": {"version": "1.90.0", "update": {"canUpdate": false},
            "headings": [{"id": "h1", "title": "later"}], "defaultEffort": "high"},
    })
}

#[track_caller]
fn sessions(events: &Receiver<Event>) -> Vec<String> {
    until(events, |event| match event {
        Event::Message(HubToClient::Snapshot { machines, .. }) => Some(
            (machines.iter().flat_map(|m| &m.sessions))
                .map(|s| s.session_id.clone())
                .collect(),
        ),
        _ => None,
    })
}

// 1
#[test]
fn an_app_not_registered_connects_to_an_open_direct_way_and_asks_for_no_code() {
    let machine = Machine::new("direct-open", daemon);
    let connected = connected(&machine);
    assert!(direct::is_direct(&connected.server));
    let (client, events) = open(&connected);
    online(&events);
    let mut socket = machine.accept();
    socket.tell(&snapshot("idle"));
    assert_eq!(sessions(&events), ["s1"]);
    client.join();
    // Nor is it registered: nothing of the way is kept.
    let kept = saved(&machine.config());
    assert_eq!(kept.device, None);
    assert!(!direct::is_direct(&kept.server), "{}", kept.server);
}

// 1: what is read by HTTP comes by the way too.
#[test]
fn a_file_of_a_conversation_is_read_through_the_direct_way() {
    let machine = Machine::new("direct-media", daemon);
    let Connected { server, device, .. } = connected(&machine);
    for agent in [hub::agent(), hub::download_agent()] {
        let media = block_on(hub::fetch_media(&agent, &server, &device, "m1", "s1", "/w/a.txt")).unwrap();
        assert_eq!(media.bytes, b"read");
    }
}

// 2
#[test]
fn a_session_is_started_written_to_and_answered_on_the_direct_way() {
    let machine = Machine::new("direct-session", daemon);
    let (client, events) = open(&connected(&machine));
    online(&events);
    let mut socket = machine.accept();
    socket.tell(&snapshot("idle"));
    sessions(&events);

    let launch = ClientToHub::SessionLaunch {
        account: None,
        request_id: "r1".into(),
        machine: "m1".into(),
        cwd: "/w/a".into(),
        name: None,
        agent: None,
        trust: None,
        model: None,
        effort: None,
        profile: None,
        tables: false,
        browser: false,
        g2rusl: false,
        orchestration: false,
        gassho_mode: None,
    };
    let input = ClientToHub::SessionInput {
        request_id: "r2".into(),
        machine: "m1".into(),
        session_id: "s1".into(),
        text: "hello".into(),
        model: None,
        effort: None,
        ultracode: None,
        fast: None,
        plan: None,
        goal: None,
        orchestration: None,
        simplify: None,
        gassho_mode: None,
        agent_model: None,
        agent_effort: None,
        files: None,
        via: None,
    };
    let allow = ClientToHub::PermissionAnswer {
        request_id: "r3".into(),
        machine: "m1".into(),
        session_id: "s1".into(),
        permission_id: "p1".into(),
        decision: PermissionDecision::Allow,
        answers: None,
        mode: None,
        message: None,
    };
    for message in [&launch, &input, &allow] {
        client.send(message).unwrap();
    }
    assert!(client.marker()(r#"{"type":"end"}"#));
    let sent = socket.sent_before("end");
    // What the app says of itself as it connects is no command.
    let commands = sent.iter().filter(|m| m["requestId"].is_string());
    let kinds: Vec<_> = commands.map(|m| (&m["type"], &m["requestId"])).collect();
    assert_eq!(
        kinds,
        [
            (&json!("session.launch"), &json!("r1")),
            (&json!("session.input"), &json!("r2")),
            (&json!("permission.answer"), &json!("r3")),
        ]
    );
    socket.tell(&json!({"type": "command.result", "requestId": "r2", "machine": "m1", "result": {"ok": true}}));
    until(&events, |event| match event {
        Event::Message(HubToClient::CommandResult { request_id, result, .. }) if request_id == "r2" => {
            result.ok.then_some(())
        }
        _ => None,
    });
    client.join();
}

// 2: a terminal's screen and what is pasted into it are longer than a socket takes at once.
#[test]
fn a_terminal_s_long_output_and_a_long_paste_come_whole() {
    let machine = Machine::new("direct-terminal", daemon);
    let (client, events) = open(&connected(&machine));
    online(&events);
    let mut socket = machine.accept();
    let long = "0123456789abcdef".repeat(100_000);
    for turn in 0..3 {
        let paste = ClientToHub::TerminalInput {
            terminal: format!("t{turn}"),
            data: long.clone(),
        };
        client.send(&paste).unwrap();
        // It is written while the paste is on its way.
        socket.tell(&json!({"type": "terminal.output", "terminal": "t", "data": long, "reset": true}));
        let sent = socket.sent("terminal.input");
        assert_eq!(sent["terminal"], format!("t{turn}"));
        assert!(sent["data"] == *long, "what was pasted came changed");
        let shown = until(&events, |event| match event {
            Event::Message(HubToClient::TerminalOutput { data, .. }) => Some(data.clone()),
            _ => None,
        });
        assert!(shown == long, "what was shown came changed");
    }
    client.join();
}

// 1
#[test]
fn nothing_wakes_the_app_while_nothing_comes_by_the_way() {
    let machine = Machine::new("direct-sleeps", daemon);
    let (client, events) = open(&connected(&machine));
    online(&events);
    let mut socket = machine.accept();
    socket.tell(&json!({"type": "snapshot", "machines": []}));
    sessions(&events);
    std::thread::sleep(Duration::from_millis(50));
    let before = client.wakes();
    std::thread::sleep(Duration::from_secs(1));
    let woken = client.wakes() - before;
    assert!(woken <= 2, "woken {woken} times in a second");
    client.join();
}

// 3
#[test]
fn what_the_app_keeps_is_as_it_was_when_it_is_opened_again() {
    let machine = Machine::new("direct-kept", daemon);
    connected(&machine);
    let mut kept = saved(&machine.config());
    kept.sidebar.order = vec!["m1//w/a".into()];
    config::save(&machine.config(), &kept).unwrap();
    connected(&machine);
    assert_eq!(saved(&machine.config()), kept);
}

// 4
#[test]
fn the_app_connects_again_by_itself_once_gasho_daemon_is_back() {
    let mut machine = Machine::new("direct-again", daemon);
    let (client, events) = open(&connected(&machine));
    online(&events);
    let mut socket = machine.accept();
    socket.tell(&snapshot("busy"));
    sessions(&events);

    machine.close();
    until(&events, |event| {
        matches!(event, Event::Reconnecting { .. }).then_some(())
    });
    std::thread::sleep(Duration::from_millis(100));
    machine.open_again();
    online(&events);
    let mut socket = machine.accept();
    socket.tell(&snapshot("idle"));
    assert_eq!(sessions(&events), ["s1"]);
    client.join();
}

/// A Gasho server that registers what comes with a code.
fn hub_of(request: &Request) -> Reply {
    match request.path.as_str() {
        "/api/health" => health(1),
        "/api/pair" => {
            Reply::json(201, r#"{"deviceId":"dev","name":"desk"}"#).header("set-cookie", "gasho_device=dev.tok; Path=/")
        }
        "/api/pairing-codes" if request.header("cookie") == Some("gasho_device=dev.tok") => {
            Reply::json(201, r#"{"code":"WXYZ-2345","expiresAt":1}"#)
        }
        "/api/logout" => Reply::json(200, r#"{"ok":true}"#),
        _ => not_found(),
    }
}

/// [`daemon`], which answers a registration with `answer`; and what it was asked.
fn registers(answer: Value) -> (impl Fn(&Request) -> Reply + Send + 'static, Arc<Mutex<Vec<Value>>>) {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let seen = asked.clone();
    let handler = move |request: &Request| match request.route().as_str() {
        "POST /api/direct/register" => {
            seen.lock().unwrap().push(serde_json::from_str(&request.body).unwrap());
            Reply::json(200, &answer.to_string())
        }
        _ => daemon(request),
    };
    (handler, asked)
}

/// What a gasho-daemon that is gone left at `way`.
fn leave_behind(way: &Path) {
    #[cfg(unix)]
    drop(UnixListener::bind(way).unwrap());
    #[cfg(windows)]
    std::fs::write(way, format!("{}\n", gasho_gpui_test_support::pipe_name())).unwrap();
}

fn register(config: &Path, url: &str) -> Result<Connected, Error> {
    block_on(direct::pair(&hub::agent(), config, url, "desk", "ABCD-EFGH"))
}

// 5
#[test]
fn a_registration_takes_gasho_daemon_along_and_keeps_what_was_set_under_its_new_id() {
    let before = "0f0e0d0c-1111-4222-8333-444455556666";
    let (handler, asked) = registers(json!({
        "registered": true, "handedOver": true, "machine": "new-id", "machineBefore": before,
    }));
    let machine = Machine::new("direct-register", handler);
    let gasho = Server::start(hub_of);
    connected(&machine);
    let mut kept = saved(&machine.config());
    kept.sidebar.order = vec![format!("{before}//w/a")];
    kept.tab_order.insert(format!("{before}//w/a"), vec!["s1".into()]);
    kept.chat_text_size = Some(17);
    config::save(&machine.config(), &kept).unwrap();

    let registered = register(&machine.config(), &gasho.url).unwrap();
    assert_eq!(registered.server, gasho.url);
    assert_eq!(registered.device.token, "tok");
    assert_eq!(
        *asked.lock().unwrap(),
        [json!({"server": gasho.url, "code": "WXYZ-2345"})]
    );
    let now = saved(&machine.config());
    assert_eq!(now.server, gasho.url);
    assert_eq!(now.device, Some(registered.device));
    assert_eq!(now.chat_text_size, Some(17));
    assert_eq!(now.sidebar.order, ["new-id//w/a"]);
    assert_eq!(now.tab_order["new-id//w/a"], ["s1"]);
    assert!(!gasho.routes().contains(&"POST /api/logout".to_owned()));
}

// 5: one or the other, never a device at the Gasho server whose sessions are not there.
#[test]
fn a_registration_gasho_daemon_does_not_go_along_with_leaves_the_app_on_the_direct_way() {
    let (handler, _) = registers(json!({"registered": false, "handedOver": false, "error": "no room"}));
    let machine = Machine::new("direct-refused", handler);
    let gasho = Server::start(hub_of);
    connected(&machine);
    let kept = saved(&machine.config());
    let why = register(&machine.config(), &gasho.url).unwrap_err();
    assert!(
        matches!(&why, Error::Refused(why) if why.contains("no room")),
        "{why:?}"
    );
    assert!(gasho.routes().contains(&"POST /api/logout".to_owned()));
    assert_eq!(saved(&machine.config()), kept);
    connected(&machine);
}

// 5: `gasho-daemon register` in a terminal.
#[test]
fn a_way_handed_over_meanwhile_ends_and_says_which_gasho_server_took_it() {
    let machine = Machine::new("direct-moved", daemon);
    let connected = connected(&machine);
    assert_eq!(direct::moved_to(&connected.server), None);
    let (client, events) = open(&connected);
    online(&events);
    machine.accept().close_handed_over("http://192.0.2.1:7742");
    until(&events, |event| (*event == Event::Unauthorized).then_some(()));
    assert_eq!(
        direct::moved_to(&connected.server).as_deref(),
        Some("http://192.0.2.1:7742")
    );
    client.join();
}

// 7
#[test]
fn an_app_registered_connects_to_its_gasho_server_whatever_is_open_here() {
    let machine = Machine::new("direct-registered", daemon);
    let gasho = Server::start(|request| match request.path.as_str() {
        "/api/me" => Reply::json(200, r#"{"id":"dev","name":"desk"}"#),
        _ => hub_of(request),
    });
    let registered = json!({"server": gasho.url, "deviceId": "dev", "token": "tok", "name": "desk"});
    std::fs::write(machine.config(), registered.to_string()).unwrap();
    let connected = connected(&machine);
    assert_eq!(connected.server, gasho.url);
    assert!(!direct::is_direct(&connected.server));
    assert!(machine.server.routes().is_empty());
}

// 7
#[test]
fn without_a_direct_way_the_app_is_to_register_as_before() {
    let dir = temp_dir("direct-none");
    let config = dir.join("gpui-canary.json");
    let way = dir.join("direct.sock");
    let to_register = || {
        assert_eq!(started(&config).unwrap(), None);
        assert!(!config.exists(), "nothing is written");
    };
    to_register();
    // Not a socket, one left by a gasho-daemon that is gone, and one something else answers at.
    std::fs::write(&way, "").unwrap();
    to_register();
    std::fs::remove_file(&way).unwrap();
    leave_behind(&way);
    to_register();
    std::fs::remove_file(&way).unwrap();
    let other = Server::start(hub_of);
    let _way = DirectWay::open(&way, &other.url);
    to_register();

    // And registers alone.
    let registered = register(&config, &other.url).unwrap();
    assert_eq!(registered.server, other.url);
    assert_eq!(saved(&config).device, Some(registered.device));
    assert!(!other.routes().contains(&"POST /api/pairing-codes".to_owned()));
}

// 7: the name of a way is this app's own, of a socket it found itself: no address leads to another.
#[test]
fn an_address_that_looks_like_a_direct_way_leads_nowhere() {
    let machine = Machine::new("direct-name", daemon);
    let way = connected(&machine).server;
    let unknown = way.replacen("://", "://9", 1);
    assert!(!direct::is_direct(&unknown));
    let why = block_on(hub::resolve(&hub::agent(), &unknown)).unwrap_err();
    assert_eq!(why, Error::Unreachable);
}

/// 4rtofl/Gasho.GPUI#1274, 1: a pipe is found by the name in a file, and anyone on the machine may have made one of any
/// name.
#[cfg(windows)]
mod pipes {
    use gasho_gpui_test_support::{give_away, pipe_name};

    use super::*;

    /// A Gasho's folder with no way open, and a gasho-daemon to open one to.
    fn closed(name: &str) -> (PathBuf, Server) {
        let (server, _) = Server::start_hub(daemon);
        (temp_dir(name), server)
    }

    fn finds_none(dir: &Path, server: &Server) {
        assert_eq!(started(&dir.join("gpui-canary.json")).unwrap(), None);
        assert!(server.routes().is_empty(), "it was asked {:?}", server.routes());
    }

    /// What only an administrator may make is made on CI.
    fn made<T>(made: Option<T>) -> Option<T> {
        assert!(
            made.is_some() || std::env::var_os("CI").is_none(),
            "CI's user is an administrator"
        );
        made
    }

    #[test]
    fn a_pipe_of_another_user_is_not_connected_to() {
        let (dir, server) = closed("pipe-of-another");
        let Some(_way) = made(DirectWay::open_of_another(&dir.join("direct.sock"), &server.url)) else {
            return;
        };
        finds_none(&dir, &server);
    }

    #[test]
    fn a_name_another_user_wrote_is_not_followed() {
        let (dir, server) = closed("pipe-named-by-another");
        let file = dir.join("direct.sock");
        let _way = DirectWay::open(&file, &server.url);
        if made(give_away(&file).then_some(())).is_some() {
            finds_none(&dir, &server);
        }
    }

    #[test]
    fn a_pipe_that_is_not_named_as_gasho_daemon_names_its_own_is_not_connected_to() {
        let (dir, server) = closed("pipe-of-another-name");
        let file = dir.join("direct.sock");
        let own = pipe_name();
        for name in [
            own.replace("gasho-", "other-"),
            format!("{own}0"),
            own[..own.len() - 1].to_owned(),
        ] {
            let _way = DirectWay::open_named(&file, &name, &server.url);
            finds_none(&dir, &server);
        }
        // Another machine's pipe, were the name followed.
        std::fs::write(&file, format!("{}\n", own.replacen(r"\\.\", r"\\127.0.0.1\", 1))).unwrap();
        finds_none(&dir, &server);
    }

    #[test]
    fn many_at_once_are_all_answered() {
        let machine = Machine::new("pipe-many", daemon);
        let Connected { server, device, .. } = connected(&machine);
        std::thread::scope(|scope| {
            for _ in 0..16 {
                scope.spawn(|| {
                    let media = block_on(hub::fetch_media(
                        &hub::agent(),
                        &server,
                        &device,
                        "m1",
                        "s1",
                        "/w/a.txt",
                    ));
                    assert_eq!(media.unwrap().bytes, b"read");
                });
            }
        });
    }
}
