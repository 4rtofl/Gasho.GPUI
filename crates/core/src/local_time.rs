// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The time of day where the app runs, as gasho-web's `clockTime` shows it in the browser's time zone. GPUI knows no
//! time zones: only the offset from UTC is asked of the system, once a drawing, which follows a change to summer time.

/// Japan's, when the system does not tell its own: the home screen's days are Japan's too (`dashboard.rs`).
const JST_SECONDS: i64 = 9 * 3600;

/// The system's offset from UTC at `at` (seconds since the epoch), in seconds east of it.
pub fn offset_seconds(at: i64) -> i64 {
    system_offset(at).unwrap_or(JST_SECONDS)
}

/// `at` (milliseconds since the epoch) as the time of day `offset` seconds east of UTC, two digits each: "09:07"
/// (`toLocaleTimeString("ja-JP", { hour: "2-digit", minute: "2-digit" })`).
pub fn clock_time(at: f64, offset: i64) -> String {
    let minutes = ((at / 60_000.).floor() as i64 + offset.div_euclid(60)).rem_euclid(24 * 60);
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

/// `at` (milliseconds since the epoch) as the date and time `offset` seconds east of UTC: "2026/12/14 9:07:05"
/// (`new Date(at).toLocaleString("ja-JP")`).
pub fn date_time(at: f64, offset: i64) -> String {
    let seconds = (at / 1000.).floor() as i64 + offset;
    let (year, month, day) = crate::dashboard::civil_from_days(seconds.div_euclid(86_400));
    let of_day = seconds.rem_euclid(86_400);
    format!(
        "{year}/{month}/{day} {}:{:02}:{:02}",
        of_day / 3600,
        of_day / 60 % 60,
        of_day % 60
    )
}

#[cfg(unix)]
#[allow(
    clippy::useless_conversion,
    reason = "`time_t` and `c_long` are narrower than `i64` on 32-bit systems"
)]
fn system_offset(at: i64) -> Option<i64> {
    let at: libc::time_t = at.try_into().ok()?;
    let mut local = std::mem::MaybeUninit::<libc::tm>::uninit();
    // SAFETY: `localtime_r` reads only `at` and writes only `local`, both alive through the call, and is safe to call
    // from any thread. It reads the environment's `TZ` too, which no thread of this app writes (`std::env::set_var` is
    // unsafe in edition 2024, and nothing calls it). It returns null without having filled `local` when it fails, and
    // `local` is read only when it did not.
    let local = unsafe {
        if libc::localtime_r(&at, local.as_mut_ptr()).is_null() {
            return None;
        }
        local.assume_init()
    };
    Some(i64::from(local.tm_gmtoff))
}

#[cfg(windows)]
fn system_offset(at: i64) -> Option<i64> {
    offset_in(None, at)
}

/// The offset from UTC at `at` in `zone`, or in the system's where none is given.
#[cfg(windows)]
fn offset_in(zone: Option<&windows::Win32::System::Time::DYNAMIC_TIME_ZONE_INFORMATION>, at: i64) -> Option<i64> {
    use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
    use windows::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToFileTime, SystemTimeToTzSpecificLocalTimeEx};
    /// A `FILETIME` counts from 1601-01-01, this many seconds before 1970-01-01, by 100 ns.
    const SINCE_1601: i64 = 11_644_473_600;
    const PER_SECOND: i64 = 10_000_000;

    let utc = u64::try_from(at.checked_add(SINCE_1601)?.checked_mul(PER_SECOND)?).ok()?;
    let from = FILETIME {
        dwLowDateTime: utc as u32,
        dwHighDateTime: (utc >> 32) as u32,
    };
    let (mut then, mut shown, mut to) = (SYSTEMTIME::default(), SYSTEMTIME::default(), FILETIME::default());
    // SAFETY: each reads only the structs given it and writes only the last, all of which live through the calls.
    unsafe {
        FileTimeToSystemTime(&from, &mut then).ok()?;
        SystemTimeToTzSpecificLocalTimeEx(zone.map(std::ptr::from_ref), &then, &mut shown).ok()?;
        SystemTimeToFileTime(&shown, &mut to).ok()?;
    }
    let local = (u64::from(to.dwHighDateTime) << 32) | u64::from(to.dwLowDateTime);
    Some((local as i64 - utc as i64) / PER_SECOND)
}

/// The browser's, which JavaScript tells in minutes west of UTC.
#[cfg(target_family = "wasm")]
fn system_offset(at: i64) -> Option<i64> {
    let minutes = js_sys::Date::new(&(at as f64 * 1000.).into()).get_timezone_offset();
    minutes.is_finite().then_some(-(minutes * 60.) as i64)
}

#[cfg(not(any(unix, windows, target_family = "wasm")))]
fn system_offset(_at: i64) -> Option<i64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_date_and_time_is_written_as_ja_jp_s_to_locale_string() {
        // 2026-12-14 00:07:05 UTC.
        let at = 1_797_206_825_000.;
        assert_eq!(date_time(at, 9 * 3600), "2026/12/14 9:07:05");
        assert_eq!(date_time(at, 0), "2026/12/14 0:07:05");
        assert_eq!(date_time(at, -3600), "2026/12/13 23:07:05");
    }

    #[test]
    fn a_time_of_day_is_two_digits_each_where_the_offset_puts_it() {
        // 2026-06-11T00:07:59.999Z
        let at = 1_781_136_479_999.;
        assert_eq!(clock_time(at, JST_SECONDS), "09:07");
        assert_eq!(clock_time(at, 0), "00:07");
        assert_eq!(clock_time(at, -5 * 3600), "19:07");
        assert_eq!(clock_time(at, 5 * 3600 + 45 * 60), "05:52");
        assert_eq!(clock_time(at + 1., 0), "00:08");
    }

    // The change of a clock's time is told by the time asked of, not by now: New York's, in 2027.
    #[cfg(windows)]
    #[test]
    fn windows_tells_the_offset_of_the_time_asked_of() {
        use windows::Win32::System::Time::{DYNAMIC_TIME_ZONE_INFORMATION, EnumDynamicTimeZoneInformation};

        // 2027-03-14 7:00 UTC.
        let change = 1_805_007_600;
        assert!(offset_in(None, change).is_some(), "the system's");
        // 【一時的】4rtofl/Gasho.GPUI#1078: what the first calls give, with the dependencies optimized.
        for index in 0..3 {
            let mut probe = DYNAMIC_TIME_ZONE_INFORMATION::default();
            // SAFETY: as below.
            let code = unsafe { EnumDynamicTimeZoneInformation(index, &mut probe) };
            let name = String::from_utf16_lossy(&probe.TimeZoneKeyName);
            eprintln!("probe {index}: code {code}, name {:?}", name.trim_end_matches('\0'));
        }
        // Windows reads a zone's rules by its name in the registry: one of those it lists.
        let new_york = (0..)
            .map_while(|index| {
                let mut zone = DYNAMIC_TIME_ZONE_INFORMATION::default();
                // SAFETY: it writes only the struct given, which lives through the call.
                (unsafe { EnumDynamicTimeZoneInformation(index, &mut zone) } == 0).then_some(zone)
            })
            .find(|zone| {
                String::from_utf16_lossy(&zone.TimeZoneKeyName).trim_end_matches('\0') == "Eastern Standard Time"
            })
            .expect("New York's zone");
        assert_eq!(offset_in(Some(&new_york), change - 1), Some(-5 * 3600));
        assert_eq!(offset_in(Some(&new_york), change), Some(-4 * 3600));
    }

    #[test]
    fn the_system_tells_an_offset_of_whole_minutes_within_a_day() {
        let offset = offset_seconds(1_781_136_480);
        assert_eq!(offset % 60, 0);
        assert!(offset.abs() < 24 * 3600);
    }
}
