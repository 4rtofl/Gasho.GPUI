// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The steps the screens take: each finds gasho-hub, talks to it and keeps what it learnt in the config file.

use std::path::Path;

use crate::config::{self, Config};
use crate::hub::{self, Agent, Error};
use crate::{i18n, runlog};

/// A device gasho-hub knows.
#[derive(Debug, Clone, PartialEq)]
pub struct Connected {
    pub server: String,
    pub me: hub::Me,
    /// The token `/ws/client` is opened with.
    pub device: config::Device,
}

pub(crate) fn file_error(e: std::io::Error) -> Error {
    Error::Other(i18n::text_with("app-config-failed", [("error", e.to_string().into())]))
}

/// Checks the saved token with gasho-hub. `Ok(None)` when the device has not paired. When the saved URL now leads
/// elsewhere (through `/.well-known/gasho-hub`), the new one is saved and the token kept, if it is on the same host and
/// not from https back to http. A gasho-hub whose protocol this app cannot use is connected to all the same
/// ([`hub::resolve`]).
pub async fn connect(agent: &Agent, path: &Path) -> Result<Option<Connected>, Error> {
    connect_via(agent, path, None).await
}

/// [`connect`] at `url` in place of the saved URL, which `url` replaces once gasho-hub answers there.
pub async fn reconnect(agent: &Agent, path: &Path, url: &str) -> Result<Option<Connected>, Error> {
    connect_via(agent, path, Some(url)).await
}

async fn connect_via(agent: &Agent, path: &Path, url: Option<&str>) -> Result<Option<Connected>, Error> {
    let Some(mut config) = config::load(path).map_err(file_error)? else {
        return Ok(None);
    };
    let Some(device) = config.device.clone() else {
        return Ok(None);
    };
    runlog::hide(&device.token);
    let server = hub::resolve(agent, url.unwrap_or(&config.server)).await?;
    // Only a hub that knows the token replaces the saved one: another that answers while ours is down must not.
    let me = hub::me(agent, &server, &device).await?;
    if server != config.server {
        config.server = server.clone();
        config::store(path, &config).await.map_err(file_error)?;
    }
    Ok(Some(Connected { server, me, device }))
}

/// Pairs with the gasho-hub `url` leads to and saves the token.
pub async fn pair(agent: &Agent, path: &Path, url: &str, name: &str, code: &str) -> Result<Connected, Error> {
    pair_if(agent, path, url, name, code, |_| Ok(())).await
}

/// [`pair`], where `allows` is given the device's id before any of it is saved, and may take its time on this thread. A
/// registration it does not allow is taken back at that gasho-hub, if it can be, and nothing of it is saved.
pub async fn pair_if(
    agent: &Agent,
    path: &Path,
    url: &str,
    name: &str,
    code: &str,
    allows: impl FnOnce(&str) -> Result<(), Error>,
) -> Result<Connected, Error> {
    let server = hub::resolve_to_pair(agent, url).await?;
    let device = hub::pair(agent, &server, name, code).await?;
    if let Err(why) = allows(&device.device_id) {
        hub::logout(agent, &server, &device).await.ok();
        return Err(why);
    }
    keep(path, server, device).await
}

/// Saves the token of `device`, paired with the gasho-hub at `server`.
pub(crate) async fn keep(path: &Path, server: String, device: config::Device) -> Result<Connected, Error> {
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
        picked_theme: saved.as_ref().and_then(|c| c.picked_theme.clone()),
        reactions_opened: saved.as_ref().map(|c| c.reactions_opened.clone()).unwrap_or_default(),
        reactions_last: saved.as_ref().and_then(|c| c.reactions_last.clone()),
        session_header_hidden: saved.as_ref().is_some_and(|c| c.session_header_hidden),
        ctrl_enter_send: saved.as_ref().is_some_and(|c| c.ctrl_enter_send),
        sent_cards: saved.as_ref().map(|c| c.sent_cards.clone()).unwrap_or_default(),
        island_header: saved.as_ref().is_some_and(|c| c.island_header),
        gassho_mode: saved.as_ref().is_some_and(|c| c.gassho_mode),
        language: saved.as_ref().and_then(|c| c.language.clone()),
        plugin_kept: saved.as_ref().map(|c| c.plugin_kept.clone()).unwrap_or_default(),
        #[cfg(feature = "canary")]
        plugin_views: saved.as_ref().map(|c| c.plugin_views.clone()).unwrap_or_default(),
        sidebar: saved.map(|c| c.sidebar).unwrap_or_default(),
    };
    config::store(path, &config).await.map_err(file_error)?;
    Ok(Connected { server, me, device })
}

/// Revokes the token at gasho-hub and forgets it, keeping the URL to pair again. A token gasho-hub no longer knows is
/// forgotten too; one it could not be asked about stays, so that it is not left valid with no one holding it.
pub async fn logout(agent: &Agent, path: &Path) -> Result<(), Error> {
    let Some(mut config) = config::load(path).map_err(file_error)? else {
        return Ok(());
    };
    let Some(device) = config.device.take() else {
        return Ok(());
    };
    match hub::logout(agent, &config.server, &device).await {
        Ok(()) | Err(Error::Unauthorized) => {}
        Err(e) => return Err(e),
    }
    config::store(path, &config).await.map_err(file_error)
}

/// The URL to show in the pairing form: the saved one, or gasho-hub's own port on this machine.
pub fn saved_server(path: &Path) -> Option<String> {
    config::load(path).ok().flatten().map(|c| c.server)
}
