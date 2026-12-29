// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What an API connection is added with (`account.api.add`, 4rtofl/Gasho.Epic#777), checked before it is sent as
//! gasho-daemon checks it (`daemon/src/accounts/api.rs`, `gasho-daemon account add-api`), with its words: the dialog
//! says what is wrong at once, and gasho-daemon checks it again.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use crate::i18n;

/// The longest name, in characters.
pub const MAX_NAME: usize = 64;
/// The longest model, in characters.
pub const MAX_MODEL: usize = 200;
/// The longest URL, in bytes.
const MAX_URL: usize = 2048;
/// The longest API key, in bytes.
const MAX_KEY: usize = 4096;
/// The most tokens of a context window an API connection may say.
pub const MAX_CONTEXT_TOKENS: u64 = 100_000_000;

/// What the form sends, checked: each part as gasho-daemon keeps it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiForm {
    pub name: String,
    pub url: String,
    pub model: String,
    pub context_tokens: Option<u64>,
}

/// The form's fields as typed (the key apart, which is checked by [`key_problem`]), or what is wrong with the first
/// field that is wrong.
pub fn checked(name: &str, url: &str, model: &str, context_tokens: &str) -> Result<ApiForm, String> {
    let name = text_of(name, MAX_NAME)
        .ok_or_else(|| i18n::text_with("accounts-api-name-wrong", [("max", i18n::plain(MAX_NAME))]))?;
    let url = url_of(url)?;
    let model = text_of(model, MAX_MODEL)
        .ok_or_else(|| i18n::text_with("accounts-api-model-wrong", [("max", i18n::plain(MAX_MODEL))]))?;
    let tokens = context_tokens.trim();
    let context_tokens = if tokens.is_empty() {
        None
    } else {
        match tokens.parse::<u64>() {
            Ok(n) if (1..=MAX_CONTEXT_TOKENS).contains(&n) => Some(n),
            _ => {
                return Err(i18n::text_with(
                    "accounts-api-context-wrong",
                    [("max", i18n::plain(MAX_CONTEXT_TOKENS))],
                ));
            }
        }
    };
    Ok(ApiForm {
        name,
        url,
        model,
        context_tokens,
    })
}

/// A name or a model: trimmed, 1 to `max` characters, without control characters.
fn text_of(text: &str, max: usize) -> Option<String> {
    let t = text.trim();
    let n = t.chars().count();
    (n >= 1 && n <= max && !t.chars().any(char::is_control)).then(|| t.to_string())
}

/// Why an API key cannot be used: it is to be nothing but visible characters, on one line.
pub fn key_problem(key: &str) -> Option<String> {
    let k = key.trim();
    (k.is_empty() || k.len() > MAX_KEY || k.chars().any(|c| c.is_control() || c.is_whitespace()))
        .then(|| i18n::text_with("accounts-api-key-wrong", [("max", i18n::plain(MAX_KEY))]))
}

/// A URL its sessions may send the key to: https, or http to this machine, a private address or a Tailscale address
/// (where nothing on the way reads it). Without a user name or password, which would be logged and shown with it.
pub fn url_of(url: &str) -> Result<String, String> {
    let url = url.trim();
    let bad = || i18n::text("accounts-api-url-wrong").into_owned();
    if url.len() > MAX_URL || url.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err(bad());
    }
    let (https, rest) = if let Some(r) = url.strip_prefix("https://") {
        (true, r)
    } else if let Some(r) = url.strip_prefix("http://") {
        (false, r)
    } else {
        return Err(i18n::text("accounts-api-url-scheme").into());
    };
    let authority = &rest[..rest.find(['/', '?', '#']).unwrap_or(rest.len())];
    if authority.contains('@') {
        return Err(i18n::text("accounts-api-url-login").into());
    }
    let host = host_of(authority).ok_or_else(bad)?;
    if !https && !is_near(&host) {
        return Err(i18n::text("accounts-api-url-far").into());
    }
    Ok(url.to_string())
}

/// The host of `host[:port]` (an IPv6 address in brackets), in lowercase.
fn host_of(authority: &str) -> Option<String> {
    let (host, port) = if let Some(r) = authority.strip_prefix('[') {
        let end = r.find(']')?;
        (&r[..end], r[end + 1..].strip_prefix(':'))
    } else {
        match authority.rsplit_once(':') {
            Some((h, p)) => (h, Some(p)),
            None => (authority, None),
        }
    };
    if port.is_some_and(|p| p.is_empty() || p.len() > 5 || !p.bytes().all(|b| b.is_ascii_digit())) {
        return None;
    }
    let host = host.to_ascii_lowercase();
    let ok = !host.is_empty()
        && (host.parse::<IpAddr>().is_ok()
            || host
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.'));
    ok.then_some(host)
}

/// This machine, a private address, or one of Tailscale's (its addresses, and the names of its MagicDNS).
fn is_near(host: &str) -> bool {
    if host == "localhost" || host.ends_with(".localhost") || host.ends_with(".ts.net") {
        return true;
    }
    match host.parse::<IpAddr>() {
        Ok(IpAddr::V4(a)) => near_v4(a),
        Ok(IpAddr::V6(a)) => match a.to_ipv4_mapped() {
            Some(v4) => near_v4(v4),
            // Loopback, unique local (fc00::/7, Tailscale's fd7a:115c:a1e0::/48 among them).
            None => a == Ipv6Addr::LOCALHOST || (a.segments()[0] & 0xfe00) == 0xfc00,
        },
        Err(_) => false,
    }
}

fn near_v4(a: Ipv4Addr) -> bool {
    // Tailscale's addresses are in 100.64.0.0/10.
    let tailscale = a.octets()[0] == 100 && (a.octets()[1] & 0xc0) == 64;
    a.is_loopback() || a.is_private() || tailscale
}
