// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! HTTP requests to gasho-hub, including pairing, device management and fetching session media.

use std::fmt;
#[cfg(not(target_family = "wasm"))]
use std::fs::{File, OpenOptions};
#[cfg(not(target_family = "wasm"))]
use std::io::{self, Read, Write};
#[cfg(not(target_family = "wasm"))]
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
#[cfg(not(target_family = "wasm"))]
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use serde::Deserialize;
use url::Url;
use web_time::Instant;

use crate::config::Device;
pub use crate::http::Agent;
use crate::http::{MAX_REDIRECTS, Request, Response, SendError, Times, connection_cut};
use crate::i18n;

/// Asked of the URL a person gave (gasho-web, 7740) when it does not answer as gasho-hub.
pub const WELL_KNOWN_PATH: &str = "/.well-known/gasho-hub";

/// The `protocol` numbers of `/api/health` this app can use. gasho-hub raises it when a change breaks a screen built for
/// the one before (4rtofl/Gasho.Epic#4).
pub const PROTOCOLS: std::ops::RangeInclusive<u32> = 1..=1;

/// The Gasho server's `codeAlphabet` (`go/internal/auth/auth.go` in Gasho.Hub): the characters of a registration code,
/// without I, L, O, 0 and 1, which are easy to misread.
pub const CODE_ALPHABET: &str = "ABCDEFGHJKMNPQRSTUVWXYZ23456789";

/// The characters of `text` a registration code has, in capitals, in order (gasho-web's `codeChars`).
pub fn code_chars(text: &str) -> String {
    text.chars()
        .flat_map(char::to_uppercase)
        .filter(|&c| CODE_ALPHABET.contains(c))
        .collect()
}

/// The cookie gasho-hub knows a browser device by: `<deviceId>.<token>`.
pub const DEVICE_COOKIE: &str = "gasho_device";

/// gasho-hub's `/api/health`.
#[derive(Debug, Deserialize, PartialEq)]
pub struct Health {
    pub ok: bool,
    #[serde(default)]
    pub version: String,
    /// 1 for a gasho-hub that tells none, 1.0.2 and before (gasho-web's `PROTOCOL_UNTOLD`).
    #[serde(default = "protocol_untold")]
    pub protocol: u32,
}

fn protocol_untold() -> u32 {
    1
}

/// gasho-web's `/.well-known/gasho-hub`: the URL to remember in place of the one given. The device's token stays.
#[derive(Debug, Deserialize, PartialEq)]
pub struct WellKnown {
    pub hub: String,
}

/// gasho-hub's `/api/me`: the device the token belongs to.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Me {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DeviceInfo {
    pub id: String,
    pub kind: String,
    pub name: String,
    /// Milliseconds since the Unix epoch.
    pub created_at: f64,
    pub last_seen_at: Option<f64>,
    #[serde(default)]
    pub current: bool,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PairingCode {
    pub code: String,
    /// Milliseconds since the Unix epoch.
    pub expires_at: f64,
}

#[derive(Debug, Deserialize)]
struct PairResponse {
    name: String,
}

#[derive(Debug, Deserialize)]
struct ErrorBody {
    error: String,
}

#[derive(Debug, PartialEq)]
pub enum Error {
    /// gasho-hub answered 401: the token was revoked, or belongs to another hub. Pairing again is the way back.
    Unauthorized,
    /// gasho-hub answered, with a `protocol` this app cannot use.
    Protocol(ProtocolMismatch),
    /// Nothing answered at the URL.
    Unreachable,
    /// gasho-hub answered 404: it has no device of the id asked for. What it says is of it.
    NotFound(String),
    /// gasho-hub did not register this device: its URL is right, and what it says is of the code or the name. Or
    /// gasho-daemon does not let the file asked for be read ([`media_size`]).
    Refused(String),
    /// The file is larger than the bytes asked for at most.
    TooLarge(usize),
    Other(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProtocolMismatch {
    HubTooOld(u32),
    HubTooNew(u32),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Unauthorized => f.write_str(&i18n::text("app-hub-unauthorized")),
            Error::Protocol(mismatch) => mismatch.fmt(f),
            Error::Unreachable => f.write_str(&i18n::text("app-hub-unreachable")),
            Error::TooLarge(most) => f.write_str(&i18n::text_with(
                "app-hub-file-too-large",
                [("limit", i18n::plain(most / (1024 * 1024)))],
            )),
            Error::NotFound(message) | Error::Refused(message) | Error::Other(message) => f.write_str(message),
        }
    }
}

impl fmt::Display for ProtocolMismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (id, protocol) = match self {
            Self::HubTooOld(protocol) => ("app-hub-too-old", protocol),
            Self::HubTooNew(protocol) => ("app-hub-too-new", protocol),
        };
        f.write_str(&i18n::text_with(
            id,
            [
                ("protocol", i18n::plain(protocol)),
                ("from", i18n::plain(PROTOCOLS.start())),
                ("to", i18n::plain(PROTOCOLS.end())),
            ],
        ))
    }
}

impl std::error::Error for Error {}

fn other(message: impl Into<String>) -> Error {
    Error::Other(message.into())
}

/// The text `id`, which says its `$error`: `error`.
fn failed(id: &str, error: impl fmt::Display) -> Error {
    other(i18n::text_with(id, [("error", error.to_string().into())]))
}

/// The answer at `path` is not what gasho-hub answers there.
fn odd_answer(path: &str) -> Error {
    other(i18n::text_with("app-hub-odd-answer", [("path", path.into())]))
}

/// gasho-hub answered at `path` with `status`.
fn returned(path: &str, status: u16) -> Error {
    other(i18n::text_with(
        "app-hub-status",
        [("path", path.into()), ("status", i18n::plain(status))],
    ))
}

/// An agent that hands every status back, so that 401 and gasho-hub's `{"error"}` can be read.
pub fn agent() -> Agent {
    Agent::new(Times {
        connect: Duration::from_secs(5),
        response: None,
        read: None,
        total: Some(Duration::from_secs(15)),
    })
}

/// An agent for streaming file downloads: keeps connect/header timeouts without cutting off slow body transfers at 15s,
/// but gives up one that stands still.
pub fn download_agent() -> Agent {
    Agent::new(Times {
        connect: Duration::from_secs(10),
        response: Some(Duration::from_secs(30)),
        read: Some(Duration::from_secs(30)),
        total: None,
    })
}

/// What the app's own updates (crates/core/src/self_update.rs) read of its releases. It is no gasho-hub: nothing of the device's is
/// sent, and it is here so that what speaks HTTP stays in one place.
#[cfg(not(target_family = "wasm"))]
pub struct Releases {
    agent: ureq::Agent,
}

#[cfg(not(target_family = "wasm"))]
impl Releases {
    /// With `https_only`, a redirect to anything but HTTPS is refused too.
    pub fn new(https_only: bool) -> Self {
        let config = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .https_only(https_only)
            .timeout_connect(Some(Duration::from_secs(10)))
            .timeout_recv_response(Some(Duration::from_secs(30)))
            // A download that stands still ends some day, and can be tried again.
            .timeout_recv_body(Some(Duration::from_secs(30 * 60)));
        Self {
            agent: config.build().into(),
        }
    }

    fn get(&self, url: &str) -> Result<ureq::Body, Error> {
        let response = self
            .agent
            .get(url)
            .call()
            .map_err(|e| failed("app-update-unreachable", e))?;
        match response.status().as_u16() {
            200 => Ok(response.into_body()),
            status => Err(other(i18n::text_with(
                "app-update-status",
                [("status", i18n::plain(status))],
            ))),
        }
    }

    /// The text at `url`, of a mebibyte at most.
    pub fn text(&self, url: &str) -> Result<String, Error> {
        self.get(url)?
            .with_config()
            .limit(1 << 20)
            .read_to_string()
            .map_err(|e| failed("app-update-answer-unread", e))
    }

    /// Gives `sink` what is at `url` as it comes, until it says no.
    pub fn read(&self, url: &str, sink: &mut dyn FnMut(&[u8]) -> bool) -> Result<(), Error> {
        let mut body = self.get(url)?;
        let mut reader = body.as_reader();
        let mut bytes = vec![0; 64 * 1024];
        loop {
            match reader.read(&mut bytes) {
                Ok(0) => return Ok(()),
                Ok(n) if sink(&bytes[..n]) => {}
                Ok(_) => return Ok(()),
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => return Err(failed("app-update-cut", e)),
            }
        }
    }
}

/// `url` without a trailing `/`, once it is checked to be `http://` or `https://` with a host.
pub fn normalize_url(url: &str) -> Result<String, Error> {
    let url = url.trim().trim_end_matches('/');
    let rest = url.strip_prefix("http://").or_else(|| url.strip_prefix("https://"));
    match rest {
        Some(rest) if !rest.is_empty() && !rest.contains(char::is_whitespace) => Ok(url.to_owned()),
        _ => Err(other(i18n::text_with("app-hub-url", [("url", url.into())]))),
    }
}

/// gasho-hub's `/ws/client` for its base URL `server`: `ws://` for `http://`, `wss://` for `https://`.
pub fn ws_url(server: &str) -> Result<String, Error> {
    let server = server.trim();
    let server = server.split(['?', '#']).next().unwrap_or_default();
    let url = normalize_url(server)?;
    match url.strip_prefix("https://") {
        Some(rest) => Ok(format!("wss://{rest}/ws/client")),
        None => Ok(format!("ws://{}/ws/client", &url["http://".len()..])),
    }
}

/// Where the answers of a server may lead from its URL.
#[derive(Clone, Copy)]
enum Lead {
    /// Where [`stays_near`] lets a registration go by itself: the rule gasho-daemon has too.
    Near,
    /// Anywhere: a person gives the URL, and a code to register with.
    Anywhere,
}

impl Lead {
    async fn get(self, agent: &Agent, url: &str) -> Result<Response, SendError> {
        match self {
            Self::Near => get_near(agent, url, None).await,
            Self::Anywhere => agent.get(url).call().await,
        }
    }
}

/// Whether a registration at `from` may go on to `to` by itself: on the same host, whatever the port, and from http to
/// https but not back, with no user's name in the URL.
fn stays_near(from: &Url, to: &Url) -> bool {
    let secure = match to.scheme() {
        "https" => true,
        "http" => from.scheme() == "http",
        _ => false,
    };
    secure && to.host().is_some() && to.host() == from.host() && to.username().is_empty() && to.password().is_none()
}

/// GETs `url`, following the redirects that [`stays_near`] lets: the answer that has another is handed back as it is.
/// As when the agent follows them, `cookie` goes to `url` only, and the agent's time is for them all.
async fn get_near(agent: &Agent, url: &str, mut cookie: Option<String>) -> Result<Response, SendError> {
    let start = Instant::now();
    let time = agent.total_time();
    let mut url = url.to_owned();
    for _ in 0..=MAX_REDIRECTS {
        let mut request = agent.get(&url);
        if let Some(cookie) = cookie.take() {
            request = request.header("cookie", cookie);
        }
        let left = time.map(|time| time.saturating_sub(start.elapsed()));
        let response = request.one_step(left).call().await?;
        match redirected(&url, &response) {
            Some(next) => url = next.into(),
            None => return Ok(response),
        }
    }
    Err(SendError::too_many_redirects())
}

/// Where `response`, the answer of `url`, redirects to, if [`stays_near`] lets it.
fn redirected(url: &str, response: &Response) -> Option<Url> {
    if !is_redirection(response.status()) {
        return None;
    }
    let location = response.header("location")?;
    let from = Url::parse(url).ok()?;
    from.join(location).ok().filter(|to| stays_near(&from, to))
}

fn is_redirection(status: u16) -> bool {
    (300..400).contains(&status)
}

/// The gasho-hub to use for the registration at `url`:`url` itself, or the one its `/.well-known/gasho-hub` names, if
/// [`stays_near`] lets the registration go there. It asks the well-known once only, so that two gasho-webs naming each
/// other do not send it round. A gasho-hub whose protocol this app cannot use is used all the same, as gasho-web does:
/// the connection tells the mismatch ([`crate::ws::Event::Protocol`]).
pub async fn resolve(agent: &Agent, url: &str) -> Result<String, Error> {
    resolve_by(agent, url, Lead::Near).await
}

/// [`resolve`] to register with the gasho-hub `url` leads to, wherever it is.
pub async fn resolve_to_pair(agent: &Agent, url: &str) -> Result<String, Error> {
    resolve_by(agent, url, Lead::Anywhere).await
}

async fn resolve_by(agent: &Agent, url: &str, lead: Lead) -> Result<String, Error> {
    let url = normalize_url(url)?;
    let first = match check_health_by(agent, &url, lead).await {
        Ok(()) | Err(Error::Protocol(_)) => return Ok(url),
        Err(why) => why,
    };
    let hub = well_known(agent, &url, lead).await.map_err(|e| match e {
        Error::Unreachable => e,
        e => other(i18n::text_with(
            "app-hub-not-there",
            [
                ("url", url.as_str().into()),
                ("why", first.to_string().into()),
                ("then", e.to_string().into()),
            ],
        )),
    })?;
    match check_health_by(agent, &hub, lead).await {
        Ok(()) | Err(Error::Protocol(_)) => Ok(hub),
        Err(Error::Unreachable) => Err(Error::Unreachable),
        Err(why) => Err(other(i18n::text_with(
            "app-hub-not-where-told",
            [
                ("url", url.as_str().into()),
                ("hub", hub.as_str().into()),
                ("why", why.to_string().into()),
            ],
        ))),
    }
}

pub(crate) async fn check_health(agent: &Agent, url: &str) -> Result<(), Error> {
    check_health_by(agent, url, Lead::Anywhere).await
}

async fn check_health_by(agent: &Agent, url: &str, lead: Lead) -> Result<(), Error> {
    let mut response = lead
        .get(agent, &format!("{url}/api/health"))
        .await
        .map_err(|_| Error::Unreachable)?;
    let status = response.status();
    if status != 200 {
        return Err(returned("/api/health", status));
    }
    let body = read_body(&mut response).await.map_err(Error::Other)?;
    let health: Health = serde_json::from_str(&body).map_err(|_| odd_answer("/api/health"))?;
    if !health.ok {
        return Err(other(i18n::text_with(
            "app-hub-not-ok",
            [("path", "/api/health".into())],
        )));
    }
    if health.protocol < *PROTOCOLS.start() {
        return Err(Error::Protocol(ProtocolMismatch::HubTooOld(health.protocol)));
    }
    if health.protocol > *PROTOCOLS.end() {
        return Err(Error::Protocol(ProtocolMismatch::HubTooNew(health.protocol)));
    }
    Ok(())
}

/// Whether the gasho-hub at `url` allows no connection from this device's network: it answers all that an address asks
/// which its `GASHO_ALLOW_NETS` does not have with 403 and "forbidden", not in JSON.
pub async fn shuts_out(agent: &Agent, url: &str) -> bool {
    let Ok(url) = normalize_url(url) else { return false };
    let Ok(mut response) = agent.get(format!("{url}/api/health")).call().await else {
        return false;
    };
    response.status() == 403
        && read_body(&mut response)
            .await
            .is_ok_and(|body| body.trim() == "forbidden")
}

async fn well_known(agent: &Agent, url: &str, lead: Lead) -> Result<String, Error> {
    let mut response = lead
        .get(agent, &format!("{url}{WELL_KNOWN_PATH}"))
        .await
        .map_err(|_| Error::Unreachable)?;
    let status = response.status();
    if is_redirection(status) {
        return Err(other(i18n::text_with(
            "app-hub-redirect-not-followed",
            [("path", WELL_KNOWN_PATH.into())],
        )));
    }
    if status != 200 {
        return Err(returned(WELL_KNOWN_PATH, status));
    }
    let body = read_body(&mut response).await.map_err(Error::Other)?;
    let known: WellKnown = serde_json::from_str(&body)
        .map_err(|_| other(i18n::text_with("app-hub-not-json", [("path", WELL_KNOWN_PATH.into())])))?;
    let no_url = || {
        other(i18n::text_with(
            "app-hub-not-url",
            [("path", WELL_KNOWN_PATH.into()), ("value", known.hub.as_str().into())],
        ))
    };
    let hub = normalize_url(&known.hub).map_err(|_| no_url())?;
    // What this app asks of it is at gasho-hub's own paths (/api/…), so only its origin is kept, as gasho-web keeps of
    // the gasho-hub its /web/config.json names.
    match lead {
        Lead::Anywhere => Ok(origin(&hub).to_owned()),
        Lead::Near => {
            let to = Url::parse(&hub).map_err(|_| no_url())?;
            let hub = to.origin().ascii_serialization();
            if Url::parse(url).is_ok_and(|from| stays_near(&from, &to)) {
                Ok(hub)
            } else {
                Err(other(i18n::text_with(
                    "app-hub-not-followed",
                    [("path", WELL_KNOWN_PATH.into()), ("hub", hub.into())],
                )))
            }
        }
    }
}

/// `url`'s scheme, host and port, without its path, query and fragment: `url` starts with http:// or https://.
fn origin(url: &str) -> &str {
    let host = url.find("://").map_or(0, |at| at + 3);
    let end = url[host..].find(['/', '?', '#']).map_or(url.len(), |at| host + at);
    &url[..end]
}

/// Pairs this device with the code shown in gasho-web, as a browser does (`kind: "browser"`, the token in a cookie).
pub async fn pair(agent: &Agent, hub: &str, name: &str, code: &str) -> Result<Device, Error> {
    let body = serde_json::json!({ "kind": "browser", "name": name, "code": code }).to_string();
    let mut response = agent
        .post(format!("{hub}/api/pair"))
        .header("content-type", "application/json")
        .send(body)
        .await
        .map_err(|_| Error::Unreachable)?;
    if response.status() != 201 {
        return Err(refusal(&mut response).await);
    }
    let (device_id, token) =
        device_cookie(response.headers("set-cookie")).ok_or_else(|| other(i18n::text("app-hub-no-cookie")))?;
    crate::runlog::hide(&token);
    let body = read_body(&mut response).await.map_err(Error::Other)?;
    let paired: PairResponse = serde_json::from_str(&body).map_err(|_| odd_answer("/api/pair"))?;
    Ok(Device {
        device_id,
        token,
        name: paired.name,
    })
}

/// Why gasho-hub did not register this device, as gasho-web's `errorText` tells it.
async fn refusal(response: &mut Response) -> Error {
    let status = response.status();
    let said = read_body(response)
        .await
        .ok()
        .and_then(|b| serde_json::from_str::<ErrorBody>(&b).ok())
        .map_or_else(|| response.reason().to_owned(), |b| b.error);
    match status {
        429 => Error::Refused(i18n::text("app-hub-refused-too-often").into()),
        _ if said.contains("code") => Error::Refused(i18n::text("app-hub-refused-code").into()),
        401 => Error::Unauthorized,
        status => Error::Refused(i18n::text_with(
            "app-hub-refused",
            [("status", i18n::plain(status)), ("why", said.into())],
        )),
    }
}

/// The `(deviceId, token)` in the `gasho_device` cookie among `Set-Cookie` headers.
pub fn device_cookie<'a>(set_cookies: impl IntoIterator<Item = &'a str>) -> Option<(String, String)> {
    set_cookies.into_iter().find_map(|header| {
        let pair = header.split(';').next()?;
        let (key, value) = pair.split_once('=')?;
        if key.trim() != DEVICE_COOKIE {
            return None;
        }
        let (id, token) = value.trim().split_once('.')?;
        (!id.is_empty() && !token.is_empty()).then(|| (id.to_owned(), token.to_owned()))
    })
}

/// The `Cookie` header that stands for `device`.
pub fn cookie(device: &Device) -> String {
    format!("{DEVICE_COOKIE}={}.{}", device.device_id, device.token)
}

/// The device `device`'s token stands for, or [`Error::Unauthorized`] once gasho-hub no longer knows it. Another host
/// it redirects to does not answer for it ([`stays_near`]).
pub async fn me(agent: &Agent, hub: &str, device: &Device) -> Result<Me, Error> {
    let mut response = get_near(agent, &format!("{hub}/api/me"), Some(cookie(device)))
        .await
        .map_err(|_| Error::Unreachable)?;
    if response.status() != 200 {
        return Err(status_error(&mut response).await);
    }
    let body = read_body(&mut response).await.map_err(Error::Other)?;
    serde_json::from_str(&body).map_err(|_| odd_answer("/api/me"))
}

/// Revokes `device`'s token at gasho-hub.
pub async fn logout(agent: &Agent, hub: &str, device: &Device) -> Result<(), Error> {
    let mut response = agent
        .post(format!("{hub}/api/logout"))
        .header("content-type", "application/json")
        .header("cookie", cookie(device))
        .send("{}")
        .await
        .map_err(|_| Error::Unreachable)?;
    if response.status() != 200 {
        return Err(status_error(&mut response).await);
    }
    Ok(())
}

pub async fn list_devices(agent: &Agent, server: &str, device: &Device) -> Result<Vec<DeviceInfo>, Error> {
    let mut response = device_response(
        agent
            .get(format!("{server}/api/devices"))
            .header("cookie", cookie(device))
            .call()
            .await,
        200,
    )
    .await?;
    let body = read_body(&mut response).await.map_err(Error::Other)?;
    serde_json::from_str(&body).map_err(|_| odd_answer("/api/devices"))
}

pub async fn create_pairing_code(agent: &Agent, server: &str, device: &Device) -> Result<PairingCode, Error> {
    let mut response = device_response(
        agent
            .post(format!("{server}/api/pairing-codes"))
            .header("content-type", "application/json")
            .header("cookie", cookie(device))
            .send("{}")
            .await,
        201,
    )
    .await?;
    let body = read_body(&mut response).await.map_err(Error::Other)?;
    serde_json::from_str(&body).map_err(|_| odd_answer("/api/pairing-codes"))
}

pub async fn rename_device(agent: &Agent, server: &str, device: &Device, id: &str, name: &str) -> Result<(), Error> {
    let url = format!("{server}/api/devices/{}", encode_uri_component(id));
    device_response(
        agent
            .patch(url)
            .header("content-type", "application/json")
            .header("cookie", cookie(device))
            .send(serde_json::json!({ "name": name }).to_string())
            .await,
        200,
    )
    .await?;
    Ok(())
}

pub async fn revoke_device(agent: &Agent, server: &str, device: &Device, id: &str) -> Result<(), Error> {
    let url = format!("{server}/api/devices/{}", encode_uri_component(id));
    // gasho-hub requires application/json for DELETE as well.
    device_response(
        agent
            .delete(url)
            .header("content-type", "application/json")
            .header("cookie", cookie(device))
            .send("{}")
            .await,
        200,
    )
    .await?;
    Ok(())
}

async fn device_response(response: Result<Response, SendError>, expected: u16) -> Result<Response, Error> {
    let mut response = response.map_err(|_| Error::Unreachable)?;
    let status = response.status();
    if status != expected {
        return Err(match status_error(&mut response).await {
            Error::Other(message) if status == 404 => Error::NotFound(message),
            error => error,
        });
    }
    Ok(response)
}

/// The most of an image [`fetch_media`] reads: gasho-hub sends a whole file, of any size.
pub const MAX_MEDIA_BYTES: usize = 10 * 1024 * 1024;

/// A file Claude sent in a session, as gasho-hub's `/media/` answers it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Media {
    /// The media type of `Content-Type`, in lower case, without its parameters.
    pub mime: String,
    pub bytes: Vec<u8>,
}

/// `text` as JavaScript's `encodeURIComponent` leaves it for gasho-hub to decode: each UTF-8 byte but `A-Z a-z 0-9 - _
/// . ~` as `%XX`.
pub fn encode_uri_component(text: &str) -> String {
    let mut encoded = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

/// Where gasho-hub hands out the file at `path` on `machine` that `session_id` sent, to a device's cookie.
fn media_url(server: &str, machine: &str, session_id: &str, path: &str) -> String {
    format!(
        "{server}/media/{}/{}?path={}",
        encode_uri_component(machine),
        encode_uri_component(session_id),
        encode_uri_component(path)
    )
}

/// [`media_url`] for the file to keep, not to show.
pub fn download_url(server: &str, machine: &str, session_id: &str, path: &str) -> String {
    format!("{}&download=1", media_url(server, machine, session_id, path))
}

/// The file at `path` on `machine` that `session_id` sent, read through gasho-hub with `device`'s token.
pub async fn fetch_media(
    agent: &Agent,
    server: &str,
    device: &Device,
    machine: &str,
    session_id: &str,
    path: &str,
) -> Result<Media, Error> {
    fetch_media_with_limit(agent, server, device, machine, session_id, path, MAX_MEDIA_BYTES).await
}

/// [`fetch_media`], refused once the file is larger than `max_bytes`.
pub async fn fetch_media_with_limit(
    agent: &Agent,
    server: &str,
    device: &Device,
    machine: &str,
    session_id: &str,
    path: &str,
    max_bytes: usize,
) -> Result<Media, Error> {
    let stop = Arc::default();
    fetch_media_until(agent, server, device, machine, session_id, path, max_bytes, &stop).await
}

/// Why a file did not come whole from gasho-hub, or at all: it closes the connection as well when the file changed since
/// it began to read it, as a log that is written on does.
fn cut_off(why: impl fmt::Display) -> String {
    let why = why.to_string();
    if why == connection_cut() {
        i18n::text("app-hub-file-cut-or-changed").into()
    } else {
        why
    }
}

/// `e`, for which gasho-hub did not begin to answer with a file: the text `id` of it, when it had taken the request.
fn unanswered(e: SendError, id: &str) -> Error {
    if e.to_string() == connection_cut() {
        failed(id, cut_off(e))
    } else {
        Error::Unreachable
    }
}

/// The size of the file at `path` on `machine` that `session_id` may show, which gasho-hub tells without reading it.
pub async fn media_size(
    agent: &Agent,
    server: &str,
    device: &Device,
    machine: &str,
    session_id: &str,
    path: &str,
) -> Result<u64, Error> {
    let url = media_url(server, machine, session_id, path);
    let response = agent
        .head(url)
        .header("cookie", cookie(device))
        .call()
        .await
        .map_err(|_| Error::Unreachable)?;
    // An answer to HEAD has no body to say why.
    match response.status() {
        200 => content_length(&response).ok_or_else(|| other(i18n::text("app-hub-file-size-unknown"))),
        401 => Err(Error::Unauthorized),
        403 => Err(Error::Refused(i18n::text("app-hub-file-refused").into())),
        404 => Err(other(i18n::text("app-hub-file-gone"))),
        503 => Err(other(i18n::text("app-hub-file-offline"))),
        504 => Err(other(i18n::text("app-hub-file-no-answer"))),
        status => Err(other(i18n::text_with(
            "app-hub-file-unread",
            [("status", i18n::plain(status))],
        ))),
    }
}

/// [`fetch_media_with_limit`], given up with an error once `stop` is set: gasho-hub, whose connection is closed then,
/// reads no more of the file.
#[allow(clippy::too_many_arguments)]
pub async fn fetch_media_until(
    agent: &Agent,
    server: &str,
    device: &Device,
    machine: &str,
    session_id: &str,
    path: &str,
    max_bytes: usize,
    stop: &Arc<AtomicBool>,
) -> Result<Media, Error> {
    let url = media_url(server, machine, session_id, path);
    fetch_picture(agent, url, device, max_bytes, stop).await
}

/// A picture the host of plugins gave a tree of `plugin` (`plugin_host::asset_of`), by its SHA-256 on `machine`: read
/// through gasho-hub, which hands it to this plugin's screens, with `device`'s token.
pub async fn fetch_plugin_asset(
    agent: &Agent,
    server: &str,
    device: &Device,
    machine: &str,
    plugin: &str,
    sha256: &str,
) -> Result<Media, Error> {
    let url = format!(
        "{server}/plugin-assets/{}/{}/{sha256}",
        encode_uri_component(machine),
        encode_uri_component(plugin)
    );
    fetch_picture(agent, url, device, MAX_MEDIA_BYTES, &Arc::default()).await
}

/// The file gasho-hub hands out at `url` to `device`'s cookie, refused once it is larger than `max_bytes`, and given up
/// once `stop` is set.
async fn fetch_picture(
    agent: &Agent,
    url: String,
    device: &Device,
    max_bytes: usize,
    stop: &Arc<AtomicBool>,
) -> Result<Media, Error> {
    let request = agent
        .get(url)
        .header("cookie", cookie(device))
        .max_bytes(max_bytes as u64);
    read_media(
        &mut media_answer(request, &[200], "app-hub-file-cut").await?,
        max_bytes,
        stop,
    )
    .await
}

/// The first bytes of what [`fetch_media`] reads, `most` of them: all of a shorter file.
pub async fn fetch_media_start(
    agent: &Agent,
    server: &str,
    device: &Device,
    machine: &str,
    session_id: &str,
    path: &str,
    most: usize,
) -> Result<Vec<u8>, Error> {
    let request = agent
        .get(media_url(server, machine, session_id, path))
        .header("cookie", cookie(device))
        .header("range", format!("bytes=0-{}", most.saturating_sub(1)))
        .max_bytes(MAX_MEDIA_BYTES as u64);
    let mut response = media_answer(request, &[200, 206, 416], "app-hub-file-cut").await?;
    // An empty file has none of the bytes asked for.
    if response.status() == 416 {
        return Ok(Vec::new());
    }
    response
        .bytes_up_to(most as u64, &Arc::default())
        .await
        .map_err(|e| failed("app-hub-file-cut", cut_off(e)))
}

/// gasho-hub's answer to `request`, of a file of `/media/`: an error unless its status is one of `taken`. `failed` is
/// said when the connection is cut after gasho-hub took the request.
async fn media_answer(request: Request<'_>, taken: &[u16], failed: &str) -> Result<Response, Error> {
    let mut response = request.call().await.map_err(|e| unanswered(e, failed))?;
    let status = response.status();
    if status == 401 {
        return Err(Error::Unauthorized);
    }
    if !taken.contains(&status) {
        // gasho-hub says why in plain text.
        let why = read_body(&mut response).await.unwrap_or_default();
        let why = why.trim();
        return Err(refused("app-hub-file-unread", "app-hub-file-unread-why", status, why));
    }
    Ok(response)
}

/// `length` bytes of the file at `path` on `machine` that `session_id` may show, from its byte `from` on: a video is
/// played from the parts of it that are asked for. Given up with an error once `stop` is set.
#[allow(clippy::too_many_arguments)]
pub async fn fetch_media_range(
    agent: &Agent,
    server: &str,
    device: &Device,
    machine: &str,
    session_id: &str,
    path: &str,
    from: u64,
    length: usize,
    stop: &Arc<AtomicBool>,
) -> Result<Vec<u8>, Error> {
    if length == 0 {
        return Ok(Vec::new());
    }
    let url = media_url(server, machine, session_id, path);
    let mut response = agent
        .get(url)
        .header("cookie", cookie(device))
        .header("range", format!("bytes={from}-{}", from + length as u64 - 1))
        .max_bytes(length as u64)
        .call()
        .await
        .map_err(|e| unanswered(e, "app-hub-file-cut"))?;
    match response.status() {
        206 => {}
        401 => return Err(Error::Unauthorized),
        // The whole file, which may be of any size: the server took no notice of the range.
        200 => return Err(other(i18n::text("viewer-part-whole"))),
        status => {
            let why = read_body(&mut response).await.unwrap_or_default();
            let why = why.trim();
            return Err(refused("app-hub-file-unread", "app-hub-file-unread-why", status, why));
        }
    }
    let bytes = read_media(&mut response, length, stop).await?.bytes;
    // A file cut short since its size was asked for.
    if bytes.len() != length {
        return Err(other(i18n::text("viewer-part-changed")));
    }
    Ok(bytes)
}

/// A plugin's component (plugin API 2) gasho-hub keeps, by its SHA-256 (`PluginInfo.components`): the bytes, at most
/// `max_bytes`. The caller checks them against the SHA-256.
#[cfg(not(target_family = "wasm"))]
pub async fn fetch_component(
    agent: &Agent,
    server: &str,
    device: &Device,
    plugin: &str,
    sha256: &str,
    max_bytes: u64,
) -> Result<Vec<u8>, Error> {
    let url = format!(
        "{server}/plugins/{}/components/{}",
        encode_uri_component(plugin),
        encode_uri_component(sha256)
    );
    let mut response = agent
        .get(url)
        .header("cookie", cookie(device))
        .call()
        .await
        .map_err(|e| failed("app-hub-no-connection", e))?;
    let status = response.status();
    if status == 401 {
        return Err(Error::Unauthorized);
    }
    if status != 200 {
        let why = read_body(&mut response).await.unwrap_or_default();
        return Err(refused(
            "app-hub-component-refused",
            "app-hub-component-refused-why",
            status,
            why.trim(),
        ));
    }
    response
        .bytes_to_limit(max_bytes)
        .await
        .map_err(|e| failed("app-hub-component-failed", e))
}

/// An image on the web, at `url`, for a picture of Claude's Markdown: asked for as a
/// browser asks for it with no referrer, which gasho-web does, and with nothing of gasho-hub's.
pub async fn fetch_web_image(agent: &Agent, url: &str) -> Result<Media, Error> {
    let mut response = agent
        .get(url)
        .max_bytes(MAX_MEDIA_BYTES as u64)
        .call()
        .await
        .map_err(|e| failed("app-hub-image-failed", e))?;
    let status = response.status();
    if status != 200 {
        return Err(other(i18n::text_with(
            "app-hub-image-unread",
            [("status", i18n::plain(status))],
        )));
    }
    read_media(&mut response, MAX_MEDIA_BYTES, &Arc::default()).await
}

/// How long the body of `response` is, as its server says.
fn content_length(response: &Response) -> Option<u64> {
    response.header("content-length").and_then(|v| v.trim().parse().ok())
}

/// The body of `response`, of the type it says, refused once it is larger than `max_bytes`, and given up once `stop` is
/// set.
async fn read_media(response: &mut Response, max_bytes: usize, stop: &Arc<AtomicBool>) -> Result<Media, Error> {
    if content_length(response).is_some_and(|l| l > max_bytes as u64) {
        return Err(Error::TooLarge(max_bytes));
    }
    let mime = response
        .header("content-type")
        .and_then(|v| v.split(';').next())
        .map(|v| v.trim().to_ascii_lowercase())
        .unwrap_or_default();
    let bytes = response
        .bytes_up_to(max_bytes as u64 + 1, stop)
        .await
        .map_err(|e| failed("app-hub-file-cut", cut_off(e)))?;
    if bytes.len() > max_bytes {
        return Err(Error::TooLarge(max_bytes));
    }
    Ok(Media { mime, bytes })
}

/// Downloads the file at `path` on `machine` that `session_id` sent, through gasho-hub's `/media/` with `device`'s
/// token and `download=1`, staging into a sibling temporary file and atomically replacing `dest` once complete.
#[cfg(not(target_family = "wasm"))]
pub async fn download_media(
    agent: &Agent,
    server: &str,
    device: &Device,
    machine: &str,
    session_id: &str,
    path: &str,
    dest: &Path,
) -> Result<u64, Error> {
    let url = download_url(server, machine, session_id, path);
    let mut response = agent
        .get(url)
        .header("cookie", cookie(device))
        .call()
        .await
        .map_err(|e| unanswered(e, "app-hub-save-cut"))?;
    let status = response.status();
    if status == 401 {
        return Err(Error::Unauthorized);
    }
    if status != 200 {
        let why = read_body(&mut response).await.unwrap_or_default();
        let why = why.trim();
        return Err(refused(
            "app-hub-download-failed",
            "app-hub-download-failed-why",
            status,
            why,
        ));
    }
    let dest = dest.to_owned();
    response
        .stream(move |body| {
            write_whole(&dest, |file| {
                io::copy(body, file)
                    .and_then(|n| file.flush().map(|()| n))
                    .map_err(|e| failed("app-hub-save-cut", cut_off(e)))
            })
        })
        .await
}

/// Has `write` write the file `dest`, which it takes the place of once complete: it is staged into a sibling temporary
/// file.
#[cfg(not(target_family = "wasm"))]
pub fn write_whole(dest: &Path, write: impl FnOnce(&mut File) -> Result<u64, Error>) -> Result<u64, Error> {
    let (mut file, tmp_path) = create_sibling_temp(dest)?;
    let written = match write(&mut file) {
        Ok(written) => written,
        Err(e) => {
            drop(file);
            let _ = std::fs::remove_file(&tmp_path);
            return Err(e);
        }
    };
    drop(file);
    if let Err(e) = std::fs::rename(&tmp_path, dest) {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(failed("app-hub-save-not-placed", e));
    }
    Ok(written)
}

/// What the name of the file a download is staged into begins with. One is left where the app ends meanwhile.
#[cfg(not(target_family = "wasm"))]
pub const STAGED: &str = ".gasho-download-";

#[cfg(not(target_family = "wasm"))]
static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

#[cfg(not(target_family = "wasm"))]
fn create_sibling_temp(dest: &Path) -> Result<(File, PathBuf), Error> {
    let parent = dest
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let pid = std::process::id();
    for _ in 0..64 {
        let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let candidate = parent.join(format!("{STAGED}{pid}-{seq}.tmp"));
        match OpenOptions::new().write(true).create_new(true).open(&candidate) {
            Ok(file) => return Ok((file, candidate)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(failed("app-hub-no-temporary-why", e)),
        }
    }
    Err(other(i18n::text("app-hub-no-temporary")))
}

/// A file refused with `status`: the text `id`, or `id_why` with what gasho-hub says of it, `why`, where it says it.
fn refused(id: &str, id_why: &str, status: u16, why: &str) -> Error {
    let status = ("status", i18n::plain(status));
    other(if why.is_empty() {
        i18n::text_with(id, [status])
    } else {
        i18n::text_with(id_why, [status, ("why", clip(why, 200).into())])
    })
}

fn clip(text: &str, max: usize) -> String {
    match text.char_indices().nth(max) {
        Some((at, _)) => format!("{}…", &text[..at]),
        None => text.to_owned(),
    }
}

async fn status_error(response: &mut Response) -> Error {
    let status = response.status();
    if status == 401 {
        return Error::Unauthorized;
    }
    match read_body(response)
        .await
        .ok()
        .and_then(|b| serde_json::from_str::<ErrorBody>(&b).ok())
    {
        Some(body) => other(i18n::text_with(
            "app-hub-status-why",
            [("status", i18n::plain(status)), ("why", body.error.into())],
        )),
        None => other(i18n::text_with(
            "app-hub-status-alone",
            [("status", i18n::plain(status))],
        )),
    }
}

async fn read_body(response: &mut Response) -> Result<String, String> {
    response
        .text()
        .await
        .map_err(|e| i18n::text_with("app-hub-answer-unread", [("error", e.into())]))
}

/// A branch's page on GitHub: each part of its name between "/" encoded, so that a "#" or a "?" in it stays in the name.
pub fn branch_url(repo_url: &str, branch: &str) -> String {
    let path: Vec<String> = branch.split('/').map(encode_uri_component).collect();
    format!("{}/tree/{}", repo_url.trim_end_matches('/'), path.join("/"))
}
