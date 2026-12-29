// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the screen does from the check of the saved registration to the logout, with a gasho-hub that answers
//! (4rtofl/Gasho.Epic#2029). The tries at a server that is down are in [`super::reconnect`], and what is kept of what
//! was written in [`super::registered_again`].

use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use gasho_gpui::auth_session::accept;
use gasho_gpui::config;
use gasho_gpui::connection_controller::{RETRY_EVERY, Step};
use gasho_gpui::hub::Error;
use gasho_gpui::ws;
use gpui::{Entity, EntityInputHandler, SharedString, TestAppContext, VisualTestContext};
use tungstenite::protocol::CloseFrame;
use tungstenite::{Message, WebSocket};

use super::connection::Connection;
use super::devices::DeviceDialog;
use super::dialogs::Dialog;
use super::parts::{run_until, window_for_test};
use super::reconnect::tests::{advance, answers, end, started, tried};
use super::test_hub::{Reply, Request, Server, closed_url, temp_dir};
use super::tests::root_for_test;
use super::{Link, NAME, Root, Screen, URL, auth};

type Socket = WebSocket<TcpStream>;

const WAIT: Duration = Duration::from_secs(5);

fn me() -> Reply {
    Reply::json(200, r#"{"id":"dev","name":"test"}"#)
}

fn not_registered() -> Reply {
    Reply::json(401, r#"{"error":"this browser is not registered"}"#)
}

fn busy() -> Reply {
    Reply::json(500, r#"{"error":"busy"}"#)
}

/// A Gasho server that knows the device saved, and registers another one.
fn hub(request: &Request) -> Reply {
    match request.path.as_str() {
        "/api/pair" => Reply::json(201, r#"{"deviceId":"dev2","name":"desk"}"#)
            .header("set-cookie", "gasho_device=dev2.tok2; Path=/"),
        "/api/logout" => Reply::json(200, r#"{"ok":true}"#),
        _ => answers(request),
    }
}

/// The Gasho server at `url`, which holds back who the device is: what tells that it was asked, and what it is to answer.
fn held_back(url: &str) -> (Server, Receiver<()>, Sender<Reply>) {
    let (asks, asked) = mpsc::channel();
    let (answer, answer_rx) = mpsc::channel();
    let server = Server::start_at(url, move |request| match request.path.as_str() {
        "/api/me" => {
            asks.send(()).ok();
            answer_rx.recv().unwrap_or_else(|_| busy())
        }
        _ => answers(request),
    });
    (server, asked, answer)
}

fn until_asked(asked: &Receiver<()>, cx: &mut VisualTestContext) {
    run_until(cx, |_| asked.try_recv().is_ok());
}

/// Gives what nothing waits for the time to come.
fn quiet(cx: &mut VisualTestContext) {
    for _ in 0..20 {
        cx.run_until_parked();
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// The server the device is signed in at.
fn signed_in(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<String> {
    root.read_with(cx, |root, _| {
        let server = root.connection.connected().map(|connected| connected.server.clone());
        assert_eq!(matches!(root.screen, Screen::Connected(_)), server.is_some());
        server
    })
}

fn message(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<SharedString> {
    root.read_with(cx, |root, _| root.message.clone())
}

fn url_written(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
    root.read_with(cx, |root, cx| root.value(URL, cx))
}

fn write_url(root: &Entity<Root>, url: &str, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| root.set_value(URL, url, cx));
}

/// Whether the screen is the one to register at, and no one is signed in.
fn to_register(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    signed_in(root, cx).is_none() && root.read_with(cx, |root, _| matches!(root.screen, Screen::Pair))
}

fn to_retry(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    signed_in(root, cx).is_none() && root.read_with(cx, |root, _| matches!(root.screen, Screen::Retry))
}

fn online(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    root.read_with(
        cx,
        |root, _| matches!(&root.screen, Screen::Connected(live) if matches!(live.link, Link::Online)),
    )
}

/// The app started with no registration saved.
fn unregistered(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext, PathBuf) {
    app.executor().allow_parking();
    let dir = temp_dir("unregistered");
    let path = dir.join("gpui.json");
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        root.path = Ok(path);
        root
    });
    root.update(cx, |root, cx| root.connect(cx));
    tried(&root, cx);
    (root, cx, dir)
}

/// 「登録する」 pressed on the registration screen, with a code and a name for the server at `url`.
fn register(root: &Entity<Root>, url: &str, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        root.update(cx, |root, cx| {
            root.set_value(URL, url, cx);
            root.set_value(NAME, "desk", cx);
            let code = auth::code_input(window, cx);
            code.update(cx, |code, cx| code.set_value("ABCDEF23", cx));
            root.code = Some(code);
            root.pair(cx);
        })
    });
    tried(root, cx);
}

/// The app started and connected to a hub that answers as `handler`: the connection it opened, and the next ones.
fn connected<'a>(
    app: &'a mut TestAppContext,
    handler: impl Fn(&Request) -> Reply + Send + 'static,
) -> (
    Entity<Root>,
    &'a mut VisualTestContext,
    PathBuf,
    Socket,
    Receiver<Socket>,
) {
    let (server, sockets) = Server::start_hub(handler);
    let (root, cx, dir) = started(app, &server.url);
    let socket = sockets.recv_timeout(WAIT).unwrap();
    run_until(cx, |cx| online(&root, cx));
    (root, cx, dir, socket, sockets)
}

fn saved(dir: &Path) -> config::Config {
    config::load(&dir.join("gpui.json"))
        .unwrap()
        .expect("a config is saved")
}

#[gpui::test]
fn a_device_never_registered_is_to_register_with_nothing_said(app: &mut TestAppContext) {
    let (root, cx, dir) = unregistered(app);
    assert!(to_register(&root, cx));
    assert_eq!(message(&root, cx), None);
    // Nor is anything tried as the window is come back to, or later.
    root.update(cx, |root, cx| root.window_activation_changed(true, cx));
    advance(&root, cx, RETRY_EVERY);
    assert!(to_register(&root, cx));
    end(&root, cx, dir);
}

#[gpui::test]
fn a_registration_refused_as_the_app_starts_is_to_register_and_says_why(app: &mut TestAppContext) {
    let server = Server::start(|request| match request.path.as_str() {
        "/api/me" => not_registered(),
        _ => answers(request),
    });
    let (root, cx, dir) = started(app, &server.url);
    assert!(to_register(&root, cx));
    assert_eq!(message(&root, cx), Some(Error::Unauthorized.to_string().into()));
    end(&root, cx, dir);
}

#[gpui::test]
fn a_registration_refused_as_the_server_is_tried_again_ends_the_tries(app: &mut TestAppContext) {
    let url = closed_url();
    let (root, cx, dir) = started(app, &url);
    assert_eq!(message(&root, cx), None, "the heading says that nothing answers");
    let server = Server::start_at(&url, |request| match request.path.as_str() {
        "/api/me" => not_registered(),
        _ => answers(request),
    });
    advance(&root, cx, RETRY_EVERY);
    assert!(to_register(&root, cx));
    assert_eq!(message(&root, cx), Some(Error::Unauthorized.to_string().into()));
    let asked = server.routes().len();
    advance(&root, cx, RETRY_EVERY);
    quiet(cx);
    assert_eq!(server.routes().len(), asked);
    end(&root, cx, dir);
}

#[gpui::test]
fn a_server_that_cannot_say_who_the_device_is_says_why_and_is_tried_again(app: &mut TestAppContext) {
    let mended = Arc::new(Mutex::new(false));
    let server = Server::start({
        let mended = mended.clone();
        move |request| match request.path.as_str() {
            "/api/me" if !*mended.lock().unwrap() => busy(),
            _ => answers(request),
        }
    });
    let (root, cx, dir) = started(app, &server.url);
    for _ in 0..2 {
        assert!(to_retry(&root, cx));
        assert!(message(&root, cx).is_some_and(|said| said.contains("busy")));
        advance(&root, cx, RETRY_EVERY);
    }
    *mended.lock().unwrap() = true;
    advance(&root, cx, RETRY_EVERY);
    assert_eq!(signed_in(&root, cx), Some(server.url.clone()));
    assert_eq!(message(&root, cx), None);
    end(&root, cx, dir);
}

#[gpui::test]
fn a_server_asked_for_shows_as_being_connected_to_and_is_the_one_tried_from_then_on(app: &mut TestAppContext) {
    let saved_at = closed_url();
    let (root, cx, dir) = started(app, &saved_at);
    let other = closed_url();
    write_url(&root, &other, cx);
    root.update(cx, |root, cx| root.retry(cx));
    assert!(root.read_with(cx, |root, _| matches!(root.screen, Screen::Connecting)));
    // Asked for once: neither again, nor registering in its place, nor the window come back to.
    root.update(cx, |root, cx| {
        root.retry(cx);
        root.back_to_pair(cx);
        root.window_activation_changed(true, cx);
        assert!(matches!(root.screen, Screen::Connecting));
    });
    tried(&root, cx);
    assert!(to_retry(&root, cx));

    let first = Server::start_at(&saved_at, answers);
    let (hub_there, asked, answer) = held_back(&other);
    cx.executor().advance_clock(RETRY_EVERY);
    until_asked(&asked, cx);
    answer.send(me()).unwrap();
    tried(&root, cx);
    assert_eq!(signed_in(&root, cx), Some(other.clone()));
    assert_eq!(saved(&dir).server, other, "kept in place of the one before");
    assert_eq!(first.routes().len(), 0);
    assert!(hub_there.routes().len() >= 2);
    end(&root, cx, dir);
}

// 完了の条件 2.
#[gpui::test]
fn what_a_try_brings_once_the_url_was_changed_is_dropped(app: &mut TestAppContext) {
    for late in [me(), not_registered()] {
        let url = closed_url();
        let (root, cx, dir) = started(app, &url);
        let (_server, asked, answer) = held_back(&url);
        cx.executor().advance_clock(RETRY_EVERY);
        until_asked(&asked, cx);
        write_url(&root, "http://elsewhere", cx);
        answer.send(late).unwrap();
        tried(&root, cx);
        assert!(to_retry(&root, cx));
        assert_eq!(url_written(&root, cx), "http://elsewhere");
        assert_eq!(message(&root, cx), None);
        end(&root, cx, dir);
    }
}

// 完了の条件 2.
#[gpui::test]
fn what_a_try_brings_once_registering_was_chosen_instead_is_dropped(app: &mut TestAppContext) {
    for late in [me(), not_registered(), busy()] {
        let url = closed_url();
        let (root, cx, dir) = started(app, &url);
        let (_server, asked, answer) = held_back(&url);
        cx.executor().advance_clock(RETRY_EVERY);
        until_asked(&asked, cx);
        root.update(cx, |root, cx| root.back_to_pair(cx));
        answer.send(late).ok();
        quiet(cx);
        assert!(to_register(&root, cx));
        assert_eq!(message(&root, cx), None);
        end(&root, cx, dir);
    }
}

// 完了の条件 2.
#[gpui::test]
fn a_401_of_the_server_before_leaves_the_sign_in_at_another_one(app: &mut TestAppContext) {
    for registers in [false, true] {
        let url = closed_url();
        let (root, cx, dir) = started(app, &url);
        let (_server, asked, answer) = held_back(&url);
        cx.executor().advance_clock(RETRY_EVERY);
        until_asked(&asked, cx);
        let (other, _sockets) = Server::start_hub(hub);
        if registers {
            root.update(cx, |root, cx| root.back_to_pair(cx));
            register(&root, &other.url, cx);
        } else {
            write_url(&root, &other.url, cx);
            root.update(cx, |root, cx| root.retry(cx));
            tried(&root, cx);
        }
        assert_eq!(
            signed_in(&root, cx).as_ref(),
            Some(&other.url),
            "registers: {registers}"
        );
        answer.send(not_registered()).ok();
        quiet(cx);
        assert_eq!(
            signed_in(&root, cx).as_ref(),
            Some(&other.url),
            "registers: {registers}"
        );
        assert_eq!(message(&root, cx), None);
        assert_eq!(saved(&dir).server, other.url);
        end(&root, cx, dir);
    }
}

#[gpui::test]
fn coming_back_to_the_window_while_a_url_is_written_tries_none(app: &mut TestAppContext) {
    let url = closed_url();
    let (root, cx, dir) = started(app, &url);
    let server = Server::start_at(&url, answers);
    write_url(&root, "http://", cx);
    root.update(cx, |root, cx| root.window_activation_changed(true, cx));
    quiet(cx);
    assert!(to_retry(&root, cx));
    assert_eq!(server.routes().len(), 0);
    write_url(&root, &url, cx);
    advance(&root, cx, RETRY_EVERY);
    assert_eq!(signed_in(&root, cx), Some(url));
    end(&root, cx, dir);
}

#[gpui::test]
fn nothing_is_tried_while_the_url_is_being_converted(app: &mut TestAppContext) {
    let url = closed_url();
    let (root, cx, dir) = started(app, &url);
    let server = Server::start_at(&url, answers);
    let field = root.read_with(cx, |root, _| root.inputs[URL].clone());
    // What is converted is as long as nothing, so that the field holds the URL tried all the while.
    cx.update(|window, cx| {
        field.update(cx, |field, cx| {
            field.replace_and_mark_text_in_range(None, " ", None, window, cx)
        })
    });
    assert_eq!(url_written(&root, cx), url);
    root.update(cx, |root, cx| root.retry(cx));
    assert!(to_retry(&root, cx));
    advance(&root, cx, RETRY_EVERY);
    assert!(to_retry(&root, cx));
    assert_eq!(server.routes().len(), 0);
    end(&root, cx, dir);
}

#[gpui::test]
fn a_device_registered_is_connected_with_its_code_gone(app: &mut TestAppContext) {
    let (server, sockets) = Server::start_hub(hub);
    let (root, cx, dir) = unregistered(app);
    register(&root, &format!("{}/", server.url), cx);
    let _socket = sockets.recv_timeout(WAIT).unwrap();
    run_until(cx, |cx| online(&root, cx));
    assert_eq!(signed_in(&root, cx).as_ref(), Some(&server.url));
    assert_eq!(url_written(&root, cx), server.url, "as it is kept");
    root.read_with(cx, |root, cx| {
        assert_eq!(root.code_value(cx), "");
        assert_eq!(root.message, None);
    });
    let device = saved(&dir).device.expect("the registration is saved");
    assert_eq!((&*device.device_id, &*device.token), ("dev2", "tok2"));
    end(&root, cx, dir);
}

#[gpui::test]
fn a_registration_refused_keeps_the_code_and_may_be_asked_for_again(app: &mut TestAppContext) {
    let refuses = Arc::new(Mutex::new(true));
    let (server, _sockets) = Server::start_hub({
        let refuses = refuses.clone();
        move |request| match request.path.as_str() {
            "/api/pair" if *refuses.lock().unwrap() => Reply::json(400, r#"{"error":"the code is wrong"}"#),
            _ => hub(request),
        }
    });
    let (root, cx, dir) = unregistered(app);
    register(&root, &server.url, cx);
    assert!(to_register(&root, cx));
    assert!(message(&root, cx).is_some());
    assert_eq!(root.read_with(cx, |root, cx| root.code_value(cx)), "ABCDEF23");

    *refuses.lock().unwrap() = false;
    root.update(cx, |root, cx| root.pair(cx));
    tried(&root, cx);
    assert_eq!(signed_in(&root, cx).as_ref(), Some(&server.url));
    end(&root, cx, dir);
}

fn link(root: &Entity<Root>, cx: &mut VisualTestContext) -> &'static str {
    root.read_with(cx, |root, _| match &root.screen {
        Screen::Connected(live) => match live.link {
            Link::Connecting => "connecting",
            Link::Online => "online",
            Link::Reconnecting => "reconnecting",
            Link::Stopped => "stopped",
        },
        _ => "none",
    })
}

// 完了の条件 1.
#[gpui::test]
fn what_was_asked_in_a_sign_in_that_ended_is_not_taken(app: &mut TestAppContext) {
    enum End {
        LogOut,
        LogOutFailed,
        Refused,
        Elsewhere,
    }
    for end_by in [End::LogOut, End::LogOutFailed, End::Refused, End::Elsewhere] {
        let fails = matches!(end_by, End::LogOutFailed);
        let (root, cx, dir, _socket, _sockets) = connected(app, move |request| match request.path.as_str() {
            "/api/logout" if fails => busy(),
            _ => hub(request),
        });
        let asked = root.read_with(cx, |root, _| {
            let session = root.connection.controller.session().expect("signed in");
            session.generation().stamp(())
        });
        let (other, _others) = Server::start_hub(hub);
        match end_by {
            End::LogOut | End::LogOutFailed => {
                root.update(cx, |root, cx| root.logout(false, cx));
                tried(&root, cx);
            }
            End::Refused => root.update(cx, |root, cx| root.ws_event(ws::Event::Unauthorized, cx)),
            End::Elsewhere => {
                root.update(cx, |root, cx| root.ws_event(ws::Event::Unauthorized, cx));
                register(&root, &other.url, cx);
                assert_eq!(signed_in(&root, cx).as_ref(), Some(&other.url));
            }
        }
        let taken = root.read_with(cx, |root, _| accept(root.connection.controller.session(), asked));
        assert_eq!(taken.is_some(), fails, "only the logout that failed leaves the sign-in");
        end(&root, cx, dir);
    }
}

// 完了の条件 2.
#[gpui::test]
fn what_a_connection_that_is_over_brings_changes_nothing(app: &mut TestAppContext) {
    let late = || {
        [
            ws::Event::Connecting,
            ws::Event::Reconnecting { error: "lost".into() },
            ws::Event::Unauthorized,
        ]
    };
    let (root, cx, dir, _socket, _sockets) = connected(app, hub);
    let before = root.read_with(cx, |root, _| root.connection.opened.expect("a connection is open"));
    root.update(cx, |root, cx| root.logout(false, cx));
    tried(&root, cx);
    root.update(cx, |root, cx| root.ws_events(before, late(), cx));
    assert!(to_register(&root, cx));
    assert_eq!(message(&root, cx), None);

    let (other, others) = Server::start_hub(hub);
    register(&root, &other.url, cx);
    let _socket = others.recv_timeout(WAIT).unwrap();
    run_until(cx, |cx| online(&root, cx));
    root.update(cx, |root, cx| root.ws_events(before, late(), cx));
    assert_eq!(signed_in(&root, cx).as_ref(), Some(&other.url));
    assert_eq!(link(&root, cx), "online");
    assert_eq!(message(&root, cx), None);
    end(&root, cx, dir);
}

// 完了の条件 2. Even were the task that waits for the answer not dropped.
#[gpui::test]
fn what_the_first_check_brings_late_changes_nothing(app: &mut TestAppContext) {
    let Step::Check(first) = Connection::start().1 else {
        unreachable!("it starts with the check")
    };
    let answers = || [Ok(None), Err(Error::Unauthorized), Err(Error::Unreachable)];
    let (root, cx, dir) = started(app, &closed_url());
    for late in answers() {
        root.update(cx, |root, cx| root.checked(first, late, cx));
        assert!(to_retry(&root, cx));
    }
    root.update(cx, |root, cx| root.back_to_pair(cx));
    for late in answers() {
        root.update(cx, |root, cx| root.checked(first, late, cx));
        assert!(to_register(&root, cx));
        assert_eq!(message(&root, cx), None);
    }
    let (other, _others) = Server::start_hub(hub);
    register(&root, &other.url, cx);
    for late in answers() {
        root.update(cx, |root, cx| root.checked(first, late, cx));
        assert_eq!(signed_in(&root, cx).as_ref(), Some(&other.url));
    }
    end(&root, cx, dir);
}

// 完了の条件 1.
#[gpui::test]
fn a_4401_ends_the_sign_in_and_says_why(app: &mut TestAppContext) {
    let (root, cx, dir, mut socket, sockets) = connected(app, hub);
    let refused = CloseFrame {
        code: 4401.into(),
        reason: "".into(),
    };
    socket.close(Some(refused)).unwrap();
    // What the app sent is read, or the close would be lost with it.
    while socket.read().is_ok() {}
    run_until(cx, |cx| to_register(&root, cx));
    assert_eq!(message(&root, cx), Some(Error::Unauthorized.to_string().into()));
    quiet(cx);
    assert!(sockets.try_recv().is_err(), "it does not connect again");
    end(&root, cx, dir);
}

/// Whether the app closes `socket`, as gasho-hub sees it.
fn closed(socket: &mut Socket) -> bool {
    socket.get_ref().set_read_timeout(Some(WAIT)).unwrap();
    loop {
        match socket.read() {
            Ok(Message::Close(_)) => return true,
            Ok(_) => {}
            Err(tungstenite::Error::Io(e)) => return e.kind() != std::io::ErrorKind::WouldBlock,
            Err(_) => return true,
        }
    }
}

/// [`hub`], which answers the logout with `reply` once it saw whether the connection put in the first was closed: that
/// is told by the second.
type Watched = (Arc<Mutex<Option<Socket>>>, Receiver<bool>);

fn watches_logout(
    reply: impl Fn() -> Reply + Send + 'static,
) -> (impl Fn(&Request) -> Reply + Send + 'static, Watched) {
    let open: Arc<Mutex<Option<Socket>>> = Arc::default();
    let (told, was_closed) = mpsc::channel();
    let handler = {
        let open = open.clone();
        move |request: &Request| match request.path.as_str() {
            "/api/logout" => {
                let socket = open.lock().unwrap().take();
                told.send(socket.is_some_and(|mut socket| closed(&mut socket))).ok();
                reply()
            }
            _ => hub(request),
        }
    };
    (handler, (open, was_closed))
}

// 完了の条件 1. Else gasho-hub could take the logout first, and cut the connection with 4401.
#[gpui::test]
fn signing_out_closes_the_connection_before_the_registration_is_revoked(app: &mut TestAppContext) {
    // One gasho-hub no longer knows is signed out as well.
    for reply in [|| Reply::json(200, r#"{"ok":true}"#), not_registered] {
        let (handler, (open, was_closed)) = watches_logout(reply);
        let (root, cx, dir, socket, _sockets) = connected(app, handler);
        let server = signed_in(&root, cx).unwrap();
        *open.lock().unwrap() = Some(socket);
        root.update(cx, |root, cx| {
            root.logout(false, cx);
            assert!(
                matches!(&root.screen, Screen::Connected(live) if matches!(live.link, Link::Stopped)),
                "the screen stays until gasho-hub answers"
            );
            // The window come back to opens no connection.
            root.window_activation_changed(true, cx);
        });
        tried(&root, cx);
        assert!(was_closed.recv_timeout(WAIT).unwrap());
        assert!(to_register(&root, cx));
        root.read_with(cx, |root, _| assert_eq!((&root.message, &root.notice), (&None, &None)));
        let kept = saved(&dir);
        assert_eq!((kept.server, kept.device), (server, None));
        end(&root, cx, dir);
    }
}

#[gpui::test]
fn a_logout_that_failed_connects_again_and_says_why_where_it_was_asked_for(app: &mut TestAppContext) {
    for in_dialog in [false, true] {
        let (handler, (open, was_closed)) = watches_logout(busy);
        let (root, cx, dir, socket, sockets) = connected(app, handler);
        let server = signed_in(&root, cx);
        *open.lock().unwrap() = Some(socket);
        root.update(cx, |root, cx| {
            if in_dialog {
                let dialog = DeviceDialog {
                    id: "dev".into(),
                    name: "test".into(),
                    kind: "browser".into(),
                    current: true,
                    busy: true,
                    error: None,
                };
                root.open_dialog(Dialog::DeviceRevoke(dialog), cx);
            }
            root.logout(in_dialog, cx);
        });
        tried(&root, cx);
        assert!(was_closed.recv_timeout(WAIT).unwrap());
        assert_eq!(signed_in(&root, cx), server);
        root.update(cx, |root, cx| {
            let notice = root.notice.take();
            let in_it = root.change_device_dialog(cx, |dialog| (dialog.busy, dialog.error.clone()));
            let (said, other) = match in_it {
                Some((busy, error)) => {
                    assert!(!busy);
                    (error, notice)
                }
                None => (notice, None),
            };
            assert!(
                said.is_some_and(|said| said.contains("busy")),
                "in the dialog: {in_dialog}"
            );
            assert_eq!(other, None);
        });
        let _again = sockets.recv_timeout(WAIT).expect("it connects again");
        run_until(cx, |cx| online(&root, cx));
        assert!(saved(&dir).device.is_some());
        end(&root, cx, dir);
    }
}
