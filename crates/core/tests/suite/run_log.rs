// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// The run log (crates/core/src/runlog.rs, docs/run-log.md): 4rtofl/Gasho.GPUI#1257's completion conditions 2 to 7 and 9.
// What the app itself writes as it runs is in tests/run_log.rs, and what a page is told in scripts/check-web.ts. A log is
// the process's one, so that a test of it starts itself again in a process of its own.

// Gasho Canary's alone (docs/canary.md).
#![cfg(feature = "canary")]

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use gasho_gpui_core::config::Device;
use gasho_gpui_core::connection_controller::{self, HubEndpoint};
use gasho_gpui_core::http::block_on;
use gasho_gpui_core::hub::agent;
use gasho_gpui_core::runlog::{self, DIR_VAR, Level};
use gasho_gpui_core::session;
use gasho_gpui_core::ws::{self, Event};
use gasho_gpui_test_support::{Reply, Server, health, not_found, temp_dir};
use gasho_log::{Clock, Line, Log, Options, Sweep};

/// 2027-01-02T03:04:05.678Z
const NOW: i64 = 1_798_859_045_678;
const DAY: i64 = 86_400_000;

/// A clock that stands still until it is moved.
struct At(AtomicI64);

impl Clock for At {
    fn now_ms(&self) -> i64 {
        self.0.load(Ordering::SeqCst)
    }
}

/// The app's log in `dir`, by a clock that the test moves.
fn log_at(dir: &Path, now: i64, change: impl FnOnce(&mut Options)) -> (Log, Arc<At>) {
    let clock = Arc::new(At(AtomicI64::new(now)));
    let mut options = Options {
        clock: clock.clone(),
        ..runlog::options(dir.to_owned())
    };
    change(&mut options);
    (Log::open(options), clock)
}

/// The names of the files of lines in `dir`, the oldest first.
fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.contains(".jsonl"))
        .collect();
    names.sort();
    names
}

/// What the file `name` holds, unpacked where it is compressed.
fn held(dir: &Path, name: &str) -> String {
    let bytes = fs::read(dir.join(name)).unwrap();
    let mut text = String::new();
    if name.ends_with(".gz") {
        flate2::read::GzDecoder::new(&bytes[..])
            .read_to_string(&mut text)
            .unwrap();
    } else {
        (&bytes[..]).read_to_string(&mut text).unwrap();
    }
    text
}

/// The lines of all the files in `dir`, each of which is whole.
fn lines(dir: &Path) -> Vec<Line> {
    (names(dir).iter().map(|name| held(dir, name)))
        .flat_map(|text| {
            let read = |line: &str| Line::parse(line).unwrap_or_else(|| panic!("{line}"));
            // Before the line of a panic there is an empty one, where the line before it was whole.
            (text.lines().filter(|line| !line.is_empty()))
                .map(read)
                .collect::<Vec<_>>()
        })
        .collect()
}

fn texts(dir: &Path) -> Vec<String> {
    lines(dir).into_iter().map(|line| line.text).collect()
}

/// The old files are compressed and removed on a thread of the log's.
fn eventually(what: &str, done: impl Fn() -> bool) {
    let from = Instant::now();
    while !done() {
        assert!(from.elapsed() < Duration::from_secs(60), "{what}, within a minute");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Set for the run of a test that `again` starts.
const AGAIN: &str = "GASHO_TEST_RUN_LOG";

fn is_again() -> bool {
    std::env::var_os(AGAIN).is_some()
}

/// Runs the test `name` of this file in a process of its own, whose log is in `dir`.
fn again(name: &str, dir: &Path) -> Output {
    Command::new(std::env::current_exe().unwrap())
        .args([&format!("run_log::{name}"), "--exact", "--nocapture"])
        .env(AGAIN, "1")
        .env(DIR_VAR, dir)
        .output()
        .unwrap()
}

// 完了の条件 2
#[test]
fn the_lines_of_the_day_before_are_compressed_whole_once_the_day_has_changed() {
    let dir = temp_dir("run-log-day");
    let (log, clock) = log_at(&dir, NOW, |_| {});
    for text in ["one", "two", "three"] {
        log.write(Level::Info, "hub", text);
    }
    assert_eq!(names(&dir), ["20270102-000.jsonl"]);
    let before = held(&dir, "20270102-000.jsonl");
    clock.0.fetch_add(DAY, Ordering::SeqCst);
    log.write(Level::Info, "hub", "four");
    eventually("the day before is compressed", || {
        names(&dir) == ["20270102-000.jsonl.gz", "20270103-000.jsonl"]
    });
    assert_eq!(held(&dir, "20270102-000.jsonl.gz"), before);
    assert_eq!(texts(&dir), ["one", "two", "three", "four"]);
}

// 完了の条件 3
#[test]
fn only_the_files_older_than_30_days_go_as_a_new_one_begins() {
    let dir = temp_dir("run-log-age");
    for days in [31, 30] {
        let (log, _) = log_at(&dir, NOW - days * DAY, |options| options.sweep = Sweep::Off);
        log.write(Level::Info, "start", &format!("{days} days before"));
    }
    let (log, clock) = log_at(&dir, NOW - DAY, |_| {});
    log.write(Level::Info, "start", "the day before");
    eventually("none is older than 30 days yet", || {
        names(&dir) == ["20261202-000.jsonl.gz", "20261203-000.jsonl.gz", "20270101-000.jsonl"]
    });
    clock.0.fetch_add(DAY, Ordering::SeqCst);
    log.write(Level::Info, "start", "today");
    eventually("the one older than 30 days is gone", || {
        names(&dir) == ["20261203-000.jsonl.gz", "20270101-000.jsonl.gz", "20270102-000.jsonl"]
    });
    assert_eq!(texts(&dir), ["30 days before", "the day before", "today"]);
}

// 完了の条件 4
#[test]
fn past_the_total_the_oldest_files_go_first_and_the_one_being_written_stays() {
    const TOTAL: u64 = 1000;
    let dir = temp_dir("run-log-total");
    let (log, _) = log_at(&dir, NOW, |options| {
        // Each line fills a file.
        options.limits.segment_bytes = 1;
        options.limits.total_bytes = TOTAL;
    });
    let said: Vec<String> = (0..40).map(|n| format!("line {n}")).collect();
    for text in &said {
        log.write(Level::Info, "hub", text);
    }
    let size = || -> u64 {
        let sizes = names(&dir)
            .into_iter()
            .map(|name| fs::metadata(dir.join(name)).map_or(0, |meta| meta.len()));
        sizes.sum()
    };
    eventually("the files are within the total", || {
        size() <= TOTAL && names(&dir).iter().filter(|name| !name.ends_with(".gz")).count() == 1
    });
    assert_eq!(
        names(&dir).last().unwrap(),
        "20270102-039.jsonl",
        "the one being written"
    );
    let left = texts(&dir);
    assert!(left.len() > 1 && left.len() < said.len(), "{left:?}");
    assert_eq!(left, said[said.len() - left.len()..], "the newest are left");
}

// 完了の条件 5
#[test]
fn a_log_that_cannot_be_written_stops_nothing() {
    if is_again() {
        runlog::start();
        runlog::lost("cut");
        log::error!("a warning of a crate's");
        runlog::hide("a-secret-told-meanwhile");
        runlog::stopped();
        println!("went on");
        return;
    }
    let dir = temp_dir("run-log-unwritable");
    let file = dir.join("file");
    fs::write(&file, "a person's").unwrap();
    // A file is where the folder would be, and where the one it is in would be.
    for at in [file.clone(), file.join("logs")] {
        let out = again("a_log_that_cannot_be_written_stops_nothing", &at);
        let said = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success() && said.contains("went on"), "{out:?}");
    }
    assert_eq!(fs::read_to_string(&file).unwrap(), "a person's");
    // Nor one that may not be written. root writes everywhere.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let shut = dir.join("shut");
        fs::create_dir(&shut).unwrap();
        fs::set_permissions(&shut, fs::Permissions::from_mode(0o500)).unwrap();
        let out = again("a_log_that_cannot_be_written_stops_nothing", &shut.join("logs"));
        fs::set_permissions(&shut, fs::Permissions::from_mode(0o700)).unwrap();
        assert!(String::from_utf8_lossy(&out.stdout).contains("went on"), "{out:?}");
    }
}

// 完了の条件 6。アプリが組み立てたエラーで確かめる
#[test]
fn the_token_of_a_registration_or_of_the_settings_is_hidden_in_an_error_and_folders_and_sessions_stay() {
    // Of no form by which a token is known.
    const GIVEN: &str = "plain-words-that-are-a-token";
    const KEPT: &str = "other-words-that-are-a-token";
    let dir = temp_dir("run-log-token");
    let server = Server::start(|request| match request.route().as_str() {
        "GET /api/health" => health(1),
        "GET /api/me" => Reply::json(200, r#"{"id":"d1","name":"desk"}"#),
        "POST /api/pair" => Reply::json(201, r#"{"id":"d1","name":"desk"}"#)
            .header("set-cookie", &format!("gasho_device=d1.{GIVEN}; Path=/")),
        _ => not_found(),
    });
    let (agent, config) = (agent(), dir.join("gpui.json"));
    let paired = block_on(session::pair(&agent, &config, &server.url, "desk", "ABCDEF23"));
    assert_eq!(paired.unwrap().device.token, GIVEN);
    let settings = serde_json::json!({ "server": server.url, "deviceId": "d1", "token": KEPT, "name": "desk" });
    fs::write(&config, settings.to_string()).unwrap();
    let connected = block_on(session::connect(&agent, &config));
    assert_eq!(connected.unwrap().unwrap().device.token, KEPT);

    let logs = dir.join("logs");
    let (log, _) = log_at(&logs, NOW, |_| {});
    let session = "0b7e8d52-6a53-4c0e-9f5e-1f4f0c8f7a11";
    for token in [GIVEN, KEPT] {
        let error = std::io::Error::other(format!("/home/a/repo of {session} is not read with {token}"));
        log.write(Level::Error, "files", &format!("not read: {error}"));
    }
    let all = held(&logs, "20270102-000.jsonl");
    assert!(!all.contains(GIVEN) && !all.contains(KEPT), "{all}");
    for line in lines(&logs) {
        assert!(
            line.text.contains("/home/a/repo") && line.text.contains(session),
            "{all}"
        );
    }
}

// 完了の条件 7
#[test]
fn a_panic_is_there_with_its_place_and_why_as_the_app_starts_again() {
    if is_again() {
        runlog::start();
        panic!("no such tile: 7");
    }
    let dir = temp_dir("run-log-panic");
    for _ in 0..2 {
        let out = again("a_panic_is_there_with_its_place_and_why_as_the_app_starts_again", &dir);
        assert!(!out.status.success());
        // As without the log, it is said on the standard error too.
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("no such tile: 7"),
            "{out:?}"
        );
    }
    let all = lines(&dir);
    let from: Vec<_> = all.iter().map(|line| (line.level, line.from.as_str())).collect();
    let (start, panic) = ((Level::Info, "start"), (Level::Error, "panic"));
    assert_eq!(from, [start, panic, start, panic]);
    assert!(all[1].text.contains("run_log.rs:"), "{}", all[1].text);
    assert!(all[1].text.ends_with("no such tile: 7"), "{}", all[1].text);
    assert_eq!(all[1].at.len(), "2027-01-02T03:04:05.678Z".len());
    assert!(all.is_sorted_by_key(|line| line.at.clone()), "{all:?}");
}

// A panic may be of a conversation's text. std says at most the letter it was cut in.
#[test]
fn a_text_that_was_cut_within_a_letter_is_not_in_the_panic_s_line() {
    if is_again() {
        runlog::start();
        let said = std::hint::black_box("what was said: あ");
        println!("{}", &said[..said.len() - 1]);
        return;
    }
    let dir = temp_dir("run-log-cut");
    let out = again("a_text_that_was_cut_within_a_letter_is_not_in_the_panic_s_line", &dir);
    assert!(!out.status.success(), "{out:?}");
    let all = lines(&dir);
    assert_eq!(all.last().unwrap().from, "panic");
    assert!(all.last().unwrap().text.contains("char boundary"), "{all:?}");
    assert!(all.iter().all(|line| !line.text.contains("what was said")), "{all:?}");
}

// A page and the app of Android are given the line of a panic that `panicked` writes: on a computer gasho-log's own hook
// does, whose place it takes here. Said in the words in which std quotes the text, whether the one of this build does.
#[test]
fn what_a_panic_quotes_of_a_conversation_is_not_in_the_line_that_a_page_or_android_is_given() {
    const TOKEN: &str = "plain-words-that-are-a-token";
    if is_again() {
        runlog::start();
        runlog::hide(TOKEN);
        std::panic::set_hook(Box::new(runlog::panicked));
        for why in [
            "byte index 1 is not a char boundary; it is inside 'あ' (bytes 0..3) of `あの話は社外秘`".to_owned(),
            "begin <= end (4 <= 1) when slicing `what was said`".to_owned(),
            format!("not read with {TOKEN}"),
        ] {
            let ended = std::panic::catch_unwind(|| assert!(why.is_empty(), "{why}"));
            assert!(ended.is_err());
        }
        return;
    }
    let dir = temp_dir("run-log-quoted");
    let out = again(
        "what_a_panic_quotes_of_a_conversation_is_not_in_the_line_that_a_page_or_android_is_given",
        &dir,
    );
    assert!(out.status.success(), "{out:?}");
    let all = lines(&dir);
    let told = [
        "byte index 1 is not a char boundary; it is inside 'あ' (bytes 0..3)",
        "begin <= end (4 <= 1)",
        "not read with …",
    ];
    assert_eq!(all.len(), 1 + told.len(), "{all:?}");
    for (line, why) in all[1..].iter().zip(told) {
        assert_eq!((line.level, line.from.as_str()), (Level::Error, "panic"));
        assert!(
            line.text.contains("run_log.rs:") && line.text.ends_with(&format!(": {why}")),
            "{all:?}"
        );
    }
}

// 完了の条件 9。gpui が出すものは tests/run_log.rs、ファイルの中身を含むものは src/ui/media_tests.rs
#[test]
fn the_warnings_of_the_crates_are_kept_and_what_they_tell_besides_is_not() {
    if is_again() {
        runlog::start();
        // Of a file or a URL it read, for all that is known: where it was told is kept.
        let read = std::hint::black_box("private-project-name");
        log::warn!(target: "usvg::parser", "Mask '{read}' has an invalid size.");
        // Of this app's own crates: they choose what they say.
        log::warn!(target: "gasho_gpui_core::hub", "{} tries", std::hint::black_box(3));
        log::error!(target: "gpui::window", "no window");
        log::warn!(target: "gpui::text_system", "no font");
        log::info!(target: "gpui::window", "what was typed");
        log::debug!(target: "ureq::run", "a header");
        log::trace!(target: "ureq::run", "a body");
        return;
    }
    let dir = temp_dir("run-log-crates");
    let out = again(
        "the_warnings_of_the_crates_are_kept_and_what_they_tell_besides_is_not",
        &dir,
    );
    assert!(out.status.success(), "{out:?}");
    let all = lines(&dir);
    let told: Vec<_> = (all.iter().skip(1))
        .map(|line| (line.level, line.from.as_str(), line.text.as_str()))
        .collect();
    let (_, from, text) = told[0];
    assert!(
        from == "usvg::parser" && text.starts_with("at ") && text.contains("run_log.rs:"),
        "{told:?}"
    );
    assert!(!text.contains("private-project-name"), "{told:?}");
    assert_eq!(
        told[1..],
        [
            (Level::Warn, "gasho_gpui_core::hub", "3 tries"),
            (Level::Error, "gpui::window", "no window"),
            (Level::Warn, "gpui::text_system", "no font"),
        ]
    );
}

// 完了の条件 8 の、つなぎ直せないあいだのこと。切れた理由が残ることは tests/run_log.rs
#[test]
fn why_the_connection_is_gone_is_told_once_until_it_changes_or_is_back() {
    if is_again() {
        runlog::start();
        runlog::link(&Event::Connected);
        runlog::lost("closed (1001)");
        runlog::lost("not opened: refused");
        runlog::lost("not opened: refused");
        runlog::link(&Event::Connected);
        runlog::lost("not opened: refused");
        return;
    }
    let dir = temp_dir("run-log-link");
    let out = again(
        "why_the_connection_is_gone_is_told_once_until_it_changes_or_is_back",
        &dir,
    );
    assert!(out.status.success(), "{out:?}");
    let all = lines(&dir);
    let told: Vec<_> = (all.iter().skip(1))
        .map(|line| (line.level, line.from.as_str(), line.text.as_str()))
        .collect();
    assert_eq!(
        told,
        [
            (Level::Info, "hub", "connected"),
            (Level::Warn, "hub", "disconnected: closed (1001)"),
            (Level::Warn, "hub", "disconnected: not opened: refused"),
            (Level::Info, "hub", "connected"),
            (Level::Warn, "hub", "disconnected: not opened: refused"),
        ]
    );
}

#[test]
fn the_folder_is_the_one_named_or_beside_settings_put_elsewhere_or_the_system_s() {
    let of = |named: &str, config: &str| runlog::folder(Some(named.into()), Some(config.into()), Some("/logs".into()));
    let at = |path: &str| Some(PathBuf::from(path));
    assert_eq!(of("", ""), at("/logs"));
    assert_eq!(runlog::folder(None, None, at("/logs")), at("/logs"));
    let beside = Path::new("/t").join("logs").join(gasho_gpui_core::edition::APP_ID);
    assert_eq!(of("", "/t/gpui.json"), Some(beside));
    assert_eq!(of("/named", "/t/gpui.json"), at("/named"));
    assert_eq!(of("off", "/t/gpui.json"), None);
    assert_eq!(runlog::folder(None, None, None), None);
}

/// What the system says where no one listens, which is not the same everywhere.
fn refused() -> std::io::Error {
    std::io::Error::from_raw_os_error(if cfg!(windows) {
        10061
    } else if cfg!(target_os = "macos") {
        61
    } else {
        111
    })
}

// 4rtofl/Gasho.iOS#50 の完了の条件 1 の、起動したときの最初の確かめのこと。自動で試し直すあいだも、同じ理由は 1 回だけ残る
#[test]
fn why_the_first_check_fails_is_told_once_without_where_it_asked_nor_what_was_answered() {
    const TOKEN: &str = "plain-words-of-a-token";
    const WROTE: &str = "what-the-hub-wrote";
    if is_again() {
        runlog::start();
        let says = |status| Reply::json(status, &format!(r#"{{"error":"{WROTE}"}}"#));
        let no_one = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap();
        let down = Server::start(move |request| match request.route().as_str() {
            "GET /api/health" => says(503),
            _ => says(404),
        });
        let other = Server::start(move |_| says(200));
        let failing = Server::start(move |request| match request.route().as_str() {
            "GET /api/health" => health(1),
            _ => says(500),
        });
        let revoked = Server::start(move |request| match request.route().as_str() {
            "GET /api/health" => health(1),
            _ => says(401),
        });
        let config = temp_dir("run-log-check-config").join("gpui.json");
        let no_one = format!("http://{no_one}");
        for (url, times) in [
            (&no_one, 2),
            (&down.url, 3),
            (&other.url, 2),
            (&failing.url, 2),
            (&revoked.url, 1),
        ] {
            let registered = serde_json::json!({ "server": url, "deviceId": "d1", "token": TOKEN, "name": "desk" });
            fs::write(&config, registered.to_string()).unwrap();
            for _ in 0..times {
                let checked = block_on(connection_controller::check(&agent(), &config, &HubEndpoint::Saved));
                assert!(checked.is_err(), "{url}");
            }
        }
        // A URL that is none is not in the line either.
        let none = HubEndpoint::Url("no-url-at-all".into());
        assert!(block_on(connection_controller::check(&agent(), &config, &none)).is_err());
        return;
    }
    let dir = temp_dir("run-log-check");
    let out = again(
        "why_the_first_check_fails_is_told_once_without_where_it_asked_nor_what_was_answered",
        &dir,
    );
    assert!(out.status.success(), "{out:?}");
    let all: Vec<_> = lines(&dir).into_iter().filter(|line| line.from == "hub").collect();
    assert!(all.iter().all(|line| line.level == Level::Warn), "{all:?}");
    let told: Vec<_> = all.iter().map(|line| line.text.as_str()).collect();
    assert_eq!(told[0], format!("disconnected: not opened: {}", refused()));
    assert_eq!(
        told[1..],
        [
            "disconnected: not opened: HTTP 503",
            "disconnected: not opened: the answer could not be used",
            "disconnected: not opened: HTTP 500",
            "disconnected: not opened: HTTP 401",
            "disconnected: not opened: nothing could be asked",
        ]
    );
    for words in [TOKEN, WROTE, "127.0.0.1", "://", "no-url-at-all"] {
        assert!(!told.iter().any(|text| text.contains(words)), "{words}: {told:?}");
    }
}

// 最初の確かめのあとの、/ws/client と、そのたびに先に聞く /api/health のこと
#[test]
fn why_it_is_not_connected_after_that_is_told_by_its_kind_alone() {
    const TOKEN: &str = "plain-words-of-a-token";
    const WROTE: &str = "what-the-hub-wrote";
    if is_again() {
        runlog::start();
        let says = |status| Reply::json(status, &format!(r#"{{"error":"{WROTE}"}}"#));
        let no_one = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap();
        let down = Server::start(move |_| says(503));
        let other = Server::start(move |_| says(200));
        let refusing = Server::start(move |request| match request.route().as_str() {
            "GET /api/health" => health(1),
            _ => says(502),
        });
        let device = Device {
            device_id: "d1".into(),
            token: TOKEN.into(),
            name: "desk".into(),
        };
        let options = ws::Options {
            min_backoff: Duration::from_millis(20),
            max_backoff: Duration::from_millis(20),
            ..ws::Options::default()
        };
        for url in [&format!("http://{no_one}"), &down.url, &other.url, &refusing.url] {
            let (tell, told) = mpsc::channel();
            let client = ws::Client::start_checked(url, &device, options.clone(), agent(), move |event| {
                tell.send(event).ok();
            });
            let client = client.unwrap();
            // It is tried again.
            for _ in 0..2 {
                while !matches!(
                    told.recv_timeout(Duration::from_secs(30)).expect(url),
                    Event::Reconnecting { .. }
                ) {}
            }
            client.join();
        }
        return;
    }
    let dir = temp_dir("run-log-again");
    let out = again("why_it_is_not_connected_after_that_is_told_by_its_kind_alone", &dir);
    assert!(out.status.success(), "{out:?}");
    let told: Vec<_> = (lines(&dir).into_iter())
        .filter(|line| line.from == "hub")
        .map(|line| line.text)
        .collect();
    assert_eq!(
        told,
        [
            format!("disconnected: not opened: {}", refused()),
            "disconnected: not opened: HTTP 503".into(),
            "disconnected: not opened: the answer could not be used".into(),
            "disconnected: not opened: HTTP 502".into(),
        ]
    );
}
