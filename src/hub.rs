//! What the app is to read from gasho-hub before it opens `/ws/client`, written by hand until 4rtofl/Gasho.Hub#1 makes the
//! protocol's types (4rtofl/Gasho.GPUI#2), and the requests that read it.

use std::fmt;
use std::time::Duration;

use serde::Deserialize;

use crate::config::Device;

/// Asked of the URL a person gave (gasho-web, 7740) when it does not answer as gasho-hub.
pub const WELL_KNOWN_PATH: &str = "/.well-known/gasho-hub";

/// The `protocol` numbers of `/api/health` this app can use. gasho-hub raises it when a change breaks a screen built for
/// the one before (4rtofl/Gasho.Epic#4).
pub const PROTOCOLS: std::ops::RangeInclusive<u32> = 1..=1;

/// The cookie gasho-hub knows a browser device by: `<deviceId>.<token>`.
pub const DEVICE_COOKIE: &str = "gasho_device";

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

/// gasho-hub's `/api/me`: the device the token belongs to.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Me {
    pub id: String,
    pub name: String,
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
    Protocol(u32),
    Other(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Unauthorized => f.write_str("保存済みの認証が無効です。再ペアリングしてください"),
            Error::Protocol(p) => write!(
                f,
                "gasho-hub の protocol {p} にはこのアプリは対応していません（対応: {}〜{}）。アプリか gasho-hub を更新してください",
                PROTOCOLS.start(),
                PROTOCOLS.end()
            ),
            Error::Other(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for Error {}

fn other(message: impl Into<String>) -> Error {
    Error::Other(message.into())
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

/// `url` without a trailing `/`, once it is checked to be `http://` or `https://` with a host.
pub fn normalize_url(url: &str) -> Result<String, Error> {
    let url = url.trim().trim_end_matches('/');
    let rest = url.strip_prefix("http://").or_else(|| url.strip_prefix("https://"));
    match rest {
        Some(rest) if !rest.is_empty() && !rest.contains(char::is_whitespace) => Ok(url.to_owned()),
        _ => Err(other(format!("URL は http:// か https:// で始めてください: {url}"))),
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
/// once only, so that two gasho-webs naming each other do not send it round.
pub fn resolve(agent: &ureq::Agent, url: &str) -> Result<String, Error> {
    let url = normalize_url(url)?;
    let first = match check_health(agent, &url) {
        Ok(()) => return Ok(url),
        Err(Check::Protocol(p)) => return Err(Error::Protocol(p)),
        Err(Check::NotHub(why)) => why,
    };
    let hub =
        well_known(agent, &url).map_err(|e| other(format!("{url} は gasho-hub として答えません（{first}）。{e}")))?;
    match check_health(agent, &hub) {
        Ok(()) => Ok(hub),
        Err(Check::Protocol(p)) => Err(Error::Protocol(p)),
        Err(Check::NotHub(why)) => Err(other(format!(
            "{url} が案内した {hub} は gasho-hub として答えません（{why}）"
        ))),
    }
}

enum Check {
    Protocol(u32),
    NotHub(String),
}

fn check_health(agent: &ureq::Agent, url: &str) -> Result<(), Check> {
    let mut response = agent
        .get(format!("{url}/api/health"))
        .call()
        .map_err(|e| Check::NotHub(format!("つながりません: {e}")))?;
    let status = response.status().as_u16();
    if status != 200 {
        return Err(Check::NotHub(format!("/api/health が {status} を返しました")));
    }
    let body = read_body(&mut response).map_err(Check::NotHub)?;
    let health: Health = serde_json::from_str(&body)
        .map_err(|_| Check::NotHub("/api/health の答えが gasho-hub の形ではありません".into()))?;
    if !health.ok {
        return Err(Check::NotHub("/api/health が ok: false を返しました".into()));
    }
    if !PROTOCOLS.contains(&health.protocol) {
        return Err(Check::Protocol(health.protocol));
    }
    Ok(())
}

fn well_known(agent: &ureq::Agent, url: &str) -> Result<String, Error> {
    let mut response = agent
        .get(format!("{url}{WELL_KNOWN_PATH}"))
        .call()
        .map_err(|e| other(format!("{WELL_KNOWN_PATH} を読めません: {e}")))?;
    let status = response.status().as_u16();
    if status != 200 {
        return Err(other(format!("{WELL_KNOWN_PATH} が {status} を返しました")));
    }
    let body = read_body(&mut response).map_err(Error::Other)?;
    let known: WellKnown = serde_json::from_str(&body)
        .map_err(|_| other(format!("{WELL_KNOWN_PATH} の答えが JSON の {{\"hub\"}} ではありません")))?;
    normalize_url(&known.hub)
        .map_err(|_| other(format!("{WELL_KNOWN_PATH} の hub が URL ではありません: {}", known.hub)))
}

/// Pairs this device with the code shown in gasho-web, as a browser does (`kind: "browser"`, the token in a cookie).
pub fn pair(agent: &ureq::Agent, hub: &str, name: &str, code: &str) -> Result<Device, Error> {
    let body = serde_json::json!({ "kind": "browser", "name": name, "code": code }).to_string();
    let mut response = agent
        .post(format!("{hub}/api/pair"))
        .header("content-type", "application/json")
        .send(body)
        .map_err(|e| other(format!("gasho-hub につながりません: {e}")))?;
    if response.status().as_u16() != 201 {
        return Err(status_error(&mut response));
    }
    let (device_id, token) = device_cookie(
        response
            .headers()
            .get_all("set-cookie")
            .iter()
            .filter_map(|v| v.to_str().ok()),
    )
    .ok_or_else(|| other("gasho-hub の答えに gasho_device の Cookie がありません"))?;
    let body = read_body(&mut response).map_err(Error::Other)?;
    let paired: PairResponse =
        serde_json::from_str(&body).map_err(|_| other("/api/pair の答えが gasho-hub の形ではありません"))?;
    Ok(Device {
        device_id,
        token,
        name: paired.name,
    })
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
        .map_err(|e| other(format!("gasho-hub につながりません: {e}")))?;
    if response.status().as_u16() != 200 {
        return Err(status_error(&mut response));
    }
    let body = read_body(&mut response).map_err(Error::Other)?;
    serde_json::from_str(&body).map_err(|_| other("/api/me の答えが gasho-hub の形ではありません"))
}

/// Revokes `device`'s token at gasho-hub.
pub fn logout(agent: &ureq::Agent, hub: &str, device: &Device) -> Result<(), Error> {
    let mut response = agent
        .post(format!("{hub}/api/logout"))
        .header("content-type", "application/json")
        .header("cookie", cookie(device))
        .send("{}")
        .map_err(|e| other(format!("gasho-hub につながりません: {e}")))?;
    if response.status().as_u16() != 200 {
        return Err(status_error(&mut response));
    }
    Ok(())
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
        Some(body) => other(format!("gasho-hub が {status} を返しました: {}", body.error)),
        None => other(format!("gasho-hub が {status} を返しました")),
    }
}

fn read_body(response: &mut ureq::http::Response<ureq::Body>) -> Result<String, String> {
    response
        .body_mut()
        .read_to_string()
        .map_err(|e| format!("答えを読めません: {e}"))
}
