// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The dates and the clock of a moment, by arithmetic alone: the offset from UTC is given, which
//! `local_time` asks the system for.

use crate::state::Machines;

/// The day of the week of a number of days since 1970-01-01, from Sunday (0).
pub fn weekday(day: i64) -> usize {
    // 1970-01-01 was a Thursday.
    (day + 4).rem_euclid(7) as usize
}

/// The year, month and day of a number of days since 1970-01-01.
pub fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { yoe + era * 400 + 1 } else { yoe + era * 400 }, m, d)
}

/// The days since 1970-01-01 of a date (Howard Hinnant's `days_from_civil`, the inverse of [`civil_from_days`]).
pub fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// "2026-01-02" of a number of days since 1970-01-01.
pub fn iso_date(day: i64) -> String {
    let (y, m, d) = civil_from_days(day);
    format!("{y:04}-{m:02}-{d:02}")
}

/// The day (since 1970-01-01) and the second of it of `at` (ms since the epoch), `offset` seconds east of UTC.
pub fn day_and_second(at: f64, offset: i64) -> (i64, i64) {
    let seconds = (at / 1000.).floor() as i64 + offset;
    (seconds.div_euclid(86_400), seconds.rem_euclid(86_400))
}

/// The day (since 1970-01-01) and the minute of it of `at` (ms since the epoch), `offset` seconds east of UTC. Unlike
/// [`day_and_second`], an offset is taken by its whole minutes.
pub fn day_and_minute(at: f64, offset: i64) -> (i64, i64) {
    let minutes = (at / 60_000.).floor() as i64 + offset.div_euclid(60);
    (minutes.div_euclid(1440), minutes.rem_euclid(1440))
}
