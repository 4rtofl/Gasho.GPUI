// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The run log of Gasho Canary itself (crates/core/src/runlog.rs, docs/run-log.md): 4rtofl/Gasho.GPUI#1257's completion
//! conditions 1, 5, 8, 9 and 10. Those of the files alone are in crates/core/tests/suite/run_log.rs.

// Gasho has no such log (scripts/stable-deps.test.ts).
#![cfg(feature = "canary")]

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use gasho_gpui::edition::APP_ID;
use gasho_gpui::runlog::DIR_VAR;
use gasho_gpui::self_update::{IDENTIFY, REPLACE};
use gasho_gpui::server_setup::askpass::{CHANNEL, Channel};
use gasho_gpui_test_support::temp_dir;

/// The app, whose settings and log are in `home`: nothing of this machine's is read nor written.
fn the_app(home: &Path) -> Command {
    let mut app = Command::new(env!("CARGO_BIN_EXE_gasho-gpui"));
    app.env("HOME", home)
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_STATE_HOME", home.join("state"))
        .env("LOCALAPPDATA", home.join("local"))
        .env(gasho_gpui::config::PATH_VAR, home.join("gpui.json"))
        .env(DIR_VAR, logs(home));
    app
}

const WAIT: Duration = Duration::from_secs(60);

fn logs(home: &Path) -> PathBuf {
    home.join("the-log")
}

// 完了の条件 10
#[test]
fn what_the_app_does_for_an_update_and_to_read_a_file_says_what_was_agreed_alone_and_writes_no_log() {
    let identity = format!(
        "{{\"app\":\"{APP_ID}\",\"version\":\"{}\"}}\n",
        env!("CARGO_PKG_VERSION")
    );
    let asked: [(&[&str], i32, Option<&str>); 4] = [
        (&[IDENTIFY], 0, Some(&identity)),
        // Without its plan, and with one that is not there.
        (&[REPLACE], 1, Some("計画のファイルがありません\n")),
        (&[REPLACE, "no-such-plan.json"], 1, None),
        // A file of a format that it does not know.
        (&["--read-file", "no-such-format", "1000000000", "0", "ja"], 1, Some("")),
    ];
    for (args, code, says) in asked {
        let home = temp_dir("run-log-asked");
        let out = the_app(&home).args(args).stdin(Stdio::null()).output().unwrap();
        let said = String::from_utf8(out.stdout).unwrap();
        assert_eq!(out.status.code(), Some(code), "{args:?}: {said}");
        if let Some(says) = says {
            assert_eq!(said, says, "{args:?}");
        }
        for word in ["started (pid", "\"from\""] {
            assert!(!said.contains(word), "{args:?}: {said}");
        }
        let left: Vec<_> = home.read_dir().unwrap().map(|entry| entry.unwrap().path()).collect();
        assert!(left.is_empty(), "{args:?}: {left:?}");
    }
}

// 完了の条件 10 と同じことを、ssh がパスワードを聞くために起動したときに
#[test]
fn what_the_app_says_to_ssh_is_the_answer_alone_and_it_writes_no_log() {
    let home = temp_dir("run-log-askpass");
    let channel = Channel::open().unwrap();
    let app = the_app(&home)
        .arg("dev@build's password: ")
        .env(CHANNEL, channel.address().unwrap())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let from = Instant::now();
    let question = loop {
        if let Some(question) = channel.question() {
            break question;
        }
        assert!(from.elapsed() < WAIT, "the app asks within a minute");
        std::thread::sleep(Duration::from_millis(20));
    };
    question.answer(Some("made-up-for-the-test"));
    let out = app.wait_with_output().unwrap();
    assert_eq!(String::from_utf8(out.stdout).unwrap(), "made-up-for-the-test\n");
    assert!(home.read_dir().unwrap().next().is_none(), "nothing is written");
}

/// The app with its window open, on Linux, whose platform opens windows with no display.
#[cfg(target_os = "linux")]
mod open {
    use std::process::Child;
    use std::sync::mpsc::Receiver;

    use gasho_gpui_test_support::{HubSocket, Reply, Request, Server, health, not_found};
    use serde_json::{Value, json};

    use super::*;

    /// Of no form by which a token is known.
    const TOKEN: &str = "plain-words-of-a-token";

    struct Open {
        app: Child,
        home: PathBuf,
        opened: Receiver<HubSocket>,
        _hub: Server,
    }

    impl Drop for Open {
        fn drop(&mut self) {
            self.app.kill().ok();
            self.app.wait().ok();
        }
    }

    impl Open {
        /// Registered with a stand-in for gasho-hub, and begun with its log in `logs`.
        fn start(home: PathBuf, logs: &Path) -> Self {
            Self::start_with(home, logs, |request| match request.route().as_str() {
                "GET /api/health" => health(1),
                "GET /api/me" => Reply::json(200, r#"{"id":"d1","name":"desk"}"#),
                _ => not_found(),
            })
        }

        /// [`Self::start`], where the stand-in `answers`.
        fn start_with(home: PathBuf, logs: &Path, answers: impl Fn(&Request) -> Reply + Send + 'static) -> Self {
            let (hub, opened) = Server::start_hub(answers);
            let config = json!({ "server": hub.url, "deviceId": "d1", "token": TOKEN, "name": "desk" });
            std::fs::write(home.join("gpui.json"), config.to_string()).unwrap();
            let app = the_app(&home)
                .env(DIR_VAR, logs)
                .env_remove("DISPLAY")
                .env_remove("WAYLAND_DISPLAY")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .spawn()
                .unwrap();
            Self {
                app,
                home,
                opened,
                _hub: hub,
            }
        }

        fn connected(&self) -> HubSocket {
            self.opened.recv_timeout(WAIT).expect("the app connects")
        }

        fn held(&self) -> String {
            let files = logs(&self.home).read_dir().into_iter().flatten().flatten();
            let plain = files.filter(|file| file.path().extension().is_some_and(|end| end == "jsonl"));
            plain
                .map(|file| std::fs::read_to_string(file.path()).unwrap())
                .collect()
        }

        /// The first line that `is` the one waited for, once it is there.
        fn line(&self, what: &str, is: impl Fn(&Value) -> bool) -> Value {
            let from = Instant::now();
            loop {
                let held = self.held();
                let mut lines = held.lines().filter_map(|line| serde_json::from_str::<Value>(line).ok());
                if let Some(line) = lines.find(&is) {
                    return line;
                }
                assert!(from.elapsed() < WAIT, "{what}, within a minute: {held}");
                std::thread::sleep(Duration::from_millis(50));
            }
        }
    }

    // 完了の条件 1・8。gasho-hub が書いた文は、会話でも、形で分からない登録コードでもありうるので残らない
    #[test]
    fn the_log_has_the_start_with_the_version_and_the_codes_of_the_cuts_without_what_the_hub_wrote() {
        let home = temp_dir("run-log-open");
        let open = Open::start(home.clone(), &logs(&home));
        let start = open.line("the start", |line| line["from"] == "start");
        let text = start["text"].as_str().unwrap();
        let said = format!(
            "{APP_ID} {} started (pid {}, linux-",
            env!("CARGO_PKG_VERSION"),
            open.app.id()
        );
        assert!(text.starts_with(&said), "{text}");
        assert_eq!(start["level"], "info");
        let at = start["at"].as_str().unwrap();
        assert!(at.len() == 24 && at.ends_with('Z') && at.starts_with("20"), "{at}");

        let wrote = ["打ち合わせの内容は社外秘", "abcd2345", TOKEN];
        open.connected().close_with(4000, &wrote.join(" "));
        let cut = open.line("why it was cut", |line| {
            line["from"] == "hub" && line["level"] == "warn"
        });
        assert_eq!(cut["text"], "disconnected: closed (4000)");
        // What it always says itself is kept.
        open.connected().close_with(4401, "registration revoked");
        open.line("why it ended", |line| {
            line["text"] == "disconnected: closed (4401: registration revoked)"
        });
        let held = open.held();
        for words in wrote {
            assert!(!held.contains(words), "{words}: {held}");
        }
    }

    // 4rtofl/Gasho.iOS#50 の完了の条件 1。1 度もつながらないまま、何度も試し直すときは crates/core/tests/suite/run_log.rs
    #[test]
    fn why_the_app_does_not_connect_as_it_starts_is_in_the_log() {
        let home = temp_dir("run-log-not-there");
        let open = Open::start_with(home.clone(), &logs(&home), |_| {
            Reply::json(503, r#"{"error":"what-the-hub-wrote"}"#)
        });
        open.line("why it does not connect", |line| {
            line["text"] == "disconnected: not opened: HTTP 503" && line["level"] == "warn"
        });
        let held = open.held();
        for words in ["what-the-hub-wrote", TOKEN, "127.0.0.1"] {
            assert!(!held.contains(words), "{words}: {held}");
        }
    }

    // 完了の条件 5
    #[test]
    fn the_app_goes_on_where_its_log_cannot_be_written() {
        let home = temp_dir("run-log-blocked");
        let blocked = home.join("blocked");
        std::fs::write(&blocked, "").unwrap();
        let open = Open::start(home, &blocked);
        // Cut and connected again: what would be written then is not, and the app still runs.
        open.connected().close_with(4000, "cut");
        let mut again = open.connected();
        again.tell(&json!({ "type": "snapshot", "machines": [], "notifications": [], "events": [] }));
        assert!(!again.closed_within(Duration::from_secs(1)), "the app is still there");
        assert_eq!(std::fs::read(&blocked).unwrap(), b"");
    }

    /// Set for the run of the test below that gpui warns in.
    const WARNS: &str = "GASHO_TEST_GPUI_WARNS";

    // 完了の条件 9
    #[gpui::test]
    fn a_warning_of_gpui_is_in_the_log(cx: &mut gpui::TestAppContext) {
        if std::env::var_os(WARNS).is_some() {
            gasho_gpui::runlog::start();
            // A text that its styles do not cover.
            let text = gpui::WindowTextSystem::new(cx.text_system().clone());
            text.shape_text("words".into(), gpui::px(14.), &[], None, None).unwrap();
            return;
        }
        let home = temp_dir("run-log-gpui");
        let run = Command::new(std::env::current_exe().unwrap())
            .args(["open::a_warning_of_gpui_is_in_the_log", "--exact", "--nocapture"])
            .env(WARNS, "1")
            .env(DIR_VAR, logs(&home))
            .output()
            .unwrap();
        assert!(run.status.success(), "{run:?}");
        let mut held = String::new();
        for file in logs(&home).read_dir().unwrap() {
            held += &std::fs::read_to_string(file.unwrap().path()).unwrap_or_default();
        }
        let lines: Vec<Value> = held.lines().map(|line| serde_json::from_str(line).unwrap()).collect();
        let warned = |line: &Value| {
            let text = line["text"].as_str().unwrap_or_default();
            line["level"] == "warn" && line["from"] == "gpui::text_system" && text.contains("TextRun")
        };
        assert!(lines.iter().any(warned), "{held}");
        assert!(!held.contains("words"), "{held}");
    }
}
