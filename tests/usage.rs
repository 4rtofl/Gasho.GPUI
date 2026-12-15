// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui::state::{
    CodexLimitWindow, CodexLimits, DbWriteFailure, MachineInfo, MachineMemory, MachineUsage, PlanLimits, PlanUsage,
    PlanUsageWindow, SessionInfo, UsageWindow,
};
use gasho_gpui::usage::{
    LimitKind, Tone, account_usage_line, clamp_percent, codex_limit_rows, codex_plan_name, db_write_warning,
    elapsed_time, elapsed_time_changes, footer_rows, iso_time, limit_rows, memory_amount, memory_percent, parse_iso,
    relative_time, relative_time_changes, relative_time_changes_in, relative_time_in, reset_label, session_limit_rows,
    short_tokens, span_name, tone,
};

#[test]
fn shares_are_whole_and_colored_by_how_near_the_limit_they_are() {
    assert_eq!(clamp_percent(32.9), 32);
    assert_eq!(clamp_percent(120.), 100);
    assert_eq!(clamp_percent(-1.), 0);
    assert_eq!(
        [tone(69.), tone(70.), tone(90.)],
        [Tone::Normal, Tone::Warn, Tone::Danger]
    );
}

#[test]
fn tokens_are_short() {
    assert_eq!(short_tokens(999), "999");
    assert_eq!(short_tokens(64_000), "64k");
    assert_eq!(short_tokens(1_260), "1.3k");
    assert_eq!(short_tokens(200_000), "200k");
    assert_eq!(short_tokens(1_200_000), "1.2M");
}

#[test]
fn memory_is_a_share_and_an_amount() {
    const GB: f64 = 1024. * 1024. * 1024.;
    let memory = MachineMemory {
        total: 32. * GB,
        used: 17. * GB,
    };
    assert_eq!(memory_percent(&memory), 53);
    assert_eq!(memory_amount(&memory), "17.0 / 32.0 GB");
}

fn window(percent: f64, resets_at: Option<f64>) -> Option<PlanUsageWindow> {
    Some(PlanUsageWindow { percent, resets_at })
}

#[test]
fn the_newer_of_what_was_read_and_what_a_reply_reported_is_shown() {
    let read = PlanUsage {
        at: 1000.,
        available: true,
        five_hour: window(10., None),
        seven_day: window(20., None),
        seven_day_sonnet: window(5., None),
        ..PlanUsage::default()
    };
    let reported = PlanLimits {
        five_hour: Some(UsageWindow {
            percent: 28.,
            resets_at: 9000.,
        }),
        seven_day: None,
        at: 2000.,
    };
    let rows = limit_rows(Some(&read), Some(&reported)).unwrap();
    let shown: Vec<(LimitKind, f64)> = rows.iter().map(|r| (r.kind, r.percent)).collect();
    assert_eq!(
        shown,
        [
            (LimitKind::FiveHour, 28.),
            (LimitKind::SevenDay, 20.),
            (LimitKind::SevenDaySonnet, 5.)
        ]
    );
    let footer: Vec<&str> = footer_rows(&rows, 0.).iter().map(|r| r.short.as_str()).collect();
    assert_eq!(footer, ["5時間", "週"]);
    // Reset since: no longer in the footer.
    assert_eq!(footer_rows(&rows, 10_000.).len(), 1);
    assert_eq!(limit_rows(None, None), None);
}

#[test]
fn times_are_said_from_now() {
    assert_eq!(relative_time(0., 30_000.), "たった今");
    assert_eq!(relative_time(0., 120_000.), "2 分前");
    assert_eq!(relative_time(0., 3. * 3_600_000.), "3 時間前");
    assert_eq!(reset_label(0., 1.), "リセット済み");
    assert_eq!(reset_label(133. * 60_000., 0.), "2 時間 13 分後にリセット");
}

// gasho-web's `relativeTime`: from 45 seconds, rounded; past a day, the days of the calendar here.
#[test]
fn times_are_said_as_the_web_says_them() {
    const JST: i64 = 9 * 3600;
    let minute = 60_000.;
    let hour = 60. * minute;
    // 2026-12-19 08:00 in Japan.
    let now = 1_797_634_800_000.;
    let said = |at: f64| relative_time_in(at, now, JST);
    assert_eq!(said(now - 44_000.), "たった今");
    assert_eq!(said(now + 30_000.), "たった今");
    assert_eq!(said(now - 45_000.), "1 分前");
    assert_eq!(said(now - 89_000.), "1 分前");
    assert_eq!(said(now - 90_000.), "2 分前");
    assert_eq!(said(now - 59.6 * minute), "60 分前");
    assert_eq!(said(now - hour), "1 時間前");
    assert_eq!(said(now - 90. * minute), "2 時間前");
    assert_eq!(said(now - 23.6 * hour), "24 時間前");
    assert_eq!(said(now + 2. * minute), "2 分後");
    // 2026-12-17 23:00 is the day before yesterday, though not two days ago.
    assert_eq!(said(now - 25. * hour), "昨日");
    assert_eq!(said(now - 33. * hour), "一昨日");
    assert_eq!(said(now - 3. * 24. * hour), "3 日前");
    // In UTC the same times fall on other days.
    assert_eq!(relative_time_in(now - 33. * hour, now, 0), "昨日");
}

#[test]
fn a_day_is_said_until_midnight() {
    const JST: i64 = 9 * 3600;
    let now = 1_797_634_800_000.;
    let at = now - 25. * 3_600_000.;
    let midnight = 1_797_692_400_000.;
    assert_eq!(relative_time_changes_in(at, now, JST), midnight);
    assert_eq!(relative_time_in(at, midnight - 1., JST), "昨日");
    assert_eq!(relative_time_in(at, midnight, JST), "一昨日");
}

#[test]
fn reads_iso_times() {
    assert_eq!(parse_iso("1970-01-01T00:00:00Z"), Some(0.));
    assert_eq!(parse_iso("2026-01-02T03:04:05.5Z"), Some(1_767_323_045_500.));
    assert_eq!(parse_iso("2026-01-02T12:04:05+09:00"), Some(1_767_323_045_000.));
    assert_eq!(parse_iso("nope"), None);
}

// The page of an instruction just sent has the time it was sent, as gasho-web's `new Date(at).toISOString()`.
#[test]
fn writes_iso_times_as_javascript_does() {
    assert_eq!(iso_time(0.), "1970-01-01T00:00:00.000Z");
    assert_eq!(iso_time(1_767_323_045_500.), "2026-01-02T03:04:05.500Z");
    assert_eq!(iso_time(951_782_400_000.), "2000-02-29T00:00:00.000Z");
    assert_eq!(iso_time(-1.), "1969-12-31T23:59:59.999Z");
    for at in [0., 1_767_323_045_500., 951_782_400_000., 4_102_444_799_999.] {
        assert_eq!(parse_iso(&iso_time(at)), Some(at));
    }
}

#[test]
fn elapsed_time_is_for_what_still_goes_on() {
    const MIN: f64 = 60_000.;
    let say = |ms: f64| elapsed_time(0., ms);
    assert_eq!(say(40_000.), "40秒");
    assert_eq!(say(12. * MIN), "12分");
    assert_eq!(say(60. * MIN), "1時間");
    assert_eq!(say(65. * MIN), "1時間5分");
    assert_eq!(say(48. * 60. * MIN), "2日");
    // A clock that is behind is not a negative time.
    assert_eq!(elapsed_time(10_000., 0.), "0秒");
}

#[test]
fn the_warning_for_a_hub_that_cannot_write_says_since_when_and_why() {
    let failure = DbWriteFailure {
        since: 0.,
        at: 11. * 60_000.,
        error: "disk full".into(),
    };
    let text = db_write_warning(&failure, 12. * 60_000.);
    assert!(text.contains("hub.db"), "{text}");
    assert!(text.contains("12分前から"), "{text}");
    assert!(text.contains("最後の失敗は1 分前"), "{text}");
    assert!(text.ends_with("disk full"), "{text}");
}

fn codex_window(percent: f64, minutes: Option<f64>) -> Option<CodexLimitWindow> {
    Some(CodexLimitWindow {
        percent,
        minutes,
        resets_at: None,
    })
}

#[test]
fn windows_are_named_by_their_length() {
    assert_eq!(span_name(300.), "5時間");
    assert_eq!(span_name(10_080.), "週");
    assert_eq!(span_name(43_200.), "30日");
    assert_eq!(span_name(45.), "45分");
}

#[test]
fn the_limits_of_codexs_plan_follow_the_windows_it_tells() {
    assert!(codex_limit_rows(None).is_empty());
    let paid = CodexLimits {
        primary: codex_window(12., Some(300.)),
        secondary: codex_window(40., Some(10_080.)),
        ..CodexLimits::default()
    };
    let rows = codex_limit_rows(Some(&paid));
    let shown: Vec<(LimitKind, &str, &str)> = rows
        .iter()
        .map(|r| (r.kind, r.label.as_str(), r.short.as_str()))
        .collect();
    assert_eq!(
        shown,
        [
            (LimitKind::FiveHour, "5時間の上限", "5時間"),
            (LimitKind::Window, "週の上限", "週")
        ]
    );
    // The free plan has a single window of 30 days, and Codex may tell no length at all.
    let free = CodexLimits {
        primary: codex_window(3., Some(43_200.)),
        secondary: codex_window(1., None),
        ..CodexLimits::default()
    };
    let rows = codex_limit_rows(Some(&free));
    assert_eq!((rows[0].short.as_str(), rows[0].kind), ("30日", LimitKind::Window));
    assert_eq!(
        (rows[1].label.as_str(), rows[1].short.as_str()),
        ("使用量の上限", "上限")
    );
}

#[test]
fn codexs_plan_is_named_as_chatgpt_names_it() {
    assert_eq!(codex_plan_name(Some("plus")).as_deref(), Some("Plus"));
    assert_eq!(codex_plan_name(Some("prolite")).as_deref(), Some("Pro Lite"));
    assert_eq!(codex_plan_name(Some("newplan")).as_deref(), Some("newplan"));
    assert_eq!(codex_plan_name(Some("unknown")), None);
    assert_eq!(codex_plan_name(None), None);
}

#[test]
fn a_session_shows_the_limits_of_its_own_agent_only() {
    let reported = PlanLimits {
        five_hour: Some(UsageWindow {
            percent: 28.,
            resets_at: 9000.,
        }),
        seven_day: None,
        at: 2000.,
    };
    let codex_limits = CodexLimits {
        primary: codex_window(12., Some(300.)),
        ..CodexLimits::default()
    };
    let claude_session = SessionInfo {
        limits: Some(reported.clone()),
        ..SessionInfo::default()
    };
    // What another session of the machine reported is the Claude.ai plan's: a Codex session does not show it.
    let codex_session = SessionInfo {
        agent: Some("codex".into()),
        codex_limits: Some(codex_limits.clone()),
        ..SessionInfo::default()
    };
    let machine = MachineInfo {
        sessions: vec![claude_session.clone(), codex_session.clone()],
        ..MachineInfo::default()
    };
    let claude_rows = session_limit_rows(&machine, &claude_session, None);
    assert_eq!(claude_rows.iter().map(|r| r.percent).collect::<Vec<_>>(), [28.]);
    let codex_rows = session_limit_rows(&machine, &codex_session, None);
    assert_eq!(codex_rows.iter().map(|r| r.percent).collect::<Vec<_>>(), [12.]);
    // Claude Code's session does not show Codex's limits either, and a Codex session without any shows none.
    let claude_with_codex = SessionInfo {
        codex_limits: Some(codex_limits),
        ..SessionInfo::default()
    };
    assert!(session_limit_rows(&MachineInfo::default(), &claude_with_codex, None).is_empty());
    let bare = SessionInfo {
        agent: Some("codex".into()),
        ..SessionInfo::default()
    };
    assert!(session_limit_rows(&machine, &bare, None).is_empty());
}

fn reported(percent: f64, at: f64) -> Option<PlanLimits> {
    Some(PlanLimits {
        five_hour: Some(UsageWindow {
            percent,
            resets_at: 9000.,
        }),
        seven_day: None,
        at,
    })
}

#[test]
fn a_session_shows_the_limits_reported_with_its_own_account() {
    let machine: MachineInfo = serde_json::from_value(serde_json::json!({
        "id": "m1", "name": "desk", "connected": true,
        "accounts": {"claude": {"accounts": [
            {"id": "home", "status": "available", "default": true},
            {"id": "a1", "status": "available", "default": false},
        ]}},
    }))
    .unwrap();
    let session = |id: &str, account: Option<&str>, limits| SessionInfo {
        session_id: id.into(),
        account: account.map(Into::into),
        limits,
        ..SessionInfo::default()
    };
    let machine = MachineInfo {
        sessions: vec![
            session("older", None, reported(10., 1000.)),
            session("home", Some("home"), reported(20., 2000.)),
            session("work", Some("a1"), reported(80., 3000.)),
        ],
        ..machine
    };
    let percents = |s: &SessionInfo| {
        session_limit_rows(&machine, s, None)
            .iter()
            .map(|r| r.percent)
            .collect::<Vec<_>>()
    };
    // A session that names no account runs with the default one.
    assert_eq!(percents(&session("new", None, None)), [20.]);
    assert_eq!(percents(&session("new", Some("home"), None)), [20.]);
    assert_eq!(percents(&session("new", Some("a1"), None)), [80.]);
    assert!(percents(&session("new", Some("a2"), None)).is_empty());
}

#[test]
fn an_account_s_usage_is_one_line_of_its_limits() {
    let claude = MachineUsage {
        usage: Some(PlanUsage {
            available: true,
            five_hour: Some(PlanUsageWindow {
                percent: 12.4,
                resets_at: None,
            }),
            seven_day: Some(PlanUsageWindow {
                percent: 40.,
                resets_at: None,
            }),
            seven_day_sonnet: Some(PlanUsageWindow {
                percent: 5.,
                resets_at: None,
            }),
            ..PlanUsage::default()
        }),
        ..MachineUsage::default()
    };
    assert_eq!(
        account_usage_line(Some(&claude), "claude", 0.).as_deref(),
        Some("5時間 12% · 週 40%")
    );
    let codex = MachineUsage {
        codex: Some(CodexLimits {
            primary: codex_window(30., Some(300.)),
            secondary: codex_window(55., Some(10_080.)),
            ..CodexLimits::default()
        }),
        ..MachineUsage::default()
    };
    assert_eq!(
        account_usage_line(Some(&codex), "codex", 0.).as_deref(),
        Some("5時間 30% · 週 55%")
    );
    assert_eq!(account_usage_line(Some(&codex), "claude", 0.), None);
    assert_eq!(account_usage_line(None, "claude", 0.), None);
}

// gasho-web's `shownPercent`: a limit reset since it was read is left out, until it is read again; none at all once
// each has been.
#[test]
fn an_account_s_usage_leaves_out_the_limits_reset_since() {
    let claude = MachineUsage {
        usage: Some(PlanUsage {
            available: true,
            five_hour: Some(PlanUsageWindow {
                percent: 87.,
                resets_at: Some(1_000.),
            }),
            seven_day: Some(PlanUsageWindow {
                percent: 40.,
                resets_at: Some(5_000.),
            }),
            ..PlanUsage::default()
        }),
        ..MachineUsage::default()
    };
    let line = |now| account_usage_line(Some(&claude), "claude", now);
    assert_eq!(line(999.).as_deref(), Some("5時間 87% · 週 40%"));
    assert_eq!(line(1_000.).as_deref(), Some("週 40%"));
    assert_eq!(line(5_000.), None);
}

#[test]
fn a_time_reads_the_same_until_it_is_said_to_change() {
    let at = 1_000_000.;
    let mut now = at - 5_000.;
    while now < at + 3. * 86_400_000. {
        for (label, changes) in [
            (
                relative_time as fn(f64, f64) -> String,
                relative_time_changes as fn(f64, f64) -> f64,
            ),
            (elapsed_time, elapsed_time_changes),
        ] {
            let change = changes(at, now);
            assert!(change > now);
            assert_eq!(label(at, change - 1.), label(at, now), "{now} until {change}");
            assert_ne!(label(at, change), label(at, now), "{now} at {change}");
        }
        now += 7_919.;
    }
}
