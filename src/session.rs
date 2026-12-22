// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The steps the screens take: each finds gasho-hub, talks to it and keeps what it learnt in the config file.

use std::path::Path;

use crate::config::{self, Config};
use crate::hub::{self, Error};

/// A device gasho-hub knows.
#[derive(Debug, Clone, PartialEq)]
pub struct Connected {
    pub server: String,
    pub me: hub::Me,
    /// The token `/ws/client` is opened with.
    pub device: config::Device,
}

fn file_error(e: std::io::Error) -> Error {
    Error::Other(format!("設定ファイルを読み書きできません: {e}"))
}

/// Checks the saved token with gasho-hub. `Ok(None)` when the device has not paired. When the saved URL now leads
/// elsewhere (through `/.well-known/gasho-hub`), the new one is saved and the token kept, if it is on the same host and
/// not from https back to http. A gasho-hub whose protocol this app cannot use is connected to all the same
/// ([`hub::resolve`]).
pub fn connect(agent: &ureq::Agent, path: &Path) -> Result<Option<Connected>, Error> {
    connect_via(agent, path, None)
}

/// [`connect`] at `url` in place of the saved URL, which `url` replaces once gasho-hub answers there.
pub fn reconnect(agent: &ureq::Agent, path: &Path, url: &str) -> Result<Option<Connected>, Error> {
    connect_via(agent, path, Some(url))
}

fn connect_via(agent: &ureq::Agent, path: &Path, url: Option<&str>) -> Result<Option<Connected>, Error> {
    let Some(mut config) = config::load(path).map_err(file_error)? else {
        return Ok(None);
    };
    let Some(device) = config.device.clone() else {
        return Ok(None);
    };
    let server = hub::resolve(agent, url.unwrap_or(&config.server))?;
    // Only a hub that knows the token replaces the saved one: another that answers while ours is down must not.
    let me = hub::me(agent, &server, &device)?;
    if server != config.server {
        config.server = server.clone();
        config::save(path, &config).map_err(file_error)?;
    }
    Ok(Some(Connected { server, me, device }))
}

/// Pairs with the gasho-hub `url` leads to and saves the token.
pub fn pair(agent: &ureq::Agent, path: &Path, url: &str, name: &str, code: &str) -> Result<Connected, Error> {
    let server = hub::resolve_to_pair(agent, url)?;
    let device = hub::pair(agent, &server, name, code)?;
    let me = hub::Me {
        id: device.device_id.clone(),
        name: device.name.clone(),
    };
    let saved = config::load(path).ok().flatten();
    let config = Config {
        server: server.clone(),
        device: Some(device.clone()),
        chat_text_size: saved.as_ref().and_then(|c| c.chat_text_size),
        notify: saved.as_ref().and_then(|c| c.notify.clone()),
        home_tile_order: saved.as_ref().map(|c| c.home_tile_order.clone()).unwrap_or_default(),
        tab_order: saved.as_ref().map(|c| c.tab_order.clone()).unwrap_or_default(),
        panel_width: saved.as_ref().and_then(|c| c.panel_width),
        settings_open: saved.as_ref().map(|c| c.settings_open.clone()).unwrap_or_default(),
        background_hidden: saved.as_ref().is_some_and(|c| c.background_hidden),
        outside_dismissed: saved.as_ref().map(|c| c.outside_dismissed.clone()).unwrap_or_default(),
        panel_flags: saved.as_ref().map(|c| c.panel_flags.clone()).unwrap_or_default(),
        theme: saved.as_ref().map(|c| c.theme.clone()).unwrap_or_default(),
        reactions_opened: saved.as_ref().map(|c| c.reactions_opened.clone()).unwrap_or_default(),
        reactions_last: saved.as_ref().and_then(|c| c.reactions_last.clone()),
        session_header_hidden: saved.as_ref().is_some_and(|c| c.session_header_hidden),
        ctrl_enter_send: saved.as_ref().is_some_and(|c| c.ctrl_enter_send),
        sent_cards: saved.as_ref().map(|c| c.sent_cards.clone()).unwrap_or_default(),
        sidebar: saved.map(|c| c.sidebar).unwrap_or_default(),
    };
    config::save(path, &config).map_err(file_error)?;
    Ok(Connected { server, me, device })
}

/// Revokes the token at gasho-hub and forgets it, keeping the URL to pair again. A token gasho-hub no longer knows is
/// forgotten too; one it could not be asked about stays, so that it is not left valid with no one holding it.
pub fn logout(agent: &ureq::Agent, path: &Path) -> Result<(), Error> {
    let Some(mut config) = config::load(path).map_err(file_error)? else {
        return Ok(());
    };
    let Some(device) = config.device.take() else {
        return Ok(());
    };
    match hub::logout(agent, &config.server, &device) {
        Ok(()) | Err(Error::Unauthorized) => {}
        Err(e) => return Err(e),
    }
    config::save(path, &config).map_err(file_error)
}

/// The URL to show in the pairing form: the saved one, or gasho-hub's own port on this machine.
pub fn saved_server(path: &Path) -> Option<String> {
    config::load(path).ok().flatten().map(|c| c.server)
}
