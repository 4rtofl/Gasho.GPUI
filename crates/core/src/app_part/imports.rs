// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What an app part imports from this app (world gasho:plugin/app-plugin): its own state (`app-host`), the working
//! servers and the calls of its daemon part on them (`daemons`), its hub part (`hub`), the values gasho-hub keeps for
//! it (`shared`), and the redraws of its views (`ui-host`). Neither commands nor gh: the person's machine is reached
//! only through its data-dir (WASI, gasho-wasm-host's sandbox).
//!
//! gasho-wasm-host has the bindings of worlds daemon-plugin and hub-plugin. The interfaces app-plugin shares with them
//! are theirs; `app-host`, which only app-plugin imports, is put in the linker here, by hand (the WIT's:
//! `gasho:plugin/app-host@2.2.0`). A component built for the WIT, or for an older 2.x, instantiates only if it is of
//! the WIT's shape (the tests' components, wasm-probe).

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures::channel::oneshot;
use gasho_wasm_host::bindings::hub::import::daemons;
use gasho_wasm_host::bindings::import::types::{LogLevel, MachineInfo, PluginError};
use gasho_wasm_host::bindings::import::{hub, shared, ui_host};
use gasho_wasm_host::core::{Agent, AgentModel, CallOptions, Core, Session, WorkingServer, Worktree};
use gasho_wasm_host::screens::{Later, Screen};
use gasho_wasm_host::views::Views;
use gasho_wasm_host::wasmtime::component::{Accessor, HasData, Linker, Resource};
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
    /// The view `instance` asks `actions` of the screen by itself, not as the answer to what the person did (protocol's
    /// `PluginScreenAction`, in order).
    fn ask(&self, plugin: &str, instance: &str, actions: Vec<Value>);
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
    /// Those of gasho-plugin.json: some of what it asks of a screen needs one.
    pub permissions: Mutex<Arc<[String]>>,
    pub views: Arc<Views>,
    /// What it asks of its views' screens once their handlers have answered.
    pub screens: Arc<Later>,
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

/// The version of the WIT package gasho:plugin the bindings are of. Not the plugin API's (`gasho_wasm_host::API`), which goes
/// up without it when it adds nothing for a component: 2.3 has 2.2's WIT (4rtofl/Gasho.Epic#1995).
const WIT: &str = "2.2.0";

/// The interface of `name` in package gasho:plugin, as the linker names it.
fn iface(name: &str) -> String {
    format!("gasho:plugin/{name}@{WIT}")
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
    daemons::add_to_linker::<PartState, PartData>(&mut l, get)?;
    app_host(&mut l)?;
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

impl daemons::Host for PartState {
    fn all(&mut self) -> Result<Vec<Resource<WorkingServer>>> {
        let all = self.ctx.servers.lock().unwrap().servers.clone();
        all.into_iter().map(|w| Ok(self.core.table.push(w)?)).collect()
    }

    fn sessions(&mut self) -> Result<Vec<Resource<Session>>> {
        let all = self.ctx.servers.lock().unwrap().sessions.clone();
        all.into_iter().map(|s| Ok(self.core.table.push(s)?)).collect()
    }

    fn worktrees(&mut self) -> Result<Vec<Resource<Worktree>>> {
        let all = self.ctx.servers.lock().unwrap().worktrees.clone();
        all.into_iter().map(|w| Ok(self.core.table.push(w)?)).collect()
    }
}

impl daemons::HostWorkingServer for PartState {
    fn machine(&mut self, w: Resource<WorkingServer>) -> Result<MachineInfo> {
        let w = self.core.table.get(&w)?;
        Ok(MachineInfo {
            id: w.id.clone(),
            name: w.name.clone(),
        })
    }

    fn online(&mut self, w: Resource<WorkingServer>) -> Result<bool> {
        Ok(self.core.table.get(&w)?.online)
    }

    fn plugin_version(&mut self, w: Resource<WorkingServer>) -> Result<Option<String>> {
        Ok(self.core.table.get(&w)?.plugin_version.clone())
    }

    fn agents(&mut self, w: Resource<WorkingServer>) -> Result<Vec<Resource<Agent>>> {
        let all = self.core.table.get(&w)?.agents.clone();
        all.into_iter().map(|a| Ok(self.core.table.push(a)?)).collect()
    }

    fn profiles(&mut self, w: Resource<WorkingServer>) -> Result<Vec<String>> {
        Ok(self.core.table.get(&w)?.profiles.clone())
    }

    fn drop(&mut self, w: Resource<WorkingServer>) -> Result<()> {
        self.core.table.delete(w)?;
        Ok(())
    }
}

impl daemons::HostAgent for PartState {
    fn id(&mut self, a: Resource<Agent>) -> Result<String> {
        Ok(self.core.table.get(&a)?.id.clone())
    }

    fn status(&mut self, a: Resource<Agent>) -> Result<String> {
        Ok(self.core.table.get(&a)?.status.clone())
    }

    fn can_launch(&mut self, a: Resource<Agent>) -> Result<bool> {
        Ok(self.core.table.get(&a)?.can_launch)
    }

    fn operations(&mut self, a: Resource<Agent>) -> Result<Vec<String>> {
        Ok(self.core.table.get(&a)?.operations.clone())
    }

    fn models(&mut self, a: Resource<Agent>) -> Result<Vec<Resource<AgentModel>>> {
        let all = self.core.table.get(&a)?.models.clone();
        all.into_iter().map(|m| Ok(self.core.table.push(m)?)).collect()
    }

    fn drop(&mut self, a: Resource<Agent>) -> Result<()> {
        self.core.table.delete(a)?;
        Ok(())
    }
}

impl daemons::HostAgentModel for PartState {
    fn id(&mut self, m: Resource<AgentModel>) -> Result<String> {
        Ok(self.core.table.get(&m)?.id.clone())
    }

    fn name(&mut self, m: Resource<AgentModel>) -> Result<String> {
        Ok(self.core.table.get(&m)?.name.clone())
    }

    fn efforts(&mut self, m: Resource<AgentModel>) -> Result<Vec<String>> {
        Ok(self.core.table.get(&m)?.efforts.clone())
    }

    fn default_effort(&mut self, m: Resource<AgentModel>) -> Result<Option<String>> {
        Ok(self.core.table.get(&m)?.default_effort.clone())
    }

    fn drop(&mut self, m: Resource<AgentModel>) -> Result<()> {
        self.core.table.delete(m)?;
        Ok(())
    }
}

impl daemons::HostCallOptions for PartState {
    fn new(&mut self) -> Result<Resource<CallOptions>> {
        Ok(self.core.table.push(CallOptions::default())?)
    }

    fn set_summary(&mut self, o: Resource<CallOptions>, summary: String) -> Result<()> {
        self.core.table.get_mut(&o)?.summary = Some(summary);
        Ok(())
    }

    fn set_timeout_ms(&mut self, o: Resource<CallOptions>, ms: u32) -> Result<()> {
        self.core.table.get_mut(&o)?.timeout_ms = Some(ms);
        Ok(())
    }

    fn drop(&mut self, o: Resource<CallOptions>) -> Result<()> {
        self.core.table.delete(o)?;
        Ok(())
    }
}

impl<T: Send + 'static> daemons::HostWithStore<T> for PartData {
    async fn call_with(
        accessor: &Accessor<T, Self>,
        machine: String,
        method: String,
        params: String,
        options: Resource<CallOptions>,
    ) -> Result<std::result::Result<String, PluginError>> {
        let options = accessor.with(|mut a| a.get().core.table.delete(options))?;
        Ok(call(&ctx_of(accessor), machine, method, params, options).await)
    }

    async fn call(
        accessor: &Accessor<T, Self>,
        machine: String,
        method: String,
        params: String,
    ) -> Result<std::result::Result<String, PluginError>> {
        Ok(call(&ctx_of(accessor), machine, method, params, CallOptions::default()).await)
    }
}

/// A method of the plugin's daemon part on `machine` (or of its hub part, with none), through gasho-hub with the
/// caller "app", as this app's screens call them (`plugin.request`).
pub async fn call(
    ctx: &PartCtx,
    machine: String,
    method: String,
    params: String,
    options: CallOptions,
) -> std::result::Result<String, PluginError> {
    let Ok(params) = serde_json::from_str::<Value>(&params) else {
        return Err(bad_json());
    };
    let written = || {
        ctx.writes.contains(&method).then(|| {
            i18n::text_with(
                "plugins-log-call",
                [("name", ctx.name.as_str().into()), ("method", method.as_str().into())],
            )
        })
    };
    let summary = options.summary.or_else(written);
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
    let wait = (options.timeout_ms).map_or(CALL_WAIT, |ms| Duration::from_millis(ms.into()).min(CALL_WAIT));
    match tokio::time::timeout(wait, answer).await {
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
        async move { Ok(call(&ctx, String::new(), method, params, CallOptions::default()).await) }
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

    fn screen_of(&mut self, instance: String) -> Result<Option<Resource<Screen>>> {
        if !self.ctx.views.has(&instance) {
            return Ok(None);
        }
        let permissions = self.ctx.permissions.lock().unwrap().clone();
        let screen = Screen::of_view(instance, self.ctx.screens.clone(), permissions);
        Ok(Some(self.core.table.push(screen)?))
    }
}
