// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A figure as a table: what 「表で見る」 shows under it, as gasho-web's `lib/reply-visuals/table.ts` (`toTable`) makes
//! it of the block its check tidied ([`super::check::CheckResult::spec`]), and a `data-table`'s cells as its
//! `lib/reply-visuals/data-table.ts` writes them and orders its rows.
//!
//! The block is one the check passed: what it reads is there, of the type the check wants, and a list the check wants
//! with one item at least has one. What is absent is read as JavaScript reads `undefined` there.

use std::cmp::Ordering;

use serde_json::Value;

use crate::i18n;

use super::{Format, Style, Table, currency_digits, js, plain};

/// The most rows of a series over time: the latest.
const MAX_ROWS: usize = 14;
/// The most bars of a candlestick chart: the latest.
const MAX_BARS: usize = 10;
/// The most days of a heatmap: those of the most.
const TOP_DAYS: usize = 7;

/// The table of a block the check passed, `spec` as it tidied it.
pub fn to_table(spec: &Value) -> Table {
    let format = format_of(spec.get("format"));
    let fmt = |n: f64| format.full(n);
    match text_at(spec, "component") {
        "stat-card" => Table {
            head: texts(&[
                "visuals-item",
                "visuals-value",
                "visuals-previous-value",
                "visuals-period",
            ]),
            numeric: vec![false, true, true, false],
            rows: list(spec, "stats")
                .iter()
                .map(|s| {
                    let own = s.get("format").map(|f| format_of(Some(f)));
                    let f = own.as_ref().unwrap_or(&format);
                    vec![
                        text_at(s, "label").to_owned(),
                        f.full(num_at(s, "value")),
                        s.get("previous").map(|p| f.full(num(p))).unwrap_or_default(),
                        text_at(s, "period").to_owned(),
                    ]
                })
                .collect(),
            note: None,
        },
        "bar-chart" => {
            let total = text_at(spec, "variant") == "stacked";
            let series = list(spec, "series");
            let mut head = texts(&["visuals-item"]);
            head.extend(series.iter().map(|s| text_at(s, "label").to_owned()));
            let mut numeric = vec![false];
            numeric.extend(series.iter().map(|_| true));
            if total {
                head.push(i18n::text("visuals-total").into());
                numeric.push(true);
            }
            let rows = list(spec, "data")
                .iter()
                .map(|d| {
                    let values: Vec<f64> = series
                        .iter()
                        .map(|s| d.get(text_at(s, "key")).map_or(0., num))
                        .collect();
                    let mut row = vec![js_string(d.get("label"))];
                    row.extend(values.iter().map(|&v| fmt(v)));
                    if total {
                        row.push(fmt(sum(values)));
                    }
                    row
                })
                .collect();
            Table {
                head,
                rows,
                numeric,
                note: None,
            }
        }
        "donut-chart" => {
            let data = list(spec, "data");
            let total = sum(data.iter().map(|d| num_at(d, "value").max(0.)));
            Table {
                head: texts(&["visuals-item", "visuals-value", "visuals-share"]),
                numeric: vec![false, true, true],
                rows: data
                    .iter()
                    .map(|d| {
                        let value = num_at(d, "value");
                        vec![
                            text_at(d, "label").to_owned(),
                            fmt(value),
                            if total != 0. {
                                percent(value.max(0.) / total * 100.)
                            } else {
                                String::new()
                            },
                        ]
                    })
                    .collect(),
                note: Some(i18n::text_with("visuals-table-total", [("total", fmt(total).into())])),
            }
        }
        "funnel-chart" => {
            let stages = list(spec, "stages");
            let first = stages.first().map_or(0., |s| num_at(s, "value"));
            Table {
                head: texts(&[
                    "visuals-stage",
                    "visuals-count",
                    "visuals-of-previous-stage",
                    "visuals-of-first-stage",
                ]),
                numeric: vec![false, true, true, true],
                rows: stages
                    .iter()
                    .enumerate()
                    .map(|(i, s)| {
                        let value = num_at(s, "value");
                        let previous = i.checked_sub(1).map_or(0., |p| num_at(&stages[p], "value"));
                        vec![
                            text_at(s, "label").to_owned(),
                            fmt(value),
                            if previous != 0. {
                                percent(value / previous * 100.)
                            } else {
                                String::new()
                            },
                            if first != 0. {
                                percent(value / first * 100.)
                            } else {
                                String::new()
                            },
                        ]
                    })
                    .collect(),
                note: None,
            }
        }
        "interactive-area-chart" => {
            let keys: Vec<&str> = spec
                .get("ranges")
                .and_then(Value::as_object)
                .map(|ranges| js::entries(ranges).into_iter().map(|(k, _)| k.as_str()).collect())
                .unwrap_or_default();
            let default = text_at(spec, "defaultRange");
            let key = if !default.is_empty() && spec["ranges"].get(default).is_some() {
                default
            } else {
                keys.first().copied().unwrap_or_default()
            };
            let points = spec["ranges"]
                .get(key)
                .and_then(Value::as_array)
                .map_or(&[][..], Vec::as_slice);
            let others: Vec<&str> = keys.iter().copied().filter(|k| *k != key).collect();
            let note = match (!others.is_empty(), points.len() > MAX_ROWS) {
                (true, true) => Some("visuals-table-range-latest"),
                (true, false) => Some("visuals-table-range"),
                (false, true) => Some("visuals-table-latest"),
                (false, false) => None,
            };
            let said = [
                ("range", key.into()),
                ("others", i18n::dotted(&others).into()),
                ("shown", i18n::plain(MAX_ROWS)),
                ("count", i18n::plain(points.len())),
            ];
            Table {
                head: texts(&["visuals-date", "visuals-value"]),
                numeric: vec![false, true],
                rows: latest(points, MAX_ROWS)
                    .iter()
                    .map(|p| vec![text_at(p, "date").to_owned(), fmt(num_at(p, "value"))])
                    .collect(),
                note: note.map(|id| i18n::text_with(id, said)),
            }
        }
        "activity-heatmap" => {
            let days = list(spec, "days");
            let total = sum(days.iter().map(|d| num_at(d, "value")));
            let active = days.iter().filter(|d| num_at(d, "value") > 0.).count();
            let mut top: Vec<&Value> = days.iter().collect();
            // Stable, as JavaScript's sort: the days of a value keep their order.
            top.sort_by(|a, b| {
                num_at(b, "value")
                    .partial_cmp(&num_at(a, "value"))
                    .unwrap_or(Ordering::Equal)
            });
            top.truncate(TOP_DAYS);
            Table {
                head: vec![
                    i18n::text("visuals-date").into(),
                    (spec.get("unit").and_then(Value::as_str))
                        .map_or_else(|| i18n::text("visuals-value").into(), str::to_owned),
                ],
                numeric: vec![false, true],
                rows: top
                    .iter()
                    .map(|d| vec![text_at(d, "date").to_owned(), fmt(num_at(d, "value"))])
                    .collect(),
                note: Some(i18n::text_with(
                    "visuals-table-days",
                    [
                        ("from", days.first().map_or("", |d| text_at(d, "date")).into()),
                        ("to", days.last().map_or("", |d| text_at(d, "date")).into()),
                        ("total", fmt(total).into()),
                        ("count", i18n::plain(active)),
                        ("top", i18n::plain(TOP_DAYS)),
                    ],
                )),
            }
        }
        "traffic-card" => {
            let channels = list(spec, "channels");
            let ranges = list(spec, "ranges");
            let range = ranges.first();
            let mut head = texts(&["visuals-interval"]);
            head.extend(channels.iter().map(|c| text_at(c, "label").to_owned()));
            head.push(i18n::text("visuals-total").into());
            let mut numeric = vec![false];
            numeric.extend(channels.iter().map(|_| true));
            numeric.push(true);
            let rows = range
                .map_or(&[][..], |r| list(r, "points"))
                .iter()
                .map(|p| {
                    let values: Vec<f64> = channels
                        .iter()
                        .map(|c| p.get("values").and_then(|v| v.get(text_at(c, "id"))).map_or(0., num))
                        .collect();
                    let mut row = vec![text_at(p, "label").to_owned()];
                    row.extend(values.iter().map(|&v| fmt(v)));
                    row.push(fmt(sum(values)));
                    row
                })
                .collect();
            Table {
                head,
                rows,
                numeric,
                note: range
                    .filter(|_| ranges.len() > 1)
                    .map(|r| i18n::text_with("visuals-table-tab", [("range", text_at(r, "label").into())])),
            }
        }
        "earnings" => {
            let money = currency(spec.get("currency").and_then(Value::as_str).unwrap_or("JPY"), None);
            let periods = list(spec, "periods");
            let Some(period) = periods
                .iter()
                .find(|p| !list(p, "sources").is_empty())
                .or(periods.first())
            else {
                return Table::default();
            };
            let sources = list(period, "sources");
            let total = sum(sources.iter().map(|s| num_at(s, "amount")));
            Table {
                head: texts(&[
                    "visuals-revenue-source",
                    "visuals-amount",
                    "visuals-share",
                    "visuals-since-previous",
                ]),
                numeric: vec![false, true, true, true],
                rows: sources
                    .iter()
                    .map(|s| {
                        let amount = num_at(s, "amount");
                        vec![
                            text_at(s, "label").to_owned(),
                            money.full(amount),
                            if total != 0. {
                                percent(amount / total * 100.)
                            } else {
                                String::new()
                            },
                            s.get("change")
                                .map(|c| {
                                    let c = num(c);
                                    format!("{}{}%", if c > 0. { "+" } else { "" }, plain(c))
                                })
                                .unwrap_or_default(),
                        ]
                    })
                    .collect(),
                note: Some(i18n::text_with(
                    if period.get("previous").is_some() {
                        "visuals-table-earnings-previous"
                    } else {
                        "visuals-table-earnings"
                    },
                    [
                        ("period", text_at(period, "label").into()),
                        ("total", money.full(total).into()),
                        ("previous", money.full(num_at(period, "previous")).into()),
                    ],
                )),
            }
        }
        "candlestick-chart" => {
            let code = spec.get("currency").and_then(Value::as_str).unwrap_or("USD");
            let price = currency(code, Some(currency_digits(code)));
            let bars = list(spec, "bars");
            Table {
                head: texts(&[
                    "visuals-date",
                    "visuals-open",
                    "visuals-high",
                    "visuals-low",
                    "visuals-close",
                    "visuals-volume",
                ]),
                numeric: vec![false, true, true, true, true, true],
                rows: latest(bars, MAX_BARS)
                    .iter()
                    .map(|b| {
                        let mut row = vec![text_at(b, "time").to_owned()];
                        row.extend(["open", "high", "low", "close"].map(|key| price.full(num_at(b, key))));
                        row.push(b.get("volume").map(|v| plain(num(v))).unwrap_or_default());
                        row
                    })
                    .collect(),
                note: (bars.len() > MAX_BARS).then(|| {
                    i18n::text_with(
                        "visuals-table-bars",
                        [("shown", i18n::plain(MAX_BARS)), ("count", i18n::plain(bars.len()))],
                    )
                }),
            }
        }
        "data-table" => {
            let columns = list(spec, "columns");
            Table {
                head: columns.iter().map(|c| text_at(c, "label").to_owned()).collect(),
                numeric: columns.iter().map(|c| text_at(c, "type") != "text").collect(),
                rows: sorted_rows(spec)
                    .into_iter()
                    .map(|row| {
                        columns
                            .iter()
                            .map(|c| cell_text(c, row.get(text_at(c, "key")), &format))
                            .collect()
                    })
                    .collect(),
                note: None,
            }
        }
        _ => Table::default(),
    }
}

/// `formatters(f)`: a `format` the check passed, the default where there is none.
fn format_of(value: Option<&Value>) -> Format {
    Format::read(value).unwrap_or_default()
}

fn currency(code: &str, digits: Option<u32>) -> Format {
    Format {
        style: Style::Currency,
        currency: Some(code.to_owned()),
        digits,
        ..Format::default()
    }
}

/// A `data-table`'s cell as text (`cellText`): "" when it is empty. A text column's number as JavaScript's `String`
/// writes it (a name, as a PR's number or a version); a number column's by its format, the block's when it has none; a
/// delta as a change in %; a sparkline as 「first → last」, its number when it has one.
pub fn cell_text(column: &Value, value: Option<&Value>, block: &Format) -> String {
    let Some(value) = value else {
        return String::new();
    };
    let format = || {
        column
            .get("format")
            .map_or_else(|| block.clone(), |f| format_of(Some(f)))
    };
    match text_at(column, "type") {
        "text" => js_string(Some(value)),
        "number" => value.as_f64().map(|n| format().full(n)).unwrap_or_default(),
        "delta" => value.as_f64().map(delta).unwrap_or_default(),
        "sparkline" => {
            let numbers: Vec<f64> = value
                .as_array()
                .map(|a| a.iter().map(num).collect())
                .unwrap_or_default();
            let format = format();
            match numbers.as_slice() {
                [] => String::new(),
                [one] => format.full(*one),
                [first, .., last] => i18n::from_to(Some(&format.full(*first)), &format.full(*last)),
            }
        }
        _ => String::new(),
    }
}

/// A delta (`deltaText`): 「+3.2%」「-1.5%」「0%」, to one decimal place as `Math.round` rounds (a half up, so -1.25 is
/// 「-1.2%」), and 「0%」 for what rounds to it.
fn delta(n: f64) -> String {
    let tenths = n * 10.;
    let floor = tenths.floor();
    let rounded = if tenths - floor >= 0.5 { floor + 1. } else { floor };
    let r = rounded / 10.;
    if r == 0. {
        return "0%".into();
    }
    format!("{}{}%", if r > 0. { "+" } else { "" }, plain(r))
}

/// What a row is sorted by (`sortValue`): a text column's text, a number's or delta's number.
#[derive(Debug, Clone, PartialEq)]
pub enum SortValue {
    Text(String),
    Number(f64),
}

/// What a `data-table`'s `column` sorts a cell holding `value` by (`sortValue`): none for an empty cell or a
/// sparkline.
pub fn sort_value(column: &Value, value: Option<&Value>) -> Option<SortValue> {
    let v = value?;
    if v.is_array() {
        return None;
    }
    if text_at(column, "type") == "text" {
        return Some(SortValue::Text(js_string(Some(v))));
    }
    v.as_f64().map(SortValue::Number)
}

/// A `data-table`'s rows in the order of its `defaultSort` (`sortedRows`), as they are without one or by a sparkline:
/// a cell with nothing in it last whichever way, the rows of a value in their order.
fn sorted_rows(spec: &Value) -> Vec<&Value> {
    let rows: Vec<&Value> = list(spec, "rows").iter().collect();
    let Some(sort) = spec.get("defaultSort") else {
        return rows;
    };
    let key = text_at(sort, "key");
    let Some(column) = list(spec, "columns")
        .iter()
        .find(|c| text_at(c, "key") == key)
        .filter(|c| text_at(c, "type") != "sparkline")
    else {
        return rows;
    };
    let desc = text_at(sort, "dir") == "desc";
    let mut keyed: Vec<(Option<SortValue>, &Value)> = rows
        .into_iter()
        .map(|row| (sort_value(column, row.get(key)), row))
        .collect();
    // Stable: the rows of a value keep their order.
    keyed.sort_by(|(a, _), (b, _)| match (a, b) {
        (None, None) => Ordering::Equal,
        (None, _) => Ordering::Greater,
        (_, None) => Ordering::Less,
        (Some(a), Some(b)) => {
            let order = match (a, b) {
                (SortValue::Number(x), SortValue::Number(y)) => x.partial_cmp(y).unwrap_or(Ordering::Equal),
                (SortValue::Text(x), SortValue::Text(y)) => natural(x, y),
                _ => Ordering::Equal,
            };
            if desc { order.reverse() } else { order }
        }
    });
    keyed.into_iter().map(|(_, row)| row).collect()
}

/// Texts in their natural order (`localeCompare` with `numeric`): the runs of digits by their values.
fn natural(a: &str, b: &str) -> Ordering {
    let runs = |s: &str| -> Vec<(bool, String)> {
        let mut out: Vec<(bool, String)> = vec![];
        for c in s.chars() {
            let digit = c.is_ascii_digit();
            match out.last_mut() {
                Some((d, run)) if *d == digit => run.push(c),
                _ => out.push((digit, c.to_string())),
            }
        }
        out
    };
    let (a, b) = (runs(a), runs(b));
    for (x, y) in a.iter().zip(&b) {
        let order = match (x, y) {
            ((true, x), (true, y)) => {
                let (x, y) = (x.trim_start_matches('0'), y.trim_start_matches('0'));
                x.len().cmp(&y.len()).then_with(|| x.cmp(y))
            }
            ((_, x), (_, y)) => x.cmp(y),
        };
        if order != Ordering::Equal {
            return order;
        }
    }
    a.len().cmp(&b.len())
}

/// The list at `key`; none where there is none.
fn list<'a>(value: &'a Value, key: &str) -> &'a [Value] {
    value.get(key).and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

/// The text at `key`; "" where there is none.
fn text_at<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or_default()
}

/// The number at `key`; 0 where there is none.
fn num_at(value: &Value, key: &str) -> f64 {
    value.get(key).map_or(0., num)
}

fn num(value: &Value) -> f64 {
    value.as_f64().unwrap_or_default()
}

/// `String(value)`: a text as it is, a number as JavaScript writes it (1200 as 「1200」).
fn js_string(value: Option<&Value>) -> String {
    match value {
        None => "undefined".into(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => js::number_json(n),
        Some(v) => js::stringify(v),
    }
}

/// The last `most` of `items`.
fn latest(items: &[Value], most: usize) -> &[Value] {
    &items[items.len().saturating_sub(most)..]
}

/// The texts `ids`: the names of the columns that are not the block's own.
fn texts(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|id| i18n::text(id).into()).collect()
}

/// Added from the first, as JavaScript's `reduce` does.
fn sum(values: impl IntoIterator<Item = f64>) -> f64 {
    values.into_iter().fold(0., |a, b| a + b)
}

fn percent(n: f64) -> String {
    format!("{}%", plain(n))
}
