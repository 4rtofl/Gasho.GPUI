use std::collections::{HashMap, HashSet};

use gasho_gpui::chat_availability::chat_availability;
use gasho_gpui::plugin::PluginInfo;
use gasho_gpui::plugin_call::{CALL_TIMEOUT, CallOutcome, PluginCall, PluginCalls};
use gasho_gpui::state::SessionProfile;
use gasho_gpui::usage::{now_ms, relative_time};
use gasho_gpui_just_chat::{
    Agent, Chat, ChatList, Conversation, FRESH_FOR, JustChat, Key, Next, Phase, WORKING_SERVER, view,
};
use gpui::{AnyElement, FontWeight, SharedString, px, rgb};
use serde_json::{Value, json};
use view::Action;

use super::anim::{GroupHoverExt, HoverColorsExt};
use super::builtin_plugins::JUST_CHAT;
use super::icons::icon;
use super::theme::*;
use super::*;

#[derive(Default)]
pub(super) struct ChatPage {
    page: Page,
    pub(super) editing: bool,
    confirm_remove: bool,
    /// The agent of the chat the first screen is starting, until its session started or could not.
    starting: Option<Agent>,
    calls: PluginCalls,
    lists: HashMap<String, Result<Vec<Chat>, String>>,
    requested: HashSet<String>,
    snapshot: bool,
    pending: HashMap<String, Operation>,
    working: bool,
    conversation: Conversation,
    fresh: HashMap<(String, String), Instant>,
    unattached: HashMap<Key, String>,
    start_errors: HashMap<Key, String>,
    error: Option<String>,
    warning: Option<String>,
}

#[derive(Default, PartialEq, Eq)]
enum Page {
    #[default]
    Latest,
    List,
    New,
    Chat(Key),
}

enum Outbound {
    Plugin(PluginCall),
    Session(ClientToHub),
}

enum Operation {
    List(String),
    Open(Key),
    Create(String),
    Launch(Key),
    Resume(Key),
    Attach(Key, String),
    Rename(Key),
    End(Key),
    Remove(Key),
}

impl ChatPage {
    fn chat(&self, key: &Key) -> Option<&Chat> {
        self.lists
            .get(&key.machine)?
            .as_ref()
            .ok()?
            .iter()
            .find(|chat| chat.id == key.chat)
    }

    fn put(&mut self, machine: &str, chat: Chat) {
        let list = self.lists.entry(machine.into()).or_insert_with(|| Ok(Vec::new()));
        if list.is_err() {
            *list = Ok(Vec::new());
        }
        if let Ok(chats) = list {
            if let Some(old) = chats.iter_mut().find(|old| old.id == chat.id) {
                *old = chat;
            } else {
                chats.push(chat);
            }
        }
    }

    fn select(&mut self, page: Page) {
        self.page = page;
        self.editing = false;
        self.confirm_remove = false;
        self.conversation = Conversation::default();
        self.error = None;
        self.warning = None;
    }

    pub(super) fn enter(&mut self) {
        if !self.working {
            self.requested.clear();
            self.select(Page::Latest);
        }
    }

    pub(super) fn hub_message(&mut self, message: &HubToClient, snapshot: bool) -> Option<(String, CallOutcome)> {
        self.snapshot |= snapshot;
        self.calls.answer(message)
    }

    fn reset_requests(&mut self) {
        self.snapshot = false;
        self.requested.clear();
        self.calls.connection_lost();
    }

    pub(super) fn conversation_visible(&self, live: &Live) -> bool {
        self.snapshot
            && matches!(live.link, Link::Online)
            && JUST_CHAT.installed(&live.machines.plugins).is_some()
            && live.open_session().is_some_and(|(m, s)| m.connected && s.managed)
    }

    fn selected(&self) -> Option<&Key> {
        match &self.page {
            Page::Chat(key) => Some(key),
            _ => None,
        }
    }

    /// The chat the first screen started opens, once its session started or could not, as gasho-web's opens it then.
    /// Its conversation goes on as the start left it.
    fn open_started(&mut self, key: &Key) {
        if self.starting.take().is_some() && self.page == Page::New {
            self.page = Page::Chat(key.clone());
        }
    }
}

fn machine<'a>(live: &'a Live, id: &str) -> Option<&'a MachineInfo> {
    live.machines.list.iter().find(|machine| machine.id == id)
}

fn can_start(machine: &MachineInfo) -> bool {
    machine.profiles.contains(&SessionProfile::Chat)
}

fn source_problem(live: &Live, machine: &MachineInfo) -> Option<String> {
    chat_availability(&live.machines.plugins, machine)
        .err()
        .map(str::to_owned)
}

/// The working server new chats start on: the one of Just Chat's settings (`chosen`) while it is listed and starts
/// chats; else (none chosen, or that one is gone) the first that starts chats, a connected one first (gasho-web's
/// `chatMachine`).
fn chat_machine<'a>(machines: &'a [MachineInfo], chosen: Option<&str>) -> Option<&'a MachineInfo> {
    let candidates = || machines.iter().filter(|m| can_start(m));
    candidates()
        .find(|m| Some(m.id.as_str()) == chosen)
        .or_else(|| candidates().find(|m| m.connected))
        .or_else(|| candidates().next())
}

/// The working server Just Chat's settings chose, by its machine id.
fn chosen(info: &PluginInfo) -> Option<&str> {
    info.shared.get(WORKING_SERVER).and_then(Value::as_str)
}

fn live_chat_machine(live: &Live) -> Option<&MachineInfo> {
    let chosen = JUST_CHAT.installed(&live.machines.plugins).and_then(chosen);
    chat_machine(&live.machines.list, chosen)
}

/// Why no new chat can be started on the working server at all, as gasho-web's Just Chat says it (`machineProblem`).
fn machine_problem(live: &Live, machine: &MachineInfo) -> Option<String> {
    let name = &machine.name;
    if !machine.connected {
        Some(format!("{name} はオフラインです。"))
    } else if !can_start(machine) {
        Some(format!(
            "{name} の gasho-daemon はチャットを起動できません。gasho-daemon を更新してください。"
        ))
    } else if source_problem(live, machine).is_some() {
        Some(format!("{name} で Just Chat の daemon の部分が動いていません。"))
    } else {
        None
    }
}

/// Why the working server cannot start a chat of `agent`, as gasho-web's Just Chat says it after the button's name
/// (`agentProblem`): one that does not tell its agents starts only Claude Code, and Antigravity needs a gasho-daemon
/// that starts it as a chat.
fn agent_problem(machine: &MachineInfo, agent: Agent) -> Option<&'static str> {
    if machine.agents.is_empty() {
        return (agent != Agent::Claude)
            .then_some("この working server の gasho-daemon は、このエージェントを起動できません。");
    }
    let Some(info) = machine.agents.get(agent.id()) else {
        return Some("この working server に入っていません。");
    };
    if info.status == "loginRequired" {
        Some("ログインが要ります。")
    } else if !info.can_launch {
        Some("この working server では起動できません。")
    } else if agent == Agent::Antigravity
        && !info
            .operations
            .as_ref()
            .is_some_and(|operations| operations.iter().any(|op| op == "chat"))
    {
        Some("この working server の gasho-daemon は、このエージェントのチャットに対応していません。")
    } else {
        None
    }
}

fn session<'a>(machine: &'a MachineInfo, id: Option<&str>) -> Option<&'a SessionInfo> {
    let id = id?;
    let chats = || {
        machine
            .sessions
            .iter()
            .filter(|s| s.profile == Some(SessionProfile::Chat))
    };
    chats()
        .find(|s| s.session_id == id)
        .or_else(|| chats().find(|s| s.previous_session_ids.iter().any(|old| old == id)))
}

fn chat_session<'a>(live: &'a Live, key: &Key, chat: &Chat) -> Option<&'a SessionInfo> {
    let id = live
        .chat
        .unattached
        .get(key)
        .map(String::as_str)
        .or(chat.session_id.as_deref());
    session(machine(live, &key.machine)?, id)
}

fn title<'a>(chat: &'a Chat, session: Option<&'a SessionInfo>) -> &'a str {
    chat.title(
        session.and_then(|s| s.title.as_deref()),
        session.and_then(|s| s.name.as_deref()),
    )
}

fn last_used(chat: &Chat, session: Option<&SessionInfo>) -> f64 {
    session.map_or(chat.created_at, |s| {
        chat.created_at
            .max(s.last_activity_at.unwrap_or_default())
            .max(s.started_at.unwrap_or_default())
    })
}

fn listed(live: &Live) -> Vec<(&MachineInfo, &Chat, Option<&SessionInfo>)> {
    let mut chats = Vec::new();
    for machine in live.machines.list.iter().filter(|m| source_problem(live, m).is_none()) {
        if let Some(Ok(list)) = live.chat.lists.get(&machine.id) {
            chats.extend(list.iter().map(|chat| {
                let key = Key::new(&machine.id, &chat.id);
                (machine, chat, chat_session(live, &key, chat))
            }));
        }
    }
    chats.sort_by(|a, b| last_used(b.1, b.2).total_cmp(&last_used(a.1, a.2)));
    chats
}

fn call(machine: &str, method: &str, params: Value, summary: Option<&str>) -> PluginCall {
    let mut call = summary.map_or_else(
        || PluginCall::read(machine, JustChat::ID, method),
        |summary| PluginCall::write(machine, JustChat::ID, method, summary),
    );
    if !params.is_null() {
        call.params = Some(params);
    }
    call
}

fn launch_command(request_id: String, key: &Key, chat: &Chat) -> ClientToHub {
    ClientToHub::SessionLaunch {
        request_id,
        machine: key.machine.clone(),
        cwd: chat.cwd.clone(),
        name: None,
        trust: Some(true),
        agent: Some(chat.options.agent.id().into()),
        model: chat.options.model.clone(),
        effort: chat.options.effort.clone(),
        profile: Some(SessionProfile::Chat),
        account: None,
    }
}

impl Root {
    fn chat_live(&mut self) -> Option<&mut Live> {
        match &mut self.screen {
            Screen::Connected(live) => Some(live),
            _ => None,
        }
    }

    pub(super) fn chat_open(&self) -> bool {
        matches!(&self.screen, Screen::Connected(live) if live.route == Route::JustChat)
    }

    fn chat_send(&mut self, operation: Operation, request_id: String, outbound: Outbound, cx: &mut Context<Self>) {
        let Some(live) = self.chat_live() else { return };
        let message = match outbound {
            Outbound::Plugin(call) => live.chat.calls.start(&request_id, &call, Instant::now()),
            Outbound::Session(command) => command,
        };
        if !matches!(operation, Operation::List(_)) {
            live.chat.working = true;
            live.chat.error = None;
        }
        let sent = live.send(&message);
        live.chat.pending.insert(request_id.clone(), operation);
        if let Err(error) = sent {
            live.chat.calls.forget(&request_id);
            self.chat_result(&request_id, Err(error.to_string()), cx);
        } else {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(CALL_TIMEOUT).await;
                this.update(cx, |this, cx| {
                    if let Some(live) = this.chat_live() {
                        live.chat.calls.forget(&request_id);
                    }
                    this.chat_result(&request_id, Err("応答がありませんでした。".into()), cx);
                    this.chat_sync(cx);
                })
                .ok();
            })
            .detach();
        }
        cx.notify();
    }

    fn chat_call(&mut self, operation: Operation, call: PluginCall, cx: &mut Context<Self>) {
        let id = self.request_id();
        self.chat_send(operation, id, Outbound::Plugin(call), cx);
    }

    fn chat_command(
        &mut self,
        operation: Operation,
        build: impl FnOnce(String) -> ClientToHub,
        cx: &mut Context<Self>,
    ) {
        let id = self.request_id();
        self.chat_send(operation, id.clone(), Outbound::Session(build(id)), cx);
    }

    pub(super) fn chat_plugin_result(&mut self, id: &str, result: CallOutcome, cx: &mut Context<Self>) {
        self.chat_result(id, result.map_err(|e| e.to_string()), cx);
    }

    pub(super) fn chat_command_result(&mut self, id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        if let Some(live) = self.chat_live() {
            if !matches!(
                live.chat.pending.get(id),
                Some(Operation::Launch(_) | Operation::Resume(_) | Operation::End(_))
            ) {
                return;
            }
            if result.ok {
                live.chat.warning.clone_from(&result.warning);
            }
        }
        self.chat_result(
            id,
            if result.ok {
                Ok(result.session_id.as_ref().map_or(Value::Null, |id| json!(id)))
            } else {
                Err(result.error.clone().unwrap_or_else(|| "理由は不明です。".into()))
            },
            cx,
        );
    }

    fn chat_result(&mut self, id: &str, result: Result<Value, String>, cx: &mut Context<Self>) {
        let Some(live) = self.chat_live() else { return };
        let Some(operation) = live.chat.pending.remove(id) else {
            return;
        };
        if let Operation::List(machine) = operation {
            let list = decode::<ChatList>(result).map(|list| list.chats);
            live.chat.lists.insert(machine, list);
            cx.notify();
            return;
        }
        let state = &mut live.chat;
        state.working = false;
        match operation {
            Operation::List(_) => unreachable!(),
            // Made, its session starts at once, as the first screen waits.
            Operation::Create(machine) => match decode::<Chat>(result) {
                Ok(chat) => {
                    let key = Key::new(&machine, &chat.id);
                    state.put(&machine, chat.clone());
                    self.chat_launch(key, chat, cx);
                }
                Err(error) => {
                    state.starting = None;
                    state.error = Some(error);
                }
            },
            Operation::Open(key) => match decode::<Chat>(result) {
                Ok(chat) => state.put(&key.machine, chat),
                Err(error) => state.conversation.phase = Phase::OpenFailed(error),
            },
            operation @ (Operation::Launch(_) | Operation::Resume(_)) => {
                let (key, starting) = match operation {
                    Operation::Launch(key) => (key, true),
                    Operation::Resume(key) => (key, false),
                    _ => unreachable!(),
                };
                match result.and_then(|value| {
                    value
                        .as_str()
                        .filter(|id| !id.is_empty())
                        .map(str::to_owned)
                        .ok_or_else(|| "セッションの ID が返りませんでした。".into())
                }) {
                    Ok(session_id) => {
                        state.start_errors.remove(&key);
                        state
                            .fresh
                            .insert((key.machine.clone(), session_id.clone()), Instant::now() + FRESH_FOR);
                        state.conversation.started(Ok(()), Instant::now());
                        self.chat_attach(key, session_id, cx);
                        cx.spawn(async move |this, cx| {
                            cx.background_executor().timer(FRESH_FOR).await;
                            this.update(cx, |this, cx| this.chat_sync(cx)).ok();
                        })
                        .detach();
                    }
                    Err(error) => {
                        state.open_started(&key);
                        if starting {
                            state.start_errors.insert(key, error.clone());
                        }
                        state.conversation.started(Err(error), Instant::now());
                    }
                }
            }
            Operation::Attach(key, session_id) => {
                state.open_started(&key);
                match decode::<Chat>(result) {
                    Ok(chat) => {
                        state.unattached.remove(&key);
                        state.put(&key.machine, chat);
                    }
                    Err(error) => {
                        state.unattached.insert(key, session_id);
                        state.error = Some(format!("セッションをチャットの一覧に保存できませんでした。{error}"));
                    }
                }
            }
            Operation::Rename(key) => match decode::<Chat>(result) {
                Ok(chat) => {
                    state.editing = false;
                    state.put(&key.machine, chat);
                }
                Err(error) => state.error = Some(error),
            },
            Operation::End(key) => match result {
                Ok(_) => {
                    state.conversation.phase = Phase::OpenFailed("チャットのセッションを終了しました。".into());
                    self.chat_remove(key, cx);
                }
                Err(error) => state.error = Some(format!("セッションを終了できませんでした。{error}")),
            },
            Operation::Remove(key) => match result {
                Ok(_) => {
                    if let Some(Ok(chats)) = state.lists.get_mut(&key.machine) {
                        chats.retain(|chat| chat.id != key.chat);
                    }
                    state.start_errors.remove(&key);
                    state.unattached.remove(&key);
                    state.select(Page::Latest);
                }
                Err(error) => state.error = Some(error),
            },
        }
        cx.notify();
    }

    pub(super) fn chat_disconnected(&mut self, cx: &mut Context<Self>) {
        let Some(live) = self.chat_live() else { return };
        live.chat.reset_requests();
        let ids: Vec<_> = live.chat.pending.keys().cloned().collect();
        for id in ids {
            self.chat_result(&id, Err("接続が切れたため、結果が分かりません。".into()), cx);
        }
    }
}

fn decode<T: serde::de::DeserializeOwned>(result: Result<Value, String>) -> Result<T, String> {
    serde_json::from_value(result?).map_err(|e| format!("Just Chat の応答を読み取れませんでした。{e}"))
}

impl Root {
    pub(super) fn chat_sync(&mut self, cx: &mut Context<Self>) {
        let Some(live) = self.chat_live() else { return };
        if live.route != Route::JustChat || !live.chat.snapshot || !matches!(live.link, Link::Online) {
            return;
        }
        if JUST_CHAT.installed(&live.machines.plugins).is_none() {
            live.chat.requested.clear();
            self.chat_hide_detail(cx);
            return;
        }
        let ready: HashSet<_> = live
            .machines
            .list
            .iter()
            .filter(|m| source_problem(live, m).is_none())
            .map(|m| m.id.clone())
            .collect();
        live.chat.requested.retain(|m| ready.contains(m));
        let mut read = Vec::new();
        for machine in ready {
            if live.chat.requested.insert(machine.clone()) {
                live.chat.lists.remove(&machine);
                read.push(machine);
            }
        }
        for machine in read {
            self.chat_call(
                Operation::List(machine.clone()),
                call(&machine, "list", Value::Null, None),
                cx,
            );
        }
        let Some(live) = self.chat_live() else { return };
        if live.chat.working {
            return;
        }
        if live.chat.page == Page::Latest {
            if live.chat.requested.iter().any(|id| !live.chat.lists.contains_key(id)) {
                return;
            }
            if let Some((machine, chat, _)) = listed(live).first() {
                let key = Key::new(&machine.id, &chat.id);
                self.chat_select(key, cx);
                return;
            }
            live.chat.select(Page::New);
        }
        let Some(key) = live.chat.selected().cloned() else {
            self.chat_hide_detail(cx);
            return;
        };
        let Some(chat) = live.chat.chat(&key).cloned() else {
            self.chat_hide_detail(cx);
            return;
        };
        let Some(machine) = machine(live, &key.machine) else {
            self.chat_hide_detail(cx);
            return;
        };
        let current = chat_session(live, &key, &chat).map(|s| s.session_id.clone());
        let online = machine.connected;
        let now = Instant::now();
        let chat_state = &mut live.chat;
        chat_state.fresh.retain(|_, until| *until > now);
        if current.is_none()
            && let Some(id) = chat_state.unattached.get(&key).or(chat.session_id.as_ref())
            && chat_state.fresh.contains_key(&(key.machine.clone(), id.clone()))
        {
            return;
        }
        if current.is_none() && chat_state.unattached.contains_key(&key) {
            self.chat_hide_detail(cx);
            return;
        }
        match chat_state.conversation.next(&chat, online, current.is_some(), now) {
            Next::Show => {
                if let Some(id) = current {
                    let attach = chat.session_id.as_deref() != Some(&id) && !chat_state.unattached.contains_key(&key);
                    let need_detail = live
                        .detail
                        .as_ref()
                        .is_none_or(|d| !d.transcript.is_for(&key.machine, &id));
                    if need_detail {
                        self.show_session(&key.machine, &id, Route::JustChat, cx);
                    }
                    if attach {
                        self.chat_attach(key, id, cx);
                    }
                }
            }
            Next::Resume(id) => {
                let id = id.to_owned();
                self.chat_hide_detail(cx);
                self.chat_command(
                    Operation::Resume(key.clone()),
                    |request_id| ClientToHub::SessionResume {
                        request_id,
                        machine: key.machine,
                        session_id: id,
                        account: None,
                    },
                    cx,
                );
            }
            Next::Launch | Next::Hold | Next::Waiting | Next::Offline => self.chat_hide_detail(cx),
        }
        cx.notify();
    }

    fn chat_hide_detail(&mut self, cx: &mut Context<Self>) {
        if !self.chat_open() || self.detail_ref().is_none() {
            return;
        }
        self.keep_draft(cx);
        if let Some(live) = self.chat_live() {
            let kept = live.hide_detail();
            live.sync_watch();
            if kept {
                Self::forget_hidden_later(cx);
            }
        }
        self.popover = None;
    }

    fn chat_select(&mut self, key: Key, cx: &mut Context<Self>) {
        let Some(live) = self.chat_live() else { return };
        if live.chat.working || !matches!(live.link, Link::Online) {
            return;
        }
        live.chat.select(Page::Chat(key.clone()));
        self.chat_hide_detail(cx);
        self.chat_call(
            Operation::Open(key.clone()),
            call(&key.machine, "open", json!({"id": key.chat}), None),
            cx,
        );
        cx.notify();
    }

    fn chat_page(&mut self, page: Page, cx: &mut Context<Self>) {
        let Some(live) = self.chat_live() else { return };
        if !live.chat.working {
            live.chat.select(page);
            self.chat_sync(cx);
            cx.notify();
        }
    }

    fn chat_refresh(&mut self, cx: &mut Context<Self>) {
        if let Some(live) = self.chat_live()
            && !live.chat.working
            && live.chat.requested.iter().all(|id| live.chat.lists.contains_key(id))
        {
            live.chat.requested.clear();
            self.chat_sync(cx);
        }
    }

    /// The first screen's button of `agent`: makes a chat of it on the working server of the settings, and starts its
    /// session there.
    fn chat_start(&mut self, agent: Agent, cx: &mut Context<Self>) {
        let Some(live) = self.chat_live() else { return };
        if live.chat.working || live.chat.page != Page::New || !matches!(live.link, Link::Online) {
            return;
        }
        let Some(machine) = live_chat_machine(live)
            .filter(|m| machine_problem(live, m).is_none() && agent_problem(m, agent).is_none())
            .map(|m| m.id.clone())
        else {
            return;
        };
        live.chat.starting = Some(agent);
        live.chat.error = None;
        self.chat_call(
            Operation::Create(machine.clone()),
            call(&machine, "create", json!(agent.new_chat()), Some("チャットを作る")),
            cx,
        );
    }

    /// 「設定で変える」: Just Chat's settings, on the plugins screen.
    fn chat_settings(&mut self, cx: &mut Context<Self>) {
        self.go(Route::Plugins, cx);
        self.open_plugin_settings(JustChat::ID, cx);
    }

    /// Keeps `machine` as the working server new chats start on, for every screen.
    pub(super) fn set_chat_machine(&mut self, machine: &str, cx: &mut Context<Self>) {
        self.set_plugin_shared(JustChat::ID, WORKING_SERVER, json!(machine), cx);
    }

    fn chat_launch(&mut self, key: Key, chat: Chat, cx: &mut Context<Self>) {
        let Some(live) = self.chat_live() else { return };
        if !matches!(live.link, Link::Online)
            || machine(live, &key.machine)
                .is_none_or(|m| machine_problem(live, m).is_some() || agent_problem(m, chat.options.agent).is_some())
        {
            live.chat.open_started(&key);
            live.chat.error = Some("この working server ではチャットを起動できません。".into());
            return;
        }
        live.chat.conversation.phase = Phase::Starting;
        self.chat_command(Operation::Launch(key.clone()), |id| launch_command(id, &key, &chat), cx);
    }

    fn chat_attach(&mut self, key: Key, session_id: String, cx: &mut Context<Self>) {
        self.chat_call(
            Operation::Attach(key.clone(), session_id.clone()),
            call(
                &key.machine,
                "attach",
                json!({"id": key.chat, "sessionId": session_id}),
                Some("チャットのセッションを覚える"),
            ),
            cx,
        );
    }

    fn chat_retry_launch(&mut self, cx: &mut Context<Self>) {
        let Some(live) = self.chat_live() else { return };
        if !live.chat.working
            && let Some(key) = live.chat.selected().cloned()
            && !live.chat.unattached.contains_key(&key)
            && let Some(chat) = live.chat.chat(&key).filter(|chat| chat.session_id.is_none()).cloned()
        {
            self.chat_launch(key, chat, cx);
        }
    }

    fn chat_retry_open(&mut self, cx: &mut Context<Self>) {
        if let Some(key) = self.chat_live().and_then(|live| live.chat.selected().cloned()) {
            self.chat_select(key, cx);
        }
    }

    fn chat_retry_attach(&mut self, cx: &mut Context<Self>) {
        if let Some(live) = self.chat_live()
            && !live.chat.working
            && let Some(key) = live.chat.selected().cloned()
            && let Some(id) = live.chat.unattached.get(&key).cloned()
        {
            self.chat_attach(key, id, cx);
        }
    }

    fn chat_rename(&mut self, cx: &mut Context<Self>) {
        let Some(live) = self.chat_live() else { return };
        if !live.chat.working
            && let Some(key) = live.chat.selected()
            && let Some(chat) = live.chat.chat(key)
        {
            let title = chat.title.clone().unwrap_or_default();
            live.chat.editing = true;
            self.set_value(RENAME, &title, cx);
            cx.notify();
        }
    }

    pub(super) fn chat_cancel_rename(&mut self, cx: &mut Context<Self>) -> bool {
        if self.chat_open()
            && let Some(live) = self.chat_live()
            && live.chat.editing
            && !live.chat.working
        {
            live.chat.editing = false;
            cx.notify();
            return true;
        }
        false
    }

    pub(super) fn chat_save_name(&mut self, cx: &mut Context<Self>) {
        let Some(live) = self.chat_live() else { return };
        if live.chat.editing
            && !live.chat.working
            && let Some(key) = live.chat.selected().cloned()
            && matches!(live.link, Link::Online)
            && machine(live, &key.machine).is_some_and(|m| source_problem(live, m).is_none())
        {
            let title: String = self
                .value(RENAME, cx)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .chars()
                .take(200)
                .collect();
            self.chat_call(
                Operation::Rename(key.clone()),
                call(
                    &key.machine,
                    "rename",
                    json!({"id": key.chat, "title": title}),
                    Some("チャットの名前を変える"),
                ),
                cx,
            );
        }
    }

    fn chat_confirm_remove(&mut self, confirm: bool, cx: &mut Context<Self>) {
        if let Some(live) = self.chat_live()
            && !live.chat.working
        {
            live.chat.confirm_remove = confirm;
            cx.notify();
        }
    }

    fn chat_end(&mut self, cx: &mut Context<Self>) {
        let Some(live) = self.chat_live() else { return };
        if !live.chat.confirm_remove || live.chat.working || !matches!(live.link, Link::Online) {
            return;
        }
        let Some(key) = live.chat.selected().cloned() else {
            return;
        };
        let Some(chat) = live.chat.chat(&key) else { return };
        let Some(machine) = machine(live, &key.machine).filter(|m| source_problem(live, m).is_none()) else {
            return;
        };
        let current = chat_session(live, &key, chat).map(|s| s.session_id.clone());
        let pending = live
            .chat
            .unattached
            .get(&key)
            .or(chat.session_id.as_ref())
            .filter(|id| live.chat.fresh.contains_key(&(machine.id.clone(), (*id).clone())))
            .cloned();
        if let Some(session_id) = current.or(pending) {
            self.chat_command(
                Operation::End(key.clone()),
                |request_id| ClientToHub::SessionRemove {
                    request_id,
                    machine: key.machine,
                    session_id,
                },
                cx,
            );
        } else {
            self.chat_remove(key, cx);
        }
    }

    fn chat_remove(&mut self, key: Key, cx: &mut Context<Self>) {
        self.chat_call(
            Operation::Remove(key.clone()),
            call(
                &key.machine,
                "remove",
                json!({"id": key.chat}),
                Some("チャットを削除する"),
            ),
            cx,
        );
    }
}

const CHAT_THEME: view::Theme = view::Theme {
    foreground: FOREGROUND,
    muted: MUTED_FG,
    border: SIDEBAR_BORDER,
    selected: SURFACE_HOVER,
    error: DESTRUCTIVE,
    secondary: SECONDARY,
    primary: PRIMARY,
    primary_text: PRIMARY_FG,
};

pub(super) fn render(root: &Root, live: &Live, width: f32, cx: &Context<Root>) -> AnyElement {
    let state = &live.chat;
    let enabled = JUST_CHAT.installed(&live.machines.plugins).is_some();
    let online = state.snapshot && matches!(live.link, Link::Online);
    let list = if online && enabled { listed(live) } else { Vec::new() };
    let several = live.machines.list.iter().filter(|m| can_start(m)).count() > 1;
    let narrow = width < 680.;
    let now = now_ms();
    let rows = list
        .iter()
        .map(|(machine, chat, session)| {
            let key = Key::new(&machine.id, &chat.id);
            let selected = state.selected() == Some(&key);
            let time = relative_time(last_used(chat, *session), now);
            let agent = chat.options.agent.label();
            view::Row {
                key,
                title: title(chat, *session).into(),
                subtitle: if several {
                    format!("{} · {agent} · {time}", machine.name)
                } else {
                    format!("{agent} · {time}")
                },
                selected,
            }
        })
        .collect();
    let list_messages = if online && enabled {
        live.machines
            .list
            .iter()
            .filter(|m| can_start(m))
            .filter_map(|m| {
                let problem = source_problem(live, m).or_else(|| state.lists.get(&m.id)?.as_ref().err().cloned())?;
                Some(format!("{}：{problem}", m.name))
            })
            .collect()
    } else {
        Vec::new()
    };
    let panel = if !enabled && state.snapshot {
        view::Panel::Unavailable
    } else {
        match &state.page {
            Page::Latest | Page::List => view::Panel::List {
                message: if !online {
                    "Gasho サーバーへの接続を待っています…"
                } else if state.page == Page::Latest {
                    "チャットを読み込んでいます…"
                } else if list.is_empty() {
                    "チャットはまだありません。"
                } else {
                    "チャットを選んでください。"
                }
                .into(),
                back: false,
            },
            Page::New => view::Panel::New(start_screen(live, online, narrow, cx)),
            Page::Chat(key) => chat_panel(root, live, key, online, cx),
        }
    };
    let dispatch = cx.listener(|root, action: &Action, _, cx| match action {
        Action::Refresh => root.chat_refresh(cx),
        Action::List => root.chat_page(Page::List, cx),
        Action::New => root.chat_page(Page::New, cx),
        Action::Select(key) => root.chat_select(key.clone(), cx),
        Action::Launch => root.chat_retry_launch(cx),
        Action::Reopen => root.chat_retry_open(cx),
        Action::Attach => root.chat_retry_attach(cx),
        Action::Rename => root.chat_rename(cx),
        Action::SaveName => root.chat_save_name(cx),
        Action::CancelName => {
            root.chat_cancel_rename(cx);
        }
        Action::ConfirmRemove(confirm) => root.chat_confirm_remove(*confirm, cx),
        Action::Remove => root.chat_end(cx),
    });
    view::Page {
        rows,
        list_messages,
        panel,
        narrow,
        online,
        idle: !state.working,
    }
    .render(&CHAT_THEME, std::rc::Rc::new(dispatch))
    .into_any_element()
}

/// The first screen of a new chat, as gasho-web's Just Chat draws it (`NewChat`): the chat icon, 「Just Chat」, and a
/// button for each agent, which starts a chat of it at once on the working server of the settings. Below them, that
/// working server with a link to the settings, and why a button cannot be pressed.
fn start_screen(live: &Live, online: bool, narrow: bool, cx: &Context<Root>) -> AnyElement {
    let state = &live.chat;
    let machine = live_chat_machine(live);
    // Until the working server's chats are read (they are only where Just Chat's daemon part runs), whether a chat
    // starts there is not known: the buttons wait, without a reason.
    let loading = machine.is_some_and(|m| source_problem(live, m).is_none() && !state.lists.contains_key(&m.id));
    let known = machine.filter(|_| !loading);
    let problem = known.and_then(|m| machine_problem(live, m));
    let problems = Agent::ALL.map(|agent| {
        let problem = known
            .filter(|_| problem.is_none())
            .and_then(|m| agent_problem(m, agent));
        (agent, problem)
    });
    let busy = state.working || state.starting.is_some();
    let body = match machine {
        None => vec![
            div()
                .tw_text_sm()
                .text_color(rgb(MUTED_FG))
                .child("チャットを起動できる working server がありません。チャットに対応した gasho-daemon に更新してください。")
                .into_any_element(),
        ],
        Some(machine) => {
            let buttons = div()
                .debug_selector(|| "chat-start-buttons".into())
                .flex()
                .flex_wrap()
                .justify_center()
                .gap_2()
                .children(problems.iter().map(|&(agent, agent_problem)| {
                    let enabled = online && !loading && problem.is_none() && agent_problem.is_none() && !busy;
                    start_button(agent, state.starting == Some(agent), enabled, cx)
                }));
            let place = div()
                .debug_selector(|| "chat-start-place".into())
                .flex()
                .flex_wrap()
                .justify_center()
                .tw_text_xs()
                .text_color(rgb(MUTED_FG))
                .child(format!("{} で動きます · ", machine.name))
                .child(
                    div()
                        .id("chat-settings")
                        .cursor_pointer()
                        .underline()
                        .hover_now(|b| b.text_color(rgb(FOREGROUND)))
                        .on_click(cx.listener(|root, _, _, cx| root.chat_settings(cx)))
                        .child("設定で変える"),
                );
            let reasons: Vec<String> = match &problem {
                Some(problem) => vec![problem.clone()],
                None => problems
                    .iter()
                    .filter_map(|(agent, problem)| problem.map(|p| format!("{}：{p}", agent.start_name())))
                    .collect(),
            };
            let note = |text: &'static str| div().tw_text_xs().text_color(rgb(MUTED_FG)).child(text);
            let mut body = vec![buttons.into_any_element(), place.into_any_element()];
            body.extend(loading.then(|| note("読み込み中…").into_any_element()));
            if !reasons.is_empty() {
                body.push(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .tw_text_xs()
                        .text_color(rgb(MUTED_FG))
                        .children(reasons)
                        .into_any_element(),
                );
            }
            body.extend(state.error.as_ref().map(|error| {
                div()
                    .tw_text_sm()
                    .text_color(rgb(DESTRUCTIVE))
                    .child(error.clone())
                    .into_any_element()
            }));
            body
        }
    };
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .when(narrow, |b| {
            b.child(
                div()
                    .id("chat-new-back")
                    .m_3()
                    .self_start()
                    .cursor_pointer()
                    .hover_group("chat-new-back")
                    .child(
                        icon("arrow-left", 16., rgb(MUTED_FG))
                            .group_hover_now("chat-new-back", |s| s.text_color(rgb(FOREGROUND))),
                    )
                    .on_click(cx.listener(|root, _, _, cx| root.chat_page(Page::List, cx))),
            )
        })
        .child(
            div()
                .mx_auto()
                .flex()
                .flex_col()
                .flex_1()
                .w_full()
                .max_w(px(672.))
                .items_center()
                .justify_center()
                .gap_6()
                .p_6()
                .text_center()
                .child(
                    div()
                        .debug_selector(|| "chat-start-head".into())
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_3()
                        .child(
                            div()
                                .debug_selector(|| "chat-start-icon".into())
                                .flex()
                                .items_center()
                                .justify_center()
                                .size_12()
                                .rounded(px(RADIUS_2XL))
                                .border_1()
                                .border_color(border())
                                .bg(rgb(SURFACE))
                                .child(icon("message-circle", 24., rgb(FOREGROUND))),
                        )
                        .child(div().tw_text_xl().font_weight(FontWeight::SEMIBOLD).child("Just Chat")),
                )
                .children(body),
        )
        .into_any_element()
}

/// The first screen's button that starts a chat of `agent` (gasho-web's Just Chat's `START`), saying so while it does.
fn start_button(agent: Agent, starting: bool, enabled: bool, cx: &Context<Root>) -> impl IntoElement {
    let (name, color) = super::session_tabs::agent_icon(agent.id()).expect("every agent of a chat has an icon");
    div()
        .id(SharedString::from(format!("chat-start-{}", agent.id())))
        .debug_selector(move || format!("chat-start-{}", agent.id()))
        .flex()
        .flex_none()
        .items_center()
        .gap_2()
        .h_10()
        .px_4()
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(border())
        .bg(rgb(SURFACE))
        .tw_text_sm()
        .text_color(rgb(FOREGROUND))
        .when(!enabled, |b| b.opacity(0.5))
        .hover_now(move |b| if enabled { b.bg(rgb(SURFACE_HOVER)) } else { b })
        .when(enabled, |b| {
            b.cursor_pointer()
                .on_click(cx.listener(move |root, _, _, cx| root.chat_start(agent, cx)))
        })
        .child(
            div()
                .relative()
                .flex_none()
                .size_4()
                .child(icon(name, 16., rgb(color)))
                .when(agent == Agent::Antigravity, |b| {
                    b.child(
                        icon("agent-antigravity-a", 16., rgb(0xffffff))
                            .absolute()
                            .top_0()
                            .left_0(),
                    )
                }),
        )
        .child(if starting {
            "起動しています…".to_owned()
        } else {
            format!("{} でチャットを始める", agent.start_name())
        })
}

/// Just Chat's section of its settings on the plugins screen, as gasho-web's Just Chat draws it in Gasho's settings
/// (`Settings`): the working server new chats start on, kept on the Gasho server for every screen. A chat already made
/// goes on on the working server it was made on. 4rtofl/Gasho.Epic#674 moves it to Gasho's settings, as gasho-web's.
pub(super) fn settings(
    info: &PluginInfo,
    machines: &[MachineInfo],
    enabled: bool,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    JUST_CHAT.installed(std::slice::from_ref(info))?;
    let candidates: Vec<_> = machines.iter().filter(|m| can_start(m)).collect();
    let current = chat_machine(machines, chosen(info)).map(|m| m.id.as_str());
    let note = |text: &'static str| div().tw_text_xs().text_color(rgb(MUTED_FG)).child(text);
    let control = if candidates.is_empty() {
        note("チャットを起動できる working server がありません。チャットに対応した gasho-daemon に更新してください。")
    } else {
        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .children(candidates.into_iter().map(|m| {
                let picked = current == Some(m.id.as_str());
                let can = enabled && m.connected;
                let id = SharedString::from(format!("just-chat-working-server-{}", m.id));
                let label = if m.connected {
                    m.name.clone()
                } else {
                    format!("{}（オフライン）", m.name)
                };
                let button = if picked {
                    button(id, label, can)
                } else {
                    quiet_button(id, label, can)
                };
                let machine = m.id.clone();
                button.h_7().tw_text_xs().when(can && !picked, |b| {
                    b.on_click(cx.listener(move |root, _, _, cx| root.set_chat_machine(&machine, cx)))
                })
            }))
    };
    Some(
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(div().tw_text_sm().child("working server"))
            .child(note(
                "新しいチャットを、この working server で起動する。今あるチャットは、作った working server で動き続ける。",
            ))
            .child(control)
            .into_any_element(),
    )
}

fn chat_panel(root: &Root, live: &Live, key: &Key, hub_online: bool, cx: &Context<Root>) -> view::Panel {
    let state = &live.chat;
    let machine = machine(live, &key.machine);
    let online = hub_online && machine.is_some_and(|m| m.connected);
    let ready = hub_online && machine.is_some_and(|m| source_problem(live, m).is_none());
    let Some(chat) = state.chat(key) else {
        let loading = state.requested.contains(&key.machine) && !state.lists.contains_key(&key.machine);
        return view::Panel::List {
            message: if loading {
                "チャットを読み込んでいます…"
            } else {
                "チャットが見つかりません。"
            }
            .into(),
            back: true,
        };
    };
    let session = chat_session(live, key, chat);
    let name = machine.map_or(key.machine.as_str(), |m| m.name.as_str());
    let mut info = vec![name, chat.options.agent.label()];
    info.extend(chat.options.model.as_deref());
    let created = relative_time(chat.created_at, now_ms());
    let repair = state.unattached.contains_key(key);
    let body = if !online {
        view::Body::Status {
            text: Some(
                if hub_online {
                    "working server がオフラインです。つながると会話を続けられます。"
                } else {
                    "Gasho サーバーへの接続を待っています…"
                }
                .into(),
            ),
            error: false,
            retry: None,
        }
    } else if let Some(detail) = live
        .detail
        .as_ref()
        .filter(|d| session.is_some_and(|s| d.transcript.is_for(&key.machine, &s.session_id)))
    {
        let detail_key = (detail.transcript.machine.clone(), detail.transcript.session_id.clone());
        let view = detail::View {
            header_open: false,
            popover: root.popover,
            slash: root.slash_matches(cx),
            emoji: root
                .emoji_matches()
                .zip(root.emoji_typed.as_ref().map(|t| t.name.len())),
            pending: root.pending_inputs.get(&detail_key).map_or(&[][..], Vec::as_slice),
            sending: root.sending_inputs.contains_key(&detail_key),
            outside_banner: None,
            page_query: None,
            layers: root.parts.layers(),
            tabs: &root.tab_sort,
        };
        let transcript = detail::TranscriptView {
            popover: root.popover,
            chat_text_size: root.chat_text_size,
            pending: view.pending,
            working: None,
            page_query: None,
            narrow: false,
            window_height: gpui::px(root.sidebar.window_height),
            layer: None,
            cards: None,
            wide: true,
        };
        let transcript = detail::render_transcript_area(live, detail, &transcript, &clock::Clock::new(now_ms()), cx);
        view::Body::Session(
            detail::render_conversation(live, detail, root.inputs[INPUT].clone(), &view, transcript, cx)
                .into_any_element(),
        )
    } else {
        let fresh = state
            .unattached
            .get(key)
            .or(chat.session_id.as_ref())
            .is_some_and(|id| state.fresh.contains_key(&(key.machine.clone(), id.clone())));
        let text = match &state.conversation.phase {
            Phase::Starting => Some("セッションを起動しています…"),
            Phase::Opening => Some("会話を続きから開いています…"),
            _ if state.working => Some("working server の応答を待っています…"),
            _ if fresh => Some("セッションを待っています…"),
            Phase::StartFailed(error) | Phase::OpenFailed(error) => Some(error.as_str()),
            _ => state.start_errors.get(key).map(String::as_str),
        };
        let retry = if state.working || repair {
            None
        } else if matches!(state.conversation.phase, Phase::OpenFailed(_)) {
            Some(view::Retry::Reopen)
        } else if chat.session_id.is_none() {
            Some(view::Retry::Launch)
        } else {
            None
        };
        let error = matches!(state.conversation.phase, Phase::StartFailed(_) | Phase::OpenFailed(_))
            || state.start_errors.contains_key(key);
        view::Body::Status {
            text: text.map(str::to_owned),
            error,
            retry,
        }
    };
    view::Panel::Chat(view::Conversation {
        title: title(chat, session).into(),
        subtitle: format!("{} · 作成 {created}", info.join(" · ")),
        ready,
        name_input: state.editing.then(|| root.inputs[RENAME].clone().into_any_element()),
        confirm_remove: state.confirm_remove,
        warning: state.warning.clone(),
        error: state.error.clone(),
        attach_failed: repair,
        body,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chat() -> Value {
        json!({
            "id": "chat", "agent": "codex", "effort": "high",
            "createdAt": 1796700000000_u64, "cwd": "/just-chat/chats/chat"
        })
    }

    #[cfg(target_os = "linux")]
    fn prepare(root: &mut Root) -> &mut Live {
        let live = root.chat_live().unwrap();
        live.route = Route::JustChat;
        live.detail = None;
        live.chat.snapshot = true;
        live.machines.list = vec![
            serde_json::from_value(json!({
                "id": "machine", "name": "Working server", "connected": true, "profiles": ["chat"],
                "agents": { "codex": { "status": "available", "canLaunch": true } }
            }))
            .unwrap(),
        ]
        .into();
        live.machines.plugins = vec![
            serde_json::from_value(json!({
                "id": "just-chat", "enabled": true, "manifest": { "api": "1.30" },
                "daemon": { "machine": { "state": "running" } }
            }))
            .unwrap(),
        ];
        live
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn chat_entry_opens_the_latest_chat_or_the_new_chat_form() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| super::super::tests::root_for_test("", "", cx));
            root.update(cx, |root, cx| {
                let live = prepare(root);
                live.route = Route::Home;
                live.chat.snapshot = false;
                root.open_chat(cx);

                let live = root.chat_live().unwrap();
                assert_eq!(live.route, Route::JustChat);
                assert!(live.chat.page == Page::Latest);
                live.chat.snapshot = true;
                live.chat.requested.insert("machine".into());
                let latest: Chat = serde_json::from_value(chat()).unwrap();
                let mut older = latest.clone();
                older.id = "older".into();
                older.created_at -= 1.;
                live.chat.lists.insert("machine".into(), Ok(vec![older, latest]));
                root.chat_sync(cx);
                assert_eq!(
                    root.chat_live().unwrap().chat.selected(),
                    Some(&Key::new("machine", "chat"))
                );

                root.chat_live().unwrap().chat.snapshot = false;
                root.open_chat(cx);
                let live = root.chat_live().unwrap();
                assert!(live.chat.page == Page::Latest);
                live.chat.snapshot = true;
                live.chat.requested.insert("machine".into());
                live.chat.lists.insert("machine".into(), Ok(Vec::new()));
                root.chat_sync(cx);
                assert!(root.chat_live().unwrap().chat.page == Page::New);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn one_palette_entry_while_just_chat_of_api_1_30_is_enabled() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| super::super::tests::root_for_test("", "", cx));
            root.update(cx, |root, _| {
                prepare(root);
                let has_chat = |root: &Root| {
                    let Screen::Connected(live) = &root.screen else {
                        unreachable!()
                    };
                    let entries = root.palette_entries(live, &root.lists(live));
                    let chat: Vec<_> = entries
                        .iter()
                        .filter(|entry| entry.item.label.contains("Chat"))
                        .collect();
                    assert!(chat.len() <= 1);
                    assert_eq!(chat.len() == 1, live.has_chat());
                    chat.first()
                        .is_some_and(|entry| entry.item.label == "Chat" && matches!(entry.command, Command::Chat))
                };
                assert!(has_chat(root));

                // As gasho-web's, offered while Just Chat is enabled, though no working server can start one.
                root.chat_live().unwrap().machines.list[0].connected = false;
                root.chat_live().unwrap().link = Link::Stopped;
                assert!(has_chat(root));
                // A Just Chat older than API 1.30 has another first screen and settings: none of it is offered.
                root.chat_live().unwrap().machines.plugins[0].manifest.api = "1.24".into();
                assert!(!has_chat(root));
                root.chat_live().unwrap().machines.plugins[0].manifest.api = JustChat::API.into();
                root.chat_live().unwrap().machines.plugins[0].enabled = false;
                assert!(!has_chat(root));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    fn server(id: &str, connected: bool, profiles: Value) -> MachineInfo {
        serde_json::from_value(json!({ "id": id, "name": id, "connected": connected, "profiles": profiles })).unwrap()
    }

    #[test]
    fn new_chats_start_on_the_chosen_working_server_else_the_first_connected_one() {
        let machines = [
            server("old", true, json!([])),
            server("away", false, json!(["chat"])),
            server("near", true, json!(["chat"])),
            server("far", true, json!(["chat"])),
        ];
        let on = |chosen| chat_machine(&machines, chosen).map(|m| m.id.as_str());
        assert_eq!(on(None), Some("near"));
        assert_eq!(on(Some("far")), Some("far"));
        // Still chosen while offline: its offline reason is shown, not another working server's buttons.
        assert_eq!(on(Some("away")), Some("away"));
        // One that starts no chats, or that Gasho lists no more, is passed over.
        assert_eq!(on(Some("old")), Some("near"));
        assert_eq!(on(Some("gone")), Some("near"));
        assert_eq!(chat_machine(&machines[..2], None).map(|m| m.id.as_str()), Some("away"));
        assert_eq!(chat_machine(&machines[..1], None), None);
    }

    #[test]
    fn a_working_server_says_which_agents_it_cannot_start_a_chat_with_as_gasho_web_does() {
        let mut machine = server("machine", true, json!(["chat"]));
        let problems = |machine: &MachineInfo| Agent::ALL.map(|agent| agent_problem(machine, agent));
        // One that does not tell its agents starts only Claude Code.
        let old = "この working server の gasho-daemon は、このエージェントを起動できません。";
        assert_eq!(problems(&machine), [None, Some(old), Some(old)]);

        machine.agents = serde_json::from_value(json!({
            "claude": { "status": "loginRequired", "canLaunch": true },
            "codex": { "status": "available", "canLaunch": false },
        }))
        .unwrap();
        assert_eq!(
            problems(&machine),
            [
                Some("ログインが要ります。"),
                Some("この working server では起動できません。"),
                Some("この working server に入っていません。"),
            ]
        );

        machine.agents = serde_json::from_value(json!({
            "claude": { "status": "available", "canLaunch": true },
            "codex": { "status": "available", "canLaunch": true },
            "antigravity": { "status": "available", "canLaunch": true, "operations": ["model"] },
        }))
        .unwrap();
        assert_eq!(
            problems(&machine),
            [
                None,
                None,
                Some("この working server の gasho-daemon は、このエージェントのチャットに対応していません。"),
            ]
        );
        machine.agents.get_mut("antigravity").unwrap().operations = Some(vec!["chat".into()]);
        assert_eq!(problems(&machine), [None, None, None]);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_working_server_that_cannot_start_chats_says_why_as_gasho_web_does() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| super::super::tests::root_for_test("", "", cx));
            root.update(cx, |root, _| {
                let live = prepare(root);
                let problem = |live: &Live| machine_problem(live, &live.machines.list[0]);
                assert_eq!(problem(live), None);
                live.machines.plugins[0].daemon.clear();
                assert_eq!(
                    problem(live).as_deref(),
                    Some("Working server で Just Chat の daemon の部分が動いていません。")
                );
                live.machines.list[0].profiles.clear();
                assert_eq!(
                    problem(live).as_deref(),
                    Some(
                        "Working server の gasho-daemon はチャットを起動できません。gasho-daemon を更新してください。"
                    )
                );
                live.machines.list[0].connected = false;
                assert_eq!(problem(live).as_deref(), Some("Working server はオフラインです。"));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn a_new_chat_starts_claude_code_with_opus_and_the_others_with_their_defaults() {
        assert_eq!(
            Agent::ALL.map(|agent| json!(agent.new_chat())),
            [
                json!({ "agent": "claude", "model": "opus" }),
                json!({ "agent": "codex" }),
                json!({ "agent": "antigravity" }),
            ]
        );
        assert_eq!(Agent::ALL.map(Agent::start_name), ["Claude", "GPT", "Gemini"]);
    }

    /// What the app sends gasho-hub of the types `kinds`, through a hub of its own on this machine.
    #[cfg(target_os = "linux")]
    fn hub(kinds: &'static [&'static str]) -> (String, impl Fn() -> Value) {
        use std::{net::TcpListener, sync::mpsc, thread, time::Duration};

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let (sent_tx, sent_rx) = mpsc::channel();
        thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            let mut socket = tungstenite::accept(stream).unwrap();
            while let Ok(tungstenite::Message::Text(text)) = socket.read() {
                let message: Value = serde_json::from_str(text.as_str()).unwrap();
                if message["type"].as_str().is_some_and(|kind| kinds.contains(&kind)) {
                    sent_tx.send(message).unwrap();
                }
            }
        });
        (format!("http://{addr}"), move || {
            sent_rx.recv_timeout(Duration::from_secs(5)).unwrap()
        })
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_first_screen_starts_a_chat_on_the_chosen_working_server_and_opens_it_once_kept() {
        use std::{sync::mpsc, time::Duration};

        let (url, next) = hub(&["plugin.request", "plugin.shared", "session.launch"]);
        gpui_platform::headless().run(move |cx| {
            let root = cx.new(|cx| super::super::tests::root_for_test("", "", cx));
            root.update(cx, |root, cx| {
                let live = root.chat_live().unwrap();
                let (connected_tx, connected_rx) = mpsc::channel();
                let client = super::super::ws::Client::start(
                    &url,
                    &live.connected.device,
                    super::super::ws::Options::default(),
                    move |event| {
                        if event == super::super::ws::Event::Connected {
                            connected_tx.send(event).ok();
                        }
                    },
                )
                .unwrap();
                live.ws = Some((client, cx.spawn(async |_, _| {})));
                root.ws_event(connected_rx.recv_timeout(Duration::from_secs(5)).unwrap(), cx);

                let live = prepare(root);
                live.machines.list[0].agents = serde_json::from_value(json!({
                    "claude": { "status": "available", "canLaunch": true }
                }))
                .unwrap();
                let mut other = live.machines.list[0].clone();
                other.id = "other".into();
                live.machines.list.insert(0, other);
                let running = live.machines.plugins[0].daemon["machine"].clone();
                live.machines.plugins[0].daemon.insert("other".into(), running);
                live.chat.select(Page::New);
                live.chat.lists.insert("machine".into(), Ok(Vec::new()));
                live.chat.lists.insert("other".into(), Ok(Vec::new()));

                // Kept on the Gasho server, where gasho-web's Just Chat keeps it.
                root.set_chat_machine("machine", cx);
                let mut shared = next();
                assert!(shared.as_object_mut().unwrap().remove("requestId").is_some());
                assert_eq!(
                    shared,
                    json!({ "type": "plugin.shared", "plugin": "just-chat", "key": "workingServer", "value": "machine" })
                );
                root.chat_live().unwrap().machines.plugins[0]
                    .shared
                    .insert(WORKING_SERVER.into(), json!("machine"));

                root.chat_start(Agent::Claude, cx);
                let create = next();
                assert_eq!(
                    (&create["machine"], &create["method"], &create["params"]),
                    (&json!("machine"), &json!("create"), &json!({ "agent": "claude", "model": "opus" }))
                );
                // The first screen waits, saying so on the button, while the chat is made and its session starts.
                let live = root.chat_live().unwrap();
                assert!(live.chat.page == Page::New);
                assert_eq!(live.chat.starting, Some(Agent::Claude));
                let mut made = chat();
                made["agent"] = json!("claude");
                made["model"] = json!("opus");
                made.as_object_mut().unwrap().remove("effort");
                root.chat_result(create["requestId"].as_str().unwrap(), Ok(made.clone()), cx);

                let launch = next();
                assert_eq!(
                    (&launch["machine"], &launch["agent"], &launch["model"], &launch["profile"]),
                    (&json!("machine"), &json!("claude"), &json!("opus"), &json!("chat"))
                );
                assert!(root.chat_live().unwrap().chat.page == Page::New);
                let launched = CommandResult {
                    ok: true,
                    session_id: Some("session".into()),
                    ..CommandResult::default()
                };
                root.chat_command_result(launch["requestId"].as_str().unwrap(), &launched, cx);

                let attach = next();
                assert_eq!(
                    (&attach["method"], &attach["params"]),
                    (&json!("attach"), &json!({ "id": "chat", "sessionId": "session" }))
                );
                assert!(root.chat_live().unwrap().chat.page == Page::New);
                made["sessionId"] = json!("session");
                root.chat_result(attach["requestId"].as_str().unwrap(), Ok(made), cx);

                let live = root.chat_live().unwrap();
                let key = Key::new("machine", "chat");
                assert!(live.chat.page == Page::Chat(key.clone()));
                assert_eq!(live.chat.starting, None);
                assert_eq!(live.chat.chat(&key).unwrap().session_id.as_deref(), Some("session"));
                assert!(matches!(live.chat.conversation.phase, Phase::Waiting(_)));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_working_server_is_set_in_just_chats_settings_on_the_plugins_screen() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| super::super::tests::root_for_test("", "", cx));
            root.update(cx, |root, cx| {
                let live = prepare(root);
                live.chat.select(Page::New);
                let (mut info, machines) = (live.machines.plugins[0].clone(), live.machines.list.clone());
                assert!(settings(&info, &machines, true, cx).is_some());
                // An older Just Chat's first screen has no such setting.
                info.manifest.api = "1.24".into();
                assert!(settings(&info, &machines, true, cx).is_none());

                root.chat_settings(cx);
                assert_eq!(root.chat_live().unwrap().route, Route::Plugins);
                assert!(root.plugins.settings_open(JustChat::ID));
                // Pressed again, they stay open.
                root.go(Route::JustChat, cx);
                root.chat_settings(cx);
                assert!(root.plugins.settings_open(JustChat::ID));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // gasho-web's Just Chat's `NewChat`: `size-12` for the icon, `gap-3` under it, `gap-6` between the parts, and the
    // buttons `h-10`, `gap-2` apart.
    #[cfg(target_os = "linux")]
    #[gpui::test]
    fn the_first_screen_is_laid_out_as_gasho_webs(app: &mut gpui::TestAppContext) {
        let (root, cx) = crate::ui::parts::window_for_test(app, |cx| {
            let mut root = super::super::tests::root_for_test("", "", cx);
            let live = prepare(&mut root);
            live.chat.select(Page::New);
            live.chat.lists.insert("machine".into(), Ok(Vec::new()));
            root
        });
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        let bounds = |cx: &mut gpui::VisualTestContext, id: &'static str| cx.debug_bounds(id).expect("drawn");
        let icon = bounds(cx, "chat-start-icon");
        assert_eq!((f32::from(icon.size.width), f32::from(icon.size.height)), (48., 48.));
        let head = bounds(cx, "chat-start-head");
        let buttons = bounds(cx, "chat-start-buttons");
        let place = bounds(cx, "chat-start-place");
        assert_eq!(f32::from(buttons.top() - head.bottom()), 24.);
        assert_eq!(f32::from(place.top() - buttons.bottom()), 24.);
        let [claude, codex, antigravity] =
            ["chat-start-claude", "chat-start-codex", "chat-start-antigravity"].map(|id| bounds(cx, id));
        for button in [claude, codex, antigravity] {
            assert_eq!(f32::from(button.size.height), 40.);
            assert_eq!(button.top(), claude.top());
        }
        assert_eq!(f32::from(codex.left() - claude.right()), 8.);
        assert_eq!(f32::from(antigravity.left() - codex.right()), 8.);
        // In the middle, as `items-center` and `justify-center` put them.
        let middle = |b: gpui::Bounds<gpui::Pixels>| f32::from(b.left() + b.right()) / 2.;
        assert!((middle(icon) - (middle(claude) + middle(antigravity)) / 2.).abs() < 1.);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn failed_launch_keeps_created_chat_selected_and_retries_in_the_same_directory() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| super::super::tests::root_for_test("", "", cx));
            root.update(cx, |root, cx| {
                let live = prepare(root);
                live.chat.page = Page::New;
                live.chat.starting = Some(Agent::Codex);
                live.chat
                    .pending
                    .insert("create".into(), Operation::Create("machine".into()));
                root.chat_result("create", Ok(chat()), cx);

                let live = root.chat_live().unwrap();
                let key = Key::new("machine", "chat");
                assert!(live.chat.page == Page::Chat(key.clone()));
                let retained = live.chat.chat(&key).unwrap();
                assert!(retained.session_id.is_none());
                assert!(matches!(&live.chat.conversation.phase, Phase::StartFailed(reason) if !reason.is_empty()));
                assert_eq!(
                    serde_json::to_value(launch_command("retry".into(), &key, retained)).unwrap(),
                    json!({
                        "type": "session.launch", "requestId": "retry", "machine": "machine",
                        "cwd": "/just-chat/chats/chat", "agent": "codex", "effort": "high",
                        "trust": true, "profile": "chat"
                    })
                );

                let before = root.next_request;
                root.chat_retry_launch(cx);
                assert_eq!(root.next_request, before + 1);
                let live = root.chat_live().unwrap();
                assert_eq!(live.chat.lists["machine"].as_ref().unwrap().len(), 1);
                assert!(live.chat.chat(&key).unwrap().session_id.is_none());
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_missing_session_is_resumed_only_once_until_explicitly_reopened() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| super::super::tests::root_for_test("", "", cx));
            root.update(cx, |root, cx| {
                let live = prepare(root);
                let key = Key::new("machine", "chat");
                let mut saved: Chat = serde_json::from_value(chat()).unwrap();
                saved.session_id = Some("old".into());
                live.chat.requested.insert(key.machine.clone());
                live.chat.put(&key.machine, saved);
                live.chat.select(Page::Chat(key.clone()));
                live.machines.list[0].connected = false;

                let before = root.next_request;
                root.chat_sync(cx);
                assert_eq!(root.next_request, before);
                let live = root.chat_live().unwrap();
                live.machines.list[0].connected = true;
                live.chat.requested.insert(key.machine.clone());

                root.chat_sync(cx);
                assert_eq!(root.next_request, before + 1);
                assert!(matches!(
                    root.chat_live().unwrap().chat.conversation.phase,
                    Phase::OpenFailed(_)
                ));
                root.chat_sync(cx);
                assert_eq!(root.next_request, before + 1);
                let live = root.chat_live().unwrap();
                assert!(live.chat.chat(&key).is_some());
                live.chat.select(Page::Chat(key.clone()));
                live.chat.pending.insert("open".into(), Operation::Open(key));
                let mut opened = chat();
                opened["sessionId"] = json!("old");
                root.chat_result("open", Ok(opened), cx);
                root.chat_sync(cx);
                assert_eq!(root.next_request, before + 2);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn recently_started_sessions_wait_and_clear_finds_the_replacement() {
        let mut chat: Chat = serde_json::from_value(chat()).unwrap();
        chat.session_id = Some("old".into());
        let now = Instant::now();
        let mut conversation = Conversation::default();
        conversation.phase = Phase::Starting;
        conversation.started(Ok(()), now);
        assert_eq!(conversation.next(&chat, true, false, now), Next::Waiting);
        assert_eq!(
            conversation.next(&chat, true, false, now + FRESH_FOR),
            Next::Resume("old")
        );
        conversation.started(Ok(()), now + FRESH_FOR);
        assert_eq!(conversation.next(&chat, true, false, now + FRESH_FOR * 2), Next::Hold);
        assert!(matches!(conversation.phase, Phase::OpenFailed(_)));

        let machine = serde_json::from_value(json!({
            "id": "machine", "name": "Working server", "connected": true,
            "sessions": [
                { "sessionId": "ordinary", "cwd": "/work", "previousSessionIds": ["old"] },
                { "sessionId": "new", "cwd": chat.cwd, "profile": "chat", "previousSessionIds": ["old"] }
            ]
        }))
        .unwrap();
        assert_eq!(session(&machine, chat.session_id.as_deref()).unwrap().session_id, "new");
    }
}
