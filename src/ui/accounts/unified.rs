// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The accounts as one list for each working server, with the trial feature unified-accounts (4rtofl/Gasho.Epic#777), as
//! gasho-web's `components/unified-accounts.tsx` draws them: a row for each account of Claude Code, Codex and
//! Antigravity and each API connection, by kind and the default first, with its kind's mark, plan and usage; "home" is
//! one of them, by its address, and is not listed while it is not logged in. What can be done to a row is in its
//! 「…」 ([`super::super::dialogs::Menu::Account`]): made its kind's default, logged out (an API connection: removed).
//! The 「＋」 by the working server's name adds one ([`super::super::dialogs::Menu::AccountAdd`]): the kind picked opens
//! its dialog ([`super::super::dialogs::account_add`]).

use super::super::theme::{AMBER, AMBER_400, EMERALD_TEXT, HIGHLIGHT, RED_400, SURFACE_HOVER, alpha, rgb};
use super::*;
use gpui::{Bounds, Pixels};
use std::cell::RefCell;
use std::rc::Rc;

/// The agents whose accounts the one list has.
pub(in crate::ui) const AGENTS: [&str; 3] = [CLAUDE, CODEX, ANTIGRAVITY];

/// A kind of account in the one list: an agent's, or an API connection (Claude Code's).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::ui) enum Provider {
    Claude,
    Codex,
    Antigravity,
    Api,
}

impl Provider {
    /// The kinds, in the order the list and the 「＋」's menu show them.
    pub(in crate::ui) const ALL: [Self; 4] = [Self::Claude, Self::Codex, Self::Antigravity, Self::Api];

    pub(in crate::ui) fn name(self) -> Cow<'static, str> {
        match self {
            Self::Claude => "Claude Code".into(),
            Self::Codex => "Codex".into(),
            Self::Antigravity => "Antigravity".into(),
            Self::Api => i18n::text("accounts-api"),
        }
    }

    /// How an account of the kind is added, in a word, under its name in the 「＋」's menu.
    pub(in crate::ui) fn how(self) -> Cow<'static, str> {
        i18n::text(match self {
            Self::Claude => "accounts-how-claude",
            Self::Codex => "accounts-how-codex",
            Self::Antigravity => "accounts-how-antigravity",
            Self::Api => "accounts-how-api",
        })
    }

    /// The agent whose accounts the kind is among: an API connection is one of Claude Code's.
    pub(in crate::ui) fn agent(self) -> &'static str {
        match self {
            Self::Claude | Self::Api => CLAUDE,
            Self::Codex => CODEX,
            Self::Antigravity => ANTIGRAVITY,
        }
    }

    fn of(agent: &str, account: &AgentAccount) -> Self {
        Self::of_agent(agent, account.api.is_some())
    }

    /// The kind of an account of `agent`, an API connection when `api`.
    fn of_agent(agent: &str, api: bool) -> Self {
        match agent {
            _ if api => Self::Api,
            CODEX => Self::Codex,
            ANTIGRAVITY => Self::Antigravity,
            _ => Self::Claude,
        }
    }
}

/// An account in the one list: of which agent and kind.
pub(in crate::ui) struct Listed<'a> {
    pub agent: &'static str,
    pub provider: Provider,
    pub account: &'a AgentAccount,
}

/// A working server's accounts as the one list shows them: by kind (Claude Code, Codex, Antigravity, API 接続), the
/// default first in each. "home" is listed as any other, and not while it is not logged in (gasho-web's
/// `unifiedAccounts`).
pub(in crate::ui) fn listed(m: &MachineInfo) -> Vec<Listed<'_>> {
    let mut all: Vec<Listed<'_>> = AGENTS
        .into_iter()
        .flat_map(|agent| {
            m.agent_accounts(agent)
                .into_iter()
                .flat_map(|a| &a.accounts)
                .filter(|a| !(a.id == "home" && a.status == "loginRequired"))
                .map(move |account| Listed {
                    agent,
                    provider: Provider::of(agent, account),
                    account,
                })
        })
        .collect();
    all.sort_by_key(|l| {
        (
            Provider::ALL.iter().position(|p| *p == l.provider),
            !l.account.is_default,
        )
    });
    all
}

/// Whether a working server's gasho-daemon adds accounts of the kind from Gasho, as its capabilities say (gasho-web's
/// `addsProvider`).
pub(in crate::ui) fn adds(m: &MachineInfo, provider: Provider) -> bool {
    match provider {
        Provider::Claude | Provider::Codex => m.can_manage_accounts,
        Provider::Antigravity => m.can_manage_antigravity_accounts,
        Provider::Api => m.can_add_api_account,
    }
}

/// [`super::needs_login`] with unified-accounts: an account listed that is not logged in, on a connected working server
/// ("home" is not listed while it is not). A gasho-daemon that does not keep accounts: one of its agents not logged in
/// (gasho-web's `needsLoginUnified`).
pub(super) fn needs_login(machines: &[MachineInfo]) -> bool {
    machines.iter().any(|m| {
        m.connected
            && if m.can_manage_accounts {
                listed(m).iter().any(|l| l.account.status == "loginRequired")
            } else {
                account_agents(m)
                    .into_iter()
                    .any(|agent| m.agents.get(agent).is_some_and(|a| a.status == "loginRequired"))
            }
    })
}

/// The kind's mark, `size` px square: its agent's, or a plug for an API connection (`size-3.5` in a `size-4`).
pub(in crate::ui) fn provider_mark(provider: Provider, size: f32) -> Div {
    match provider {
        Provider::Api => div()
            .flex_none()
            .size(px(size))
            .flex()
            .items_center()
            .justify_center()
            .child(icon("plug", size * 14. / 16., MUTED_FG())),
        _ => super::super::session_tabs::mark_of(provider.agent(), size).unwrap_or_else(div),
    }
}

/// Where the 「＋」s and the 「…」s were laid out, by [`trigger_key`]: their menus open under them.
pub(in crate::ui) type Triggers = Rc<RefCell<HashMap<String, Bounds<Pixels>>>>;

/// What a 「＋」 (no account) or a row's 「…」 is known by among the [`Triggers`].
pub(in crate::ui) fn trigger_key(machine: &str, row: Option<(&str, &str)>) -> String {
    match row {
        Some((agent, account)) => format!("row/{machine}/{agent}/{account}"),
        None => format!("add/{machine}"),
    }
}

/// `el`, its bounds kept in `triggers` under `key` as it is laid out.
fn laid_out(el: impl IntoElement, triggers: &Triggers, key: String) -> Div {
    let triggers = triggers.clone();
    div().flex_none().child(el).on_children_prepainted(move |bounds, _, _| {
        if let Some(bounds) = bounds.first() {
            triggers.borrow_mut().insert(key.clone(), *bounds);
        }
    })
}

/// A working server's section of the one list: its name and its 「＋」, its rows, what is asked before something is
/// done, and what was done or went wrong.
pub(super) fn render_machine(
    live: &Live,
    accounts: &Accounts,
    m: &MachineInfo,
    online: bool,
    layer: &Slots,
    cx: &Context<Root>,
) -> AnyElement {
    let manages = m.can_manage_accounts;
    let rows = accounts.machines.get(&m.id);
    let offline = !m.connected || !online;
    // One thing at a time: the rest waits (gasho-web's `busy`).
    let pending = rows.and_then(|rows| {
        rows.iter()
            .find_map(|(&agent, row)| row.pending.as_ref().map(|(_, op)| (agent, op)))
    });
    let disabled = offline || pending.is_some();
    let busy_row = pending.and_then(|(agent, op)| match op {
        Operation::Logout { account, .. } | Operation::Switch { account, .. } | Operation::Cvp { account, .. } => {
            Some((agent, account.as_str()))
        }
        _ => None,
    });
    let triggers = &accounts.triggers;
    let list = listed(m);
    let usage = m.can_read_account_usage;
    let agy_usage = m.can_read_antigravity_usage;
    let machine_id = m.id.clone();
    let add = manages.then(|| {
        let enabled = !offline;
        let key = trigger_key(&m.id, None);
        let machine = m.id.clone();
        let focus = accounts.stops.get(format!("{}/add", m.id), cx);
        laid_out(
            focusable(
                small_button(
                    "account-add",
                    "",
                    Some(icon("plus", 14., FOREGROUND()).into_any_element()),
                    enabled,
                )
                .debug_selector(|| "account-add".into())
                .w_7()
                .px_0()
                .gap_0()
                .justify_center()
                .tooltip(super::super::tooltip::text(i18n::text("accounts-add")))
                .when(enabled, |b| {
                    b.on_click(cx.listener(move |this, _, _, cx| {
                        this.open_account_menu(
                            super::super::dialogs::Menu::AccountAdd {
                                machine: machine.clone(),
                            },
                            &key,
                            6.,
                            cx,
                        )
                    }))
                }),
                &focus,
            ),
            triggers,
            trigger_key(&m.id, None),
        )
    });
    let body = if !manages {
        state_only(m).into_any_element()
    } else if list.is_empty() {
        div()
            .mt_1()
            .tw_text_xs()
            .text_color(MUTED_FG())
            .child(i18n::text("accounts-none-add"))
            .into_any_element()
    } else {
        div()
            .mt_2()
            .flex()
            .flex_col()
            .gap_1()
            .children(list.iter().map(|l| {
                let usage = (if l.agent == ANTIGRAVITY { agy_usage } else { usage }
                    && l.provider != Provider::Api
                    && l.account.status == "available")
                    .then(|| usage_note(live.machines.usage_of(&m.id, l.agent, Some(&l.account.id)), l.agent))
                    .flatten();
                let busy = busy_row == Some((l.agent, l.account.id.as_str()));
                render_row(m, l, usage, disabled, busy, triggers, &accounts.stops, layer, cx)
            }))
            .into_any_element()
    };
    let asking = rows.and_then(|rows| {
        AGENTS.into_iter().find_map(|agent| {
            rows.get(agent)
                .and_then(|row| row.confirm.as_ref())
                .map(|op| (agent, op))
        })
    });
    let notices: Vec<_> = rows
        .into_iter()
        .flat_map(|rows| AGENTS.into_iter().filter_map(|agent| rows.get(agent)?.notice.clone()))
        .collect();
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
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .items_center()
                        .gap_2()
                        .font_weight(FontWeight::MEDIUM)
                        .child(div().min_w_0().truncate().child(m.name.clone()))
                        .when(!m.connected, |b| b.child(offline_pill())),
                )
                .children(add),
        )
        .child(body)
        .when_some(asking, |b, (agent, op)| {
            b.child(render_asking(m, &machine_id, agent, op, &accounts.stops, cx))
        })
        .children(notices.into_iter().map(|notice| {
            let (text, color) = match notice {
                Ok(text) => (text, EMERALD_TEXT),
                Err(text) => (text, RED_400),
            };
            div().mt(px(6.)).tw_text_xs().text_color(rgb(color)).child(text)
        }))
        .into_any_element()
}

/// 「オフライン」 by a working server's name (`rounded-full bg-surface-raised px-1.5 py-0.5 text-[10px]`).
fn offline_pill() -> Div {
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
        .child(i18n::text("common-offline"))
}

/// A gasho-daemon that does not keep accounts: whether its agents are logged in, and what to run to log in.
fn state_only(m: &MachineInfo) -> Div {
    let agents = account_agents(m);
    if agents.is_empty() {
        return div()
            .mt_1()
            .tw_text_xs()
            .text_color(MUTED_FG())
            .child(i18n::text(if m.agents.is_empty() {
                "accounts-agents-untold"
            } else {
                "accounts-no-agents"
            }));
    }
    div()
        .mt_2()
        .flex()
        .flex_col()
        .gap_3()
        .children(agents.into_iter().map(|agent| render_state_only(m, agent)))
        .child(small_note(i18n::text("accounts-daemon-too-old")))
}

/// What a row says under the account's name: its kind, its plan (an API connection: its model), 「CVP」 for one of
/// Claude Code set as in the Cyber Verification Program, and how it is unless it can be used (a logged-in account shows
/// its plan alone: 「使えます」 tells nothing here).
fn about(l: &Listed<'_>) -> String {
    let a = l.account;
    i18n::in_a_row(
        [
            Some(l.provider.name().into_owned()),
            if l.provider == Provider::Api {
                a.api.as_ref().map(|api| api.model.clone())
            } else {
                plan_label(a.plan.as_deref())
            },
            (gasho_gpui::trial::CVP_MODEL_LABEL && l.provider == Provider::Claude && a.cvp == Some(true))
                .then(|| "CVP".to_owned()),
            (a.status != "available").then(|| status_label(&a.status).into_owned()),
        ]
        .into_iter()
        .flatten(),
    )
}

/// A row: the kind's mark, the account's name and 「既定」, its kind and plan (an API connection: its model), its
/// usage, 「ログイン」 for one no longer logged in, and its 「…」.
#[allow(clippy::too_many_arguments)]
fn render_row(
    m: &MachineInfo,
    l: &Listed<'_>,
    usage: Option<Div>,
    disabled: bool,
    busy: bool,
    triggers: &Triggers,
    stops: &Stops,
    layer: &Slots,
    cx: &Context<Root>,
) -> AnyElement {
    let a = l.account;
    let stop = |control: &str| stops.get(format!("{}/{}/{}/{control}", m.id, l.agent, a.id), cx);
    let name = account_name(a).into_owned();
    let logged_out = a.status == "loginRequired";
    let sub = about(l);
    let id = SharedString::from(format!("{}/{}", l.agent, a.id));
    let login = (logged_out && adds(m, l.provider)).then(|| {
        let machine = m.id.clone();
        let provider = l.provider;
        // Not the whole list: 「＋」 and 「…」 keep the ring a key left them as their menu closes, as Radix's do.
        focusable(
            watch_pointer(primary_button(
                "row-login",
                i18n::text("accounts-log-in"),
                Some(icon("log-in", 12., PRIMARY_FG()).into_any_element()),
                !disabled,
            ))
            .when(!disabled, |b| {
                b.on_click(
                    cx.listener(move |this, _, window, cx| this.open_account_add(&machine, provider, window, cx)),
                )
            }),
            &stop("login"),
        )
    });
    let key = trigger_key(&m.id, Some((l.agent, &a.id)));
    let menu = {
        let machine = m.id.clone();
        let agent = l.agent;
        let account = a.id.clone();
        let opens = key.clone();
        let enabled = !disabled;
        let glyph = if busy {
            anim::spinner("row-menu-spin", "loader-circle", 16., MUTED_FG())
                .over(layer)
                .into_any_element()
        } else {
            icon("ellipsis", 16., MUTED_FG()).into_any_element()
        };
        let focus = stop("menu");
        laid_out(
            focusable(
                div()
                    .id("row-menu")
                    .size_7()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(RADIUS_MD))
                    .child(glyph)
                    .when(!enabled, |b| b.opacity(0.5))
                    .hover_colors(HoverColors::default().bg(
                        alpha(SURFACE_HOVER(), 0),
                        if enabled {
                            SURFACE_HOVER()
                        } else {
                            alpha(SURFACE_HOVER(), 0)
                        },
                    ))
                    .when(enabled, |b| {
                        b.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| {
                            this.open_account_menu(
                                super::super::dialogs::Menu::Account {
                                    machine: machine.clone(),
                                    agent,
                                    account: account.clone(),
                                },
                                &opens,
                                4.,
                                cx,
                            )
                        }))
                    }),
                &focus,
            ),
            triggers,
            key,
        )
        .self_start()
    };
    div()
        .id(id)
        .flex()
        .items_center()
        .gap(px(10.))
        .px(px(6.))
        .py_1()
        .rounded(px(RADIUS_LG))
        .hover_colors(HoverColors::default().bg(alpha(HIGHLIGHT(), 0), HIGHLIGHT()))
        .child(provider_mark(l.provider, 16.).mt(px(3.)).self_start())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(div().min_w_0().truncate().child(name))
                        .when(a.is_default && l.provider != Provider::Api, |b| {
                            b.child(default_badge())
                        }),
                )
                .child(
                    // On more lines where the language says the state at length, beside the button to log in.
                    small_note(sub)
                        .line_clamp(3)
                        .text_ellipsis()
                        .when(logged_out, |b| b.text_color(rgb(AMBER_400))),
                )
                .children(usage),
        )
        .children(login)
        .child(menu)
        .into_any_element()
}

/// What is asked before it is done, in amber under the rows: a logout (an API connection's removal), the sessions that
/// still use it, or the turns of Codex that switching its default stops.
fn render_asking(
    m: &MachineInfo,
    machine: &str,
    agent: &'static str,
    op: &Operation,
    stops: &Stops,
    cx: &Context<Root>,
) -> Div {
    let stop = |control: &str| stops.get(format!("{machine}/{agent}/{control}"), cx);
    let (text, label, sessions) = match op {
        Operation::Switch { .. } => (ask_switch(codex_turns(m, agent)), "accounts-switch-now", vec![]),
        Operation::Logout { name, in_use, api, .. } => {
            let provider = Provider::of_agent(agent, *api);
            let name = ("name", name.as_str().into());
            let text = match (in_use.is_empty(), *api) {
                (true, true) => i18n::text_with("accounts-ask-remove-api", [name]),
                (true, false) => {
                    i18n::text_with("accounts-ask-log-out-of", [("provider", provider.name().into()), name])
                }
                (false, true) => i18n::text_with("accounts-ask-remove-api-in-use", [name]),
                (false, false) => i18n::text_with("accounts-ask-log-out-in-use", [name]),
            };
            let sessions = in_use
                .iter()
                .map(|id| {
                    m.sessions
                        .iter()
                        .find(|s| s.session_id == *id)
                        .map_or_else(|| id.clone(), display_name)
                })
                .collect();
            let label = if *api {
                "accounts-remove-now"
            } else {
                "accounts-log-out-now"
            };
            (text, label, sessions)
        }
        _ => unreachable!("only logouts and switches are asked"),
    };
    let dismiss = machine.to_owned();
    let confirm = machine.to_owned();
    let operation = op.clone();
    // `rounded-lg border border-amber-500/40 bg-amber-500/10 p-2 text-xs`.
    watch_pointer(div())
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
                        .on_click(cx.listener(move |this, _, _, cx| this.dismiss_account(&dismiss, agent, cx))),
                    &stop("dismiss"),
                ))
                .child(focusable(
                    primary_button("confirm", i18n::text(label), None, true).on_click(
                        cx.listener(move |this, _, _, cx| this.send_account(&confirm, agent, operation.clone(), cx)),
                    ),
                    &stop("confirm"),
                )),
        )
}

#[cfg(test)]
fn dummy() -> AgentAccount {
    AgentAccount {
        id: String::new(),
        status: String::new(),
        email: None,
        plan: None,
        is_default: false,
        api: None,
        model_catalog: None,
        cvp: None,
    }
}

impl Root {
    /// Opens a 「＋」's or a row's menu under it, its right edge at the trigger's (`align="end"`), `offset` px below.
    pub(in crate::ui) fn open_account_menu(
        &mut self,
        menu: super::super::dialogs::Menu,
        key: &str,
        offset: f32,
        cx: &mut Context<Self>,
    ) {
        let Some(bounds) = self.accounts_page(cx).triggers.borrow().get(key).copied() else {
            return;
        };
        self.open_menu_anchored(
            menu,
            gpui::point(bounds.right(), bounds.bottom() + px(offset)),
            gpui::Anchor::TopRight,
            cx,
        );
    }

    /// 「<kind> の既定にする」: switching Codex stops its turns under way, which is asked first.
    pub(in crate::ui) fn account_default(
        &mut self,
        machine: &str,
        agent: &'static str,
        account: &str,
        cx: &mut Context<Self>,
    ) {
        let Some((m, a)) = self.listed_account(machine, agent, account) else {
            return;
        };
        let turns = codex_turns(m, agent);
        let operation = Operation::Switch {
            account: a.id.clone(),
            name: account_name(a).into_owned(),
            provider: Some(Provider::of(agent, a)),
        };
        if turns > 0 {
            self.confirm_account(machine, agent, operation, cx);
        } else {
            self.send_account(machine, agent, operation, cx);
        }
    }

    /// 「CVP が有効」: sent at once, `enabled` what it becomes.
    pub(in crate::ui) fn account_cvp(
        &mut self,
        machine: &str,
        agent: &'static str,
        account: &str,
        enabled: bool,
        cx: &mut Context<Self>,
    ) {
        let Some((_, a)) = self.listed_account(machine, agent, account) else {
            return;
        };
        let operation = Operation::Cvp {
            account: a.id.clone(),
            name: account_name(a).into_owned(),
            enabled,
        };
        self.send_account(machine, agent, operation, cx);
    }

    /// 「ログアウト…」, 「消す…」: asked first.
    pub(in crate::ui) fn account_logout(
        &mut self,
        machine: &str,
        agent: &'static str,
        account: &str,
        cx: &mut Context<Self>,
    ) {
        let Some((_, a)) = self.listed_account(machine, agent, account) else {
            return;
        };
        let operation = Operation::Logout {
            account: a.id.clone(),
            name: account_name(a).into_owned(),
            in_use: vec![],
            api: a.api.is_some(),
        };
        self.confirm_account(machine, agent, operation, cx);
    }

    fn listed_account(&self, machine: &str, agent: &str, account: &str) -> Option<(&MachineInfo, &AgentAccount)> {
        let Screen::Connected(live) = &self.screen else {
            return None;
        };
        let m = live.machines.list.iter().find(|m| m.id == machine)?;
        let a = m.agent_accounts(agent)?.accounts.iter().find(|a| a.id == account)?;
        Some((m, a))
    }

    /// What the dialog added, said under the working server's rows: what was said there before goes.
    pub(in crate::ui) fn account_added(
        &mut self,
        machine: &str,
        agent: &'static str,
        name: &str,
        cx: &mut Context<Self>,
    ) {
        self.change_accounts(cx, |accounts| {
            let rows = accounts.machines.entry(machine.to_owned()).or_default();
            for row in rows.values_mut() {
                row.notice = None;
            }
            rows.entry(agent).or_default().notice =
                Some(Ok(i18n::text_with("accounts-added", [("name", name.into())])));
        });
        self.accounts_changed(cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn server(accounts: serde_json::Value) -> MachineInfo {
        serde_json::from_value(json!({
            "id": "m1", "name": "box", "connected": true, "canManageAccounts": true, "accounts": accounts,
        }))
        .unwrap()
    }

    #[test]
    fn the_list_is_by_kind_the_default_first_without_home_logged_out() {
        let m = server(json!({
            "claude": {"accounts": [
                {"id": "q1", "status": "available", "default": false, "api": {"name": "Qwen", "model": "qwen3"}},
                {"id": "c2", "status": "available", "email": "work@example.com", "default": false},
                {"id": "home", "status": "available", "email": "you@example.com", "default": true},
            ]},
            "codex": {"accounts": [{"id": "home", "status": "loginRequired", "default": true}]},
            "antigravity": {"accounts": [
                {"id": "g2", "status": "loginRequired", "email": "old@gmail.com", "default": false},
                {"id": "home", "status": "available", "email": "you@gmail.com", "default": true},
            ]},
        }));
        let rows: Vec<_> = listed(&m).iter().map(|l| (l.provider, l.account.id.as_str())).collect();
        assert_eq!(
            rows,
            [
                (Provider::Claude, "home"),
                (Provider::Claude, "c2"),
                (Provider::Antigravity, "home"),
                (Provider::Antigravity, "g2"),
                (Provider::Api, "q1"),
            ]
        );
        assert!(needs_login(std::slice::from_ref(&m)), "g2 is listed and not logged in");
        let home_only =
            server(json!({"codex": {"accounts": [{"id": "home", "status": "loginRequired", "default": true}]}}));
        assert!(listed(&home_only).is_empty());
        assert!(
            !needs_login(&[home_only]),
            "home not logged in is not listed, nor dotted"
        );
    }

    // 4rtofl/Gasho.Epic#1234 (5-4), as gasho-web's `UnifiedAccountRow` (`cvp && "CVP"`): the row of an account of Claude
    // Code set as in the Cyber Verification Program says so, after its plan; no other's does. The one list is Gasho
    // Canary's, as cvp-model-label is.
    #[cfg(feature = "canary")]
    #[test]
    fn the_row_of_an_account_in_the_cyber_verification_program_says_cvp() {
        let m = server(json!({
            "claude": {"accounts": [
                {"id": "c1", "status": "available", "plan": "max", "default": true, "cvp": true},
                {"id": "c2", "status": "loginRequired", "plan": "max", "default": false, "cvp": true},
                {"id": "c3", "status": "available", "plan": "max", "default": false, "cvp": false},
                {"id": "c4", "status": "available", "plan": "max", "default": false},
                {"id": "q1", "status": "available", "default": false, "cvp": true,
                    "api": {"name": "Qwen", "model": "qwen3"}},
            ]},
        }));
        let rows: Vec<(&str, String)> = listed(&m).iter().map(|l| (l.account.id.as_str(), about(l))).collect();
        let expected = [
            ("c1", "Claude Code · Max · CVP".to_owned()),
            (
                "c2",
                format!("Claude Code · Max · CVP · {}", status_label("loginRequired")),
            ),
            ("c3", "Claude Code · Max".to_owned()),
            ("c4", "Claude Code · Max".to_owned()),
            ("q1", "API 接続 · qwen3".to_owned()),
        ];
        assert_eq!(rows, expected);
    }

    #[test]
    fn a_kind_is_added_where_gasho_daemon_says_it_adds_it() {
        let mut m = server(json!({}));
        assert!(adds(&m, Provider::Claude) && adds(&m, Provider::Codex));
        assert!(!adds(&m, Provider::Antigravity) && !adds(&m, Provider::Api));
        m.can_manage_antigravity_accounts = true;
        m.can_add_api_account = true;
        assert!(adds(&m, Provider::Antigravity) && adds(&m, Provider::Api));
        assert_eq!(Provider::Api.agent(), CLAUDE);
    }

    #[test]
    fn home_is_called_by_its_address_with_unified_accounts() {
        let home = AgentAccount {
            id: "home".into(),
            ..dummy()
        };
        // unified-accounts is Gasho Canary's alone.
        let home_name = if cfg!(feature = "canary") {
            "アドレスの分からないアカウント"
        } else {
            "この機械の既存のログイン"
        };
        assert_eq!(account_name(&home), home_name);
        let api = AgentAccount {
            api: Some(gasho_gpui::state::ApiConnection {
                name: "Qwen".into(),
                model: "qwen3".into(),
            }),
            ..dummy()
        };
        assert_eq!(account_name(&api), "Qwen");
        // Among those to pick from, also by its model (gasho-web's `accountChoiceName`).
        assert_eq!(account_choice_name(&api), "Qwen · qwen3");
        assert_eq!(account_choice_name(&home), home_name);
    }
}
