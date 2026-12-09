use gasho_gpui::state::{DbWriteFailure, MachineMemory, PlanLimits, PlanUsage, PlanUsageWindow, UsageWindow};
use gasho_gpui::usage::{
    LimitKind, Tone, clamp_percent, db_write_warning, elapsed_time, footer_rows, limit_rows, memory_amount,
    memory_percent, parse_iso, relative_time, reset_label, short_tokens, tone,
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

#[test]
fn reads_iso_times() {
    assert_eq!(parse_iso("1970-01-01T00:00:00Z"), Some(0.));
    assert_eq!(parse_iso("2026-01-02T03:04:05.5Z"), Some(1_767_323_045_500.));
    assert_eq!(parse_iso("2026-01-02T12:04:05+09:00"), Some(1_767_323_045_000.));
    assert_eq!(parse_iso("nope"), None);
}

#[test]
fn elapsed_time_is_for_what_still_goes_on() {
    const MIN: f64 = 60_000.;
    let say = |ms: f64| elapsed_time(0., ms);
    assert_eq!(say(40_000.), "40 秒");
    assert_eq!(say(12. * MIN), "12 分");
    assert_eq!(say(60. * MIN), "1 時間");
    assert_eq!(say(65. * MIN), "1 時間 5 分");
    assert_eq!(say(48. * 60. * MIN), "2 日");
    // A clock that is behind is not a negative time.
    assert_eq!(elapsed_time(10_000., 0.), "0 秒");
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
    assert!(text.contains("12 分前から"), "{text}");
    assert!(text.contains("最後の失敗は1 分前"), "{text}");
    assert!(text.ends_with("disk full"), "{text}");
}
