// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the screen and the log tell of the messages of gasho-hub this app cannot read, from `/ws/client` on
//! (4rtofl/Gasho.Epic#1247).
//!
//! None is a `#[gpui::test]`: a snapshot has the app icon's badge connect to D-Bus on a thread of its own, which that one
//! takes for a test that is not deterministic.

use std::net::TcpListener;
use std::process::Command;
use std::sync::mpsc;
use std::time::Duration;

use gasho_gpui::config::Device;
use gasho_gpui::hub::ProtocolMismatch;
use gasho_gpui::ws;
use gpui::{AppContext as _, Entity, TestAppContext, VisualTestContext, px, size};
use tungstenite::Message;

use super::parts::window_for_test;
use super::tests::root_for_test;
use super::{Live, Root, Route, Screen};

const READABLE: &str = r#"{"type":"snapshot","machines":[{"id":"m1","name":"box","connected":true}],
    "plugins":[{"id":"just-chat","enabled":true,"manifest":{"api":"1.30"},"daemon":{"m1":{"state":"running"}}}]}"#;
/// The name is not a text.
const UNREADABLE: &str = r#"{"type":"snapshot","machines":[{"id":"m1","name":{"ja":"box"},"connected":true}]}"#;

/// What the screen is told of a connection on which gasho-hub sends `messages`, then closes it: its loss last.
fn told(messages: &[&str]) -> Vec<ws::Event> {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let messages: Vec<_> = messages.iter().map(|text| Message::text(*text)).collect();
    std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        let mut socket = tungstenite::accept(stream).unwrap();
        for message in messages {
            socket.send(message).unwrap();
        }
        socket.close(None).unwrap();
        // Until the app answers the close, so that it reads all of it before the socket goes.
        while socket.read().is_ok() {}
    });
    let device = Device {
        device_id: "dev".into(),
        token: "tok".into(),
        name: "test".into(),
    };
    let (tx, rx) = mpsc::channel();
    let _client = ws::Client::start(&url, &device, ws::Options::default(), move |event| {
        tx.send(event).ok();
    })
    .unwrap();
    let mut events = vec![];
    loop {
        events.push(rx.recv_timeout(Duration::from_secs(5)).expect("the connection ends"));
        if matches!(events.last(), Some(ws::Event::Reconnecting { .. })) {
            return events;
        }
    }
}

fn live(root: &mut Root) -> &mut Live {
    let Screen::Connected(live) = &mut root.screen else {
        unreachable!("the tests' window is connected")
    };
    live
}

/// A window `width` wide on the home, all of it in view, which no list has come to yet.
fn window(app: &mut TestAppContext, width: f32) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("", "", cx);
        let live = live(&mut root);
        live.route = Route::Home;
        live.detail = None;
        root
    });
    cx.simulate_resize(size(px(width), px(3000.)));
    take(&root, cx, vec![]);
    (root, cx)
}

fn take(root: &Entity<Root>, cx: &mut VisualTestContext, events: Vec<ws::Event>) {
    root.update(cx, |root, cx| {
        root.ws_events(events, cx);
        cx.notify();
    });
    cx.run_until_parked();
}

/// Which of `parts` are drawn.
fn drawn<const N: usize>(cx: &mut VisualTestContext, parts: [&'static str; N]) -> [bool; N] {
    parts.map(|part| cx.debug_bounds(part).is_some())
}

/// The places of the home that would wait for the list, or say that there is no working server.
const HOME: [&str; 3] = ["home-sessions-unread", "home-machines-unread", "home-memory-unread"];

#[test]
fn a_first_list_that_cannot_be_read_is_told_in_place_of_waiting_for_it() {
    for width in [1400., 600.] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, width);
        assert_eq!(drawn(cx, ["list-unread"]), [false], "none has come yet");
        assert_eq!(drawn(cx, HOME), [false; 3]);
        let header = cx.debug_bounds("home-header").expect("the home is drawn").size;

        let mut events = told(&[UNREADABLE]);
        let lost = events.split_off(events.len() - 1);
        take(&root, cx, events);
        assert_eq!(drawn(cx, ["list-unread", "list-unread-action"]), [true; 2], "{width}");
        assert_eq!(drawn(cx, HOME), [true; 3], "{width}");
        assert_eq!(cx.debug_bounds("home-header").unwrap().size, header, "{width}");

        take(&root, cx, lost);
        assert_eq!(drawn(cx, ["list-unread"]), [false], "the next connection is waited for");
        assert_eq!(drawn(cx, HOME), [false; 3]);
    }
}

#[test]
fn the_list_read_before_stays_below_what_tells_that_the_next_could_not_be() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, 1400.);
    take(&root, cx, told(&[READABLE]));
    let mut events = told(&[UNREADABLE]);
    events.pop();
    take(&root, cx, events);
    assert_eq!(drawn(cx, ["list-unread", "list-unread-action"]), [true; 2]);
    assert_eq!(drawn(cx, HOME), [false; 3]);
    let names = root.update(cx, |root, _| {
        let machines = &live(root).machines.list;
        machines.iter().map(|m| m.name.clone()).collect::<Vec<_>>()
    });
    assert_eq!(names, ["box"]);
}

#[test]
fn it_is_told_until_a_list_can_be_read_or_the_connection_ends() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, 1400.);
    let band = |cx: &mut VisualTestContext| drawn(cx, ["list-unread"])[0];

    // Connecting, connected, and the first message.
    let mut events = told(&[UNREADABLE, READABLE]);
    events.pop();
    let next = events.split_off(3);
    take(&root, cx, events);
    assert!(band(cx));
    take(&root, cx, next);
    assert!(!band(cx), "on the same connection");

    let mut events = told(&[UNREADABLE]);
    let lost = events.split_off(3);
    take(&root, cx, events);
    assert!(band(cx));
    take(&root, cx, lost);
    assert!(!band(cx), "with the connection");
    let mut events = told(&[READABLE]);
    events.pop();
    take(&root, cx, events);
    assert!(!band(cx), "on the next connection");
}

#[test]
fn no_band_tells_of_a_message_that_is_not_the_list() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, 1400.);
    // A type this app does not know, and one it knows without its field.
    let mut events = told(&[r#"{"type":"future.message"}"#, r#"{"type":"machine.removed"}"#]);
    events.pop();
    take(&root, cx, events);
    assert_eq!(drawn(cx, ["list-unread"]), [false]);
    assert_eq!(drawn(cx, HOME), [false; 3]);
}

#[test]
fn beside_the_band_of_another_protocol_what_to_update_is_left_to_it() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, 1400.);
    root.update(cx, |root, _| live(root).protocol = Some(ProtocolMismatch::HubTooNew(2)));
    let mut events = told(&[UNREADABLE]);
    events.pop();
    take(&root, cx, events);
    assert_eq!(
        drawn(cx, ["protocol", "protocol-action", "list-unread", "list-unread-action"]),
        [true, true, true, false]
    );
    let [protocol, list] = ["protocol", "list-unread"].map(|band| cx.debug_bounds(band).unwrap());
    assert!(protocol.bottom() <= list.top());
}

#[cfg(feature = "just-chat")]
#[test]
fn just_chat_does_not_say_that_it_waits_for_a_connection_that_is_there() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, 1400.);
    take(&root, cx, told(&[READABLE]));
    root.update(cx, |root, _| live(root).route = Route::JustChat);
    take(&root, cx, vec![]);
    assert_eq!(drawn(cx, ["chat-list-unread"]), [false]);
    let mut events = told(&[UNREADABLE]);
    events.pop();
    take(&root, cx, events);
    assert_eq!(drawn(cx, ["chat-list-unread"]), [true]);
}

/// Set for the run of the test below that writes the log, which the test reads from outside.
const WRITES: &str = "GASHO_TEST_WRITES_UNREADABLE";
/// Stand for what a person said in a conversation, and for a token.
const SAID: &str = "鍵は「invalid type: map, expected ひみつ」です";
const TOKEN: &str = "tok_`5ecret`, expected \"5ecret\"";

#[test]
fn what_cannot_be_read_is_logged_once_on_each_connection_without_what_it_holds() {
    if std::env::var_os(WRITES).is_some() {
        let quoted = |text: &str| serde_json::to_string(text).unwrap();
        let (said, token) = (quoted(SAID), quoted(TOKEN));
        let messages = [
            UNREADABLE.to_owned(),
            UNREADABLE.to_owned(),
            // A text for a number, twice with another text.
            format!(r#"{{"type":"machine.sessions","machine":"m1","seq":{said}}}"#),
            format!(r#"{{"type":"machine.sessions","machine":"m1","seq":{token}}}"#),
            // A variant this app does not know.
            format!(
                r#"{{"type":"command.result","requestId":"r1","machine":"m1","result":{{"ok":true,"githubRefs":[
                    {{"owner":"o","repo":"r","number":1,"item":{{"kind":{token}}}}}]}}}}"#
            ),
            // The key of a map, and its value.
            format!(r#"{{"type":"snapshot","machines":[],"memory":{{{said}:{token}}}}}"#),
            // Types that are not this app's.
            format!(r#"{{"type":"pong","type":{token}}}"#),
            format!(r#"{{"text":{said}}}"#),
            format!(r#"{{"type":"machine.removed","id":{said}"#),
            // Not one of them: a newer gasho-hub's, which is skipped.
            format!(r#"{{"type":"future.message","text":{said}}}"#),
        ];
        let messages: Vec<&str> = messages.iter().map(String::as_str).collect();
        let app = &mut TestAppContext::single();
        let root = app.new(|cx| root_for_test("m1", "s1", cx));
        for _ in 0..2 {
            root.update(app, |root, cx| root.ws_events(told(&messages), cx));
        }
        return;
    }
    let run = Command::new(std::env::current_exe().unwrap())
        .args([
            "ui::unreadable_tests::what_cannot_be_read_is_logged_once_on_each_connection_without_what_it_holds",
            "--exact",
            "--nocapture",
        ])
        .env(WRITES, "1")
        .output()
        .unwrap();
    let log = String::from_utf8(run.stderr).unwrap();
    assert!(run.status.success(), "{log}");
    let lines: Vec<&str> = log.lines().filter(|line| line.contains("読めませんでした")).collect();
    let connection = [
        "（snapshot）: invalid type: map, expected a string",
        "（machine.sessions）: invalid type: string, expected u64",
        "（command.result）: unknown variant, expected `issue` or `pr`",
        "（snapshot）: invalid type: string, expected struct MachineMemory",
        "（type は不明）: duplicate field `type`",
        "（type は不明）: missing field `type`",
        "（type は不明）: JSON として読めません",
    ]
    .map(|line| format!("Gasho サーバーからのメッセージを読めませんでした{line}"));
    assert_eq!(lines, [&connection[..], &connection[..]].concat());
    for held in ["ひみつ", "5ecret", "future"] {
        assert!(!log.contains(held), "{held} in {log}");
    }
}
