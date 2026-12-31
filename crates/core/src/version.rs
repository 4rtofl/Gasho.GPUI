// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! How versions are read and compared, in one place but by a rule for each use: they differ in what is no plain "x.y.z"
//! (a `v`, a beta, a part missing), as gasho-web and gasho-hub do where each is from. The versions of this app's own
//! releases are stricter than all of them (`self_update::feed::Version`).

use std::cmp::Ordering;

/// The numbers of "x.y.z" (a missing or non-numeric part is 0), to compare versions by.
pub fn version_key(version: &str) -> [u64; 3] {
    let mut parts = version.trim_start_matches('v').split('.');
    std::array::from_fn(|_| {
        parts
            .next()
            .and_then(|part| {
                let end = part.find(|ch: char| !ch.is_ascii_digit()).unwrap_or(part.len());
                part[..end].parse::<u64>().ok()
            })
            .unwrap_or_default()
    })
}

/// Whether gasho-daemon's version is at least `major.minor` (it makes folders and clones from 0.10.0 on).
pub fn daemon_at_least(version: Option<&str>, major: u64, minor: u64) -> bool {
    let Some(version) = version else {
        return false;
    };
    let mut parts = version.split(['.', '-', '+']).map(|p| p.parse::<u64>().ok());
    match (parts.next().flatten(), parts.next().flatten()) {
        (Some(a), Some(b)) => (a, b) >= (major, minor),
        _ => false,
    }
}

/// The major and the minor of a plugin API ("2.10").
pub fn api_parts(api: &str) -> Option<(u32, u32)> {
    let (major, minor) = api.split_once('.')?;
    Some((major.parse().ok()?, minor.parse().ok()?))
}

/// Whether the plugin API `api` ("1.0") is of the same major as `own`, and a minor up to its: both are two numbers and
/// nothing else.
pub fn api_up_to(api: &str, own: &str) -> bool {
    match (api_parts(api), api_parts(own)) {
        (Some((major, minor)), Some((own_major, own_minor))) => major == own_major && minor <= own_minor,
        _ => false,
    }
}

/// Orders two plugin versions ("1.2.0", "1.2.0-beta.1"): `Less` when `a` is older than `b`, as gasho-hub orders them.
pub fn compare_versions(a: &str, b: &str) -> Ordering {
    fn parse(version: &str) -> ([u64; 3], Option<&str>) {
        let numbers = version.split(['-', '+']).next().unwrap_or_default();
        let mut parts = numbers.split('.');
        let mut next = || parts.next().and_then(|p| p.parse().ok());
        let (Some(x), Some(y), Some(z)) = (next(), next(), next()) else {
            return ([0; 3], None);
        };
        let pre = version.strip_prefix(numbers).and_then(|rest| rest.strip_prefix('-'));
        ([x, y, z], pre.map(|p| p.split('+').next().unwrap_or(p)))
    }
    let (x, pre_x) = parse(a);
    let (y, pre_y) = parse(b);
    x.cmp(&y).then_with(|| match (pre_x, pre_y) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(p), Some(q)) => p.cmp(q),
    })
}
