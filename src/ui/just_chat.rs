// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use crate::ui::theme::rgb;
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use gasho_gpui::chat_availability::chat_availability;
use gasho_gpui::just_chat::{
    Agent, Chat, ChatList, Conversation, FRESH_FOR, JustChat, Key, Next, Phase, WORKING_SERVER,
};
use gasho_gpui::plugin::PluginInfo;
use gasho_gpui::plugin_call::{CALL_TIMEOUT, CallOutcome, PluginCall, PluginCalls};
use gasho_gpui::state::SessionProfile;
use gasho_gpui::usage::now_ms;
use gpui::{AnyElement, FontWeight, SharedString, px};
use serde_json::{Value, json};

use super::anim::{GroupHoverExt, HoverColorsExt};
use super::builtin_plugins::JUST_CHAT;
use super::icons::icon;
use super::tab_stops::Stops;
use super::theme::*;
use super::*;

#[cfg(all(test, target_os = "linux"))]
mod key_tests;
#[cfg(all(test, target_os = "linux"))]
mod lost_tests;
mod page;
mod view;
#[cfg(all(test, target_os = "linux"))]
mod view_tests;

pub(super) use view::JustChatView;

#[derive(Default)]
pub(super) struct ChatPage {
    page: Page,
    pub(super) editing: bool,
    confirm_remove: bool,
    /// The chat the first screen is starting, until its session started or could not.
    starting: Option<Starting>,
    calls: PluginCalls,
    lists: HashMap<String, Result<Vec<Chat>, String>>,
    requested: HashSet<String>,
    snapshot: bool,
    pending: HashMap<String, Operation>,
    chats: HashMap<Key, Opened>,
    fresh: HashMap<(String, String), Instant>,
    unattached: HashMap<Key, String>,
    start_errors: HashMap<Key, String>,
    /// Why the first screen could not make a chat.
    error: Option<String>,
    /// The page's controls, which Tab comes to.
    pub(super) stops: Stops,
    /// What the list of the chats scrolls in.
    list_scroll: ScrollHandle,
}

/// What a chat opened is at, and what it said. Each has its own: another can be opened while it waits, and its answer
/// changes nothing of that one's.
#[derive(Default)]
struct Opened {
    conversation: Conversation,
    error: Option<String>,
    warning: Option<String>,
    given: Given,
}

/// How the chat was given its session, which the words that it could not be kept in the list begin with.
#[derive(Clone, Copy, Default)]
enum Given {
    Launched,
    Resumed,
    /// It went on under another id (`/clear`). gasho-web keeps that one without a word if it cannot; here the chat then
    /// has the button that tries again, and so it says why.
    #[default]
    Renewed,
}

struct Starting {
    agent: Agent,
    /// The request that makes the chat.
    request: String,
    /// The chat, once made.
    chat: Option<Key>,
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

/// What an answer leaves to be asked for next.
enum Then {
    Launch(Key, Chat),
    Attach(Key, String),
    Remove(Key),
}

/// What [`Root::chat_sync`] does for the page, once the lists are asked for.
enum Step {
    /// Nothing, until what is waited for comes.
    Wait,
    /// The page as it is now, drawn again.
    Draw,
    Select(Key),
    /// No conversation shows.
    Hide,
    /// The conversation of the session `id`: `open`, unless it is open already; `attach`, to be kept with the chat.
    Show {
        key: Key,
        id: String,
        open: bool,
        attach: bool,
    },
    Resume(Key, String),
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

impl Operation {
    /// The chat it is of: none for a list, and for a chat not made yet.
    fn chat(&self) -> Option<&Key> {
        match self {
            Self::List(_) | Self::Create(_) => None,
            Self::Open(key)
            | Self::Launch(key)
            | Self::Resume(key)
            | Self::Attach(key, _)
            | Self::Rename(key)
            | Self::End(key)
            | Self::Remove(key) => Some(key),
        }
    }
}

impl ChatPage {
    /// A chat is open on it, whose session is `session` of `machine`.
    #[cfg(all(test, target_os = "linux", feature = "canary"))]
    pub(super) fn for_test(machine: &str, session: &str) -> Self {
        let chat = json!({
            "id": "c1", "agent": "claude", "createdAt": 1_796_700_000_000_f64, "cwd": "/repo", "sessionId": session
        });
        Self {
            page: Page::Chat(Key::new(machine, "c1")),
            lists: HashMap::from([(machine.into(), Ok(vec![serde_json::from_value(chat).expect("a chat")]))]),
            ..Self::default()
        }
    }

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
        // A chat opened again starts over, unless it waits for an answer. Why its session could not be kept in the list
        // is still said, with the button that tries again.
        if let Page::Chat(key) = &page
            && !self.busy(key)
            && let Some(before) = self.chats.remove(key)
            && self.unattached.contains_key(key)
        {
            *self.opened(key) = Opened {
                error: before.error,
                given: before.given,
                ..Opened::default()
            };
        }
        self.page = page;
        self.editing = false;
        self.confirm_remove = false;
        self.starting = None;
        self.error = None;
    }

    pub(super) fn enter(&mut self) {
        if self.starting.is_none() && !self.selected().is_some_and(|key| self.busy(key)) {
            self.requested.clear();
            // The latest is picked from the lists read now. Those known are all there is while not connected.
            if self.snapshot {
                self.lists.clear();
            }
            self.select(Page::Latest);
        }
    }

    /// Whether an operation of the chat waits for its answer.
    fn busy(&self, key: &Key) -> bool {
        self.pending.values().any(|operation| operation.chat() == Some(key))
    }

    /// Whether the working server's list waits to be read, the one known showing meanwhile.
    fn listing(&self, machine: &str) -> bool {
        (self.pending.values()).any(|operation| matches!(operation, Operation::List(id) if id == machine))
    }

    fn opened(&mut self, key: &Key) -> &mut Opened {
        self.chats.entry(key.clone()).or_default()
    }

    fn phase(&self, key: &Key) -> &Phase {
        self.chats
            .get(key)
            .map_or(&Phase::Unopened, |chat| &chat.conversation.phase)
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

    fn selected(&self) -> Option<&Key> {
        match &self.page {
            Page::Chat(key) => Some(key),
            _ => None,
        }
    }

    /// The chat could not be removed: it says `why`, and asks whether to no more, as on gasho-web.
    fn not_removed(&mut self, key: &Key, why: String) {
        if self.selected() == Some(key) {
            self.confirm_remove = false;
        }
        self.opened(key).error = Some(why);
    }

    /// The chat the first screen started opens, once its session started or could not, as gasho-web's opens it then.
    /// Its conversation goes on as the start left it.
    fn open_started(&mut self, key: &Key) {
        if self.starting.take_if(|s| s.chat.as_ref() == Some(key)).is_some() {
            self.page = Page::Chat(key.clone());
        }
    }

    /// The answer `result` to the request `id`, which asked for `operation`.
    fn answered(
        &mut self,
        id: &str,
        operation: Operation,
        result: Result<Value, String>,
        now: Instant,
    ) -> Option<Then> {
        match operation {
            Operation::List(machine) => {
                let list = decode::<ChatList>(result).map(|list| list.chats);
                self.lists.insert(machine, list);
            }
            // Made, its session starts at once, as the first screen waits.
            Operation::Create(machine) => match decode::<Chat>(result) {
                Ok(chat) => {
                    let key = Key::new(&machine, &chat.id);
                    self.put(&machine, chat.clone());
                    if let Some(starting) = self.starting.as_mut().filter(|s| s.request == id) {
                        starting.chat = Some(key.clone());
                    }
                    return Some(Then::Launch(key, chat));
                }
                Err(error) => {
                    if self.starting.take_if(|s| s.request == id).is_some() {
                        self.error = Some(error);
                    }
                }
            },
            Operation::Open(key) => match decode::<Chat>(result) {
                Ok(chat) => self.put(&key.machine, chat),
                // Its session came to be listed meanwhile: its conversation shows already.
                Err(_) if *self.phase(&key) == Phase::Open => {}
                Err(error) => self.opened(&key).conversation.phase = Phase::OpenFailed(Some(error)),
            },
            Operation::Launch(key) => return self.session_started(key, Given::Launched, result, now),
            Operation::Resume(key) => return self.session_started(key, Given::Resumed, result, now),
            Operation::Attach(key, session_id) => {
                self.open_started(&key);
                match decode::<Chat>(result) {
                    Ok(chat) => {
                        self.unattached.remove(&key);
                        self.put(&key.machine, chat);
                    }
                    Err(error) => {
                        let opened = self.opened(&key);
                        let not_kept = match opened.given {
                            Given::Launched => "chat-launched-not-kept",
                            Given::Resumed => "chat-resumed-not-kept",
                            Given::Renewed => "chat-session-not-kept",
                        };
                        opened.error = Some(i18n::text_with(not_kept, [("error", error.into())]));
                        self.unattached.insert(key, session_id);
                    }
                }
            }
            Operation::Rename(key) => match decode::<Chat>(result) {
                Ok(chat) => {
                    if self.selected() == Some(&key) {
                        self.editing = false;
                    }
                    self.put(&key.machine, chat);
                }
                Err(error) => self.opened(&key).error = Some(error),
            },
            Operation::End(key) => match result {
                Ok(_) => {
                    let ended = i18n::text("chat-session-ended").into();
                    self.opened(&key).conversation.phase = Phase::OpenFailed(Some(ended));
                    return Some(Then::Remove(key));
                }
                Err(error) => {
                    let why = i18n::text_with("chat-session-not-ended", [("error", error.into())]);
                    self.not_removed(&key, why);
                }
            },
            Operation::Remove(key) => match result {
                Ok(_) => {
                    if let Some(Ok(chats)) = self.lists.get_mut(&key.machine) {
                        chats.retain(|chat| chat.id != key.chat);
                    }
                    self.start_errors.remove(&key);
                    self.unattached.remove(&key);
                    self.chats.remove(&key);
                    if self.selected() == Some(&key) {
                        self.select(Page::Latest);
                    }
                }
                Err(error) => self.not_removed(&key, error),
            },
        }
        None
    }

    /// The chat's session started (`given`: launched or resumed), or could not.
    fn session_started(&mut self, key: Key, given: Given, result: Result<Value, String>, now: Instant) -> Option<Then> {
        let started = result.and_then(|value| {
            value
                .as_str()
                .filter(|id| !id.is_empty())
                .map(str::to_owned)
                .ok_or_else(|| i18n::text("chat-no-session-id").into())
        });
        match started {
            Ok(session_id) => {
                self.start_errors.remove(&key);
                self.fresh
                    .insert((key.machine.clone(), session_id.clone()), now + FRESH_FOR);
                let opened = self.opened(&key);
                opened.conversation.started(Ok(()), now);
                opened.given = given;
                Some(Then::Attach(key, session_id))
            }
            Err(error) => {
                self.open_started(&key);
                self.opened(&key).conversation.started(Err(error.clone()), now);
                if matches!(given, Given::Launched) {
                    self.start_errors.insert(key, error);
                }
                None
            }
        }
    }

    /// What the page does next, once every list it is made of is asked for.
    fn step(&mut self, live: &Live, now: Instant) -> Step {
        if self.page == Page::Latest && self.starting.is_none() {
            let read = |id: &String| self.lists.contains_key(id) && !self.listing(id);
            if !self.requested.iter().all(read) {
                return Step::Wait;
            }
            if let Some((machine, chat, _)) = listed(live, self).first() {
                return Step::Select(Key::new(&machine.id, &chat.id));
            }
        }
        let Some(key) = self.selected().cloned() else {
            return Step::Hide;
        };
        let Some(chat) = self.chat(&key).cloned() else {
            return Step::Hide;
        };
        let Some(machine) = machine(live, &key.machine) else {
            return Step::Hide;
        };
        let current = chat_session(live, self, &key, &chat).map(|s| s.session_id.clone());
        let busy = self.busy(&key);
        let starts = (self.pending.values())
            .any(|o| matches!(o, Operation::Launch(chat) | Operation::Resume(chat) if *chat == key));
        // One listed shows without waiting for the chat to be read. One that is not may have another id in what is read.
        if starts || (current.is_none() && (busy || self.listing(&key.machine))) {
            return Step::Wait;
        }
        self.fresh.retain(|_, until| *until > now);
        if current.is_none()
            && let Some(id) = self.unattached.get(&key).or(chat.session_id.as_ref())
            && self.fresh.contains_key(&(key.machine.clone(), id.clone()))
        {
            return Step::Wait;
        }
        let unattached = self.unattached.contains_key(&key);
        if current.is_none() && unattached {
            return Step::Hide;
        }
        let opened = self.opened(&key);
        match (opened.conversation).next(&chat, machine.connected, current.is_some(), now) {
            Next::Show => {
                let Some(id) = current else { return Step::Draw };
                let attach = !busy && chat.session_id.as_deref() != Some(&id) && !unattached;
                if attach {
                    opened.given = Given::Renewed;
                }
                let open = live
                    .detail
                    .as_ref()
                    .is_none_or(|d| !d.transcript().is_for(&key.machine, &id));
                Step::Show { key, id, open, attach }
            }
            Next::Resume(id) => Step::Resume(key, id.to_owned()),
            Next::Launch | Next::Hold | Next::Waiting | Next::Offline => Step::Hide,
        }
    }

    /// Whether the right shows the first screen of a new chat: asked for, or while no chat is open.
    fn on_first_screen(&self) -> bool {
        matches!(self.page, Page::New | Page::Latest | Page::List)
    }
}

/// Whether the page shows a conversation with its message box.
pub(super) fn conversation_visible(live: &Live) -> bool {
    JUST_CHAT.installed(&live.machines.plugins).is_some()
        && live.open_session().is_some_and(|(m, s)| m.connected && s.managed)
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
        .map(Cow::into_owned)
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
    let name = machine.name.as_str();
    if !machine.connected {
        Some(i18n::text_with("common-is-offline", [("name", name.into())]))
    } else if !can_start(machine) {
        Some(i18n::text_with("chat-server-outdated", [("server", name.into())]))
    } else if source_problem(live, machine).is_some() {
        Some(i18n::text_with("chat-server-part-stopped", [("server", name.into())]))
    } else {
        None
    }
}

/// What the band above the Chat page says while Just Chat does not run on the working server new chats start on, though
/// that one is connected and could start them: the first screen then does not say it too.
pub(super) fn stopped(live: &Live) -> Option<String> {
    let machine = (live.route == Route::JustChat).then(|| live_chat_machine(live))??;
    (machine.connected && can_start(machine) && source_problem(live, machine).is_some())
        .then(|| machine_problem(live, machine))?
}

/// Why the working server cannot start a chat of `agent`, as gasho-web's Just Chat says it after the button's name
/// (`agentProblem`): one that does not tell its agents starts only Claude Code, and Antigravity needs a gasho-daemon
/// that starts it as a chat.
fn agent_problem(machine: &MachineInfo, agent: Agent) -> Option<Cow<'static, str>> {
    if machine.agents.is_empty() {
        return (agent != Agent::Claude).then(|| i18n::text("chat-agent-outdated"));
    }
    let Some(info) = machine.agents.get(agent.id()) else {
        return Some(i18n::text("chat-agent-not-installed"));
    };
    if info.status == "loginRequired" {
        Some(i18n::text("chat-agent-logged-out"))
    } else if !info.can_launch {
        Some(i18n::text("chat-agent-cannot"))
    } else if agent == Agent::Antigravity
        && !info
            .operations
            .as_ref()
            .is_some_and(|operations| operations.iter().any(|op| op == "chat"))
    {
        Some(i18n::text("chat-agent-no-chats"))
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

fn chat_session<'a>(live: &'a Live, page: &ChatPage, key: &Key, chat: &Chat) -> Option<&'a SessionInfo> {
    let id = page
        .unattached
        .get(key)
        .map(String::as_str)
        .or(chat.session_id.as_deref());
    session(machine(live, &key.machine)?, id)
}

fn title<'a>(chat: &'a Chat, session: Option<&'a SessionInfo>) -> Cow<'a, str> {
    let title = chat.title(
        session.and_then(|s| s.title.as_deref()),
        session.and_then(|s| s.name.as_deref()),
    );
    title.map_or_else(|| i18n::text("chat-new-chat"), Cow::Borrowed)
}

fn last_used(chat: &Chat, session: Option<&SessionInfo>) -> f64 {
    session.map_or(chat.created_at, |s| {
        chat.created_at
            .max(s.last_activity_at.unwrap_or_default())
            .max(s.started_at.unwrap_or_default())
    })
}

fn listed<'a>(live: &'a Live, page: &'a ChatPage) -> Vec<(&'a MachineInfo, &'a Chat, Option<&'a SessionInfo>)> {
    let mut chats = Vec::new();
    for machine in live.machines.list.iter().filter(|m| source_problem(live, m).is_none()) {
        if let Some(Ok(list)) = page.lists.get(&machine.id) {
            chats.extend(list.iter().map(|chat| {
                let key = Key::new(&machine.id, &chat.id);
                (machine, chat, chat_session(live, page, &key, chat))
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

/// What a launch asks for by its working server: [`gasho_gpui::trial::asks_for_tables`],
/// [`gasho_gpui::trial::asks_for_g2rusl`] and [`gasho_gpui::trial::gassho_mode`].
#[derive(Clone, Copy, Default)]
struct Asks {
    tables: bool,
    g2rusl: bool,
    gassho_mode: Option<bool>,
}

/// The launch of `chat`, which asks for `asks`.
fn launch_command(request_id: String, key: &Key, chat: &Chat, asks: Asks) -> ClientToHub {
    let Asks {
        tables,
        g2rusl,
        gassho_mode,
    } = asks;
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
        tables,
        // A chat has no browser beside it.
        browser: false,
        g2rusl,
        orchestration: false,
        gassho_mode,
    }
}

impl Root {
    fn chat_live(&mut self) -> Option<&mut Live> {
        match &mut self.screen {
            Screen::Connected(live) => Some(live),
            _ => None,
        }
    }

    /// What the page keeps.
    pub(super) fn chat_page_kept<'a>(&self, cx: &'a App) -> &'a ChatPage {
        &self.just_chat.read(cx).page
    }

    /// The window's state and what the page keeps; none while not connected.
    fn chat_shown<'a>(&'a self, cx: &'a App) -> Option<(&'a Live, &'a ChatPage)> {
        match &self.screen {
            Screen::Connected(live) => Some((live, self.chat_page_kept(cx))),
            _ => None,
        }
    }

    /// `change` of what the page keeps, with the window's state beside it; none while not connected. By itself it draws
    /// nothing again.
    fn change_chat<T>(&mut self, cx: &mut App, change: impl FnOnce(&mut Live, &mut ChatPage) -> T) -> Option<T> {
        let Screen::Connected(live) = &mut self.screen else {
            return None;
        };
        Some(self.just_chat.update(cx, |view, _| change(live, &mut view.page)))
    }

    pub(super) fn chat_open(&self) -> bool {
        matches!(&self.screen, Screen::Connected(live) if live.route == Route::JustChat)
    }

    fn chat_send(&mut self, operation: Operation, request_id: String, outbound: Outbound, cx: &mut Context<Self>) {
        let sent = self.change_chat(cx, |live, page| {
            let message = match outbound {
                Outbound::Plugin(call) => page.calls.start(&request_id, &call, Instant::now()),
                Outbound::Session(command) => command,
            };
            match &operation {
                Operation::List(_) | Operation::Open(_) => {}
                Operation::Create(_) => page.error = None,
                operation => {
                    if let Some(key) = operation.chat() {
                        page.opened(key).error = None;
                    }
                }
            }
            let sent = live.send(&message);
            page.pending.insert(request_id.clone(), operation);
            if sent.is_err() {
                page.calls.forget(&request_id);
            }
            sent
        });
        match sent {
            None => return,
            Some(Err(error)) => self.chat_result(&request_id, Err(error.to_string()), cx),
            Some(Ok(())) => cx
                .spawn(async move |this, cx| {
                    cx.background_executor().timer(CALL_TIMEOUT).await;
                    this.update(cx, |this, cx| {
                        this.change_chat(cx, |_, page| page.calls.forget(&request_id));
                        this.chat_result(&request_id, Err(i18n::text("common-no-reply").into()), cx);
                        this.chat_sync(cx);
                    })
                    .ok();
                })
                .detach(),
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
        let asked = self.change_chat(cx, |_, page| {
            let Some(Operation::Launch(key) | Operation::Resume(key) | Operation::End(key)) = page.pending.get(id)
            else {
                return false;
            };
            if result.ok {
                let key = key.clone();
                page.opened(&key).warning.clone_from(&result.warning);
            }
            true
        });
        if asked != Some(true) {
            return;
        }
        self.chat_result(
            id,
            if result.ok {
                Ok(result.session_id.as_ref().map_or(Value::Null, |id| json!(id)))
            } else {
                Err(result
                    .error
                    .clone()
                    .unwrap_or_else(|| i18n::text("chat-unknown-reason").into()))
            },
            cx,
        );
    }

    fn chat_result(&mut self, id: &str, result: Result<Value, String>, cx: &mut Context<Self>) {
        let answered = self.change_chat(cx, |_, page| {
            let operation = page.pending.remove(id)?;
            Some(page.answered(id, operation, result, Instant::now()))
        });
        let Some(then) = answered.flatten() else { return };
        match then {
            Some(Then::Launch(key, chat)) => self.chat_launch(key, chat, cx),
            Some(Then::Attach(key, session_id)) => {
                self.chat_attach(key, session_id, cx);
                cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(FRESH_FOR).await;
                    this.update(cx, |this, cx| this.chat_sync(cx)).ok();
                })
                .detach();
            }
            Some(Then::Remove(key)) => self.chat_remove(key, cx),
            None => {}
        }
        cx.notify();
    }

    pub(super) fn chat_disconnected(&mut self, cx: &mut Context<Self>) {
        let waiting = self.change_chat(cx, |_, page| {
            page.reset_requests();
            // Reads: asked again on the next connection.
            page.pending
                .retain(|_, operation| !matches!(operation, Operation::List(_) | Operation::Open(_)));
            page.pending.keys().cloned().collect::<Vec<_>>()
        });
        for id in waiting.unwrap_or_default() {
            self.chat_result(&id, Err(result_lost().into()), cx);
        }
    }
}

fn decode<T: serde::de::DeserializeOwned>(result: Result<Value, String>) -> Result<T, String> {
    serde_json::from_value(result?)
        .map_err(|e| i18n::text_with("chat-answer-unread", [("error", e.to_string().into())]))
}

impl Root {
    pub(super) fn chat_sync(&mut self, cx: &mut Context<Self>) {
        let Some((live, page)) = self.chat_shown(cx) else {
            return;
        };
        if live.route != Route::JustChat || !page.snapshot || !matches!(live.link, Link::Online) {
            return;
        }
        if JUST_CHAT.installed(&live.machines.plugins).is_none() {
            self.change_chat(cx, |_, page| page.requested.clear());
            self.chat_hide_detail(cx);
            return;
        }
        let read = self.change_chat(cx, |live, page| {
            let ready: HashSet<_> = live
                .machines
                .list
                .iter()
                .filter(|m| source_problem(live, m).is_none())
                .map(|m| m.id.clone())
                .collect();
            page.requested.retain(|m| ready.contains(m));
            // The list known shows until the new one takes its place.
            let read = ready.into_iter().filter(|m| page.requested.insert(m.clone()));
            read.collect::<Vec<_>>()
        });
        for machine in read.unwrap_or_default() {
            self.chat_call(
                Operation::List(machine.clone()),
                call(&machine, "list", Value::Null, None),
                cx,
            );
        }
        let step = self.change_chat(cx, |live, page| page.step(live, Instant::now()));
        match step {
            None | Some(Step::Wait) => return,
            Some(Step::Draw) => {}
            Some(Step::Select(key)) => self.chat_select(key, cx),
            Some(Step::Hide) => self.chat_hide_detail(cx),
            Some(Step::Show { key, id, open, attach }) => {
                if open {
                    self.show_session(&key.machine, &id, Route::JustChat, cx);
                }
                if attach {
                    self.chat_attach(key, id, cx);
                }
            }
            Some(Step::Resume(key, id)) => {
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
        let selected = self.change_chat(cx, |live, page| {
            let again = page.selected() == Some(&key);
            page.select(Page::Chat(key.clone()));
            let listed = page
                .chat(&key)
                .is_some_and(|chat| chat_session(live, page, &key, chat).is_some());
            // Not connected, it opens once connected again.
            let read = matches!(live.link, Link::Online) && !listed && !page.busy(&key);
            (again, read)
        });
        let Some((again, read)) = selected else { return };
        if !again {
            self.chat_hide_detail(cx);
        }
        if read {
            self.chat_call(
                Operation::Open(key.clone()),
                call(&key.machine, "open", json!({"id": key.chat}), None),
                cx,
            );
        }
        self.chat_sync(cx);
        cx.notify();
    }

    fn chat_page(&mut self, page: Page, cx: &mut Context<Self>) {
        if self.change_chat(cx, |_, kept| kept.select(page)).is_none() {
            return;
        }
        self.chat_hide_detail(cx);
        self.chat_sync(cx);
        cx.notify();
    }

    /// The first screen's button of `agent`: makes a chat of it on the working server of the settings, and starts its
    /// session there.
    fn chat_start(&mut self, agent: Agent, cx: &mut Context<Self>) {
        let Some((live, page)) = self.chat_shown(cx) else {
            return;
        };
        if page.starting.is_some() || !page.on_first_screen() || !matches!(live.link, Link::Online) {
            return;
        }
        let Some(machine) = live_chat_machine(live)
            .filter(|m| machine_problem(live, m).is_none() && agent_problem(m, agent).is_none())
            .map(|m| m.id.clone())
        else {
            return;
        };
        let request = self.request_id();
        self.change_chat(cx, |_, page| {
            page.starting = Some(Starting {
                agent,
                request: request.clone(),
                chat: None,
            });
        });
        let create = call(
            &machine,
            "create",
            json!(agent.new_chat()),
            Some(&i18n::text("chat-log-create")),
        );
        self.chat_send(Operation::Create(machine), request, Outbound::Plugin(create), cx);
    }

    /// 「設定で変える」: Just Chat's settings, on the settings screen.
    fn chat_settings(&mut self, cx: &mut Context<Self>) {
        self.open_plugin_settings(JustChat::ID, cx);
    }

    /// Keeps `machine` as the working server new chats start on, for every screen.
    pub(super) fn set_chat_machine(&mut self, machine: &str, cx: &mut Context<Self>) {
        self.set_plugin_shared(JustChat::ID, WORKING_SERVER, json!(machine), cx);
    }

    fn chat_launch(&mut self, key: Key, chat: Chat, cx: &mut Context<Self>) {
        let gassho = trial::gassho_mode(self);
        let asks = self.change_chat(cx, |live, page| {
            let machine = machine(live, &key.machine).filter(|m| {
                matches!(live.link, Link::Online)
                    && machine_problem(live, m).is_none()
                    && agent_problem(m, chat.options.agent).is_none()
            });
            if machine.is_none() {
                page.open_started(&key);
                page.opened(&key).error = Some(i18n::text("chat-server-cannot").into());
                return None;
            }
            page.opened(&key).conversation.phase = Phase::Starting;
            Some(Asks {
                tables: gasho_gpui::trial::asks_for_tables(machine),
                g2rusl: gasho_gpui::trial::asks_for_g2rusl(machine),
                gassho_mode: gasho_gpui::trial::gassho_mode(machine, chat.options.agent.id(), gassho),
            })
        });
        let Some(asks) = asks.flatten() else {
            return;
        };
        self.chat_command(
            Operation::Launch(key.clone()),
            |id| launch_command(id, &key, &chat, asks),
            cx,
        );
    }

    fn chat_attach(&mut self, key: Key, session_id: String, cx: &mut Context<Self>) {
        self.chat_call(
            Operation::Attach(key.clone(), session_id.clone()),
            call(
                &key.machine,
                "attach",
                json!({"id": key.chat, "sessionId": session_id}),
                Some(&i18n::text("chat-log-attach")),
            ),
            cx,
        );
    }

    fn chat_retry_launch(&mut self, cx: &mut Context<Self>) {
        let page = self.chat_page_kept(cx);
        if let Some(key) = page.selected().cloned()
            && !page.busy(&key)
            && !page.unattached.contains_key(&key)
            && let Some(chat) = page.chat(&key).filter(|chat| chat.session_id.is_none()).cloned()
        {
            self.chat_launch(key, chat, cx);
        }
    }

    fn chat_retry_open(&mut self, cx: &mut Context<Self>) {
        if let Some(key) = self.chat_page_kept(cx).selected().cloned() {
            self.chat_select(key, cx);
        }
    }

    fn chat_retry_attach(&mut self, cx: &mut Context<Self>) {
        let page = self.chat_page_kept(cx);
        if let Some(key) = page.selected().cloned()
            && !page.busy(&key)
            && let Some(id) = page.unattached.get(&key).cloned()
        {
            self.chat_attach(key, id, cx);
        }
    }

    fn chat_rename(&mut self, cx: &mut Context<Self>) {
        let title = self.change_chat(cx, |_, page| {
            let key = page.selected().filter(|key| !page.busy(key))?;
            let title = page.chat(key)?.title.clone().unwrap_or_default();
            page.editing = true;
            Some(title)
        });
        if let Some(title) = title.flatten() {
            let name = self.just_chat.read(cx).name.clone();
            name.update(cx, |input, cx| input.set_text(&title, cx));
            cx.notify();
        }
    }

    /// The field of the open chat's new name, while it is being written with nothing over the page.
    pub(super) fn chat_name_field<'a>(&self, cx: &'a App) -> Option<&'a Entity<TextInput>> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        let shown = live.route == Route::JustChat
            && !self.palette_open(cx)
            && live.dialog(cx).is_none()
            && live.launcher_open(cx).is_none()
            // Unlike under an image, the Viewer has the keys.
            && !live.detail.as_ref().is_some_and(trial::viewing_file)
            && !trial::settings_modal_open(self);
        let view = self.just_chat.read(cx);
        (shown && view.page.editing).then_some(&view.name)
    }

    /// What the field of the chat's new name says, as [`Root::input_event`] takes it from the window's own fields.
    pub(super) fn chat_name_event(&mut self, event: &InputEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.chat_name_field(cx).is_none() {
            return;
        }
        match event {
            InputEvent::Submit => self.chat_save_name(cx),
            InputEvent::Tab { back } if !self.tab_over_screen(*back, window, cx) => {
                self.tab_session(*back, window, cx);
            }
            _ => {}
        }
    }

    /// The field of the open chat's new name says the name it has now, and takes nothing while it is saved (gasho-web's
    /// `placeholder={title} disabled={busy}`). It keeps the focus then, which a browser takes from what is disabled: the
    /// next field here is the message box, and Enter pressed once more would send what is written there.
    pub(super) fn sync_chat_name(&mut self, cx: &mut Context<Self>) {
        let Some((live, page)) = self.chat_shown(cx) else {
            return;
        };
        if !page.editing {
            return;
        }
        let Some(key) = page.selected() else { return };
        let Some(chat) = page.chat(key) else { return };
        let has = title(chat, chat_session(live, page, key, chat)).into_owned();
        let saving = (page.pending.values()).any(|o| matches!(o, Operation::Rename(of) if of == key));
        let name = self.just_chat.read(cx).name.clone();
        name.update(cx, |input, cx| {
            input.set_placeholder(has, cx);
            input.set_read_only(saving);
        });
    }

    pub(super) fn chat_cancel_rename(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.chat_open() {
            return false;
        }
        let page = self.chat_page_kept(cx);
        if !page.editing || page.selected().is_some_and(|key| page.busy(key)) {
            return false;
        }
        self.change_chat(cx, |_, page| page.editing = false);
        cx.notify();
        true
    }

    pub(super) fn chat_save_name(&mut self, cx: &mut Context<Self>) {
        let Some((live, page)) = self.chat_shown(cx) else {
            return;
        };
        if page.editing
            && let Some(key) = page.selected().cloned()
            && !page.busy(&key)
            && matches!(live.link, Link::Online)
            && machine(live, &key.machine).is_some_and(|m| source_problem(live, m).is_none())
        {
            let title: String = self
                .just_chat
                .read(cx)
                .name
                .read(cx)
                .text()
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
                    Some(&i18n::text("chat-log-rename")),
                ),
                cx,
            );
        }
    }

    fn chat_confirm_remove(&mut self, confirm: bool, cx: &mut Context<Self>) {
        let page = self.chat_page_kept(cx);
        if !page.selected().is_some_and(|key| page.busy(key)) {
            self.change_chat(cx, |_, page| page.confirm_remove = confirm);
            cx.notify();
        }
    }

    fn chat_end(&mut self, cx: &mut Context<Self>) {
        let Some((live, page)) = self.chat_shown(cx) else {
            return;
        };
        if !page.confirm_remove || !matches!(live.link, Link::Online) {
            return;
        }
        let Some(key) = page.selected().filter(|key| !page.busy(key)).cloned() else {
            return;
        };
        let Some(chat) = page.chat(&key) else { return };
        let Some(machine) = machine(live, &key.machine).filter(|m| source_problem(live, m).is_none()) else {
            return;
        };
        let current = chat_session(live, page, &key, chat).map(|s| s.session_id.clone());
        let pending = page
            .unattached
            .get(&key)
            .or(chat.session_id.as_ref())
            .filter(|id| page.fresh.contains_key(&(machine.id.clone(), (*id).clone())))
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
                Some(&i18n::text("chat-log-delete")),
            ),
            cx,
        );
    }
}

/// Why the working server chosen was not kept, as gasho-web's Just Chat says it: `error`, without the words the settings
/// of the other plugins begin with, or gasho-web's own (`setShared`) where it gives no reason.
fn not_kept(error: &str) -> String {
    let why = (error.strip_prefix(&*super::plugins::Op::Setting.failure())).map_or(error, str::trim_start);
    let why = if why.is_empty() {
        i18n::text("chat-value-not-saved")
    } else {
        why.into()
    };
    i18n::text_with("chat-setting-not-kept", [("why", why.into())])
}

/// Just Chat's section of Gasho's settings, as gasho-web's Just Chat draws it there (`Settings`): the working server new
/// chats start on, picked from a list where those offline cannot be picked, kept on the Gasho server for every screen.
/// A chat already made goes on on the working server it was made on. `errors`: why the settings could not be changed,
/// by plugin and key; `stops`: the focus of the list.
pub(super) fn settings(
    info: &PluginInfo,
    machines: &[MachineInfo],
    enabled: bool,
    errors: &HashMap<(String, String), SharedString>,
    stops: &super::tab_stops::Stops,
    cx: &Context<Root>,
) -> Option<AnyElement> {
    JUST_CHAT.installed(std::slice::from_ref(info))?;
    let candidates: Vec<_> = machines.iter().filter(|m| can_start(m)).collect();
    let current = chat_machine(machines, chosen(info)).map(|m| m.id.as_str());
    let note = |id: &str| div().tw_text_xs().text_color(MUTED_FG()).child(i18n::text(id));
    let control = if candidates.is_empty() {
        note("chat-no-server").into_any_element()
    } else {
        let options = (candidates.iter())
            .map(|m| {
                if m.connected {
                    super::select::SelectOption::new(m.name.clone())
                } else {
                    let label = i18n::text_with("chat-settings-offline", [("server", m.name.as_str().into())]);
                    super::select::SelectOption::new(label).disabled()
                }
            })
            .collect();
        let selected = candidates.iter().position(|m| Some(m.id.as_str()) == current);
        let ids: Vec<String> = candidates.iter().map(|m| m.id.clone()).collect();
        let now = current.map(str::to_owned);
        let pick = enabled.then(|| {
            let listener = cx.listener(move |root, &i: &usize, _, cx| {
                if let Some(machine) = ids.get(i).filter(|&id| Some(id) != now.as_ref()) {
                    root.set_chat_machine(machine, cx);
                }
            });
            Rc::new(move |i, window: &mut Window, cx: &mut App| listener(&i, window, cx)) as super::select::OnPick
        });
        let id = "just-chat-working-server";
        super::select::select(id, stops.get(id, cx), options, selected, pick)
    };
    let error = errors.get(&(info.id.clone(), WORKING_SERVER.to_owned()));
    Some(
        div()
            .max_w(px(512.))
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .tw_text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .child(i18n::text("chat-settings-server"))
                    .child(super::info_tip::info_tip(
                        "chat-server",
                        &i18n::text("chat-settings-server"),
                        i18n::text("chat-settings-server-note"),
                        stops,
                        cx,
                    )),
            )
            .child(control)
            .children(error.map(|error| div().tw_text_xs().text_color(rgb(RED_400)).child(not_kept(error))))
            .into_any_element(),
    )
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
    fn prepare<'a>(root: &'a mut Root, cx: &mut App) -> &'a mut Live {
        root.just_chat.as_mut(cx).page.snapshot = true;
        let live = root.chat_live().unwrap();
        live.route = Route::JustChat;
        live.detail = None;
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
    fn chat_entry_opens_the_latest_chat_or_shows_the_first_screen_without_one() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| super::super::tests::root_for_test("", "", cx));
            root.update(cx, |root, cx| {
                let live = prepare(root, cx);
                live.route = Route::Home;
                root.just_chat.as_mut(cx).page.snapshot = false;
                root.open_chat(cx);

                let live = root.chat_live().unwrap();
                assert_eq!(live.route, Route::JustChat);
                assert!(root.chat_page_kept(cx).page == Page::Latest);
                root.just_chat.as_mut(cx).page.snapshot = true;
                root.just_chat.as_mut(cx).page.requested.insert("machine".into());
                let latest: Chat = serde_json::from_value(chat()).unwrap();
                let mut older = latest.clone();
                older.id = "older".into();
                older.created_at -= 1.;
                root.just_chat
                    .as_mut(cx)
                    .page
                    .lists
                    .insert("machine".into(), Ok(vec![older, latest]));
                root.chat_sync(cx);
                assert_eq!(root.chat_page_kept(cx).selected(), Some(&Key::new("machine", "chat")));

                root.just_chat.as_mut(cx).page.snapshot = false;
                root.open_chat(cx);
                assert!(root.chat_page_kept(cx).page == Page::Latest);
                root.just_chat.as_mut(cx).page.snapshot = true;
                root.just_chat.as_mut(cx).page.requested.insert("machine".into());
                root.just_chat
                    .as_mut(cx)
                    .page
                    .lists
                    .insert("machine".into(), Ok(Vec::new()));
                root.chat_sync(cx);
                // As gasho-web's without a chat: none is open, the first screen on the right of the list.
                let chat = root.chat_page_kept(cx);
                assert!(chat.page == Page::Latest);
                assert!(chat.on_first_screen());
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn one_palette_entry_while_just_chat_of_api_1_30_is_enabled() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| super::super::tests::root_for_test("", "", cx));
            root.update(cx, |root, cx| {
                prepare(root, cx);
                let has_chat = |root: &Root| {
                    let Screen::Connected(live) = &root.screen else {
                        unreachable!()
                    };
                    let entries = root.palette_entries(live, &root.lists(live, cx), cx);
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
        assert_eq!(problems(&machine), [None, Some(old.into()), Some(old.into())]);

        machine.agents = serde_json::from_value(json!({
            "claude": { "status": "loginRequired", "canLaunch": true },
            "codex": { "status": "available", "canLaunch": false },
        }))
        .unwrap();
        assert_eq!(
            problems(&machine),
            [
                Some("ログインが要ります。".into()),
                Some("この working server では起動できません。".into()),
                Some("この working server に入っていません。".into()),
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
                Some("この working server の gasho-daemon は、このエージェントのチャットに対応していません。".into()),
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
            root.update(cx, |root, cx| {
                let live = prepare(root, cx);
                let problem = |live: &Live| machine_problem(live, &live.machines.list[0]);
                assert_eq!(problem(live), None);
                live.machines.plugins[0].daemon.clear();
                assert_eq!(
                    problem(live).as_deref(),
                    Some("Working server で Just Chat が動いていません。")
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

    #[cfg(target_os = "linux")]
    #[test]
    fn the_first_screen_starts_a_chat_on_the_chosen_working_server_and_opens_it_once_kept() {
        let (url, next) = super::super::test_hub::ws_hub(&["plugin.request", "plugin.shared", "session.launch"]);
        gpui_platform::headless().run(move |cx| {
            let root = cx.new(|cx| super::super::tests::root_for_test("", "", cx));
            root.update(cx, |root, cx| {
                super::super::tests::connect_for_test(root, &url, cx);

                let live = prepare(root, cx);
                live.machines.list[0].agents = serde_json::from_value(json!({
                    "claude": { "status": "available", "canLaunch": true }
                }))
                .unwrap();
                let mut other = live.machines.list[0].clone();
                other.id = "other".into();
                live.machines.list.insert(0, other);
                let running = live.machines.plugins[0].daemon["machine"].clone();
                live.machines.plugins[0].daemon.insert("other".into(), running);
                root.just_chat.as_mut(cx).page.select(Page::New);
                root.just_chat.as_mut(cx).page.lists.insert("machine".into(), Ok(Vec::new()));
                root.just_chat.as_mut(cx).page.lists.insert("other".into(), Ok(Vec::new()));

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
                assert!(root.chat_page_kept(cx).page == Page::New);
                assert_eq!(root.chat_page_kept(cx).starting.as_ref().map(|s| s.agent), Some(Agent::Claude));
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
                assert!(root.chat_page_kept(cx).page == Page::New);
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
                assert!(root.chat_page_kept(cx).page == Page::New);
                made["sessionId"] = json!("session");
                root.chat_result(attach["requestId"].as_str().unwrap(), Ok(made), cx);

                let key = Key::new("machine", "chat");
                assert!(root.chat_page_kept(cx).page == Page::Chat(key.clone()));
                assert!(root.chat_page_kept(cx).starting.is_none());
                assert_eq!(root.chat_page_kept(cx).chat(&key).unwrap().session_id.as_deref(), Some("session"));
                assert!(matches!(root.chat_page_kept(cx).phase(&key), Phase::Waiting(_)));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_working_server_is_set_in_just_chats_settings_on_the_settings_screen() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| super::super::tests::root_for_test("", "", cx));
            root.update(cx, |root, cx| {
                prepare(root, cx);
                root.just_chat.as_mut(cx).page.select(Page::New);
                let live = root.chat_live().unwrap();
                let (mut info, machines) = (live.machines.plugins[0].clone(), live.machines.list.clone());
                let (errors, stops) = (HashMap::new(), super::super::tab_stops::Stops::default());
                assert!(settings(&info, &machines, true, &errors, &stops, cx).is_some());
                // An older Just Chat's first screen has no such setting.
                info.manifest.api = "1.24".into();
                assert!(settings(&info, &machines, true, &errors, &stops, cx).is_none());

                root.chat_settings(cx);
                assert!(trial::settings_shown(root));
                assert!(root.settings_page(cx).plugin_shown(JustChat::ID));
                // Pressed again, its section stays open.
                root.go(Route::JustChat, cx);
                root.chat_settings(cx);
                assert!(root.settings_page(cx).plugin_shown(JustChat::ID));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn chats_are_grouped_by_the_day_they_were_last_used_where_the_app_runs() {
        use page::{Day, by_day, day_of};

        const HOUR: f64 = 3_600_000.;
        const JST: i64 = 9 * 3600;
        // 2026-12-13T01:00:00Z: 10:00 in Japan, so its day began at 2026-12-12T15:00:00Z.
        let now = 1_796_259_600_000.;
        let midnight = now - 10. * HOUR;
        assert_eq!(day_of(now, now, JST), Day::Today);
        assert_eq!(day_of(midnight, now, JST), Day::Today);
        assert_eq!(day_of(midnight - 1., now, JST), Day::Yesterday);
        assert_eq!(day_of(midnight - 24. * HOUR, now, JST), Day::Yesterday);
        assert_eq!(day_of(midnight - 24. * HOUR - 1., now, JST), Day::Earlier);
        // In UTC, 01:00 on the same day: an hour after midnight.
        assert_eq!(day_of(now - HOUR, now, 0), Day::Today);
        assert_eq!(day_of(now - HOUR - 1., now, 0), Day::Yesterday);

        // Each day keeps the order given (the one used last first), and a day without chats is left out.
        let chats = vec![
            (now, "a"),
            (midnight - HOUR, "b"),
            (now - HOUR, "c"),
            (midnight - 3. * HOUR, "d"),
        ];
        assert_eq!(
            by_day(chats, now, JST),
            [(Day::Today, vec!["a", "c"]), (Day::Yesterday, vec!["b", "d"])]
        );
    }

    /// A window `width` wide on the Chat page, with two chats of today and one of an earlier day, `page` open.
    #[cfg(target_os = "linux")]
    fn chat_window(
        app: &mut gpui::TestAppContext,
        width: f32,
        page: Page,
    ) -> (Entity<Root>, &mut gpui::VisualTestContext) {
        let (root, cx) = crate::ui::parts::window_for_test(app, |cx| {
            let mut root = super::super::tests::root_for_test("", "", cx);
            prepare(&mut root, cx);
            let now = now_ms();
            let chats = [("new", now), ("old", now - 3. * 86_400_000.), ("named", now - 1000.)].map(|(id, at)| {
                let mut chat: Chat = serde_json::from_value(chat()).unwrap();
                chat.id = id.into();
                chat.created_at = at;
                chat
            });
            root.just_chat
                .as_mut(cx)
                .page
                .lists
                .insert("machine".into(), Ok(chats.into()));
            root.just_chat.as_mut(cx).page.select(page);
            root
        });
        cx.simulate_resize(gpui::size(px(width), px(900.)));
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        (root, cx)
    }

    // gasho-web's Just Chat's `ChatPage`: the list `md:w-72` on `bg-surface`; 「新しいチャット」 `h-9` in `p-2`; each
    // day's heading `px-2 py-1 text-xs`, `mt-2` from the day before; the rows `px-2 py-1.5 text-sm`, `gap-0.5` apart.
    #[cfg(target_os = "linux")]
    #[gpui::test]
    fn the_list_is_laid_out_as_gasho_webs(app: &mut gpui::TestAppContext) {
        let (_, cx) = chat_window(app, 1200., Page::Chat(Key::new("machine", "new")));
        let bounds = |cx: &mut gpui::VisualTestContext, id: &str| {
            let id: &'static str = id.to_owned().leak();
            cx.debug_bounds(id).expect("drawn")
        };
        let new = bounds(cx, "chat-new");
        assert_eq!(
            (f32::from(new.size.width), f32::from(new.size.height)),
            (288. - 2. * 8. - 1., 36.)
        );
        let today = bounds(cx, "chat-day-今日");
        assert_eq!(f32::from(today.top() - new.bottom()), 8.);
        assert_eq!(f32::from(today.size.height), 24.);
        let [first, second] = ["chat-row/machine/new", "chat-row/machine/named"].map(|id| bounds(cx, id));
        assert_eq!((first.top(), f32::from(first.size.height)), (today.bottom(), 32.));
        assert_eq!(f32::from(second.top() - first.bottom()), 2.);
        let earlier = bounds(cx, "chat-day-それより前");
        assert_eq!(f32::from(earlier.top() - second.bottom()), 8.);
        assert_eq!(bounds(cx, "chat-row/machine/old").top(), earlier.bottom());
        // The chat open is on the right, its buttons squares of 28, 2 apart.
        let [rename, remove] = ["chat-rename", "chat-remove"].map(|id| bounds(cx, id));
        assert!(rename.left() > new.right());
        assert_eq!(
            (f32::from(rename.size.width), f32::from(rename.size.height)),
            (28., 28.)
        );
        assert_eq!(f32::from(remove.left() - rename.right()), 2.);
    }

    /// The window drawn anew.
    #[cfg(target_os = "linux")]
    fn redraw(root: &Entity<Root>, cx: &mut gpui::VisualTestContext) {
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    // 4rtofl/Gasho.Epic#1239 (6-39), gasho-web's Just Chat's `RenameForm`: one input (`INPUT`: `h-7 border px-2
    // text-sm`) with `maxLength={200} placeholder={title} disabled={busy}`.
    #[cfg(target_os = "linux")]
    #[gpui::test]
    fn a_chat_s_name_is_typed_in_one_box_that_says_the_name_it_has_and_waits_while_saved(
        app: &mut gpui::TestAppContext,
    ) {
        let key = Key::new("machine", "new");
        let (root, cx) = chat_window(app, 1200., Page::Chat(key.clone()));
        let typed = |cx: &mut gpui::VisualTestContext| {
            root.read_with(cx, |root, cx| root.just_chat.read(cx).name.read(cx).text().to_owned())
        };
        root.update(cx, |root, cx| root.chat_rename(cx));
        redraw(&root, cx);
        root.update(cx, |root, cx| {
            let chat = root.chat_page_kept(cx).chat(&key).unwrap().clone();
            let has = title(&chat, None);
            assert!(!has.is_empty());
            assert_eq!(root.just_chat.read(cx).name.read(cx).placeholder(), *has);
        });

        cx.simulate_input("abc");
        redraw(&root, cx);
        assert_eq!(typed(cx), "abc");
        let at = root.read_with(cx, |root, cx| {
            root.just_chat
                .read(cx)
                .name
                .read(cx)
                .painted()
                .expect("its text is painted")
                .0
        });
        let boxes: Vec<_> = crate::ui::parts::painted_boxes(cx)
            .into_iter()
            .filter(|b| b.sides == [true; 4] && b.bounds.contains(&at))
            .collect();
        assert_eq!(boxes.len(), 1, "{boxes:?}");
        assert_eq!(boxes[0].bounds.size.height, px(28.));
        assert_eq!(at.x - boxes[0].bounds.left(), px(1. + 8.));

        root.update(cx, |root, cx| {
            let pending = &mut root.just_chat.as_mut(cx).page.pending;
            pending.insert("rename".into(), Operation::Rename(key.clone()));
        });
        redraw(&root, cx);
        cx.simulate_input("d");
        assert_eq!(typed(cx), "abc", "while it is saved");
        root.update(cx, |root, cx| {
            root.chat_result("rename", Err("断られました。".into()), cx)
        });
        redraw(&root, cx);
        cx.simulate_input(&"d".repeat(210));
        assert_eq!(typed(cx), format!("abc{}", "d".repeat(197)));
    }

    // 4rtofl/Gasho.Epic#1239 (6-40): gasho-web's `remove` ends with `setConfirming(false)`, whatever came of it.
    #[cfg(target_os = "linux")]
    #[gpui::test]
    fn a_chat_that_was_not_removed_says_why_and_asks_no_more(app: &mut gpui::TestAppContext) {
        let root = app.new(|cx| super::super::tests::root_for_test("", "", cx));
        root.update(app, |root, cx| {
            open_chat_taking_files(root, cx);
            let (open, other) = (Key::new("machine", "chat"), Key::new("machine", "other"));
            let ends: [fn(Key) -> Operation; 2] = [Operation::End, Operation::Remove];
            for end in ends {
                for (key, asks) in [(&other, true), (&open, false)] {
                    root.change_chat(cx, |_, page| {
                        page.confirm_remove = true;
                        page.pending.insert("end".into(), end(key.clone()));
                    });
                    root.chat_result("end", Err("断られました。".into()), cx);
                    let chat = root.chat_page_kept(cx);
                    assert_eq!(chat.confirm_remove, asks, "only the one asked about");
                    let why = chat.chats[key].error.as_deref();
                    assert!(why.is_some_and(|why| why.ends_with("断られました。")), "{why:?}");
                }
            }
        });
    }

    // 4rtofl/Gasho.Epic#1239 (6-41): gasho-web's `launchChat` and `resume`, whose session goes on though Just Chat could
    // not keep it. One whose id changed (`/clear`), which gasho-web keeps without a word, is told too.
    #[cfg(target_os = "linux")]
    #[gpui::test]
    fn a_session_not_kept_in_the_list_is_told_by_how_it_came(app: &mut gpui::TestAppContext) {
        const WHY: &str = "チャットの一覧に覚えられませんでした：Gasho サーバーにつながっていません。";
        let key = Key::new("machine", "chat");
        let told = |root: &Root, cx: &App| {
            let chats = &root.chat_page_kept(cx).chats;
            chats[&key].error.clone().expect("it is told")
        };
        let starts = [
            (Operation::Launch(key.clone()), "セッションは起動しましたが、"),
            (Operation::Resume(key.clone()), "会話は再開しましたが、"),
        ];
        for (start, before) in starts {
            let root = app.new(|cx| super::super::tests::root_for_test("", "", cx));
            root.update(app, |root, cx| {
                open_chat_taking_files(root, cx);
                root.change_chat(cx, |_, page| page.pending.insert("start".into(), start));
                // Nothing is connected: what would keep it cannot be asked.
                root.chat_result("start", Ok(json!("started")), cx);
                assert_eq!(told(root, cx), format!("{before}{WHY}"));
                root.chat_retry_attach(cx);
                assert_eq!(told(root, cx), format!("{before}{WHY}"), "tried again");
                root.just_chat.as_mut(cx).page.select(Page::Chat(key.clone()));
                root.chat_retry_attach(cx);
                assert_eq!(told(root, cx), format!("{before}{WHY}"), "opened again");
            });
        }

        let root = app.new(|cx| super::super::tests::root_for_test("", "", cx));
        root.update(app, |root, cx| {
            open_chat_taking_files(root, cx);
            let session = &mut root.chat_live().unwrap().machines.list[0].sessions[0];
            session.session_id = "cleared".into();
            session.previous_session_ids = vec!["session".into()];
            root.chat_sync(cx);
            assert_eq!(told(root, cx), format!("セッションを{WHY}"));
        });
    }

    // 4rtofl/Gasho.Epic#1239 (6-41): gasho-web's Just Chat's `Settings`, 「覚えられませんでした：{error}」, and what its
    // `setShared` says when gasho-hub gives no reason.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_working_server_that_was_not_kept_is_told_as_gasho_web_does() {
        use crate::ui::detail::layer_tests::Written;

        let written = std::sync::Arc::new(Written::default());
        let mut app = gpui::TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, written.clone());
        let (root, cx) = chat_window(&mut app, 1200., Page::New);
        root.update(cx, |root, cx| {
            root.chat_settings(cx);
            root.set_chat_machine("machine", cx);
        });
        redraw(&root, cx);
        assert!(written.drew("覚えられませんでした：Gasho サーバーにつながっていません。"));
        for (error, said) in [
            ("断られました。", "覚えられませんでした：断られました。"),
            (
                "変えられませんでした。",
                "覚えられませんでした：値を保存できませんでした。",
            ),
        ] {
            root.update(cx, |root, cx| {
                let at = (JustChat::ID.to_owned(), WORKING_SERVER.to_owned());
                root.change_plugins(cx, |page| page.setting_errors.insert(at, error.into()));
            });
            redraw(&root, cx);
            assert!(written.drew(said), "{said}");
        }
    }

    // 4rtofl/Gasho.Epic#1239 (6-42): gasho-web's `ChatPage`'s own notes, `<div className="p-6 text-sm …">` at the top
    // left of the right, not its `Notice` in the middle.
    #[cfg(target_os = "linux")]
    #[test]
    fn while_the_lists_are_read_and_without_the_chat_the_right_says_so_at_its_top_left() {
        use crate::ui::detail::layer_tests::Written;

        let gone = || Page::Chat(Key::new("machine", "gone"));
        for (page, read, said) in [
            (
                gone(),
                true,
                "このチャットは見つかりません。削除されたか、その working server がオフラインです。",
            ),
            (gone(), false, "読み込み中…"),
            (Page::Latest, false, "読み込み中…"),
        ] {
            let written = std::sync::Arc::new(Written::default());
            let mut app =
                gpui::TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, written.clone());
            let (root, cx) = chat_window(&mut app, 1200., page);
            root.update(cx, |root, cx| {
                root.chat_live().unwrap().link = Link::Online;
                if !read {
                    root.just_chat.as_mut(cx).page.lists.clear();
                }
            });
            redraw(&root, cx);
            let note = cx.debug_bounds("chat-note").expect("the note");
            // The list, 288 wide, has its button 8 from its corner.
            let new = cx.debug_bounds("chat-new").expect("the list");
            let list = new.origin - gpui::point(px(8.), px(8.));
            assert_eq!(note.origin, list + gpui::point(px(288.), px(0.)), "{said}");
            assert!(written.drew(said), "{said}");
        }
    }

    #[cfg(target_os = "linux")]
    #[gpui::test]
    fn a_narrow_window_shows_the_list_or_the_chat_and_the_arrow_goes_back_to_the_list(app: &mut gpui::TestAppContext) {
        let (root, cx) = chat_window(app, 700., Page::Chat(Key::new("machine", "new")));
        let drawn = |cx: &mut gpui::VisualTestContext, id: &'static str| cx.debug_bounds(id).is_some();
        // The chat alone, the arrow back at its header's left.
        assert!(drawn(cx, "chat-rename"));
        assert!(!drawn(cx, "chat-new"));
        let back = cx.debug_bounds("chat-back").expect("the arrow back is drawn");
        assert_eq!(f32::from(back.left()), 12.);
        root.update(cx, |root, cx| root.chat_page(Page::List, cx));
        cx.run_until_parked();
        // gpui keeps the bounds of what was drawn before: the list's are new, and as wide as the window.
        let new = cx.debug_bounds("chat-new").expect("the list is drawn");
        assert_eq!(f32::from(new.size.width), 700. - 1. - 2. * 8.);
    }

    // gasho-web's Just Chat's `NewChat`: `size-12` for the icon, `gap-3` under it, `gap-6` between the parts, and the
    // buttons `h-10`, `gap-2` apart.
    #[cfg(target_os = "linux")]
    #[gpui::test]
    fn the_first_screen_is_laid_out_as_gasho_webs(app: &mut gpui::TestAppContext) {
        let (root, cx) = crate::ui::parts::window_for_test(app, |cx| {
            let mut root = super::super::tests::root_for_test("", "", cx);
            prepare(&mut root, cx);
            root.just_chat.as_mut(cx).page.select(Page::New);
            root.just_chat
                .as_mut(cx)
                .page
                .lists
                .insert("machine".into(), Ok(Vec::new()));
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

    // 4rtofl/Gasho.Epic#1753: a band says it, with where to go next.
    #[cfg(target_os = "linux")]
    #[gpui::test]
    fn while_just_chat_does_not_run_a_band_opens_the_plugins(app: &mut gpui::TestAppContext) {
        let (root, cx) = chat_window(app, 1200., Page::New);
        assert!(cx.debug_bounds("chat-stopped").is_none(), "it runs");
        root.update(cx, |root, _| {
            root.chat_live().unwrap().machines.plugins[0].daemon.clear();
        });
        redraw(&root, cx);
        let band = cx.debug_bounds("chat-stopped").expect("the band is drawn");
        let place = cx.debug_bounds("chat-start-place").expect("the first screen is drawn");
        assert!(band.bottom() <= place.top(), "above the page");
        root.read_with(cx, |root, _| {
            let Screen::Connected(live) = &root.screen else {
                unreachable!()
            };
            assert_eq!(
                stopped(live).as_deref(),
                Some("Working server で Just Chat が動いていません。")
            );
        });

        let action = cx.debug_bounds("chat-stopped-action").expect("the band has its button");
        cx.simulate_click(action.center(), gpui::Modifiers::none());
        redraw(&root, cx);
        root.update(cx, |root, _| {
            let live = root.chat_live().unwrap();
            assert_eq!(live.route, Route::Plugins);
            assert_eq!(stopped(live), None, "told on the Chat page only");
        });
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn failed_launch_keeps_created_chat_selected_and_retries_in_the_same_directory() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| super::super::tests::root_for_test("", "", cx));
            root.update(cx, |root, cx| {
                prepare(root, cx);
                root.just_chat.as_mut(cx).page.page = Page::New;
                root.just_chat.as_mut(cx).page.starting = Some(Starting {
                    agent: Agent::Codex,
                    request: "create".into(),
                    chat: None,
                });
                root.just_chat
                    .as_mut(cx)
                    .page
                    .pending
                    .insert("create".into(), Operation::Create("machine".into()));
                root.chat_result("create", Ok(chat()), cx);

                let key = Key::new("machine", "chat");
                assert!(root.chat_page_kept(cx).page == Page::Chat(key.clone()));
                let retained = root.chat_page_kept(cx).chat(&key).unwrap();
                assert!(retained.session_id.is_none());
                assert!(
                    matches!(root.chat_page_kept(cx).phase(&key), Phase::StartFailed(reason) if !reason.is_empty())
                );
                assert_eq!(
                    serde_json::to_value(launch_command("retry".into(), &key, retained, Asks::default())).unwrap(),
                    json!({
                        "type": "session.launch", "requestId": "retry", "machine": "machine",
                        "cwd": "/just-chat/chats/chat", "agent": "codex", "effort": "high",
                        "trust": true, "profile": "chat"
                    })
                );

                let before = root.next_request;
                root.chat_retry_launch(cx);
                assert_eq!(root.next_request, before + 1);
                assert_eq!(root.chat_page_kept(cx).lists["machine"].as_ref().unwrap().len(), 1);
                assert!(root.chat_page_kept(cx).chat(&key).unwrap().session_id.is_none());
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
                prepare(root, cx).machines.list[0].connected = false;
                let key = Key::new("machine", "chat");
                let mut saved: Chat = serde_json::from_value(chat()).unwrap();
                saved.session_id = Some("old".into());
                root.just_chat.as_mut(cx).page.requested.insert(key.machine.clone());
                root.just_chat.as_mut(cx).page.put(&key.machine, saved);
                root.just_chat.as_mut(cx).page.select(Page::Chat(key.clone()));

                let before = root.next_request;
                root.chat_sync(cx);
                assert_eq!(root.next_request, before);
                let live = root.chat_live().unwrap();
                live.machines.list[0].connected = true;
                root.just_chat.as_mut(cx).page.requested.insert(key.machine.clone());

                root.chat_sync(cx);
                assert_eq!(root.next_request, before + 1);
                assert!(matches!(root.chat_page_kept(cx).phase(&key), Phase::OpenFailed(_)));
                root.chat_sync(cx);
                assert_eq!(root.next_request, before + 1);
                assert!(root.chat_page_kept(cx).chat(&key).is_some());
                root.just_chat.as_mut(cx).page.select(Page::Chat(key.clone()));
                root.just_chat
                    .as_mut(cx)
                    .page
                    .pending
                    .insert("open".into(), Operation::Open(key));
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

    /// The snapshot of a connection made again, with what [`open_chat_taking_files`] has.
    #[cfg(target_os = "linux")]
    fn snapshot_again() -> ws::Event {
        super::super::tests::hub_event(json!({
            "type": "snapshot",
            "machines": [{
                "id": "machine", "name": "Working server", "connected": true, "profiles": ["chat"],
                "agents": { "claude": { "status": "available", "canLaunch": true } },
                "sessions": [{
                    "sessionId": "session", "cwd": "/just-chat/chats/chat", "managed": true, "status": "idle",
                    "agent": "claude", "profile": "chat"
                }]
            }],
            "plugins": [{
                "id": "just-chat", "enabled": true, "manifest": { "api": "1.30" },
                "daemon": { "machine": { "state": "running" } }
            }]
        }))
    }

    // gasho-web's keeps its page while the connection is lost: the list, and the chat open.
    #[cfg(target_os = "linux")]
    #[gpui::test]
    fn the_list_and_the_chat_open_go_on_showing_while_the_connection_is_lost(app: &mut gpui::TestAppContext) {
        // Lost before the first frame: gpui keeps the bounds of what it drew before.
        let (root, cx) = crate::ui::parts::window_for_test(app, |cx| {
            let mut root = super::super::tests::root_for_test("", "", cx);
            open_chat_taking_files(&mut root, cx);
            root.chat_sync(cx);
            root.ws_event(ws::Event::Reconnecting { error: "lost".into() }, cx);
            root
        });
        cx.simulate_resize(gpui::size(px(1200.), px(900.)));
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        let drawn = |cx: &mut gpui::VisualTestContext, id: &'static str| cx.debug_bounds(id).is_some();
        assert!(drawn(cx, "chat-row/machine/chat"));
        assert!(!drawn(cx, "chat-none") && !drawn(cx, "chat-reading"));
        assert!(drawn(cx, "chat-rename"), "the chat's header");
        assert!(drawn(cx, "composer-column"), "its conversation's box");
        root.read_with(cx, |root, _| {
            assert_eq!(root.detail_ref().unwrap().transcript().session_id, "session");
        });

        // The list is pressed all the same, as gasho-web's.
        let new = cx.debug_bounds("chat-new").expect("drawn").center();
        cx.simulate_click(new, gpui::Modifiers::none());
        root.update(cx, |root, cx| assert!(root.chat_page_kept(cx).page == Page::New));
        let row = cx.debug_bounds("chat-row/machine/chat").expect("drawn").center();
        cx.simulate_click(row, gpui::Modifiers::none());
        root.update(cx, |root, cx| {
            let chat = root.chat_page_kept(cx);
            assert!(chat.page == Page::Chat(Key::new("machine", "chat")) && chat.pending.is_empty());
        });
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn connected_again_the_list_is_read_in_its_place_and_the_chat_stays_open() {
        let (url, next) = super::super::test_hub::ws_hub(&["plugin.request"]);
        gpui_platform::headless().run(move |cx| {
            let root = cx.new(|cx| super::super::tests::root_for_test("", "", cx));
            root.update(cx, |root, cx| {
                super::super::tests::connect_for_test(root, &url, cx);
                open_chat_taking_files(root, cx);
                root.chat_sync(cx);
                // A conversation opened anew has it as the app does, true.
                root.detail_mut().unwrap().background_open = false;
                let kept = |root: &Root, cx: &App| {
                    let key = Key::new("machine", "chat");
                    let detail = root.detail_ref().expect("the conversation is open");
                    assert_eq!(
                        (detail.transcript().session_id.as_str(), detail.background_open),
                        ("session", false)
                    );
                    let (live, page) = root.chat_shown(cx).unwrap();
                    assert!(page.page == Page::Chat(key.clone()));
                    assert_eq!(listed(live, page).len(), 1);
                };

                root.ws_event(ws::Event::Reconnecting { error: "lost".into() }, cx);
                kept(root, cx);
                root.ws_event(ws::Event::Connected, cx);
                root.ws_event(snapshot_again(), cx);
                let list = next();
                assert_eq!(list["method"], json!("list"));
                kept(root, cx);

                let mut read = chat();
                read["agent"] = json!("claude");
                read["sessionId"] = json!("session");
                read["title"] = json!("renamed meanwhile");
                root.chat_result(list["requestId"].as_str().unwrap(), Ok(json!({ "chats": [read] })), cx);
                root.chat_sync(cx);
                kept(root, cx);
                let read = root.chat_page_kept(cx).chat(&Key::new("machine", "chat")).unwrap();
                assert_eq!(read.title.as_deref(), Some("renamed meanwhile"));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    /// [`open_chat_taking_files`] with another chat, "ended", whose session is no longer listed. None is open.
    #[cfg(target_os = "linux")]
    fn with_an_ended_chat(root: &mut Root, cx: &mut App) -> (Key, Key) {
        open_chat_taking_files(root, cx);
        let mut ended: Chat = serde_json::from_value(chat()).unwrap();
        ended.id = "ended".into();
        ended.session_id = Some("gone".into());
        root.just_chat.as_mut(cx).page.put("machine", ended);
        root.just_chat.as_mut(cx).page.select(Page::New);
        (Key::new("machine", "chat"), Key::new("machine", "ended"))
    }

    // gasho-web's list is pressed whatever the chat open waits for.
    #[cfg(target_os = "linux")]
    #[test]
    fn another_chat_opens_while_one_opens_and_the_answer_of_the_one_before_changes_nothing() {
        let (url, next) = super::super::test_hub::ws_hub(&["plugin.request", "session.launch"]);
        gpui_platform::headless().run(move |cx| {
            let root = cx.new(|cx| super::super::tests::root_for_test("", "", cx));
            root.update(cx, |root, cx| {
                super::super::tests::connect_for_test(root, &url, cx);
                let (running, ended) = with_an_ended_chat(root, cx);
                let shows_running = |root: &Root, cx: &App| {
                    assert_eq!(root.detail_ref().unwrap().transcript().session_id, "session");
                    let chat = root.chat_page_kept(cx);
                    assert!(chat.page == Page::Chat(running.clone()));
                    assert_eq!(*chat.phase(&running), Phase::Open);
                    assert!(chat.chats[&running].error.is_none());
                };

                // One that opens: another, then a new one, before its answer.
                root.chat_select(ended.clone(), cx);
                let open = next();
                assert_eq!(open["method"], json!("open"));
                root.chat_select(running.clone(), cx);
                shows_running(root, cx);
                root.chat_result(open["requestId"].as_str().unwrap(), Err("cannot be read".into()), cx);
                root.chat_sync(cx);
                shows_running(root, cx);
                root.chat_select(ended, cx);
                let open = next();
                root.chat_page(Page::New, cx);
                root.chat_result(open["requestId"].as_str().unwrap(), Err("cannot be read".into()), cx);
                root.chat_sync(cx);
                assert!(root.chat_page_kept(cx).page == Page::New && root.chat_page_kept(cx).error.is_none());
                assert!(root.detail_ref().is_none());

                // One that starts.
                root.chat_start(Agent::Claude, cx);
                let create = next();
                root.chat_select(running.clone(), cx);
                shows_running(root, cx);
                let mut made = chat();
                made["id"] = json!("made");
                made["agent"] = json!("claude");
                root.chat_result(create["requestId"].as_str().unwrap(), Ok(made.clone()), cx);
                let launch = next();
                shows_running(root, cx);
                let launched = CommandResult {
                    ok: true,
                    session_id: Some("started".into()),
                    ..CommandResult::default()
                };
                root.chat_command_result(launch["requestId"].as_str().unwrap(), &launched, cx);
                let attach = next();
                made["sessionId"] = json!("started");
                root.chat_result(attach["requestId"].as_str().unwrap(), Ok(made), cx);
                root.chat_sync(cx);
                shows_running(root, cx);
                // It is in the list all the same.
                let (live, page) = root.chat_shown(cx).unwrap();
                assert_eq!(listed(live, page).len(), 3);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[cfg(target_os = "linux")]
    #[gpui::test]
    fn the_other_chats_and_a_new_one_are_pressed_while_the_chat_open_waits(app: &mut gpui::TestAppContext) {
        let open = Key::new("machine", "new");
        let (root, cx) = chat_window(app, 1200., Page::Chat(open.clone()));
        for (pressed, page) in [
            ("chat-row/machine/named", Page::Chat(Key::new("machine", "named"))),
            ("chat-new", Page::New),
        ] {
            root.update(cx, |root, cx| {
                root.just_chat.as_mut(cx).page.select(Page::Chat(open.clone()));
                root.just_chat
                    .as_mut(cx)
                    .page
                    .pending
                    .insert("open".into(), Operation::Open(open.clone()));
                cx.notify();
            });
            cx.run_until_parked();
            let at = cx.debug_bounds(pressed).expect("drawn").center();
            cx.simulate_click(at, gpui::Modifiers::none());
            root.update(cx, |root, cx| {
                assert!(root.chat_page_kept(cx).page == page, "{pressed}")
            });
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_chat_whose_session_runs_shows_its_conversation_without_waiting() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(|cx| super::super::tests::root_for_test("", "", cx));
            root.update(cx, |root, cx| {
                let (running, _) = with_an_ended_chat(root, cx);
                root.chat_select(running.clone(), cx);
                assert_eq!(root.detail_ref().unwrap().transcript().session_id, "session");
                let chat = root.chat_page_kept(cx);
                assert_eq!(*chat.phase(&running), Phase::Open);
                assert!(chat.pending.is_empty());
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    /// Just Chat with its chat open on the session of Claude Code, on a working server that takes files.
    /// [`Root::chat_sync`] shows the session.
    #[cfg(target_os = "linux")]
    fn open_chat_taking_files(root: &mut Root, cx: &mut App) {
        let live = prepare(root, cx);
        live.link = Link::Online;
        live.machines.list = vec![
            serde_json::from_value(json!({
                "id": "machine", "name": "Working server", "connected": true, "profiles": ["chat"],
                "features": ["files"],
                "agents": { "claude": { "status": "available", "canLaunch": true, "operations": ["files"] } },
                "sessions": [{
                    "sessionId": "session", "cwd": "/just-chat/chats/chat", "managed": true, "status": "idle",
                    "agent": "claude", "profile": "chat"
                }]
            }))
            .unwrap(),
        ]
        .into();
        let mut chat = chat();
        chat["agent"] = json!("claude");
        chat["sessionId"] = json!("session");
        root.just_chat.as_mut(cx).page.requested.insert("machine".into());
        root.just_chat
            .as_mut(cx)
            .page
            .lists
            .insert("machine".into(), Ok(vec![serde_json::from_value(chat).unwrap()]));
        root.just_chat
            .as_mut(cx)
            .page
            .select(Page::Chat(Key::new("machine", "chat")));
    }

    /// A file of its own to attach, in a folder of its own.
    #[cfg(target_os = "linux")]
    fn file_to_attach(test: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("gasho-gpui-{test}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let note = dir.join("note.txt");
        std::fs::write(&note, "hello").unwrap();
        note
    }

    // As a session's box, a chat's takes files from its button, a drop and a paste in Gasho Canary (chat-attachments,
    // 4rtofl/Gasho.GPUI#560), and none in Gasho, as before.
    #[cfg(target_os = "linux")]
    #[gpui::test]
    fn a_chat_s_box_takes_files_only_in_gasho_canary(app: &mut gpui::TestAppContext) {
        use super::super::toolbar_keys::Stop;

        let (root, cx) = crate::ui::parts::window_for_test(app, |cx| {
            let mut root = super::super::tests::root_for_test("", "", cx);
            open_chat_taking_files(&mut root, cx);
            root
        });
        root.update(cx, |root, cx| root.chat_sync(cx));
        cx.run_until_parked();
        let note = file_to_attach("chat-box");
        let attach = |root: &Entity<Root>, cx: &mut gpui::VisualTestContext| {
            root.update(cx, |root, cx| root.drop_paths(vec![note.clone()], cx));
            cx.run_until_parked();
            root.update(cx, |root, cx| {
                root.paste_images(vec![gpui::Image::from_bytes(gpui::ImageFormat::Png, vec![1, 2, 3])], cx);
            });
            cx.run_until_parked();
            root.read_with(cx, |root, cx| {
                let files = root
                    .detail_ref()
                    .expect("the chat's session is open")
                    .attachments
                    .names();
                (root.toolbar_stops(cx).contains(&Stop::Attach), files)
            })
        };
        if cfg!(feature = "canary") {
            assert_eq!(
                attach(&root, cx),
                (true, vec!["note.txt".to_owned(), "image.png".to_owned()])
            );
        } else {
            assert_eq!(attach(&root, cx), (false, Vec::<String>::new()));
        }
        std::fs::remove_dir_all(note.parent().unwrap()).ok();
    }

    // gasho-web's `sendFromPlugin`: what Just Chat's box sends says it comes from the plugin (`via`), for the
    // operations log.
    #[cfg(target_os = "linux")]
    #[gpui::test]
    fn a_chat_s_message_says_it_comes_from_just_chat(app: &mut gpui::TestAppContext) {
        let (url, next) = super::super::test_hub::ws_hub(&["session.input"]);
        let (root, cx) = crate::ui::parts::window_for_test(app, |cx| super::super::tests::root_for_test("", "", cx));
        root.update(cx, |root, cx| {
            super::super::tests::connect_for_test(root, &url, cx);
            open_chat_taking_files(root, cx);
            root.chat_sync(cx);
            cx.notify();
        });
        cx.run_until_parked();
        root.update(cx, |root, cx| {
            root.message_box(cx).update(cx, |input, cx| input.set_text("hi", cx));
            root.send_input(cx);
        });
        let sent = next();
        assert_eq!((&sent["text"], &sent["via"]), (&json!("hi"), &json!("just-chat")));
    }

    // The files go with the text as a session's do, and the conversation shows them. Refused (gasho-daemon says why:
    // Antigravity's chat takes images only, a chat started before it could read files), the text and the files come
    // back in the box, and why is said (chat-attachments, Gasho Canary's).
    #[cfg(all(target_os = "linux", feature = "canary"))]
    #[gpui::test]
    fn a_chat_sends_its_files_and_gets_them_back_in_its_box_when_refused(app: &mut gpui::TestAppContext) {
        let (url, next) = super::super::test_hub::ws_hub(&["session.input"]);
        let (root, cx) = crate::ui::parts::window_for_test(app, |cx| super::super::tests::root_for_test("", "", cx));
        root.update(cx, |root, cx| {
            super::super::tests::connect_for_test(root, &url, cx);
            open_chat_taking_files(root, cx);
            root.chat_sync(cx);
            cx.notify();
        });
        cx.run_until_parked();
        let note = file_to_attach("chat-send");
        root.update(cx, |root, cx| root.drop_paths(vec![note.clone()], cx));
        cx.run_until_parked();
        root.update(cx, |root, cx| {
            root.message_box(cx).update(cx, |input, cx| input.set_text("hi", cx));
            root.send_input(cx);
        });
        let sent = next();
        assert_eq!(
            (
                &sent["machine"],
                &sent["sessionId"],
                &sent["text"],
                &sent["files"][0]["name"]
            ),
            (&json!("machine"), &json!("session"), &json!("hi"), &json!("note.txt"))
        );
        let key = ("machine".to_owned(), "session".to_owned());
        root.read_with(cx, |root, cx| {
            assert_eq!(root.message_box(cx).read(cx).text(), "");
            assert!(root.detail_ref().unwrap().attachments.is_empty());
            let pending = &root.pending_inputs[&key];
            assert_eq!(pending[0].files, ["note.txt"]);
        });

        let why = "Antigravity のチャットには、画像のほかのファイルを添付できません。";
        let refused: CommandResult = serde_json::from_value(json!({"ok": false, "error": why})).unwrap();
        root.update(cx, |root, cx| {
            root.handle_input_result(sent["requestId"].as_str().unwrap(), &refused, cx);
        });
        root.read_with(cx, |root, cx| {
            assert_eq!(root.message_box(cx).read(cx).text(), "hi");
            let detail = root.detail_ref().unwrap();
            assert_eq!(detail.attachments.names(), ["note.txt"]);
            assert_eq!(detail.error.as_deref(), Some(why));
            assert!(!root.pending_inputs.contains_key(&key));
        });
        std::fs::remove_dir_all(note.parent().unwrap()).ok();
    }
}
