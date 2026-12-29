// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Connecting again by itself, as gasho-web's `lib/store.ts`: every 5 seconds while the Gasho server cannot be reached
//! as the app starts (`start`), and at once as the window is come back to (`retryNow`).

use std::time::Duration;

use gasho_gpui::hub::Error;
use gasho_gpui::session;
use gpui::{App, Context, Task};

use super::{Root, Screen, URL};

/// How long the Gasho server is left alone between two tries (gasho-web's `retryLater(start, 5000)`).
pub(super) const RETRY_EVERY: Duration = Duration::from_secs(5);

/// The server tried again by itself while [`Screen::Retry`] shows. Dropped, it no longer is.
pub(super) struct Retrying {
    /// The URL tried, which the screen's field held when it could not be reached.
    url: String,
    /// Between two tries, not during one.
    waiting: bool,
    _task: Task<()>,
}

impl Root {
    /// Tries the server at `url` with the saved registration once `wait` is over, then every [`RETRY_EVERY`] until it
    /// answers. The screen stays, for its URL to be changed: only 「再接続」 connects to another one.
    pub(super) fn retry_later(&mut self, url: String, wait: Duration, cx: &mut Context<Self>) {
        let tried = url.clone();
        let task = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            let trying = this.update(cx, |this, cx| this.try_again(&tried, cx));
            let result = match trying {
                Ok(Some(trying)) => Some(trying.await),
                Ok(None) => None,
                Err(_) => return,
            };
            this.update(cx, |this, cx| {
                match result {
                    // What came of a URL changed meanwhile would take the one being written away.
                    Some(result) if this.url_is(&tried, cx) => this.connect_done(result, cx),
                    _ => this.retry_later(tried, RETRY_EVERY, cx),
                }
                cx.notify();
            })
            .ok();
        });
        self.retrying = Some(Retrying {
            url,
            waiting: true,
            _task: task,
        });
    }

    /// Tries `url`, unless it was changed.
    fn try_again(
        &mut self,
        url: &str,
        cx: &mut Context<Self>,
    ) -> Option<Task<Result<Option<session::Connected>, Error>>> {
        if !self.url_is(url, cx) {
            return None;
        }
        self.retrying.as_mut()?.waiting = false;
        let (agent, path, url) = (self.agent.clone(), self.path.clone(), url.to_owned());
        Some(
            cx.background_executor()
                .spawn(async move { session::reconnect(&agent, &path.map_err(Error::Other)?, &url).await }),
        )
    }

    /// Whether the field of the server's URL holds `url`, and nothing is being converted in it.
    fn url_is(&self, url: &str, cx: &App) -> bool {
        !self.composing(&[URL], cx) && self.value(URL, cx) == url
    }

    /// The window is come back to, perhaps after a sleep or on another network: what waits to connect again does at
    /// once, and a connection that looks open is asked whether it is (gasho-web's `retryNow`).
    pub(super) fn reconnect_now(&mut self, cx: &mut Context<Self>) {
        match &self.screen {
            Screen::Connected(live) => {
                if let Some((client, _)) = &live.ws {
                    client.check();
                }
            }
            Screen::Retry => {
                if let Some(retrying) = self.retrying.take_if(|r| r.waiting) {
                    self.retry_later(retrying.url, Duration::ZERO, cx);
                }
            }
            Screen::Connecting | Screen::Pair => {}
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
pub(super) mod tests {
    use std::net::TcpListener;
    use std::path::PathBuf;
    use std::sync::mpsc::{self, Receiver};
    use std::thread;

    use gasho_gpui::state::{HubToClient, not_connected, result_lost};
    use gasho_gpui::ws;
    use gpui::{Entity, SharedString, TestAppContext, VisualTestContext, prelude::*};
    use serde_json::json;
    use tungstenite::Message;

    use super::super::parts::{run_until, window_for_test};
    use super::super::test_hub::{Reply, Request, Server, closed_url, health, not_found, temp_dir};
    use super::super::tests::root_for_test;
    use super::super::{History, INPUT, LaunchPlacement, Launcher, Loading, NAME, Tool, auth};
    use super::*;

    /// A Gasho server that knows the device [`started`] has saved.
    pub(in crate::ui) fn answers(request: &Request) -> Reply {
        match request.path.as_str() {
            "/api/health" => health(1),
            "/api/me" if request.header("cookie") == Some("gasho_device=dev.tok") => {
                Reply::json(200, r#"{"id":"dev","name":"test"}"#)
            }
            _ => not_found(),
        }
    }

    /// The app started with a registration at `url`, its first try done.
    pub(in crate::ui) fn started<'a>(
        app: &'a mut TestAppContext,
        url: &str,
    ) -> (Entity<Root>, &'a mut VisualTestContext, PathBuf) {
        // Once connected, the connection's own thread wakes the window's.
        app.executor().allow_parking();
        let dir = temp_dir("reconnect");
        let path = dir.join("gpui.json");
        let saved = json!({"server": url, "deviceId": "dev", "token": "tok", "name": "test"});
        std::fs::write(&path, saved.to_string()).unwrap();
        let (root, cx) = window_for_test(app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            root.path = Ok(path);
            root.set_value(URL, url, cx);
            root
        });
        root.update(cx, |root, cx| root.connect(cx));
        tried(&root, cx);
        (root, cx, dir)
    }

    /// Waits for what the server asked last says, if one is being asked.
    pub(in crate::ui) fn tried(root: &Entity<Root>, cx: &mut VisualTestContext) {
        run_until(cx, |cx| {
            root.read_with(cx, |root, _| {
                root.task.is_none() && root.retrying.as_ref().is_none_or(|r| r.waiting)
            })
        });
    }

    pub(in crate::ui) fn advance(root: &Entity<Root>, cx: &mut VisualTestContext, by: Duration) {
        cx.executor().advance_clock(by);
        tried(root, cx);
    }

    /// Whether the screen says that the server does not answer, or (`false`) the app is connected.
    fn unreachable(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
        root.read_with(cx, |root, _| match &root.screen {
            Screen::Retry => true,
            Screen::Connected(_) => false,
            _ => panic!("neither connected nor trying again"),
        })
    }

    pub(in crate::ui) fn end(root: &Entity<Root>, cx: &mut VisualTestContext, dir: PathBuf) {
        root.update(cx, |root, _| {
            if let Screen::Connected(live) = &mut root.screen
                && let Some((client, _)) = live.ws.take()
            {
                client.join();
            }
        });
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[gpui::test]
    fn a_server_that_is_down_as_the_app_starts_is_tried_every_5_seconds_until_it_answers(app: &mut TestAppContext) {
        let url = closed_url();
        let (root, cx, dir) = started(app, &url);
        assert!(unreachable(&root, cx));
        advance(&root, cx, RETRY_EVERY);
        assert!(unreachable(&root, cx), "still down");

        let server = Server::start_at(&url, answers);
        advance(&root, cx, RETRY_EVERY - Duration::from_millis(1));
        assert_eq!(server.routes(), [""; 0], "not before its time");
        advance(&root, cx, Duration::from_millis(1));
        assert!(!unreachable(&root, cx), "with nothing pressed");
        assert_eq!(server.routes()[..2], ["GET /api/health", "GET /api/me"]);
        end(&root, cx, dir);
    }

    #[gpui::test]
    fn a_url_being_written_is_left_as_it_is_and_not_connected_to_until_asked(app: &mut TestAppContext) {
        let url = closed_url();
        let (root, cx, dir) = started(app, &url);
        let [saved, other] = [Server::start_at(&url, answers), Server::start(answers)];
        root.update(cx, |root, cx| root.set_value(URL, &other.url, cx));
        advance(&root, cx, RETRY_EVERY);
        advance(&root, cx, RETRY_EVERY);
        assert!(unreachable(&root, cx));
        assert_eq!(root.read_with(cx, |root, cx| root.value(URL, cx)), other.url);
        assert_eq!((saved.routes().len(), other.routes().len()), (0, 0));

        root.update(cx, |root, cx| root.retry(cx));
        tried(&root, cx);
        assert!(!unreachable(&root, cx));
        assert_eq!(saved.routes().len(), 0);
        assert_eq!(other.routes()[..2], ["GET /api/health", "GET /api/me"]);
        end(&root, cx, dir);
    }

    #[gpui::test]
    fn a_url_written_back_is_tried_again(app: &mut TestAppContext) {
        let url = closed_url();
        let (root, cx, dir) = started(app, &url);
        root.update(cx, |root, cx| root.set_value(URL, "http://", cx));
        advance(&root, cx, RETRY_EVERY);
        let server = Server::start_at(&url, answers);
        root.update(cx, |root, cx| root.set_value(URL, &url, cx));
        advance(&root, cx, RETRY_EVERY);
        assert!(!unreachable(&root, cx));
        assert_eq!(server.routes()[..2], ["GET /api/health", "GET /api/me"]);
        end(&root, cx, dir);
    }

    #[gpui::test]
    fn registering_again_ends_the_tries(app: &mut TestAppContext) {
        let url = closed_url();
        let (root, cx, dir) = started(app, &url);
        root.update(cx, |root, cx| root.back_to_pair(cx));
        let server = Server::start_at(&url, answers);
        advance(&root, cx, RETRY_EVERY);
        advance(&root, cx, RETRY_EVERY);
        assert!(root.read_with(cx, |root, _| matches!(root.screen, Screen::Pair)));
        assert_eq!(server.routes().len(), 0);
        end(&root, cx, dir);
    }

    #[gpui::test]
    fn coming_back_to_the_window_tries_a_server_that_was_down_at_once(app: &mut TestAppContext) {
        let url = closed_url();
        let (root, cx, dir) = started(app, &url);
        let server = Server::start_at(&url, answers);
        root.update(cx, |root, cx| root.window_activation_changed(false, cx));
        cx.run_until_parked();
        assert!(unreachable(&root, cx));
        root.update(cx, |root, cx| root.window_activation_changed(true, cx));
        tried(&root, cx);
        assert!(!unreachable(&root, cx), "before the 5 seconds are over");
        assert_eq!(server.routes()[..2], ["GET /api/health", "GET /api/me"]);
        end(&root, cx, dir);
    }

    /// A gasho-hub whose snapshot says that it answers pings: its URL, and the pings it is sent.
    fn pinged() -> (String, Receiver<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut socket = tungstenite::accept(stream).unwrap();
            let snapshot = r#"{"type":"snapshot","machines":[],"heartbeat":true}"#;
            socket.send(Message::text(snapshot)).unwrap();
            while let Ok(message) = socket.read() {
                if message == Message::text(r#"{"type":"ping"}"#) {
                    tx.send(()).ok();
                }
            }
        });
        (url, rx)
    }

    #[gpui::test]
    fn coming_back_to_the_window_asks_at_once_whether_the_connection_is_still_open(app: &mut TestAppContext) {
        app.executor().allow_parking();
        let wait = Duration::from_secs(5);
        let (url, pings) = pinged();
        let root = app.new(|cx| root_for_test("m1", "s1", cx));
        root.update(app, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            let (tx, taken) = mpsc::channel();
            let device = &live.connected.device;
            let client = ws::Client::start(&url, device, ws::Options::default(), move |event| {
                if matches!(event, ws::Event::Message(HubToClient::Snapshot { .. })) {
                    tx.send(()).ok();
                }
            })
            .unwrap();
            taken.recv_timeout(wait).unwrap();
            live.ws = Some((client, cx.spawn(async |_, _| {})));
            root.window_activation_changed(false, cx);
            assert!(pings.recv_timeout(Duration::from_millis(300)).is_err());
            root.window_activation_changed(true, cx);
        });
        pings
            .recv_timeout(wait)
            .expect("not after the 25 seconds between pings");
    }

    /// 「登録する」 pressed with a code and a name for the server at `url`: what it says, and whether the server's URL
    /// is open.
    fn registered(app: &mut TestAppContext, url: &str) -> (Option<SharedString>, bool) {
        app.executor().allow_parking();
        let dir = temp_dir("register");
        let path = dir.join("gpui.json");
        let (root, cx) = window_for_test(app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            root.screen = Screen::Pair;
            root.path = Ok(path);
            root.set_value(URL, url, cx);
            root.set_value(NAME, "desk", cx);
            root
        });
        cx.update(|window, cx| {
            root.update(cx, |root, cx| {
                let code = auth::code_input(window, cx);
                code.update(cx, |code, cx| code.set_value("ABCDEF23", cx));
                root.code = Some(code);
                root.pair(cx);
            })
        });
        tried(&root, cx);
        let said = root.read_with(cx, |root, _| (root.message.clone(), root.show_server));
        std::fs::remove_dir_all(dir).unwrap();
        said
    }

    // gasho-web's `errorText`; the server's URL, which it has none of, is one to check only where nothing answers.
    #[gpui::test]
    fn a_code_refused_says_why_and_leaves_the_server_s_url_closed(app: &mut TestAppContext) {
        for (status, body, said) in [
            (
                400,
                r#"{"error":"the code is wrong, used or expired"}"#,
                "コードが正しくないか、使用済みか、期限が切れています。",
            ),
            (
                429,
                r#"{"error":"too many attempts; wait a few minutes"}"#,
                "試行が多すぎます。数分待ってから、もう一度入力してください。",
            ),
        ] {
            let server = Server::start(move |request| match request.path.as_str() {
                "/api/pair" => Reply::json(status, body),
                _ => answers(request),
            });
            assert_eq!(registered(app, &server.url), (Some(said.into()), false));
        }
    }

    #[gpui::test]
    fn registering_with_a_server_that_does_not_answer_opens_its_url(app: &mut TestAppContext) {
        assert_eq!(
            registered(app, &closed_url()),
            (Some("Gasho サーバーにつながりません。".into()), true)
        );
    }

    /// What the open session's screen says once `press` is done with no connection.
    fn said_offline(
        cx: &mut TestAppContext,
        press: impl FnOnce(&mut Root, &mut Context<Root>),
    ) -> Option<SharedString> {
        let root = cx.new(|cx| root_for_test("m1", "s1", cx));
        root.update(cx, |root, cx| {
            if let Screen::Connected(live) = &mut root.screen {
                let machine = json!({"id": "m1", "name": "box", "connected": true, "sessions": [
                    {"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "busy"}
                ]});
                live.machines.list = vec![serde_json::from_value(machine).unwrap()].into();
            }
            press(root, cx);
            let Screen::Connected(live) = &root.screen else {
                panic!("the tests' window is connected")
            };
            let detail = live.detail.as_ref().expect("the session is open");
            root.notice.clone().or_else(|| detail.error.clone())
        })
    }

    // gasho-web's `sendCommand`: what it says is shown as it is.
    #[gpui::test]
    fn what_the_open_session_s_screen_asks_for_with_no_connection_says_so_in_the_same_words(app: &mut TestAppContext) {
        type Press = fn(&mut Root, &mut Context<Root>);
        let presses: &[(&str, Press)] = &[
            ("send", |root, cx| {
                root.set_value(INPUT, "直して", cx);
                root.send_input(cx);
            }),
            ("interrupt", |root, cx| root.interrupt(cx)),
            ("take back", |root, cx| root.cancel_input("i1", cx)),
            ("stop a task", |root, cx| root.stop_task(None, None, cx)),
            ("read a notification", |root, cx| {
                root.mark_read(vec!["n1".into()], cx);
            }),
            #[cfg(feature = "canary")]
            ("schedule", |root, cx| {
                root.detail_mut().expect("the session is open").send_at = Some(i64::MAX);
                root.schedule_input("直して", cx);
            }),
        ];
        for (name, press) in presses {
            assert_eq!(said_offline(app, *press).as_deref(), Some(&*not_connected()), "{name}");
        }
    }

    // gasho-web's `endWaits`.
    #[gpui::test]
    fn every_wait_the_connection_was_lost_in_says_so_in_the_same_words(app: &mut TestAppContext) {
        let root = app.new(|cx| root_for_test("m1", "s1", cx));
        root.update(app, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            let detail = live.detail.as_mut().expect("the session is open");
            detail.interrupting = Some("r1".into());
            detail.history.reading = Some("r2".into());
            live.worktree_history = History {
                resuming: Some(("r3".into(), "c1".into())),
                ..History::default()
            };
            let mut launcher = Launcher::new("m1", LaunchPlacement::Modal);
            launcher.working = Some((Tool::Folder, "r4".into()));
            live.open_launcher(launcher, "", cx);
            live.connection_lost(cx);
            let folder = live.launcher(cx).expect("it stays open").error.clone();
            let detail = live.detail.as_mut().expect("the session is open");
            for (name, error) in [
                ("interrupt", &detail.error),
                ("history", &detail.history.error),
                ("resume", &live.worktree_history.error),
                ("folder", &folder),
            ] {
                assert_eq!(error.as_deref(), Some(&*result_lost()), "{name}");
            }

            detail.transcript.start = 50;
            detail.loading = Some(Loading::Older);
            detail.connection_lost();
            assert_eq!(detail.older_error.as_deref(), Some(&*result_lost()));
        });
    }
}
