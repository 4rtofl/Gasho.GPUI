// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The order a table's rows are put in: condition 4 of 4rtofl/Gasho.GPUI#731.

use super::super::table::TableBuilder;
use super::*;

/// `texts`, the rows under a heading, in the order a press of it puts them in, and in that of another press.
fn sorted<'a>(texts: &[&'a str]) -> [Vec<&'a str>; 2] {
    let mut table = TableBuilder::headed();
    table.put(0, 0, "見出し", false);
    table.put(0, 1, "行", false);
    for (i, text) in texts.iter().enumerate() {
        table.put(i + 1, 0, text, number(text).is_some());
        table.put(i + 1, 1, "x", false);
    }
    let table = table.done();
    [false, true].map(|descending| {
        let order = order(&table, Sort { column: 0, descending });
        order.into_iter().map(|row| texts[row - 1]).collect()
    })
}

#[test]
fn numbers_are_put_in_order_by_how_large_they_are() {
    assert_eq!(
        sorted(&["10", "9", "1,200", "-3", "2.5", "1e3"]),
        [
            ["-3", "2.5", "9", "10", "1e3", "1,200"],
            ["1,200", "1e3", "10", "9", "2.5", "-3"]
        ]
    );
    assert_eq!(sorted(&["12.5%", "5%", "100%"])[0], ["5%", "12.5%", "100%"]);
    assert_eq!(sorted(&["¥1,980", "-¥5", "¥300"])[0], ["-¥5", "¥300", "¥1,980"]);
    // IDs, of more digits than a float tells apart.
    let ids = ["1234567890123456790", "1234567890123456789", "1234567890123456791"];
    assert_eq!(sorted(&ids)[1], [ids[2], ids[0], ids[1]]);
    let below = ["-1234567890123456789", "-1234567890123456790"];
    assert_eq!(sorted(&below)[0], [below[1], below[0]]);
}

// The formats of Excel for money, which a CSV saved by it has as they are shown.
#[test]
fn an_amount_below_zero_is_a_number_wherever_its_sign_is() {
    assert_eq!(sorted(&["¥1,980", "¥-980", "¥300"])[0], ["¥-980", "¥300", "¥1,980"]);
    assert_eq!(
        sorted(&["$5.00", "($1,234.00)", "$(6.00)", "(7)"])[0],
        ["($1,234.00)", "(7)", "$(6.00)", "$5.00"]
    );
    assert_eq!(sorted(&["1,200", "▲ 300", "500"])[0], ["▲ 300", "500", "1,200"]);
}

#[test]
fn texts_come_after_the_numbers_and_what_is_empty_is_last_either_way() {
    assert_eq!(
        sorted(&["b", "", "10", "a", " ", "9"]),
        [["9", "10", "a", "b", "", " "], ["b", "a", "10", "9", "", " "]]
    );
}

#[test]
fn rows_alike_stay_as_they_are_in_the_file() {
    let mut table = TableBuilder::headed();
    for (row, (key, name)) in [("k", "n"), ("1", "a"), ("0", "b"), ("1", "c"), ("0", "d")]
        .into_iter()
        .enumerate()
    {
        table.put(row, 0, key, row > 0);
        table.put(row, 1, name, false);
    }
    let table = table.done();
    let sort = |descending| order(&table, Sort { column: 0, descending });
    assert_eq!(sort(false), [2, 4, 1, 3]);
    assert_eq!(sort(true), [1, 3, 2, 4]);
    // However each is written.
    assert_eq!(
        sorted(&["1,200", "1.0", "1", "1200"]),
        [["1.0", "1", "1,200", "1200"], ["1,200", "1200", "1.0", "1"]]
    );
    let nothing = ["0.0%", "-0.0%", "▲0", "0"];
    assert_eq!(sorted(&nothing), [nothing, nothing]);
}

#[test]
fn a_heading_pressed_again_turns_the_order_round_and_then_gives_the_file_s_back() {
    let up = Sort {
        column: 1,
        descending: false,
    };
    let down = Sort { descending: true, ..up };
    assert_eq!(Sort::pressed(None, 1), Some(up));
    assert_eq!(Sort::pressed(Some(up), 1), Some(down));
    assert_eq!(Sort::pressed(Some(down), 1), None);
    assert_eq!(
        Sort::pressed(Some(down), 0),
        Some(Sort { column: 0, ..up }),
        "another column"
    );
}

#[test]
fn a_number_may_have_commas_a_currency_and_a_percent_sign_and_a_date_is_none() {
    for (text, value) in [
        ("0", 0.),
        (" 42 ", 42.),
        ("+1.5", 1.5),
        (".5", 0.5),
        ("-1,234,567.8", -1_234_567.8),
        ("$1,000", 1000.),
        ("¥ 1,000", 1000.),
        ("￥-5", -5.),
        ("△5%", -5.),
        ("▲ 1,234.5", -1234.5),
        ("\u{2212}5", -5.),
        ("-3.2%", -3.2),
        ("007", 7.),
    ] {
        assert_eq!(number(text), Some(value), "{text:?}");
    }
    for text in [
        "",
        "-",
        ".",
        "%",
        "¥",
        "inf",
        "NaN",
        "1,23",
        "12,34,567",
        "1.2,3",
        "1,2345",
        "1,2e5",
        "1e3,000",
        "2026-12-22",
        "2026/12/22",
        "12:30",
        "1.2.3",
        "--1",
        "-¥-1",
        "-(1)",
        "(-1)",
        "(1",
        "()",
        "5 個",
        "a1",
    ] {
        assert_eq!(number(text), None, "{text:?}");
    }
}
