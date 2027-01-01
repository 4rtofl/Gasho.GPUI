// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The accounts of the agents on each working server, beside the sidebar's アカウント button (gasho-web's
//! `components/accounts.tsx`), or on a screen of their own, which a narrow window's drawer opens (gasho-web's
//! `views/accounts.tsx`): by agent, each with its own login. With the trial feature unified-accounts
//! (4rtofl/Gasho.Epic#777), one list for each working server, added to from its 「＋」 ([`unified`]).

use crate::ui::theme::{EMERALD_TEXT, HIGHLIGHT, Tint, rgb};
use crate::ui::touch::ScrollsDown as _;
use std::borrow::Cow;
use std::collections::HashMap;
use std::time::Duration;

use gasho_gpui::i18n;
use gasho_gpui::state::{
    ANTIGRAVITY, AccountLogin, AgentAccount, AgentAccounts, CLAUDE, CODEX, ClientToHub, CommandResult, MachineInfo,
    Machines, SessionStatus, agent_name, display_name, result_lost,
};
use gasho_gpui::usage::{account_usage_line, antigravity_usage_lines, now_ms};
use gpui::{
    AnyElement, App, ClipboardItem, Context, Div, ElementId, Entity, FocusHandle, Focusable, FontWeight, SharedString,
    Stateful, Subscription, Window, div, prelude::*, px,
};

use super::anim::{self, HoverColors, HoverColorsExt, Hovered, Slots};
use super::focus_ring::watch_pointer;
use super::icons::icon;
use super::input::{InputEvent, Placeholder, TextInput};
use super::reading;
use super::scrollbar::ScrollbarsExt;
use super::tab_stops::{Stops, focusable};
use super::theme::{
    AMBER, AMBER_400, BACKGROUND, FOREGROUND, MUTED_FG, MUTED_ON_GRAY, PRIMARY, PRIMARY_FG, RADIUS_LG, RADIUS_MD,
    RADIUS_XL, RED_400, SURFACE, TwShadow, TwText, alpha, border, border_hover, command_line,
};
use super::{Link, Live, Root, Route, Screen, sidebar, tooltip, window_controls};

pub(super) mod unified;
mod view;
#[cfg(all(test, target_os = "linux"))]
mod view_tests;

pub(super) use view::AccountsView;

/// The agents whose accounts the list shows without unified-accounts (whose usage is read), in its order.
const AGENTS: [&str; 2] = [CLAUDE, CODEX];

/// Whether the trial feature unified-accounts is Gasho's ([`gasho_gpui::trial::UNIFIED_ACCOUNTS`]): what the accounts
/// are called and how Antigravity's mark looks follow it wherever they are drawn.
pub(super) fn unified() -> bool {
    gasho_gpui::trial::UNIFIED_ACCOUNTS
}

/// What the accounts keep and show, on their screen ([`AccountsView`]) and beside the button.
#[derive(Default)]
pub(super) struct Accounts {
    /// Whether the list is open beside the sidebar's アカウント button.
    pub open: bool,
    /// Whether the accounts' screen is shown ([`Root::sync_accounts_page`]): the list is on it, as in the popover.
    page: bool,
    machines: HashMap<String, HashMap<&'static str, AgentUi>>,
    /// The accounts whose usage was last asked for while the list is open: asked again once they change.
    usage_read: Option<Vec<(String, &'static str, String)>>,
    /// Where the one list's 「＋」s and 「…」s were laid out (unified-accounts).
    triggers: unified::Triggers,
    /// The focus of the list's controls Tab goes among.
    pub(super) stops: Stops,
    /// What had the focus as the list opened, given back as it closes ([`Root::sync_accounts_focus`]).
    pub(super) opener: Option<FocusHandle>,
}

#[derive(Default)]
struct AgentUi {
    pending: Option<(String, Operation)>,
    /// What went wrong (`Err`) or what was done (`Ok`), under the agent's accounts.
    notice: Option<Result<String, String>>,
    /// Why the last code did not work: said in the login's own box.
    code_error: Option<String>,
    login: Option<LoginProgress>,
    code: Option<CodeInput>,
    confirm: Option<Operation>,
    finished_login: Option<String>,
}

struct CodeInput {
    field: Entity<TextInput>,
    _submit: Subscription,
}

struct LoginProgress {
    info: AccountLogin,
    count: usize,
    reported: bool,
}

#[derive(Clone)]
enum Operation {
    Start(usize),
    Code(String),
    Cancel(String),
    /// `in_use`: the sessions gasho-daemon said use the account, which the person agreed to log out anyway (`force`).
    /// `name`: what the account is called, which the result says. `api`: an API connection's, which is removed.
    Logout {
        account: String,
        name: String,
        in_use: Vec<String>,
        api: bool,
    },
    /// `provider`: with unified-accounts, the kind whose default it becomes, which the result names.
    Switch {
        account: String,
        name: String,
        provider: Option<unified::Provider>,
    },
}

impl Operation {
    /// How long its answer is waited for (gasho-web's `lib/accounts.ts`).
    fn timeout(&self) -> Duration {
        Duration::from_secs(match self {
            Self::Start(_) => 25,
            Self::Code(_) => 45,
            Self::Switch { .. } => 75,
            Self::Logout { .. } | Self::Cancel(_) => 30,
        })
    }
}

impl AgentUi {
    /// What the list said and asked, which it does not keep while closed: gasho-web's go with its popover.
    fn forget_said(&mut self) {
        self.notice = None;
        self.code_error = None;
        self.confirm = None;
    }

    fn clear_login(&mut self) {
        self.login = None;
        self.code = None;
        self.code_error = None;
    }

    fn sync(&mut self, accounts: Option<&AgentAccounts>) {
        let count = accounts.map_or(0, |a| a.accounts.len());
        let info = accounts.and_then(|a| a.login.as_ref());
        // A successful reply can precede the capability update that removes the login.
        if let Some(finished) = self.finished_login.take()
            && info.is_some_and(|info| info.login_id == finished)
        {
            self.finished_login = Some(finished);
            return;
        }
        if let Some(info) = info {
            if let Some(login) = &mut self.login
                && login.info.login_id == info.login_id
            {
                login.reported = true;
                login.info = info.clone();
            } else {
                self.code = None;
                self.code_error = None;
                self.confirm = None;
                self.notice = None;
                self.login = Some(LoginProgress {
                    info: info.clone(),
                    count,
                    reported: true,
                });
            }
        } else if let Some(login) = &self.login
            && (login.reported || count > login.count)
        {
            // Gone with one more account listed, it is done (Codex's, which no command answers); else it says
            // nothing, as gasho-web.
            if self.pending.is_none() && count > login.count {
                self.notice = Some(Ok(i18n::text("accounts-logged-in").into()));
            }
            self.clear_login();
        }
    }

    fn finish(&mut self, operation: Operation, result: &CommandResult, count: usize) {
        if let Operation::Logout { account, name, api, .. } = &operation
            && !result.in_use.is_empty()
        {
            self.confirm = Some(Operation::Logout {
                account: account.clone(),
                name: name.clone(),
                in_use: result.in_use.clone(),
                api: *api,
            });
            return;
        }
        if !result.ok {
            let error = (result.error.clone()).unwrap_or_else(|| i18n::text("accounts-failed").into());
            if matches!(operation, Operation::Code(_)) {
                self.code_error = Some(error);
            } else {
                self.notice = Some(Err(error));
            }
            return;
        }
        let named = |id: &str, name: String| i18n::text_with(id, [("name", name.into())]);
        let done: String = match operation {
            Operation::Start(before) => {
                if self.login.is_some() {
                    return;
                }
                if count > before {
                    i18n::text("accounts-logged-in").into()
                } else {
                    if let Some(info) = &result.login {
                        self.login = Some(LoginProgress {
                            info: info.clone(),
                            count: before,
                            reported: false,
                        });
                    }
                    return;
                }
            }
            Operation::Code(ref id) | Operation::Cancel(ref id) => {
                if self.login.as_ref().is_some_and(|l| l.info.login_id == *id) {
                    self.finished_login = Some(id.clone());
                    self.clear_login();
                }
                if matches!(operation, Operation::Cancel(_)) {
                    return;
                }
                i18n::text("accounts-logged-in").into()
            }
            Operation::Logout { name, api: true, .. } => named("accounts-removed", name),
            Operation::Logout { name, .. } => named("accounts-logged-out", name),
            Operation::Switch { name, provider, .. } => {
                let name = ("name", name.into());
                let provider = provider.map(|provider| ("provider", provider.name().into()));
                let stopped = (result.stopped_turns.filter(|&n| n > 0)).map(|turns| ("count", i18n::plain(turns)));
                match (provider, stopped) {
                    (Some(provider), Some(count)) => {
                        i18n::text_with("accounts-default-set-stopped", [name, provider, count])
                    }
                    (Some(provider), None) => i18n::text_with("accounts-default-set", [name, provider]),
                    (None, Some(count)) => i18n::text_with("accounts-switched-stopped", [name, count]),
                    (None, None) => i18n::text_with("accounts-switched", [name]),
                }
            }
        };
        self.notice = Some(Ok(done));
    }
}

impl Accounts {
    pub fn inputs(&self) -> impl Iterator<Item = &Entity<TextInput>> {
        self.machines
            .values()
            .flat_map(|agents| agents.values())
            .filter_map(|row| row.code.as_ref().map(|code| &code.field))
            .filter(|_| self.shown())
    }

    /// Whether the list is shown: beside the button, or on its screen.
    pub(super) fn shown(&self) -> bool {
        self.open || self.page
    }

    /// The machines changed. With unified-accounts (`unified`), a login is followed by the dialog that started it
    /// ([`super::dialogs::account_add`]): the rows keep none of their own.
    pub fn sync(&mut self, machines: &[MachineInfo], unified: bool) {
        let shown = self.shown();
        self.machines.retain(|id, _| machines.iter().any(|m| m.id == *id));
        for machine in machines.iter().filter(|m| m.connected && m.can_manage_accounts) {
            for agent in unified::AGENTS {
                let known = machine.agent_accounts(agent);
                if known.is_some() || self.machines.get(&machine.id).is_some_and(|m| m.contains_key(agent)) {
                    let row = self
                        .machines
                        .entry(machine.id.clone())
                        .or_default()
                        .entry(agent)
                        .or_default();
                    if unified {
                        row.clear_login();
                    } else if agent != ANTIGRAVITY {
                        row.sync(known);
                    }
                    if !shown {
                        row.forget_said();
                    }
                }
            }
        }
    }

    /// Whether one of the list's controls or fields has the focus.
    pub(super) fn has_focus(&self, window: &Window, cx: &App) -> bool {
        self.stops.focused(window)
            || self
                .inputs()
                .any(|field| field.read(cx).focus_handle(cx).is_focused(window))
    }

    /// What takes the keys as the button that has them goes with what it is asked in ([`asked_place`]).
    pub(super) fn around_asked(&self, window: &Window, cx: &App) -> Option<FocusHandle> {
        let id = self.stops.focused_id(window)?;
        let row = id.strip_suffix("/dismiss").or_else(|| id.strip_suffix("/confirm"))?;
        Some(self.stops.get(asked_id(row), cx))
    }

    /// Closes the list beside the button.
    fn close(&mut self) {
        self.open = false;
        self.leave();
    }

    /// Once the list is shown nowhere, what it said and asked goes, as gasho-web's goes with its popover or screen.
    fn leave(&mut self) {
        if self.shown() {
            return;
        }
        self.usage_read = None;
        for row in self.machines.values_mut().flat_map(|agents| agents.values_mut()) {
            row.code = None;
            row.forget_said();
        }
    }

    /// Whether the usage of the accounts is to be asked for again: the list is open, and the logged-in accounts that
    /// read it are not those last asked for (gasho-web's `useAccountUsageReads`).
    pub fn usage_to_read(&mut self, machines: &Machines) -> bool {
        if !self.shown() {
            self.usage_read = None;
            return false;
        }
        let targets = usage_targets(machines);
        if self.usage_read.as_ref() == Some(&targets) {
            return false;
        }
        let any = !targets.is_empty();
        self.usage_read = Some(targets);
        any
    }

    pub fn connection_lost(&mut self) {
        // Once connected again, the usage is asked for again.
        self.usage_read = None;
        for row in self.machines.values_mut().flat_map(|agents| agents.values_mut()) {
            if row.pending.take().is_some() {
                row.notice = Some(Err(result_lost().into()));
            }
            row.code = None;
            row.confirm = None;
        }
    }

    pub fn result(&mut self, machines: &[MachineInfo], machine: &str, id: &str, result: &CommandResult) {
        let shown = self.shown();
        let Some(agents) = self.machines.get_mut(machine) else {
            return;
        };
        for (&agent, row) in agents {
            if row.pending.as_ref().is_some_and(|(request, _)| request == id) {
                let (_, operation) = row.pending.take().unwrap();
                let count = machines
                    .iter()
                    .find(|m| m.id == machine)
                    .and_then(|m| m.agent_accounts(agent))
                    .map_or(0, |a| a.accounts.len());
                row.finish(operation, result, count);
                if !shown {
                    row.forget_said();
                }
                break;
            }
        }
    }

    /// Sends `operation` as the request `id`, unless one it waits behind is not answered yet: how long its answer is
    /// waited for, once it is sent.
    fn send(
        &mut self,
        live: &Live,
        id: String,
        machine: &str,
        agent: &'static str,
        operation: Operation,
        cx: &App,
    ) -> Option<Duration> {
        let rows = self.machines.entry(machine.to_owned()).or_default();
        if unified() {
            if rows.values().any(|row| row.pending.is_some()) {
                return None;
            }
            for row in rows.values_mut() {
                row.notice = None;
            }
        }
        let row = rows.entry(agent).or_default();
        if row.pending.is_some() {
            return None;
        }

        let request_id = id.clone();
        let target = machine.to_owned();
        let message = match &operation {
            Operation::Start(_) => ClientToHub::AccountLoginStart {
                request_id,
                machine: target,
                agent,
            },
            Operation::Code(login_id) => {
                let field = row.code.as_ref()?;
                let field = field.field.read(cx);
                let code = field.text().trim();
                if code.is_empty() || field.is_composing() {
                    return None;
                }
                ClientToHub::AccountLoginCode {
                    request_id,
                    machine: target,
                    login_id: login_id.clone(),
                    code: code.to_owned(),
                }
            }
            Operation::Cancel(login_id) => ClientToHub::AccountLoginCancel {
                request_id,
                machine: target,
                login_id: login_id.clone(),
            },
            Operation::Logout { account, in_use, .. } => ClientToHub::AccountLogout {
                request_id,
                machine: target,
                agent,
                account: account.clone(),
                force: (!in_use.is_empty()).then_some(true),
            },
            Operation::Switch { account, .. } => ClientToHub::AccountDefaultSet {
                request_id,
                machine: target,
                agent,
                account: account.clone(),
            },
        };
        row.confirm = None;
        row.notice = None;
        row.code_error = None;
        if let Err(error) = live.send(&message) {
            row.notice = Some(Err(error.to_string()));
            return None;
        }
        let wait = operation.timeout();
        // The code stays in its field until it worked: a wrong one is put right and sent again.
        row.pending = Some((id, operation));
        Some(wait)
    }

    /// The logins shown that take a code and have no field for it yet: of which working server and agent, and their id.
    fn codes_without_field(&self) -> Vec<(String, &'static str, String)> {
        if !self.shown() {
            return vec![];
        }
        let rows = self
            .machines
            .iter()
            .flat_map(|(machine, agents)| agents.iter().map(move |(&agent, row)| (machine, agent, row)));
        rows.filter(|(_, _, row)| row.code.is_none())
            .filter_map(|(machine, agent, row)| {
                let info = &row.login.as_ref()?.info;
                info.needs_code.then(|| (machine.clone(), agent, info.login_id.clone()))
            })
            .collect()
    }
}

/// The logged-in accounts whose usage the list shows, as gasho-web's `usageTargets`: of the connected working servers
/// whose gasho-daemon reads it; Antigravity's too in the one list ([`unified()`]), which alone has their rows.
fn usage_targets(machines: &Machines) -> Vec<(String, &'static str, String)> {
    let agy = unified();
    machines
        .list
        .iter()
        .filter(|m| m.connected && m.can_read_account_usage)
        .flat_map(|m| {
            let agents = AGENTS
                .into_iter()
                .chain((agy && m.can_read_antigravity_usage).then_some(ANTIGRAVITY));
            agents.flat_map(move |agent| {
                m.agent_accounts(agent)
                    .into_iter()
                    .flat_map(|a| &a.accounts)
                    .filter(|a| a.status == "available" && a.api.is_none())
                    .map(move |a| (m.id.clone(), agent, a.id.clone()))
            })
        })
        .collect()
}

fn agent_status<'a>(machine: &'a MachineInfo, agent: &str) -> Option<&'a str> {
    machine
        .agent_accounts(agent)
        .and_then(|a| a.accounts.iter().find(|a| a.is_default))
        .map(|a| a.status.as_str())
        .or_else(|| machine.agents.get(agent).map(|a| a.status.as_str()))
}

/// The agents of a working server that the list shows: those installed, and those that have accounts (gasho-web's
/// `accountAgents`).
fn account_agents(machine: &MachineInfo) -> Vec<&'static str> {
    AGENTS
        .into_iter()
        .filter(|agent| machine.agents.contains_key(*agent) || machine.agent_accounts(agent).is_some())
        .collect()
}

/// Whether an account the list shows cannot be used until someone logs in: the アカウント button shows a dot then.
pub(super) fn needs_login(machines: &[MachineInfo], unified: bool) -> bool {
    if unified {
        return unified::needs_login(machines);
    }
    machines.iter().any(|m| {
        m.connected
            && account_agents(m)
                .into_iter()
                .any(|agent| agent_status(m, agent) == Some("loginRequired"))
    })
}

/// An agent's state, as gasho-web's `AGENT_STATUS_LABEL` says it.
fn status_label(status: &str) -> Cow<'static, str> {
    i18n::text(match status {
        "available" => "accounts-state-ready",
        "loginRequired" => "accounts-state-logged-out",
        _ => "accounts-state-unchecked",
    })
}

/// A plan as Claude Code (subscriptionType) and Codex (planType) name it, as people call it (gasho-web's `planLabel`).
pub(in crate::ui) fn plan_label(plan: Option<&str>) -> Option<String> {
    let plan = plan.filter(|p| !p.is_empty())?;
    let known = match plan.to_lowercase().as_str() {
        "ultra" => "Ultra",
        "max" => "Max",
        "pro" => "Pro",
        "team" => "Team",
        "enterprise" => "Enterprise",
        "plus" => "Plus",
        "free" => "Free",
        "business" => "Business",
        _ => return Some(plan.to_owned()),
    };
    Some(known.to_owned())
}

/// What an account is called: an API connection's name, its address, or for one that does not tell it, where it is.
/// With unified-accounts, "home" is called as any other: it is not told apart (gasho-web's `accountName`).
pub(super) fn account_name(account: &AgentAccount) -> Cow<'_, str> {
    if let Some(api) = &account.api {
        return api.name.as_str().into();
    }
    account.email.as_deref().map_or_else(
        || {
            i18n::text(if account.id == "home" && !unified() {
                "accounts-home"
            } else {
                "accounts-no-address"
            })
        },
        Cow::Borrowed,
    )
}

/// What an account is called among those to pick from: an API connection, also by its model (gasho-web's
/// `accountChoiceName`).
pub(super) fn account_choice_name(account: &AgentAccount) -> String {
    match &account.api {
        Some(api) => i18n::in_a_row([&api.name, &api.model]),
        None => account_name(account).into_owned(),
    }
}

/// The turns of Codex that switching its account stops: none where each account has an app-server of its own.
fn codex_turns(machine: &MachineInfo, agent: &str) -> usize {
    if agent != CODEX || machine.can_pick_codex_account {
        return 0;
    }
    machine
        .sessions
        .iter()
        .filter(|s| s.agent() == CODEX && matches!(s.status, SessionStatus::Busy | SessionStatus::Waiting))
        .count()
}

impl Root {
    /// What the accounts keep.
    pub(super) fn accounts_page<'a>(&self, cx: &'a App) -> &'a Accounts {
        &self.accounts.read(cx).page
    }

    /// `change` of what the accounts keep, which by itself draws nothing again ([`Self::accounts_changed`]).
    pub(super) fn change_accounts<T>(&self, cx: &mut App, change: impl FnOnce(&mut Accounts) -> T) -> T {
        self.accounts.update(cx, |accounts, _| change(&mut accounts.page))
    }

    /// What the accounts keep changed, and is drawn again where it shows, if it does: on their screen, or beside the
    /// button.
    fn accounts_changed(&self, cx: &mut Context<Self>) {
        let accounts = self.accounts_page(cx);
        let (page, open) = (accounts.page, accounts.open);
        if page {
            self.accounts.update(cx, |_, cx| cx.notify());
        }
        if open {
            self.parts.redraw_overlays(cx);
        }
    }

    pub(super) fn toggle_accounts(&mut self, cx: &mut Context<Self>) {
        let accounts = self.accounts_page(cx);
        if accounts.open {
            self.close_accounts(cx);
        } else if !accounts.page {
            self.change_accounts(cx, |accounts| {
                accounts.open = true;
                accounts.usage_read = None;
            });
            self.read_accounts_usage(cx);
            cx.notify();
        }
    }

    pub(super) fn close_accounts(&mut self, cx: &mut Context<Self>) {
        self.change_accounts(cx, Accounts::close);
        cx.notify();
    }

    /// Asks for the usage of the accounts shown, unless it was asked for since they changed.
    fn read_accounts_usage(&mut self, cx: &mut Context<Self>) {
        if let Screen::Connected(live) = &mut self.screen
            && self
                .accounts
                .update(cx, |accounts, _| accounts.page.usage_to_read(&live.machines))
        {
            live.read_account_usage(None);
        }
    }

    /// Gives each login shown that takes a code its field, as the window is drawn.
    pub(super) fn prepare_account_codes(&mut self, cx: &mut Context<Self>) {
        for (machine, agent, login) in self.accounts_page(cx).codes_without_field() {
            let field = cx.new(|cx| {
                TextInput::new(false, "", Placeholder::Text("accounts-code"), cx)
                    .small_code()
                    .pass_tab()
            });
            let submit = cx.subscribe(&field, {
                let machine = machine.clone();
                move |root, _, event, cx| {
                    if matches!(event, InputEvent::Submit) {
                        root.send_account(&machine, agent, Operation::Code(login.clone()), cx);
                    }
                }
            });
            self.change_accounts(cx, |accounts| {
                let row = accounts.machines.entry(machine).or_default().entry(agent).or_default();
                row.code = Some(CodeInput { field, _submit: submit });
            });
        }
    }

    /// Follows whether the accounts' screen is shown, as the window is drawn: shown, the usage of the accounts is read,
    /// as it is as the list opens beside the button; left, what it said and asked goes.
    pub(super) fn sync_accounts_page(&mut self, cx: &mut Context<Self>) {
        let page = matches!(&self.screen, Screen::Connected(live) if live.route == Route::Accounts);
        if self.accounts_page(cx).page == page {
            return;
        }
        self.change_accounts(cx, |accounts| {
            accounts.page = page;
            if page {
                // The list beside the button closes: the screen has it.
                accounts.open = false;
            } else {
                accounts.leave();
            }
        });
        if page {
            self.read_accounts_usage(cx);
        }
    }

    fn confirm_account(&mut self, machine: &str, agent: &'static str, operation: Operation, cx: &mut Context<Self>) {
        self.change_accounts(cx, |accounts| {
            let rows = accounts.machines.entry(machine.to_owned()).or_default();
            // The one list asks one thing at a time, and says what was done in one place.
            if unified() {
                for row in rows.values_mut() {
                    row.confirm = None;
                    row.notice = None;
                }
            }
            let row = rows.entry(agent).or_default();
            row.confirm = Some(operation);
            row.notice = None;
        });
        self.accounts_changed(cx);
    }

    fn dismiss_account(&mut self, machine: &str, agent: &'static str, cx: &mut Context<Self>) {
        self.change_accounts(cx, |accounts| {
            if let Some(row) = accounts.machines.get_mut(machine).and_then(|rows| rows.get_mut(agent)) {
                row.confirm = None;
            }
        });
        self.accounts_changed(cx);
    }

    fn send_account(&mut self, machine: &str, agent: &'static str, operation: Operation, cx: &mut Context<Self>) {
        let id = self.request_id();
        let Screen::Connected(live) = &self.screen else { return };
        if !matches!(live.link, Link::Online)
            || !live
                .machines
                .list
                .iter()
                .any(|m| m.id == machine && m.connected && m.can_manage_accounts)
        {
            return;
        }
        let sent = self.accounts.update(cx, |accounts, cx| {
            accounts.page.send(live, id.clone(), machine, agent, operation, cx)
        });
        if let Some(wait) = sent {
            let machine = machine.to_owned();
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(wait).await;
                this.update(cx, |this, cx| {
                    if let Screen::Connected(live) = &this.screen {
                        let lost = CommandResult {
                            error: Some(i18n::text("common-no-reply").into()),
                            ..Default::default()
                        };
                        this.accounts.update(cx, |accounts, _| {
                            accounts.page.result(&live.machines.list, &machine, &id, &lost);
                        });
                        this.accounts_changed(cx);
                    }
                })
                .ok();
            })
            .detach();
        }
        self.accounts_changed(cx);
    }
}

/// gasho-web's `SMALL_BUTTON` of the accounts: `h-7 px-2 text-xs`, bordered, its icon `size-3` before its label.
pub(in crate::ui) fn small_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    mark: Option<AnyElement>,
    enabled: bool,
) -> Hovered<Stateful<Div>> {
    div()
        .id(id)
        .h_7()
        .px_2()
        .flex()
        .flex_none()
        .items_center()
        .gap_1()
        .whitespace_nowrap()
        .rounded(px(RADIUS_MD))
        .border_1()
        .tw_text_xs()
        .text_color(FOREGROUND())
        .children(mark)
        .child(label.into())
        .when(enabled, |b| b.cursor_pointer())
        .when(!enabled, |b| b.opacity(0.5))
        .hover_colors(HoverColors::default().border(border(), if enabled { border_hover() } else { border() }))
}

/// gasho-web's `PRIMARY_BUTTON` of the accounts: `h-7 px-2.5 text-xs font-medium`, white, at 90% under the pointer.
pub(in crate::ui) fn primary_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    mark: Option<AnyElement>,
    enabled: bool,
) -> Hovered<Stateful<Div>> {
    div()
        .id(id)
        .h_7()
        .px(px(10.))
        .flex()
        .flex_none()
        .items_center()
        .gap_1()
        .whitespace_nowrap()
        .rounded(px(RADIUS_MD))
        .bg(PRIMARY())
        .tw_text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(PRIMARY_FG())
        .children(mark)
        .child(label.into())
        .when(enabled, |b| b.cursor_pointer())
        .when(!enabled, |b| b.opacity(0.5))
        .hover_now(move |b| if enabled { b.opacity(0.9) } else { b })
}

/// An icon of a button (`size-3`), or the `LoaderCircle` turning in its place while what it does goes on.
fn mark(name: &'static str, spin: Option<(ElementId, &Slots)>, color: impl Tint) -> AnyElement {
    match spin {
        Some((id, layer)) => anim::spinner(id, "loader-circle", 12., color.tint())
            .over(layer)
            .into_any_element(),
        None => icon(name, 12., color.tint()).into_any_element(),
    }
}

/// `text-[11px] text-muted-foreground`.
pub(in crate::ui) fn small_note(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(11.))
        .line_height(px(16.))
        .text_color(MUTED_FG())
        .child(text.into())
}

pub(super) fn render(root: &Root, live: &Live, accounts: &Accounts, window: &Window, cx: &Context<Root>) -> AnyElement {
    let window_size = super::touch::room(window);
    let sidebar_width = px(if root.sidebar.collapsed {
        sidebar::COLLAPSED
    } else {
        root.sidebar.width
    });
    // `w-96 max-w-[calc(100vw-24px)]`, `h-[min(36rem,available)]`.
    let width = px(384.).min((window_size.width - px(24.)).max(px(0.)));
    // Beside the button (8 in from the sidebar's edge), 10 from it (`side="right" sideOffset={10}`), its foot level
    // with the button's but 12 from the window's (`align="end" collisionPadding={12}`).
    let left = (sidebar_width + px(2.)).min(window_size.width - width - px(12.));
    let height = px(576.).min((window_size.height - px(24.)).max(px(0.)));
    div()
        .id("accounts-overlay")
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .right_0()
        .occlude()
        .on_click(cx.listener(|this, _, _, cx| this.close_accounts(cx)))
        .child(
            div()
                .id("accounts")
                .absolute()
                .left(left)
                .bottom(px(12.))
                .w(width)
                .h(height)
                .flex()
                .flex_col()
                .rounded(px(RADIUS_XL))
                .border_1()
                .border_color(border())
                .bg(SURFACE())
                .tw_text_sm()
                .shadow(TwShadow::Xl.layers())
                .on_click(|_, _, cx| cx.stop_propagation())
                .child(
                    div()
                        .px(px(14.))
                        .pt_3()
                        .pb_2()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(i18n::text("accounts-title")),
                )
                .child(
                    div()
                        .id("account-list")
                        .flex_1()
                        .min_h_0()
                        .scroll_down()
                        .px_3()
                        .pb_3()
                        .child(panel(live, accounts, &root.parts.overlays_motion, cx))
                        .scrollbars()
                        .inside_corners(0., RADIUS_XL, 1.),
                ),
        )
        .into_any_element()
}

/// The accounts' screen (gasho-web's `AccountsView`, `#/accounts`): the list of the popover, under its title, as a
/// narrow window's drawer opens it. `narrow`: gasho-web's below `md`, with less room round it. Its moving parts are laid
/// out over `layer`.
fn render_page(live: &Live, accounts: &Accounts, narrow: bool, layer: &Slots, cx: &Context<Root>) -> AnyElement {
    div()
        .id("accounts-page")
        .size_full()
        .scroll_down()
        .child(
            // `mx-auto flex max-w-2xl flex-col gap-4 p-4 md:p-6`.
            window_controls::page()
                .debug_selector(|| "accounts-page".into())
                .mx_auto()
                .w_full()
                .max_w(px(672.))
                .flex()
                .flex_col()
                .gap_4()
                .p(px(super::pages::padding(narrow)))
                .tw_text_sm()
                .child(
                    window_controls::words()
                        .debug_selector(|| "accounts-title".into())
                        .tw_text_xl()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(i18n::text("accounts-title")),
                )
                .child(panel(live, accounts, layer, cx)),
        )
        .scrollbars()
        .into_any_element()
}

/// The working servers' accounts, those connected first, or why there are none (gasho-web's `AccountsPanel`): their
/// moving parts are laid out over `layer`.
fn panel(live: &Live, accounts: &Accounts, layer: &Slots, cx: &Context<Root>) -> Div {
    let mut machines: Vec<_> = live.machines.list.iter().collect();
    machines.sort_by_key(|m| !m.connected);
    let online = matches!(live.link, Link::Online);
    div()
        .flex()
        .flex_col()
        .gap_3()
        .when(machines.is_empty(), |b| {
            b.child(
                div()
                    .px_1()
                    .py_2()
                    .text_color(MUTED_FG())
                    .child(i18n::text(if live.machines.received {
                        "accounts-no-machines"
                    } else {
                        "accounts-awaiting-machines"
                    })),
            )
        })
        .children(machines.into_iter().map(|m| {
            if unified() {
                unified::render_machine(live, accounts, m, online, layer, cx)
            } else {
                render_machine(live, accounts, m, online, layer, cx).into_any_element()
            }
        }))
}

/// A working server's accounts, by agent: each with its accounts and its own login.
fn render_machine(
    live: &Live,
    accounts: &Accounts,
    m: &MachineInfo,
    online: bool,
    layer: &Slots,
    cx: &Context<Root>,
) -> gpui::Stateful<Div> {
    let agents = account_agents(m);
    let managed = m.can_manage_accounts;
    div()
        .id(SharedString::from(m.id.clone()))
        .flex_none()
        .flex()
        .flex_col()
        .p_3()
        .rounded(px(RADIUS_XL))
        .border_1()
        .border_color(border())
        .bg(BACKGROUND())
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .font_weight(FontWeight::MEDIUM)
                .child(div().min_w_0().truncate().child(m.name.clone()))
                .when(!m.connected, |b| {
                    b.child(
                        div()
                            .flex_none()
                            .rounded_full()
                            .bg(HIGHLIGHT())
                            .px(px(6.))
                            .py(px(2.))
                            .text_size(px(10.))
                            .line_height(px(14.))
                            .font_weight(FontWeight::NORMAL)
                            .text_color(MUTED_ON_GRAY())
                            .child(i18n::text("common-offline")),
                    )
                }),
        )
        .when(agents.is_empty(), |b| {
            // A gasho-daemon that manages accounts tells its agents: one that tells none
            // found neither (`m.agents` is absent from one that does not look for them).
            b.child(div().mt_1().tw_text_xs().text_color(MUTED_FG()).child(i18n::text(
                if managed || !m.agents.is_empty() {
                    "accounts-no-agents"
                } else {
                    "accounts-agents-untold"
                },
            )))
        })
        .when(!agents.is_empty(), |b| {
            b.child(
                div()
                    .mt_2()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .children(agents.into_iter().map(|agent| {
                        if managed {
                            render_agent(
                                m,
                                &live.machines,
                                agent,
                                accounts.machines.get(&m.id).and_then(|a| a.get(agent)),
                                m.connected && online,
                                m.can_read_account_usage,
                                &accounts.stops,
                                layer,
                                cx,
                            )
                            .into_any_element()
                        } else {
                            render_state_only(m, agent).into_any_element()
                        }
                    }))
                    .when(!managed, |b| b.child(small_note(i18n::text("accounts-daemon-too-old")))),
            )
        })
}

/// A gasho-daemon that does not keep accounts: whether the agent is logged in, and what to run to log in (gasho-web's
/// `AgentStateOnly`).
fn render_state_only(machine: &MachineInfo, agent: &'static str) -> Div {
    let info = machine.agents.get(agent);
    let plan = (agent == CLAUDE)
        .then(|| plan_label(machine.claude_subscription_type.as_deref()))
        .flatten();
    div()
        .child(
            div()
                .tw_text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(MUTED_FG())
                .child(agent_name(agent)),
        )
        .child(
            div()
                .mt(px(2.))
                .flex()
                .items_baseline()
                .child(info.map_or_else(|| i18n::text("accounts-state-unknown"), |i| status_label(&i.status)))
                .children(plan.map(|plan| div().ml(px(6.)).tw_text_xs().text_color(MUTED_FG()).child(plan))),
        )
        .when(info.is_some_and(|i| i.status == "loginRequired"), |b| {
            b.child(
                div()
                    .debug_selector(|| "login-hint".into())
                    .mt_1()
                    .tw_text_xs()
                    .text_color(MUTED_FG())
                    .child(i18n::text("accounts-log-in-by-command")),
            )
            .child(
                command_line(
                    "cli",
                    if agent == CLAUDE {
                        "claude auth login"
                    } else {
                        "codex login"
                    }
                    .into(),
                )
                .debug_selector(|| "login-command".into()),
            )
        })
}

#[allow(clippy::too_many_arguments)]
fn render_agent(
    machine: &MachineInfo,
    machines: &Machines,
    agent: &'static str,
    ui: Option<&AgentUi>,
    online: bool,
    usage: bool,
    stops: &Stops,
    layer: &Slots,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let known = machine.agent_accounts(agent);
    let mut accounts: Vec<_> = known.into_iter().flat_map(|a| &a.accounts).collect();
    accounts.sort_by_key(|a| !a.is_default);
    let login = ui.and_then(|row| row.login.as_ref()).map(|l| &l.info);
    let pending = ui.and_then(|row| row.pending.as_ref());
    let doing = |what: fn(&Operation) -> bool| pending.is_some_and(|(_, op)| what(op));
    let confirm = ui.and_then(|row| row.confirm.as_ref());
    // Offline, or doing one thing: as gasho-web's, the rest waits.
    let enabled = online && pending.is_none();
    let send = |operation: Operation| {
        let id = machine.id.clone();
        cx.listener(move |this, _: &gpui::ClickEvent, _, cx| this.send_account(&id, agent, operation.clone(), cx))
    };
    let ask = |operation: Operation| {
        let id = machine.id.clone();
        cx.listener(move |this, _: &gpui::ClickEvent, _, cx| this.confirm_account(&id, agent, operation.clone(), cx))
    };
    let starting = doing(|op| matches!(op, Operation::Start(_)));
    let switching = doing(|op| matches!(op, Operation::Switch { .. }));
    let stop = |control: &str| stops.get(format!("{}/{agent}/{control}", machine.id), cx);
    watch_pointer(div())
        .id(agent)
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .tw_text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(MUTED_FG())
                        .child(agent_name(agent)),
                )
                .when(login.is_none(), |b| {
                    let label = i18n::text(if accounts.iter().any(|a| a.status == "available") {
                        "accounts-add"
                    } else {
                        "accounts-log-in"
                    });
                    b.child(focusable(
                        small_button(
                            "start",
                            label,
                            Some(mark(
                                "log-in",
                                starting.then(|| (ElementId::from("start-spin"), layer)),
                                FOREGROUND(),
                            )),
                            enabled,
                        )
                        .debug_selector(|| "account-add".into())
                        .when(enabled, |b| b.on_click(send(Operation::Start(accounts.len())))),
                        &stop("start"),
                    ))
                }),
        )
        .when(accounts.is_empty() && login.is_none(), |b| {
            b.child(
                div()
                    .mt_1()
                    .tw_text_xs()
                    .text_color(MUTED_FG())
                    .child(i18n::text("accounts-none")),
            )
        })
        .child(
            div()
                .mt_1()
                .flex()
                .flex_col()
                .gap_1()
                .children(accounts.into_iter().map(|a| {
                    let name = account_name(a).into_owned();
                    let switch = Operation::Switch {
                        account: a.id.clone(),
                        name: name.clone(),
                        provider: None,
                    };
                    let line = i18n::in_a_row(
                        [
                            plan_label(a.plan.as_deref()),
                            (a.status != "available").then(|| status_label(&a.status).into_owned()),
                        ]
                        .into_iter()
                        .flatten(),
                    );
                    let usage = (usage && a.status == "available")
                        .then(|| usage_note(machines.usage_of(&machine.id, agent, Some(&a.id)), agent))
                        .flatten();
                    div()
                        .id(SharedString::from(a.id.clone()))
                        .flex()
                        .items_center()
                        .gap_2()
                        .px(px(6.))
                        .py_1()
                        .rounded(px(RADIUS_LG))
                        .hover_colors(HoverColors::default().bg(alpha(HIGHLIGHT(), 0), HIGHLIGHT()))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(6.))
                                        .child(
                                            div()
                                                .min_w_0()
                                                .truncate()
                                                .when(a.email.is_none(), |b| b.text_color(MUTED_ON_GRAY()))
                                                .child(name.clone()),
                                        )
                                        .when(a.is_default, |b| b.child(default_badge())),
                                )
                                .when(!line.is_empty(), |b| b.child(small_note(line).truncate()))
                                .children(usage),
                        )
                        .when(!a.is_default && a.status == "available", |b| {
                            let spin = switching.then(|| (ElementId::from("default-spin"), layer));
                            let spinner = spin.map(|(id, layer)| {
                                anim::spinner(id, "loader-circle", 12., FOREGROUND())
                                    .over(layer)
                                    .into_any_element()
                            });
                            b.child(focusable(
                                small_button("default", i18n::text("accounts-make-default"), spinner, enabled).when(
                                    enabled,
                                    |b| {
                                        if codex_turns(machine, agent) > 0 {
                                            b.on_click(ask(switch))
                                        } else {
                                            b.on_click(send(switch))
                                        }
                                    },
                                ),
                                &stop(&format!("{}/default", a.id)),
                            ))
                        })
                        .when(a.status != "loginRequired", |b| {
                            let focus = stop(&format!("{}/logout", a.id));
                            b.child(focusable(
                                small_button(
                                    "logout",
                                    i18n::text("accounts-log-out"),
                                    Some(mark("log-out", None, FOREGROUND())),
                                    enabled,
                                )
                                .when(enabled, |b| {
                                    b.on_click(ask(Operation::Logout {
                                        account: a.id.clone(),
                                        name,
                                        in_use: vec![],
                                        api: false,
                                    }))
                                }),
                                &focus,
                            ))
                        })
                })),
        )
        .when_some(login, |b, l| {
            let code = ui.and_then(|r| r.code.as_ref()).map(|code| code.field.clone());
            let code_error = ui.and_then(|r| r.code_error.clone());
            b.child(login_steps(
                l, code, code_error, online, &doing, &stop, layer, cx, &send,
            ))
        })
        .child(asked_place(stops, &format!("{}/{agent}", machine.id), cx))
        .when_some(confirm, |b, operation| {
            let id = machine.id.clone();
            let (text, label) = match operation {
                Operation::Switch { .. } => (ask_switch(codex_turns(machine, agent)), "accounts-switch-now"),
                Operation::Logout {
                    account: id, in_use, ..
                } => {
                    let account = known.and_then(|a| a.accounts.iter().find(|a| a.id == *id));
                    let name = account.map_or_else(|| i18n::text("accounts-this-one"), account_name);
                    let asks = if !in_use.is_empty() {
                        "accounts-ask-log-out-in-use"
                    } else if account.is_some_and(|a| a.is_default) {
                        "accounts-ask-log-out-default"
                    } else {
                        "accounts-ask-log-out"
                    };
                    (i18n::text_with(asks, [("name", name.into())]), "accounts-log-out-now")
                }
                _ => unreachable!(),
            };
            let sessions: Vec<String> = match operation {
                Operation::Logout { in_use, .. } => in_use
                    .iter()
                    .map(|id| {
                        machine
                            .sessions
                            .iter()
                            .find(|s| s.session_id == *id)
                            .map_or_else(|| id.clone(), display_name)
                    })
                    .collect(),
                _ => vec![],
            };
            // `rounded-lg border border-amber-500/40 bg-amber-500/10 p-2 text-xs`.
            b.child(
                div()
                    .mt_2()
                    .p_2()
                    .rounded(px(RADIUS_LG))
                    .border_1()
                    .border_color(alpha(AMBER, 0x66))
                    .bg(alpha(AMBER, 0x1a))
                    .tw_text_xs()
                    .child(text)
                    .when(!sessions.is_empty(), |b| {
                        b.child(
                            div()
                                .mt_1()
                                .pl_4()
                                .flex()
                                .flex_col()
                                .children(sessions.into_iter().map(|name| {
                                    div()
                                        .relative()
                                        .child(div().absolute().left(px(-12.)).child("•"))
                                        .child(name)
                                })),
                        )
                    })
                    .child(
                        div()
                            .mt_2()
                            .flex()
                            .justify_end()
                            .gap(px(6.))
                            .child(focusable(
                                small_button("dismiss", i18n::text("common-stop-doing"), None, true)
                                    .debug_selector(|| "account-dismiss".into())
                                    .on_click(cx.listener(move |this, _, _, cx| this.dismiss_account(&id, agent, cx))),
                                &stop("dismiss"),
                            ))
                            .child(focusable(
                                primary_button("confirm", i18n::text(label), None, true)
                                    .on_click(send(operation.clone())),
                                &stop("confirm"),
                            )),
                    ),
            )
        })
        .when_some(ui.and_then(|row| row.notice.as_ref()), |b, notice| {
            let (text, color) = match notice {
                Ok(text) => (text, EMERALD_TEXT),
                Err(text) => (text, RED_400),
            };
            b.child(div().mt(px(6.)).tw_text_xs().text_color(rgb(color)).child(text.clone()))
        })
}

/// The id of [`asked_place`] of `row`, `<working server>/<agent>`.
fn asked_id(row: &str) -> String {
    format!("{row}/asked")
}

/// Where something is asked of `row` (`<working server>/<agent>`), drawn whether it is or not, and not seen: it takes
/// the keys as the buttons there go ([`Accounts::around_asked`]), for Tab to go on from where they were, as a
/// browser's does.
fn asked_place(stops: &Stops, row: &str, cx: &App) -> Stateful<Div> {
    let id = asked_id(row);
    stops.stop(id.clone(), cx).around(div().id(SharedString::from(id)))
}

/// What is asked before switching Codex's default, which stops its turns under way.
fn ask_switch(turns: usize) -> String {
    i18n::text_with("accounts-ask-switch", [("count", i18n::plain(turns))])
}

/// An account's usage under its name, as gasho-web's `AccountUsage`: its share of each limit, else that it has none,
/// is being read, or why it was not (in amber). Antigravity's: a line for each group of models, and nothing when agy
/// told none (not logged in).
fn usage_note(known: Option<&gasho_gpui::state::MachineUsage>, agent: &str) -> Option<Div> {
    // Each line is cut where there is no room for it, and told in full under the pointer.
    let note = |lines: Vec<String>, warn: bool| {
        div()
            .flex()
            .flex_col()
            .children(lines.into_iter().enumerate().map(|(i, line)| {
                small_note(line.clone())
                    .id(("account-usage", i))
                    .debug_selector(|| format!("account-usage-{i}"))
                    .tooltip(tooltip::text(line))
                    .truncate()
                    .tabular_nums()
                    .when(warn, |b| b.text_color(rgb(AMBER_400)))
            }))
    };
    if agent == ANTIGRAVITY {
        let lines = antigravity_usage_lines(known, now_ms());
        if lines.is_empty() {
            return Some(note(vec![known.and_then(|k| k.error.clone())?], true));
        }
        return Some(note(lines, false));
    }
    let line = account_usage_line(known, agent, now_ms());
    let none = agent == CLAUDE && known.and_then(|k| k.usage.as_ref()).is_some_and(|u| !u.available);
    let reading = known.is_some_and(|k| k.reading);
    let text = match &line {
        Some(line) => line.clone(),
        None if none => i18n::text("accounts-no-limits").into(),
        None if reading => i18n::text("accounts-reading-usage").into(),
        None => known.and_then(|k| k.error.clone())?,
    };
    let warn = line.is_none() && !none && !reading;
    Some(note(vec![text], warn))
}

/// `Check` and 「既定」 in a pill of the primary at 15% (`rounded-full bg-primary/15 px-1.5 py-0.5 text-[10px]`).
fn default_badge() -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(2.))
        .px(px(6.))
        .py(px(2.))
        .rounded_full()
        .bg(alpha(PRIMARY(), 0x26))
        .text_size(px(10.))
        .line_height(px(14.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(PRIMARY())
        .child(icon("check", 10., PRIMARY()))
        .child(i18n::text("common-default"))
}

/// A login under way, as gasho-web's `LoginSteps`: the page to open, and Claude Code's code typed here or Codex's
/// device code.
#[allow(clippy::too_many_arguments)]
fn login_steps<F>(
    l: &AccountLogin,
    code: Option<Entity<TextInput>>,
    code_error: Option<String>,
    online: bool,
    doing: &dyn Fn(fn(&Operation) -> bool) -> bool,
    stop: &dyn Fn(&str) -> FocusHandle,
    layer: &Slots,
    cx: &Context<Root>,
    send: &impl Fn(Operation) -> F,
) -> Div
where
    F: Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
{
    let link = super::dialogs::account_add::opens(l);
    let url = l.url.clone();
    let copy = l.url.clone();
    let sending = doing(|op| matches!(op, Operation::Code(_)));
    let cancelling = doing(|op| matches!(op, Operation::Cancel(_)));
    let typed = code
        .as_ref()
        .is_some_and(|field| !field.read(cx).text().trim().is_empty());
    let can_send = online && !sending && typed;
    let error = l.error.clone().or(code_error);
    div()
        .mt_2()
        .flex()
        .flex_col()
        .gap_2()
        .p(px(10.))
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(border())
        .bg(SURFACE())
        .tw_text_xs()
        .child(div().text_color(MUTED_FG()).child(i18n::text("accounts-login-page")))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.))
                .when(link, |b| {
                    b.child(focusable(
                        primary_button(
                            "auth-page",
                            i18n::text("accounts-open-login-page"),
                            Some(icon("external-link", 12., PRIMARY_FG()).into_any_element()),
                            true,
                        )
                        .min_w_0()
                        .on_click(move |_, _, cx| cx.open_url(&url)),
                        &stop("auth-page"),
                    ))
                })
                .when(!link, |b| {
                    b.child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .font_family(super::theme::MONO)
                            .child(l.url.clone()),
                    )
                })
                .child(focusable(
                    small_button(
                        "copy-url",
                        i18n::text("accounts-copy-url"),
                        Some(icon("copy", 12., FOREGROUND()).into_any_element()),
                        true,
                    )
                    .on_click(move |_, _, cx| cx.write_to_clipboard(ClipboardItem::new_string(copy.clone()))),
                    &stop("copy-url"),
                )),
        )
        .when_some(l.user_code.clone(), |b, user_code| {
            let copied = user_code.clone();
            b.child(
                div()
                    .child(
                        div()
                            .text_color(MUTED_FG())
                            .child(i18n::text("accounts-login-enter-code")),
                    )
                    .child(focusable(
                        // `mt-1 rounded-md border bg-background px-2 py-1 font-mono text-base tracking-[0.15em]`.
                        div()
                            .id("device-code")
                            .mt_1()
                            .flex()
                            .items_center()
                            .gap_2()
                            .w_auto()
                            .self_start()
                            .px_2()
                            .py_1()
                            .rounded(px(RADIUS_MD))
                            .border_1()
                            .bg(BACKGROUND())
                            .font_family(super::theme::MONO)
                            .tw_text_base()
                            .cursor_pointer()
                            .hover_colors(HoverColors::default().border(border(), border_hover()))
                            .child(spaced(&user_code))
                            .child(icon("copy", 14., MUTED_FG()))
                            .on_click(move |_, _, cx| cx.write_to_clipboard(ClipboardItem::new_string(copied.clone()))),
                        &stop("device-code"),
                    )),
            )
        })
        .when_some(code.filter(|_| l.needs_code), |b, field| {
            b.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_color(MUTED_FG())
                            .child(i18n::text("accounts-login-paste-code")),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(px(6.))
                            .child(div().flex_1().min_w_0().child(field))
                            .child(focusable(
                                primary_button(
                                    "send-code",
                                    i18n::text("accounts-send-code"),
                                    sending.then(|| {
                                        anim::spinner("send-code-spin", "loader-circle", 12., PRIMARY_FG())
                                            .over(layer)
                                            .into_any_element()
                                    }),
                                    can_send,
                                )
                                .when(can_send, |b| b.on_click(send(Operation::Code(l.login_id.clone())))),
                                &stop("send-code"),
                            )),
                    ),
            )
        })
        .when(!l.needs_code, |b| {
            b.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_color(MUTED_FG())
                    .child(anim::spinner("waiting-spin", "loader-circle", 12., MUTED_FG()).over(layer))
                    .child(i18n::text("accounts-login-waiting")),
            )
        })
        .when_some(error, |b, error| b.child(div().text_color(rgb(RED_400)).child(error)))
        .child(
            div().flex().justify_end().child(focusable(
                small_button(
                    "cancel-login",
                    i18n::text("accounts-cancel-login"),
                    Some(mark(
                        "x",
                        cancelling.then(|| (ElementId::from("cancel-login-spin"), layer)),
                        FOREGROUND(),
                    )),
                    online && !cancelling,
                )
                .when(online && !cancelling, |b| {
                    b.on_click(send(Operation::Cancel(l.login_id.clone())))
                }),
                &stop("cancel-login"),
            )),
        )
}

/// A device code as gasho-web spaces it (`tracking-[0.15em]`): its letters 0.15 of the font apart.
pub(in crate::ui) fn spaced(code: &str) -> AnyElement {
    let letters = code.chars().map(|c| div().mr(px(16. * 0.15)).child(c.to_string()));
    reading::left_to_right(div().flex().children(letters))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn machine(id: &str, accounts: &[&str], login: Option<&AccountLogin>) -> MachineInfo {
        serde_json::from_value(json!({
            "id": id, "name": id, "connected": true, "canManageAccounts": true,
            "accounts": { "codex": {
                "accounts": accounts.iter().map(|id| json!({
                    "id": id, "status": "available", "default": *id == "home",
                })).collect::<Vec<_>>(),
                "login": login.map(|l| json!({
                    "loginId": l.login_id, "url": l.url, "userCode": l.user_code,
                    "needsCode": l.needs_code, "error": l.error,
                })),
            }},
        }))
        .unwrap()
    }

    fn switch() -> Operation {
        Operation::Switch {
            account: "other".into(),
            name: "other@example.com".into(),
            provider: None,
        }
    }

    fn device_login() -> AccountLogin {
        serde_json::from_value(json!({
            "loginId": "dev", "url": "https://example.com/device", "userCode": "EXAMPLE",
            "needsCode": false,
        }))
        .unwrap()
    }

    #[test]
    fn command_result_is_for_one_server_and_request() {
        let machines = [machine("first", &["home"], None), machine("second", &["home"], None)];
        let mut accounts = Accounts {
            open: true,
            ..Default::default()
        };
        accounts.sync(&machines, false);
        accounts
            .machines
            .get_mut("first")
            .unwrap()
            .get_mut(CODEX)
            .unwrap()
            .pending = Some(("switch".into(), switch()));
        let denied = CommandResult {
            error: Some("アカウントが見つかりません。".into()),
            ..Default::default()
        };
        accounts.result(&machines, "second", "switch", &denied);
        accounts.result(&machines, "first", "another-request", &denied);
        assert!(accounts.machines["first"][CODEX].pending.is_some());

        accounts.result(&machines, "first", "switch", &denied);
        let row = accounts.machines.get_mut("first").unwrap().get_mut(CODEX).unwrap();
        assert!(row.pending.is_none());
        assert_eq!(row.notice, Some(Err("アカウントが見つかりません。".into())));

        row.pending = Some(("lost".into(), switch()));
        accounts.connection_lost();
        let row = accounts.machines.get_mut("first").unwrap().get_mut(CODEX).unwrap();
        assert!(row.pending.is_none());
        assert_eq!(row.notice, Some(Err(result_lost().into())));

        row.pending = Some(("retry".into(), switch()));
        accounts.result(
            &machines,
            "first",
            "retry",
            &CommandResult {
                ok: true,
                stopped_turns: Some(2),
                ..Default::default()
            },
        );
        assert_eq!(
            accounts.machines["first"][CODEX]
                .notice
                .as_ref()
                .unwrap()
                .as_ref()
                .unwrap(),
            "other@example.com に切り替えました。Codex のターンが 2 個止まりました。"
        );
        assert!(accounts.machines["second"][CODEX].notice.is_none());
    }

    #[test]
    fn switching_codex_stops_its_turns_only_where_its_accounts_share_one_app_server() {
        let mut server = machine("server", &["home", "other"], None);
        server.sessions = serde_json::from_value(json!([
            {"sessionId": "busy", "cwd": "/a", "agent": "codex", "status": "busy"},
            {"sessionId": "idle", "cwd": "/a", "agent": "codex", "status": "idle"},
            {"sessionId": "claude", "cwd": "/a", "status": "busy"},
        ]))
        .unwrap();
        assert_eq!(codex_turns(&server, CODEX), 1);
        assert_eq!(codex_turns(&server, CLAUDE), 0);
        server.can_pick_codex_account = true;
        assert_eq!(codex_turns(&server, CODEX), 0);
    }

    #[test]
    fn a_logout_refused_for_sessions_in_use_asks_again_to_force_it() {
        let mut row = AgentUi::default();
        let logout = |in_use: Vec<String>| Operation::Logout {
            account: "a1".into(),
            name: "a1@example.com".into(),
            in_use,
            api: false,
        };
        row.finish(
            logout(vec![]),
            &CommandResult {
                error: Some("使っているセッションがあります。".into()),
                in_use: vec!["s1".into()],
                ..Default::default()
            },
            2,
        );
        assert!(row.notice.is_none());
        let Some(Operation::Logout { account, in_use, .. }) = &row.confirm else {
            panic!("not asked again");
        };
        assert_eq!(
            (account.as_str(), in_use.as_slice()),
            ("a1", ["s1".to_owned()].as_slice())
        );

        row.confirm = None;
        row.finish(
            logout(vec!["s1".into()]),
            &CommandResult {
                ok: true,
                ..Default::default()
            },
            1,
        );
        assert!(row.confirm.is_none());
        assert_eq!(row.notice, Some(Ok("a1@example.com をログアウトしました。".into())));
    }

    #[test]
    fn device_login_reports_failure_and_completion_from_machine_updates() {
        let login = device_login();
        let mut row = AgentUi::default();
        row.finish(
            Operation::Start(1),
            &CommandResult {
                ok: true,
                login: Some(login.clone()),
                ..Default::default()
            },
            1,
        );
        row.sync(machine("server", &["home"], None).agent_accounts(CODEX));
        assert_eq!(row.login.as_ref().unwrap().info.user_code.as_deref(), Some("EXAMPLE"));

        let mut failed = login.clone();
        failed.error = Some("デバイスコードの有効期限が切れました。".into());
        row.sync(machine("server", &["home"], Some(&failed)).agent_accounts(CODEX));
        assert_eq!(row.login.as_ref().unwrap().info.error, failed.error);
        row.sync(machine("server", &["home"], None).agent_accounts(CODEX));
        assert!(row.login.is_none());
        // Gone without one more account, it says nothing, as gasho-web: its error was said while it was listed.
        assert_eq!(row.notice, None);

        row.sync(machine("server", &["home"], Some(&login)).agent_accounts(CODEX));
        row.sync(machine("server", &["home", "new"], None).agent_accounts(CODEX));
        assert!(row.login.is_none());
        assert_eq!(row.notice, Some(Ok("ログインしました。".into())));
    }

    #[test]
    fn successful_code_reply_hides_the_old_login_before_the_next_machine_update() {
        let mut login = device_login();
        login.user_code = None;
        login.needs_code = true;
        let reported = machine("server", &["home"], Some(&login));
        let mut row = AgentUi::default();
        row.sync(reported.agent_accounts(CODEX));
        row.finish(
            Operation::Code(login.login_id),
            &CommandResult {
                ok: true,
                ..Default::default()
            },
            1,
        );
        row.sync(reported.agent_accounts(CODEX));
        assert!(row.login.is_none());
        row.sync(machine("server", &["home", "new"], None).agent_accounts(CODEX));
        assert!(row.finished_login.is_none());
        assert_eq!(row.notice, Some(Ok("ログインしました。".into())));
    }

    // gasho-web's list goes with its popover: nothing it said or asked is kept closed, nor what is answered then.
    #[test]
    fn the_list_keeps_nothing_it_said_while_closed() {
        fn codex(accounts: &mut Accounts) -> &mut AgentUi {
            accounts.machines.get_mut("server").unwrap().get_mut(CODEX).unwrap()
        }
        let machines = [machine("server", &["home"], None)];
        let mut accounts = Accounts {
            open: true,
            ..Default::default()
        };
        accounts.sync(&machines, false);
        let denied = CommandResult {
            error: Some("できませんでした。".into()),
            ..Default::default()
        };
        codex(&mut accounts).pending = Some(("switch".into(), switch()));
        accounts.result(&machines, "server", "switch", &denied);
        codex(&mut accounts).code_error = Some("コードが違います。".into());
        codex(&mut accounts).confirm = Some(switch());
        assert_eq!(codex(&mut accounts).notice, Some(Err("できませんでした。".into())));

        accounts.close();
        let row = codex(&mut accounts);
        assert_eq!((&row.notice, &row.code_error), (&None, &None));
        assert!(row.confirm.is_none());

        row.pending = Some(("again".into(), switch()));
        accounts.result(&machines, "server", "again", &denied);
        assert_eq!(codex(&mut accounts).notice, None, "answered while closed");
        codex(&mut accounts).notice = Some(Ok("ログインしました。".into()));
        accounts.sync(&machines, false);
        assert_eq!(codex(&mut accounts).notice, None, "a login that ended while closed");
    }

    #[test]
    fn a_code_that_did_not_work_is_said_in_the_login_and_kept_in_its_field() {
        let mut login = device_login();
        login.user_code = None;
        login.needs_code = true;
        let mut row = AgentUi::default();
        row.sync(machine("server", &["home"], Some(&login)).agent_accounts(CODEX));
        row.finish(
            Operation::Code(login.login_id.clone()),
            &CommandResult {
                error: Some("コードが違います。".into()),
                ..Default::default()
            },
            1,
        );
        assert_eq!(row.code_error.as_deref(), Some("コードが違います。"));
        assert!(row.notice.is_none(), "said in the login's box, not under the accounts");
        assert!(row.login.is_some(), "the login goes on, to send the code again");

        row.finish(Operation::Code(login.login_id.clone()), &CommandResult::default(), 1);
        assert_eq!(row.code_error.as_deref(), Some("できませんでした。"));
    }

    #[test]
    fn a_cancelled_login_and_a_start_without_a_page_say_nothing() {
        let login = device_login();
        let mut row = AgentUi::default();
        row.sync(machine("server", &["home"], Some(&login)).agent_accounts(CODEX));
        let ok = CommandResult {
            ok: true,
            ..Default::default()
        };
        row.finish(Operation::Cancel(login.login_id.clone()), &ok, 1);
        assert!(row.login.is_none());
        assert_eq!(row.notice, None);
        let mut row = AgentUi::default();
        row.finish(Operation::Start(1), &ok, 1);
        assert_eq!(row.notice, None);
    }

    #[test]
    fn the_agents_listed_are_those_installed_or_with_accounts() {
        let mut server = machine("server", &["home"], None);
        assert_eq!(
            account_agents(&server),
            [CODEX],
            "Codex has accounts, Claude Code is not installed"
        );
        server.agents = serde_json::from_value(json!({"claude": {"status": "available"}})).unwrap();
        assert_eq!(account_agents(&server), [CLAUDE, CODEX]);
        server.accounts = None;
        assert_eq!(account_agents(&server), [CLAUDE]);
        server.agents.clear();
        assert!(account_agents(&server).is_empty());
    }

    #[test]
    fn plans_are_named_as_people_call_them() {
        assert_eq!(plan_label(Some("max")).as_deref(), Some("Max"));
        assert_eq!(plan_label(Some("pro")).as_deref(), Some("Pro"));
        // 4rtofl/Gasho.Epic#1122: gasho-daemon tells Claude's Ultra plan as "ultra".
        assert_eq!(plan_label(Some("ultra")).as_deref(), Some("Ultra"));
        assert_eq!(plan_label(Some("ENTERPRISE")).as_deref(), Some("Enterprise"));
        assert_eq!(plan_label(Some("something")).as_deref(), Some("something"));
        assert_eq!(plan_label(Some("")), None);
        assert_eq!(plan_label(None), None);
    }

    #[test]
    fn logging_out_and_cancelling_wait_30_seconds_and_switching_75() {
        let logout = Operation::Logout {
            account: "a".into(),
            name: "a".into(),
            in_use: vec![],
            api: false,
        };
        assert_eq!(logout.timeout(), Duration::from_secs(30));
        assert_eq!(Operation::Cancel("l".into()).timeout(), Duration::from_secs(30));
        assert_eq!(switch().timeout(), Duration::from_secs(75));
        assert_eq!(Operation::Start(0).timeout(), Duration::from_secs(25));
        assert_eq!(Operation::Code("l".into()).timeout(), Duration::from_secs(45));
    }

    #[test]
    fn the_usage_of_the_accounts_is_read_and_again_as_they_change() {
        let mut server = machine("server", &["home", "other"], None);
        server.can_read_account_usage = true;
        let mut machines = Machines::default();
        machines.list = vec![server.clone()].into();
        let mut accounts = Accounts {
            open: true,
            ..Default::default()
        };
        assert!(accounts.usage_to_read(&machines));
        assert!(
            !accounts.usage_to_read(&machines),
            "the same accounts are not asked for again"
        );
        server.accounts.as_mut().unwrap().codex.as_mut().unwrap().accounts.pop();
        machines.list = vec![server].into();
        assert!(accounts.usage_to_read(&machines), "one went");
        accounts.connection_lost();
        assert!(accounts.usage_to_read(&machines), "connected again");
        accounts.open = false;
        assert!(!accounts.usage_to_read(&machines));
        // On their screen, as beside the button.
        accounts.page = true;
        assert!(accounts.usage_to_read(&machines));
    }

    // gasho-web's `usageTargets` (4rtofl/Gasho.Epic#1053): Antigravity's accounts too, of a gasho-daemon that reads
    // them, in the one list of Gasho Canary (unified-accounts), which has their rows.
    #[test]
    fn the_usage_of_antigravity_s_accounts_is_read_in_gasho_canary_only() {
        let server: MachineInfo = serde_json::from_value(json!({
            "id": "server", "name": "server", "connected": true, "canReadAccountUsage": true,
            "canReadAntigravityUsage": true,
            "accounts": {"antigravity": {"accounts": [{"id": "home", "status": "available", "default": true}]}},
        }))
        .unwrap();
        let mut machines = Machines::default();
        machines.list = vec![server].into();
        if cfg!(feature = "canary") {
            assert_eq!(
                usage_targets(&machines),
                [("server".to_owned(), ANTIGRAVITY, "home".to_owned())]
            );
        } else {
            assert!(usage_targets(&machines).is_empty());
        }
    }

    // Shown nowhere, what the list said and asked goes; closed beside the button while its screen is shown, it stays.
    #[test]
    fn what_the_list_said_goes_once_it_is_shown_nowhere() {
        let machines = [machine("server", &["home"], None)];
        let mut accounts = Accounts {
            page: true,
            ..Default::default()
        };
        accounts.sync(&machines, false);
        let said = |accounts: &mut Accounts| {
            let row = accounts.machines.get_mut("server").unwrap().get_mut(CODEX).unwrap();
            row.notice = Some(Ok("切り替えました。".into()));
        };
        let kept = |accounts: &Accounts| accounts.machines["server"][CODEX].notice.is_some();
        said(&mut accounts);
        accounts.close();
        assert!(kept(&accounts), "its screen is shown");
        accounts.page = false;
        accounts.leave();
        assert!(!kept(&accounts));
    }

    /// A working server that does not keep accounts and whose Claude Code is not logged in, 300 across.
    struct StateOnly;

    impl Render for StateOnly {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let machine: MachineInfo = serde_json::from_value(json!({
                "id": "m1", "name": "m1", "connected": true, "agents": { "claude": { "status": "loginRequired" } },
            }))
            .unwrap();
            div().w(px(300.)).child(render_state_only(&machine, CLAUDE))
        }
    }

    // gasho-web's `AgentStateOnly`: its `CommandLine` 6px under the sentence that asks to log in (its own `mt-1.5`).
    #[test]
    fn the_command_to_log_in_is_6px_under_its_sentence() {
        let mut app = gpui::TestAppContext::single();
        let (_, cx) = app.add_window_view(|_, _| StateOnly);
        let [hint, command] = ["login-hint", "login-command"]
            .map(|name| cx.debug_bounds(name).unwrap_or_else(|| panic!("{name} is drawn")));
        assert_eq!(command.top() - hint.bottom(), px(6.));
    }
}

#[cfg(all(test, target_os = "linux"))]
mod window_tests {
    use std::time::Duration;

    use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, point, size};
    use serde_json::json;

    use super::super::parts::window_for_test;
    use super::super::test_hub::ws_hub;
    use super::super::tests::{connect_for_test, root_for_test};
    use super::*;

    pub(super) fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
        for _ in 0..2 {
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
        }
    }

    /// The accounts' screen in a window `width` wide, with two accounts of Claude Code on m1: home, the default, and c2.
    pub(super) fn accounts_window(app: &mut TestAppContext, width: f32) -> (Entity<Root>, &mut VisualTestContext) {
        let (root, cx) = window_for_test(app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            root.go(super::super::Route::Accounts, cx);
            if let Screen::Connected(live) = &mut root.screen {
                live.machines.list = vec![
                    serde_json::from_value(json!({
                        "id": "m1", "name": "box", "connected": true, "canManageAccounts": true,
                        "canReadAccountUsage": true, "canSetAccountCvp": true,
                        "accounts": {"claude": {"accounts": [
                            {"id": "home", "status": "available", "email": "you@example.com", "default": true},
                            {"id": "c2", "status": "available", "email": "work@example.com", "default": false,
                             "cvp": true},
                        ]}},
                    }))
                    .expect("a machine"),
                ]
                .into();
                let list = live.machines.list.clone();
                root.change_accounts(cx, |accounts| accounts.sync(&list, false));
            }
            root
        });
        cx.simulate_resize(size(px(width), px(900.)));
        redraw(&root, cx);
        (root, cx)
    }

    // gasho-web's `AccountUsage`: its line is cut where the list is too narrow, and its `title` tells all of it, in lines
    // no wider than the window.
    #[test]
    fn an_account_s_usage_is_told_in_full_under_the_pointer() {
        let mut app = TestAppContext::single();
        let (root, cx) = accounts_window(&mut app, 420.);
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("connected")
            };
            let failed = gasho_gpui::state::MachineUsage {
                error: Some("使用量を読めませんでした。".repeat(8)),
                ..Default::default()
            };
            let account = ("m1".into(), CLAUDE.into(), Some("c2".into()));
            live.machines.account_usage.insert(account, failed);
        });
        redraw(&root, cx);
        let line = cx
            .debug_bounds("account-usage-0")
            .expect("why it was not read is drawn");
        cx.simulate_mouse_move(line.center(), None, Modifiers::none());
        cx.executor().advance_clock(Duration::from_millis(600));
        cx.run_until_parked();
        let tip = cx.debug_bounds("tooltip").expect("it is told in full");
        assert!(
            tip.left() >= px(0.) && tip.right() <= px(420.),
            "in the window: {tip:?}"
        );
        assert!(tip.size.height > px(24.), "in more than one line: {tip:?}");
        cx.simulate_mouse_move(point(px(1.), px(1.)), None, Modifiers::none());
        cx.run_until_parked();
        assert!(cx.debug_bounds("tooltip").is_none(), "gone once the pointer leaves");
    }

    // 4rtofl/Gasho.Epic#1907: the list beside the button scrolls down to the foot of its panel.
    #[test]
    fn the_thumb_of_the_list_beside_the_button_stays_inside_its_panel_s_round_corner() {
        use super::super::parts::painted_boxes;
        use super::super::scrollbar::out_at_ends;

        let mut app = TestAppContext::single();
        let (root, cx) = accounts_window(&mut app, 1280.);
        root.update(cx, |root, cx| root.go(super::super::Route::Home, cx));
        redraw(&root, cx);
        root.update(cx, |root, cx| root.toggle_accounts(cx));
        cx.simulate_resize(size(px(1280.), px(140.)));
        redraw(&root, cx);
        let boxes = painted_boxes(cx);
        // `w-96`, 12px from the window's top and foot.
        let panel = (boxes.iter())
            .find(|b| b.sides == [true; 4] && b.bounds.size == size(px(384.), px(116.)))
            .unwrap_or_else(|| panic!("the panel is not among {boxes:?}"))
            .bounds;
        let out = out_at_ends(cx, "account-list", panel, RADIUS_XL);
        assert!(out.iter().all(|out| *out < 0.01), "{out:?}px out of {panel:?}");
    }

    // 4rtofl/Gasho.Epic#1442: gasho-daemon tells itself whether an account is in the Cyber Verification Program, so the
    // 「…」 of Claude Code's accounts does not switch it, even where an older gasho-daemon says `canSetAccountCvp`. What is
    // left stands apart by one line alone (`my-1 h-px`), and by none where it is alone.
    #[test]
    fn an_account_s_menu_does_not_switch_the_cvp() {
        use super::super::dialogs::{Menu, MenuAction, menu_actions};

        let mut app = TestAppContext::single();
        let (root, cx) = accounts_window(&mut app, 1280.);
        let mut open = |account: &str| {
            let menu = Menu::Account {
                machine: "m1".into(),
                agent: CLAUDE,
                account: account.into(),
            };
            let actions = root.update(cx, |root, cx| {
                let Screen::Connected(live) = &root.screen else {
                    unreachable!("connected")
                };
                let actions = menu_actions(live, &menu);
                root.open_menu(menu, point(px(400.), px(200.)), cx);
                actions
            });
            redraw(&root, cx);
            let bounds =
                ["menu-account-default", "menu-account-cvp", "menu-account-logout"].map(|n| cx.debug_bounds(n));
            (actions, bounds)
        };

        let (actions, [default, cvp, logout]) = open("c2");
        assert!(
            matches!(
                actions[..],
                [
                    Some(MenuAction::AccountDefault { .. }),
                    Some(MenuAction::AccountLogout { .. })
                ]
            ),
            "{} items",
            actions.len()
        );
        assert!(cvp.is_none(), "no 「CVP が有効」");
        let default = default.expect("made the default from there");
        let logout = logout.expect("logged out from there");
        assert_eq!(logout.top() - default.bottom(), px(9.), "one line between them");

        let (actions, [default, cvp, logout]) = open("home");
        assert!(
            matches!(actions[..], [Some(MenuAction::AccountLogout { .. })]),
            "{} items",
            actions.len()
        );
        assert!(default.is_none() && cvp.is_none(), "the default is logged out alone");
        assert!(logout.is_some());
    }

    // As the list opens, the usage of Antigravity's accounts is asked for only where the list has their rows: the one
    // list of Gasho Canary (unified-accounts).
    #[test]
    fn the_list_asks_for_the_usage_of_the_accounts_it_shows() {
        let (url, next) = ws_hub(&["usage.get"]);
        let mut app = TestAppContext::single();
        let (root, cx) = window_for_test(&mut app, |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            let home = json!({"accounts": [{"id": "home", "status": "available", "default": true}]});
            live.machines.list = ["m1", "m2"]
                .map(|id| {
                    serde_json::from_value(json!({
                        "id": id, "name": id, "connected": true, "canReadAccountUsage": true,
                        "canReadAntigravityUsage": true, "accounts": {"claude": home, "antigravity": home},
                    }))
                    .expect("a machine")
                })
                .to_vec()
                .into();
            root
        });
        root.update(cx, |root, cx| {
            connect_for_test(root, &url, cx);
            root.toggle_accounts(cx);
        });
        let asked: &[(&str, &str)] = if cfg!(feature = "canary") {
            &[("m1", CLAUDE), ("m1", ANTIGRAVITY), ("m2", CLAUDE), ("m2", ANTIGRAVITY)]
        } else {
            &[("m1", CLAUDE), ("m2", CLAUDE)]
        };
        for (machine, agent) in asked {
            let message = next();
            assert_eq!(
                (&message["machine"], &message["agent"]),
                (&json!(machine), &json!(agent))
            );
        }
    }

    // The parent's 2: gasho-web's `AccountsView` is `p-4 md:p-6`, 16px in from its page in a window narrower than
    // 768px and 24px from there, by the window's width.
    #[test]
    fn the_screen_is_16px_in_below_768px_and_24px_from_there() {
        for (width, padding) in [(720., 16.), (767., 16.), (768., 24.), (1280., 24.)] {
            let mut app = TestAppContext::single();
            let (root, cx) = window_for_test(&mut app, |cx| {
                let mut root = root_for_test("m1", "s1", cx);
                root.go(super::super::Route::Accounts, cx);
                root
            });
            cx.simulate_resize(size(px(width), px(900.)));
            for _ in 0..2 {
                root.update(cx, |_, cx| cx.notify());
                cx.run_until_parked();
            }
            let page = cx.debug_bounds("accounts-page").expect("the screen is drawn");
            let title = cx.debug_bounds("accounts-title").expect("its title is drawn");
            let padding = px(padding);
            assert_eq!(
                (
                    title.left() - page.left(),
                    title.top() - page.top(),
                    page.right() - title.right()
                ),
                (padding, padding, padding),
                "{width}"
            );
        }
    }
}
