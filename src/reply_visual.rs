// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The `gasho-ui` blocks an agent puts in its reply (4rtofl/Gasho.Epic#647), as gasho-web's
//! `components/reply-visuals/reply-visual.tsx` takes them: a block its check passes ([`check`]) is a figure, with its
//! title, caption, source and table ([`table`]); one it does not is one being made or one that cannot be drawn.
//!
//! Numbers are written as its `lib/reply-visuals/format.ts` (`formatters`) writes them, as `Intl.NumberFormat("ja-JP")`
//! does.
//!
//! With the trial feature `reply-data-table` (4rtofl/Gasho.Epic#851), a reply's `data-table` is a figure too. Off, its
//! check does not pass it.

pub mod check;
mod js;
pub mod table;

use serde_json::{Map, Value};

use check::CheckResult;

use crate::i18n::{self, number_units};

/// The language of the code block.
pub const LANG: &str = "gasho-ui";

/// A block's JSON past this is not drawn, as on the Web screen.
pub const MAX_JSON_BYTES: usize = 64 * 1024;

/// The component of a table (the trial feature `reply-data-table`).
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

/// A `gasho-ui` block its check passed: a figure (gasho-web's `VisualFrame`).
#[derive(Debug, Clone, PartialEq)]
pub struct Visual {
    pub component: String,
    pub title: Option<String>,
    pub caption: Option<String>,
    pub source: Option<String>,
    /// What 「表で見る」 shows ([`table::to_table`]).
    pub table: Table,
    /// The JSON its check tidied, as 「JSON をコピー」 copies it ([`check::stringify`]).
    pub json: String,
}

impl Visual {
    /// The figure of `spec`, a block as its check tidied it ([`CheckResult::spec`]).
    pub fn of(spec: &Value) -> Self {
        let text = |key| spec.get(key).and_then(Value::as_str).map(str::to_owned);
        Self {
            component: text("component").unwrap_or_default(),
            title: text("title"),
            caption: text("caption"),
            source: text("source"),
            table: table::to_table(spec),
            json: check::stringify(spec, ""),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Table {
    pub head: Vec<String>,
    pub rows: Vec<Vec<String>>,
    /// The columns of numbers, aligned to the right.
    pub numeric: Vec<bool>,
    /// A line under the table (a total, what was left out).
    pub note: Option<String>,
}

/// A reply's `gasho-ui` block as gasho-web's `ReplyVisual` takes it: drawn when [`check::check_visual`] passes it; else
/// shown as one being made while the reply is being written, and as one that cannot be drawn once it is not.
#[derive(Debug, Clone, PartialEq)]
pub struct Read {
    /// Whether it is drawn, and why not.
    pub check: CheckResult,
    /// The figure, when it is drawn.
    pub visual: Option<Visual>,
    /// When it is not drawn: what of it can be read, as a table ([`loose_table`]).
    pub loose: Option<Table>,
    /// When it is not drawn: the name of the part it is for, as far as it is written ([`named`]).
    pub named: Option<&'static str>,
}

/// The block `code` as gasho-web's `ReplyVisual` takes it. `data_table`: the trial feature `reply-data-table` is On.
pub fn read_block(code: &str, data_table: bool) -> Read {
    let check = check::check_visual(code, data_table);
    if let Some(spec) = check.spec.as_ref() {
        return Read {
            visual: Some(Visual::of(spec)),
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

/// An ISO 4217 code: three capitals.
fn opt_currency(o: &Obj, key: &str) -> Option<Option<String>> {
    let value = opt_text(o, key)?;
    match value {
        Some(c) if !(c.len() == 3 && c.bytes().all(|b| b.is_ascii_uppercase())) => None,
        c => Some(c),
    }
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
            // The check writes its numbers as f64s: `0.0`, which `as_u64` does not read.
            Some(d) => Some(d.as_f64().filter(|d| d.fract() == 0.0 && (0.0..=6.0).contains(d))? as u32),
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

    /// Axis labels omit the unit and use compact notation (Web's `formatters.tick`).
    pub fn tick(&self, n: f64) -> String {
        match self.style {
            Style::Number => compact(n),
            Style::Currency => money(n, self.currency.as_deref().unwrap_or("JPY"), compact),
            Style::Percent => self.full(n),
            Style::Duration => {
                let s = rounded_seconds(n);
                let m = s.div_euclid(60);
                let ss = s % 60;
                if m < 60 {
                    format!("{m}:{ss:02}")
                } else {
                    format!("{}:{:02}:{ss:02}", m / 60, m % 60)
                }
            }
        }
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
                let most = self.digits.unwrap_or_else(|| currency_digits(currency));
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

/// A number to one decimal place, with no unit.
fn plain(n: f64) -> String {
    number(n, 0, 1, Grouping::Always)
}

/// The sign, then the currency's symbol, then the number.
fn money(n: f64, currency: &str, digits: impl Fn(f64) -> String) -> String {
    let sign = if n.is_sign_negative() { "-" } else { "" };
    format!("{sign}{}{}", currency_symbol(currency), digits(n.abs()))
}

/// What `Intl.NumberFormat("ja-JP")` writes before an amount in the currency, the yen's and the yuan's as the language
/// writes them.
fn currency_symbol(currency: &str) -> String {
    let symbol = match currency {
        "AUD" => "A$",
        "BRL" => "R$",
        "CAD" => "CA$",
        "CNY" => return i18n::text("visuals-yuan").into(),
        "EUR" => "€",
        "GBP" => "£",
        "HKD" => "HK$",
        "ILS" => "₪",
        "INR" => "₹",
        "JPY" => return i18n::text("visuals-yen").into(),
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
pub fn currency_digits(currency: &str) -> u32 {
    match currency {
        "BHD" | "JOD" | "KWD" | "LYD" | "OMR" | "TND" => 3,
        "AFN" | "ALL" | "BIF" | "CLP" | "COP" | "DJF" | "GNF" | "HUF" | "IDR" | "IQD" | "IRR" | "ISK" | "JPY"
        | "KMF" | "KPW" | "KRW" | "LAK" | "LBP" | "MGA" | "MMK" | "PKR" | "PYG" | "RWF" | "SLL" | "SOS" | "SYP"
        | "UGX" | "VND" | "VUV" | "XAF" | "XOF" | "XPF" | "YER" => 0,
        _ => 2,
    }
}

fn rounded_seconds(sec: f64) -> i64 {
    // Math.round: the nearer whole number, and the larger at a half.
    let floor = sec.floor();
    (if sec - floor >= 0.5 { floor + 1. } else { floor }) as i64
}

/// 「8 分 20 秒」, "8 min 20 sec".
fn duration(sec: f64) -> String {
    let s = rounded_seconds(sec);
    if s < 60 {
        return i18n::text_with("visuals-seconds", [("seconds", i18n::plain(s))]);
    }
    let (m, r) = (s.div_euclid(60), s % 60);
    if m < 60 {
        return if r != 0 {
            i18n::text_with(
                "visuals-minutes-seconds",
                [("minutes", i18n::plain(m)), ("seconds", i18n::plain(r))],
            )
        } else {
            i18n::text_with("visuals-minutes", [("minutes", i18n::plain(m))])
        };
    }
    let (h, mm) = (m.div_euclid(60), m % 60);
    if mm != 0 {
        i18n::text_with(
            "visuals-hours-minutes",
            [("hours", i18n::plain(h)), ("minutes", i18n::plain(mm))],
        )
    } else {
        i18n::text_with("visuals-hours", [("hours", i18n::plain(h))])
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Grouping {
    Always,
    /// Only from 10,000: the compact notation's.
    Min2,
}

/// 「1.2万」「1280万」, "12.3K": to one decimal place, in the largest unit of the language ([`number_units`]) it reaches
/// once rounded.
fn compact(n: f64) -> String {
    let (digits, units) = number_units();
    let sign = if n.is_sign_negative() { "-" } else { "" };
    let dec = Decimal::of(n.abs());
    // How many units up: 0 for the number itself.
    let mut unit = (0..=units.len())
        .rev()
        .find(|&u| dec.int_len() > digits * u)
        .unwrap_or(0);
    loop {
        let rounded = dec.shifted(-((digits * unit) as i32)).rounded(1);
        if rounded.int_len() > digits && unit < units.len() {
            unit += 1;
            continue;
        }
        let name = unit.checked_sub(1).map_or("", |at| units[at].as_str());
        return format!("{sign}{}{name}", rounded.written(0, Grouping::Min2));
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
