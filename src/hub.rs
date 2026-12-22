// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! HTTP requests to gasho-hub, including pairing, device management and fetching session media.

use std::fmt;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use serde::Deserialize;

use crate::config::Device;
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
    /// gasho-hub did not register this device: its URL is right, and what it says is of the code or the name.
    Refused(String),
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
            Error::Refused(message) | Error::Other(message) => f.write_str(message),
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
pub fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_connect(Some(Duration::from_secs(5)))
        .timeout_global(Some(Duration::from_secs(15)))
        .build()
        .into()
}

/// An agent for streaming file downloads: keeps connect/header timeouts without cutting off slow body transfers at 15s.
pub fn download_agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .http_status_as_error(false)
        .timeout_connect(Some(Duration::from_secs(10)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .timeout_global(None)
        .build()
        .into()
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

/// The gasho-hub to use for `url`:`url` itself, or the one its `/.well-known/gasho-hub` names. It asks the well-known
/// once only, so that two gasho-webs naming each other do not send it round. A gasho-hub whose protocol this app cannot
/// use is used all the same, as gasho-web does: the connection tells the mismatch ([`crate::ws::Event::Protocol`]).
pub fn resolve(agent: &ureq::Agent, url: &str) -> Result<String, Error> {
    let url = normalize_url(url)?;
    let first = match check_health(agent, &url) {
        Ok(()) | Err(Error::Protocol(_)) => return Ok(url),
        Err(why) => why,
    };
    let hub = well_known(agent, &url).map_err(|e| match e {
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
    match check_health(agent, &hub) {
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

pub(crate) fn check_health(agent: &ureq::Agent, url: &str) -> Result<(), Error> {
    let mut response = agent
        .get(format!("{url}/api/health"))
        .call()
        .map_err(|_| Error::Unreachable)?;
    let status = response.status().as_u16();
    if status != 200 {
        return Err(returned("/api/health", status));
    }
    let body = read_body(&mut response).map_err(Error::Other)?;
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

fn well_known(agent: &ureq::Agent, url: &str) -> Result<String, Error> {
    let mut response = agent
        .get(format!("{url}{WELL_KNOWN_PATH}"))
        .call()
        .map_err(|_| Error::Unreachable)?;
    let status = response.status().as_u16();
    if status != 200 {
        return Err(returned(WELL_KNOWN_PATH, status));
    }
    let body = read_body(&mut response).map_err(Error::Other)?;
    let known: WellKnown = serde_json::from_str(&body)
        .map_err(|_| other(i18n::text_with("app-hub-not-json", [("path", WELL_KNOWN_PATH.into())])))?;
    let hub = normalize_url(&known.hub).map_err(|_| {
        other(i18n::text_with(
            "app-hub-not-url",
            [("path", WELL_KNOWN_PATH.into()), ("value", known.hub.as_str().into())],
        ))
    })?;
    // What this app asks of it is at gasho-hub's own paths (/api/…), so only its origin is kept, as gasho-web keeps of
    // the gasho-hub its /web/config.json names.
    Ok(origin(&hub).to_owned())
}

/// `url`'s scheme, host and port, without its path, query and fragment: `url` starts with http:// or https://.
fn origin(url: &str) -> &str {
    let host = url.find("://").map_or(0, |at| at + 3);
    let end = url[host..].find(['/', '?', '#']).map_or(url.len(), |at| host + at);
    &url[..end]
}

/// Pairs this device with the code shown in gasho-web, as a browser does (`kind: "browser"`, the token in a cookie).
pub fn pair(agent: &ureq::Agent, hub: &str, name: &str, code: &str) -> Result<Device, Error> {
    let body = serde_json::json!({ "kind": "browser", "name": name, "code": code }).to_string();
    let mut response = agent
        .post(format!("{hub}/api/pair"))
        .header("content-type", "application/json")
        .send(body)
        .map_err(|_| Error::Unreachable)?;
    if response.status().as_u16() != 201 {
        return Err(refusal(&mut response));
    }
    let (device_id, token) = device_cookie(
        response
            .headers()
            .get_all("set-cookie")
            .iter()
            .filter_map(|v| v.to_str().ok()),
    )
    .ok_or_else(|| other(i18n::text("app-hub-no-cookie")))?;
    let body = read_body(&mut response).map_err(Error::Other)?;
    let paired: PairResponse = serde_json::from_str(&body).map_err(|_| odd_answer("/api/pair"))?;
    Ok(Device {
        device_id,
        token,
        name: paired.name,
    })
}

/// Why gasho-hub did not register this device, as gasho-web's `errorText` tells it.
fn refusal(response: &mut ureq::http::Response<ureq::Body>) -> Error {
    let status = response.status();
    let said = read_body(response)
        .ok()
        .and_then(|b| serde_json::from_str::<ErrorBody>(&b).ok())
        .map_or_else(|| status.canonical_reason().unwrap_or_default().to_owned(), |b| b.error);
    match status.as_u16() {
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

/// The device `device`'s token stands for, or [`Error::Unauthorized`] once gasho-hub no longer knows it.
pub fn me(agent: &ureq::Agent, hub: &str, device: &Device) -> Result<Me, Error> {
    let mut response = agent
        .get(format!("{hub}/api/me"))
        .header("cookie", cookie(device))
        .call()
        .map_err(|_| Error::Unreachable)?;
    if response.status().as_u16() != 200 {
        return Err(status_error(&mut response));
    }
    let body = read_body(&mut response).map_err(Error::Other)?;
    serde_json::from_str(&body).map_err(|_| odd_answer("/api/me"))
}

/// Revokes `device`'s token at gasho-hub.
pub fn logout(agent: &ureq::Agent, hub: &str, device: &Device) -> Result<(), Error> {
    let mut response = agent
        .post(format!("{hub}/api/logout"))
        .header("content-type", "application/json")
        .header("cookie", cookie(device))
        .send("{}")
        .map_err(|_| Error::Unreachable)?;
    if response.status().as_u16() != 200 {
        return Err(status_error(&mut response));
    }
    Ok(())
}

pub fn list_devices(agent: &ureq::Agent, server: &str, device: &Device) -> Result<Vec<DeviceInfo>, Error> {
    let mut response = device_response(
        agent
            .get(format!("{server}/api/devices"))
            .header("cookie", cookie(device))
            .call(),
        200,
    )?;
    let body = read_body(&mut response).map_err(Error::Other)?;
    serde_json::from_str(&body).map_err(|_| odd_answer("/api/devices"))
}

pub fn create_pairing_code(agent: &ureq::Agent, server: &str, device: &Device) -> Result<PairingCode, Error> {
    let mut response = device_response(
        agent
            .post(format!("{server}/api/pairing-codes"))
            .header("content-type", "application/json")
            .header("cookie", cookie(device))
            .send("{}"),
        201,
    )?;
    let body = read_body(&mut response).map_err(Error::Other)?;
    serde_json::from_str(&body).map_err(|_| odd_answer("/api/pairing-codes"))
}

pub fn rename_device(agent: &ureq::Agent, server: &str, device: &Device, id: &str, name: &str) -> Result<(), Error> {
    let url = format!("{server}/api/devices/{}", encode_uri_component(id));
    device_response(
        agent
            .patch(url)
            .header("content-type", "application/json")
            .header("cookie", cookie(device))
            .send(serde_json::json!({ "name": name }).to_string()),
        200,
    )?;
    Ok(())
}

pub fn revoke_device(agent: &ureq::Agent, server: &str, device: &Device, id: &str) -> Result<(), Error> {
    let url = format!("{server}/api/devices/{}", encode_uri_component(id));
    // gasho-hub requires application/json for DELETE as well.
    device_response(
        agent
            .delete(url)
            .header("content-type", "application/json")
            .header("cookie", cookie(device))
            .force_send_body()
            .send("{}"),
        200,
    )?;
    Ok(())
}

fn device_response(
    response: Result<ureq::http::Response<ureq::Body>, ureq::Error>,
    expected: u16,
) -> Result<ureq::http::Response<ureq::Body>, Error> {
    let mut response = response.map_err(|_| Error::Unreachable)?;
    if response.status().as_u16() != expected {
        return Err(status_error(&mut response));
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

/// The file at `path` on `machine` that `session_id` sent, read through gasho-hub with `device`'s token.
pub fn fetch_media(
    agent: &ureq::Agent,
    server: &str,
    device: &Device,
    machine: &str,
    session_id: &str,
    path: &str,
) -> Result<Media, Error> {
    fetch_media_with_limit(agent, server, device, machine, session_id, path, MAX_MEDIA_BYTES)
}

/// [`fetch_media`], refused once the file is larger than `max_bytes`.
pub fn fetch_media_with_limit(
    agent: &ureq::Agent,
    server: &str,
    device: &Device,
    machine: &str,
    session_id: &str,
    path: &str,
    max_bytes: usize,
) -> Result<Media, Error> {
    let url = format!(
        "{server}/media/{}/{}?path={}",
        encode_uri_component(machine),
        encode_uri_component(session_id),
        encode_uri_component(path)
    );
    let mut response = agent
        .get(url)
        .header("cookie", cookie(device))
        .call()
        .map_err(|_| Error::Unreachable)?;
    let status = response.status().as_u16();
    if status == 401 {
        return Err(Error::Unauthorized);
    }
    if status != 200 {
        // gasho-hub says why in plain text.
        let why = read_body(&mut response).unwrap_or_default();
        let why = why.trim();
        return Err(refused("app-hub-file-unread", "app-hub-file-unread-why", status, why));
    }
    read_media(&mut response, max_bytes)
}

/// An image on the web, at `url`, for a picture of Claude's Markdown: asked for as a
/// browser asks for it with no referrer, which gasho-web does, and with nothing of gasho-hub's.
pub fn fetch_web_image(agent: &ureq::Agent, url: &str) -> Result<Media, Error> {
    let mut response = agent.get(url).call().map_err(|e| failed("app-hub-image-failed", e))?;
    let status = response.status().as_u16();
    if status != 200 {
        return Err(other(i18n::text_with(
            "app-hub-image-unread",
            [("status", i18n::plain(status))],
        )));
    }
    read_media(&mut response, MAX_MEDIA_BYTES)
}

/// The body of `response`, of the type it says, refused once it is larger than `max_bytes`.
fn read_media(response: &mut ureq::http::Response<ureq::Body>, max_bytes: usize) -> Result<Media, Error> {
    let too_large = || {
        let limit = max_bytes / (1024 * 1024);
        other(i18n::text_with(
            "app-hub-file-too-large",
            [("limit", i18n::plain(limit))],
        ))
    };
    let length = response
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.trim().parse::<u64>().ok());
    if length.is_some_and(|l| l > max_bytes as u64) {
        return Err(too_large());
    }
    let mime = response
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(';').next())
        .map(|v| v.trim().to_ascii_lowercase())
        .unwrap_or_default();
    let mut bytes = Vec::new();
    response
        .body_mut()
        .as_reader()
        .take(max_bytes as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| failed("app-hub-file-cut", e))?;
    if bytes.len() > max_bytes {
        return Err(too_large());
    }
    Ok(Media { mime, bytes })
}

/// Downloads the file at `path` on `machine` that `session_id` sent, through gasho-hub's `/media/` with `device`'s
/// token and `download=1`, staging into a sibling temporary file and atomically replacing `dest` once complete.
pub fn download_media(
    agent: &ureq::Agent,
    server: &str,
    device: &Device,
    machine: &str,
    session_id: &str,
    path: &str,
    dest: &Path,
) -> Result<u64, Error> {
    let url = format!(
        "{server}/media/{}/{}?path={}&download=1",
        encode_uri_component(machine),
        encode_uri_component(session_id),
        encode_uri_component(path)
    );
    let mut response = agent
        .get(url)
        .header("cookie", cookie(device))
        .call()
        .map_err(|_| Error::Unreachable)?;
    let status = response.status().as_u16();
    if status == 401 {
        return Err(Error::Unauthorized);
    }
    if status != 200 {
        let why = read_body(&mut response).unwrap_or_default();
        let why = why.trim();
        return Err(refused(
            "app-hub-download-failed",
            "app-hub-download-failed-why",
            status,
            why,
        ));
    }
    let (mut file, tmp_path) = create_sibling_temp(dest)?;
    let mut reader = response.body_mut().as_reader();
    let written = match io::copy(&mut reader, &mut file).and_then(|n| file.flush().map(|()| n)) {
        Ok(written) => written,
        Err(e) => {
            drop(file);
            let _ = std::fs::remove_file(&tmp_path);
            return Err(failed("app-hub-save-cut", e));
        }
    };
    drop(file);
    if let Err(e) = std::fs::rename(&tmp_path, dest) {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(failed("app-hub-save-not-placed", e));
    }
    Ok(written)
}

static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

fn create_sibling_temp(dest: &Path) -> Result<(File, PathBuf), Error> {
    let parent = dest
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let pid = std::process::id();
    for _ in 0..64 {
        let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let candidate = parent.join(format!(".gasho-download-{pid}-{seq}.tmp"));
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

fn status_error(response: &mut ureq::http::Response<ureq::Body>) -> Error {
    let status = response.status().as_u16();
    if status == 401 {
        return Error::Unauthorized;
    }
    match read_body(response)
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

fn read_body(response: &mut ureq::http::Response<ureq::Body>) -> Result<String, String> {
    response
        .body_mut()
        .read_to_string()
        .map_err(|e| i18n::text_with("app-hub-answer-unread", [("error", e.to_string().into())]))
}

/// A branch's page on GitHub: each part of its name between "/" encoded, so that a "#" or a "?" in it stays in the name.
pub fn branch_url(repo_url: &str, branch: &str) -> String {
    let path: Vec<String> = branch.split('/').map(encode_uri_component).collect();
    format!("{}/tree/{}", repo_url.trim_end_matches('/'), path.join("/"))
}
