// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Whether a `gasho-ui` block is drawn, and why not: its JSON checked for its shape (errors: it is not drawn) and its
//! use (warnings: it is drawn, but is not advised), and the block tidied, as gasho-web's `lib/reply-visuals/check.ts`
//! (`checkVisual`) checks it. The messages are its, in the language the screens are in (`visuals-check-…`).
//!
//! Copied from gasho-daemon's `daemon/src/visuals/check.rs` at 4rtofl/Gasho.Daemon@7593806, which is held to the same
//! fixtures as gasho-web's (`tests/suite/fixtures/reply_visuals_check.json`): to be copied again from there as they change.
//! What it took from gasho-daemon's `visuals.rs` (the components that cannot be in a reply, and the list of those
//! that can) is at the end. What it has that gasho-daemon's has not: the tidied JSON as a value ([`CheckResult::spec`]),
//! which gasho-web's `checkVisual` gives as `spec` for the screen to draw.
//!
//! It reads the JSON as JavaScript would: the keys of an object in the order of Object.keys, numbers as JSON.stringify
//! writes them, and the blanks of trim().
use serde_json::{Map, Value, json};

use crate::i18n;

use super::js;
use super::{COMPONENTS, MAX_CELLS, MAX_COLUMNS, MAX_JSON_BYTES, MAX_POINTS, MAX_SERIES, MAX_TABLE_ROWS as MAX_ROWS};
use super::{DATA_TABLE as DATA_TABLE_NAMED, LANG as VISUAL_LANG};

/// The table's component, there only with the trial feature `reply-data-table`.
const DATA_TABLE: &str = DATA_TABLE_NAMED.0;

/// A place in the block (`stats[0].goodWhen`; "" for the whole) and what is wrong there.
#[derive(Clone, Debug, PartialEq)]
pub struct Issue {
    pub path: String,
    pub message: String,
}

/// What visual_check finds.
#[derive(Clone, Debug, PartialEq)]
pub struct CheckResult {
    pub ok: bool,
    pub errors: Vec<Issue>,
    pub warnings: Vec<Issue>,
    /// The component's name, when it could be read.
    pub component: Option<String>,
    /// The block to place in the reply as it is (when ok): the tidied JSON in a gasho-ui fence.
    pub block: Option<String>,
    /// The tidied JSON (when ok), an object, as `block` holds it: what is drawn.
    pub spec: Option<Value>,
}

impl CheckResult {
    pub fn to_json(&self) -> Value {
        let issues = |list: &[Issue]| -> Value {
            list.iter()
                .map(|i| json!({ "path": i.path, "message": i.message }))
                .collect()
        };
        let mut o = Map::new();
        o.insert("ok".into(), json!(self.ok));
        if let Some(c) = &self.component {
            o.insert("component".into(), json!(c));
        }
        o.insert("errors".into(), issues(&self.errors));
        o.insert("warnings".into(), issues(&self.warnings));
        if let Some(b) = &self.block {
            o.insert("block".into(), json!(b));
        }
        Value::Object(o)
    }
}

type Obj = Map<String, Value>;

/// The text of what is said of more series than there are colours.
const TOO_MANY: &str = "visuals-check-too-many";

/// Words of a measure that is worse when it goes up (for the warning of a missing goodWhen). `/…/i` of JavaScript,
/// which folds the case of ASCII letters alone.
const BAD_WHEN_UP: [&str; 15] = crate::not_shown!([
    "費用",
    "コスト",
    "料金",
    "遅延",
    "待ち",
    "時間",
    "失敗",
    "エラー",
    "解約",
    "落ち",
    "latency",
    "cost",
    "error",
    "fail",
    "churn",
]);

fn bad_when_up(s: &str) -> bool {
    let lower = s.to_ascii_lowercase();
    BAD_WHEN_UP.iter().any(|w| lower.contains(w))
}

fn obj(v: Option<&Value>) -> Option<&Obj> {
    v.and_then(Value::as_object)
}

fn is_text(v: &Value) -> bool {
    v.as_str().is_some_and(|s| !js::trim(s).is_empty())
}

/// `^\d{4}-\d{2}-\d{2}$` and a date `Date.parse` reads (V8 takes any day up to 31).
fn is_date(v: Option<&Value>) -> bool {
    let Some(s) = v.and_then(Value::as_str) else {
        return false;
    };
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    if ![0, 1, 2, 3, 5, 6, 8, 9].iter().all(|&i| b[i].is_ascii_digit()) {
        return false;
    }
    let month: u32 = s[5..7].parse().unwrap_or(0);
    let day: u32 = s[8..10].parse().unwrap_or(0);
    (1..=12).contains(&month) && (1..=31).contains(&day)
}

/// Whether `Number(s)` of a string is a number (not NaN).
fn js_number_text(s: &str) -> bool {
    let t = js::trim(s);
    if t.is_empty() || matches!(t, "Infinity" | "+Infinity" | "-Infinity") {
        return true;
    }
    for (prefix, radix) in [("0x", 16), ("0X", 16), ("0o", 8), ("0O", 8), ("0b", 2), ("0B", 2)] {
        if let Some(digits) = t.strip_prefix(prefix) {
            return !digits.is_empty() && digits.chars().all(|c| c.is_digit(radix));
        }
    }
    let body = t.strip_prefix(['+', '-']).unwrap_or(t);
    let (mantissa, exp) = match body.find(['e', 'E']) {
        Some(i) => (&body[..i], Some(&body[i + 1..])),
        None => (body, None),
    };
    let (int, frac) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    let mantissa_ok = digits(int) && digits(frac) && !(int.is_empty() && frac.is_empty());
    let exp_ok = exp.is_none_or(|e| {
        let e = e.strip_prefix(['+', '-']).unwrap_or(e);
        !e.is_empty() && digits(e)
    });
    mantissa_ok && exp_ok
}

/// A place inside `path`: `path[i]` for an index, `path.key` (or `key` at the top) for a key.
fn at(path: &str, key: &str) -> String {
    if path.is_empty() {
        key.to_string()
    } else {
        format!("{path}.{key}")
    }
}

fn at_i(path: &str, i: usize) -> String {
    format!("{path}[{i}]")
}

fn n(x: f64) -> Value {
    serde_json::Number::from_f64(x).map_or(Value::Null, Value::Number)
}

/// What is wrong with a value that is not of `shape`, written as in JSON.
fn not_of(shape: &str) -> String {
    i18n::text_with("visuals-check-shape", [("shape", shape.into())])
}

/// What is wrong with a value that is none of `values`.
fn none_of(values: &[&str]) -> String {
    let said = i18n::dotted(values.iter().map(|x| format!("\"{x}\"")));
    i18n::text_with("visuals-check-one-of", [("values", said.into())])
}

/// Inserts `v` under `k` when there is one (what JSON.stringify keeps of an undefined).
fn put(o: &mut Obj, k: &str, v: Option<Value>) {
    if let Some(v) = v {
        o.insert(k.into(), v);
    }
}

#[derive(Default)]
struct Checker {
    errors: Vec<Issue>,
    warnings: Vec<Issue>,
    points: usize,
}

impl Checker {
    fn err(&mut self, path: impl Into<String>, message: impl Into<String>) {
        self.errors.push(Issue {
            path: path.into(),
            message: message.into(),
        });
    }

    fn warn(&mut self, path: impl Into<String>, message: impl Into<String>) {
        self.warnings.push(Issue {
            path: path.into(),
            message: message.into(),
        });
    }

    fn text(&mut self, o: &Obj, key: &str, path: &str, required: bool) -> Option<String> {
        match o.get(key) {
            None => {
                if required {
                    self.err(at(path, key), i18n::text("visuals-check-text-missing"));
                }
                None
            }
            Some(v) if is_text(v) => v.as_str().map(|s| js::trim(s).to_string()),
            Some(_) => {
                self.err(at(path, key), i18n::text("visuals-check-text"));
                None
            }
        }
    }

    fn num(&mut self, o: &Obj, key: &str, path: &str, required: bool) -> Option<f64> {
        match o.get(key) {
            None => {
                if required {
                    self.err(at(path, key), i18n::text("visuals-check-number-missing"));
                }
                None
            }
            Some(Value::Number(x)) => x.as_f64(),
            Some(v) => {
                let quoted = v.as_str().is_some_and(|s| !js::trim(s).is_empty() && js_number_text(s));
                self.err(
                    at(path, key),
                    i18n::text(if quoted {
                        "visuals-check-number-quoted"
                    } else {
                        "visuals-check-number"
                    }),
                );
                None
            }
        }
    }

    fn list<'a>(&mut self, o: &'a Obj, key: &str, path: &str, min: usize) -> Option<&'a Vec<Value>> {
        match o.get(key) {
            Some(Value::Array(a)) if a.len() >= min => Some(a),
            Some(Value::Array(_)) => {
                self.err(
                    at(path, key),
                    i18n::text_with("visuals-check-list-short", [("count", i18n::plain(min))]),
                );
                None
            }
            None => {
                self.err(at(path, key), i18n::text("visuals-check-list-missing"));
                None
            }
            Some(_) => {
                self.err(at(path, key), i18n::text("visuals-check-list"));
                None
            }
        }
    }

    fn one_of(&mut self, o: &Obj, key: &str, path: &str, values: &[&str]) -> Option<String> {
        let v = o.get(key)?;
        match v.as_str() {
            Some(s) if values.contains(&s) => Some(s.to_string()),
            _ => {
                self.err(at(path, key), none_of(values));
                None
            }
        }
    }

    fn numbers(&mut self, o: &Obj, key: &str, path: &str, min: usize) -> Option<Vec<f64>> {
        let v = o.get(key)?;
        let Some(list) = v
            .as_array()
            .and_then(|a| a.iter().map(Value::as_f64).collect::<Option<Vec<f64>>>())
        else {
            self.err(at(path, key), i18n::text("visuals-check-numbers"));
            return None;
        };
        if list.len() < min {
            self.warn(
                at(path, key),
                i18n::text_with("visuals-check-trend-short", [("count", i18n::plain(min))]),
            );
        }
        self.points += list.len();
        Some(list)
    }

    fn texts(&mut self, o: &Obj, key: &str, path: &str) -> Option<Vec<String>> {
        let v = o.get(key)?;
        let Some(list) = v.as_array().and_then(|a| {
            a.iter()
                .map(|x| x.as_str().map(String::from))
                .collect::<Option<Vec<String>>>()
        }) else {
            self.err(at(path, key), i18n::text("visuals-check-texts"));
            return None;
        };
        Some(list)
    }

    fn format(&mut self, o: &Obj, path: &str) -> Option<Value> {
        let v = o.get("format")?;
        let p = at(path, "format");
        let Some(v) = v.as_object() else {
            self.err(p, i18n::text("visuals-check-object"));
            return None;
        };
        let mut f = Obj::new();
        let style = self.one_of(v, "style", &p, &["number", "percent", "currency", "duration"]);
        put(&mut f, "style", style.clone().map(Value::String));
        if let Some(unit) = v.get("unit") {
            match unit.as_str() {
                Some(u) if u.encode_utf16().count() <= 8 => {
                    f.insert("unit".into(), json!(u));
                }
                _ => self.err(at(&p, "unit"), i18n::text("visuals-check-unit")),
            }
        }
        let mut currency = false;
        if let Some(c) = v.get("currency") {
            match c.as_str().filter(|c| is_currency(c)) {
                Some(c) => {
                    f.insert("currency".into(), json!(c));
                    currency = true;
                }
                None => self.err(at(&p, "currency"), i18n::text("visuals-check-currency")),
            }
        }
        if let Some(d) = v.get("digits") {
            match d.as_f64().filter(|d| d.fract() == 0.0 && (0.0..=6.0).contains(d)) {
                Some(d) => {
                    f.insert("digits".into(), n(d));
                }
                None => self.err(at(&p, "digits"), i18n::text("visuals-check-digits")),
            }
        }
        if let Some(c) = v.get("compact") {
            match c.as_bool() {
                Some(b) => {
                    f.insert("compact".into(), json!(b));
                }
                None => self.err(at(&p, "compact"), i18n::text("visuals-check-flag")),
            }
        }
        if currency && style.as_deref() != Some("currency") {
            self.warn(at(&p, "currency"), i18n::text("visuals-check-currency-unused"));
        }
        Some(Value::Object(f))
    }

    /// Points with a date, put in the order of their dates, one for each date.
    fn series(&mut self, o: &Obj, key: &str, path: &str, min: usize) -> Option<Vec<Dated>> {
        let list = self.list(o, key, path, min)?;
        let here = at(path, key);
        let mut out = Vec::new();
        for (i, raw) in list.iter().enumerate() {
            let p = at_i(&here, i);
            let Some(raw) = raw.as_object() else {
                self.err(p, not_of("{ \"date\", \"value\" }"));
                continue;
            };
            let dated = is_date(raw.get("date"));
            if !dated {
                self.err(at(&p, "date"), not_of("YYYY-MM-DD"));
            }
            let value = self.num(raw, "value", &p, true);
            if let (true, Some(value)) = (dated, value) {
                let date = raw["date"].as_str().unwrap_or_default().to_string();
                let mut o = Obj::new();
                o.insert("date".into(), json!(date));
                o.insert("value".into(), n(value));
                out.push(Dated { date, value: o });
            }
        }
        self.points += out.len();
        Some(by_date(out, &here, self))
    }
}

fn is_currency(c: &str) -> bool {
    c.len() == 3 && c.bytes().all(|b| b.is_ascii_uppercase())
}

/// An item with a date (a point, a bar), and what it is written as.
struct Dated {
    date: String,
    value: Obj,
}

/// The items in the order of their dates (a stable sort), the later of two with the same date kept in the place of the
/// first, as a Map of JavaScript keeps it.
fn by_date(items: Vec<Dated>, path: &str, c: &mut Checker) -> Vec<Dated> {
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by(|a, b| items[*a].date.cmp(&items[*b].date));
    if order.iter().enumerate().any(|(i, x)| i != *x) {
        c.warn(path, i18n::text("visuals-check-sorted"));
    }
    let mut items: Vec<Option<Dated>> = items.into_iter().map(Some).collect();
    let mut seen: indexmap::IndexMap<String, Dated> = indexmap::IndexMap::new();
    let total = order.len();
    for i in order {
        if let Some(x) = items[i].take() {
            seen.insert(x.date.clone(), x);
        }
    }
    if seen.len() < total {
        c.warn(
            path,
            i18n::text_with("visuals-check-same-date", [("count", i18n::plain(total - seen.len()))]),
        );
    }
    seen.into_values().collect()
}

fn dated_values(items: Vec<Dated>) -> Value {
    Value::Array(items.into_iter().map(|d| Value::Object(d.value)).collect())
}

// ---- Each component ----------------------------------------------------------------------------------------------

fn stat_card(o: &Obj, c: &mut Checker) -> Option<Obj> {
    let list = c.list(o, "stats", "", 1)?;
    if list.len() > 4 {
        c.warn(
            "stats",
            i18n::text_with("visuals-check-many-stats", [("count", i18n::plain(list.len()))]),
        );
    }
    let mut stats = Vec::new();
    for (i, raw) in list.iter().enumerate() {
        let p = at_i("stats", i);
        let Some(raw) = raw.as_object() else {
            c.err(p, i18n::text("visuals-check-object"));
            stats.push(Value::Null);
            continue;
        };
        let label = c.text(raw, "label", &p, true);
        let value = c.num(raw, "value", &p, true);
        let trend = c.numbers(raw, "trend", &p, 2);
        let trend_labels = c.texts(raw, "trendLabels", &p);
        if let (Some(t), Some(l)) = (&trend, &trend_labels)
            && t.len() != l.len()
        {
            c.warn(at(&p, "trendLabels"), i18n::text("visuals-check-trend-labels"));
        }
        let previous = c.num(raw, "previous", &p, false);
        let delta = c.num(raw, "delta", &p, false);
        let good_when = c.one_of(raw, "goodWhen", &p, &["up", "down", "neither"]);
        if good_when.is_none()
            && let Some(l) = label.as_deref().filter(|l| bad_when_up(l))
            && (previous.is_some() || delta.is_some())
        {
            c.warn(
                at(&p, "goodWhen"),
                i18n::text_with("visuals-check-bad-metric", [("name", l.into())]),
            );
        }
        let period = c.text(raw, "period", &p, false);
        let format = c.format(raw, &p);
        c.points += 1;
        let mut s = Obj::new();
        put(&mut s, "label", label.map(Value::String));
        put(&mut s, "value", value.map(n));
        put(&mut s, "trend", trend.map(|t| t.into_iter().map(n).collect()));
        put(&mut s, "trendLabels", trend_labels.map(|l| json!(l)));
        put(&mut s, "previous", previous.map(n));
        put(&mut s, "delta", delta.map(n));
        put(&mut s, "goodWhen", good_when.map(Value::String));
        put(&mut s, "period", period.map(Value::String));
        put(&mut s, "format", format);
        stats.push(Value::Object(s));
    }
    let mut body = Obj::new();
    body.insert("stats".into(), Value::Array(stats));
    Some(body)
}

fn bar_chart(o: &Obj, c: &mut Checker) -> Option<Obj> {
    let variant = c.one_of(o, "variant", "", &["grouped", "stacked"]);
    let series_raw = c.list(o, "series", "", 1);
    let data_raw = c.list(o, "data", "", 1);
    let (series_raw, data_raw) = (series_raw?, data_raw?);
    let mut keys: indexmap::IndexSet<String> = indexmap::IndexSet::new();
    let mut series = Vec::new();
    for (i, raw) in series_raw.iter().enumerate() {
        let p = at_i("series", i);
        let Some(raw) = raw.as_object() else {
            c.err(p, not_of("{ \"key\", \"label\" }"));
            series.push(Value::Null);
            continue;
        };
        let key = c.text(raw, "key", &p, true);
        let label = c.text(raw, "label", &p, true);
        if let Some(k) = &key {
            if keys.contains(k) {
                c.err(
                    at(&p, "key"),
                    i18n::text_with("visuals-check-key-twice", [("key", k.as_str().into())]),
                );
            }
            keys.insert(k.clone());
        }
        let mut s = Obj::new();
        put(&mut s, "key", key.map(Value::String));
        put(&mut s, "label", label.map(Value::String));
        series.push(Value::Object(s));
    }
    if series.len() > MAX_SERIES {
        c.err("series", i18n::text(TOO_MANY));
    } else if series.len() > 5 {
        c.warn("series", i18n::text("visuals-check-many-series"));
    }
    if data_raw.len() > 24 {
        c.warn(
            "data",
            i18n::text_with("visuals-check-many-bars", [("count", i18n::plain(data_raw.len()))]),
        );
    }
    let mut negatives = 0;
    let mut data = Vec::new();
    for (i, raw) in data_raw.iter().enumerate() {
        let p = at_i("data", i);
        let Some(raw) = raw.as_object() else {
            c.err(p, i18n::text("visuals-check-object"));
            data.push(Value::Null);
            continue;
        };
        let label = c.text(raw, "label", &p, true);
        let mut row = Obj::new();
        put(&mut row, "label", label.map(Value::String));
        for k in &keys {
            match raw.get(k) {
                None => c.warn(at(&p, k), i18n::text("visuals-check-no-value")),
                Some(Value::Number(x)) => {
                    let x = x.as_f64().unwrap_or(0.0);
                    if x < 0.0 {
                        negatives += 1;
                    }
                    row.insert(k.clone(), n(x));
                    c.points += 1;
                }
                Some(_) => c.err(at(&p, k), i18n::text("visuals-check-number")),
            }
        }
        for (k, _) in js::entries(raw) {
            if k != "label" && !keys.contains(k) {
                c.warn(at(&p, k), i18n::text("visuals-check-no-series"));
            }
        }
        data.push(Value::Object(row));
    }
    if negatives > 0 {
        c.warn(
            "data",
            i18n::text_with("visuals-check-negative-bars", [("count", i18n::plain(negatives))]),
        );
    }
    let mut body = Obj::new();
    put(&mut body, "variant", variant.map(Value::String));
    body.insert("series".into(), Value::Array(series));
    body.insert("data".into(), Value::Array(data));
    Some(body)
}

fn donut_chart(o: &Obj, c: &mut Checker) -> Option<Obj> {
    let variant = c.one_of(o, "variant", "", &["donut", "semi"]);
    let center_label = c.text(o, "centerLabel", "", false);
    let list = c.list(o, "data", "", 1)?;
    let mut total = 0.0;
    let mut data = Vec::new();
    for (i, raw) in list.iter().enumerate() {
        let p = at_i("data", i);
        let Some(raw) = raw.as_object() else {
            c.err(p, not_of("{ \"label\", \"value\" }"));
            data.push(Value::Null);
            continue;
        };
        let label = c.text(raw, "label", &p, true);
        let value = c.num(raw, "value", &p, true);
        if value.is_some_and(|v| v < 0.0) {
            c.warn(at(&p, "value"), i18n::text("visuals-check-negative-as-zero"));
        }
        total += value.unwrap_or(0.0).max(0.0);
        c.points += 1;
        let mut d = Obj::new();
        put(&mut d, "label", label.map(Value::String));
        put(&mut d, "value", value.map(n));
        data.push(Value::Object(d));
    }
    if list.len() > MAX_SERIES {
        c.err("data", i18n::text(TOO_MANY));
    } else if list.len() > 5 {
        c.warn(
            "data",
            i18n::text_with("visuals-check-many-slices", [("count", i18n::plain(list.len()))]),
        );
    }
    if list.len() == 1 && variant.as_deref() != Some("semi") {
        c.warn("data", i18n::text("visuals-check-one-slice"));
    }
    if total == 0.0 && c.errors.is_empty() {
        c.err("data", i18n::text("visuals-check-total-zero"));
    }
    let mut body = Obj::new();
    put(&mut body, "variant", variant.map(Value::String));
    put(&mut body, "centerLabel", center_label.map(Value::String));
    body.insert("data".into(), Value::Array(data));
    Some(body)
}

fn funnel_chart(o: &Obj, c: &mut Checker) -> Option<Obj> {
    let list = c.list(o, "stages", "", 2)?;
    let mut stages: Vec<Option<(Option<String>, Option<f64>)>> = Vec::new();
    for (i, raw) in list.iter().enumerate() {
        let p = at_i("stages", i);
        let Some(raw) = raw.as_object() else {
            c.err(p, not_of("{ \"label\", \"value\" }"));
            stages.push(None);
            continue;
        };
        let label = c.text(raw, "label", &p, true);
        let value = c.num(raw, "value", &p, true);
        if value.is_some_and(|v| v < 0.0) {
            c.err(at(&p, "value"), i18n::text("visuals-check-negative"));
        }
        c.points += 1;
        stages.push(Some((label, value)));
    }
    for i in 1..stages.len() {
        if let (Some((_, Some(value))), Some((prev_label, Some(prev)))) = (&stages[i], &stages[i - 1])
            && value > prev
        {
            let prev_label = prev_label.as_deref().unwrap_or("undefined");
            c.warn(
                at_i("stages", i),
                i18n::text_with("visuals-check-more-than-before", [("stage", prev_label.into())]),
            );
        }
    }
    let stages = stages
        .into_iter()
        .map(|s| match s {
            None => Value::Null,
            Some((label, value)) => {
                let mut o = Obj::new();
                put(&mut o, "label", label.map(Value::String));
                put(&mut o, "value", value.map(n));
                Value::Object(o)
            }
        })
        .collect();
    let mut body = Obj::new();
    body.insert("stages".into(), Value::Array(stages));
    Some(body)
}

fn area_chart(o: &Obj, c: &mut Checker) -> Option<Obj> {
    let Some(raw) = obj(o.get("ranges")).filter(|r| !r.is_empty()) else {
        c.err("ranges", i18n::text("visuals-check-ranges"));
        return None;
    };
    let mut ranges = Obj::new();
    for (key, _) in js::entries(raw) {
        if let Some(s) = c.series(raw, key, "ranges", 2) {
            ranges.insert(key.clone(), dated_values(s));
        }
    }
    if raw.len() > 4 {
        c.warn("ranges", i18n::text("visuals-check-many-ranges"));
    }
    let good_when = c.one_of(o, "goodWhen", "", &["up", "down", "neither"]);
    if good_when.is_none()
        && let Some(title) = o.get("title").and_then(Value::as_str).filter(|t| bad_when_up(t))
    {
        c.warn(
            "goodWhen",
            i18n::text_with("visuals-check-bad-amount", [("name", title.into())]),
        );
    }
    let mut default_range = c.text(o, "defaultRange", "", false);
    if let Some(d) = default_range.as_deref()
        && !ranges.contains_key(d)
    {
        c.warn(
            "defaultRange",
            i18n::text_with("visuals-check-no-range", [("range", d.into())]),
        );
        default_range = None;
    }
    let mut body = Obj::new();
    put(&mut body, "defaultRange", default_range.map(Value::String));
    put(&mut body, "goodWhen", good_when.map(Value::String));
    body.insert("ranges".into(), Value::Object(ranges));
    Some(body)
}

fn heatmap(o: &Obj, c: &mut Checker) -> Option<Obj> {
    let unit = c.text(o, "unit", "", false);
    if unit.is_none() {
        c.warn("unit", i18n::text("visuals-check-heatmap-unit"));
    }
    let days = c.series(o, "days", "", 1)?;
    if days
        .iter()
        .any(|d| d.value.get("value").and_then(Value::as_f64).is_some_and(|v| v < 0.0))
    {
        c.err("days", i18n::text("visuals-check-negative"));
    }
    if days.len() > 371 {
        c.warn("days", i18n::text("visuals-check-heatmap-long"));
    }
    if days.len() < 14 {
        c.warn("days", i18n::text("visuals-check-heatmap-short"));
    }
    let mut body = Obj::new();
    put(&mut body, "unit", unit.map(Value::String));
    body.insert("days".into(), dated_values(days));
    Some(body)
}

fn traffic_card(o: &Obj, c: &mut Checker) -> Option<Obj> {
    let unit = c.text(o, "unit", "", false);
    let channels_raw = c.list(o, "channels", "", 1);
    let ranges_raw = c.list(o, "ranges", "", 1);
    let (channels_raw, ranges_raw) = (channels_raw?, ranges_raw?);
    let mut ids: indexmap::IndexSet<String> = indexmap::IndexSet::new();
    let mut channels = Vec::new();
    for (i, raw) in channels_raw.iter().enumerate() {
        let p = at_i("channels", i);
        let Some(raw) = raw.as_object() else {
            c.err(p, not_of("{ \"id\", \"label\" }"));
            channels.push(Value::Null);
            continue;
        };
        let id = c.text(raw, "id", &p, true);
        let label = c.text(raw, "label", &p, true);
        if let Some(id) = &id {
            ids.insert(id.clone());
        }
        let mut ch = Obj::new();
        put(&mut ch, "id", id.map(Value::String));
        put(&mut ch, "label", label.map(Value::String));
        channels.push(Value::Object(ch));
    }
    if channels.len() > MAX_SERIES {
        c.err("channels", i18n::text(TOO_MANY));
    } else if channels.len() > 5 {
        c.warn("channels", i18n::text("visuals-check-many-channels"));
    }
    let mut ranges = Vec::new();
    for (i, raw) in ranges_raw.iter().enumerate() {
        let p = at_i("ranges", i);
        let Some(raw) = raw.as_object() else {
            c.err(p, i18n::text("visuals-check-object"));
            ranges.push(Value::Null);
            continue;
        };
        let id = c.text(raw, "id", &p, true);
        let label = c.text(raw, "label", &p, true);
        let caption = c.text(raw, "caption", &p, false);
        let points_raw = c.list(raw, "points", &p, 1);
        let mut points = Vec::new();
        for (j, pt) in points_raw.into_iter().flatten().enumerate() {
            let pp = at_i(&at(&p, "points"), j);
            let Some((pt, values_raw)) = pt.as_object().and_then(|pt| Some((pt, obj(pt.get("values"))?))) else {
                c.err(pp, i18n::text("visuals-check-point"));
                points.push(Value::Null);
                continue;
            };
            let plabel = c.text(pt, "label", &pp, true);
            let mut values = Obj::new();
            for id in &ids {
                let place = at(&at(&pp, "values"), id);
                match values_raw.get(id) {
                    None => c.warn(place, i18n::text("visuals-check-no-value")),
                    Some(Value::Number(x)) if x.as_f64().is_some_and(|x| x >= 0.0) => {
                        values.insert(id.clone(), n(x.as_f64().unwrap_or(0.0)));
                    }
                    Some(_) => c.err(place, i18n::text("visuals-check-number-from-zero")),
                }
                c.points += 1;
            }
            let mut point = Obj::new();
            put(&mut point, "label", plabel.map(Value::String));
            point.insert("values".into(), Value::Object(values));
            points.push(Value::Object(point));
        }
        let mut r = Obj::new();
        put(&mut r, "id", id.map(Value::String));
        put(&mut r, "label", label.map(Value::String));
        put(&mut r, "caption", caption.map(Value::String));
        r.insert("points".into(), Value::Array(points));
        ranges.push(Value::Object(r));
    }
    let mut body = Obj::new();
    put(&mut body, "unit", unit.map(Value::String));
    body.insert("channels".into(), Value::Array(channels));
    body.insert("ranges".into(), Value::Array(ranges));
    Some(body)
}

/// The currency of the block (ISO 4217), and an error where it is not one.
fn block_currency(o: &Obj, c: &mut Checker) -> Option<String> {
    let currency = o
        .get("currency")
        .and_then(Value::as_str)
        .filter(|s| is_currency(s))
        .map(String::from);
    if o.contains_key("currency") && currency.is_none() {
        c.err("currency", i18n::text("visuals-check-currency"));
    }
    currency
}

fn earnings(o: &Obj, c: &mut Checker) -> Option<Obj> {
    let currency = block_currency(o, c);
    let good_when = c.one_of(o, "goodWhen", "", &["up", "down"]);
    if good_when.is_none()
        && let Some(title) = o.get("title").and_then(Value::as_str).filter(|t| bad_when_up(t))
    {
        c.warn(
            "goodWhen",
            i18n::text_with("visuals-check-bad-money", [("name", title.into())]),
        );
    }
    let list = c.list(o, "periods", "", 1)?;
    let mut periods = Vec::new();
    for (i, raw) in list.iter().enumerate() {
        let p = at_i("periods", i);
        let Some(raw) = raw.as_object() else {
            c.err(p, i18n::text("visuals-check-object"));
            periods.push(Value::Null);
            continue;
        };
        let id = c.text(raw, "id", &p, true);
        let label = c.text(raw, "label", &p, true);
        let comparison = c.text(raw, "comparison", &p, false);
        let previous = c.num(raw, "previous", &p, false);
        let trend = c.numbers(raw, "trend", &p, 2);
        if trend.is_none() {
            c.err(at(&p, "trend"), i18n::text("visuals-check-trend-missing"));
        }
        let trend_labels = c.texts(raw, "trendLabels", &p);
        if let (Some(t), Some(l)) = (&trend, &trend_labels)
            && t.len() != l.len()
        {
            c.warn(at(&p, "trendLabels"), i18n::text("visuals-check-trend-labels"));
        }
        let sources_raw = c.list(raw, "sources", &p, 1);
        if sources_raw.is_some_and(|s| s.len() > MAX_SERIES) {
            c.err(at(&p, "sources"), i18n::text(TOO_MANY));
        }
        let mut sources = Vec::new();
        for (j, s) in sources_raw.into_iter().flatten().enumerate() {
            let sp = at_i(&at(&p, "sources"), j);
            let Some(s) = s.as_object() else {
                c.err(sp, not_of("{ \"id\", \"label\", \"amount\" }"));
                sources.push(Value::Null);
                continue;
            };
            let amount = c.num(s, "amount", &sp, true);
            if amount.is_some_and(|a| a < 0.0) {
                c.err(at(&sp, "amount"), i18n::text("visuals-check-amount"));
            }
            c.points += 1;
            let id = c.text(s, "id", &sp, true);
            let label = c.text(s, "label", &sp, true);
            let change = c.num(s, "change", &sp, false);
            let mut o = Obj::new();
            put(&mut o, "id", id.map(Value::String));
            put(&mut o, "label", label.map(Value::String));
            put(&mut o, "amount", amount.map(n));
            put(&mut o, "change", change.map(n));
            sources.push(Value::Object(o));
        }
        let mut period = Obj::new();
        put(&mut period, "id", id.map(Value::String));
        put(&mut period, "label", label.map(Value::String));
        put(&mut period, "comparison", comparison.map(Value::String));
        put(&mut period, "previous", previous.map(n));
        put(&mut period, "trend", trend.map(|t| t.into_iter().map(n).collect()));
        put(&mut period, "trendLabels", trend_labels.map(|l| json!(l)));
        period.insert("sources".into(), Value::Array(sources));
        periods.push(Value::Object(period));
    }
    let mut body = Obj::new();
    put(&mut body, "currency", currency.map(Value::String));
    put(&mut body, "goodWhen", good_when.map(Value::String));
    body.insert("periods".into(), Value::Array(periods));
    Some(body)
}

fn candlestick(o: &Obj, c: &mut Checker) -> Option<Obj> {
    let symbol = c.text(o, "symbol", "", true);
    let name = c.text(o, "name", "", false);
    let exchange = c.text(o, "exchange", "", false);
    let currency = block_currency(o, c);
    let list = c.list(o, "bars", "", 2)?;
    let mut broken = 0;
    let mut bars = Vec::new();
    for (i, raw) in list.iter().enumerate() {
        let p = at_i("bars", i);
        let Some(raw) = raw.as_object() else {
            c.err(p, i18n::text("visuals-check-object"));
            continue;
        };
        let dated = is_date(raw.get("time"));
        if !dated {
            c.err(at(&p, "time"), not_of("YYYY-MM-DD"));
        }
        let open = c.num(raw, "open", &p, true);
        let high = c.num(raw, "high", &p, true);
        let low = c.num(raw, "low", &p, true);
        let close = c.num(raw, "close", &p, true);
        let volume = c.num(raw, "volume", &p, false);
        let (Some(open), Some(high), Some(low), Some(close), true) = (open, high, low, close, dated) else {
            continue;
        };
        if high < open.max(close) || low > open.min(close) {
            if broken < 3 {
                c.err(p, i18n::text("visuals-check-candle"));
            }
            broken += 1;
        }
        c.points += 1;
        let date = raw["time"].as_str().unwrap_or_default().to_string();
        let mut bar = Obj::new();
        bar.insert("time".into(), json!(date));
        bar.insert("open".into(), n(open));
        bar.insert("high".into(), n(high));
        bar.insert("low".into(), n(low));
        bar.insert("close".into(), n(close));
        put(&mut bar, "volume", volume.map(n));
        bars.push(Dated { date, value: bar });
    }
    if broken > 3 {
        c.err(
            "bars",
            i18n::text_with("visuals-check-more-candles", [("count", i18n::plain(broken - 3))]),
        );
    }
    let bars = by_date(bars, "bars", c);
    let mut body = Obj::new();
    put(&mut body, "symbol", symbol.map(Value::String));
    put(&mut body, "name", name.map(Value::String));
    put(&mut body, "exchange", exchange.map(Value::String));
    put(&mut body, "currency", currency.map(Value::String));
    body.insert("bars".into(), dated_values(bars));
    Some(body)
}

/// The kinds of a table's columns.
const COLUMN_TYPES: [&str; 4] = ["text", "number", "sparkline", "delta"];

/// A table (the trial feature reply-data-table). Its cells are not points: a table is held to its rows, its cells and
/// the size of its JSON.
fn data_table(o: &Obj, c: &mut Checker) -> Option<Obj> {
    let points = c.points;
    let columns_raw = c.list(o, "columns", "", 1);
    let rows_raw = c.list(o, "rows", "", 1);
    let (columns_raw, rows_raw) = (columns_raw?, rows_raw?);
    if columns_raw.len() > MAX_COLUMNS {
        c.err(
            "columns",
            i18n::text_with("visuals-check-many-columns", [("count", i18n::plain(MAX_COLUMNS))]),
        );
    }
    // The columns' keys, and the kind of those whose kind could be read.
    let mut keys: indexmap::IndexSet<String> = indexmap::IndexSet::new();
    let mut kinds: indexmap::IndexMap<String, String> = indexmap::IndexMap::new();
    let mut columns = Vec::new();
    for (i, raw) in columns_raw.iter().enumerate() {
        let p = at_i("columns", i);
        let Some(raw) = raw.as_object() else {
            c.err(p, not_of("{ \"key\", \"label\", \"type\" }"));
            columns.push(Value::Null);
            continue;
        };
        let key = c.text(raw, "key", &p, true);
        let label = c.text(raw, "label", &p, true);
        let mut twice = false;
        if let Some(key) = &key {
            twice = keys.contains(key);
            if twice {
                c.err(
                    at(&p, "key"),
                    i18n::text_with("visuals-check-key-twice", [("key", key.as_str().into())]),
                );
            }
            keys.insert(key.clone());
        }
        let kind = c.one_of(raw, "type", &p, &COLUMN_TYPES);
        if !raw.contains_key("type") {
            c.err(at(&p, "type"), none_of(&COLUMN_TYPES));
        }
        if let (Some(key), Some(k), false) = (&key, &kind, twice) {
            kinds.insert(key.clone(), k.clone());
        }
        let primary = match raw.get("primary") {
            None => None,
            Some(Value::Bool(b)) => Some(*b),
            Some(_) => {
                c.err(at(&p, "primary"), i18n::text("visuals-check-flag"));
                None
            }
        };
        let k = kind.as_deref();
        // format and goodWhen are checked in every column; one of the right shape in a column that does not use it is
        // left out.
        let errors = c.errors.len();
        let mut format = c.format(raw, &p);
        if format.is_some() && c.errors.len() == errors && matches!(k, Some("text" | "delta")) {
            c.warn(at(&p, "format"), i18n::text("visuals-check-format-unused"));
            format = None;
        }
        let mut good_when = c.one_of(raw, "goodWhen", &p, &["up", "down", "neither"]);
        if good_when.is_some() && k.is_some_and(|k| k != "delta") {
            c.warn(at(&p, "goodWhen"), i18n::text("visuals-check-good-when-unused"));
            good_when = None;
        }
        if k == Some("delta")
            && !raw.contains_key("goodWhen")
            && let Some(l) = label.as_deref().filter(|l| bad_when_up(l))
        {
            c.warn(
                at(&p, "goodWhen"),
                i18n::text_with("visuals-check-bad-metric", [("name", l.into())]),
            );
        }
        let mut col = Obj::new();
        put(&mut col, "key", key.map(Value::String));
        put(&mut col, "label", label.map(Value::String));
        put(&mut col, "type", kind.map(Value::String));
        put(&mut col, "primary", primary.map(Value::Bool));
        put(&mut col, "format", format);
        put(&mut col, "goodWhen", good_when.map(Value::String));
        columns.push(Value::Object(col));
    }
    if rows_raw.len() > MAX_ROWS {
        c.err(
            "rows",
            i18n::text_with("visuals-check-many-rows", [("count", i18n::plain(MAX_ROWS))]),
        );
    }
    let cells = rows_raw.len() * columns_raw.len();
    if cells > MAX_CELLS {
        c.err(
            "rows",
            i18n::text_with(
                "visuals-check-many-cells",
                [("count", i18n::plain(cells)), ("most", i18n::plain(MAX_CELLS))],
            ),
        );
    }
    let mut rows = Vec::new();
    for (i, raw) in rows_raw.iter().enumerate() {
        let p = at_i("rows", i);
        let Some(raw) = raw.as_object() else {
            c.err(p, i18n::text("visuals-check-object"));
            rows.push(Value::Null);
            continue;
        };
        let mut row = Obj::new();
        for (key, kind) in &kinds {
            // A cell that is not there (or null) is empty.
            let Some(v) = raw.get(key).filter(|v| !v.is_null()) else {
                continue;
            };
            let cell = match kind.as_str() {
                "text" => match v {
                    Value::String(_) | Value::Number(_) => Some(v.clone()),
                    _ => {
                        c.err(at(&p, key), i18n::text("visuals-check-text-or-number"));
                        None
                    }
                },
                "sparkline" => c.numbers(raw, key, &p, 2).map(|t| t.into_iter().map(n).collect()),
                _ => c.num(raw, key, &p, false).map(n),
            };
            put(&mut row, key, cell);
        }
        for (k, _) in js::entries(raw) {
            if !keys.contains(k) {
                c.warn(at(&p, k), i18n::text("visuals-check-no-column"));
            }
        }
        rows.push(Value::Object(row));
    }
    let default_sort = match o.get("defaultSort") {
        None => None,
        Some(Value::Object(s)) => {
            let key = c.text(s, "key", "defaultSort", true);
            let dir = c.one_of(s, "dir", "defaultSort", &["asc", "desc"]);
            match key {
                Some(k) if !keys.contains(&k) => {
                    c.warn(
                        "defaultSort.key",
                        i18n::text_with("visuals-check-no-sort-column", [("key", k.as_str().into())]),
                    );
                    None
                }
                Some(k) if kinds.get(&k).is_some_and(|t| t == "sparkline") => {
                    c.warn("defaultSort.key", i18n::text("visuals-check-sort-sparkline"));
                    None
                }
                Some(k) => {
                    let mut sort = Obj::new();
                    sort.insert("key".into(), json!(k));
                    sort.insert("dir".into(), json!(dir.as_deref().unwrap_or("asc")));
                    Some(Value::Object(sort))
                }
                None => None,
            }
        }
        Some(_) => {
            c.err("defaultSort", not_of("{ \"key\", \"dir\" }"));
            None
        }
    };
    // The numbers of the sparklines are not points either.
    c.points = points;
    let mut body = Obj::new();
    body.insert("columns".into(), Value::Array(columns));
    body.insert("rows".into(), Value::Array(rows));
    put(&mut body, "defaultSort", default_sort);
    Some(body)
}

type Check = fn(&Obj, &mut Checker) -> Option<Obj>;

/// Each component's check, and the keys of its own that the block may have; data-table only with the tables (`table`).
fn check_of(component: &str, table: bool) -> Option<(Check, &'static [&'static str])> {
    Some(match component {
        "stat-card" => (stat_card, &["stats"]),
        "bar-chart" => (bar_chart, &["variant", "series", "data"]),
        "donut-chart" => (donut_chart, &["variant", "centerLabel", "data"]),
        "funnel-chart" => (funnel_chart, &["stages"]),
        "interactive-area-chart" => (area_chart, &["defaultRange", "goodWhen", "ranges"]),
        "activity-heatmap" => (heatmap, &["unit", "days"]),
        "traffic-card" => (traffic_card, &["unit", "channels", "ranges"]),
        "earnings" => (earnings, &["currency", "goodWhen", "periods"]),
        "candlestick-chart" => (candlestick, &["symbol", "name", "exchange", "currency", "bars"]),
        DATA_TABLE if table => (data_table, &["columns", "rows", "defaultSort"]),
        _ => return None,
    })
}

fn names(table: bool) -> String {
    let ids = COMPONENTS.iter().map(|(id, _)| *id);
    i18n::dotted(ids.chain(table.then_some(DATA_TABLE)))
}

/// The JSON of a block, from what the agent gave: the JSON itself, or the block with its fence (```gasho-ui … ```).
pub fn unfence(input: &str) -> &str {
    let t = js::trim(input);
    let Some(rest) = t.strip_prefix("```") else {
        return input;
    };
    // The fence's first line (its language) goes; so does the closing fence, if there is one.
    let body = rest.split_once('\n').map_or("", |(_, b)| b);
    let body = js::trim_end(body);
    js::trim_end(body.strip_suffix("```").unwrap_or(body))
}

fn failed(c: Checker, component: Option<String>) -> CheckResult {
    CheckResult {
        ok: false,
        errors: c.errors,
        warnings: c.warnings,
        component,
        block: None,
        spec: None,
    }
}

/// Checks the JSON of a gasho-ui block (checkVisual of check.ts). `table`: whether data-table is a component (the trial
/// feature reply-data-table); without it, it is one that is not there.
pub fn check_visual(input: &str, table: bool) -> CheckResult {
    let mut c = Checker::default();
    if input.len() > MAX_JSON_BYTES {
        c.err(
            "",
            i18n::text_with(
                "visuals-check-json-too-large",
                [("size", i18n::plain(MAX_JSON_BYTES / 1024))],
            ),
        );
        return failed(c, None);
    }
    let value: Value = match serde_json::from_str(input) {
        Ok(v) => v,
        Err(e) => {
            let why: String = if regex_like_trailing_comma(input) {
                i18n::text("visuals-check-json-trailing-comma").into()
            } else if input.contains("//") || input.contains("/*") {
                i18n::text("visuals-check-json-comment").into()
            } else {
                i18n::text_with("visuals-check-json", [("error", e.to_string().into())])
            };
            c.err("", why);
            return failed(c, None);
        }
    };
    let Some(value) = value.as_object() else {
        c.err("", i18n::text("visuals-check-json-object"));
        return failed(c, None);
    };
    let Some(component) = value.get("component").and_then(Value::as_str).filter(|s| !s.is_empty()) else {
        c.err(
            "component",
            i18n::text_with("visuals-check-no-component", [("names", names(table).into())]),
        );
        return failed(c, None);
    };
    let component = component.to_string();
    if let Some(why) = not_in_replies(&component) {
        c.err(
            "component",
            i18n::text_with(why, [("component", component.as_str().into())]),
        );
        return failed(c, Some(component));
    }
    let Some((check, own_keys)) = check_of(&component, table) else {
        c.err(
            "component",
            i18n::text_with(
                "visuals-check-unknown-component",
                [("component", component.as_str().into()), ("names", names(table).into())],
            ),
        );
        return failed(c, Some(component));
    };
    if value.get("v").is_some_and(|v| v.as_f64() != Some(1.0)) {
        c.err("v", i18n::text("visuals-check-version"));
    }
    let title = c.text(value, "title", "", false);
    let caption = c.text(value, "caption", "", false);
    let source = c.text(value, "source", "", false);
    let format = c.format(value, "");
    if title.is_none() && component != "candlestick-chart" && component != "stat-card" {
        c.warn("title", i18n::text("visuals-check-title"));
    }
    if source.is_none() {
        c.warn("source", i18n::text("visuals-check-source"));
    }
    let body = check(value, &mut c);
    if c.points > MAX_POINTS {
        let (count, most) = (i18n::plain(c.points), i18n::plain(MAX_POINTS));
        c.err(
            "",
            i18n::text_with("visuals-check-many-points", [("count", count), ("most", most)]),
        );
    }
    // A shape that could not be read (no body) leaves unknown which keys it uses: no warning about them then.
    if body.is_some() {
        let known = ["v", "component", "title", "caption", "source", "format"];
        for (k, _) in js::entries(value) {
            if !known.contains(&k.as_str()) && !own_keys.contains(&k.as_str()) {
                c.warn(k.clone(), i18n::text("visuals-check-key-unused"));
            }
        }
    }
    let Some(body) = body.filter(|_| c.errors.is_empty()) else {
        return failed(c, Some(component));
    };
    let mut spec = Obj::new();
    spec.insert("v".into(), json!(1));
    spec.insert("component".into(), json!(component));
    put(&mut spec, "title", title.map(Value::String));
    put(&mut spec, "caption", caption.map(Value::String));
    put(&mut spec, "source", source.map(Value::String));
    put(&mut spec, "format", format);
    spec.extend(body);
    let spec = Value::Object(spec);
    let block = to_block(&spec);
    CheckResult {
        ok: true,
        errors: Vec::new(),
        warnings: c.warnings,
        component: Some(component),
        block: Some(block),
        spec: Some(spec),
    }
}

/// `/,\s*[}\]]/.test(input)`.
fn regex_like_trailing_comma(input: &str) -> bool {
    input.match_indices(',').any(|(i, _)| {
        js::trim_start(&input[i + 1..])
            .chars()
            .next()
            .is_some_and(|c| c == '}' || c == ']')
    })
}

fn leaf(v: &Value) -> bool {
    !v.is_object() && !v.is_array()
}

fn write_leaf(v: &Value, out: &mut String) {
    match v {
        Value::Number(x) => out.push_str(&js::number_to_string(x.as_f64().unwrap_or(0.0))),
        Value::String(s) => js::quote(s, out),
        v => out.push_str(&js::stringify(v)),
    }
}

/// The JSON with each leaf (an array or object with no array nor object in it) on one line: short, and easy to read.
pub fn stringify(value: &Value, indent: &str) -> String {
    let mut out = String::new();
    match value {
        Value::Array(a) => {
            if a.iter().all(leaf) {
                out.push('[');
                for (i, v) in a.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    write_leaf(v, &mut out);
                }
                out.push(']');
            } else {
                let inner = format!("{indent}  ");
                out.push_str("[\n");
                let items: Vec<String> = a.iter().map(|v| format!("{inner}{}", stringify(v, &inner))).collect();
                out.push_str(&items.join(",\n"));
                out.push('\n');
                out.push_str(indent);
                out.push(']');
            }
        }
        Value::Object(o) => {
            let entries = js::entries(o);
            if entries.iter().all(|(_, v)| leaf(v)) {
                out.push_str("{ ");
                for (i, (k, v)) in entries.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    js::quote(k, &mut out);
                    out.push_str(": ");
                    write_leaf(v, &mut out);
                }
                out.push_str(" }");
            } else {
                let inner = format!("{indent}  ");
                out.push_str("{\n");
                let items: Vec<String> = entries
                    .iter()
                    .map(|(k, v)| {
                        let mut key = String::new();
                        js::quote(k, &mut key);
                        format!("{inner}{key}: {}", stringify(v, &inner))
                    })
                    .collect();
                out.push_str(&items.join(",\n"));
                out.push('\n');
                out.push_str(indent);
                out.push('}');
            }
        }
        v => write_leaf(v, &mut out),
    }
    out
}

/// The block to place in a reply: the JSON in a gasho-ui fence.
pub fn to_block(spec: &Value) -> String {
    format!("```{VISUAL_LANG}\n{}\n```", stringify(spec, ""))
}

/// The components a reply cannot use, and the text of why (gasho-daemon's `visuals.rs`).
const NOT_IN_REPLIES: [(&str, &str); 2] = [
    ("live-line-chart", "visuals-check-live-line-chart"),
    ("pull-to-refresh", "visuals-check-pull-to-refresh"),
];

/// The text of why a reply cannot use this component, if it cannot.
fn not_in_replies(component: &str) -> Option<&'static str> {
    NOT_IN_REPLIES
        .iter()
        .find(|(id, _)| *id == component)
        .map(|(_, why)| *why)
}
