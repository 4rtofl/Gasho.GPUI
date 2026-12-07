mod common;

use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use common::{Reply, Server};
use gasho_gpui::config::Device;
use gasho_gpui::state::{ClientToHub, CommandResult, HubToClient, Machines, PermissionDecision, SessionStatus};
use gasho_gpui::ws::{Client, Event, Options};
use serde_json::{Value, json};
use tungstenite::handshake::server::{Request, Response};
use tungstenite::protocol::CloseFrame;
use tungstenite::protocol::frame::coding::CloseCode;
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
            let mut headers = vec![];
            let socket = tungstenite::accept_hdr(stream, |request: &Request, response: Response| {
                path = request.uri().path().to_owned();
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
    assert_eq!(conn.header("cookie"), Some("gasho_device=dev1.tok1"));
    assert_eq!(conn.header("origin"), None);
    assert_eq!(events.recv_timeout(WAIT).unwrap(), Event::Connected);

    let mut machines = Machines::default();
    conn.send(SNAPSHOT);
    machines.apply(&message(&events));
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
        machines.apply(&m);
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
    assert_eq!(hub.routes(), vec!["GET /ws/client"]);
}

#[test]
fn reconnects_after_another_close_and_takes_the_new_snapshot() {
    let (url, conns) = hub();
    let (client, events) = start(&url, options());
    let mut first = accept(&conns);
    first.send(SNAPSHOT);
    let mut machines = Machines::default();
    machines.apply(&message(&events));
    first.close(1001);
    until(&events, |e| matches!(e, Event::Reconnecting { .. }).then_some(()));
    let mut second = accept(&conns);
    until(&events, |e| (*e == Event::Connected).then_some(()));
    second.send(r#"{"type":"snapshot","machines":[{"id":"m9","name":"new","connected":true}]}"#);
    machines.apply(&message(&events));
    assert_eq!(machines.list.len(), 1);
    assert_eq!(machines.list[0].id, "m9");
    client.join();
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
    // 20, 40, 80 and 160 ms: the wait doubles, as no snapshot came.
    assert!(gaps[3] >= Duration::from_millis(150), "{gaps:?}");
    assert!(gaps[3] > gaps[0] * 3, "{gaps:?}");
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
    // The wait is 160 ms now; a snapshot on the next connection brings it back to 20 ms.
    let mut conn = accept(&conns);
    conn.send(r#"{"type":"snapshot","machines":[]}"#);
    message(&events);
    let cut = Instant::now();
    conn.close(1001);
    let next = accept(&conns);
    assert!(next.at - cut < Duration::from_millis(120), "{:?}", next.at - cut);
    client.join();
}

fn input(request_id: &str, text: &str) -> ClientToHub {
    ClientToHub::SessionInput {
        request_id: request_id.into(),
        machine: "m1".into(),
        session_id: "s1".into(),
        text: text.into(),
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
                queued: false,
            },
        }
    );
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

#[test]
fn a_command_queued_on_a_lost_connection_is_not_sent_on_the_next() {
    let (url, conns) = hub();
    // The connection is lost at the first read timeout after a ping, without sending what is queued meanwhile.
    let lost = Options {
        heartbeat: Duration::from_millis(10),
        pong_timeout: Duration::from_millis(50),
        poll: Duration::from_millis(400),
        ..options()
    };
    let (client, events) = start(&url, lost);
    let mut first = accept(&conns);
    first.send(r#"{"type":"snapshot","machines":[],"heartbeat":true}"#);
    assert_eq!(first.text(), r#"{"type":"ping"}"#);
    thread::sleep(Duration::from_millis(100));
    client.send(&input("stale", "old")).unwrap();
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
