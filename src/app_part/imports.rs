// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What an app part imports from this app (world gasho:plugin/app-plugin): its own state (`app-host`), the working
//! servers and the calls of its daemon part on them (`daemons`), its hub part (`hub`), the values gasho-hub keeps for
//! it (`shared`), and the redraws of its views (`ui-host`). Neither commands nor gh: the person's machine is reached
//! only through its data-dir (WASI, gasho-wasm-host's sandbox).
//!
//! gasho-wasm-host has the bindings of world daemon-plugin only. The interfaces app-plugin shares with it (types,
//! ui-types, parts, hub, shared, ui-host, and the exports lifecycle and ui) are its; `app-host` and `daemons`, which
//! only app-plugin (and hub-plugin) import, are put in the linker here, by hand, with the types of the same bindings
//! (the WIT's: `gasho:plugin/app-host@2.0.0`, `gasho:plugin/daemons@2.0.0`). A component built for the WIT
//! instantiates only if they are of the WIT's shape (the tests' component, wasm-probe).

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures::channel::oneshot;
use gasho_wasm_host::bindings::import::types::{LogLevel, MachineInfo, PluginError};
use gasho_wasm_host::bindings::import::{hub, shared, ui_host};
use gasho_wasm_host::core::{Core, Session, Worktree};
use gasho_wasm_host::wasmtime::component::{Accessor, HasData, Linker, Resource, ResourceType};
use gasho_wasm_host::wasmtime::{self, Result, StoreContextMut};
use gasho_wasm_host::wasmtime_wasi::{WasiCtxView, WasiView};
use serde_json::{Map, Value};

use crate::i18n;
use crate::state::ClientToHub;

/// How long a call of the daemon part or the hub part is waited for: a little longer than gasho-hub waits (120 s).
pub const CALL_WAIT: Duration = Duration::from_secs(130);
/// How long a shared value's saving is waited for.
const SHARED_WAIT: Duration = Duration::from_secs(10);

pub fn no_answer() -> String {
    i18n::text("plugins-call-no-answer").into()
}

pub fn not_sent() -> String {
    i18n::text("plugins-call-not-sent").into()
}

fn bad_json() -> PluginError {
    PluginError::User(i18n::text("plugins-call-bad-json").into())
}

/// A working server as the app part sees it (`daemons.working-server`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorkingServer {
    pub id: String,
    pub name: String,
    pub online: bool,
    /// The version of the plugin enabled there; none where it is not.
    pub plugin_version: Option<String>,
}

/// What the app part reads of the working servers, as this app last heard of them.
#[derive(Clone, Debug, Default)]
pub struct Servers {
    pub servers: Vec<WorkingServer>,
    /// The newest first (as the hub part is given them).
    pub sessions: Vec<Session>,
    pub worktrees: Vec<Worktree>,
}

/// What this app does for its app parts.
pub trait AppHub: Send + Sync + 'static {
    /// Sends `message` to gasho-hub; why not, when it cannot.
    fn send(&self, message: ClientToHub) -> std::result::Result<(), String>;
    /// The app part asked for its view `instance` to be drawn again.
    fn invalidate(&self, plugin: &str, instance: &str);
    /// The app part asked for its contributions to be read again.
    fn refresh(&self, plugin: &str);
    /// Where the app's log goes: a line of the plugin's (its level, its text).
    fn log(&self, plugin: &str, level: &str, line: &str);
}

/// The answers that are waited for, by the request's id: what [`super::AppParts::answer`] gives them.
#[derive(Default)]
pub struct Waiting {
    next: AtomicU64,
    calls: Mutex<std::collections::HashMap<String, oneshot::Sender<std::result::Result<Value, String>>>>,
}

impl Waiting {
    /// A request's id of the app parts', and the answer it will have.
    pub fn ask(&self) -> (String, oneshot::Receiver<std::result::Result<Value, String>>) {
        let id = format!("app-part-{}", self.next.fetch_add(1, Ordering::Relaxed) + 1);
        let (tx, rx) = oneshot::channel();
        self.calls.lock().unwrap().insert(id.clone(), tx);
        (id, rx)
    }

    pub fn forget(&self, id: &str) {
        self.calls.lock().unwrap().remove(id);
    }

    /// Gives the answer to `id`; false when it was not waited for.
    pub fn answer(&self, id: &str, outcome: std::result::Result<Value, String>) -> bool {
        match self.calls.lock().unwrap().remove(id) {
            Some(tx) => {
                let _ = tx.send(outcome);
                true
            }
            None => false,
        }
    }

    /// Every answer waited for fails with `why`: the connection to gasho-hub ended.
    pub fn fail_all(&self, why: &str) {
        for (_, tx) in self.calls.lock().unwrap().drain() {
            let _ = tx.send(Err(why.to_owned()));
        }
    }
}

/// What an app part's imports work with, the same for all its calls.
pub struct PartCtx {
    pub id: String,
    pub version: String,
    /// The plugin's name, for the operations log.
    pub name: String,
    /// The values of its settings of scope "app", defaults included.
    pub settings: Mutex<Map<String, Value>>,
    pub shared: Mutex<Map<String, Value>>,
    pub servers: Arc<Mutex<Servers>>,
    pub data_dir: PathBuf,
    /// Its methods of kind "write" (gasho-plugin.json `methods`): a call of one says what it does, for the log.
    pub writes: HashSet<String>,
    pub hub: Arc<dyn AppHub>,
    pub waiting: Arc<Waiting>,
}

/// The store's data.
pub struct PartState {
    pub core: Core,
    pub ctx: Arc<PartCtx>,
}

impl WasiView for PartState {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        self.core.wasi_view()
    }
}

/// What the generated interfaces here are given: the store's PartState.
pub struct PartData;

impl HasData for PartData {
    type Data<'a> = &'a mut PartState;
}

fn level_name(level: LogLevel) -> &'static str {
    match level {
        LogLevel::Debug => "debug",
        LogLevel::Info => "info",
        LogLevel::Warn => "warn",
        LogLevel::Error => "error",
    }
}

/// The interface of `name` in package gasho:plugin@2.0.0, as the linker names it.
fn iface(name: &str) -> String {
    format!("gasho:plugin/{name}@{}.0", gasho_wasm_host::API)
}

pub fn linker(engine: &wasmtime::Engine) -> Result<Linker<PartState>> {
    let mut l = Linker::new(engine);
    gasho_wasm_host::core::add_to_linker(&mut l, |s: &mut PartState| &mut s.core)?;
    fn get(s: &mut PartState) -> &mut PartState {
        s
    }
    shared::add_to_linker::<PartState, PartData>(&mut l, get)?;
    hub::add_to_linker::<PartState, PartData>(&mut l, get)?;
    ui_host::add_to_linker::<PartState, PartData>(&mut l, get)?;
    app_host(&mut l)?;
    daemons(&mut l)?;
    Ok(l)
}

// ---- app-host ----

fn app_host(l: &mut Linker<PartState>) -> Result<()> {
    let mut i = l.instance(&iface("app-host"))?;
    i.func_wrap("id", |s: StoreContextMut<'_, PartState>, (): ()| {
        Ok((s.data().ctx.id.clone(),))
    })?;
    i.func_wrap("version", |s: StoreContextMut<'_, PartState>, (): ()| {
        Ok((s.data().ctx.version.clone(),))
    })?;
    i.func_wrap("api", |_: StoreContextMut<'_, PartState>, (): ()| {
        Ok((gasho_wasm_host::API.to_owned(),))
    })?;
    i.func_wrap("settings", |s: StoreContextMut<'_, PartState>, (): ()| {
        Ok((Value::Object(s.data().ctx.settings.lock().unwrap().clone()).to_string(),))
    })?;
    i.func_wrap("data-dir", |s: StoreContextMut<'_, PartState>, (): ()| {
        Ok((s.data().ctx.data_dir.to_string_lossy().into_owned(),))
    })?;
    i.func_wrap(
        "log",
        |s: StoreContextMut<'_, PartState>, (level, message): (LogLevel, String)| {
            let ctx = &s.data().ctx;
            let message: String = message.chars().take(4000).collect();
            ctx.hub.log(&ctx.id, level_name(level), &message);
            Ok(())
        },
    )?;
    Ok(())
}

// ---- daemons ----

fn daemons(l: &mut Linker<PartState>) -> Result<()> {
    let mut i = l.instance(&iface("daemons"))?;
    i.resource(
        "working-server",
        ResourceType::host::<WorkingServer>(),
        |mut s: StoreContextMut<'_, PartState>, rep| {
            s.data_mut()
                .core
                .table
                .delete(Resource::<WorkingServer>::new_own(rep))?;
            Ok(())
        },
    )?;
    i.func_wrap(
        "[method]working-server.machine",
        |mut s: StoreContextMut<'_, PartState>, (w,): (Resource<WorkingServer>,)| {
            let w = s.data_mut().core.table.get(&w)?;
            Ok((MachineInfo {
                id: w.id.clone(),
                name: w.name.clone(),
            },))
        },
    )?;
    i.func_wrap(
        "[method]working-server.online",
        |mut s: StoreContextMut<'_, PartState>, (w,): (Resource<WorkingServer>,)| {
            Ok((s.data_mut().core.table.get(&w)?.online,))
        },
    )?;
    i.func_wrap(
        "[method]working-server.plugin-version",
        |mut s: StoreContextMut<'_, PartState>, (w,): (Resource<WorkingServer>,)| {
            Ok((s.data_mut().core.table.get(&w)?.plugin_version.clone(),))
        },
    )?;
    i.func_wrap("all", |mut s: StoreContextMut<'_, PartState>, (): ()| {
        let servers = s.data().ctx.servers.lock().unwrap().servers.clone();
        let table = &mut s.data_mut().core.table;
        let out = servers
            .into_iter()
            .map(|w| table.push(w))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok((out,))
    })?;
    i.func_wrap("sessions", |mut s: StoreContextMut<'_, PartState>, (): ()| {
        let sessions = s.data().ctx.servers.lock().unwrap().sessions.clone();
        let table = &mut s.data_mut().core.table;
        let out = sessions
            .into_iter()
            .map(|x| table.push(x))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok((out,))
    })?;
    i.func_wrap("worktrees", |mut s: StoreContextMut<'_, PartState>, (): ()| {
        let worktrees = s.data().ctx.servers.lock().unwrap().worktrees.clone();
        let table = &mut s.data_mut().core.table;
        let out = worktrees
            .into_iter()
            .map(|x| table.push(x))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        Ok((out,))
    })?;
    i.func_wrap_concurrent(
        "call",
        |a: &Accessor<PartState>, (machine, method, params): (String, String, String)| {
            let ctx = a.with(|mut x| x.data_mut().ctx.clone());
            Box::pin(async move { Ok((call(&ctx, machine, method, params).await,)) })
        },
    )?;
    Ok(())
}

/// A method of the plugin's daemon part on `machine` (or of its hub part, with none), through gasho-hub with the
/// caller "app", as this app's screens call them (`plugin.request`).
pub async fn call(
    ctx: &PartCtx,
    machine: String,
    method: String,
    params: String,
) -> std::result::Result<String, PluginError> {
    let Ok(params) = serde_json::from_str::<Value>(&params) else {
        return Err(bad_json());
    };
    let summary = (ctx.writes.contains(&method)).then(|| {
        i18n::text_with(
            "plugins-log-call",
            [("name", ctx.name.as_str().into()), ("method", method.as_str().into())],
        )
    });
    let (request_id, answer) = ctx.waiting.ask();
    let sent = ctx.hub.send(ClientToHub::PluginRequest {
        request_id: request_id.clone(),
        plugin: ctx.id.clone(),
        machine,
        session_id: None,
        method,
        params: Some(params),
        summary,
    });
    if let Err(why) = sent {
        ctx.waiting.forget(&request_id);
        return Err(PluginError::User(if why.is_empty() { not_sent() } else { why }));
    }
    match tokio::time::timeout(CALL_WAIT, answer).await {
        Ok(Ok(Ok(v))) => Ok(v.to_string()),
        Ok(Ok(Err(why))) => Err(PluginError::User(why)),
        Ok(Err(_)) => Err(PluginError::User(no_answer())),
        Err(_) => {
            ctx.waiting.forget(&request_id);
            Err(PluginError::User(no_answer()))
        }
    }
}

fn ctx_of<T>(accessor: &Accessor<T, PartData>) -> Arc<PartCtx> {
    accessor.with(|mut a| a.get().ctx.clone())
}

// ---- hub ----

impl hub::Host for PartState {}

impl<T: Send + 'static> hub::HostWithStore<T> for PartData {
    fn call(
        accessor: &Accessor<T, Self>,
        method: String,
        params: String,
    ) -> impl Future<Output = Result<std::result::Result<String, PluginError>>> + Send {
        let ctx = ctx_of(accessor);
        // With no machine, plugin.request goes to the hub part (4rtofl/Gasho.Epic#1176).
        async move { Ok(call(&ctx, String::new(), method, params).await) }
    }
}

// ---- shared ----

impl shared::Host for PartState {}

impl<T: Send + 'static> shared::HostWithStore<T> for PartData {
    fn get(
        accessor: &Accessor<T, Self>,
        key: String,
    ) -> impl Future<Output = Result<std::result::Result<Option<String>, PluginError>>> + Send {
        let ctx = ctx_of(accessor);
        async move { Ok(Ok(ctx.shared.lock().unwrap().get(&key).map(Value::to_string))) }
    }

    fn set(
        accessor: &Accessor<T, Self>,
        key: String,
        value: String,
    ) -> impl Future<Output = Result<std::result::Result<(), PluginError>>> + Send {
        let ctx = ctx_of(accessor);
        async move {
            let Ok(value) = serde_json::from_str::<Value>(&value) else {
                return Ok(Err(bad_json()));
            };
            let (request_id, answer) = ctx.waiting.ask();
            let sent = ctx.hub.send(ClientToHub::PluginShared {
                request_id: request_id.clone(),
                plugin: ctx.id.clone(),
                key: key.clone(),
                value: value.clone(),
            });
            if sent.is_err() {
                ctx.waiting.forget(&request_id);
                return Ok(Err(PluginError::User(not_sent())));
            }
            let r = match tokio::time::timeout(SHARED_WAIT, answer).await {
                Ok(Ok(Ok(_))) => {
                    ctx.shared.lock().unwrap().insert(key, value);
                    Ok(())
                }
                Ok(Ok(Err(why))) => Err(PluginError::User(why)),
                _ => {
                    ctx.waiting.forget(&request_id);
                    Err(PluginError::User(no_answer()))
                }
            };
            Ok(r)
        }
    }
}

// ---- ui-host ----

impl ui_host::Host for PartState {
    fn invalidate(&mut self, instance: String) -> Result<()> {
        self.ctx.hub.invalidate(&self.ctx.id, &instance);
        Ok(())
    }

    fn refresh(&mut self) -> Result<()> {
        self.ctx.hub.refresh(&self.ctx.id);
        Ok(())
    }
}
