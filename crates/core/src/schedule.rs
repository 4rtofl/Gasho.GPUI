// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The times of a message sent later (4rtofl/Gasho.Epic#849, the trial feature scheduled-messages), as gasho-web's
//! `lib/schedule.ts` has them. A time is one instant, ms since the epoch, as gasho-daemon keeps it; the screen shows
//! it and cuts it into 15-minute slots by the [`Clock`] where the app runs.

use crate::dashboard::civil_from_days;
use crate::i18n::{self, dates, plain};
use crate::state::SessionInfo;
use crate::usage::{LimitKind, LimitRow, clamp_percent, span_name};

/// How long a slot of the picker is, in ms.
pub const SLOT_MS: i64 = 15 * 60_000;
const DAY_MS: i64 = 86_400_000;

/// How many seconds east of UTC the clock is at an instant ([`crate::local_time::offset_seconds`]): asked of each time,
/// since summer time comes and goes between now and one picked.
pub type Clock = fn(i64) -> i64;

/// What the clock shows at `at`, as ms since its 1970-01-01 0:00.
fn local(at: i64, clock: Clock) -> i64 {
    at + clock(at) * 1000
}

/// When the clock shows `shown` ([`local`]), as JavaScript's `Date` takes it: the first of the two times it does as
/// summer time ends, and for a time it skips as summer time begins, as long after the skip.
fn instant(shown: i64, clock: Clock) -> i64 {
    // A day from it, the clock is as it is before a change near it, or after.
    let [before, after] = [shown - DAY_MS, shown + DAY_MS].map(|near| shown - clock(near) * 1000);
    if local(before, clock) != shown && local(after, clock) == shown {
        after
    } else {
        before
    }
}

/// The first slot (:00, :15, :30 or :45 of the clock) after `at`, never `at` itself.
pub fn next_slot(at: i64, clock: Clock) -> i64 {
    let shown = local(at, clock);
    at + SLOT_MS - shown.rem_euclid(SLOT_MS)
}

/// When the usage of the session's plan starts again after `now`, by `limits`, those its footer shows: with some of
/// them used up, once the last of these does; else as the 5-hour limit does, else the weekly one.
fn reset_time(session: &SessionInfo, limits: &[LimitRow], now: i64) -> Option<i64> {
    let model = session.model.as_deref().unwrap_or_default().to_lowercase();
    let resets: Vec<(&LimitRow, i64)> = limits
        .iter()
        // Those named with their group are of all of Antigravity's: which one the session's model is of is not known.
        .filter(|row| row.group.is_none())
        .filter_map(|row| Some((row, row.resets_at? as i64)))
        .filter(|&(_, at)| at > now)
        .collect();
    let holds = |row: &LimitRow| match row.kind {
        LimitKind::SevenDaySonnet => model.contains("sonnet"),
        LimitKind::Model => (row.model.as_ref()).is_some_and(|name| model.contains(&name.to_lowercase())),
        LimitKind::FiveHour | LimitKind::SevenDay | LimitKind::Window => true,
    };
    let used_up = resets
        .iter()
        .filter(|(row, _)| clamp_percent(row.percent) == 100 && holds(row))
        .map(|&(_, at)| at)
        .max();
    let first = |is: fn(&LimitRow) -> bool| resets.iter().find(|(row, _)| is(row)).map(|&(_, at)| at);
    used_up
        .or_else(|| first(|row| row.kind == LimitKind::FiveHour))
        // Codex tells its week by its length, which the row has in words.
        .or_else(|| first(|row| row.kind == LimitKind::SevenDay || row.span == Some(span_name(10_080.))))
}

/// The time the picker starts on: the slot after the usage of the session's plan starts again ([`reset_time`]), or
/// after `now` when that is not known.
pub fn default_send_at(session: &SessionInfo, limits: &[LimitRow], now: i64, clock: Clock) -> i64 {
    next_slot(reset_time(session, limits, now).unwrap_or(now), clock)
}

/// The day of `at` on the clock: days since 1970-01-01.
pub fn day_of(at: i64, clock: Clock) -> i64 {
    local(at, clock).div_euclid(DAY_MS)
}

/// The slots of the day of `at`, from its midnight: none of the hour the clock skips.
pub fn slots_of_day(at: i64, clock: Clock) -> Vec<i64> {
    let midnight = day_of(at, clock) * DAY_MS;
    (0..DAY_MS / SLOT_MS)
        .map(|i| midnight + i * SLOT_MS)
        .map(|shown| (shown, instant(shown, clock)))
        .filter(|&(shown, slot)| local(slot, clock) == shown)
        .map(|(_, slot)| slot)
        .collect()
}

/// `at` moved to `day`, at the same hour and minute.
pub fn on_day(at: i64, day: i64, clock: Clock) -> i64 {
    instant(day * DAY_MS + local(at, clock).rem_euclid(DAY_MS), clock)
}

/// The year and the month (1 to 12) of `day`.
pub fn month_of(day: i64) -> (i64, i64) {
    let (year, month, _) = civil_from_days(day);
    (year, month)
}

/// The day of the month (1 to 31) of `day`.
pub fn date_of(day: i64) -> i64 {
    civil_from_days(day).2
}

/// The first day of the month `months` after (before, if negative) that of `day`.
pub fn first_of_month(day: i64, months: i64) -> i64 {
    let (year, month, _) = civil_from_days(day);
    let index = year * 12 + month - 1 + months;
    days_from_civil(index.div_euclid(12), index.rem_euclid(12) + 1, 1)
}

/// The days of the month of `day` as a calendar's weeks, Sunday first: `None` outside the month.
pub fn month_weeks(day: i64) -> Vec<[Option<i64>; 7]> {
    let first = first_of_month(day, 0);
    let next = first_of_month(day, 1);
    // 1970-01-01 was a Thursday.
    let weekday = (first + 4).rem_euclid(7);
    let mut days: Vec<Option<i64>> = (0..weekday).map(|_| None).collect();
    days.extend((first..next).map(Some));
    days.resize(days.len().div_ceil(7) * 7, None);
    days.chunks(7).map(|week| std::array::from_fn(|i| week[i])).collect()
}

/// "12月18日 9時00分" of `at` on the clock.
pub fn send_at_label(at: i64, clock: Clock) -> String {
    let (_, month, day) = civil_from_days(day_of(at, clock));
    let (hour, minute) = time_of_day(at, clock);
    i18n::text_with(
        "composer-schedule-at",
        [
            ("date", dates::month_day(month, day).into()),
            ("hour", i18n::plain(hour)),
            ("minute", format!("{minute:02}").into()),
        ],
    )
}

/// "12月26日 2時45分に送信（3時間10分後）" of a message that goes at `at`.
pub fn sending_label(at: i64, now: i64, clock: Clock) -> String {
    i18n::text_with(
        "composer-schedule-sending",
        [
            ("time", send_at_label(at, clock).into()),
            ("left", time_left(at, now).into()),
        ],
    )
}

/// How long until `at`, cut to the minute and past a day to the hour, without the units that are 0: "45分後",
/// "3時間10分後", "2日3時間後"; "まもなく" within the minute, and once it has passed.
fn time_left(at: i64, now: i64) -> String {
    let minutes = (at - now).max(0) / 60_000;
    match (minutes / 1440, minutes / 60 % 24, minutes % 60) {
        (0, 0, 0) => i18n::text("composer-schedule-soon").into(),
        (0, 0, m) => i18n::text_with("composer-schedule-in-minutes", [("count", plain(m))]),
        (0, h, 0) => i18n::text_with("composer-schedule-in-hours", [("count", plain(h))]),
        (0, h, m) => i18n::text_with(
            "composer-schedule-in-hours-minutes",
            [("hours", plain(h)), ("minutes", plain(m))],
        ),
        (d, 0, _) => i18n::text_with("composer-schedule-in-days", [("count", plain(d))]),
        (d, h, _) => i18n::text_with(
            "composer-schedule-in-days-hours",
            [("days", plain(d)), ("hours", plain(h))],
        ),
    }
}

/// "9:00" of a slot on the clock.
pub fn slot_label(at: i64, clock: Clock) -> String {
    let (hour, minute) = time_of_day(at, clock);
    format!("{hour}:{minute:02}")
}

/// The hour and the minute of `at` on the clock.
fn time_of_day(at: i64, clock: Clock) -> (i64, i64) {
    let minutes = local(at, clock).rem_euclid(DAY_MS) / 60_000;
    (minutes / 60, minutes % 60)
}

/// The days since 1970-01-01 of a date (Howard Hinnant's `days_from_civil`, the inverse of [`civil_from_days`]).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{
        AntigravityUsage, AntigravityUsageGroup, CodexLimitWindow, CodexLimits, ModelUsageWindow, PlanLimits,
        PlanUsage, PlanUsageWindow, UsageWindow,
    };
    use crate::usage::{antigravity_rows, codex_limit_rows, limits_view};

    const JST: Clock = |_| 9 * 3600;
    /// From 2026-11-01 6:00 UTC to 2027-03-14 7:00 UTC, 5 hours behind it, and 4 about that: summer time.
    const NEW_YORK: Clock = |at| {
        let winter = 1_793_512_800_000..1_805_007_600_000;
        if winter.contains(&at) { -5 * 3600 } else { -4 * 3600 }
    };

    /// When a clock shows a date and time.
    fn at(clock: Clock, y: i64, mo: i64, d: i64, h: i64, mi: i64) -> i64 {
        instant(days_from_civil(y, mo, d) * DAY_MS + (h * 60 + mi) * 60_000, clock)
    }

    #[test]
    fn the_next_slot_is_the_first_quarter_hour_of_the_clock_after_the_time() {
        for offset in [JST, NEW_YORK, |_| 5 * 3600 + 1800] {
            assert_eq!(
                next_slot(at(offset, 2026, 12, 17, 9, 7), offset),
                at(offset, 2026, 12, 17, 9, 15)
            );
            assert_eq!(
                next_slot(at(offset, 2026, 12, 17, 9, 15), offset),
                at(offset, 2026, 12, 17, 9, 30)
            );
            assert_eq!(
                next_slot(at(offset, 2026, 12, 17, 23, 50), offset),
                at(offset, 2026, 12, 18, 0, 0)
            );
        }
    }

    /// The time the picker starts on in a session on `model` whose footer shows `rows`.
    fn starts_at(rows: &[LimitRow], model: Option<&str>, now: i64) -> i64 {
        let session = SessionInfo {
            model: model.map(str::to_owned),
            ..SessionInfo::default()
        };
        default_send_at(&session, rows, now, JST)
    }

    fn window(percent: f64, resets_at: i64) -> Option<PlanUsageWindow> {
        Some(PlanUsageWindow {
            percent,
            resets_at: Some(resets_at as f64),
        })
    }

    /// The limits of a Claude.ai plan as they were read.
    fn claude(usage: PlanUsage) -> Vec<LimitRow> {
        let usage = PlanUsage {
            available: true,
            ..usage
        };
        limits_view(Some(&usage), None).expect("the limits").rows().to_vec()
    }

    #[test]
    fn the_picker_starts_after_the_five_hour_reset_else_the_weekly_one_else_now() {
        let now = at(JST, 2026, 12, 17, 9, 0);
        let five_hour = window(50., at(JST, 2026, 12, 17, 13, 40));
        let seven_day = window(50., at(JST, 2026, 12, 20, 6, 5));
        let after_the_week = at(JST, 2026, 12, 20, 6, 15);
        let both = PlanUsage {
            five_hour,
            seven_day: seven_day.clone(),
            ..PlanUsage::default()
        };
        assert_eq!(starts_at(&claude(both), None, now), at(JST, 2026, 12, 17, 13, 45));
        // The 5-hour one is not told, or has been reset since it was read.
        for five_hour in [None, window(100., now - 60_000), window(100., now)] {
            let weekly = PlanUsage {
                five_hour,
                seven_day: seven_day.clone(),
                ..PlanUsage::default()
            };
            assert_eq!(starts_at(&claude(weekly), None, now), after_the_week);
        }
        let past = PlanUsage {
            five_hour: window(50., now - 60_000),
            seven_day: window(100., now - 60_000),
            ..PlanUsage::default()
        };
        for rows in [claude(past), vec![]] {
            assert_eq!(starts_at(&rows, None, now), at(JST, 2026, 12, 17, 9, 15));
        }
    }

    // The status line tells a time it does not know as 0.
    #[test]
    fn a_limit_whose_reset_is_not_told_is_passed_over() {
        let now = at(JST, 2026, 12, 17, 9, 0);
        let window = |percent: f64, resets_at: i64| {
            Some(UsageWindow {
                percent,
                resets_at: resets_at as f64,
            })
        };
        let line = PlanLimits {
            five_hour: window(100., 0),
            seven_day: window(50., at(JST, 2026, 12, 20, 6, 5)),
            at: 1.,
        };
        let view = limits_view(None, Some(&line)).expect("the limits");
        assert_eq!(starts_at(view.rows(), None, now), at(JST, 2026, 12, 20, 6, 15));
    }

    #[test]
    fn the_picker_starts_after_the_last_reset_of_the_limits_used_up() {
        let now = at(JST, 2026, 12, 17, 9, 0);
        let (five, week) = (at(JST, 2026, 12, 17, 13, 40), at(JST, 2026, 12, 20, 6, 5));
        let (after_five, after_week) = (at(JST, 2026, 12, 17, 13, 45), at(JST, 2026, 12, 20, 6, 15));
        for (five_percent, week_percent, starts) in [
            (10., 100., after_week),
            (100., 100., after_week),
            (100., 99.9, after_five),
            // Shown as 99%.
            (10., 99.9, after_five),
        ] {
            let usage = PlanUsage {
                five_hour: window(five_percent, five),
                seven_day: window(week_percent, week),
                ..PlanUsage::default()
            };
            assert_eq!(
                starts_at(&claude(usage), None, now),
                starts,
                "5 hours {five_percent}%, the week {week_percent}%"
            );
        }
        // The week ends before the 5 hours do.
        let usage = PlanUsage {
            five_hour: window(100., five),
            seven_day: window(100., now + 3_600_000),
            ..PlanUsage::default()
        };
        assert_eq!(starts_at(&claude(usage), None, now), after_five);
    }

    #[test]
    fn the_week_of_a_single_model_counts_once_used_up_by_a_session_on_it() {
        let now = at(JST, 2026, 12, 17, 9, 0);
        let (after_five, after_week) = (at(JST, 2026, 12, 17, 13, 45), at(JST, 2026, 12, 20, 6, 15));
        let week = at(JST, 2026, 12, 20, 6, 5);
        let usage = |percent: f64| {
            claude(PlanUsage {
                five_hour: window(50., at(JST, 2026, 12, 17, 13, 40)),
                seven_day_sonnet: window(percent, week),
                models: vec![ModelUsageWindow {
                    name: "Fable".into(),
                    percent,
                    resets_at: Some(week as f64),
                }],
                ..PlanUsage::default()
            })
        };
        for (model, starts) in [
            (Some("Fable 5.2"), after_week),
            (Some("Sonnet 5.5 (default)"), after_week),
            (Some("Opus 5.5"), after_five),
            (None, after_five),
        ] {
            assert_eq!(starts_at(&usage(100.), model, now), starts, "{model:?}");
            assert_eq!(starts_at(&usage(99.), model, now), after_five, "{model:?}, not used up");
        }
        // Not used up, it is not the week the picker starts after either.
        let alone = claude(PlanUsage {
            seven_day_sonnet: window(50., week),
            ..PlanUsage::default()
        });
        assert_eq!(starts_at(&alone, Some("Sonnet 5.5"), now), at(JST, 2026, 12, 17, 9, 15));
    }

    #[test]
    fn codex_limits_are_told_apart_by_their_length() {
        let now = at(JST, 2026, 12, 17, 9, 0);
        let window = |minutes: f64, percent: f64, resets_at: i64| {
            Some(CodexLimitWindow {
                percent,
                minutes: Some(minutes),
                resets_at: Some(resets_at as f64),
            })
        };
        let starts = |primary, secondary| {
            let limits = CodexLimits {
                primary,
                secondary,
                ..CodexLimits::default()
            };
            starts_at(&codex_limit_rows(Some(&limits)), None, now)
        };
        let week = at(JST, 2026, 12, 21, 0, 0);
        let five = window(300., 50., at(JST, 2026, 12, 17, 11, 20));
        assert_eq!(
            starts(window(10_080., 50., week), five.clone()),
            at(JST, 2026, 12, 17, 11, 30)
        );
        assert_eq!(starts(window(10_080., 50., week), None), at(JST, 2026, 12, 21, 0, 15));
        assert_eq!(starts(window(10_080., 100., week), five), at(JST, 2026, 12, 21, 0, 15));
        // The free plan's 30 days: only once used up.
        let month = at(JST, 2027, 1, 10, 12, 0);
        assert_eq!(starts(window(43_200., 50., month), None), at(JST, 2026, 12, 17, 9, 15));
        assert_eq!(starts(window(43_200., 100., month), None), at(JST, 2027, 1, 10, 12, 15));
    }

    #[test]
    fn the_limits_of_antigravity_s_groups_count_only_where_the_session_s_is_known() {
        let now = at(JST, 2026, 12, 17, 9, 0);
        let group = |name: &str, model: &str, hour: i64| AntigravityUsageGroup {
            name: name.into(),
            models: vec![model.into()],
            five_hour: window(100., at(JST, 2026, 12, 17, hour, 0)),
            weekly: None,
        };
        let mut usage = AntigravityUsage {
            at: 0.,
            groups: vec![
                group("Gemini Models", "Gemini 4 Neon", 11),
                group("Claude and GPT models", "Claude Opus 5.5", 13),
            ],
        };
        let starts = |usage: &AntigravityUsage, model| starts_at(&antigravity_rows(Some(usage), model), None, now);
        assert_eq!(starts(&usage, Some("Gemini 4 Neon")), at(JST, 2026, 12, 17, 11, 15));
        assert_eq!(starts(&usage, Some("Claude Opus 5.5")), at(JST, 2026, 12, 17, 13, 15));
        assert_eq!(starts(&usage, Some("Another")), at(JST, 2026, 12, 17, 9, 15));
        usage.groups.truncate(1);
        assert_eq!(
            starts(&usage, Some("Another")),
            at(JST, 2026, 12, 17, 11, 15),
            "the only group"
        );
    }

    #[test]
    fn when_a_message_goes_is_said_with_how_long_until_then() {
        const SECOND: i64 = 1000;
        const MINUTE: i64 = 60 * SECOND;
        const HOUR: i64 = 60 * MINUTE;
        let send_at = at(JST, 2026, 12, 26, 2, 45);
        for (left, said) in [
            (45 * MINUTE, "45分後"),
            (3 * HOUR + 10 * MINUTE + 8 * SECOND, "3時間10分後"),
            (3 * HOUR, "3時間後"),
            (3 * HOUR - 1, "2時間59分後"),
            (24 * HOUR - 1, "23時間59分後"),
            (24 * HOUR + 30 * MINUTE, "1日後"),
            (51 * HOUR, "2日3時間後"),
            (51 * HOUR + 10 * MINUTE, "2日3時間後"),
            (MINUTE, "1分後"),
            (MINUTE - 1, "まもなく"),
            (0, "まもなく"),
            // Kept still, though its time has passed.
            (-HOUR, "まもなく"),
        ] {
            assert_eq!(
                sending_label(send_at, send_at - left, JST),
                format!("12月26日 2時45分に送信（{said}）")
            );
        }
    }

    #[test]
    fn a_time_is_said_by_the_clock() {
        assert_eq!(send_at_label(at(JST, 2026, 12, 18, 9, 0), JST), "12月18日 9時00分");
        assert_eq!(
            send_at_label(at(NEW_YORK, 2027, 1, 2, 23, 45), NEW_YORK),
            "1月2日 23時45分"
        );
        assert_eq!(slot_label(at(JST, 2026, 12, 18, 9, 0), JST), "9:00");
    }

    // gasho-web takes each time by `Date`: one after the clock changes is what it is picked as, not an hour off it.
    #[test]
    fn a_time_past_the_change_of_the_clock_is_the_one_the_clock_shows_then() {
        // 2027-03-13 14:30 UTC, in winter still.
        let picked = 1_804_948_200_000;
        assert_eq!(send_at_label(picked, NEW_YORK), "3月13日 9時30分");
        // The day after the change, 13:30 UTC.
        let monday = on_day(picked, days_from_civil(2027, 3, 15), NEW_YORK);
        assert_eq!(monday, 1_805_117_400_000);
        assert_eq!(send_at_label(monday, NEW_YORK), "3月15日 9時30分");
        assert_eq!(slot_label(monday, NEW_YORK), "9:30");
        assert_eq!(day_of(monday, NEW_YORK), days_from_civil(2027, 3, 15));
        assert!(slots_of_day(monday, NEW_YORK).contains(&monday));
        assert_eq!(on_day(monday, days_from_civil(2027, 3, 13), NEW_YORK), picked);
        // The time the session's usage starts again is said by the clock of then too.
        assert_eq!(slot_label(next_slot(monday, NEW_YORK), NEW_YORK), "9:45");
    }

    #[test]
    fn the_hour_the_clock_skips_has_no_slot_and_the_one_it_goes_through_twice_has_its_first() {
        let labels = |day: i64| -> Vec<String> {
            (slots_of_day(day, NEW_YORK).into_iter())
                .map(|slot| slot_label(slot, NEW_YORK))
                .collect()
        };
        // 2027-03-14 5:00 UTC, its midnight: at 2:00 it is 3:00.
        let spring = 1_805_000_400_000;
        assert_eq!(slots_of_day(spring, NEW_YORK)[0], spring);
        let slots = labels(spring);
        assert_eq!(slots.len(), 92);
        assert_eq!(slots[7..9], ["1:45", "3:00"]);
        // 2:30 is not on the clock: as `Date` has it, 3:30 (7:30 UTC).
        let half_past_two = on_day(spring, days_from_civil(2027, 3, 13), NEW_YORK) + 9_000_000;
        assert_eq!(
            on_day(half_past_two, days_from_civil(2027, 3, 14), NEW_YORK),
            1_805_009_400_000
        );
        // 2026-11-01 4:00 UTC, its midnight: at 2:00 it is 1:00 again.
        let autumn = 1_793_505_600_000;
        let slots = labels(autumn);
        assert_eq!(slots.len(), 96);
        assert_eq!(slots[4..9], ["1:00", "1:15", "1:30", "1:45", "2:00"]);
        assert_eq!(slots_of_day(autumn, NEW_YORK)[4], autumn + 3_600_000);
        // Within the hour's second time, the next slot is still after now (6:07 UTC).
        assert_eq!(next_slot(1_793_513_220_000, NEW_YORK), 1_793_513_700_000);
    }

    #[test]
    fn a_day_has_96_slots_and_a_month_starts_on_its_weekday() {
        let slots = slots_of_day(at(JST, 2026, 12, 17, 15, 0), JST);
        assert_eq!(slots.len(), 96);
        assert_eq!(slots[0], at(JST, 2026, 12, 17, 0, 0));
        assert_eq!(slots[95], at(JST, 2026, 12, 17, 23, 45));
        // 2026-12-01 is a Tuesday.
        let december = day_of(at(JST, 2026, 12, 17, 0, 0), JST);
        let weeks = month_weeks(december);
        assert_eq!(weeks[0][..3], [None, None, Some(days_from_civil(2026, 12, 1))]);
        assert_eq!(weeks.iter().flatten().flatten().count(), 31);
        assert_eq!(month_of(first_of_month(december, 1)), (2027, 1));
        assert_eq!(month_of(first_of_month(december, -12)), (2025, 12));
        assert_eq!(
            on_day(at(JST, 2026, 12, 17, 8, 30), days_from_civil(2026, 12, 20), JST),
            at(JST, 2026, 12, 20, 8, 30)
        );
    }

    #[test]
    fn days_from_civil_undoes_civil_from_days() {
        for day in [-1, 0, 59, 10_957, 20_804, 20_819] {
            let (y, m, d) = civil_from_days(day);
            assert_eq!(days_from_civil(y, m, d), day);
        }
    }
}
