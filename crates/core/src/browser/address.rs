// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The address typed made one the browser opens, and the address of a page as the panel shows it.

use url::{Host, Url};

/// gasho-hub's bound.
const MAX: usize = 8192;
// Why an address is not opened, by the ids of the texts ([`crate::i18n`]).
const OTHER_SCHEME: &str = "browser-only-web";
const UNREADABLE: &str = "browser-address-unreadable";
const TOO_LONG: &str = "browser-address-too-long";

/// The address `typed` stands for: a port alone is this working server's (`5173`), and what names no scheme is opened
/// over https, or over http where a certificate is not to be expected (localhost, an IP address, a name with no dot).
/// Where it stands for none, the id of the text that says why.
pub fn read(typed: &str) -> Result<String, &'static str> {
    let typed = typed.trim();
    if typed.is_empty() {
        return Err(UNREADABLE);
    }
    let port = typed.trim_start_matches(':');
    let digits = port.find(|c: char| !c.is_ascii_digit()).unwrap_or(port.len());
    if digits > 0 && (digits == port.len() || port[digits..].starts_with(['/', '?', '#'])) {
        if !port[..digits].parse::<u16>().is_ok_and(|port| port > 0) {
            return Err(UNREADABLE);
        }
        return checked(&format!("http://localhost:{port}"));
    }
    if let Some((name, after)) = typed.split_once(':')
        && is_scheme(name)
    {
        if after.starts_with("//") {
            return checked(typed);
        }
        // `localhost:3000` names a port.
        if !after.starts_with(|c: char| c.is_ascii_digit()) {
            return Err(OTHER_SCHEME);
        }
    }
    let secure = checked(&format!("https://{typed}"))?;
    let plain = Url::parse(&secure).is_ok_and(|url| match url.host() {
        Some(Host::Domain(name)) => !name.contains('.') || name.ends_with(".localhost"),
        Some(Host::Ipv4(_) | Host::Ipv6(_)) => true,
        None => false,
    });
    if plain {
        checked(&format!("http://{typed}"))
    } else {
        Ok(secure)
    }
}

/// Whether `name` can be a scheme's.
fn is_scheme(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphabetic())
        && name.chars().all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
}

fn checked(address: &str) -> Result<String, &'static str> {
    let url = Url::parse(address).map_err(|_| UNREADABLE)?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(OTHER_SCHEME);
    }
    let address = String::from(url);
    if address.len() > MAX {
        Err(TOO_LONG)
    } else {
        Ok(address)
    }
}

/// An address as the panel shows it: the host with its port, and what follows, none for the root alone.
pub fn parts(address: &str) -> (String, String) {
    let Ok(url) = Url::parse(address) else {
        return (address.to_owned(), String::new());
    };
    let Some(host) = url.host_str() else {
        return (address.to_owned(), String::new());
    };
    let host = match url.port() {
        Some(port) => format!("{host}:{port}"),
        None => host.to_owned(),
    };
    let mut rest = url.path().to_owned();
    for (mark, part) in [('?', url.query()), ('#', url.fragment())] {
        if let Some(part) = part {
            rest.push(mark);
            rest.push_str(part);
        }
    }
    (host, if rest == "/" { String::new() } else { rest })
}

/// The address of a page as another app may be given it: of the web alone. A page can lead its tab to an address of any
/// scheme, and the device may open some by an app of its own.
pub fn outside(address: &str) -> Option<String> {
    let url = Url::parse(address).ok()?;
    matches!(url.scheme(), "http" | "https").then(|| url.into())
}

/// Whether the page came over https.
pub fn is_secure(address: &str) -> bool {
    address.starts_with("https://")
}

/// The address without who signs in with it, for what is told of the page elsewhere than in the panel.
pub fn shown(address: &str) -> String {
    let Ok(mut url) = Url::parse(address) else {
        return address.to_owned();
    };
    // Those that hold neither refuse to have them taken out.
    url.set_username("").ok();
    url.set_password(None).ok();
    url.into()
}
