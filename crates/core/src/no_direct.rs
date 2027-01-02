// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! No direct way to gasho-daemon (4rtofl/Gasho.Epic#2164): in Gasho, on Android, and where there is no Unix socket. A device is
//! registered with a Gasho server, or connects to nothing.

#[cfg(not(target_family = "wasm"))]
use std::io;
#[cfg(not(target_family = "wasm"))]
use std::net::TcpStream;
use std::path::Path;

use crate::hub::{Agent, Error};
use crate::session::{self, Connected};

/// What `/ws/client` is opened on.
#[cfg(not(target_family = "wasm"))]
pub type Socket = TcpStream;

/// What sends the HTTP requests.
#[cfg(not(target_family = "wasm"))]
pub(crate) fn agent(config: ureq::config::Config) -> ureq::Agent {
    config.into()
}

/// The socket to the server of `uri`: what `tcp` connects.
#[cfg(not(target_family = "wasm"))]
pub(crate) fn open(_uri: &ureq::http::Uri, tcp: impl FnOnce() -> io::Result<TcpStream>) -> io::Result<Socket> {
    tcp()
}

/// No closed connection tells of another server.
#[cfg(not(target_family = "wasm"))]
pub(crate) fn moved(_uri: &ureq::http::Uri, _code: Option<u16>, _reason: &str) -> bool {
    false
}

/// A device with no registration connects to nothing.
pub(crate) async fn unregistered(_agent: &Agent, _config: &Path) -> Result<Option<Connected>, Error> {
    Ok(None)
}

pub fn is_direct(_server: &str) -> bool {
    false
}

/// [`session::pair`].
pub async fn pair(agent: &Agent, config: &Path, url: &str, name: &str, code: &str) -> Result<Connected, Error> {
    session::pair(agent, config, url, name, code).await
}

/// [`session::pair_if`].
pub async fn pair_if(
    agent: &Agent,
    config: &Path,
    url: &str,
    name: &str,
    code: &str,
    allows: impl FnOnce(&str) -> Result<(), Error>,
) -> Result<Connected, Error> {
    session::pair_if(agent, config, url, name, code, allows).await
}
