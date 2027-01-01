// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The answers of what was written in more than one place, as they were before each was put in one (4rtofl/Gasho.Epic#1860).
//! Where two of them answer differently, what each says is here too: they are kept apart.

use std::cmp::Ordering;

use gasho_gpui_core::attachment::{self, base64_encode};
use gasho_gpui_core::automation::month_day_time;
use gasho_gpui_core::bulk_update::version_key;
use gasho_gpui_core::dashboard::{civil_from_days, memory_meter, token_day_of};
use gasho_gpui_core::file_text::{self, decode_base64};
use gasho_gpui_core::folders::daemon_at_least;
use gasho_gpui_core::github_refs;
use gasho_gpui_core::local_time::{clock_time, date_time};
use gasho_gpui_core::markdown::{Block, Html, Inline, card, js_space, parse};
use gasho_gpui_core::plugin::{PLUGIN_API, WASM_API, api_supported, compare_versions};
use gasho_gpui_core::reply_turns::starts_turn;
use gasho_gpui_core::state::{HubToClient, MachineMemory, Machines, TranscriptEntry};
use gasho_gpui_core::transcript_group::Item;
use gasho_gpui_core::usage::{
    LimitKind, iso_time, memory_amount, memory_percent, parse_iso, reset_label_in, short_reset_in,
};
use gasho_gpui_core::working;
use serde_json::json;

const DAY_MS: f64 = 86_400_000.;

/// Each reads what is no plain "x.y.z" in its own way.
#[test]
fn a_version_is_read_by_the_rule_of_each_use() {
    // The numbers it is compared by, and whether a gasho-daemon of it is 0.10 or later.
    for (version, key, at_least) in [
        ("", [0, 0, 0], false),
        ("1", [1, 0, 0], false),
        ("1.2", [1, 2, 0], true),
        ("1.2.3", [1, 2, 3], true),
        ("1.2.3.4", [1, 2, 3], true),
        ("0.9.9", [0, 9, 9], false),
        ("0.10.0", [0, 10, 0], true),
        ("v1.2.3", [1, 2, 3], false),
        ("vv1.2.3", [1, 2, 3], false),
        ("1.2.3-beta.1", [1, 2, 3], true),
        ("1-2.3", [1, 3, 0], true),
        ("1.2+b.3", [1, 2, 3], true),
        ("1.2rc.3", [1, 2, 3], false),
        ("1..3", [1, 0, 3], false),
        (" 1.2.3", [0, 2, 3], false),
        ("+1.2.3", [0, 2, 3], false),
        ("x.y.z", [0, 0, 0], false),
        ("18446744073709551616.1.2", [0, 1, 2], false),
    ] {
        assert_eq!(version_key(version), key, "{version:?}");
        assert_eq!(daemon_at_least(Some(version), 0, 10), at_least, "{version:?}");
    }
    assert!(!daemon_at_least(None, 0, 0));
}

#[test]
fn a_plugin_api_is_two_numbers_and_nothing_else() {
    for (api, supported) in [
        (PLUGIN_API, true),
        (WASM_API, true),
        ("1.0", true),
        ("2.0", true),
        ("+1.+0", true),
        ("0.1", false),
        ("3.0", false),
        ("", false),
        ("1", false),
        ("1.", false),
        ("1.0.0", false),
        ("1.0-beta", false),
        ("v1.0", false),
        (" 1.0", false),
        ("1.4294967296", false),
    ] {
        assert_eq!(api_supported(api), supported, "{api:?}");
    }
}

#[test]
fn plugin_versions_are_ordered_with_what_comes_before_a_release() {
    use Ordering::{Equal, Greater, Less};
    for (a, b, order) in [
        ("1.2.3", "1.2.3", Equal),
        ("1.10.0", "1.9.9", Greater),
        ("1.2.3", "1.2.3-a", Greater),
        ("1.2.3-", "1.2.3", Less),
        // As texts, not as numbers.
        ("1.2.3-beta.10", "1.2.3-beta.2", Less),
        ("1.2.3-a+x", "1.2.3-a", Equal),
        ("1.2.3+x-a", "1.2.3", Equal),
        ("1.2.3.4", "1.2.3", Equal),
        // Not a version: 0.0.0.
        ("", "0.0.0", Equal),
        ("1.2", "0.0.0", Equal),
        ("v1.2.3", "0.0.1", Less),
        ("x-a", "0.0.0", Equal),
        ("1.2.3-a", "x", Greater),
    ] {
        assert_eq!(compare_versions(a, b), order, "{a:?} {b:?}");
        assert_eq!(compare_versions(b, a), order.reverse(), "{b:?} {a:?}");
    }
}

#[test]
fn what_base64_writes_it_reads_back() {
    let bytes: Vec<u8> = (0..=255).rev().chain(0..=255).collect();
    for from in 0..256 {
        for len in 0..=4 {
            let bytes = &bytes[from..from + len];
            let written = base64_encode(bytes);
            assert_eq!(written.len(), len.div_ceil(3) * 4);
            assert_eq!(decode_base64(&written).as_deref(), Some(bytes), "{written}");
            assert_eq!(decode_base64(written.trim_end_matches('=')).as_deref(), Some(bytes));
        }
    }
    assert_eq!(decode_base64(&base64_encode(&bytes)), Some(bytes));
}

/// A size beside an attachment and one in the panel of files are gasho-web's two functions, which round differently.
#[test]
fn a_size_is_written_by_the_rule_of_each_place() {
    for (bytes, attached, in_panel) in [
        (1023, "1023 B", "1023 B"),
        (1024, "1.0 KB", "1.0 KB"),
        (1025, "1.0 KB", "1.1 KB"),
        (10_752, "10 KB", "11 KB"),
        (1024 * 1024 - 1, "1024 KB", "1024 KB"),
        (1024 * 1024, "1.0 MB", "1.0 MB"),
        (15 * 1024 * 1024, "15.0 MB", "15 MB"),
    ] {
        assert_eq!(attachment::format_bytes(bytes), attached);
        assert_eq!(file_text::format_bytes(bytes as u64), in_panel);
    }
}

#[test]
fn the_memory_is_the_same_on_the_home_and_in_the_footer() {
    const GB: f64 = 1024. * 1024. * 1024.;
    for (used, total, percent, amount) in [
        (17., 32., 53, "17.0 / 32.0 GB"),
        (9.94, 16., 62, "9.9 / 16.0 GB"),
        (1., 200., 1, "1.0 / 200.0 GB"),
        (3., 2., 100, "3.0 / 2.0 GB"),
        (-1., 2., 0, "-1.0 / 2.0 GB"),
        (1., 0., 0, "1.0 / 0.0 GB"),
        (1., -1., 0, "1.0 / -1.0 GB"),
        (1., f64::NAN, 0, "1.0 / NaN GB"),
    ] {
        let memory = MachineMemory {
            used: used * GB,
            total: total * GB,
        };
        let meter = memory_meter(&memory);
        assert_eq!((meter.percent, meter.amount.as_str()), (percent, amount));
        assert_eq!(memory_percent(&memory), percent, "{amount}");
        assert_eq!(memory_amount(&memory), amount);
    }
}

/// Every day of 208 years, counted one by one: 1900 and 2100 have no 29 February, 2000 has.
#[test]
fn a_day_has_the_same_date_wherever_it_is_written() {
    // 1896-01-01, a Wednesday.
    let (mut day, mut weekday) = (-27_028_i64, 3);
    for year in 1896..2104 {
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let february = if leap { 29 } else { 28 };
        for (month, days) in (1..).zip([31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]) {
            for date in 1..=days {
                assert_eq!(civil_from_days(day), (year, month, date));
                // 23:29:12.345 where the clock is `offset` seconds east of UTC.
                let shown = day as f64 * DAY_MS + 84_552_345.;
                let iso = format!("{year}-{month:02}-{date:02}T23:29:12.345");
                assert_eq!(iso_time(shown), format!("{iso}Z"));
                assert_eq!(parse_iso(&format!("{iso}Z")), Some(shown));
                assert_eq!(token_day_of(shown - 32_400_000.), iso[..10]);

                // One a day is enough of them: each is of whole minutes.
                let offset = [0, 9 * 3600, -5 * 3600, 5 * 3600 + 45 * 60][day.rem_euclid(4) as usize];
                let at = shown - offset as f64 * 1000.;
                assert_eq!(clock_time(at, offset), "23:29");
                assert_eq!(date_time(at, offset), format!("{year}/{month}/{date} 23:29:12"));
                assert_eq!(month_day_time(at, offset), format!("{month}/{date:02} 23:29"));
                assert_eq!(
                    github_refs::day(&iso_time(at), offset),
                    Some(format!("{month}月{date}日 23:29"))
                );
                let name = ["日", "月", "火", "水", "木", "金", "土"][weekday];
                assert_eq!(
                    reset_label_in(at, at - DAY_MS, offset),
                    format!("{month}月{date}日（{name}）23:29 にリセット")
                );
                assert_eq!(
                    short_reset_in(LimitKind::SevenDay, at, at - DAY_MS, offset),
                    format!("{month}/{date} まで")
                );
                day += 1;
                weekday = (weekday + 1) % 7;
            }
        }
    }
    assert_eq!(day, 48_942);
}

/// Before the zones of whole minutes a clock was some seconds off them: a time without its seconds drops them from the
/// offset, one with its seconds does not.
#[test]
fn an_offset_of_seconds_is_taken_as_each_did() {
    const OFFSET: i64 = 9 * 3600 + 18 * 60 + 59;
    assert_eq!(clock_time(1000., OFFSET), "09:18");
    assert_eq!(month_day_time(1000., OFFSET), "1/01 09:18");
    assert_eq!(date_time(1000., OFFSET), "1970/1/1 9:19:00");
    assert_eq!(
        github_refs::day("1970-01-01T00:00:01Z", OFFSET).as_deref(),
        Some("1月1日 9:19")
    );
    assert_eq!(reset_label_in(1000., 0., OFFSET), "9:18 にリセット");
    // Before 1970, and within a millisecond.
    assert_eq!(clock_time(-0.5, 0), "23:59");
    assert_eq!(date_time(-0.5, 0), "1969/12/31 23:59:59");
    assert_eq!(iso_time(-0.5), "1969-12-31T23:59:59.999Z");
}

#[test]
fn the_person_said_what_is_of_the_user_and_not_only_results() {
    let text = json!({"type": "text", "text": "直して"});
    let image = json!({"type": "image"});
    let result = json!({"type": "tool_result", "content": "ok"});
    for (blocks, said) in [
        (json!([]), false),
        (json!([text]), true),
        (json!([image]), true),
        (json!([result]), false),
        (json!([result, result]), false),
        (json!([result, text]), true),
    ] {
        for role in ["user", "assistant", "system"] {
            for sidechain in [false, true] {
                let entry: TranscriptEntry = serde_json::from_value(json!({
                    "uuid": "u", "ts": "2026-12-10T00:00:00Z", "role": role, "isSidechain": sidechain, "blocks": blocks,
                }))
                .unwrap();
                let by_person = said && role == "user" && !sidechain;
                let name = format!("{role} {sidechain} {blocks}");
                let entries = [entry];
                let item = Item::Entry {
                    entry: 0,
                    parts: Vec::new(),
                };
                assert_eq!(starts_turn(&item, &entries), by_person.then_some(0), "{name}");
                assert_eq!(works_since(&entries), by_person.then_some(1_796_860_800_000.), "{name}");
            }
        }
    }
}

/// When a session at work, of a gasho-hub that does not say so itself, is shown to have begun.
fn works_since(entries: &[TranscriptEntry]) -> Option<f64> {
    let mut machines = Machines::default();
    let snapshot = json!({"type": "snapshot", "events": [], "machines": [{"id": "pc", "name": "PC", "connected": true,
        "sessionsSeq": 1, "sessions": [{"sessionId": "s", "cwd": "/repo", "status": "busy"}]}]});
    machines.apply(serde_json::from_value::<HubToClient>(snapshot).unwrap());
    let (machine, session) = machines.session("pc", "s").unwrap();
    working::shown(machine, session, &machines.events, entries)
        .unwrap()
        .started_at
}

#[test]
fn the_blanks_of_javascript_are_these() {
    let blanks = "\t\n\u{b}\u{c}\r \u{a0}\u{1680}\u{2000}\u{2001}\u{2002}\u{2003}\u{2004}\u{2005}\u{2006}\u{2007}\
        \u{2008}\u{2009}\u{200a}\u{2028}\u{2029}\u{202f}\u{205f}\u{3000}\u{feff}";
    for c in '\0'..=char::MAX {
        assert_eq!(js_space(c), blanks.contains(c), "{c:?}");
    }
}

#[test]
fn a_card_reads_every_line_break_and_what_is_not_markdown_is_text() {
    let lines = "# 題\n\n- a\n- b\n\n```\nx\n\ny\n```\n末尾";
    for text in [lines.replace('\n', "\r\n"), lines.replace('\n', "\r")] {
        assert_eq!(card::parse(&text), card::parse(lines));
    }
    // A line cannot go past these, though they part no lines.
    assert_eq!(card::parse("# a\u{2028}b").len(), 1);
    assert!(matches!(card::parse("# a\u{2028}b")[0], Block::Paragraph(_)));
    for html in [Html::Skip, Html::Text] {
        assert_eq!(
            parse("文だけ", html),
            [Block::Paragraph(vec![Inline::Text("文だけ".to_owned())])]
        );
    }
}
