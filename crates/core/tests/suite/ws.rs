// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui_test_support as common;

use std::io::Read;
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use gasho_gpui_core::config::Device;
use gasho_gpui_core::hub::{self, ProtocolMismatch};
use gasho_gpui_core::launch::{Launch, LaunchFlow, LaunchOutcome};
use gasho_gpui_core::state::{
    ClientToHub, CommandResult, HubToClient, InputFile, Machines, PastConversation, PermissionDecision, PlanMode,
    QuestionAnswer, SessionStatus, TokenDay, not_connected,
};
use gasho_gpui_core::ws::{Client, Event, Options};
use gasho_gpui_test_support::{Reply, Server};
use serde_json::{Value, json};
use tungstenite::handshake::server::{Request, Response};
use tungstenite::protocol::CloseFrame;
use tungstenite::protocol::frame::Frame;
use tungstenite::protocol::frame::coding::{CloseCode, Data, OpCode};
use tungstenite::{Message, WebSocket};

const WAIT: Duration = Duration::from_secs(5);

fn device() -> Device {
    Device {
        device_id: "dev1".into(),
        token: "tok1".into(),
        name: "desk".into(),
    }
}

fn options() -> Options {
    Options {
        heartbeat: Duration::from_millis(100),
        pong_timeout: Duration::from_millis(300),
        min_backoff: Duration::from_millis(20),
        max_backoff: Duration::from_millis(100),
        connect_timeout: Duration::from_secs(2),
        poll: Duration::from_millis(10),
    }
}

/// A connection the stand-in took, with the request it was opened with.
struct Conn {
    socket: WebSocket<TcpStream>,
    path: String,
    query: Option<String>,
    headers: Vec<(String, String)>,
    /// When the handshake ended.
    at: Instant,
}

impl Conn {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str())
    }

    fn send(&mut self, json: &str) {
        self.socket.send(Message::text(json)).unwrap();
    }

    /// The next text message the app sent.
    fn text(&mut self) -> String {
        loop {
            match self.socket.read().unwrap() {
                Message::Text(text) => return text.to_string(),
                _ => continue,
            }
        }
    }

    fn close(mut self, code: u16) {
        self.socket
            .close(Some(CloseFrame {
                code: CloseCode::from(code),
                reason: "".into(),
            }))
            .unwrap();
        // Until the app answers the close, so that it reads the frame before the socket goes.
        while self.socket.read().is_ok() {}
    }
}

/// A gasho-hub stand-in that takes every WebSocket connection made to it.
fn hub() -> (String, Receiver<Conn>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { return };
            let mut path = String::new();
            let mut query = None;
            let mut headers = vec![];
            let socket = tungstenite::accept_hdr(stream, |request: &Request, response: Response| {
                path = request.uri().path().to_owned();
                query = request.uri().query().map(str::to_owned);
                headers = request
                    .headers()
                    .iter()
                    .map(|(n, v)| (n.as_str().to_owned(), v.to_str().unwrap_or_default().to_owned()))
                    .collect();
                Ok(response)
            });
            let Ok(socket) = socket else { continue };
            socket.get_ref().set_read_timeout(Some(WAIT)).unwrap();
            let at = Instant::now();
            if tx
                .send(Conn {
                    socket,
                    path,
                    query,
                    headers,
                    at,
                })
                .is_err()
            {
                return;
            }
        }
    });
    (url, rx)
}

fn start(url: &str, options: Options) -> (Client, Receiver<Event>) {
    let (tx, rx) = mpsc::channel();
    let client = Client::start(url, &device(), options, move |event| {
        tx.send(event).ok();
    })
    .unwrap();
    (client, rx)
}

fn accept(conns: &Receiver<Conn>) -> Conn {
    conns.recv_timeout(WAIT).expect("the app connects")
}

/// The events until the first that `want` takes, which it returns.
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

fn message(events: &Receiver<Event>) -> HubToClient {
    until(events, |e| match e {
        Event::Message(m) => Some(m.clone()),
        _ => None,
    })
}

const SNAPSHOT: &str = r#"{"type":"snapshot","machines":[{"id":"m1","name":"desk","connected":true,"sessions":[
    {"sessionId":"s1","cwd":"/home/a/web","status":"busy"}]}],"notifications":[],"events":[]}"#;

#[test]
fn connects_with_the_cookie_and_no_origin_and_follows_the_machines() {
    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    assert_eq!(events.recv_timeout(WAIT).unwrap(), Event::Connecting);
    let mut conn = accept(&conns);
    assert_eq!(conn.path, "/ws/client");
    // Only the latest operations: the instructions are counted from the times gasho-hub sends.
    assert_eq!(conn.query.as_deref(), Some("operations=latest"));
    assert_eq!(conn.header("cookie"), Some("gasho_device=dev1.tok1"));
    assert_eq!(conn.header("origin"), None);
    assert_eq!(events.recv_timeout(WAIT).unwrap(), Event::Connected);

    let mut machines = Machines::default();
    conn.send(SNAPSHOT);
    machines.apply(message(&events));
    assert_eq!(machines.list.len(), 1);
    assert_eq!(machines.list[0].sessions[0].status, SessionStatus::Busy);

    conn.send(r#"{"type":"future.message","x":1}"#);
    conn.send(
        r#"{"type":"machine","machine":{"id":"m1","name":"desk","connected":true,"sessions":[
        {"sessionId":"s1","cwd":"/home/a/web","status":"future_state"}]}}"#,
    );
    conn.send(r#"{"type":"machine","machine":{"id":"m2","name":"laptop","connected":false}}"#);
    conn.send(r#"{"type":"machine.removed","id":"m1"}"#);
    assert_eq!(message(&events), HubToClient::Unrecognized);
    for _ in 0..3 {
        let m = message(&events);
        machines.apply(m.clone());
        if let HubToClient::Machine { machine } = &m
            && machine.id == "m1"
        {
            assert_eq!(machine.sessions[0].status, SessionStatus::Unknown);
        }
    }
    assert_eq!(machines.list.len(), 1);
    assert_eq!(machines.list[0].id, "m2");
    assert!(!machines.list[0].connected);
    client.join();
}

// 4rtofl/Gasho.Epic#1247.
#[test]
fn a_message_that_cannot_be_read_is_told_and_the_next_is_read_on_the_same_connection() {
    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    let mut conn = accept(&conns);
    conn.send(r#"{"type":"snapshot","machines":[{"id":"m1","name":{"ja":"desk"},"connected":true}]}"#);
    conn.send(r#"{"type":"machine.removed","id":"m1"}"#);
    let mut told = vec![];
    until(&events, |e| {
        told.push(e.clone());
        matches!(e, Event::Message(_)).then_some(())
    });
    assert_eq!(told[..2], [Event::Connecting, Event::Connected]);
    assert_eq!(told.len(), 4, "{told:?}");
    assert!(
        matches!(&told[2], Event::Unreadable(unreadable) if unreadable.is_snapshot()),
        "{told:?}"
    );
    assert_eq!(told[3], Event::Message(HubToClient::MachineRemoved { id: "m1".into() }));
    conn.send(SNAPSHOT);
    assert!(matches!(message(&events), HubToClient::Snapshot { .. }));
    client.join();
}

#[test]
fn pings_once_the_snapshot_says_so_and_reconnects_when_no_pong_comes() {
    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    let mut conn = accept(&conns);
    conn.send(r#"{"type":"snapshot","machines":[],"heartbeat":true}"#);
    for _ in 0..2 {
        assert_eq!(conn.text(), r#"{"type":"ping"}"#);
        conn.send(r#"{"type":"pong"}"#);
    }
    assert_eq!(conn.text(), r#"{"type":"ping"}"#);
    // No pong this time: the app gives the connection up and opens another.
    let error = until(&events, |e| match e {
        Event::Reconnecting { error } => Some(error.clone()),
        _ => None,
    });
    assert!(error.contains("ping"), "{error}");
    let _again = accept(&conns);
    until(&events, |e| (*e == Event::Connected).then_some(()));
    drop(conn);
    client.join();
}

#[test]
fn does_not_ping_a_hub_without_heartbeat() {
    let (url, conns) = hub();
    let (client, _events) = start(&url, options());
    let mut conn = accept(&conns);
    conn.send(r#"{"type":"snapshot","machines":[]}"#);
    conn.socket
        .get_ref()
        .set_read_timeout(Some(Duration::from_millis(400)))
        .unwrap();
    assert!(conn.socket.read().is_err(), "nothing is sent");
    client.join();
}

#[test]
fn answers_a_websocket_ping() {
    let (url, conns) = hub();
    let (client, _events) = start(&url, options());
    let mut conn = accept(&conns);
    conn.socket.send(Message::Ping("hi".into())).unwrap();
    loop {
        match conn.socket.read().unwrap() {
            Message::Pong(payload) => {
                assert_eq!(&payload[..], b"hi");
                break;
            }
            _ => continue,
        }
    }
    client.join();
}

#[test]
fn stops_at_close_4401() {
    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    accept(&conns).close(4401);
    until(&events, |e| (*e == Event::Unauthorized).then_some(()));
    assert!(matches!(
        conns.recv_timeout(Duration::from_millis(300)),
        Err(RecvTimeoutError::Timeout)
    ));
    client.join();
}

#[test]
fn stops_at_401_from_the_handshake() {
    let hub = Server::start(|_| Reply::json(401, r#"{"error":"this browser is not registered"}"#));
    let (client, events) = start(&hub.url, options());
    until(&events, |e| (*e == Event::Unauthorized).then_some(()));
    let started = Instant::now();
    client.join();
    assert!(started.elapsed() < Duration::from_secs(1));
    assert_eq!(hub.routes(), vec!["GET /ws/client?operations=latest"]);
}

#[test]
fn reconnects_after_another_close_and_takes_the_new_snapshot() {
    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    let mut first = accept(&conns);
    first.send(SNAPSHOT);
    let mut machines = Machines::default();
    machines.apply(message(&events));
    first.close(1001);
    until(&events, |e| matches!(e, Event::Reconnecting { .. }).then_some(()));
    let mut second = accept(&conns);
    until(&events, |e| (*e == Event::Connected).then_some(()));
    second.send(r#"{"type":"snapshot","machines":[{"id":"m9","name":"new","connected":true}]}"#);
    machines.apply(message(&events));
    assert_eq!(machines.list.len(), 1);
    assert_eq!(machines.list[0].id, "m9");
    client.join();
}

// As gasho-web: a gasho-hub whose protocol this app cannot use is told, and still connected to.
#[test]
fn checks_health_before_reopening_the_socket() {
    for (protocol, mismatch) in [(0, ProtocolMismatch::HubTooOld(0)), (2, ProtocolMismatch::HubTooNew(2))] {
        let version = AtomicU32::new(1);
        let hub = Server::start(move |request| match request.path.as_str() {
            "/api/health" => common::health(version.load(Ordering::SeqCst)),
            "/ws/client?operations=latest" => {
                version.store(protocol, Ordering::SeqCst);
                let key = request.header("sec-websocket-key").unwrap();
                Reply::json(101, "")
                    .header("upgrade", "websocket")
                    .header("connection", "upgrade")
                    .header(
                        "sec-websocket-accept",
                        &tungstenite::handshake::derive_accept_key(key.as_bytes()),
                    )
            }
            _ => common::not_found(),
        });
        let (tx, events) = mpsc::channel();
        let client = Client::start_checked(&hub.url, &device(), options(), hub::agent(), move |event| {
            tx.send(event).ok();
        })
        .unwrap();
        assert_eq!(events.recv_timeout(WAIT).unwrap(), Event::Connecting);
        assert_eq!(events.recv_timeout(WAIT).unwrap(), Event::Protocol(None));
        assert_eq!(events.recv_timeout(WAIT).unwrap(), Event::Connected);
        until(&events, |event| {
            (*event == Event::Protocol(Some(mismatch))).then_some(())
        });
        assert_eq!(events.recv_timeout(WAIT).unwrap(), Event::Connected);
        client.join();
        assert_eq!(
            hub.routes()[..4],
            [
                "GET /api/health",
                "GET /ws/client?operations=latest",
                "GET /api/health",
                "GET /ws/client?operations=latest"
            ]
        );
    }
}

#[test]
fn reconnects_when_the_hub_is_not_there() {
    let url = common::closed_url();
    let (client, events) = start(&url, options());
    for _ in 0..2 {
        until(&events, |e| matches!(e, Event::Reconnecting { .. }).then_some(()));
    }
    client.join();
}

#[test]
fn stopping_ends_the_thread_and_closes_the_connection() {
    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    let mut conn = accept(&conns);
    until(&events, |e| (*e == Event::Connected).then_some(()));
    let started = Instant::now();
    client.join();
    assert!(started.elapsed() < Duration::from_secs(1));
    assert!(matches!(conn.socket.read(), Ok(Message::Close(_)) | Err(_)));
    assert!(events.try_recv().is_err(), "nothing after stopping");
}

#[test]
fn stopping_ends_the_wait_to_reconnect() {
    let url = common::closed_url();
    let slow = Options {
        min_backoff: Duration::from_secs(30),
        max_backoff: Duration::from_secs(30),
        ..options()
    };
    let (client, events) = start(&url, slow);
    until(&events, |e| matches!(e, Event::Reconnecting { .. }).then_some(()));
    let started = Instant::now();
    client.join();
    assert!(started.elapsed() < Duration::from_secs(1));
}

#[test]
fn dropping_the_client_closes_the_connection() {
    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    let mut conn = accept(&conns);
    until(&events, |e| (*e == Event::Connected).then_some(()));
    drop(client);
    let closed = loop {
        match conn.socket.read() {
            Ok(Message::Close(_)) | Err(_) => break true,
            Ok(_) => continue,
        }
    };
    assert!(closed);
}

#[test]
fn answers_the_close_of_gasho_hub() {
    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    let mut conn = accept(&conns);
    until(&events, |e| (*e == Event::Connected).then_some(()));
    conn.socket
        .close(Some(CloseFrame {
            code: CloseCode::Away,
            reason: "".into(),
        }))
        .unwrap();
    let answer = loop {
        match conn.socket.read() {
            Ok(Message::Close(frame)) => break Ok(frame),
            Ok(_) => continue,
            Err(e) => break Err(e),
        }
    };
    assert!(answer.is_ok(), "{answer:?}");
    client.join();
}

#[test]
fn a_hub_that_cuts_before_the_snapshot_is_asked_again_later_each_time() {
    let (url, conns) = hub();
    let slower = Options {
        min_backoff: Duration::from_millis(20),
        max_backoff: Duration::from_secs(1),
        ..options()
    };
    let (client, _events) = start(&url, slower);
    let mut times = vec![];
    for _ in 0..5 {
        let conn = accept(&conns);
        times.push(conn.at);
        conn.close(1001);
    }
    let gaps: Vec<Duration> = times.windows(2).map(|w| w[1] - w[0]).collect();
    // 20, 40, 80 and 160 ms: the wait doubles, as no snapshot came. A connection comes no sooner than its wait, and
    // later by however long a busy machine takes to see the cut and to connect: only the least gap is sure.
    for (gap, wait) in gaps.iter().zip([20, 40, 80, 160]) {
        assert!(*gap >= Duration::from_millis(wait), "{gaps:?}");
    }
    client.join();
}

#[test]
fn a_snapshot_makes_the_next_wait_the_shortest_again() {
    let (url, conns) = hub();
    let slower = Options {
        min_backoff: Duration::from_millis(20),
        max_backoff: Duration::from_secs(1),
        ..options()
    };
    let (client, events) = start(&url, slower);
    for _ in 0..4 {
        accept(&conns).close(1001);
    }
    // The next wait is 320 ms now; a snapshot on the next connection brings it back to 20 ms. Not brought back, the
    // connection could come no sooner than 320 ms after the cut.
    let mut conn = accept(&conns);
    conn.send(r#"{"type":"snapshot","machines":[]}"#);
    message(&events);
    let cut = Instant::now();
    conn.close(1001);
    let next = accept(&conns);
    assert!(next.at - cut < Duration::from_millis(300), "{:?}", next.at - cut);
    client.join();
}

// gasho-web's `lib/store.ts`: `backoff` from 1 second to 15, `PING_INTERVAL_MS`, `PONG_TIMEOUT_MS`.
#[test]
fn waits_as_long_as_gasho_web() {
    let options = Options::default();
    assert_eq!(options.min_backoff, Duration::from_secs(1));
    assert_eq!(options.max_backoff, Duration::from_secs(15));
    assert_eq!(options.heartbeat, Duration::from_secs(25));
    assert_eq!(options.pong_timeout, Duration::from_secs(8));
}

fn reconnecting(events: &Receiver<Event>) -> String {
    until(events, |e| match e {
        Event::Reconnecting { error } => Some(error.clone()),
        _ => None,
    })
}

// gasho-web's `retryNow` as the page is seen again.
#[test]
fn checking_ends_the_wait_to_reconnect_and_starts_again_from_the_shortest() {
    let (url, conns) = hub();
    let slower = Options {
        min_backoff: Duration::from_millis(250),
        max_backoff: Duration::from_secs(60),
        ..options()
    };
    let (client, events) = start(&url, slower);
    // Cut 4 times before a snapshot, after waits of 250, 500 and 1000 ms: the next is 2 seconds.
    for _ in 0..4 {
        accept(&conns).close(1001);
        reconnecting(&events);
    }
    let asked = Instant::now();
    client.check();
    let conn = accept(&conns);
    let waited = conn.at - asked;
    assert!(waited < Duration::from_millis(1500), "{waited:?}");
    // Not from the shortest, the next would be 4 seconds.
    conn.close(1001);
    let cut = Instant::now();
    let waited = accept(&conns).at - cut;
    assert!(waited < Duration::from_secs(2), "{waited:?}");
    client.join();
}

// gasho-web's `checkAlive` as the page is seen again, and `dropped`: a new connection at once, not after the wait.
#[test]
fn checking_pings_at_once_and_reconnects_without_waiting_when_nothing_comes() {
    let (url, conns) = hub();
    let quiet = Options {
        heartbeat: Duration::from_secs(60),
        min_backoff: Duration::from_secs(4),
        max_backoff: Duration::from_secs(60),
        ..options()
    };
    let (client, events) = start(&url, quiet);
    let mut conn = accept(&conns);
    conn.send(r#"{"type":"snapshot","machines":[],"heartbeat":true}"#);
    message(&events);
    client.check();
    assert_eq!(conn.text(), r#"{"type":"ping"}"#, "not after the heartbeat's minute");
    conn.send(r#"{"type":"pong"}"#);
    message(&events);

    client.check();
    assert_eq!(conn.text(), r#"{"type":"ping"}"#);
    let error = reconnecting(&events);
    let lost = Instant::now();
    assert!(error.contains("ping"), "{error}");
    let waited = accept(&conns).at.saturating_duration_since(lost);
    assert!(waited < Duration::from_secs(2), "{waited:?}");
    client.join();
}

#[test]
fn checking_asks_nothing_of_a_hub_without_heartbeat() {
    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    let mut conn = accept(&conns);
    conn.send(r#"{"type":"snapshot","machines":[]}"#);
    message(&events);
    client.check();
    conn.socket
        .get_ref()
        .set_read_timeout(Some(Duration::from_millis(400)))
        .unwrap();
    assert!(conn.socket.read().is_err(), "nothing is sent");
    client.join();
}

// gasho-web's `heard`: a hub that sends anything is there, a type this app does not know or cannot read included.
#[test]
fn any_message_after_a_ping_ends_the_wait_for_its_pong() {
    let (url, conns) = hub();
    let (client, _events) = start(&url, options());
    let mut conn = accept(&conns);
    conn.send(r#"{"type":"snapshot","machines":[],"heartbeat":true}"#);
    for answer in [
        r#"{"type":"future.message"}"#,
        // Of a type it knows, without what it is to have.
        r#"{"type":"latest"}"#,
        r#"{"type":"notification.read","ids":[]}"#,
    ] {
        assert_eq!(conn.text(), r#"{"type":"ping"}"#);
        conn.send(answer);
    }
    assert_eq!(conn.text(), r#"{"type":"ping"}"#, "the same connection is asked on");
    client.join();
}

fn input(request_id: &str, text: &str) -> ClientToHub {
    ClientToHub::SessionInput {
        request_id: request_id.into(),
        machine: "m1".into(),
        session_id: "s1".into(),
        text: text.into(),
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
    }
}

fn json_of(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

#[test]
fn sends_the_commands_of_the_session_screen() {
    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    let mut conn = accept(&conns);
    until(&events, |e| (*e == Event::Connected).then_some(()));
    client
        .send(&ClientToHub::TranscriptGet {
            machine: "m1".into(),
            session_id: "s1".into(),
            before: Some(50),
            limit: 50,
            turns: false,
        })
        .unwrap();
    client.send(&input("r1", "hello")).unwrap();
    client
        .send(&ClientToHub::PermissionAnswer {
            request_id: "r2".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
            permission_id: "p1".into(),
            decision: PermissionDecision::Always,
            answers: None,
            mode: None,
            message: None,
        })
        .unwrap();
    assert_eq!(
        json_of(&conn.text()),
        json!({"type":"transcript.get","machine":"m1","sessionId":"s1","before":50,"limit":50})
    );
    assert_eq!(
        json_of(&conn.text()),
        json!({"type":"session.input","requestId":"r1","machine":"m1","sessionId":"s1","text":"hello"})
    );
    assert_eq!(
        json_of(&conn.text()),
        json!({"type":"permission.answer","requestId":"r2","machine":"m1","sessionId":"s1","permissionId":"p1",
            "decision":"always"})
    );
    client.join();
}

#[test]
fn takes_transcript_pages_appends_and_command_results() {
    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    let mut conn = accept(&conns);
    conn.send(
        r#"{"type":"transcript.page","machine":"m1","sessionId":"s1","start":3,"total":4,
        "entries":[{"uuid":"u1","role":"user","blocks":[{"type":"text","text":"hi"}]}]}"#,
    );
    conn.send(r#"{"type":"transcript.append","machine":"m1","sessionId":"s1","entries":[{"uuid":"u2","role":"assistant","blocks":[]}]}"#);
    conn.send(r#"{"type":"command.result","requestId":"r1","machine":"m1","result":{"ok":false,"error":"busy"}}"#);
    let HubToClient::TranscriptPage {
        entries, start, total, ..
    } = message(&events)
    else {
        panic!()
    };
    assert_eq!((entries[0].uuid.as_str(), start, total), ("u1", 3, 4));
    let HubToClient::TranscriptAppend { entries, .. } = message(&events) else {
        panic!()
    };
    assert_eq!(entries[0].uuid, "u2");
    assert_eq!(
        message(&events),
        HubToClient::CommandResult {
            request_id: "r1".into(),
            machine: "m1".into(),
            result: CommandResult {
                ok: false,
                error: Some("busy".into()),
                ..CommandResult::default()
            },
        }
    );
    client.join();
}

#[test]
fn what_is_sent_goes_out_without_waiting_for_a_message_or_the_poll() {
    let (url, conns) = hub();
    let (client, events) = start(
        &url,
        Options {
            poll: Duration::from_secs(5),
            ..options()
        },
    );
    let mut conn = accept(&conns);
    until(&events, |e| (*e == Event::Connected).then_some(()));
    // gasho-hub tells nothing meanwhile.
    let at = Instant::now();
    client.send(&input("r1", "now")).unwrap();
    assert_eq!(json_of(&conn.text())["requestId"], "r1");
    assert!(at.elapsed() < Duration::from_secs(2), "{:?}", at.elapsed());
    client.join();
}

#[test]
fn what_is_queued_is_written_at_once_while_the_thread_sleeps() {
    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    let mut conn = accept(&conns);
    until(&events, |e| (*e == Event::Connected).then_some(()));
    let mut took = vec![];
    for i in 0..5 {
        // Long enough for the thread to be asleep, waiting on the socket.
        thread::sleep(Duration::from_millis(50));
        let id = format!("r{i}");
        let at = Instant::now();
        client.send(&input(&id, "now")).unwrap();
        assert_eq!(json_of(&conn.text())["requestId"], id);
        took.push(at.elapsed());
    }
    took.sort();
    // The middle one: a busy machine may hold up one or two.
    assert!(took[2] < Duration::from_millis(10), "{took:?}");
    client.join();
}

#[test]
fn what_the_socket_does_not_take_at_once_goes_out_once_it_can() {
    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    let mut conn = accept(&conns);
    until(&events, |e| (*e == Event::Connected).then_some(()));
    // More than the socket's buffers take while gasho-hub reads nothing: the sends and the flush come back with
    // WouldBlock, and the thread, with no heartbeat to wake it, writes the rest only when the socket can be written.
    let big = "x".repeat(12 << 20);
    for i in 0..4 {
        client.send(&input(&format!("big{i}"), &big)).unwrap();
    }
    thread::sleep(Duration::from_millis(300));
    for i in 0..4 {
        let sent = json_of(&conn.text());
        assert_eq!(sent["requestId"], format!("big{i}"));
        assert_eq!(sent["text"].as_str().map(str::len), Some(big.len()));
    }
    // And what is queued after them still goes out.
    client.send(&input("after", "small")).unwrap();
    assert_eq!(json_of(&conn.text())["requestId"], "after");
    client.join();
}

/// What the app keeps at most of what gasho-hub does not take, and the largest message gasho-hub takes.
const MAX_QUEUED: usize = 64 << 20;
const MAX_MESSAGE: usize = 16 << 20;

// 4rtofl/Gasho.Epic#1859.
#[test]
fn a_hub_that_reads_nothing_is_not_queued_for_without_end() {
    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    let mut conn = accept(&conns);
    until(&events, |e| (*e == Event::Connected).then_some(()));
    let text = "x".repeat(1 << 20);
    // What the socket's own buffers take is not counted, as the app no longer holds it: room for it beside the limit.
    let tries = 2 * (MAX_QUEUED >> 20);
    let queued = (0..tries)
        .take_while(|i| client.send(&input(&format!("r{i}"), &text)).is_ok())
        .count();
    assert!(queued < tries, "all of {tries} MiB were queued");
    let refused = client.send(&input("refused", &text)).unwrap_err().to_string();
    assert_ne!(refused, &*not_connected(), "the connection is still open");
    assert!(client.send_with(|| input("refused", "made later")).is_err());
    // What was taken goes out, whole and in order, once gasho-hub reads, and makes room for more.
    for i in 0..queued {
        assert_eq!(json_of(&conn.text())["requestId"], format!("r{i}"));
    }
    let deadline = Instant::now() + WAIT;
    while client.send_with(|| input("after", "small")).is_err() {
        assert!(Instant::now() < deadline, "no room is made");
        thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(json_of(&conn.text())["requestId"], "after");
    client.join();
}

#[test]
fn what_was_queued_for_a_lost_connection_makes_room_on_the_next() {
    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    let conn = accept(&conns);
    until(&events, |e| (*e == Event::Connected).then_some(()));
    let text = "x".repeat(8 << 20);
    let tries = 2 * MAX_QUEUED / text.len();
    let refused = (0..tries).any(|_| client.send(&input("lost", &text)).is_err());
    assert!(refused);
    drop(conn);
    reconnecting(&events);
    let mut next = accept(&conns);
    until(&events, |e| (*e == Event::Connected).then_some(()));
    client.send(&input("fresh", &text)).unwrap();
    assert_eq!(json_of(&next.text())["requestId"], "fresh");
    client.join();
}

// gasho-hub cuts the connection at such a message (close 1009), with what else was on its way.
#[test]
fn a_message_larger_than_gasho_hub_takes_is_refused_and_the_connection_goes_on() {
    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    let mut conn = accept(&conns);
    until(&events, |e| (*e == Event::Connected).then_some(()));
    let refused = client.send(&input("big", &"x".repeat(MAX_MESSAGE))).unwrap_err();
    assert_ne!(refused.to_string(), &*not_connected());
    client.send(&input("small", "hello")).unwrap();
    assert_eq!(json_of(&conn.text())["requestId"], "small");
    client.join();
}

// Its sender was told that it was queued: the lost connection tells the screen that it was not sent, as gasho-hub's cut
// would.
#[test]
fn a_message_made_larger_than_gasho_hub_takes_ends_the_connection() {
    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    let mut conn = accept(&conns);
    until(&events, |e| (*e == Event::Connected).then_some(()));
    client.send_with(|| input("big", &"x".repeat(MAX_MESSAGE))).unwrap();
    reconnecting(&events);
    assert!(
        !matches!(conn.socket.read(), Ok(Message::Text(_))),
        "nothing of it is sent"
    );
    accept(&conns);
    client.join();
}

/// Reads what the app sends a little at a time, so that the socket always takes some more, but never all of 48 MiB
/// before the time to close is over.
fn read_slowly(conn: Conn) {
    thread::spawn(move || {
        let mut some = vec![0; 64 << 10];
        while matches!(conn.socket.get_ref().read(&mut some), Ok(read) if read > 0) {
            thread::sleep(Duration::from_millis(20));
        }
    });
}

/// How long the app may take to end a connection, with some more for a busy machine.
fn close_limit(options: &Options) -> Duration {
    options.connect_timeout + Duration::from_secs(2)
}

#[test]
fn stopping_ends_in_time_while_gasho_hub_reads_slowly_or_nothing() {
    for slowly in [true, false] {
        let (url, conns) = hub();
        let (client, events) = start(&url, options());
        let conn = accept(&conns);
        until(&events, |e| (*e == Event::Connected).then_some(()));
        let big = "x".repeat(12 << 20);
        for _ in 0..4 {
            client.send(&input("big", &big)).unwrap();
        }
        // Until the socket takes no more.
        thread::sleep(Duration::from_millis(300));
        let _unread = if slowly {
            read_slowly(conn);
            None
        } else {
            Some(conn)
        };
        let started = Instant::now();
        client.join();
        let took = started.elapsed();
        assert!(took < close_limit(&options()), "slowly: {slowly}, {took:?}");
    }
}

#[test]
fn answering_a_close_ends_in_time_while_gasho_hub_reads_slowly() {
    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    let mut conn = accept(&conns);
    until(&events, |e| (*e == Event::Connected).then_some(()));
    let big = "x".repeat(12 << 20);
    for _ in 0..4 {
        client.send(&input("big", &big)).unwrap();
    }
    thread::sleep(Duration::from_millis(300));
    conn.socket.close(None).unwrap();
    read_slowly(conn);
    let closed = Instant::now();
    let left = close_limit(&options());
    while !matches!(
        events.recv_timeout(left.saturating_sub(closed.elapsed())),
        Ok(Event::Reconnecting { .. })
    ) {
        assert!(closed.elapsed() < left, "not given up in {left:?}");
    }
    client.join();
}

// tungstenite's own limits, which bound what the app holds of what gasho-hub sends: 16 MiB a frame, 64 MiB a message.
#[test]
fn a_message_too_large_to_hold_ends_the_connection() {
    let part = |bytes: usize, opcode| Message::Frame(Frame::message(vec![b' '; bytes], OpCode::Data(opcode), false));
    let frame = vec![part((16 << 20) + 1, Data::Text)];
    let mut message = vec![part(16 << 20, Data::Text)];
    message.extend((0..4).map(|_| part(16 << 20, Data::Continue)));
    for frames in [frame, message] {
        let (url, conns) = hub();
        let (client, events) = start(&url, options());
        let mut conn = accept(&conns);
        until(&events, |e| (*e == Event::Connected).then_some(()));
        for frame in frames {
            // Fails once the app has given the connection up.
            conn.socket.send(frame).ok();
        }
        let error = reconnecting(&events);
        assert!(error.contains("too long"), "{error}");
        client.join();
    }
}

#[test]
fn the_thread_sleeps_while_nothing_comes() {
    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    let mut conn = accept(&conns);
    // A gasho-hub without heartbeat: nothing is due on the connection.
    conn.send(r#"{"type":"snapshot","machines":[]}"#);
    message(&events);
    thread::sleep(Duration::from_millis(50));
    let before = client.wakes();
    thread::sleep(Duration::from_secs(1));
    let woken = client.wakes() - before;
    // A few at most, where a read timeout of 10 ms woke it 100 times.
    assert!(woken <= 2, "woken {woken} times in a second");
    client.join();
}

#[test]
fn a_message_made_on_the_thread_is_sent_in_its_turn() {
    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    let mut conn = accept(&conns);
    until(&events, |e| (*e == Event::Connected).then_some(()));
    client.send(&input("r1", "first")).unwrap();
    client.send_with(|| input("r2", "second")).unwrap();
    client.send(&input("r3", "third")).unwrap();
    let sent: Vec<_> = (0..3).map(|_| json_of(&conn.text())["requestId"].clone()).collect();
    assert_eq!(sent, ["r1", "r2", "r3"]);
    client.stop();
    assert!(client.send_with(|| input("r4", "late")).is_err());
    client.join();
}

#[test]
fn a_mark_goes_out_in_its_turn_behind_what_was_sent_before_it() {
    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    let mark = client.marker();
    assert!(!mark(r#"{"type":"mark","n":0}"#), "not before it is connected");
    let mut conn = accept(&conns);
    until(&events, |e| (*e == Event::Connected).then_some(()));
    client.send(&input("r1", "first")).unwrap();
    assert!(mark(r#"{"type":"mark","n":1}"#));
    client.send_with(|| input("r2", "second")).unwrap();
    assert!(mark(r#"{"type":"mark","n":2}"#));
    let sent: Vec<_> = (0..4).map(|_| json_of(&conn.text())).collect();
    let told: Vec<_> = sent
        .iter()
        .map(|wire| wire.get("requestId").unwrap_or(&wire["n"]))
        .collect();
    assert_eq!(told, [&json!("r1"), &json!(1), &json!("r2"), &json!(2)]);
    client.stop();
    assert!(!mark(r#"{"type":"mark","n":3}"#), "not once it is stopped");
    client.join();
}

#[test]
fn sending_after_stopping_fails() {
    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    let _conn = accept(&conns);
    until(&events, |e| (*e == Event::Connected).then_some(()));
    client.stop();
    assert!(client.send(&input("r1", "late")).is_err());
    client.join();
}

// gasho-web's `sendCommand`, whose answer the screens show as it is.
#[test]
fn sending_while_not_connected_says_so_as_gasho_web() {
    let (client, events) = start(&common::closed_url(), options());
    reconnecting(&events);
    for sent in [
        client.send(&input("r1", "offline")),
        client.send_with(|| input("r2", "offline")),
    ] {
        assert_eq!(sent.unwrap_err().to_string(), &*not_connected());
    }
    client.stop();
    assert_eq!(
        client.send(&input("r3", "late")).unwrap_err().to_string(),
        &*not_connected()
    );
    client.join();
}

#[test]
fn a_command_queued_on_a_lost_connection_is_not_sent_on_the_next() {
    let (url, conns) = hub();
    // The thread is held, still online, in the event of a message that comes after a ping, until the wait for the pong
    // is over: it then gives the connection up before it sends what was queued meanwhile.
    let lost = Options {
        heartbeat: Duration::from_millis(10),
        pong_timeout: Duration::from_millis(300),
        ..options()
    };
    let (held_tx, held) = mpsc::channel();
    let (release, released) = mpsc::channel::<()>();
    let (tx, events) = mpsc::channel();
    let client = Client::start(&url, &device(), lost, move |event| {
        let hold = event == Event::Message(HubToClient::Unrecognized);
        tx.send(event).ok();
        if hold {
            held_tx.send(()).ok();
            released.recv_timeout(WAIT).ok();
        }
    })
    .unwrap();
    let mut first = accept(&conns);
    first.send(r#"{"type":"snapshot","machines":[],"heartbeat":true}"#);
    assert_eq!(first.text(), r#"{"type":"ping"}"#);
    let pinged = Instant::now();
    first.send(r#"{"type":"future.message"}"#);
    held.recv_timeout(WAIT).expect("the thread takes the message");
    thread::sleep(Duration::from_millis(400).saturating_sub(pinged.elapsed()));
    client.send(&input("stale", "old")).unwrap();
    release.send(()).unwrap();
    until(&events, |e| matches!(e, Event::Reconnecting { .. }).then_some(()));
    assert!(client.send(&input("offline", "none")).is_err());
    let unsent = loop {
        match first.socket.read() {
            Ok(Message::Text(text)) => assert!(!text.contains("stale"), "{text}"),
            Ok(_) => continue,
            Err(_) => break true,
        }
    };
    assert!(unsent);

    let mut second = accept(&conns);
    until(&events, |e| (*e == Event::Connected).then_some(()));
    client.send(&input("fresh", "new")).unwrap();
    assert_eq!(json_of(&second.text())["requestId"], "fresh");
    client.join();
}

fn result_of(events: &Receiver<Event>) -> (String, CommandResult) {
    match message(events) {
        HubToClient::CommandResult { request_id, result, .. } => (request_id, result),
        other => panic!("{other:?}"),
    }
}

#[test]
fn sends_the_session_commands_and_reads_their_results() {
    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    let mut conn = accept(&conns);
    until(&events, |e| (*e == Event::Connected).then_some(()));
    let commands = [
        ClientToHub::SessionLaunch {
            account: None,
            request_id: "r1".into(),
            machine: "m1".into(),
            cwd: "/a".into(),
            name: Some("web".into()),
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
        },
        ClientToHub::SessionInterrupt {
            request_id: "r2".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
        },
        ClientToHub::SessionRename {
            request_id: "r3".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
            name: "renamed".into(),
        },
        ClientToHub::SessionRemove {
            request_id: "r4".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
        },
        ClientToHub::SessionHistory {
            request_id: "r5".into(),
            machine: "m1".into(),
            cwd: "/a".into(),
            subfolders: Some(true),
        },
        ClientToHub::SessionResume {
            account: None,
            request_id: "r6".into(),
            machine: "m1".into(),
            session_id: "c1".into(),
        },
        ClientToHub::PermissionAnswer {
            request_id: "r7".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
            permission_id: "p1".into(),
            decision: PermissionDecision::Allow,
            answers: Some(vec![QuestionAnswer {
                picked: vec![1],
                text: Some("and more".into()),
            }]),
            mode: None,
            message: None,
        },
        ClientToHub::PermissionAnswer {
            request_id: "r8".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
            permission_id: "p2".into(),
            decision: PermissionDecision::Allow,
            answers: None,
            mode: Some(PlanMode::Auto),
            message: None,
        },
        ClientToHub::PermissionAnswer {
            request_id: "r9".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
            permission_id: "p3".into(),
            decision: PermissionDecision::Deny,
            answers: None,
            mode: None,
            message: Some("plan again".into()),
        },
        Launch {
            account: None,
            orchestration: None,
            machine: "m1".into(),
            cwd: "/a".into(),
            name: None,
            agent: Some("codex".into()),
        }
        .message("r10", false, &Machines::default(), false),
    ];
    for command in &commands {
        client.send(command).unwrap();
    }
    let expected = [
        json!({"type":"session.launch","requestId":"r1","machine":"m1","cwd":"/a","name":"web"}),
        json!({"type":"session.interrupt","requestId":"r2","machine":"m1","sessionId":"s1"}),
        json!({"type":"session.rename","requestId":"r3","machine":"m1","sessionId":"s1","name":"renamed"}),
        json!({"type":"session.remove","requestId":"r4","machine":"m1","sessionId":"s1"}),
        json!({"type":"session.history","requestId":"r5","machine":"m1","cwd":"/a","subfolders":true}),
        json!({"type":"session.resume","requestId":"r6","machine":"m1","sessionId":"c1"}),
        json!({"type":"permission.answer","requestId":"r7","machine":"m1","sessionId":"s1","permissionId":"p1",
            "decision":"allow","answers":[{"picked":[1],"text":"and more"}]}),
        json!({"type":"permission.answer","requestId":"r8","machine":"m1","sessionId":"s1","permissionId":"p2",
            "decision":"allow","mode":"auto"}),
        json!({"type":"permission.answer","requestId":"r9","machine":"m1","sessionId":"s1","permissionId":"p3",
            "decision":"deny","message":"plan again"}),
        json!({"type":"session.launch","requestId":"r10","machine":"m1","cwd":"/a","agent":"codex"}),
    ];
    for want in expected {
        assert_eq!(json_of(&conn.text()), want);
    }

    conn.send(
        r#"{"type":"command.result","requestId":"r1","machine":"m1","result":{"ok":false,"needsTrust":true,
        "trustWarnings":["allows Bash(rm:*)"]}}"#,
    );
    conn.send(
        r#"{"type":"command.result","requestId":"r5","machine":"m1","result":{"ok":true,"history":[
        {"sessionId":"c1","title":"Fix login","cwd":"/a","lastActivityAt":1700000000000}]}}"#,
    );
    conn.send(r#"{"type":"command.result","requestId":"r6","machine":"m1","result":{"ok":true,"sessionId":"s7"}}"#);
    let (id, trust) = result_of(&events);
    assert_eq!(id, "r1");
    assert!(trust.needs_trust && !trust.ok);
    assert_eq!(trust.trust_warnings, vec!["allows Bash(rm:*)"]);
    let (id, history) = result_of(&events);
    assert_eq!(id, "r5");
    assert_eq!(
        history.history,
        Some(vec![PastConversation {
            session_id: "c1".into(),
            agent: None,
            title: Some("Fix login".into()),
            cwd: "/a".into(),
            last_activity_at: 1_700_000_000_000.0,
        }])
    );
    let (id, resumed) = result_of(&events);
    assert_eq!((id.as_str(), resumed.session_id.as_deref()), ("r6", Some("s7")));
    client.join();
}

/// Sends the launch as the launcher does: through the flow.
fn send_launch(client: &Client, flow: &mut LaunchFlow, launch: Launch, request_id: &str, trust: bool) {
    client
        .send(&launch.message(request_id, trust, &Machines::default(), false))
        .unwrap();
    flow.sent(launch, request_id.into(), trust);
}

const NEEDS_TRUST: &str = r#"{"type":"command.result","requestId":"r1","machine":"m1","result":{"ok":false,
    "needsTrust":true,"trustWarnings":["w"]}}"#;

#[test]
fn a_launch_is_sent_again_with_trust_only_once_agreed() {
    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    let mut conn = accept(&conns);
    until(&events, |e| (*e == Event::Connected).then_some(()));
    let launch = Launch {
        account: None,
        orchestration: None,
        machine: "m1".into(),
        cwd: "/new".into(),
        name: None,
        agent: None,
    };
    let mut flow = LaunchFlow::default();
    send_launch(&client, &mut flow, launch, "r1", false);
    assert_eq!(
        json_of(&conn.text()),
        json!({"type":"session.launch","requestId":"r1","machine":"m1","cwd":"/new"})
    );
    conn.send(NEEDS_TRUST);
    let (id, result) = result_of(&events);
    assert_eq!(flow.result(&id, &result), Some(LaunchOutcome::NeedsTrust));

    let agreed = flow.to_trust().cloned().unwrap();
    send_launch(&client, &mut flow, agreed, "r2", true);
    assert_eq!(
        json_of(&conn.text()),
        json!({"type":"session.launch","requestId":"r2","machine":"m1","cwd":"/new","trust":true})
    );
    conn.send(r#"{"type":"command.result","requestId":"r2","machine":"m1","result":{"ok":true,"sessionId":"s5"}}"#);
    let (id, result) = result_of(&events);
    assert_eq!(
        flow.result(&id, &result),
        Some(LaunchOutcome::Started {
            machine: "m1".into(),
            session_id: Some("s5".into()),
        })
    );
    client.join();
}

#[test]
fn a_launch_declined_to_trust_is_not_sent_again() {
    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    let mut conn = accept(&conns);
    until(&events, |e| (*e == Event::Connected).then_some(()));
    let mut flow = LaunchFlow::default();
    let launch = Launch {
        account: None,
        orchestration: None,
        machine: "m1".into(),
        cwd: "/new".into(),
        name: Some("x".into()),
        agent: None,
    };
    send_launch(&client, &mut flow, launch, "r1", false);
    conn.text();
    conn.send(NEEDS_TRUST);
    let (id, result) = result_of(&events);
    flow.result(&id, &result);
    flow.cancel();
    assert_eq!(flow.to_trust(), None);
    conn.socket
        .get_ref()
        .set_read_timeout(Some(Duration::from_millis(300)))
        .unwrap();
    assert!(conn.socket.read().is_err(), "nothing is sent again");
    client.join();
}

#[test]
fn sends_the_commands_of_the_session_controls_and_takes_their_skills() {
    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    let mut conn = accept(&conns);
    until(&events, |e| (*e == Event::Connected).then_some(()));
    client
        .send(&ClientToHub::SessionInput {
            request_id: "r1".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
            text: "/impl-review".into(),
            model: Some("sonnet".into()),
            effort: Some("high".into()),
            ultracode: Some(false),
            fast: None,
            plan: None,
            goal: None,
            orchestration: None,
            simplify: None,
            gassho_mode: None,
            agent_model: None,
            agent_effort: None,
            files: Some(vec![InputFile {
                name: "log.txt".into(),
                data: "eA==".into(),
            }]),
            via: None,
        })
        .unwrap();
    client
        .send(&ClientToHub::SessionFork {
            account: None,
            request_id: "r2".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
            name: None,
        })
        .unwrap();
    client
        .send(&ClientToHub::SessionStopTask {
            request_id: "r3".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
            task_id: None,
        })
        .unwrap();
    client
        .send(&ClientToHub::SessionSkills {
            request_id: "r4".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
        })
        .unwrap();
    client
        .send(&ClientToHub::SessionWake {
            request_id: "r5".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
        })
        .unwrap();
    client
        .send(&ClientToHub::UsageGet {
            machine: "m1".into(),
            max_age_ms: 300_000,
            agent: None,
            account: None,
        })
        .unwrap();
    assert_eq!(
        json_of(&conn.text()),
        json!({"type":"session.input","requestId":"r1","machine":"m1","sessionId":"s1","text":"/impl-review",
            "model":"sonnet","effort":"high","ultracode":false,"files":[{"name":"log.txt","data":"eA=="}]})
    );
    assert_eq!(
        json_of(&conn.text()),
        json!({"type":"session.fork","requestId":"r2","machine":"m1","sessionId":"s1"})
    );
    assert_eq!(
        json_of(&conn.text()),
        json!({"type":"session.stopTask","requestId":"r3","machine":"m1","sessionId":"s1"})
    );
    assert_eq!(
        json_of(&conn.text()),
        json!({"type":"session.skills","requestId":"r4","machine":"m1","sessionId":"s1"})
    );
    assert_eq!(
        json_of(&conn.text()),
        json!({"type":"session.wake","requestId":"r5","machine":"m1","sessionId":"s1"})
    );
    assert_eq!(
        json_of(&conn.text()),
        json!({"type":"usage.get","machine":"m1","maxAgeMs":300000})
    );
    conn.send(
        r#"{"type":"command.result","requestId":"r4","machine":"m1","result":{"ok":true,"skills":[{"name":"impl-review"}]}}"#,
    );
    conn.send(
        r#"{"type":"transcript.append","machine":"m1","sessionId":"s1","entries":[
        {"uuid":"u1","role":"assistant","blocks":[],"isSidechain":true},
        {"uuid":"u2","role":"system","blocks":[],"compaction":"mark"}]}"#,
    );
    let HubToClient::CommandResult { request_id, result, .. } = message(&events) else {
        panic!()
    };
    assert_eq!(request_id, "r4");
    assert_eq!(result.skills.unwrap()[0].name, "impl-review");
    let HubToClient::TranscriptAppend { entries, .. } = message(&events) else {
        panic!()
    };
    assert!(entries[0].is_sidechain);
    assert_eq!(entries[1].compaction.as_deref(), Some("mark"));
    client.join();
}

#[test]
fn sends_the_commands_of_the_dialogs_and_takes_the_token_days() {
    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    let mut conn = accept(&conns);
    until(&events, |e| (*e == Event::Connected).then_some(()));
    let commands = [
        ClientToHub::TokenDaysGet,
        ClientToHub::RepoClone {
            request_id: "r1".into(),
            machine: "m1".into(),
            parent: "/home/a".into(),
            repo: "owner/web".into(),
            name: None,
        },
        ClientToHub::WorktreeRemove {
            request_id: "r2".into(),
            machine: "m1".into(),
            path: "/home/a/web-x".into(),
            branch: Some("x".into()),
            force: None,
            pushed: None,
        },
        ClientToHub::NotificationRead { ids: vec!["n1".into()] },
    ];
    for command in &commands {
        client.send(command).unwrap();
    }
    let expected = [
        json!({"type":"token.days.get"}),
        json!({"type":"repo.clone","requestId":"r1","machine":"m1","parent":"/home/a","repo":"owner/web"}),
        json!({"type":"worktree.remove","requestId":"r2","machine":"m1","path":"/home/a/web-x","branch":"x"}),
        json!({"type":"notification.read","ids":["n1"]}),
    ];
    for want in expected {
        assert_eq!(json_of(&conn.text()), want);
    }
    conn.send(r#"{"type":"token.days","days":{"m1":[["2026-12-08",42]]},"reported":true}"#);
    conn.send(r#"{"type":"command.result","requestId":"r1","machine":"m1","result":{"ok":true,"path":"/home/a/web"}}"#);
    conn.send(
        r#"{"type":"command.result","requestId":"r2","machine":"m1","result":{"ok":false,
        "changes":{"uncommitted":1,"unpushed":0}}}"#,
    );
    conn.send(r#"{"type":"server.result","requestId":"r3","result":{"ok":true}}"#);
    let mut machines = Machines::default();
    let days = message(&events);
    machines.apply(days);
    assert_eq!(
        machines.token_days.unwrap()["m1"],
        vec![TokenDay("2026-12-08".into(), 42)]
    );
    let (id, cloned) = result_of(&events);
    assert_eq!((id.as_str(), cloned.path.as_deref()), ("r1", Some("/home/a/web")));
    let (id, kept) = result_of(&events);
    assert_eq!(id, "r2");
    assert_eq!(kept.changes.map(|c| (c.uncommitted, c.unpushed)), Some((1, 0)));
    assert!(matches!(message(&events), HubToClient::ServerResult { request_id, .. } if request_id == "r3"));
    client.join();
}

#[test]
fn exchanges_release_checks_updates_and_launch_defaults() {
    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    let mut conn = accept(&conns);
    until(&events, |e| (*e == Event::Connected).then_some(()));
    for (command, expected) in [
        (ClientToHub::LatestCheck, json!({"type":"latest.check"})),
        (
            ClientToHub::HubUpdate {
                request_id: "hub".into(),
                version: "1.2.0".into(),
            },
            json!({"type":"hub.update","requestId":"hub","version":"1.2.0"}),
        ),
        (
            ClientToHub::DaemonUpdate {
                request_id: "daemon".into(),
                machine: "m1".into(),
                version: "1.3.0".into(),
            },
            json!({"type":"daemon.update","requestId":"daemon","machine":"m1","version":"1.3.0"}),
        ),
        (
            ClientToHub::DefaultAgentSet {
                request_id: "agent".into(),
                agent: "codex".into(),
            },
            json!({"type":"defaultAgent.set","requestId":"agent","agent":"codex"}),
        ),
        (
            ClientToHub::DefaultEffortSet {
                request_id: "effort".into(),
                effort: Some("high".into()),
            },
            json!({"type":"defaultEffort.set","requestId":"effort","effort":"high"}),
        ),
        (
            ClientToHub::DefaultModelSet {
                request_id: "model".into(),
                model: None,
            },
            json!({"type":"defaultModel.set","requestId":"model"}),
        ),
    ] {
        client.send(&command).unwrap();
        assert_eq!(json_of(&conn.text()), expected);
    }
    conn.send(r#"{"type":"latest","latest":{"hub":"1.2.0","daemon":"1.3.0","checkedAt":1000}}"#);
    conn.send(r#"{"type":"server","server":{"version":"1.2.0","defaultAgent":"codex","defaultEffort":"high"}}"#);
    for id in ["hub", "agent", "effort", "model"] {
        conn.send(&json!({"type":"server.result","requestId":id,"result":{"ok":true}}).to_string());
    }
    conn.send(r#"{"type":"command.result","requestId":"daemon","machine":"m1","result":{"ok":true}}"#);

    assert!(matches!(message(&events), HubToClient::Latest { latest } if latest.daemon.as_deref() == Some("1.3.0")));
    assert!(matches!(message(&events), HubToClient::Server { server }
        if server.default_agent.as_deref() == Some("codex") && server.default_effort.as_deref() == Some("high")
        && server.default_model.is_none()));
    for id in ["hub", "agent", "effort", "model"] {
        assert!(
            matches!(message(&events), HubToClient::ServerResult { request_id, result } if request_id == id && result.ok)
        );
    }
    let (id, result) = result_of(&events);
    assert_eq!(id, "daemon");
    assert!(result.ok);
    client.join();
}

#[test]
fn exchanges_the_plugin_commands_and_what_they_change() {
    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    let mut conn = accept(&conns);
    until(&events, |e| (*e == Event::Connected).then_some(()));
    for (command, expected) in [
        (
            ClientToHub::PluginCatalogGet { refresh: true },
            json!({"type":"plugin.catalog.get","refresh":true}),
        ),
        (
            ClientToHub::PluginInstall {
                request_id: "install".into(),
                plugin: "github".into(),
            },
            json!({"type":"plugin.install","requestId":"install","plugin":"github"}),
        ),
        (
            ClientToHub::PluginEnable {
                request_id: "enable".into(),
                plugin: "github".into(),
                enabled: false,
            },
            json!({"type":"plugin.enable","requestId":"enable","plugin":"github","enabled":false}),
        ),
    ] {
        client.send(&command).unwrap();
        assert_eq!(json_of(&conn.text()), expected);
    }
    conn.send(r#"{"type":"plugin.catalog","catalog":{"repo":"r","checkedAt":1,"plugins":[]}}"#);
    conn.send(r#"{"type":"plugins","plugins":[{"id":"github","manifest":{"name":"GitHub"},"enabled":false}]}"#);
    conn.send(r#"{"type":"plugin.result","requestId":"install","result":{"ok":false,"error":"取れません"}}"#);

    assert!(matches!(message(&events), HubToClient::PluginCatalog { catalog } if catalog.repo == "r"));
    assert!(matches!(message(&events), HubToClient::Plugins { plugins }
        if plugins.len() == 1 && !plugins[0].enabled));
    assert!(
        matches!(message(&events), HubToClient::PluginResult { request_id, result }
        if request_id == "install" && !result.ok && result.error.as_deref() == Some("取れません"))
    );
    client.join();
}

#[test]
fn exchanges_graph_directory_file_and_write_messages() {
    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    let mut conn = accept(&conns);
    until(&events, |e| (*e == Event::Connected).then_some(()));
    let requests = [
        (
            ClientToHub::GitGraphGet {
                machine: "m1".into(),
                session_id: "s1".into(),
                repo: Some("app".into()),
            },
            json!({"type":"git.graph.get","machine":"m1","sessionId":"s1","repo":"app"}),
        ),
        (
            ClientToHub::DirGet {
                machine: "m1".into(),
                session_id: "s1".into(),
                path: "".into(),
            },
            json!({"type":"dir.get","machine":"m1","sessionId":"s1","path":""}),
        ),
        (
            ClientToHub::FileGet {
                machine: "m1".into(),
                session_id: "s1".into(),
                path: "README.md".into(),
                encoding: None,
            },
            json!({"type":"file.get","machine":"m1","sessionId":"s1","path":"README.md"}),
        ),
        (
            ClientToHub::FileWrite {
                request_id: "r1".into(),
                machine: "m1".into(),
                session_id: "s1".into(),
                path: "README.md".into(),
                content: "# title\n".into(),
                base_hash: Some("old".into()),
                create: None,
            },
            json!({"type":"file.write","requestId":"r1","machine":"m1","sessionId":"s1","path":"README.md",
                "content":"# title\n","baseHash":"old"}),
        ),
    ];
    for (request, expected) in requests {
        client.send(&request).unwrap();
        assert_eq!(json_of(&conn.text()), expected);
    }
    conn.send(
        r#"{"type":"git.graph","machine":"m1","sessionId":"s1","repo":"app","graph":{
        "root":"/work/app","head":"main","branches":[],"commits":[],"truncated":false}}"#,
    );
    conn.send(
        r#"{"type":"dir","machine":"m1","sessionId":"s1","path":"","dir":{"path":"","entries":[],"truncated":false}}"#,
    );
    conn.send(
        r#"{"type":"file","machine":"m1","sessionId":"s1","path":"README.md","file":{"path":"README.md",
        "size":0,"mtime":1001,"hash":"old","text":"","writable":true}}"#,
    );
    conn.send(r#"{"type":"command.result","machine":"m1","requestId":"r1","result":{"ok":false,"conflict":true}}"#);
    assert!(
        matches!(message(&events), HubToClient::GitGraph { repo: Some(repo), graph: Some(graph), .. }
        if repo == "app" && graph.head.as_deref() == Some("main"))
    );
    assert!(matches!(message(&events), HubToClient::Dir { path, dir: Some(dir), .. }
        if path.is_empty() && dir.entries.is_empty()));
    assert!(
        matches!(message(&events), HubToClient::File { path, file: Some(file), .. }
        if path == "README.md" && file.hash.as_deref() == Some("old") && file.writable)
    );
    let (id, result) = result_of(&events);
    assert_eq!(id, "r1");
    assert!(result.conflict && result.written.is_none());

    client
        .send(&ClientToHub::FileWrite {
            request_id: "r2".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
            path: "README.md".into(),
            content: "# title\n".into(),
            base_hash: None,
            create: None,
        })
        .unwrap();
    assert_eq!(
        json_of(&conn.text()),
        json!({"type":"file.write","requestId":"r2","machine":"m1","sessionId":"s1","path":"README.md","content":"# title\n"})
    );
    conn.send(
        r#"{"type":"command.result","machine":"m1","requestId":"r2","result":{"ok":true,
        "written":{"hash":"new","size":8,"mtime":1002}}}"#,
    );
    let (id, result) = result_of(&events);
    assert_eq!(id, "r2");
    assert!(result.ok && !result.conflict);
    assert_eq!(result.written.unwrap().hash, "new");
    client.join();
}

#[test]
fn terminal_round_trip_carries_input_size_exit_and_the_reattached_screen() {
    use gasho_gpui_core::terminal::{Size, Status, Terminal};

    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    let mut conn = accept(&conns);
    until(&events, |e| matches!(e, Event::Connected).then_some(()));

    let mut terminal = Terminal::default();
    assert!(terminal.resize(Size::new(48, 12)).is_none());
    let open = terminal.open("open-1".into(), "gpui-terminal-test".into(), "m1".into(), "s1".into());
    client.send(&open).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&conn.text()).unwrap(),
        json!({
            "type": "terminal.open", "requestId": "open-1", "plugin": "gpui-terminal-test",
            "machine": "m1", "sessionId": "s1", "cols": 48, "rows": 12
        })
    );

    assert!(terminal.resize(Size::new(56, 14)).is_none());
    conn.send(r#"{"type":"terminal.opened","requestId":"other","machine":"m1","terminal":"other"}"#);
    assert!(terminal.receive(message(&events)).is_empty());
    assert!(terminal.pending("open-1"));
    conn.send(r#"{"type":"terminal.opened","requestId":"open-1","machine":"m1","terminal":"t1"}"#);
    let [resize] = terminal.receive(message(&events)).try_into().unwrap();
    client.send(&resize).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&conn.text()).unwrap(),
        json!({"type":"terminal.resize", "terminal":"t1", "cols":56, "rows":14})
    );

    let [input] = terminal.type_keys("stty size\r").try_into().unwrap();
    client.send(&input).unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&conn.text()).unwrap(),
        json!({"type":"terminal.input", "terminal":"t1", "data":"stty size\r"})
    );
    conn.send(r#"{"type":"terminal.output","terminal":"t1","data":"stale screen"}"#);
    terminal.receive(message(&events));
    assert_eq!(terminal.screen().contents(), "stale screen");

    conn.send(r#"{"type":"terminal.exit","terminal":"t1","error":"working server が切断されました"}"#);
    terminal.receive(message(&events));
    assert!(matches!(&terminal.status, Status::Exited(reason) if reason.contains("切断")));
    assert!(terminal.type_keys("pwd\r").is_empty());

    client
        .send(&terminal.open("open-2".into(), "gpui-terminal-test".into(), "m1".into(), "s1".into()))
        .unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&conn.text()).unwrap()["requestId"],
        "open-2"
    );
    conn.send(r#"{"type":"terminal.opened","requestId":"open-2","machine":"m1","terminal":"t2"}"#);
    terminal.receive(message(&events));
    conn.send(r#"{"type":"terminal.output","terminal":"t2","data":"\u001b[32m14 56\u001b[0m\r\n$ ","reset":true}"#);
    terminal.receive(message(&events));
    conn.send(r#"{"type":"terminal.output","terminal":"t1","data":"late data","reset":true}"#);
    terminal.receive(message(&events));
    assert_eq!(terminal.screen().contents(), "14 56\n$ ");
    assert_eq!(terminal.screen().cell(0, 0).unwrap().fgcolor(), vt100::Color::Idx(2));

    for command in [
        ClientToHub::TerminalEnd { terminal: "t2".into() },
        ClientToHub::TerminalClose { terminal: "t2".into() },
    ] {
        client.send(&command).unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(&conn.text()).unwrap(),
            serde_json::to_value(command).unwrap()
        );
    }
    client.join();
}
