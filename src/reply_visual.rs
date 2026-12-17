// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The `gasho-ui` blocks an agent puts in its reply (4rtofl/Gasho.Epic#647), read
//! as a title and a table: GPUI draws no charts, and the Web screen does. A block this does not read stays the code
//! block it was.
//!
//! What it reads, and the table of each component, follow the prototype's `common/visuals/table.ts` (`toTable`), and
//! its numbers `common/visuals/format.ts` (`formatters`), which writes them as `Intl.NumberFormat("ja-JP")` does.
//!
//! With the Beta feature `reply-data-table` (4rtofl/Gasho.Epic#851), a reply's `data-table` is its table too: its
//! columns are the head, its rows in the order of its `defaultSort`. Off, it is not read, and stays the code block.

pub mod check;
mod js;

use std::cmp::Ordering;

use serde::Deserialize;
use serde::de::{IgnoredAny, MapAccess, Visitor};
use serde_json::{Map, Value};

use check::CheckResult;

/// The language of the code block.
pub const LANG: &str = "gasho-ui";

/// A block's JSON past this is not drawn, as on the Web screen.
pub const MAX_JSON_BYTES: usize = 64 * 1024;

/// Under the table: GPUI draws no charts.
pub const WEB_NOTICE: &str = "図は Web の画面で表示されます";

/// Under a `data-table`'s table, which is the table itself: only sorting and searching it are the Web screen's.
pub const TABLE_NOTICE: &str = "並べ替えと検索は Web の画面でできます";

/// The component of a table (the Beta feature `reply-data-table`).
pub const DATA_TABLE: (&str, &str) = ("data-table", "Data Table");

/// The most columns, rows and cells a `data-table` has, as on the Web screen: one past them is not read.
pub const MAX_COLUMNS: usize = 8;
pub const MAX_TABLE_ROWS: usize = 500;
pub const MAX_CELLS: usize = 2000;

/// The most points a block holds, as on the Web screen.
pub const MAX_POINTS: usize = 2000;
/// The most series of a block: as many as the colours of the series, none used twice.
pub const MAX_SERIES: usize = 8;

/// The components a reply can use, with their names.
pub const COMPONENTS: [(&str, &str); 9] = [
    ("stat-card", "Stat Card"),
    ("bar-chart", "Bar Chart"),
    ("donut-chart", "Donut Chart"),
    ("interactive-area-chart", "Interactive Area Chart"),
    ("funnel-chart", "Funnel Chart"),
    ("activity-heatmap", "Activity Heatmap"),
    ("traffic-card", "Traffic Card"),
    ("earnings", "Earnings"),
    ("candlestick-chart", "Candlestick Chart"),
];

/// How many rows a series over time shows, the latest.
const MAX_ROWS: usize = 14;

/// A `gasho-ui` block read.
#[derive(Debug, Clone, PartialEq)]
pub struct Visual {
    pub component: String,
    /// Its `title`, or the component's name when it has none.
    pub title: String,
    pub caption: Option<String>,
    pub source: Option<String>,
    pub table: Table,
}

impl Visual {
    /// What is said under the table.
    pub fn notice(&self) -> &'static str {
        if self.component == DATA_TABLE.0 {
            TABLE_NOTICE
        } else {
            WEB_NOTICE
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Table {
    pub head: Vec<String>,
    pub rows: Vec<Vec<String>>,
    /// The columns of numbers, aligned to the right.
    pub numeric: Vec<bool>,
    /// A line under the table (a total, what was left out).
    pub note: Option<String>,
}

/// The code block of `lang` as a visual: when it is `gasho-ui` and [`read_with`] reads it.
pub fn of_code_block(lang: Option<&str>, code: &str, data_table: bool) -> Option<Visual> {
    if lang? != LANG {
        return None;
    }
    read_with(code, data_table)
}

/// A block's JSON as a visual, the Beta feature `reply-data-table` Off: a `data-table` is not read.
pub fn read(code: &str) -> Option<Visual> {
    read_with(code, false)
}

/// A block's JSON as a visual. None when it is not JSON, names no component a reply can use, or lacks what its
/// table needs or has it of another type. `data_table`: the Beta feature `reply-data-table` is enabled, and a
/// `data-table` is read too.
pub fn read_with(code: &str, data_table: bool) -> Option<Visual> {
    if code.len() > MAX_JSON_BYTES {
        return None;
    }
    let value: Value = serde_json::from_str(code).ok()?;
    let o = value.as_object()?;
    if o.get("v").is_some_and(|v| v.as_u64() != Some(1)) {
        return None;
    }
    let component = o.get("component")?.as_str()?;
    let name = COMPONENTS
        .iter()
        .chain(data_table.then_some(&DATA_TABLE))
        .find(|(id, _)| *id == component)?
        .1;
    let title = opt_text(o, "title")?;
    let caption = opt_text(o, "caption")?;
    let source = opt_text(o, "source")?;
    let format = Format::read(o.get("format"))?;
    let table = match component {
        "stat-card" => stat_card(o, &format),
        "bar-chart" => bar_chart(o, &format),
        "donut-chart" => donut_chart(o, &format),
        "funnel-chart" => funnel_chart(o, &format),
        "interactive-area-chart" => area_chart(o, code, &format),
        "activity-heatmap" => heatmap(o, &format),
        "traffic-card" => traffic_card(o, &format),
        "earnings" => earnings(o),
        "data-table" => table(o, &format),
        _ => candlestick(o),
    }?;
    Some(Visual {
        component: component.to_owned(),
        title: title
            .filter(|t| !t.trim().is_empty())
            .unwrap_or_else(|| name.to_owned()),
        caption: caption.filter(|t| !t.trim().is_empty()),
        source: source.filter(|t| !t.trim().is_empty()),
        table,
    })
}

/// A reply's `gasho-ui` block as gasho-web's `ReplyVisual` takes it: drawn when [`check::check_visual`] passes it; else
/// shown as one being made while the reply is being written, and as one that cannot be drawn once it is not.
#[derive(Debug, Clone, PartialEq)]
pub struct Read {
    /// Whether it is drawn, and why not.
    pub check: CheckResult,
    /// Its title and table, when it is drawn.
    pub visual: Option<Visual>,
    /// When it is not drawn: what of it can be read, as a table ([`loose_table`]).
    pub loose: Option<Table>,
    /// When it is not drawn: the name of the part it is for, as far as it is written ([`named`]).
    pub named: Option<&'static str>,
}

/// The block `code` as gasho-web's `ReplyVisual` takes it. `data_table`: the Beta feature `reply-data-table` is On.
pub fn read_block(code: &str, data_table: bool) -> Read {
    let check = check::check_visual(code, data_table);
    if check.ok {
        return Read {
            visual: read_with(code, data_table),
            check,
            loose: None,
            named: None,
        };
    }
    Read {
        visual: None,
        loose: loose_table(code),
        named: named(code, data_table),
        check,
    }
}

/// The name of the part a block names, as far as it is written (gasho-web's `VisualSkeleton`): its first
/// `/"component"\s*:\s*"([a-z-]+)"/`, when that is a part a reply can use.
pub fn named(code: &str, data_table: bool) -> Option<&'static str> {
    let id = code.match_indices("\"component\"").find_map(|(at, key)| {
        let rest = js::trim_start(&code[at + key.len()..]).strip_prefix(':')?;
        let rest = js::trim_start(rest).strip_prefix('"')?;
        let end = rest.find(|c: char| !(c.is_ascii_lowercase() || c == '-'))?;
        (end > 0 && rest[end..].starts_with('"')).then(|| &rest[..end])
    })?;
    COMPONENTS
        .iter()
        .chain(data_table.then_some(&DATA_TABLE))
        .find(|(component, _)| *component == id)
        .map(|(_, name)| *name)
}

/// The lists a block that cannot be drawn is looked into for a table, in order.
const LOOSE_LISTS: [&str; 6] = ["data", "stages", "stats", "days", "bars", "rows"];
/// The columns and the rows of that table, at most.
const LOOSE_COLUMNS: usize = 6;
const LOOSE_ROWS: usize = 50;

/// What can be read of a block that cannot be drawn, as a table (gasho-web's `looseTable`): the first of its lists
/// ([`LOOSE_LISTS`]) whose first item is an object (or an array), by the keys of its items, at most 6, in its first 50
/// rows; a column of numbers in all its items is aligned to the right. None when the block is not JSON or has no such
/// list, and where gasho-web's reading throws: an item `null` read for a key.
pub fn loose_table(code: &str) -> Option<Table> {
    let value: Value = serde_json::from_str(code).ok()?;
    let o = value.as_object()?;
    let list = LOOSE_LISTS.iter().find_map(|key| {
        o.get(*key)?
            .as_array()
            .filter(|list| list.first().is_some_and(is_js_object))
    })?;
    let mut head: Vec<String> = Vec::new();
    for key in list.iter().flat_map(js_keys) {
        if !head.contains(&key) {
            head.push(key);
        }
    }
    head.truncate(LOOSE_COLUMNS);
    let rows = list
        .iter()
        .take(LOOSE_ROWS)
        .map(|item| {
            head.iter()
                .map(|key| {
                    Some(match js_field(item, key)? {
                        None | Some(Value::Null) => String::new(),
                        Some(Value::Number(n)) => n.as_f64().map_or_else(String::new, plain),
                        Some(Value::String(s)) => s.clone(),
                        Some(Value::Bool(b)) => b.to_string(),
                        Some(v) => js::stringify(v),
                    })
                })
                .collect::<Option<Vec<_>>>()
        })
        .collect::<Option<Vec<_>>>()?;
    let numeric = head
        .iter()
        .map(|key| {
            // `every` stops at the first item that is not a number there, before an item `null` it would throw on.
            for item in list {
                if !matches!(js_field(item, key)?, Some(Value::Number(_))) {
                    return Some(false);
                }
            }
            Some(true)
        })
        .collect::<Option<Vec<_>>>()?;
    Some(Table {
        head,
        rows,
        numeric,
        note: None,
    })
}

/// `typeof value === "object" && value !== null`.
fn is_js_object(value: &Value) -> bool {
    value.is_object() || value.is_array()
}

/// `Object.keys(value)` of an object or an array; none for anything else.
fn js_keys(value: &Value) -> Vec<String> {
    match value {
        Value::Object(o) => js::entries(o).into_iter().map(|(k, _)| k.clone()).collect(),
        Value::Array(a) => (0..a.len()).map(|i| i.to_string()).collect(),
        _ => Vec::new(),
    }
}

/// `value[key]`: none where JavaScript gives `undefined`, and nothing at all where it throws (`null[key]`).
fn js_field<'a>(value: &'a Value, key: &str) -> Option<Option<&'a Value>> {
    match value {
        Value::Null => None,
        Value::Object(o) => Some(o.get(key)),
        Value::Array(a) => Some(js::index_key(key).and_then(|i| a.get(i as usize))),
        _ => Some(None),
    }
}

// ---- Reading -----------------------------------------------------------------------------------------------------

type Obj = Map<String, Value>;

/// An optional string: `Some(None)` when it is absent, `None` when it is of another type.
fn opt_text(o: &Obj, key: &str) -> Option<Option<String>> {
    match o.get(key) {
        None => Some(None),
        Some(v) => Some(Some(v.as_str()?.to_owned())),
    }
}

fn text(o: &Obj, key: &str) -> Option<String> {
    Some(o.get(key)?.as_str()?.to_owned())
}

/// An optional number: `Some(None)` when it is absent, `None` when it is of another type.
fn opt_num(o: &Obj, key: &str) -> Option<Option<f64>> {
    match o.get(key) {
        None => Some(None),
        Some(v) => Some(Some(v.as_f64()?)),
    }
}

fn num(o: &Obj, key: &str) -> Option<f64> {
    o.get(key)?.as_f64()
}

/// A list of objects, with one at least.
fn objects<'a>(o: &'a Obj, key: &str) -> Option<Vec<&'a Obj>> {
    let list = o.get(key)?.as_array()?;
    if list.is_empty() {
        return None;
    }
    list.iter().map(Value::as_object).collect()
}

fn opt_one_of(o: &Obj, key: &str, values: &[&str]) -> Option<Option<String>> {
    let value = opt_text(o, key)?;
    match value {
        Some(v) if !values.contains(&v.as_str()) => None,
        v => Some(v),
    }
}

/// An ISO 4217 code: three capitals.
fn opt_currency(o: &Obj, key: &str) -> Option<Option<String>> {
    let value = opt_text(o, key)?;
    match value {
        Some(c) if !(c.len() == 3 && c.bytes().all(|b| b.is_ascii_uppercase())) => None,
        c => Some(c),
    }
}

/// `{ "date", "value" }`, `least` at least.
fn dated(list: &Value, least: usize) -> Option<Vec<(String, f64)>> {
    let list = list.as_array()?;
    if list.len() < least {
        return None;
    }
    list.iter()
        .map(|p| {
            let p = p.as_object()?;
            Some((text(p, "date")?, num(p, "value")?))
        })
        .collect()
}

// ---- Tables ------------------------------------------------------------------------------------------------------

fn stat_card(o: &Obj, format: &Format) -> Option<Table> {
    let rows = objects(o, "stats")?
        .into_iter()
        .map(|s| {
            let label = text(s, "label")?;
            let value = num(s, "value")?;
            let previous = opt_num(s, "previous")?;
            let period = opt_text(s, "period")?;
            let own = Format::read(s.get("format"))?;
            let f = if s.contains_key("format") { &own } else { format };
            Some(vec![
                label,
                f.full(value),
                previous.map(|p| f.full(p)).unwrap_or_default(),
                period.unwrap_or_default(),
            ])
        })
        .collect::<Option<_>>()?;
    Some(Table {
        head: strings(&["項目", "値", "前の値", "期間"]),
        rows,
        numeric: vec![false, true, true, false],
        note: None,
    })
}

fn bar_chart(o: &Obj, format: &Format) -> Option<Table> {
    let total = opt_one_of(o, "variant", &["grouped", "stacked"])?.as_deref() == Some("stacked");
    let series = objects(o, "series")?
        .into_iter()
        .map(|s| Some((text(s, "key")?, text(s, "label")?)))
        .collect::<Option<Vec<_>>>()?;
    let rows = objects(o, "data")?
        .into_iter()
        .map(|d| {
            let label = text(d, "label")?;
            let values = series
                .iter()
                .map(|(key, _)| match d.get(key) {
                    None | Some(Value::Null) => Some(0.),
                    Some(v) => v.as_f64(),
                })
                .collect::<Option<Vec<_>>>()?;
            let mut row = vec![label];
            row.extend(values.iter().map(|&v| format.full(v)));
            if total {
                row.push(format.full(sum(&values)));
            }
            Some(row)
        })
        .collect::<Option<_>>()?;
    let mut head = vec!["項目".to_owned()];
    head.extend(series.iter().map(|(_, label)| label.clone()));
    let mut numeric = vec![false];
    numeric.extend(series.iter().map(|_| true));
    if total {
        head.push("合計".into());
        numeric.push(true);
    }
    Some(Table {
        head,
        rows,
        numeric,
        note: None,
    })
}

fn donut_chart(o: &Obj, format: &Format) -> Option<Table> {
    let data = labelled(o, "data")?;
    let total = data.iter().fold(0., |a, (_, v)| a + v.max(0.));
    Some(Table {
        head: strings(&["項目", "値", "割合"]),
        rows: data
            .iter()
            .map(|(label, value)| {
                vec![
                    label.clone(),
                    format.full(*value),
                    if total != 0. {
                        percent(value.max(0.) / total * 100.)
                    } else {
                        String::new()
                    },
                ]
            })
            .collect(),
        numeric: vec![false, true, true],
        note: Some(format!("合計 {}", format.full(total))),
    })
}

fn funnel_chart(o: &Obj, format: &Format) -> Option<Table> {
    let stages = labelled(o, "stages")?;
    let first = stages[0].1;
    Some(Table {
        head: strings(&["段階", "数", "前の段階から", "最初から"]),
        rows: stages
            .iter()
            .enumerate()
            .map(|(i, (label, value))| {
                let from_previous = match i.checked_sub(1).map(|p| stages[p].1) {
                    Some(previous) if previous != 0. => percent(value / previous * 100.),
                    _ => String::new(),
                };
                vec![
                    label.clone(),
                    format.full(*value),
                    from_previous,
                    if first != 0. {
                        percent(value / first * 100.)
                    } else {
                        String::new()
                    },
                ]
            })
            .collect(),
        numeric: vec![false, true, true, true],
        note: None,
    })
}

/// `{ "label", "value" }`, one at least.
fn labelled(o: &Obj, key: &str) -> Option<Vec<(String, f64)>> {
    objects(o, key)?
        .into_iter()
        .map(|d| Some((text(d, "label")?, num(d, "value")?)))
        .collect()
}

fn area_chart(o: &Obj, code: &str, format: &Format) -> Option<Table> {
    let ranges = o.get("ranges")?.as_object()?;
    if ranges.is_empty() {
        return None;
    }
    let ranges: Vec<(String, Vec<(String, f64)>)> = range_keys(code)?
        .into_iter()
        .map(|key| {
            let points = dated(ranges.get(&key)?, 0)?;
            Some((key, points))
        })
        .collect::<Option<_>>()?;
    let default = opt_text(o, "defaultRange")?;
    let (key, points) = default
        .and_then(|d| ranges.iter().find(|(key, _)| *key == d))
        .unwrap_or(&ranges[0]);
    let others: Vec<&str> = ranges.iter().map(|(k, _)| k.as_str()).filter(|k| k != key).collect();
    let mut notes = vec![];
    if !others.is_empty() {
        notes.push(format!("期間「{key}」を表にしています（ほかに {}）", others.join("・")));
    }
    if points.len() > MAX_ROWS {
        notes.push(format!("直近の {MAX_ROWS} 点だけ（全 {} 点）", points.len()));
    }
    Some(Table {
        head: strings(&["日付", "値"]),
        rows: points[points.len().saturating_sub(MAX_ROWS)..]
            .iter()
            .map(|(date, value)| vec![date.clone(), format.full(*value)])
            .collect(),
        numeric: vec![false, true],
        note: (!notes.is_empty()).then(|| notes.join("。")),
    })
}

/// The keys of `ranges` in the order JavaScript's `Object.keys` gives them: those that are array indices first,
/// ascending, then the others as written. The map `serde_json` reads into sorts them.
fn range_keys(code: &str) -> Option<Vec<String>> {
    #[derive(Deserialize)]
    struct Ranges {
        ranges: Keys,
    }
    struct Keys(Vec<String>);
    impl<'de> Deserialize<'de> for Keys {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            struct KeysVisitor;
            impl<'de> Visitor<'de> for KeysVisitor {
                type Value = Keys;
                fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                    f.write_str("an object")
                }
                fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Keys, A::Error> {
                    let mut keys: Vec<String> = vec![];
                    while let Some(key) = map.next_key::<String>()? {
                        map.next_value::<IgnoredAny>()?;
                        // A key written again keeps the place it was first written at.
                        if !keys.contains(&key) {
                            keys.push(key);
                        }
                    }
                    Ok(Keys(keys))
                }
            }
            deserializer.deserialize_map(KeysVisitor)
        }
    }
    let Keys(keys) = serde_json::from_str::<Ranges>(code).ok()?.ranges;
    let index = |key: &str| {
        (key == "0" || !key.starts_with('0'))
            .then(|| key.parse::<u32>().ok())
            .flatten()
            .filter(|&n| n != u32::MAX && key.bytes().all(|b| b.is_ascii_digit()))
    };
    let (mut indices, others): (Vec<String>, Vec<String>) = keys.into_iter().partition(|k| index(k).is_some());
    indices.sort_by_key(|k| index(k));
    indices.extend(others);
    Some(indices)
}

fn heatmap(o: &Obj, format: &Format) -> Option<Table> {
    let unit = opt_text(o, "unit")?;
    let days = dated(o.get("days")?, 1)?;
    let total = sum(&days.iter().map(|(_, v)| *v).collect::<Vec<_>>());
    let active = days.iter().filter(|(_, v)| *v > 0.).count();
    let mut top = days.clone();
    // Stable, as JavaScript's sort is: the days of a value keep their order.
    top.sort_by(|a, b| b.1.total_cmp(&a.1));
    top.truncate(7);
    Some(Table {
        head: vec!["日付".into(), unit.unwrap_or_else(|| "値".into())],
        rows: top
            .into_iter()
            .map(|(date, value)| vec![date, format.full(value)])
            .collect(),
        numeric: vec![false, true],
        note: Some(format!(
            "{} 〜 {}：合計 {}、{active} 日に活動（多い 7 日を表にしています）",
            days[0].0,
            days[days.len() - 1].0,
            format.full(total)
        )),
    })
}

fn traffic_card(o: &Obj, format: &Format) -> Option<Table> {
    opt_text(o, "unit")?;
    let channels = objects(o, "channels")?
        .into_iter()
        .map(|c| Some((text(c, "id")?, text(c, "label")?)))
        .collect::<Option<Vec<_>>>()?;
    let ranges = objects(o, "ranges")?;
    let range = ranges[0];
    let label = text(range, "label")?;
    let points = range.get("points")?.as_array()?;
    let rows = points
        .iter()
        .map(|p| {
            let p = p.as_object()?;
            let label = text(p, "label")?;
            let values = p.get("values")?.as_object()?;
            let values = channels
                .iter()
                .map(|(id, _)| match values.get(id) {
                    None | Some(Value::Null) => Some(0.),
                    Some(v) => v.as_f64(),
                })
                .collect::<Option<Vec<_>>>()?;
            let mut row = vec![label];
            row.extend(values.iter().map(|&v| format.full(v)));
            row.push(format.full(sum(&values)));
            Some(row)
        })
        .collect::<Option<_>>()?;
    // The other ranges are only checked for what the table would need of them.
    for r in &ranges[1..] {
        text(r, "label")?;
        r.get("points")?.as_array()?;
    }
    let mut head = vec!["区間".to_owned()];
    head.extend(channels.iter().map(|(_, label)| label.clone()));
    head.push("合計".into());
    let mut numeric = vec![false];
    numeric.extend(channels.iter().map(|_| true));
    numeric.push(true);
    Some(Table {
        head,
        rows,
        numeric,
        note: (ranges.len() > 1).then(|| format!("「{label}」を表にしています")),
    })
}

fn earnings(o: &Obj) -> Option<Table> {
    let currency = opt_currency(o, "currency")?.unwrap_or_else(|| "JPY".into());
    let money = Format {
        style: Style::Currency,
        currency: Some(currency),
        ..Format::default()
    };
    struct Period {
        label: String,
        previous: Option<f64>,
        sources: Vec<(String, f64, Option<f64>)>,
    }
    let periods = objects(o, "periods")?
        .into_iter()
        .map(|p| {
            let sources = p
                .get("sources")?
                .as_array()?
                .iter()
                .map(|s| {
                    let s = s.as_object()?;
                    Some((text(s, "label")?, num(s, "amount")?, opt_num(s, "change")?))
                })
                .collect::<Option<_>>()?;
            Some(Period {
                label: text(p, "label")?,
                previous: opt_num(p, "previous")?,
                sources,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    let period = periods.iter().find(|p| !p.sources.is_empty()).unwrap_or(&periods[0]);
    let total = sum(&period.sources.iter().map(|s| s.1).collect::<Vec<_>>());
    Some(Table {
        head: strings(&["出どころ", "金額", "割合", "前の期間から"]),
        rows: period
            .sources
            .iter()
            .map(|(label, amount, change)| {
                vec![
                    label.clone(),
                    money.full(*amount),
                    if total != 0. {
                        percent(amount / total * 100.)
                    } else {
                        String::new()
                    },
                    change
                        .map(|c| format!("{}{}%", if c > 0. { "+" } else { "" }, plain(c)))
                        .unwrap_or_default(),
                ]
            })
            .collect(),
        numeric: vec![false, true, true, true],
        note: Some(format!(
            "{}：合計 {}{}",
            period.label,
            money.full(total),
            period
                .previous
                .map(|p| format!("（前の期間 {}）", money.full(p)))
                .unwrap_or_default()
        )),
    })
}

fn candlestick(o: &Obj) -> Option<Table> {
    let currency = opt_currency(o, "currency")?.unwrap_or_else(|| "USD".into());
    let price = Format {
        style: Style::Currency,
        digits: Some(if currency == "JPY" { 0 } else { 2 }),
        currency: Some(currency),
        ..Format::default()
    };
    let bars = objects(o, "bars")?
        .into_iter()
        .map(|b| {
            Some([
                text(b, "time")?,
                price.full(num(b, "open")?),
                price.full(num(b, "high")?),
                price.full(num(b, "low")?),
                price.full(num(b, "close")?),
                opt_num(b, "volume")?.map(plain).unwrap_or_default(),
            ])
        })
        .collect::<Option<Vec<_>>>()?;
    Some(Table {
        head: strings(&["日付", "始値", "高値", "安値", "終値", "出来高"]),
        rows: bars[bars.len().saturating_sub(10)..]
            .iter()
            .map(|b| b.to_vec())
            .collect(),
        numeric: vec![false, true, true, true, true, true],
        note: (bars.len() > 10).then(|| format!("直近の 10 本を表にしています（全 {} 本）", bars.len())),
    })
}

/// A column of a `data-table`.
struct Column {
    key: String,
    label: String,
    kind: Kind,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Text,
    /// Written by the column's `format`, or the block's.
    Number(usize),
    /// Its first and last numbers, written as a number's; the rows are not sorted by it.
    Sparkline(usize),
    /// A change in percentage points: 「+3.2%」.
    Delta,
}

/// A cell of a `data-table`.
enum Cell {
    Empty,
    /// A text column's: as written, or a number as JavaScript's `String` writes it (a name, as a PR's number).
    Text(String),
    Number(f64),
    Numbers(Vec<f64>),
}

/// A `data-table` (4rtofl/Gasho.Epic#851), as gasho-web's `check.ts` reads it: 1 to 8 columns, 1 to 500 rows and
/// 2000 cells at most. What the check only warns of and drops (a `format` or `goodWhen` of the right shape where the
/// column does not use it, a `defaultSort` by a column there is not or a sparkline's) is passed over.
fn table(o: &Obj, format: &Format) -> Option<Table> {
    let mut formats: Vec<Format> = vec![];
    let columns = objects(o, "columns")?
        .into_iter()
        .map(|c| {
            let key = text(c, "key")?;
            let label = text(c, "label")?;
            if key.is_empty() || label.is_empty() {
                return None;
            }
            if let Some(primary) = c.get("primary") {
                primary.as_bool()?;
            }
            // Checked on every column; used only where it writes numbers.
            let own = Format::read(c.get("format"))?;
            opt_one_of(c, "goodWhen", &["up", "down", "neither"])?;
            let mut formatted = || {
                formats.push(if c.contains_key("format") {
                    own.clone()
                } else {
                    format.clone()
                });
                formats.len() - 1
            };
            let kind = match text(c, "type")?.as_str() {
                "text" => Kind::Text,
                "number" => Kind::Number(formatted()),
                "sparkline" => Kind::Sparkline(formatted()),
                "delta" => Kind::Delta,
                _ => return None,
            };
            Some(Column { key, label, kind })
        })
        .collect::<Option<Vec<_>>>()?;
    let keys: Vec<&str> = columns.iter().map(|c| c.key.as_str()).collect();
    if columns.len() > MAX_COLUMNS || (1..keys.len()).any(|i| keys[..i].contains(&keys[i])) {
        return None;
    }
    let rows = objects(o, "rows")?;
    if rows.len() > MAX_TABLE_ROWS || rows.len() * columns.len() > MAX_CELLS {
        return None;
    }
    let mut rows = rows
        .into_iter()
        .map(|r| {
            columns
                .iter()
                .map(|c| {
                    let value = match r.get(&c.key) {
                        None | Some(Value::Null) => return Some(Cell::Empty),
                        Some(v) => v,
                    };
                    Some(match c.kind {
                        Kind::Text => match value {
                            Value::String(t) => Cell::Text(t.clone()),
                            v => {
                                let n = js_string(v.as_f64()?);
                                Cell::Text(n)
                            }
                        },
                        Kind::Number(_) | Kind::Delta => Cell::Number(value.as_f64()?),
                        Kind::Sparkline(_) => {
                            Cell::Numbers(value.as_array()?.iter().map(Value::as_f64).collect::<Option<_>>()?)
                        }
                    })
                })
                .collect::<Option<Vec<_>>>()
        })
        .collect::<Option<Vec<_>>>()?;
    let sort = match o.get("defaultSort") {
        None => None,
        Some(s) => {
            let s = s.as_object()?;
            let key = text(s, "key").filter(|k| !k.is_empty())?;
            let desc = opt_one_of(s, "dir", &["asc", "desc"])?.as_deref() == Some("desc");
            keys.iter()
                .position(|k| *k == key)
                .filter(|&i| !matches!(columns[i].kind, Kind::Sparkline(_)))
                .map(|i| (i, desc))
        }
    };
    if let Some((column, desc)) = sort {
        // Stable: the rows of a value keep their order. A cell with nothing in it goes last, either way.
        rows.sort_by(|a, b| {
            let order = match (&a[column], &b[column]) {
                (Cell::Empty, Cell::Empty) => return Ordering::Equal,
                (Cell::Empty, _) => return Ordering::Greater,
                (_, Cell::Empty) => return Ordering::Less,
                (Cell::Text(x), Cell::Text(y)) => natural(x, y),
                (Cell::Number(x), Cell::Number(y)) => x.total_cmp(y),
                _ => Ordering::Equal,
            };
            if desc { order.reverse() } else { order }
        });
    }
    Some(Table {
        head: columns.iter().map(|c| c.label.clone()).collect(),
        rows: rows
            .iter()
            .map(|row| {
                row.iter()
                    .zip(&columns)
                    .map(|(cell, column)| match (cell, column.kind) {
                        (Cell::Text(t), _) => t.clone(),
                        (Cell::Number(n), Kind::Delta) => delta(*n),
                        (Cell::Number(n), Kind::Number(f)) => formats[f].full(*n),
                        (Cell::Numbers(ns), Kind::Sparkline(f)) => match ns.as_slice() {
                            [] => String::new(),
                            [one] => formats[f].full(*one),
                            [first, .., last] => format!("{} → {}", formats[f].full(*first), formats[f].full(*last)),
                        },
                        _ => String::new(),
                    })
                    .collect()
            })
            .collect(),
        numeric: columns.iter().map(|c| c.kind != Kind::Text).collect(),
        note: None,
    })
}

/// A change in percentage points, signed, to one decimal place: 「+3.2%」「-1.5%」「0%」, and 「0%」 for one that
/// rounds to it.
fn delta(n: f64) -> String {
    let abs = plain(n.abs());
    match abs.as_str() {
        "0" => "0%".into(),
        _ if n > 0. => format!("+{abs}%"),
        _ => format!("-{abs}%"),
    }
}

/// `n` as JavaScript's `String` writes it, for the numbers a block has: 1200 as 「1200」.
fn js_string(n: f64) -> String {
    if n == n.trunc() && n.abs() < 1e21 {
        format!("{}", n as i128)
    } else {
        format!("{n}")
    }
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

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|&s| s.to_owned()).collect()
}

/// Added from the first, as JavaScript's `reduce` does.
fn sum(values: &[f64]) -> f64 {
    values.iter().fold(0., |a, b| a + b)
}

/// A number to one decimal place, with no unit.
fn plain(n: f64) -> String {
    number(n, 0, 1, Grouping::Always)
}

fn percent(n: f64) -> String {
    format!("{}%", plain(n))
}

// ---- Numbers -----------------------------------------------------------------------------------------------------

/// How a block's numbers are written: its `format`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Format {
    pub style: Style,
    /// After the number, in the number style.
    pub unit: Option<String>,
    /// ISO 4217, in the currency style; JPY when absent.
    pub currency: Option<String>,
    /// The most decimal places.
    pub digits: Option<u32>,
    /// Short, as 「1280万」.
    pub compact: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Style {
    #[default]
    Number,
    Percent,
    Currency,
    Duration,
}

impl Format {
    /// A `format`: none when it is absent; None when it is not one.
    pub fn read(value: Option<&Value>) -> Option<Self> {
        let Some(value) = value else {
            return Some(Self::default());
        };
        let f = value.as_object()?;
        let style = match opt_text(f, "style")?.as_deref() {
            None | Some("number") => Style::Number,
            Some("percent") => Style::Percent,
            Some("currency") => Style::Currency,
            Some("duration") => Style::Duration,
            Some(_) => return None,
        };
        let digits = match f.get("digits") {
            None => None,
            Some(d) => Some(d.as_u64().filter(|&d| d <= 6)? as u32),
        };
        let compact = match f.get("compact") {
            None => false,
            Some(c) => c.as_bool()?,
        };
        Some(Self {
            style,
            unit: opt_text(f, "unit")?,
            currency: opt_currency(f, "currency")?,
            digits,
            compact,
        })
    }

    /// `n` as a heading, a table's cell or a tooltip writes it.
    pub fn full(&self, n: f64) -> String {
        match self.style {
            Style::Percent => format!("{}%", number(n, 0, self.digits.unwrap_or(1), Grouping::Always)),
            Style::Currency => {
                let currency = self.currency.as_deref().unwrap_or("JPY");
                if self.compact {
                    return money(n, currency, compact);
                }
                let most = self.digits.unwrap_or(if currency == "JPY" { 0 } else { 2 });
                let least = currency_digits(currency).min(most);
                money(n, currency, |abs| number(abs, least, most, Grouping::Always))
            }
            Style::Duration => duration(n),
            Style::Number => {
                let written = if self.compact {
                    compact(n)
                } else {
                    number(n, 0, self.digits.unwrap_or(1), Grouping::Always)
                };
                match &self.unit {
                    Some(unit) => format!("{written} {unit}"),
                    None => written,
                }
            }
        }
    }
}

/// The sign, then the currency's symbol, then the number.
fn money(n: f64, currency: &str, digits: impl Fn(f64) -> String) -> String {
    let sign = if n.is_sign_negative() { "-" } else { "" };
    format!("{sign}{}{}", currency_symbol(currency), digits(n.abs()))
}

/// What `Intl.NumberFormat("ja-JP")` writes before an amount in the currency.
fn currency_symbol(currency: &str) -> String {
    let symbol = match currency {
        "AUD" => "A$",
        "BRL" => "R$",
        "CAD" => "CA$",
        "CNY" => "元\u{a0}",
        "EUR" => "€",
        "GBP" => "£",
        "HKD" => "HK$",
        "ILS" => "₪",
        "INR" => "₹",
        "JPY" => "￥",
        "KRW" => "₩",
        "MXN" => "MX$",
        "NZD" => "NZ$",
        "TWD" => "NT$",
        "USD" => "$",
        "VND" => "₫",
        "XAF" => "FCFA\u{a0}",
        "XCD" => "EC$",
        "XCG" => "Cg\u{a0}",
        "XOF" => "F\u{a0}CFA\u{a0}",
        "XPF" => "CFPF\u{a0}",
        _ => return format!("{currency}\u{a0}"),
    };
    symbol.to_owned()
}

/// The decimal places the currency uses (ISO 4217, as `Intl.NumberFormat` knows them).
fn currency_digits(currency: &str) -> u32 {
    match currency {
        "BHD" | "JOD" | "KWD" | "LYD" | "OMR" | "TND" => 3,
        "AFN" | "ALL" | "BIF" | "CLP" | "COP" | "DJF" | "GNF" | "HUF" | "IDR" | "IQD" | "IRR" | "ISK" | "JPY"
        | "KMF" | "KPW" | "KRW" | "LAK" | "LBP" | "MGA" | "MMK" | "PKR" | "PYG" | "RWF" | "SLL" | "SOS" | "SYP"
        | "UGX" | "VND" | "VUV" | "XAF" | "XOF" | "XPF" | "YER" => 0,
        _ => 2,
    }
}

/// 「8 分 20 秒」.
fn duration(sec: f64) -> String {
    // Math.round: the nearer whole number, and the larger at a half.
    let floor = sec.floor();
    let s = (if sec - floor >= 0.5 { floor + 1. } else { floor }) as i64;
    if s < 60 {
        return format!("{s} 秒");
    }
    let (m, r) = (s.div_euclid(60), s % 60);
    if m < 60 {
        return if r != 0 {
            format!("{m} 分 {r} 秒")
        } else {
            format!("{m} 分")
        };
    }
    let (h, mm) = (m.div_euclid(60), m % 60);
    if mm != 0 {
        format!("{h} 時間 {mm} 分")
    } else {
        format!("{h} 時間")
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Grouping {
    Always,
    /// Only from 10,000: the compact notation's.
    Min2,
}

/// The units of the compact notation in Japanese, by four places.
const COMPACT_UNITS: [&str; 5] = ["", "万", "億", "兆", "京"];

/// 「1.2万」「1280万」: to one decimal place, in the largest unit it reaches once rounded.
fn compact(n: f64) -> String {
    let sign = if n.is_sign_negative() { "-" } else { "" };
    let dec = Decimal::of(n.abs());
    let mut unit = (0..COMPACT_UNITS.len())
        .rev()
        .find(|&u| dec.int_len() > 4 * u)
        .unwrap_or(0);
    loop {
        let rounded = dec.shifted(-4 * unit as i32).rounded(1);
        if rounded.int_len() > 4 && unit + 1 < COMPACT_UNITS.len() {
            unit += 1;
            continue;
        }
        return format!("{sign}{}{}", rounded.written(0, Grouping::Min2), COMPACT_UNITS[unit]);
    }
}

/// `n` with `least` to `most` decimal places, rounded half away from zero on the shortest decimal that reads back
/// as it, as `Intl.NumberFormat` does.
fn number(n: f64, least: u32, most: u32, grouping: Grouping) -> String {
    let sign = if n.is_sign_negative() { "-" } else { "" };
    let written = Decimal::of(n.abs()).rounded(most).written(least, grouping);
    format!("{sign}{written}")
}

/// A decimal: `digits` with the point after the first `point` of them (before them when it is not positive, past
/// them when it is beyond).
#[derive(Clone)]
struct Decimal {
    digits: Vec<u8>,
    point: i32,
}

impl Decimal {
    /// A number not negative, as its shortest decimal.
    fn of(abs: f64) -> Self {
        let text = if abs.is_finite() { format!("{abs}") } else { "0".into() };
        let (int, frac) = text.split_once('.').unwrap_or((&text, ""));
        let int = int.trim_start_matches('0');
        Self {
            digits: int.bytes().chain(frac.bytes()).map(|b| b - b'0').collect(),
            point: int.len() as i32,
        }
    }

    /// The digits before the point, leading zeros left out.
    fn int_len(&self) -> usize {
        let before = &self.digits[..self.point.clamp(0, self.digits.len() as i32) as usize];
        let zeros = before.iter().take_while(|&&d| d == 0).count();
        if before.len() == zeros {
            0
        } else {
            (self.point as usize).saturating_sub(zeros)
        }
    }

    fn shifted(&self, by: i32) -> Self {
        Self {
            digits: self.digits.clone(),
            point: self.point + by,
        }
    }

    /// Rounded to `places` decimal places, a half up.
    fn rounded(&self, places: u32) -> Self {
        let mut digits = self.digits.clone();
        let mut point = self.point;
        if point < 0 {
            let pad = (-point) as usize;
            digits.splice(0..0, std::iter::repeat_n(0, pad));
            point = 0;
        }
        let keep = point as usize + places as usize;
        if keep >= digits.len() {
            return Self { digits, point };
        }
        let up = digits[keep] >= 5;
        digits.truncate(keep);
        if up {
            let mut at = keep;
            loop {
                if at == 0 {
                    digits.insert(0, 1);
                    point += 1;
                    break;
                }
                at -= 1;
                if digits[at] == 9 {
                    digits[at] = 0;
                } else {
                    digits[at] += 1;
                    break;
                }
            }
        }
        Self { digits, point }
    }

    /// With `least` decimal places at least, the trailing zeros past them left out.
    fn written(&self, least: u32, grouping: Grouping) -> String {
        let point = self.point.max(0) as usize;
        let digit = |i: usize| self.digits.get(i).copied().unwrap_or(0);
        let int: String = (0..point)
            .map(|i| (b'0' + digit(i)) as char)
            .skip_while(|&c| c == '0')
            .collect();
        let int = if int.is_empty() { "0".to_owned() } else { int };
        let mut frac: Vec<u8> = self.digits.iter().skip(point).copied().collect();
        while frac.len() > least as usize && frac.last() == Some(&0) {
            frac.pop();
        }
        frac.resize(frac.len().max(least as usize), 0);
        let grouped = if grouping == Grouping::Always || int.len() >= 5 {
            group(&int)
        } else {
            int
        };
        if frac.is_empty() {
            grouped
        } else {
            let frac: String = frac.iter().map(|&d| (b'0' + d) as char).collect();
            format!("{grouped}.{frac}")
        }
    }
}

fn group(int: &str) -> String {
    let mut out = String::with_capacity(int.len() + int.len() / 3);
    for (i, c) in int.chars().enumerate() {
        if i > 0 && (int.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}
