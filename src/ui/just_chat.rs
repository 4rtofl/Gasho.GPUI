use std::collections::{HashMap, HashSet};

use gasho_gpui::chat_availability::chat_availability;
use gasho_gpui::plugin_call::{CALL_TIMEOUT, CallOutcome, PluginCall, PluginCalls};
use gasho_gpui::state::{CODEX, SessionProfile};
use gasho_gpui::usage::{now_ms, relative_time};
use gasho_gpui_just_chat::{
    Agent, Chat, ChatList, Choice, Conversation, FRESH_FOR, JustChat, Key, LAST_CHOICE, Next, Options, Phase, view,
};
use gpui::AnyElement;
use serde_json::{Value, json};
use view::{Action, Field};

use super::builtin_plugins::JUST_CHAT;
use super::theme::*;
use super::*;

#[derive(Default)]
pub(super) struct ChatPage {
    page: Page,
    pub(super) editing: bool,
    confirm_remove: bool,
    choice: Option<Choice>,
    last_choice: Option<Choice>,
    picker: Option<Field>,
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
        self.picker = None;
        self.choice = None;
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
}

fn machine<'a>(live: &'a Live, id: &str) -> Option<&'a MachineInfo> {
    live.machines.list.iter().find(|machine| machine.id == id)
}

fn agents(machine: &MachineInfo) -> Vec<Agent> {
    if machine.agents.is_empty() {
        return vec![Agent::Claude];
    }
    [Agent::Claude, Agent::Codex]
        .into_iter()
        .filter(|agent| {
            machine
                .agents
                .get(agent.id())
                .is_some_and(|info| info.can_launch && info.status != "loginRequired")
        })
        .collect()
}

fn models(machine: &MachineInfo) -> Vec<(String, String)> {
    if machine.models.is_empty() {
        [
            ("default", "Default"),
            ("opus", "Opus"),
            ("sonnet", "Sonnet"),
            ("haiku", "Haiku"),
        ]
        .map(|(id, name)| (id.into(), name.into()))
        .into()
    } else {
        machine.models.iter().map(|m| (m.id.clone(), m.name.clone())).collect()
    }
}

fn can_start(machine: &MachineInfo) -> bool {
    machine.profiles.contains(&SessionProfile::Chat)
}

fn source_problem(live: &Live, machine: &MachineInfo) -> Option<String> {
    chat_availability(&live.machines.plugins, machine)
        .err()
        .map(str::to_owned)
}

fn start_problem(live: &Live, machine: &MachineInfo) -> Option<String> {
    source_problem(live, machine).or_else(|| {
        agents(machine)
            .is_empty()
            .then(|| "Claude Code も Codex も使えません。".into())
    })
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

fn fit(mut choice: Choice, machine: &MachineInfo) -> Option<Choice> {
    let agents = agents(machine);
    if !agents.contains(&choice.options.agent) {
        choice.options.agent = *agents.first()?;
    }
    choice.options.model = choice
        .options
        .model
        .filter(|model| choice.options.agent == Agent::Claude && models(machine).iter().any(|(id, _)| id == model));
    choice.options.effort = choice
        .options
        .effort
        .filter(|e| choice.options.agent.efforts().contains(&e.as_str()));
    Some(choice)
}

fn choice(live: &Live) -> Option<Choice> {
    let ready = |m: &&MachineInfo| start_problem(live, m).is_none();
    let last = JUST_CHAT
        .installed(&live.machines.plugins)
        .and_then(|info| info.shared.get(LAST_CHOICE))
        .and_then(|last| serde_json::from_value::<Choice>(last.clone()).ok());
    let chosen = live
        .chat
        .choice
        .as_ref()
        .or(last.as_ref())
        .or(live.chat.last_choice.as_ref());
    let mut usable = live.machines.list.iter().filter(ready);
    let machine = usable
        .clone()
        .find(|m| chosen.is_some_and(|c| c.machine == m.id))
        .or_else(|| usable.next())?;
    let options = chosen.map_or(
        Options {
            agent: Agent::Claude,
            model: None,
            effort: None,
        },
        |c| c.options.clone(),
    );
    fit(
        Choice {
            machine: machine.id.clone(),
            options,
        },
        machine,
    )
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
            Operation::Create(machine) => match decode::<Chat>(result) {
                Ok(chat) => {
                    let key = Key::new(&machine, &chat.id);
                    state.select(Page::Chat(key.clone()));
                    state.put(&machine, chat.clone());
                    self.chat_launch(key, chat, cx);
                }
                Err(error) => state.error = Some(error),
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
                        if starting {
                            state.start_errors.insert(key, error.clone());
                        }
                        state.conversation.started(Err(error), Instant::now());
                    }
                }
            }
            Operation::Attach(key, session_id) => match decode::<Chat>(result) {
                Ok(chat) => {
                    state.unattached.remove(&key);
                    state.put(&key.machine, chat);
                }
                Err(error) => {
                    state.unattached.insert(key, session_id);
                    state.error = Some(format!("セッションをチャットの一覧に保存できませんでした。{error}"));
                }
            },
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

    fn chat_create(&mut self, cx: &mut Context<Self>) {
        let Some(live) = self.chat_live() else { return };
        let Some(choice) = choice(live).filter(|choice| {
            !live.chat.working && matches!(live.link, Link::Online) && live.chat.lists.contains_key(&choice.machine)
        }) else {
            return;
        };
        live.chat.last_choice = Some(choice.clone());
        let id = self.request_id();
        let Some(live) = self.chat_live() else { return };
        live.send(&ClientToHub::PluginShared {
            request_id: id,
            plugin: JustChat::ID.into(),
            key: LAST_CHOICE.into(),
            value: json!(choice),
        })
        .ok();
        self.chat_call(
            Operation::Create(choice.machine.clone()),
            call(&choice.machine, "create", json!(choice.options), Some("チャットを作る")),
            cx,
        );
    }

    fn chat_launch(&mut self, key: Key, chat: Chat, cx: &mut Context<Self>) {
        let Some(live) = self.chat_live() else { return };
        if !matches!(live.link, Link::Online)
            || machine(live, &key.machine).is_none_or(|m| start_problem(live, m).is_some())
        {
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

    fn chat_pick(&mut self, field: Field, value: String, cx: &mut Context<Self>) {
        let Some(live) = self.chat_live() else { return };
        let Some(mut choice) = choice(live).filter(|_| !live.chat.working) else {
            return;
        };
        match field {
            Field::Machine => choice.machine = value,
            Field::Agent => choice.options.agent = if value == CODEX { Agent::Codex } else { Agent::Claude },
            Field::Model => choice.options.model = (!value.is_empty()).then_some(value),
            Field::Effort => choice.options.effort = (!value.is_empty()).then_some(value),
        }
        live.chat.choice = machine(live, &choice.machine)
            .filter(|m| start_problem(live, m).is_none())
            .and_then(|m| fit(choice, m));
        live.chat.picker = None;
        cx.notify();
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
            Page::New => view::Panel::New(chat_form(live, online)),
            Page::Chat(key) => chat_panel(root, live, key, online, cx),
        }
    };
    let dispatch = cx.listener(|root, action: &Action, _, cx| match action {
        Action::Refresh => root.chat_refresh(cx),
        Action::List => root.chat_page(Page::List, cx),
        Action::New => root.chat_page(Page::New, cx),
        Action::Select(key) => root.chat_select(key.clone(), cx),
        Action::Toggle(field) => {
            if let Some(live) = root.chat_live() {
                live.chat.picker = (live.chat.picker != Some(*field)).then_some(*field);
                cx.notify();
            }
        }
        Action::Pick(field, value) => root.chat_pick(*field, value.clone(), cx),
        Action::Create => root.chat_create(cx),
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
        narrow: width < 680.,
        online,
        idle: !state.working,
    }
    .render(&CHAT_THEME, std::rc::Rc::new(dispatch))
    .into_any_element()
}

fn chat_form(live: &Live, online: bool) -> view::Form {
    let mut form = view::Form {
        fields: Vec::new(),
        open: live.chat.picker,
        can_create: false,
        unavailable: Vec::new(),
        error: live.chat.error.clone(),
    };
    if !online {
        form.unavailable.push("Gasho サーバーへの接続を待っています…".into());
    } else if let Some(choice) = choice(live)
        && let Some(machine) = machine(live, &choice.machine)
    {
        form.can_create = live.chat.lists.contains_key(&machine.id);
        form.fields.push(view::Picker {
            field: Field::Machine,
            selected: choice.machine,
            options: live
                .machines
                .list
                .iter()
                .map(|m| {
                    let problem = start_problem(live, m);
                    view::OptionRow {
                        id: m.id.clone(),
                        label: problem
                            .as_ref()
                            .map_or_else(|| m.name.clone(), |p| format!("{}（{p}）", m.name)),
                        enabled: problem.is_none(),
                    }
                })
                .collect(),
        });
        let agent = choice.options.agent;
        form.fields.push(view::Picker {
            field: Field::Agent,
            selected: agent.id().into(),
            options: agents(machine).into_iter().map(|a| option(a.id(), a.label())).collect(),
        });
        let default = || std::iter::once(option("", "Gasho の既定"));
        if agent == Agent::Claude {
            form.fields.push(view::Picker {
                field: Field::Model,
                selected: choice.options.model.unwrap_or_default(),
                options: default()
                    .chain(models(machine).into_iter().map(|(id, name)| option(id, name)))
                    .collect(),
            });
        }
        form.fields.push(view::Picker {
            field: Field::Effort,
            selected: choice.options.effort.unwrap_or_default(),
            options: default()
                .chain(agent.efforts().iter().map(|&effort| option(effort, effort)))
                .collect(),
        });
    } else {
        form.unavailable = live
            .machines
            .list
            .iter()
            .filter_map(|m| start_problem(live, m).map(|p| format!("{}：{p}", m.name)))
            .collect();
        if form.unavailable.is_empty() {
            form.unavailable
                .push("チャットを起動できる working server がありません。".into());
        }
    }
    form
}

fn option(id: impl Into<String>, label: impl Into<String>) -> view::OptionRow {
    view::OptionRow {
        id: id.into(),
        label: label.into(),
        enabled: true,
    }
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
                "id": "just-chat", "enabled": true, "manifest": { "api": "1.24" },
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
    fn one_palette_entry_and_the_machine_picker_use_the_same_availability() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| super::super::tests::root_for_test("", "", cx));
            root.update(cx, |root, _| {
                let live = prepare(root);
                let mut old = live.machines.list[0].clone();
                old.id = "old".into();
                old.name = "Old server".into();
                old.profiles.clear();
                live.machines.list.push(old);
                let Screen::Connected(live) = &root.screen else {
                    unreachable!()
                };
                let entries = root.palette_entries(live, &root.lists(live));
                let chat: Vec<_> = entries
                    .iter()
                    .filter(|entry| entry.item.label.contains("Chat"))
                    .collect();
                assert_eq!(chat.len(), 1);
                assert_eq!(chat[0].item.label, "Chat");
                assert!(matches!(&chat[0].command, Command::Chat));
                let form = chat_form(live, true);
                let machines = &form.fields[0].options;
                assert!(matches!(form.fields[0].field, Field::Machine));
                assert!(machines[0].enabled);
                assert!(!machines[1].enabled);
                let reason = chat_availability(&live.machines.plugins, &live.machines.list[1]).unwrap_err();
                assert!(machines[1].label.contains(reason));

                // As gasho-web's, offered while Just Chat is enabled, though no working server can start one.
                let has_chat = |root: &Root| {
                    let Screen::Connected(live) = &root.screen else {
                        unreachable!()
                    };
                    root.palette_entries(live, &root.lists(live))
                        .iter()
                        .any(|entry| entry.item.label.contains("Chat"))
                        && live.has_chat()
                };
                root.chat_live().unwrap().machines.list[0].connected = false;
                root.chat_live().unwrap().link = Link::Stopped;
                assert!(has_chat(root));
                root.chat_live().unwrap().machines.plugins[0].enabled = false;
                assert!(!has_chat(root));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn failed_launch_keeps_created_chat_selected_and_retries_in_the_same_directory() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| super::super::tests::root_for_test("", "", cx));
            root.update(cx, |root, cx| {
                let live = prepare(root);
                live.chat.page = Page::New;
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
