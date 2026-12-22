// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Session-relative file paths and the text representation used in the editor.

use std::borrow::Cow;

use crate::i18n;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditableText {
    pub value: String,
    pub crlf: bool,
    pub bom: bool,
}

impl EditableText {
    pub fn new(text: &str) -> Self {
        let (body, bom) = match text.strip_prefix('\u{feff}') {
            Some(body) => (body, true),
            None => (text, false),
        };
        let crlf = body.matches("\r\n").count();
        let lf = body.matches('\n').count() - crlf;
        Self {
            value: normalize_newlines(body).into_owned(),
            crlf: crlf > lf,
            bom,
        }
    }

    pub fn encode(&self, value: &str) -> String {
        let lines = normalize_newlines(value);
        let body = if self.crlf {
            Cow::Owned(lines.replace('\n', "\r\n"))
        } else {
            lines
        };
        if self.bom {
            format!("\u{feff}{body}")
        } else {
            body.into_owned()
        }
    }
}

pub fn normalize_newlines(text: &str) -> Cow<'_, str> {
    if text.contains('\r') {
        Cow::Owned(text.replace("\r\n", "\n").replace('\r', "\n"))
    } else {
        Cow::Borrowed(text)
    }
}

pub fn join_path(dir: &str, name: &str) -> String {
    if dir.is_empty() {
        name.to_owned()
    } else {
        format!("{dir}/{name}")
    }
}

pub fn parent_path(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(parent, _)| parent)
}

pub fn base_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or_default()
}

pub fn path_steps(path: &str) -> Vec<(&str, &str)> {
    if path.is_empty() {
        return Vec::new();
    }
    let mut end = 0;
    path.split('/')
        .map(|name| {
            end += name.len();
            let step = (name, &path[..end]);
            end += 1;
            step
        })
        .collect()
}

pub fn new_file_name_problem(name: &str) -> Option<Cow<'static, str>> {
    Some(i18n::text(if name.trim().is_empty() {
        "files-name-missing"
    } else if name != name.trim() {
        "files-name-spaces"
    } else if matches!(name, "." | "..") {
        "files-name-not-allowed"
    } else if name.contains('/') {
        "files-name-slash"
    } else if name.chars().any(char::is_control) {
        "files-name-control"
    } else if name.len() > 255 {
        "files-name-long"
    } else {
        return None;
    }))
}

pub fn line_count(text: &str) -> usize {
    normalize_newlines(text).split_terminator('\n').count()
}

pub fn format_bytes(size: u64) -> String {
    if size < 1024 {
        return i18n::bytes("number-bytes", &size.to_string());
    }
    let kb = size as f64 / 1024.;
    let (amount, unit) = if kb < 1024. {
        (kb, "number-kilobytes")
    } else {
        (kb / 1024., "number-megabytes")
    };
    let amount = if amount < 10. {
        format!("{:.1}", (amount * 10. - 1e-9).ceil() / 10.)
    } else {
        format!("{:.0}", amount.round())
    };
    i18n::bytes(unit, &amount)
}

pub fn is_markdown(path: &str) -> bool {
    path.rsplit_once('.').is_some_and(|(_, ext)| {
        ["md", "markdown", "mdx"]
            .iter()
            .any(|kind| ext.eq_ignore_ascii_case(kind))
    })
}

/// gasho-daemon reads an SVG as text: the panel shows it as a picture, or as that text.
pub fn is_svg(path: &str) -> bool {
    path.rsplit_once('.')
        .is_some_and(|(_, ext)| ext.eq_ignore_ascii_case("svg"))
}

/// Standard base64 (RFC 4648), accepting either padded or unpadded input.
pub fn decode_base64(data: &str) -> Option<Vec<u8>> {
    let encoded = data.trim_end_matches('=');
    let remainder = encoded.len() % 4;
    let padding = data.len() - encoded.len();
    if remainder == 1 || (padding > 0 && (remainder == 0 || padding != 4 - remainder)) {
        return None;
    }

    let mut decoded = Vec::with_capacity(encoded.len() / 4 * 3 + remainder.saturating_sub(1));
    let (mut value, mut bits) = (0u16, 0);
    for byte in encoded.bytes() {
        let digit = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        value = (value << 6) | u16::from(digit);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            decoded.push((value >> bits) as u8);
            value &= (1 << bits) - 1;
        }
    }
    (value == 0).then_some(decoded)
}
