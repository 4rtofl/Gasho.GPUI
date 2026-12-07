//! What the app is to read from gasho-hub before it opens `/ws/client`, written by hand until 4rtofl/Gasho.Hub#1 makes the
//! protocol's types (4rtofl/Gasho.GPUI#2).

use serde::Deserialize;

/// Asked of the URL a person gave (gasho-web, 7740) when it does not answer as gasho-hub.
pub const WELL_KNOWN_PATH: &str = "/.well-known/gasho-hub";

/// The `protocol` numbers of `/api/health` this app can use. gasho-hub raises it when a change breaks a screen built for
/// the one before (4rtofl/Gasho.Epic#4).
pub const PROTOCOLS: std::ops::RangeInclusive<u32> = 1..=1;

/// gasho-hub's `/api/health`.
#[derive(Debug, Deserialize, PartialEq)]
pub struct Health {
    pub ok: bool,
    pub version: String,
    pub protocol: u32,
}

/// gasho-web's `/.well-known/gasho-hub`: the URL to remember in place of the one given. The device's token stays.
#[derive(Debug, Deserialize, PartialEq)]
pub struct WellKnown {
    pub hub: String,
}
