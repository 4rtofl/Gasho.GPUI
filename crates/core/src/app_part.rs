// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The app parts of plugins of plugin API 2 (4rtofl/Gasho.Epic#1177): WebAssembly components of world
//! gasho:plugin/app-plugin (`app.wasm`), run in this app with wasmtime (gasho-wasm-host, the host gasho-daemon runs the
//! daemon parts with), in Gasho Canary (the trial feature wasm-plugins). gasho-hub names a plugin's component by its
//! SHA-256 (`PluginInfo.components`); this app gets it once (GET /plugins/<id>/components/<sha256>, with its cookie),
//! checks it, keeps it with its compiled code for the version of wasmtime (gasho-wasm-host's cache), and runs each in
//! a store of its own on a thread of its own: 512 MB at most, its code stopped by the epoch when it runs too long, its
//! WASI only its data-dir, no environment, no network (gasho-wasm-host's watch and sandbox). A part that traps (past a
//! limit, or a bug of its own) ends with why, which its views show; the app goes on, and the part starts again when a
//! view of it is opened again, when the plugin comes in another version, and, once a minute at most, when what
//! gasho-hub tells of the plugins and the working servers changes.
//!
//! What the app part asks of the working servers goes through gasho-hub, as this app's screens ask (imports.rs): its
//! daemon part's methods (`daemons.call`) and its hub part's (`hub.call`) as `plugin.request`, with the caller "app".

mod imports;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use futures::StreamExt as _;
use futures::channel::{mpsc, oneshot};
use futures::future::BoxFuture;
use futures::stream::FuturesUnordered;
use gasho_wasm_host::bindings::export::lifecycle;
use gasho_wasm_host::bindings::import::types::PluginError;
use gasho_wasm_host::cache::{self, ComponentCache};
use gasho_wasm_host::core::{Agent, AgentModel, AppInfo, Core, Session, ViewContext, WorkingServer, Worktree};
use gasho_wasm_host::engine::HostEngine;
use gasho_wasm_host::errors::Why;
use gasho_wasm_host::screens::{Later, Screen};
use gasho_wasm_host::views::{self, Drawn, Event, Ui};
use gasho_wasm_host::wasmtime::component::{Accessor, Linker};
use gasho_wasm_host::wasmtime::{self, Store};
use gasho_wasm_host::watch::{HANDLE_LIMIT, RENDER_LIMIT, Watch};
use serde_json::{Map, Value};

pub use imports::{AppHub, CALL_WAIT, Servers, no_answer, not_sent};
use imports::{PartCtx, PartState, Waiting};

use crate::i18n;
use crate::plugin::{PartKind, PluginInfo};
use crate::plugin_host::Now;
use crate::plugin_views::{ViewFor, ViewOpen, app_settings};
use crate::state::{CLAUDE, HubToClient, MachineInfo, SessionProfile, SessionStatus};
use crate::trial::OTHER_AGENTS;

/// The most a component may be, in bytes (as gasho-daemon takes).
pub const MAX_COMPONENT: u64 = 64 << 20;
/// How long `stop` may take.
const STOP: Duration = Duration::from_secs(5);
/// How long the screen waits for a render, and for a handler: a little longer than the part may run at a time
/// (watch.rs), so that its own cut answers first. A part that waits without end (and does not run) is not waited for
/// longer: its view says so.
pub const RENDER_WAIT: Duration = Duration::from_secs(10);
pub const EVENT_WAIT: Duration = Duration::from_secs(70);

/// Why nothing more comes of a part.
pub fn stopped() -> String {
    i18n::text("plugins-part-stopped").into()
}

/// Gets a component from gasho-hub, blocking: (plugin, sha256) -> its bytes, or why not.
pub type Fetch = Arc<dyn Fn(&str, &str) -> Result<Vec<u8>, String> + Send + Sync>;

pub struct AppPartOptions {
    /// Where the components and their compiled code are kept.
    pub cache_dir: PathBuf,
    /// Where each part keeps its own files: a folder per plugin.
    pub data_dir: PathBuf,
    pub fetch: Fetch,
    pub hub: Arc<dyn AppHub>,
}

/// The component of a plugin's app part, as gasho-hub names it: (sha256, size).
pub fn app_component(info: &PluginInfo) -> Option<(&str, u64)> {
    info.components
        .iter()
        .find(|c| c.part == PartKind::App)
        .map(|c| (c.sha256.as_str(), c.size))
}

/// Why this app does not run `info`'s app part; none when it does: it has one (`wasm.app` and gasho-hub's component of
/// part "app"), for a plugin API 2 this app serves, and the plugin is enabled.
pub fn why_not_run(info: &PluginInfo) -> Option<String> {
    let Some(wasm) = &info.manifest.wasm else {
        return Some(i18n::text("plugins-part-none").into());
    };
    if wasm.app.is_none() || app_component(info).is_none() {
        return Some(i18n::text("plugins-part-none").into());
    }
    if !gasho_wasm_host::serves(&wasm.api) {
        return Some(i18n::text_with(
            "plugins-part-newer-api",
            [
                ("api", gasho_wasm_host::API.into()),
                ("wanted", wasm.api.as_str().into()),
            ],
        ));
    }
    if !info.enabled {
        return Some(i18n::text_with("plugins-part-disabled", [("name", info.name().into())]));
    }
    None
}

/// What the app parts read of the working servers, from what gasho-hub told this app: each server, whether it is
/// connected and the version of `info` enabled there; the sessions, the newest first; the worktrees of the sessions and
/// of the repositories registered (as the sidebar lists them).
pub fn servers_of(machines: &[MachineInfo], info: Option<&PluginInfo>) -> Servers {
    let version = info.map(|i| i.manifest.version.clone()).filter(|v| !v.is_empty());
    let servers = machines
        .iter()
        .map(|m| WorkingServer {
            id: m.id.clone(),
            name: m.name.clone(),
            online: m.connected,
            agents: agents_of(m),
            profiles: (m.profiles.iter()).filter_map(profile_name).collect(),
            plugin_version: info
                .filter(|i| i.enabled && i.daemon.contains_key(&m.id))
                .and(version.clone()),
        })
        .collect();
    let mut sessions: Vec<(f64, Session)> = machines
        .iter()
        .flat_map(|m| {
            m.sessions.iter().map(|s| {
                let at = s.last_activity_at.or(s.started_at).unwrap_or(0.);
                (
                    at,
                    Session {
                        id: s.session_id.clone(),
                        machine: m.id.clone(),
                        agent: s.agent.clone().unwrap_or_else(|| "claude".into()),
                        cwd: s.cwd.clone(),
                        name: s.name.clone().filter(|n| !n.is_empty()),
                        managed: s.managed,
                        profile: s.profile.as_ref().and_then(profile_name),
                        status: match s.status {
                            SessionStatus::Idle => "idle",
                            SessionStatus::Busy => "busy",
                            SessionStatus::Waiting => "waiting",
                            SessionStatus::Unknown => "unknown",
                        }
                        .into(),
                        github: s.github.as_ref().map(|g| (g.owner.clone(), g.name.clone())),
                        branch: s.git_branch.clone(),
                        repos: s
                            .repos
                            .iter()
                            .map(|r| {
                                (
                                    r.path.clone(),
                                    format!("{}/{}", s.cwd.trim_end_matches('/'), r.path),
                                    r.github.as_ref().map(|g| (g.owner.clone(), g.name.clone())),
                                    r.branch.clone(),
                                )
                            })
                            .collect(),
                        title: s.title.clone().filter(|t| !t.is_empty()),
                        started_at: s.started_at.map(|at| at as u64),
                        last_activity_at: s.last_activity_at.map(|at| at as u64),
                        pending_inputs: s.pending_inputs,
                        background: s.background.len() as u32,
                        awaiting: s.awaiting.as_ref().map(|a| a.waits_for.clone()),
                        previous_ids: s.previous_session_ids.clone(),
                        model: s.model.clone(),
                    },
                )
            })
        })
        .collect();
    sessions.sort_by(|a, b| b.0.total_cmp(&a.0));
    let worktrees = crate::worktree::worktrees(machines)
        .into_iter()
        .map(|w| Worktree {
            machine: w.machine_id.clone(),
            path: w.path.clone(),
            branch: w.branch.clone(),
            repo: w.repo_folder.clone(),
            github: None,
            sessions: w.sessions.iter().map(|s| s.session_id.clone()).collect(),
        })
        .collect();
    Servers {
        servers,
        sessions: sessions.into_iter().map(|(_, s)| s).collect(),
        worktrees,
    }
}

/// The name of a profile; none of one this app does not know.
fn profile_name(profile: &SessionProfile) -> Option<String> {
    match profile {
        SessionProfile::Chat => Some("chat".into()),
        SessionProfile::Unknown => None,
    }
}

/// The agents of a working server, as gasho-hub tells the hub parts of them (its `hubAgentsOf`). Claude Code's models
/// are told apart from the others', and the effort levels of those its default account offers.
fn agents_of(m: &MachineInfo) -> Vec<Agent> {
    let claude_models = || {
        let efforts = |id: &str| {
            let model = (m.model_catalog.iter().flatten()).find(|model| model.value == id)?;
            model.effort_levels.clone()
        };
        (m.models.iter())
            .filter(|model| model.id != "default")
            .map(|model| AgentModel {
                id: model.id.clone(),
                name: model.name.clone(),
                efforts: efforts(&model.id).unwrap_or_default(),
                default_effort: None,
            })
            .collect()
    };
    ([CLAUDE].into_iter().chain(OTHER_AGENTS))
        .filter_map(|id| {
            let agent = m.agents.get(id)?;
            let models: Vec<AgentModel> = (agent.models.iter())
                .map(|model| AgentModel {
                    id: model.id.clone(),
                    name: model.name.clone(),
                    efforts: model.efforts.clone(),
                    default_effort: model.default_effort.clone(),
                })
                .collect();
            Some(Agent {
                id: id.to_owned(),
                status: agent.status.clone(),
                can_launch: agent.can_launch,
                operations: agent.operations.clone().unwrap_or_default(),
                models: if id == CLAUDE && models.is_empty() {
                    claude_models()
                } else {
                    models
                },
            })
        })
        .collect()
}

/// How a plugin's app part stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PartStatus {
    /// Being got, compiled or started.
    Starting,
    Running,
    /// It did not start, or it ended: why.
    Failed(String),
}

type Reply<T> = oneshot::Sender<Result<T, String>>;

/// What is asked of a part's store.
enum Req {
    Render {
        instance: String,
        view: Box<ViewContext>,
        reply: Reply<Drawn>,
    },
    Event {
        instance: String,
        event: Value,
        reply: Reply<Vec<Value>>,
    },
    Close {
        instance: String,
    },
    Changed {
        what: String,
        key: Option<String>,
    },
    Stop {
        done: oneshot::Sender<()>,
    },
}

impl Req {
    /// Answers it with `why`: the part does not run.
    fn fail(self, why: &str) {
        match self {
            Req::Render { reply, .. } => {
                let _ = reply.send(Err(why.to_owned()));
            }
            Req::Event { reply, .. } => {
                let _ = reply.send(Err(why.to_owned()));
            }
            Req::Stop { done } => {
                let _ = done.send(());
            }
            Req::Close { .. } | Req::Changed { .. } => {}
        }
    }
}

/// What a part's store took to do: [`Req`], its answer held by [`Pending`] while it is done.
enum Held {
    Render {
        instance: String,
        view: Box<ViewContext>,
        id: u64,
    },
    Event {
        instance: String,
        event: Value,
        id: u64,
    },
    Close {
        instance: String,
    },
}

/// The answers a part's store owes, held out of it: a part that traps, or a thread that panics, drops what it was
/// doing, and each of them is answered with why instead.
#[derive(Default)]
struct Pending {
    next: AtomicU64,
    renders: Mutex<HashMap<u64, Reply<Drawn>>>,
    events: Mutex<HashMap<u64, Reply<Vec<Value>>>>,
}

impl Pending {
    fn hold(&self, req: Req) -> Option<Held> {
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        match req {
            Req::Render { instance, view, reply } => {
                self.renders.lock().unwrap().insert(id, reply);
                Some(Held::Render { instance, view, id })
            }
            Req::Event { instance, event, reply } => {
                self.events.lock().unwrap().insert(id, reply);
                Some(Held::Event { instance, event, id })
            }
            Req::Close { instance } => Some(Held::Close { instance }),
            Req::Changed { .. } | Req::Stop { .. } => None,
        }
    }

    fn render(&self, id: u64, r: Result<Drawn, String>) {
        if let Some(reply) = self.renders.lock().unwrap().remove(&id) {
            let _ = reply.send(r);
        }
    }

    fn event(&self, id: u64, r: Result<Vec<Value>, String>) {
        if let Some(reply) = self.events.lock().unwrap().remove(&id) {
            let _ = reply.send(r);
        }
    }

    fn fail_all(&self, why: &str) {
        for (_, reply) in self.renders.lock().unwrap().drain() {
            let _ = reply.send(Err(why.to_owned()));
        }
        for (_, reply) in self.events.lock().unwrap().drain() {
            let _ = reply.send(Err(why.to_owned()));
        }
    }
}

/// A part, from its start.
struct Part {
    sha256: String,
    tx: mpsc::UnboundedSender<Req>,
    ctx: Arc<PartCtx>,
    status: Arc<Mutex<PartStatus>>,
}

/// The engine and the linker of the parts, made once; why not, when they cannot be.
type Built = Result<(Arc<HostEngine>, Arc<Linker<PartState>>), String>;

/// The app parts this app runs, by plugin.
pub struct AppParts {
    opts: AppPartOptions,
    engine: OnceLock<Built>,
    parts: Mutex<HashMap<String, Part>>,
    waiting: Arc<Waiting>,
    /// What the parts read of the working servers.
    servers: Arc<Mutex<Servers>>,
}

impl AppParts {
    pub fn new(opts: AppPartOptions) -> Self {
        Self {
            opts,
            engine: OnceLock::new(),
            parts: Mutex::new(HashMap::new()),
            waiting: Arc::new(Waiting::default()),
            servers: Arc::new(Mutex::new(Servers::default())),
        }
    }

    fn engine(&self) -> Built {
        self.engine
            .get_or_init(|| {
                let engine = HostEngine::new()
                    .map_err(|e| i18n::text_with("plugins-part-no-wasmtime", [("error", format!("{e:#}").into())]))?;
                let linker = imports::linker(engine.engine())
                    .map_err(|e| i18n::text_with("plugins-part-no-wasmtime", [("error", format!("{e:#}").into())]))?;
                Ok((Arc::new(engine), Arc::new(linker)))
            })
            .clone()
    }

    /// How the app part of `plugin` stands; none when it was not started.
    pub fn status(&self, plugin: &str) -> Option<PartStatus> {
        let parts = self.parts.lock().unwrap();
        parts.get(plugin).map(|p| p.status.lock().unwrap().clone())
    }

    /// Starts `info`'s app part, unless it runs (or starts) already in the same version; one of another version (or
    /// one that ended) is stopped and started again. Why it cannot, when it cannot.
    pub fn ensure(&self, info: &PluginInfo) -> Result<(), String> {
        if let Some(why) = why_not_run(info) {
            return Err(why);
        }
        let (sha, size) = app_component(info).expect("why_not_run checked it");
        let mut parts = self.parts.lock().unwrap();
        if let Some(p) = parts.get(&info.id) {
            let ended = matches!(*p.status.lock().unwrap(), PartStatus::Failed(_));
            if p.sha256 == sha && !ended {
                self.tell(p, info);
                return Ok(());
            }
        }
        if let Some(old) = parts.remove(&info.id) {
            let (done, _) = oneshot::channel();
            let _ = old.tx.unbounded_send(Req::Stop { done });
        }
        let part = self.start(info, sha, size)?;
        parts.insert(info.id.clone(), part);
        Ok(())
    }

    /// Tells a running part what changed of its plugin: its permissions, its settings, its shared values.
    fn tell(&self, p: &Part, info: &PluginInfo) {
        *p.ctx.permissions.lock().unwrap() = info.manifest.asks().into();
        let settings = app_settings(info);
        let changed_settings = {
            let mut now = p.ctx.settings.lock().unwrap();
            let changed = *now != settings;
            *now = settings;
            changed
        };
        if changed_settings {
            let _ = p.tx.unbounded_send(Req::Changed {
                what: "settings".into(),
                key: None,
            });
        }
        let keys: Vec<String> = {
            let mut now = p.ctx.shared.lock().unwrap();
            let mut keys: Vec<String> = info
                .shared
                .iter()
                .filter(|(k, v)| now.get(*k) != Some(*v))
                .map(|(k, _)| k.clone())
                .collect();
            keys.extend(now.keys().filter(|k| !info.shared.contains_key(*k)).cloned());
            *now = info.shared.clone();
            keys
        };
        for key in keys {
            let _ = p.tx.unbounded_send(Req::Changed {
                what: "shared".into(),
                key: Some(key),
            });
        }
    }

    fn start(&self, info: &PluginInfo, sha: &str, size: u64) -> Result<Part, String> {
        let (engine, linker) = self.engine()?;
        let (tx, rx) = mpsc::unbounded();
        let status = Arc::new(Mutex::new(PartStatus::Starting));
        let data_dir = self.opts.data_dir.join(&info.id);
        let writes = write_methods(info);
        let ctx = Arc::new(PartCtx {
            id: info.id.clone(),
            version: info.manifest.version.clone(),
            name: info.name().to_owned(),
            settings: Mutex::new(app_settings(info)),
            shared: Mutex::new(info.shared.clone()),
            servers: self.servers.clone(),
            data_dir: data_dir.clone(),
            permissions: Mutex::new(info.manifest.asks().into()),
            views: Arc::default(),
            screens: {
                let (hub, plugin) = (self.opts.hub.clone(), info.id.clone());
                Later::new(Arc::new(move |instance, actions| hub.ask(&plugin, &instance, actions)))
            },
            writes,
            hub: self.opts.hub.clone(),
            waiting: self.waiting.clone(),
        });
        let job = Job {
            engine,
            linker,
            cache_dir: self.opts.cache_dir.clone(),
            fetch: self.opts.fetch.clone(),
            sha: sha.to_owned(),
            size,
            data_dir,
            ctx: ctx.clone(),
            status: status.clone(),
        };
        std::thread::Builder::new()
            .name(format!("gasho-app-part-{}", info.id))
            .spawn(move || job.run(rx))
            .map_err(|e| i18n::text_with("plugins-part-no-thread", [("error", e.to_string().into())]))?;
        Ok(Part {
            sha256: sha.to_owned(),
            tx,
            ctx,
            status,
        })
    }

    fn sender(&self, plugin: &str) -> Result<mpsc::UnboundedSender<Req>, String> {
        let parts = self.parts.lock().unwrap();
        let p = parts.get(plugin).ok_or_else(stopped)?;
        if let PartStatus::Failed(why) = &*p.status.lock().unwrap() {
            return Err(why.clone());
        }
        Ok(p.tx.clone())
    }

    fn ask<T: Send + 'static>(
        &self,
        plugin: &str,
        make: impl FnOnce(Reply<T>) -> Req,
    ) -> oneshot::Receiver<Result<T, String>> {
        let (reply, answer) = oneshot::channel();
        match self.sender(plugin) {
            Ok(tx) => {
                if let Err(e) = tx.unbounded_send(make(reply)) {
                    e.into_inner().fail(&stopped());
                }
            }
            Err(why) => make(reply).fail(&why),
        }
        answer
    }

    /// The tree of the view `instance` of `plugin`'s app part, checked (gasho-wasm-host's `views`), as the JSON every
    /// part's tree comes as, with the revision of its parts: made the first time, then drawn again, once told what it
    /// shows for changed (`view.update`). The answer comes within [`RENDER_WAIT`] of
    /// the part's start.
    pub fn render(&self, plugin: &str, instance: &str, view: ViewContext) -> oneshot::Receiver<Result<Drawn, String>> {
        self.ask(plugin, |reply| Req::Render {
            instance: instance.to_owned(),
            view: Box::new(view),
            reply,
        })
    }

    /// What the person did in the view `instance` (protocol's `PluginUiEvent`): what the handler asked of the screen
    /// (protocol's `PluginScreenAction`, in order), or why it failed.
    pub fn event(&self, plugin: &str, instance: &str, event: Value) -> oneshot::Receiver<Result<Vec<Value>, String>> {
        self.ask(plugin, |reply| Req::Event {
            instance: instance.to_owned(),
            event,
            reply,
        })
    }

    /// The view `instance` is no longer shown.
    pub fn close(&self, plugin: &str, instance: &str) {
        if let Ok(tx) = self.sender(plugin) {
            let _ = tx.unbounded_send(Req::Close {
                instance: instance.to_owned(),
            });
        }
    }

    /// Tells `plugin`'s app part that `what` changed (`lifecycle.changed`): "refresh" when its daemon part or hub part
    /// called ui-host.refresh, "machines", "sessions", "worktrees".
    pub fn changed(&self, plugin: &str, what: &str) {
        if let Ok(tx) = self.sender(plugin) {
            let _ = tx.unbounded_send(Req::Changed {
                what: what.to_owned(),
                key: None,
            });
        }
    }

    /// What the working servers are now: told to every part as "machines".
    pub fn set_servers(&self, servers: Servers) {
        *self.servers.lock().unwrap() = servers;
    }

    /// The plugins whose parts run (or start).
    pub fn running(&self) -> Vec<String> {
        self.parts.lock().unwrap().keys().cloned().collect()
    }

    /// Stops the app part of `plugin`.
    pub fn stop(&self, plugin: &str) {
        if let Some(p) = self.parts.lock().unwrap().remove(plugin) {
            let (done, _) = oneshot::channel();
            let _ = p.tx.unbounded_send(Req::Stop { done });
        }
    }

    /// Stops every part (the app leaves gasho-hub).
    pub fn stop_all(&self) {
        let parts: Vec<Part> = self.parts.lock().unwrap().drain().map(|(_, p)| p).collect();
        for p in parts {
            let (done, _) = oneshot::channel();
            let _ = p.tx.unbounded_send(Req::Stop { done });
        }
        self.waiting.fail_all(&stopped());
    }

    /// Takes the answer `message` is to a call of an app part (`plugin.response`, `plugin.result` of a shared value):
    /// whether it was one.
    pub fn answer(&self, message: &HubToClient) -> bool {
        match message {
            HubToClient::PluginResponse {
                request_id,
                result,
                error,
            } => self.waiting.answer(
                request_id,
                match error {
                    Some(why) => Err(why.clone()),
                    None => Ok(result.clone().unwrap_or(Value::Null)),
                },
            ),
            HubToClient::PluginResult { request_id, result } => self.waiting.answer(
                request_id,
                if result.ok {
                    Ok(Value::Null)
                } else {
                    Err(result.error.clone().unwrap_or_default())
                },
            ),
            _ => false,
        }
    }

    /// The connection to gasho-hub ended: the calls waiting have no answer to come.
    pub fn connection_lost(&self) {
        self.waiting.fail_all(&no_answer());
    }
}

impl Drop for AppParts {
    fn drop(&mut self) {
        self.stop_all();
    }
}

/// The start of a part, on its thread.
struct Job {
    engine: Arc<HostEngine>,
    linker: Arc<Linker<PartState>>,
    cache_dir: PathBuf,
    fetch: Fetch,
    sha: String,
    size: u64,
    data_dir: PathBuf,
    ctx: Arc<PartCtx>,
    status: Arc<Mutex<PartStatus>>,
}

impl Job {
    fn run(self, mut rx: mpsc::UnboundedReceiver<Req>) {
        let pending = Pending::default();
        // A panic of the host on its thread ends the part, not the app.
        let why = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.serve(&mut rx, &pending)))
            .unwrap_or_else(|_| i18n::text("plugins-part-panicked").as_ref().into());
        log_line(&self.ctx, "warn", &format!("its app part stopped: {}", why.logged));
        let why = ended(&self.status, why.said);
        // What it was doing, what was asked meanwhile, and what is asked after, gets why.
        pending.fail_all(&why);
        rx.close();
        while let Ok(req) = rx.try_recv() {
            req.fail(&why);
        }
    }

    fn serve(&self, rx: &mut mpsc::UnboundedReceiver<Req>, pending: &Pending) -> Why {
        // Its timers, and its WASI's files and sockets (refused, but asked through tokio's IO), as gasho-daemon's.
        let rt = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
            Ok(rt) => rt,
            Err(e) => return i18n::text_with("plugins-part-no-runtime", [("error", e.to_string().into())]).into(),
        };
        let component = match self.component() {
            Ok(c) => c,
            Err(why) => return why.into(),
        };
        if let Err(e) = make_private_dir(&self.data_dir) {
            return e.into();
        }
        rt.block_on(async {
            let ctx = self.ctx.clone();
            let id = ctx.id.clone();
            let hub = ctx.hub.clone();
            let wasi = match gasho_wasm_host::sandbox::wasi(
                &self.data_dir,
                Arc::new(move |stream, line| hub.log(&id, stream, line)),
            ) {
                Ok(w) => w,
                Err(e) => return format!("{e:#}").into(),
            };
            let mut store = Store::new(
                self.engine.engine(),
                PartState {
                    core: Core::new(wasi),
                    ctx: ctx.clone(),
                },
            );
            let watch = Watch::new();
            watch.install(&mut store, |s: &mut PartState| &mut s.core.limits);
            let exceeded = store.data().core.limits.exceeded();
            let pre = match self.linker.instantiate_pre(&component) {
                Ok(p) => p,
                Err(e) => return Why::not_started(&e, false, false),
            };
            let instance = match pre.instantiate_async(&mut store).await {
                Ok(i) => i,
                Err(e) => return Why::not_started(&e, exceeded.load(Ordering::Relaxed), watch.cut()),
            };
            let guests = lifecycle::GuestIndices::new(&pre)
                .and_then(|i| i.load(&mut store, &instance))
                .and_then(|l| {
                    let ui = Ui::load(&mut store, &pre, &instance, |s| &mut s.core, ctx.views.clone())?;
                    Ok((l, ui))
                });
            let (lifecycle, ui) = match guests {
                Ok(g) => g,
                Err(e) => {
                    return i18n::text_with("plugins-component-wrong-shape", [("error", format!("{e:#}").into())])
                        .into();
                }
            };
            let serve = Serve {
                lifecycle,
                ui,
                watch: watch.clone(),
                exceeded: exceeded.clone(),
                status: self.status.clone(),
                pending,
            };
            serve.run(store, rx).await
        })
    }

    /// The component, compiled: from the cache when this version of wasmtime compiled it before, else from its bytes
    /// (kept, or got from gasho-hub), checked against its SHA-256.
    fn component(&self) -> Result<wasmtime::component::Component, String> {
        let cache = ComponentCache::new(&self.cache_dir);
        let engine = self.engine.engine();
        if !cache::is_sha256(&self.sha) {
            return Err(cache::SHA256_MISMATCH.into());
        }
        let bytes = if cache.has_compiled(engine, &self.sha) {
            Vec::new()
        } else if let Some(b) = cache.kept(&self.sha) {
            b
        } else {
            if self.size > MAX_COMPONENT {
                return Err(i18n::text_with(
                    "plugins-component-too-large",
                    [("size", i18n::plain(self.size))],
                ));
            }
            let bytes = (self.fetch)(&self.ctx.id, &self.sha)?;
            cache::verify(&bytes, &self.sha).map_err(|e| e.to_string())?;
            if let Err(e) = cache.keep(&self.sha, &bytes) {
                log_line(&self.ctx, "warn", &format!("could not keep its component: {e:#}"));
            }
            bytes
        };
        let loaded = cache.load(engine, &self.sha, &bytes).map_err(|e| match e.to_string() {
            s if s == cache::SHA256_MISMATCH => s,
            _ => i18n::text_with("plugins-component-unread", [("error", format!("{e:#}").into())]),
        })?;
        if loaded.compiled {
            log_line(&self.ctx, "info", "compiled its app part");
        }
        Ok(loaded.component)
    }
}

/// A part ended because of `why`, unless its status says why already: the reason it says from now on. It is said before
/// what the part was doing is answered, so that who gets that answer finds that the part is to start again.
fn ended(status: &Mutex<PartStatus>, why: String) -> String {
    let mut status = status.lock().unwrap();
    if let PartStatus::Failed(why) = &*status {
        return why.clone();
    }
    *status = PartStatus::Failed(why.clone());
    why
}

fn log_line(ctx: &PartCtx, level: &str, line: &str) {
    ctx.hub.log(&ctx.id, level, line);
}

fn make_private_dir(dir: &Path) -> Result<(), String> {
    let mut b = std::fs::DirBuilder::new();
    b.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt as _;
        b.mode(0o700);
    }
    b.create(dir).map_err(|e| format!("{}: {e}", dir.display()))
}

/// What the person sees of a plugin's error: an internal one is logged.
fn visible(ctx: &PartCtx, e: PluginError) -> String {
    match e {
        PluginError::User(m) => m,
        PluginError::Internal(m) => {
            log_line(ctx, "error", &m);
            i18n::text("plugins-part-failed").into()
        }
    }
}

/// A part's store, serving what is asked of it until it is stopped or traps.
struct Serve<'p> {
    lifecycle: lifecycle::Guest,
    ui: Ui<PartState>,
    watch: Watch,
    exceeded: Arc<AtomicBool>,
    status: Arc<Mutex<PartStatus>>,
    pending: &'p Pending,
}

impl Serve<'_> {
    fn why(&self, e: &wasmtime::Error) -> Why {
        Why::ended(e, self.exceeded.load(Ordering::Relaxed), self.watch.cut())
    }

    async fn run(self, mut store: Store<PartState>, rx: &mut mpsc::UnboundedReceiver<Req>) -> Why {
        let ctx = store.data().ctx.clone();
        let me = &self;
        let ctx = &ctx;
        let r = store
            .run_concurrent(
                async move |a: &Accessor<PartState>| -> Result<String, wasmtime::Error> {
                    {
                        let _g = me.watch.begin(RENDER_LIMIT);
                        match me.lifecycle.call_init(a).await? {
                            Ok(()) => {}
                            Err(e) => return Ok(visible(ctx, e)),
                        }
                    }
                    *me.status.lock().unwrap() = PartStatus::Running;
                    let mut tasks: FuturesUnordered<BoxFuture<'_, Result<(), wasmtime::Error>>> =
                        FuturesUnordered::new();
                    tasks.push(Box::pin(async move {
                        if let Err(e) = me.lifecycle.call_run(a).await? {
                            let why = visible(ctx, e);
                            log_line(ctx, "warn", &format!("run failed: {why}"));
                        }
                        Ok(())
                    }));
                    loop {
                        futures::select_biased! {
                            r = tasks.select_next_some() => r?,
                            req = rx.next() => match req {
                                None => return Ok(stopped()),
                                Some(Req::Stop { done }) => {
                                    let _g = me.watch.begin(STOP);
                                    let _ = tokio::time::timeout(STOP, me.lifecycle.call_stop(a)).await;
                                    let _ = done.send(());
                                    return Ok(stopped());
                                }
                                // What changed reaches the part before what is asked after it.
                                Some(Req::Changed { what, key }) => {
                                    let _g = me.watch.begin(RENDER_LIMIT);
                                    me.lifecycle.call_changed(a, what, key).await?;
                                }
                                Some(req) => {
                                    if let Some(held) = me.pending.hold(req) {
                                        tasks.push(Box::pin(me.handle(a, ctx, held)));
                                    }
                                }
                            },
                        }
                    }
                },
            )
            .await;
        match r {
            Ok(Ok(why)) => why.into(),
            Ok(Err(e)) | Err(e) => self.why(&e),
        }
    }

    async fn handle(&self, a: &Accessor<PartState>, ctx: &PartCtx, held: Held) -> Result<(), wasmtime::Error> {
        let pending = self.pending;
        match held {
            Held::Render { instance, view, id } => {
                let _g = self.watch.begin(RENDER_LIMIT);
                if let Err(why) = views::drawn_by(view.app.revision, self.ui.revision()) {
                    pending.render(id, Err(why));
                    return Ok(());
                }
                match self.ui.render(a, instance, *view).await {
                    Ok(tree) => pending.render(id, tree.of_view()),
                    Err(e) => {
                        pending.render(id, Err(ended(&self.status, self.why(&e).said)));
                        return Err(e);
                    }
                }
            }
            Held::Event { instance, event, id } => {
                let _g = self.watch.begin(HANDLE_LIMIT);
                let event = match Event::read(self.ui.revision(), &event) {
                    Ok(e) => e,
                    Err(why) => {
                        pending.event(id, Err(why));
                        return Ok(());
                    }
                };
                let screen = Screen::of_event(ctx.permissions.lock().unwrap().clone());
                let asked = screen.clone();
                // Its import list has no `github`: it writes to none.
                match self.ui.handle(a, &instance, event, screen, None).await {
                    Ok(Some(r)) => pending.event(id, r.map(|()| asked.taken()).map_err(|e| visible(ctx, e))),
                    Ok(None) => pending.event(id, Err(i18n::text("plugins-view-missing").into())),
                    Err(e) => {
                        pending.event(id, Err(ended(&self.status, self.why(&e).said)));
                        return Err(e);
                    }
                }
            }
            Held::Close { instance } => self.ui.close(a, &instance).await?,
        }
        Ok(())
    }
}

/// The app a view of an app part shows in: this one.
pub fn app_info(narrow: bool, settings: &Map<String, Value>) -> AppInfo {
    AppInfo {
        kind: "gpui".into(),
        revision: crate::plugin_tree::REVISION,
        narrow,
        settings: Value::Object(settings.clone()).to_string(),
        ..AppInfo::default()
    }
}

/// Puts in `view` what this app tells a plugin of itself `now`, and the keys of the fields it has a draft of, the newest
/// first.
pub fn tell(view: &mut ViewContext, now: Now, drafts: Vec<String>) {
    view.app.utc_offset = i32::try_from(now.utc_offset).unwrap_or_default();
    view.app.hidden = !now.visible;
    view.app.kept = now.kept.into_iter().collect();
    view.drafts = drafts;
}

impl ViewOpen {
    /// As the app part's view-context: the session or the worktree as the app parts read it of `machines`.
    pub fn to_context(&self, machines: &[MachineInfo]) -> ViewContext {
        let (mut session, mut worktree) = (None, None);
        match &self.view_for {
            ViewFor::Gasho | ViewFor::On { .. } => {}
            ViewFor::Session { machine, session_id } => {
                let sessions = servers_of(machines, None).sessions;
                session = (sessions.into_iter()).find(|s| &s.machine == machine && &s.id == session_id);
            }
            ViewFor::Worktree { machine, path } => {
                let worktrees = servers_of(machines, None).worktrees;
                worktree = (worktrees.into_iter()).find(|w| &w.machine == machine && &w.path == path);
            }
        }
        let pick = self.pick.as_ref();
        ViewContext {
            slot: self.slot.clone(),
            id: self.id.clone(),
            params: self.params.clone().into_iter().collect(),
            session,
            worktree,
            selected_text: pick.map(|p| p.selected.clone()),
            reply_text: pick.map(|p| p.reply.clone()),
            text_before: pick.map(|p| p.before.clone()),
            text_after: pick.map(|p| p.after.clone()),
            file_path: self.file_path.clone(),
            attachment: (self.attachment.as_ref()).map(|a| (a.name.clone(), a.url.clone(), a.media_type.clone())),
            drafts: Vec::new(),
            app: app_info(self.narrow, &self.settings),
        }
    }
}

/// Runs a component as an app part, for CI and for measuring (`gasho-gpui wasm-check <app.wasm>`): in folders of its
/// own that are removed after, draws its view "ok" in the place "answer-selection" with the text "probe" selected,
/// sends it the event "press" (as a button of key "check"), and says as JSON what it drew and what the handler asked. A part that
/// traps, or a tree that is not right, is an error. Run by the signed gasho-gpui of darwin-arm64 (the hardened
/// runtime, with the entitlement allow-jit).
pub fn check_main(file: &str) -> Result<Value, String> {
    struct NoHub;
    impl AppHub for NoHub {
        fn send(&self, _: crate::state::ClientToHub) -> Result<(), String> {
            Err("wasm-check".into())
        }
        fn invalidate(&self, _: &str, _: &str) {}
        fn refresh(&self, _: &str) {}
        fn ask(&self, _: &str, _: &str, _: Vec<Value>) {}
        fn log(&self, plugin: &str, level: &str, line: &str) {
            eprintln!("plugin {plugin} ({level}): {line}");
        }
    }
    let bytes = std::fs::read(file).map_err(|e| format!("{file}: {e}"))?;
    let sha = cache::sha256_hex(&bytes);
    let dir = std::env::temp_dir().join(format!("gasho-gpui-wasm-check-{}", std::process::id()));
    let bytes = Arc::new(bytes);
    let parts = AppParts::new(AppPartOptions {
        cache_dir: dir.join("cache"),
        data_dir: dir.join("data"),
        fetch: Arc::new(move |_, _| Ok(bytes.to_vec())),
        hub: Arc::new(NoHub),
    });
    let info: PluginInfo = serde_json::from_value(serde_json::json!({
        "id": "wasm-check", "enabled": true,
        "manifest": {"id": "wasm-check", "version": "0.0.0", "api": "1.21", "wasm": {"api": gasho_wasm_host::API, "app": "app.wasm"}},
        "components": [{"part": "app", "sha256": sha, "size": 0}],
    }))
    .map_err(|e| e.to_string())?;
    let r = (|| {
        parts.ensure(&info)?;
        let view = ViewContext {
            slot: "answer-selection".into(),
            id: "ok".into(),
            selected_text: Some("probe".into()),
            reply_text: Some("a probe".into()),
            text_before: Some("a ".into()),
            text_after: Some(String::new()),
            app: app_info(false, &Map::new()),
            ..Default::default()
        };
        let wait = |r: oneshot::Receiver<Result<Drawn, String>>| {
            futures::executor::block_on(r).unwrap_or_else(|_| Err(stopped()))
        };
        let tree = wait(parts.render("wasm-check", "check", view))?.tree;
        crate::plugin_tree::Tree::from_json(&tree)?;
        // An event its handler answers without asking the working servers, which wasm-check has none of.
        let event = crate::plugin_tree::event("press", Some("check"), serde_json::json!({"tag": "none"}));
        let screen = futures::executor::block_on(parts.event("wasm-check", "check", event))
            .unwrap_or_else(|_| Err(stopped()))?;
        let screen = Value::Array(screen);
        Ok(serde_json::json!({"tree": tree, "screen": screen}))
    })();
    parts.stop_all();
    drop(parts);
    let _ = std::fs::remove_dir_all(&dir);
    r
}

/// The methods of `info`'s daemon part of kind "write" (gasho-plugin.json `daemon.methods`): a call of one from the app
/// part says what it does, for the operations log.
fn write_methods(info: &PluginInfo) -> std::collections::HashSet<String> {
    info.manifest
        .daemon
        .as_ref()
        .and_then(|d| d.get("methods"))
        .and_then(Value::as_object)
        .map(|methods| {
            methods
                .iter()
                .filter(|(_, m)| m.get("kind").and_then(Value::as_str) == Some("write"))
                .map(|(name, _)| name.clone())
                .collect()
        })
        .unwrap_or_default()
}
