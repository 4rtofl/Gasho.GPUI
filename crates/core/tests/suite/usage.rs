// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui_core::i18n::{ENGLISH, use_language_on_this_thread};
use gasho_gpui_core::state::{
    AntigravityUsage, AntigravityUsageGroup, CodexLimitWindow, CodexLimits, DbWriteFailure, MachineInfo, MachineMemory,
    MachineUsage, ModelUsageWindow, PlanLimits, PlanUsage, PlanUsageWindow, SessionInfo, UsageWindow,
};
use gasho_gpui_core::usage::{
    LimitKind, LimitSource, LimitsView, Tone, account_usage_line, antigravity_rows, antigravity_usage_lines,
    clamp_percent, codex_limit_rows, codex_plan_name, db_write_warning, elapsed_time, elapsed_time_changes,
    footer_rows, iso_time, limits_view, memory_amount, memory_percent, on_claude_plan, parse_iso, relative_time,
    relative_time_changes, relative_time_changes_in, relative_time_in, reset_label, reset_label_in, session_limit_rows,
    short_reset_in, short_tokens, span_name, tone,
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
    let view = limits_view(Some(&read), Some(&reported)).unwrap();
    let rows = view.rows();
    let shown: Vec<(LimitKind, f64)> = rows.iter().map(|r| (r.kind, r.percent)).collect();
    assert_eq!(
        shown,
        [
            (LimitKind::FiveHour, 28.),
            (LimitKind::SevenDay, 20.),
            (LimitKind::SevenDaySonnet, 5.)
        ]
    );
    let footer: Vec<(String, u32)> = footer_rows(rows, 0.)
        .iter()
        .map(|(r, percent)| (r.short_label(false), *percent))
        .collect();
    assert_eq!(footer, [("5時間".to_owned(), 28), ("週".to_owned(), 20)]);
    // Reset since: no longer in the footer.
    assert_eq!(footer_rows(rows, 10_000.).len(), 1);
    assert_eq!(limits_view(None, None), None);
}

// gasho-web's `limitsView`: the status line has no limits of single models, so those read before stay with their time.
#[test]
fn limits_say_where_they_come_from_and_when_the_older_were_read() {
    let read = PlanUsage {
        at: 1000.,
        available: true,
        five_hour: window(10., None),
        seven_day: window(20., None),
        seven_day_sonnet: window(5., None),
        models: vec![ModelUsageWindow {
            name: "Fable".into(),
            percent: 7.,
            resets_at: None,
        }],
        ..PlanUsage::default()
    };
    let newer = PlanLimits {
        five_hour: Some(UsageWindow {
            percent: 28.,
            resets_at: 9000.,
        }),
        seven_day: None,
        at: 2000.,
    };
    let Some(LimitsView::Shown { source, at, rows }) = limits_view(Some(&read), Some(&newer)) else {
        panic!("limits to show");
    };
    assert_eq!((source, at), (LimitSource::StatusLine, 2000.));
    let times: Vec<(LimitKind, Option<f64>)> = rows.iter().map(|r| (r.kind, r.at)).collect();
    assert_eq!(
        times,
        [
            (LimitKind::FiveHour, None),
            (LimitKind::SevenDay, Some(1000.)),
            (LimitKind::SevenDaySonnet, Some(1000.)),
            (LimitKind::Model, Some(1000.)),
        ]
    );
    assert_eq!(rows[3].label, "週の上限（Fable）");
    // Read after the reply: all of it is Claude.ai's, of one time.
    let older = PlanLimits {
        at: 500.,
        ..newer.clone()
    };
    let Some(LimitsView::Shown { source, at, rows }) = limits_view(Some(&read), Some(&older)) else {
        panic!("limits to show");
    };
    assert_eq!((source, at), (LimitSource::Usage, 1000.));
    assert!(rows.iter().all(|r| r.at.is_none()));
    assert_eq!(rows[0].percent, 10.);
    // Not on a plan get_usage can read: the status line's, if a reply told them; else none at all.
    let unread = PlanUsage {
        at: 3000.,
        available: false,
        ..PlanUsage::default()
    };
    assert_eq!(limits_view(Some(&unread), None), Some(LimitsView::NoPlan));
    let Some(LimitsView::Shown { source, rows, .. }) = limits_view(Some(&unread), Some(&newer)) else {
        panic!("limits to show");
    };
    assert_eq!(source, LimitSource::StatusLine);
    assert!(rows.iter().all(|r| r.at.is_none()));
}

// gasho-web's `shortLabel`.
#[test]
fn the_footer_names_each_limit_shortly() {
    let read = PlanUsage {
        available: true,
        five_hour: window(10., None),
        seven_day: window(20., None),
        seven_day_sonnet: window(5., None),
        models: vec![ModelUsageWindow {
            name: "Fable".into(),
            percent: 7.,
            resets_at: None,
        }],
        ..PlanUsage::default()
    };
    let view = limits_view(Some(&read), None).unwrap();
    let names = |phone: bool| -> Vec<String> { view.rows().iter().map(|r| r.short_label(phone)).collect() };
    assert_eq!(names(false), ["5時間", "週", "Sonnet 週", "Fable 週"]);
    assert_eq!(names(true), ["5h", "週", "Sonnet", "Fable"]);
    let codex = codex_limit_rows(Some(&CodexLimits {
        primary: codex_window(3., Some(43_200.)),
        secondary: codex_window(1., None),
        ..CodexLimits::default()
    }));
    let codex: Vec<String> = codex.iter().map(|r| r.short_label(true)).collect();
    assert_eq!(codex, ["30日", "上限"]);
}

// gasho-web's `resetLabel` and `shortReset`, in Japan's time.
#[test]
fn resets_are_said_by_the_clock() {
    const JST: i64 = 9 * 3600;
    // 2026-11-18 (Wed) 10:00 JST.
    let now = 1_794_963_600_000.;
    let minute = 60_000.;
    let five_pm = 1_794_988_800_000.;
    assert_eq!(reset_label_in(five_pm, now, JST), "17:00 にリセット");
    // Claude.ai gives 13:59:59.7 for 14:00.
    assert_eq!(reset_label_in(1_794_977_999_700., now, JST), "14:00 にリセット");
    // 2026-11-19 (Thu) 9:05: the hour is not padded.
    assert_eq!(
        reset_label_in(1_795_046_700_000., now, JST),
        "11月19日（木）9:05 にリセット"
    );
    assert_eq!(reset_label_in(now, now, JST), "リセット済み");
    assert_eq!(reset_label(0., 1.), "リセット済み");

    assert_eq!(
        short_reset_in(LimitKind::FiveHour, now + 120. * minute, now, JST),
        "2h00m 後"
    );
    assert_eq!(
        short_reset_in(LimitKind::FiveHour, now + 133. * minute, now, JST),
        "2h13m 後"
    );
    assert_eq!(short_reset_in(LimitKind::SevenDay, five_pm, now, JST), "17:00 まで");
    // 2026-11-29 17:00.
    assert_eq!(
        short_reset_in(LimitKind::SevenDay, 1_795_939_200_000., now, JST),
        "11/29 まで"
    );
    assert_eq!(
        short_reset_in(LimitKind::Window, 1_795_939_200_000., now, JST),
        "11/29 まで"
    );
}

// gasho-web's `shownPercent`: a share read before a reset no longer holds after it.
#[test]
fn a_limit_shows_no_share_once_reset() {
    let rows = codex_limit_rows(Some(&CodexLimits {
        primary: Some(CodexLimitWindow {
            percent: 41.6,
            minutes: Some(300.),
            resets_at: Some(5000.),
        }),
        ..CodexLimits::default()
    }));
    assert_eq!(rows[0].shown_percent(4999.), Some(41));
    assert_eq!(rows[0].shown_percent(5000.), None);
}

// A session of an API connection (4rtofl/Gasho.Epic#715) has no Claude.ai plan to show the limits of.
#[test]
fn a_session_of_an_api_connection_shows_no_plan() {
    let machine: MachineInfo = serde_json::from_value(serde_json::json!({
        "id": "m1", "name": "desk", "connected": true, "canPickAccount": true,
        "accounts": {"claude": {"accounts": [
            {"id": "home", "status": "available", "default": true},
            {"id": "gw", "status": "available", "default": false, "api": {"name": "Gateway", "model": "m"}},
        ]}},
    }))
    .unwrap();
    let session = |account: Option<&str>| SessionInfo {
        account: account.map(Into::into),
        limits: reported(20., 2000.),
        ..SessionInfo::default()
    };
    assert!(on_claude_plan(&machine, &session(None)));
    assert!(on_claude_plan(&machine, &session(Some("home"))));
    assert!(!on_claude_plan(&machine, &session(Some("gw"))));
    assert!(session_limit_rows(&machine, &session(Some("gw")), None).is_empty());
    let codex = SessionInfo {
        agent: Some("codex".into()),
        ..SessionInfo::default()
    };
    assert!(!on_claude_plan(&machine, &codex));
}

#[test]
fn times_are_said_from_now() {
    assert_eq!(relative_time(0., 30_000.), "たった今");
    assert_eq!(relative_time(0., 120_000.), "2 分前");
    assert_eq!(relative_time(0., 3. * 3_600_000.), "3 時間前");
}

// 4rtofl/Gasho.Epic#1290
#[test]
fn english_says_times_in_the_form_their_number_has() {
    const JST: i64 = 9 * 3600;
    let minute = 60_000.;
    let hour = 60. * minute;
    // 2026-12-19 08:00 in Japan, a Saturday.
    let now = 1_797_634_800_000.;
    use_language_on_this_thread(&ENGLISH);
    let said = |at: f64| relative_time_in(at, now, JST);
    assert_eq!(said(now), "just now");
    assert_eq!(said(now - minute), "1 minute ago");
    assert_eq!(said(now - 2. * minute), "2 minutes ago");
    assert_eq!(said(now - hour), "1 hour ago");
    assert_eq!(said(now - 2. * hour), "2 hours ago");
    assert_eq!(said(now - 25. * hour), "yesterday");
    assert_eq!(said(now - 33. * hour), "2 days ago");
    assert_eq!(said(now - 3. * 24. * hour), "3 days ago");
    assert_eq!(said(now + minute), "in 1 minute");
    assert_eq!(said(now + 2. * minute), "in 2 minutes");
    let elapsed = |ms: f64| elapsed_time(now - ms, now);
    assert_eq!(elapsed(40_000.), "40 sec");
    assert_eq!(elapsed(12. * minute), "12 min");
    assert_eq!(elapsed(hour), "1 hr");
    assert_eq!(elapsed(65. * minute), "1 hr 5 min");
    assert_eq!(elapsed(24. * hour), "1 day");
    assert_eq!(elapsed(48. * hour), "2 days");
    assert_eq!(reset_label_in(now + hour, now, JST), "Resets at 9:00");
    assert_eq!(reset_label_in(now + 25. * hour, now, JST), "Resets Sun, Dec 20 at 9:00");
    assert_eq!([span_name(300.), span_name(43_200.)], ["5-hour", "30-day"]);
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
    for offset in ["+09:00", "+0900", "+9"] {
        assert_eq!(
            parse_iso(&format!("2026-01-02T12:04:05{offset}")),
            Some(1_767_323_045_000.),
            "{offset}"
        );
    }
    assert_eq!(parse_iso("nope"), None);
}

#[test]
fn a_time_with_japanese_in_its_offset_is_not_read() {
    for offset in ["+日本", "+9時", "+09時", "+09:0分", "Z日本"] {
        assert_eq!(parse_iso(&format!("2026-01-02T12:04:05{offset}")), None, "{offset}");
    }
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
    let shown: Vec<(LimitKind, &str, String)> = rows
        .iter()
        .map(|r| (r.kind, r.label.as_str(), r.short_label(false)))
        .collect();
    assert_eq!(
        shown,
        [
            (LimitKind::FiveHour, "5時間の上限", "5時間".to_owned()),
            (LimitKind::Window, "週の上限", "週".to_owned())
        ]
    );
    // The free plan has a single window of 30 days, and Codex may tell no length at all.
    let free = CodexLimits {
        primary: codex_window(3., Some(43_200.)),
        secondary: codex_window(1., None),
        ..CodexLimits::default()
    };
    let rows = codex_limit_rows(Some(&free));
    assert_eq!(
        (rows[0].short_label(false), rows[0].kind),
        ("30日".to_owned(), LimitKind::Window)
    );
    assert_eq!(
        (rows[1].label.as_str(), rows[1].short_label(false)),
        ("使用量の上限", "上限".to_owned())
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

/// What `agy usage` told of an account of Antigravity: the Gemini models' limits, and the others'.
fn agy_usage(gemini: (f64, f64), other: (f64, f64), resets_at: Option<f64>) -> AntigravityUsage {
    let group = |name: &str, model: &str, (five, week): (f64, f64)| AntigravityUsageGroup {
        name: name.into(),
        models: vec![model.into()],
        five_hour: window(five, resets_at),
        weekly: window(week, None),
    };
    AntigravityUsage {
        at: 1.,
        groups: vec![
            group("Gemini Models", "Gemini 4 Neon", gemini),
            group("Claude and GPT models", "Claude Opus 5.5", other),
        ],
    }
}

// gasho-web's `antigravityRows` (4rtofl/Gasho.Epic#1053): the limits of the group of the session's model, or every
// group's, each named, when none has it.
#[test]
fn antigravity_s_limits_are_those_of_the_model_s_group() {
    let usage = agy_usage((12., 40.), (0., 5.), None);
    let own = antigravity_rows(Some(&usage), Some("Gemini 4 Neon"));
    let labels: Vec<_> = own.iter().map(|r| r.label.as_str()).collect();
    assert_eq!(labels, ["5時間の上限（Gemini Models）", "週の上限（Gemini Models）"]);
    let short: Vec<_> = own.iter().map(|r| r.short_label(false)).collect();
    assert_eq!(short, ["5時間", "週"]);
    let all = antigravity_rows(Some(&usage), Some("Another model"));
    let short: Vec<_> = all.iter().map(|r| r.short_label(true)).collect();
    assert_eq!(
        short,
        [
            "Gemini Models 5h",
            "Gemini Models 週",
            "Claude and GPT models 5h",
            "Claude and GPT models 週"
        ]
    );
    assert!(antigravity_rows(None, Some("Gemini 4 Neon")).is_empty());
}

// gasho-web's `antigravityUsageLines`: a line for each group, without a limit reset since, and none where agy told no
// group (not logged in).
#[test]
fn an_account_of_antigravity_s_usage_is_a_line_for_each_group() {
    let known = MachineUsage {
        antigravity: Some(agy_usage((12., 40.), (0., 5.), Some(100.))),
        ..MachineUsage::default()
    };
    assert_eq!(
        antigravity_usage_lines(Some(&known), 0.),
        [
            "Gemini Models 5時間 12% · 週 40%",
            "Claude and GPT models 5時間 0% · 週 5%"
        ]
    );
    assert_eq!(
        antigravity_usage_lines(Some(&known), 200.),
        ["Gemini Models 週 40%", "Claude and GPT models 週 5%"]
    );
    let none = MachineUsage {
        antigravity: Some(AntigravityUsage::default()),
        ..MachineUsage::default()
    };
    assert!(antigravity_usage_lines(Some(&none), 0.).is_empty());
    assert!(antigravity_usage_lines(None, 0.).is_empty());
}

// gasho-hub's machine.usage of Antigravity, and the capability.
#[test]
fn antigravity_s_usage_is_read_from_machine_usage() {
    let known: MachineUsage = serde_json::from_value(serde_json::json!({"antigravity": {"at": 5, "groups": [
        {"name": "Gemini Models", "models": ["Gemini 4 Neon"], "fiveHour": {"percent": 10, "resetsAt": 9}},
    ]}}))
    .unwrap();
    let read = known.antigravity.unwrap();
    assert_eq!((read.at, read.groups[0].name.as_str()), (5., "Gemini Models"));
    assert_eq!(read.groups[0].five_hour, window(10., Some(9.)));
    assert_eq!(read.groups[0].weekly, None);
}
