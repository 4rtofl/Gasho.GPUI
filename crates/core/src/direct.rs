// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! gasho-daemon's direct way (4rtofl/Gasho.Epic#2164): a Unix socket, or on Windows a named pipe, it speaks to the screens
//! on as gasho-hub does, open where it was asked to and its machine is not registered with a Gasho server. Gasho Canary's
//! alone.
//!
//! An app with no registration looks for one ([`unregistered`]). A way found has a server's URL of its own
//! (`http://<number>.gasho-direct.invalid`), which names no host anywhere and is never kept: what asks a server by its
//! URL, over HTTP ([`agent`]) or `/ws/client` ([`open`]), comes to the socket by it. Registered from here ([`pair`]),
//! the machine is registered together with the app, and its gasho-daemon hands over to the Gasho server what was set.

use std::fmt;
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use polling::{Event, Events, Poller};
use serde::Deserialize;
use ureq::Timeout;
use ureq::http::Uri;
use ureq::unversioned::resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver};
use ureq::unversioned::transport::{
    Buffers, ConnectionDetails, Connector, DefaultConnector, LazyBuffers, NextTimeout, Transport,
};

use crate::config::{self, Config, Device};
use crate::http::Times;
use crate::hub::{self, Agent, Error, Me};
use crate::i18n;
use crate::session::{self, Connected};
use crate::ws::polled::Polled;

#[cfg_attr(unix, path = "direct/unix.rs")]
#[cfg_attr(windows, path = "direct/windows.rs")]
mod local;

pub(crate) use local::{HOME_VAR, connect};
use local::{Stream, is_ours};

/// gasho-daemon's socket, in its folder of state: on Windows, the file that names its pipe.
const SOCKET: &str = "direct.sock";
/// Names gasho-daemon's file of its registration, in the folder of its state.
const DAEMON_CONFIG_VAR: &str = "GASHO_DAEMON_CONFIG";
/// What the names of the ways end with: `.invalid` is no host's (RFC 6761).
const NAME: &str = ".gasho-direct.invalid";
/// The code gasho-daemon closes its way with once a Gasho server has taken what it kept; the reason is its URL.
const CLOSE_HANDED_OVER: u16 = 4010;
/// The server the settings are kept with until the app is registered: gasho-hub's own port on this machine, as the
/// field to register with starts.
const NO_SERVER_YET: &str = "http://localhost:7742";
/// How long a registration may take: gasho-daemon registers itself and hands over what it kept before it answers.
const REGISTERS_WITHIN: Duration = Duration::from_secs(90);

/// A way this run of the app has found.
struct Way {
    socket: PathBuf,
    /// The Gasho server it was handed over to.
    moved: Option<String>,
}

/// Those found, which their URLs number.
static WAYS: Mutex<Vec<Way>> = Mutex::new(Vec::new());

fn ways() -> MutexGuard<'static, Vec<Way>> {
    WAYS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The URL of the way at `socket`.
fn url_of(socket: &Path) -> String {
    let mut ways = ways();
    let number = ways.iter().position(|way| way.socket == socket).unwrap_or_else(|| {
        ways.push(Way {
            socket: socket.to_owned(),
            moved: None,
        });
        ways.len() - 1
    });
    ways[number].moved = None;
    format!("http://{number}{NAME}")
}

/// What `take` makes of the way `host` names, if it names one found.
fn way<T>(host: &str, take: impl FnOnce(&mut Way) -> T) -> Option<T> {
    let number: usize = host.strip_suffix(NAME)?.parse().ok()?;
    ways().get_mut(number).map(take)
}

fn socket_of(uri: &Uri) -> Option<PathBuf> {
    way(uri.host()?, |way| way.socket.clone())
}

fn host_of(server: &str) -> &str {
    server.strip_prefix("http://").unwrap_or_default()
}

/// Whether `server`, a URL the app is signed in at, is a direct way.
pub fn is_direct(server: &str) -> bool {
    way(host_of(server), |_| ()).is_some()
}

/// The Gasho server gasho-daemon handed the way `server` over to, once it has closed it for that.
pub fn moved_to(server: &str) -> Option<String> {
    way(host_of(server), |way| way.moved.clone())?
}

/// Takes a close of `/ws/client` of `uri`: whether it tells that the way was handed over, and so is no more.
pub(crate) fn moved(uri: &Uri, code: Option<u16>, reason: &str) -> bool {
    if code != Some(CLOSE_HANDED_OVER) {
        return false;
    }
    let to = hub::normalize_url(reason).ok();
    (uri.host()).and_then(|host| way(host, |way| way.moved = to)).is_some()
}

/// The direct way to sign in on, for an app with no registration in the settings at `config`: none where gasho-daemon
/// opened none. The settings are written if there are none yet, to keep what is set from here on.
pub(crate) async fn unregistered(agent: &Agent, config: &Path) -> Result<Option<Connected>, Error> {
    let Some(server) = find(agent, config).await else {
        return Ok(None);
    };
    if config::load(config).map_err(session::file_error)?.is_none() {
        let fresh: Config = serde_json::from_value(serde_json::json!({ "server": NO_SERVER_YET }))
            .map_err(|e| session::file_error(e.into()))?;
        config::store(config, &fresh).await.map_err(session::file_error)?;
    }
    // gasho-daemon asks no one who they are: only its own user comes to its socket.
    let name = "direct".to_owned();
    Ok(Some(Connected {
        server,
        me: Me {
            id: name.clone(),
            name: name.clone(),
        },
        device: Device {
            device_id: name.clone(),
            token: String::new(),
            name,
        },
    }))
}

/// The URL of the way open to the app whose settings are at `config`.
async fn find(agent: &Agent, config: &Path) -> Option<String> {
    for socket in sockets(config, |name| std::env::var_os(name).filter(|value| !value.is_empty())) {
        if !is_ours(&socket) {
            continue;
        }
        let server = url_of(&socket);
        if answers(agent, &server).await {
            return Some(server);
        }
    }
    None
}

/// Where gasho-daemon's socket may be: beside the app's settings, which on Linux are in the folder of gasho-daemon's
/// state, and in that folder itself, unless the settings are others than the machine's (a test's).
fn sockets(config: &Path, var: impl Fn(&str) -> Option<std::ffi::OsString>) -> Vec<PathBuf> {
    let mut sockets = vec![config.with_file_name(SOCKET)];
    if config::path().is_ok_and(|own| own == config) {
        let state = match var(DAEMON_CONFIG_VAR) {
            Some(file) => Some(PathBuf::from(file)),
            None => var(HOME_VAR).map(|home| Path::new(&home).join(".config").join("gasho").join("daemon.json")),
        };
        sockets.extend(state.map(|file| file.with_file_name(SOCKET)));
    }
    sockets.dedup();
    sockets
}

/// Whether gasho-daemon answers on the way `server`.
async fn answers(agent: &Agent, server: &str) -> bool {
    #[derive(Deserialize)]
    struct Health {
        ok: bool,
        #[serde(default)]
        direct: bool,
    }
    let Ok(mut response) = agent.get(format!("{server}/api/health")).call().await else {
        return false;
    };
    response.status() == 200
        && (response.text().await.ok())
            .and_then(|body| serde_json::from_str::<Health>(&body).ok())
            .is_some_and(|health| health.ok && health.direct)
}

/// [`session::pair`], with this machine registered as well where its gasho-daemon is on its direct way: both are, and
/// what was set is at the Gasho server, or neither is and the way stays open.
pub async fn pair(agent: &Agent, config: &Path, url: &str, name: &str, code: &str) -> Result<Connected, Error> {
    pair_if(agent, config, url, name, code, |_| Ok(())).await
}

/// [`pair`], where `allows` is asked as [`session::pair_if`] asks it: before this machine is registered as well.
pub async fn pair_if(
    agent: &Agent,
    config: &Path,
    url: &str,
    name: &str,
    code: &str,
    allows: impl FnOnce(&str) -> Result<(), Error>,
) -> Result<Connected, Error> {
    let Some(way) = find(agent, config).await else {
        return session::pair_if(agent, config, url, name, code, allows).await;
    };
    let server = hub::resolve_to_pair(agent, url).await?;
    let device = hub::pair(agent, &server, name, code).await?;
    if let Err(why) = allows(&device.device_id) {
        hub::logout(agent, &server, &device).await.ok();
        return Err(why);
    }
    match hand_over(agent, &way, &server, &device).await {
        Ok(registered) => {
            registered.rename_in(config).await?;
            session::keep(config, server, device).await
        }
        Err(why) => {
            // Else the app would be at a Gasho server that does not know this machine.
            hub::logout(agent, &server, &device).await.ok();
            let error = ("error", why.to_string().into());
            Err(Error::Refused(i18n::text_with("app-direct-not-registered", [error])))
        }
    }
}

/// What gasho-daemon answers to a registration.
#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Registered {
    handed_over: bool,
    error: Option<String>,
    /// This machine's id at the Gasho server, and the one it had before.
    machine: Option<String>,
    machine_before: Option<String>,
}

impl Registered {
    /// The app keeps the worktrees' order and the like by the machine's id: has those at `config` under its new one.
    async fn rename_in(&self, config: &Path) -> Result<(), Error> {
        let (Some(now), Some(before)) = (&self.machine, &self.machine_before) else {
            return Ok(());
        };
        let Some(kept) = config::load(config).map_err(session::file_error)? else {
            return Ok(());
        };
        let wrong = |e: serde_json::Error| session::file_error(e.into());
        let mut json = serde_json::to_value(&kept).map_err(wrong)?;
        if before.is_empty() {
            return Ok(());
        }
        rename(&mut json, before, now);
        let renamed = serde_json::from_value(json).map_err(wrong)?;
        config::store(config, &renamed).await.map_err(session::file_error)
    }
}

/// Puts `now` for `before` in every text and key of `json`.
fn rename(json: &mut serde_json::Value, before: &str, now: &str) {
    use serde_json::Value;
    match json {
        Value::String(text) => *text = text.replace(before, now),
        Value::Array(list) => list.iter_mut().for_each(|item| rename(item, before, now)),
        Value::Object(fields) => {
            *fields = std::mem::take(fields)
                .into_iter()
                .map(|(key, mut value)| {
                    rename(&mut value, before, now);
                    (key.replace(before, now), value)
                })
                .collect();
        }
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}

/// Has the gasho-daemon of `way` register this machine with the Gasho server `server`, with a code `device` is given
/// there, and hand over what it kept.
async fn hand_over(agent: &Agent, way: &str, server: &str, device: &Device) -> Result<Registered, Error> {
    let code = hub::create_pairing_code(agent, server, device).await?.code;
    let patient = Agent::new(Times {
        connect: Duration::from_secs(5),
        response: None,
        read: None,
        total: Some(REGISTERS_WITHIN),
    });
    let mut response = patient
        .post(format!("{way}/api/direct/register"))
        .header("content-type", "application/json")
        .send(serde_json::json!({ "server": server, "code": code }).to_string())
        .await
        .map_err(|e| Error::Other(e.to_string()))?;
    let status = response.status();
    let body = response.text().await.map_err(Error::Other)?;
    let registered: Registered = serde_json::from_str(&body).unwrap_or_default();
    if registered.handed_over {
        return Ok(registered);
    }
    Err(Error::Other(
        registered.error.unwrap_or_else(|| format!("HTTP {status}")),
    ))
}

/// What sends the HTTP requests: those to a way's URL to its socket, and the others as ureq does.
pub(crate) fn agent(config: ureq::config::Config) -> ureq::Agent {
    ureq::Agent::with_parts(config, Ways::default(), Ways::default())
}

/// What `/ws/client` is opened on.
pub(crate) enum Socket {
    Tcp(TcpStream),
    Local(Stream),
}

/// The socket to the server of `uri`: a way's own, or what `tcp` connects.
pub(crate) fn open(uri: &Uri, tcp: impl FnOnce() -> io::Result<TcpStream>) -> io::Result<Socket> {
    match socket_of(uri) {
        Some(socket) => connect(&socket).map(Socket::Local),
        None => tcp().map(Socket::Tcp),
    }
}

impl Socket {
    pub fn set_nonblocking(&self, on: bool) -> io::Result<()> {
        match self {
            Self::Tcp(tcp) => tcp.set_nonblocking(on),
            Self::Local(local) => local.set_nonblocking(on),
        }
    }

    pub fn set_read_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
        match self {
            Self::Tcp(tcp) => tcp.set_read_timeout(timeout),
            Self::Local(local) => local.set_read_timeout(timeout),
        }
    }

    pub fn set_write_timeout(&self, timeout: Option<Duration>) -> io::Result<()> {
        match self {
            Self::Tcp(tcp) => tcp.set_write_timeout(timeout),
            Self::Local(local) => local.set_write_timeout(timeout),
        }
    }
}

impl Read for Socket {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self {
            Self::Tcp(tcp) => tcp.read(buf),
            Self::Local(local) => local.read(buf),
        }
    }
}

impl Write for Socket {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self {
            Self::Tcp(tcp) => tcp.write(buf),
            Self::Local(local) => local.write(buf),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self {
            Self::Tcp(tcp) => tcp.flush(),
            Self::Local(local) => local.flush(),
        }
    }
}

impl Polled for Socket {
    unsafe fn add_to(&self, poller: &Poller) -> io::Result<()> {
        // SAFETY: it is deleted before it is closed, as the caller sees to.
        unsafe {
            match self {
                Self::Tcp(tcp) => tcp.add_to(poller),
                Self::Local(local) => local.add_to(poller),
            }
        }
    }

    fn wait_in(
        &self,
        poller: &Poller,
        interest: Event,
        deadline: Option<Instant>,
        events: &mut Events,
    ) -> io::Result<()> {
        match self {
            Self::Tcp(tcp) => tcp.wait_in(poller, interest, deadline, events),
            Self::Local(local) => local.wait_in(poller, interest, deadline, events),
        }
    }

    fn delete_from(&self, poller: &Poller) -> io::Result<()> {
        match self {
            Self::Tcp(tcp) => tcp.delete_from(poller),
            Self::Local(local) => local.delete_from(poller),
        }
    }
}

/// The ways among the hosts ureq connects to, which finds and connects to the others itself.
#[derive(Debug, Default)]
struct Ways {
    connector: DefaultConnector,
    resolver: DefaultResolver,
}

impl Resolver for Ways {
    fn resolve(
        &self,
        uri: &Uri,
        config: &ureq::config::Config,
        timeout: NextTimeout,
    ) -> Result<ResolvedSocketAddrs, ureq::Error> {
        if socket_of(uri).is_none() {
            return self.resolver.resolve(uri, config, timeout);
        }
        // ureq wants one; the connector does not look at it.
        let mut none = self.empty();
        none.push(SocketAddr::from((Ipv4Addr::UNSPECIFIED, 0)));
        Ok(none)
    }
}

impl Connector for Ways {
    type Out = Box<dyn Transport>;

    fn connect(&self, details: &ConnectionDetails, chained: Option<()>) -> Result<Option<Self::Out>, ureq::Error> {
        let Some(socket) = socket_of(details.uri) else {
            return self.connector.connect(details, chained);
        };
        let config = details.config;
        Ok(Some(Box::new(LocalTransport {
            stream: connect(&socket)?,
            buffers: LazyBuffers::new(config.input_buffer_size(), config.output_buffer_size()),
        })))
    }
}

/// A connection to a way, as ureq's own over TCP.
struct LocalTransport {
    stream: Stream,
    buffers: LazyBuffers,
}

impl fmt::Debug for LocalTransport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LocalTransport").finish_non_exhaustive()
    }
}

/// `e` of what had `within` to be done: std tells of a time that is over as of a read that would wait.
fn of_time(e: io::Error, within: Timeout) -> ureq::Error {
    match e.kind() {
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut => ureq::Error::Timeout(within),
        _ => e.into(),
    }
}

/// A time set on the socket: macOS refuses it once the other end has closed, and what came before is still to be read.
fn timed(set: io::Result<()>) -> io::Result<()> {
    set.or_else(|e| match e.kind() {
        io::ErrorKind::InvalidInput => Ok(()),
        _ => Err(e),
    })
}

impl Transport for LocalTransport {
    fn buffers(&mut self) -> &mut dyn Buffers {
        &mut self.buffers
    }

    fn transmit_output(&mut self, amount: usize, timeout: NextTimeout) -> Result<(), ureq::Error> {
        let timeout = timeout.for_write();
        timed(self.stream.set_write_timeout(timeout.not_zero().map(|time| *time)))?;
        let output = &self.buffers.output()[..amount];
        // A socket has nothing to flush; a pipe has it until all is taken.
        (self.stream.write_all(output))
            .and_then(|()| self.stream.flush())
            .map_err(|e| of_time(e, timeout.reason))
    }

    fn await_input(&mut self, timeout: NextTimeout) -> Result<bool, ureq::Error> {
        let timeout = timeout.for_read();
        timed(self.stream.set_read_timeout(timeout.not_zero().map(|time| *time)))?;
        let read = loop {
            match self.stream.read(self.buffers.input_append_buf()) {
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                read => break read.map_err(|e| of_time(e, timeout.reason))?,
            }
        };
        self.buffers.input_appended(read);
        Ok(read > 0)
    }

    /// Whether it can be asked on: nothing is to be read, not even its end.
    fn is_open(&mut self) -> bool {
        if self.stream.set_nonblocking(true).is_err() {
            return false;
        }
        let waits = matches!(self.stream.read(&mut [0]), Err(e) if e.kind() == io::ErrorKind::WouldBlock);
        waits && self.stream.set_nonblocking(false).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_socket_is_looked_for_beside_settings_that_are_not_the_machine_s_alone() {
        let elsewhere = Path::new("/tmp/elsewhere/gpui-canary.json");
        let found = sockets(elsewhere, |_| panic!("the machine's folders are not asked for"));
        assert_eq!(found, [Path::new("/tmp/elsewhere/direct.sock")]);
    }

    #[test]
    fn the_machine_s_own_settings_look_in_gasho_daemon_s_folder_too() {
        let Ok(own) = config::path() else { return };
        let at = |name: &'static str, value: &'static str| {
            let found = sockets(&own, move |asked| (asked == name).then(|| value.into()));
            assert_eq!(found[0], own.with_file_name(SOCKET));
            found.last().cloned().unwrap()
        };
        assert_eq!(at(HOME_VAR, "/h"), Path::new("/h/.config/gasho/direct.sock"));
        assert_eq!(at(DAEMON_CONFIG_VAR, "/s/daemon.json"), Path::new("/s/direct.sock"));
    }

    #[test]
    fn an_id_is_renamed_in_the_texts_and_the_keys() {
        let mut json = serde_json::json!({"order": ["old//a", "other"], "tabs": {"old//a": [1, "s"]}, "n": null});
        rename(&mut json, "old", "new");
        let renamed = serde_json::json!({"order": ["new//a", "other"], "tabs": {"new//a": [1, "s"]}, "n": null});
        assert_eq!(json, renamed);
    }
}
