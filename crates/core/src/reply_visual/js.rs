// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What JavaScript does that gasho-web's check of a block relies on ([`super::check`]), done the same way:
//! `JSON.stringify` of a parsed value (numbers and the order of keys as JavaScript writes them), and the blanks of
//! `trim()`.
//!
//! The part of gasho-daemon's `daemon/src/js.rs` its `visuals/check.rs` uses, copied at 4rtofl/Gasho.Daemon@7593806.
use serde_json::Value;

/// A blank as JavaScript's `\s` and `trim()` take it (WhiteSpace and LineTerminator).
pub(super) fn is_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}'
    )
}

/// `s.trim()`.
pub(super) fn trim(s: &str) -> &str {
    s.trim_matches(is_space)
}

/// `s.trimStart()`.
pub(super) fn trim_start(s: &str) -> &str {
    s.trim_start_matches(is_space)
}

/// `s.trimEnd()`.
pub(super) fn trim_end(s: &str) -> &str {
    s.trim_end_matches(is_space)
}

/// `Number.prototype.toString()` of a finite number (Number::toString of ECMAScript).
pub(super) fn number_to_string(x: f64) -> String {
    if x == 0.0 {
        return "0".into();
    }
    if !x.is_finite() {
        return if x.is_nan() {
            "NaN".into()
        } else if x > 0.0 {
            "Infinity".into()
        } else {
            "-Infinity".into()
        };
    }
    let sign = if x < 0.0 { "-" } else { "" };
    // The shortest digits that read back as x, and the exponent: "1.2345e-7".
    let e = format!("{:e}", x.abs());
    let (mantissa, exp) = e.split_once('e').unwrap_or((&e, "0"));
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let k = digits.len() as i64;
    let n = exp.parse::<i64>().unwrap_or(0) + 1;
    let body = if k <= n && n <= 21 {
        format!("{digits}{}", "0".repeat((n - k) as usize))
    } else if 0 < n && n <= 21 {
        format!("{}.{}", &digits[..n as usize], &digits[n as usize..])
    } else if -6 < n && n <= 0 {
        format!("0.{}{digits}", "0".repeat((-n) as usize))
    } else {
        let e = n - 1;
        let e = if e < 0 { format!("-{}", -e) } else { format!("+{e}") };
        if k == 1 {
            format!("{digits}e{e}")
        } else {
            format!("{}.{}e{e}", &digits[..1], &digits[1..])
        }
    };
    format!("{sign}{body}")
}

pub(super) fn number_json(n: &serde_json::Number) -> String {
    if n.is_i64() || n.is_u64() {
        return n.to_string();
    }
    number_to_string(n.as_f64().unwrap_or(0.0))
}

/// Whether a key of an object is an array index, which JavaScript puts first, in the order of their values.
pub(super) fn index_key(k: &str) -> Option<u32> {
    if k.is_empty() || k.len() > 10 || (k.len() > 1 && k.starts_with('0')) || !k.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    k.parse::<u64>()
        .ok()
        .filter(|n| *n < u64::from(u32::MAX))
        .map(|n| n as u32)
}

/// `JSON.stringify(s)` of a string, added to `out`.
pub(super) fn quote(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

/// The entries of an object in the order JavaScript gives them (`Object.keys`, `Object.entries`): the array indexes
/// first, by their values, then the other keys in their order.
pub(super) fn entries(o: &serde_json::Map<String, Value>) -> Vec<(&String, &Value)> {
    let mut indexes: Vec<(u32, &String, &Value)> =
        o.iter().filter_map(|(k, v)| index_key(k).map(|i| (i, k, v))).collect();
    indexes.sort_by_key(|(i, _, _)| *i);
    indexes
        .into_iter()
        .map(|(_, k, v)| (k, v))
        .chain(o.iter().filter(|(k, _)| index_key(k).is_none()))
        .collect()
}

fn write(v: &Value, out: &mut String) {
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => out.push_str(&number_json(n)),
        Value::String(s) => quote(s, out),
        Value::Array(a) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write(x, out);
            }
            out.push(']');
        }
        Value::Object(o) => {
            // JSON.parse keeps the keys in their order, except the array indexes, which come first.
            let mut indexes: Vec<(u32, &String, &Value)> =
                o.iter().filter_map(|(k, v)| index_key(k).map(|i| (i, k, v))).collect();
            indexes.sort_by_key(|(i, _, _)| *i);
            let others = o.iter().filter(|(k, _)| index_key(k).is_none());
            out.push('{');
            for (n, (k, v)) in indexes.into_iter().map(|(_, k, v)| (k, v)).chain(others).enumerate() {
                if n > 0 {
                    out.push(',');
                }
                quote(k, out);
                out.push(':');
                write(v, out);
            }
            out.push('}');
        }
    }
}

/// `JSON.stringify(v)` of a value that `JSON.parse` gave.
pub(super) fn stringify(v: &Value) -> String {
    let mut out = String::new();
    write(v, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trim_takes_the_blanks_of_javascript_off_and_no_others() {
        for blank in [
            '\t', '\u{b}', '\u{a0}', '\u{1680}', '\u{200a}', '\u{2028}', '\u{202f}', '\u{3000}', '\u{feff}',
        ] {
            let text = format!("{blank}a{blank}");
            assert_eq!(
                (trim(&text), trim_start(&text)),
                ("a", &text[blank.len_utf8()..]),
                "{blank:?}"
            );
            assert_eq!(trim_end(&text), &text[..text.len() - blank.len_utf8()], "{blank:?}");
        }
        for other in ['\u{85}', '\u{180e}', '\u{200b}'] {
            assert_eq!(trim(&other.to_string()), other.to_string(), "{other:?}");
        }
    }
}
