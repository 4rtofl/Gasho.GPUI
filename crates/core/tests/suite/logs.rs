// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The messages that read a log, and how far it was read (4rtofl/Gasho.GPUI#1258), in the order of what it asks: a test
//! named `cN_…` is of its condition N.

#![cfg(feature = "canary")]

use gasho_gpui_core::calendar::days_from_civil;
use gasho_gpui_core::state::{ClientToHub, HubToClient, MachineInfo, Machines, SenjuInfo, ServerInfo};
use gasho_gpui_core::trial::logs::{
    At, DAYS, Failure, Filters, LogLevel, LogLine, LogPage, LogRefusal, MOST_WORDS, Reading, Standing, command, days,
    exported, file_name, programs, sources, written,
};
use gasho_gpui_core::trial::machines::Part;
use serde_json::{Value, json};

/// Japan's clock.
fn jst(_: i64) -> i64 {
    9 * 3600
}

/// 2027-01-02 12:04:05.678 on [`jst`].
const AT: i64 = 1_798_859_045_678;

fn daemon() -> Part {
    Part::Daemon("m1".into())
}

fn page(value: Value) -> LogPage {
    let mut message = json!({"type": "log.page", "requestId": "r1", "lines": []});
    message
        .as_object_mut()
        .expect("fields")
        .extend(value.as_object().expect("fields").clone());
    match serde_json::from_value(message).expect("a message") {
        HubToClient::LogPage(page) => *page,
        message => panic!("another message: {message:?}"),
    }
}

fn lines(texts: &[&str]) -> Value {
    (texts.iter())
        .map(|text| json!({"at": AT, "level": "info", "text": text}))
        .collect()
}

/// What is asked for, as it is sent.
fn asked(filters: &Filters, part: &Part, cursor: Option<&str>) -> Value {
    let ask = filters.ask(part, "r1".into(), cursor, jst);
    serde_json::to_value(ClientToHub::LogGet(ask)).expect("JSON")
}

fn texts(reading: &Reading) -> Vec<&str> {
    reading.lines().iter().map(|line| line.text.as_str()).collect()
}

/// A log of which the page `value` was asked for, and came.
fn take(reading: &mut Reading, value: Value) {
    reading.asked("r1".into());
    assert!(reading.take(&page(value)).is_some());
}

#[test]
fn c1_a_page_is_asked_for_by_whose_log_it_is() {
    let none = Filters::default();
    assert_eq!(
        asked(&none, &daemon(), None),
        json!({"type": "log.get", "requestId": "r1", "target": "daemon", "machine": "m1", "limit": 200})
    );
    assert_eq!(
        asked(&none, &Part::Hub, None),
        json!({"type": "log.get", "requestId": "r1", "target": "hub", "limit": 200})
    );
    assert_eq!(
        asked(&none, &Part::Senju("s1".into()), None),
        json!({"type": "log.get", "requestId": "r1", "target": "senju", "device": "s1", "limit": 200})
    );
}

#[test]
fn c1_a_page_is_read_with_all_it_tells() {
    let page = page(json!({
        "lines": [
            {"at": AT, "level": "warn", "source": "hub", "text": "late\nby 3 s", "later": 1},
            {"at": AT, "level": "a level of later", "text": "left out"},
            {"at": AT - 1, "level": "debug", "text": "one"}
        ],
        "cursor": "20270102.3.17", "skipped": 2
    }));
    assert_eq!(
        page.lines,
        [
            LogLine {
                at: AT,
                level: LogLevel::Warn,
                source: Some("hub".into()),
                text: "late\nby 3 s".into(),
            },
            LogLine {
                at: AT - 1,
                level: LogLevel::Debug,
                source: None,
                text: "one".into(),
            },
        ]
    );
    assert_eq!((page.cursor.as_deref(), page.skipped), (Some("20270102.3.17"), 2));
    assert_eq!((page.error, page.reason), (None, None));
}

#[test]
fn c1_a_line_is_written_as_the_command_writes_it() {
    let line = |at, level, source: Option<&str>, text: &str| LogLine {
        at,
        level,
        source: source.map(str::to_owned),
        text: text.into(),
    };
    let (text, level) = written(&line(AT, LogLevel::Warn, Some("hub"), "文"), jst);
    assert_eq!(text, "2027-01-02 12:04:05.678 warn hub: 文");
    assert_eq!(&text[level], "warn");
    let (text, level) = written(&line(AT, LogLevel::Error, None, "one:\ttwo"), |_| 0);
    assert_eq!(text, "2027-01-02 03:04:05.678 error one:\ttwo");
    assert_eq!(&text[level], "error");
    // As a terminal shows it: the lines after the first set in, and nothing that a terminal acts on.
    let (text, _) = written(&line(AT, LogLevel::Debug, Some("pty"), "one\r\ntwo \u{1b}[31m"), jst);
    assert_eq!(text, "2027-01-02 12:04:05.678 debug pty: one\n    two \u{fffd}[31m");
}

#[test]
fn c2_the_page_after_goes_on_from_where_the_one_before_ended() {
    let mut reading = Reading::default();
    assert_eq!((reading.at(), reading.cursor()), (&At::Wanted, None));
    take(&mut reading, json!({"lines": lines(&["3", "2"]), "cursor": "a"}));
    assert_eq!((reading.at(), reading.cursor()), (&At::More, Some("a")));
    assert_eq!(
        asked(&Filters::default(), &daemon(), reading.cursor())["cursor"],
        json!("a")
    );
    assert!(reading.go_on());
    assert_eq!(reading.at(), &At::Wanted);
    take(&mut reading, json!({"lines": lines(&["1"])}));
    assert_eq!(texts(&reading), ["3", "2", "1"]);
    assert_eq!(reading.at(), &At::End);
    assert!(!reading.go_on(), "there is nothing older");
}

#[test]
fn c2_pages_with_no_line_are_gone_on_from_eight_times() {
    let mut reading = Reading::default();
    let mut pages = 0;
    let mut empty = || {
        pages += 1;
        json!({"cursor": format!("c{pages}")})
    };
    for _ in 0..8 {
        take(&mut reading, empty());
        assert_eq!(reading.at(), &At::Wanted, "by itself");
    }
    take(&mut reading, empty());
    assert_eq!(reading.at(), &At::Searched);
    // The person goes on: eight more.
    assert!(reading.go_on());
    for _ in 0..8 {
        take(&mut reading, empty());
        assert_eq!(reading.at(), &At::Wanted);
    }
    // One with a line has them counted anew.
    take(&mut reading, json!({"cursor": "b", "lines": lines(&["1"])}));
    assert_eq!(reading.at(), &At::More);
    reading.go_on();
    take(&mut reading, empty());
    assert_eq!(reading.at(), &At::Wanted);
    // An empty one that ends the log ends it.
    take(&mut reading, json!({}));
    assert_eq!(reading.at(), &At::End);
}

/// It would be asked for again and again otherwise, without an end.
#[test]
fn c2_a_page_that_goes_no_further_than_the_one_asked_for_ends_it_as_unreadable() {
    let mut reading = Reading::default();
    take(&mut reading, json!({"lines": lines(&["2"]), "cursor": "a"}));
    for told in [
        json!({"cursor": "a"}),
        json!({"cursor": "a", "lines": lines(&["1"]), "skipped": 3}),
    ] {
        assert!(reading.go_on());
        take(&mut reading, told.clone());
        assert_eq!(reading.at(), &At::Failed(Failure::Unreadable), "{told}");
        assert_eq!(
            (texts(&reading), reading.skipped(), reading.cursor()),
            (vec!["2"], 0, Some("a")),
            "{told}"
        );
    }
    // Tried again by the person, it goes on as it goes further.
    assert!(reading.go_on());
    take(&mut reading, json!({"cursor": "b", "lines": lines(&["1"])}));
    assert_eq!((texts(&reading), reading.at()), (vec!["2", "1"], &At::More));
}

#[test]
fn c3_what_is_shown_is_asked_for_by_level_words_and_days() {
    let day = days_from_civil(2027, 1, 2);
    let mut filters = Filters::default();
    assert!(!filters.any());
    filters.level = Some(LogLevel::Warn);
    filters.set_words("  Timed Out ");
    filters.set_since(Some(day - 1));
    filters.set_until(Some(day));
    assert!(filters.any());
    let sent = asked(&filters, &daemon(), None);
    assert_eq!((&sent["level"], &sent["text"]), (&json!("warn"), &json!("Timed Out")));
    // The midnights that start the first day and end the last, where the app runs.
    let midnight = days_from_civil(2027, 1, 1) * 86_400_000 - 9 * 3_600_000;
    assert_eq!(sent["since"], json!(midnight));
    assert_eq!(sent["until"], json!(midnight + 2 * 86_400_000));

    filters.set_words(" ");
    filters.set_since(None);
    let sent = asked(&filters, &daemon(), None);
    assert!(sent.get("text").is_none() && sent.get("since").is_none(), "{sent}");
    filters.set_words(&"あ".repeat(MOST_WORDS + 1));
    assert_eq!(filters.words().chars().count(), MOST_WORDS);
}

/// Where the clock goes an hour on in a day, that day is an hour shorter.
#[test]
fn c3_a_day_is_as_long_as_the_clock_has_it() {
    /// An hour on from 2027-03-14 2:00 on a clock 5 hours west of UTC.
    fn summer(at: i64) -> i64 {
        let change = days_from_civil(2027, 3, 14) * 86_400_000 + 7 * 3_600_000;
        if at < change { -5 * 3600 } else { -4 * 3600 }
    }
    let day = days_from_civil(2027, 3, 14);
    let mut filters = Filters::default();
    filters.set_since(Some(day));
    filters.set_until(Some(day));
    let ask = filters.ask(&Part::Hub, "r1".into(), None, summer);
    let (since, until) = (ask.since.expect("a start"), ask.until.expect("an end"));
    assert_eq!(since, day * 86_400_000 + 5 * 3_600_000);
    assert_eq!(until - since, 23 * 3_600_000);
}

#[test]
fn c3_the_first_day_is_never_after_the_last() {
    let mut filters = Filters::default();
    filters.set_until(Some(10));
    filters.set_since(Some(12));
    assert_eq!((filters.since(), filters.until()), (Some(12), Some(12)));
    filters.set_until(Some(9));
    assert_eq!((filters.since(), filters.until()), (Some(9), Some(9)));
    filters.set_until(None);
    filters.set_since(Some(20));
    assert_eq!((filters.since(), filters.until()), (Some(20), None));
}

#[test]
fn c3_the_days_to_pick_are_those_a_log_is_kept_for() {
    let days = days(AT, jst);
    assert_eq!(days[0], days_from_civil(2027, 1, 2));
    assert_eq!(days.len() as i64, DAYS + 1);
    assert_eq!(days[DAYS as usize], days_from_civil(2026, 12, 3));
}

/// As where another log is picked, or another filter, before the answer came.
#[test]
fn c3_an_answer_to_what_is_no_longer_asked_for_is_passed_over() {
    let mut reading = Reading::default();
    assert_eq!(reading.take(&page(json!({"lines": lines(&["old"])}))), None, "none was");
    reading.asked("r2".into());
    assert_eq!(reading.take(&page(json!({"lines": lines(&["old"])}))), None);
    assert_eq!((texts(&reading).len(), reading.at()), (0, &At::Asked("r2".into())));
    take(&mut reading, json!({"lines": lines(&["new"]), "cursor": "a"}));
    assert_eq!(
        reading.take(&page(json!({"lines": lines(&["twice"])}))),
        None,
        "once alone"
    );
    assert_eq!(texts(&reading), ["new"]);
}

#[test]
fn c4_the_lines_read_are_exported_as_the_command_prints_them() {
    let mut reading = Reading::default();
    take(
        &mut reading,
        json!({"lines": [
            {"at": AT, "level": "error", "source": "db", "text": "last"},
            {"at": AT - 1000, "level": "info", "text": "first"}
        ]}),
    );
    assert_eq!(
        exported(reading.lines(), jst),
        "2027-01-02 12:04:04.678 info first\n2027-01-02 12:04:05.678 error db: last\n"
    );
    assert_eq!(file_name(&daemon(), AT, jst), "gasho-daemon-2027-01-02.log");
    assert_eq!(file_name(&Part::Hub, AT, jst), "gasho-hub-2027-01-02.log");
}

/// One working server as gasho-hub tells of it, one more that says nothing of its log, a relay server and a Senju.
fn machines(relay: bool) -> Machines {
    let machine = |value: Value| -> MachineInfo { serde_json::from_value(value).expect("a working server") };
    let senju: SenjuInfo = serde_json::from_value(json!({
        "id": "s1", "name": "desk", "connected": true, "canReadLogs": true
    }))
    .expect("a Senju");
    let server: ServerInfo = serde_json::from_value(json!({"version": "1", "canReadLogs": relay})).expect("a server");
    let mut machines = Machines::default();
    machines.list = vec![
        machine(json!({"id": "m1", "name": "box", "connected": true, "canReadLogs": true, "sessions": []})),
        machine(json!({"id": "m2", "name": "old", "connected": true, "sessions": []})),
        machine(json!({"id": "m3", "name": "away", "connected": false, "sessions": []})),
    ]
    .into();
    machines.senju = Some(vec![senju]);
    machines.server = Some(server);
    machines
}

#[test]
fn c5_one_that_does_not_say_so_is_outdated_and_c6_one_not_connected_is_offline() {
    let standings = |online, direct, relay| -> Vec<(String, Standing)> {
        (sources(&machines(relay), online, direct).into_iter())
            .map(|source| (source.name, source.standing))
            .collect()
    };
    let (ready, offline, outdated) = (Standing::Ready, Standing::Offline, Standing::Outdated);
    let named = |standings: [Standing; 5]| -> Vec<(String, Standing)> {
        [
            "box・Daemon",
            "old・Daemon",
            "away・Daemon",
            "中継サーバー",
            "desk・Senju",
        ]
        .map(str::to_owned)
        .into_iter()
        .zip(standings)
        .collect()
    };
    assert_eq!(
        standings(true, false, true),
        named([ready, outdated, offline, ready, ready])
    );
    assert_eq!(standings(true, false, false)[3].1, outdated);
    assert_eq!(standings(false, false, true), named([offline; 5]), "gasho-hub is gone");
    // Connected to gasho-daemon itself, there is its log alone.
    assert_eq!(standings(true, true, false).len(), 3);
    assert!(
        sources(&Machines::default(), true, false).is_empty(),
        "before gasho-hub told of any"
    );
}

#[test]
fn c5_what_is_to_be_updated_is_the_one_asked_and_the_gasho_hub_between() {
    let senju = Part::Senju("s1".into());
    assert_eq!(programs(&daemon(), false), ["gasho-daemon", "中継サーバー"]);
    assert_eq!(programs(&senju, false), ["gasho-senju", "中継サーバー"]);
    assert_eq!(programs(&Part::Hub, false), ["中継サーバー"]);
    assert_eq!(programs(&daemon(), true), ["gasho-daemon"]);
}

#[test]
fn c6_why_a_log_is_not_read_is_told_apart() {
    for (told, why) in [
        (json!({"reason": "offline", "error": "x"}), Failure::Offline),
        (json!({"reason": "unsupported"}), Failure::Outdated),
        (json!({"reason": "off"}), Failure::Off),
        (json!({"reason": "timeout"}), Failure::NoAnswer),
        (json!({"reason": "invalid"}), Failure::Unreadable),
        (json!({"reason": "unreadable"}), Failure::Unreadable),
        (json!({"reason": "one of later", "error": "x"}), Failure::Unreadable),
    ] {
        let mut reading = Reading::default();
        take(&mut reading, json!({"lines": lines(&["1"]), "cursor": "a"}));
        reading.go_on();
        take(&mut reading, told.clone());
        assert_eq!(reading.at(), &At::Failed(why), "{told}");
        // What was read stays, and what failed is tried again from there.
        assert_eq!((texts(&reading), reading.cursor()), (vec!["1"], Some("a")));
        assert!(reading.go_on());
        assert_eq!(reading.at(), &At::Wanted);
    }
    assert_eq!(page(json!({"reason": "off"})).reason, Some(LogRefusal::Off));
}

#[test]
fn c6_what_was_asked_for_as_the_connection_went_is_asked_for_again() {
    let mut reading = Reading::default();
    reading.asked("r1".into());
    reading.cut_off();
    assert_eq!(reading.at(), &At::Wanted);
    assert_eq!(reading.take(&page(json!({"lines": lines(&["late"])}))), None);
    for reason in ["offline", "timeout", "unreadable", "unsupported", "off"] {
        take(&mut reading, json!({"reason": reason}));
        reading.cut_off();
        assert_eq!(reading.at(), &At::Wanted, "{reason}: it may be another by then");
    }
    // What is there stays as it is.
    take(&mut reading, json!({"lines": lines(&["1"]), "cursor": "a"}));
    reading.cut_off();
    assert_eq!(reading.at(), &At::More);
}

#[test]
fn c6_where_no_answer_comes_it_gives_up_on_that_one_alone() {
    let mut reading = Reading::default();
    reading.asked("r1".into());
    assert!(!reading.give_up("r0"));
    assert!(reading.give_up("r1"));
    assert_eq!(reading.at(), &At::Failed(Failure::NoAnswer));
    assert!(!reading.give_up("r1"));
}

#[test]
fn c7_the_command_at_a_terminal_is_named_by_the_program() {
    assert_eq!(command(&Part::Hub), "gasho-hub logs");
    assert_eq!(command(&daemon()), "gasho-daemon logs");
}
