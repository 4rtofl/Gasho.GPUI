// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Forking a session under a name, with an account, from its menu's 「フォーク…」, as gasho-web's `NameDialog`
//! (`components/session-menu.tsx`) does: the name starts as `forkName` of the session's, the account as the session's
//! own, and 「フォークする」 sends `session.fork` with both. The fork opens once it has started; what it has to tell
//! stays in the dialog until 「閉じる」.

use crate::ui::theme::rgb;
use std::borrow::Cow;
use std::rc::Rc;

use gasho_gpui::i18n;
use gasho_gpui::launch::account_choices;
use gasho_gpui::state::{AgentAccount, CODEX, ClientToHub, CommandResult, MachineInfo, SessionInfo};
use gpui::{App, Context, FontWeight, SharedString, Window, div, prelude::*};

use super::super::accounts::account_choice_name;
use super::super::fonts::mono_text;
use super::super::input::TextInput;
use super::super::select::{OnPick, SelectOption, select_in_dialog};
use super::super::theme::*;
use super::super::tooltip;
use super::super::{FORK_NAME, ScrollFocus};
use super::{Control, Dialog, DialogFocus, Root, error_text, field_label, lost, pressable_button, primary, secondary};

/// The most a session's name takes, as gasho-daemon and the Gasho server check it (gasho-web's `MAX_SESSION_NAME`).
pub const MAX_SESSION_NAME: usize = 60;

/// The name a fork gets unless another is typed: the session's name and " のフォーク", as gasho-daemon names it
/// (gasho-web's `forkName`), in the language the screens are in.
pub fn fork_name(of: &str) -> String {
    let (before, after) = i18n::around("dialogs-fork-name-of", "name", []);
    let room = MAX_SESSION_NAME.saturating_sub(before.encode_utf16().count() + after.encode_utf16().count());
    let mut units = 0;
    let kept: String = of
        .chars()
        .take_while(|c| {
            units += c.len_utf16();
            units <= room
        })
        .collect();
    format!("{before}{}{after}", kept.trim_end())
}

/// Why a name cannot be used, or none (gasho-web's `nameProblem`). Spaces around it do not count.
pub fn name_problem(name: &str) -> Option<Cow<'static, str>> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        Some(i18n::text("dialogs-fork-name-empty"))
    } else if trimmed.encode_utf16().count() > MAX_SESSION_NAME {
        Some(i18n::text("dialogs-fork-name-long"))
    } else if trimmed.chars().any(char::is_control) {
        Some(i18n::text("dialogs-fork-name-control"))
    } else {
        None
    }
}

pub struct SessionFork {
    pub machine: String,
    pub machine_name: String,
    pub session_id: String,
    pub cwd: String,
    /// What its name's field is called, by its id: it says where the name shows besides Gasho, in Codex's own list or
    /// the official app.
    pub name_label: &'static str,
    /// The accounts it can start with, and the session's own among them (the one sent when none other is picked).
    pub accounts: Vec<(String, SharedString)>,
    pub own: Option<String>,
    pub account: Option<String>,
    /// The `requestId` of the `session.fork` not answered yet.
    pub busy: Option<String>,
    pub error: Option<SharedString>,
    /// What the fork that started has to tell: shown in place of the form.
    pub notice: Option<SharedString>,
}

impl SessionFork {
    pub fn new(machine: &MachineInfo, session: &SessionInfo) -> Self {
        let agent = session.agent();
        let choices: Vec<&AgentAccount> = account_choices(machine, agent);
        let own = session
            .account
            .clone()
            .or_else(|| choices.iter().find(|a| a.is_default).map(|a| a.id.clone()));
        let account = own
            .clone()
            .filter(|own| choices.iter().any(|a| a.id == *own))
            .or_else(|| choices.first().map(|a| a.id.clone()));
        let accounts = choices
            .iter()
            .map(|a| {
                let name = account_choice_name(a);
                let label = if Some(&a.id) == own.as_ref() {
                    i18n::text_with("dialogs-fork-account-own", [("name", name.into())])
                } else {
                    name
                };
                (a.id.clone(), label.into())
            })
            .collect();
        Self {
            machine: machine.id.clone(),
            machine_name: machine.name.clone(),
            session_id: session.session_id.clone(),
            cwd: session.cwd.clone(),
            name_label: if agent == CODEX {
                "dialogs-fork-name-codex"
            } else {
                "dialogs-fork-name"
            },
            accounts,
            own,
            account,
            busy: None,
            error: None,
            notice: None,
        }
    }

    pub(super) fn connection_lost(&mut self) {
        if self.busy.take().is_some() {
            self.error = Some(lost());
        }
    }

    /// The answer to `request_id`, if it is its: the fork to open, and whether the dialog closes.
    pub(super) fn answered(&mut self, request_id: &str, result: &CommandResult) -> Option<(Option<String>, bool)> {
        self.busy.take_if(|r| r == request_id)?;
        if !result.ok {
            let error = (result.error.clone()).unwrap_or_else(|| i18n::text("dialogs-fork-failed").into());
            self.error = Some(error.into());
            return Some((None, false));
        }
        self.notice = result.warning.clone().map(Into::into);
        Some((result.session_id.clone(), self.notice.is_none()))
    }

    /// The account to send: none when it is the one the fork runs with anyway (gasho-web's `accountField`).
    fn account_field(&self) -> Option<String> {
        self.account.clone().filter(|a| Some(a) != self.own.as_ref())
    }
}

/// Whether 「フォークする」 can be pressed: nothing waits, and a name is written.
pub(super) fn ready(d: &SessionFork, field: &TextInput) -> bool {
    d.busy.is_none() && !field.text().trim().is_empty() && !field.is_composing()
}

pub(super) fn render(
    d: &SessionFork,
    field: &gpui::Entity<TextInput>,
    focus: &DialogFocus,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let busy = d.busy.is_some();
    let title = div()
        .tw_text_base()
        .font_weight(FontWeight::SEMIBOLD)
        .child(i18n::text("dialogs-fork-title"));
    if let Some(notice) = d.notice.clone() {
        return div()
            .flex()
            .flex_col()
            .child(title)
            .child(
                div()
                    .mt_2()
                    .tw_text_sm()
                    .text_color(MUTED_FG())
                    .child(i18n::text("dialogs-fork-opened")),
            )
            .child(
                div()
                    .mt_3()
                    .px_3()
                    .py_2()
                    .rounded(gpui::px(RADIUS_LG))
                    .bg(soft(AMBER))
                    .tw_text_sm()
                    .text_color(rgb(AMBER_200))
                    .child(notice),
            )
            .child(div().mt_5().flex().justify_end().child(pressable_button(
                primary("session-fork-close", i18n::text("common-close"), true),
                focus.get(&Control::Confirm),
                true,
                cx,
                |this, _, cx| this.close_modal(cx),
            )));
    }
    let ready = ready(d, field.read(cx));
    let selected = d.accounts.iter().position(|(id, _)| Some(id) == d.account.as_ref());
    let ids: Vec<String> = d.accounts.iter().map(|(id, _)| id.clone()).collect();
    let pick = (!busy).then(|| {
        let listener = cx.listener(move |this, &i: &usize, _, cx| this.pick_fork_account(&ids[i], cx));
        Rc::new(move |i, window: &mut Window, cx: &mut App| listener(&i, window, cx)) as OnPick
    });
    let account = (!d.accounts.is_empty()).then(|| {
        div().mt_3().child(
            field_label(i18n::text("common-account")).child(select_in_dialog(
                "session-fork-account",
                (focus.get(&Control::LaunchAccount).cloned()).unwrap_or_else(|| ScrollFocus::new(cx.focus_handle())),
                d.accounts
                    .iter()
                    .map(|(_, label)| SelectOption::new(label.clone()))
                    .collect(),
                selected,
                pick,
            )),
        )
    });
    div()
        .flex()
        .flex_col()
        .child(title)
        .child(
            div()
                .mt_2()
                .flex()
                .flex_col()
                .gap(gpui::px(6.))
                .tw_text_sm()
                .text_color(MUTED_FG())
                .child(i18n::text("dialogs-fork-note"))
                .child(
                    div()
                        .id("session-fork-place")
                        .debug_selector(|| "session-fork-place".into())
                        .truncate()
                        .font_family(MONO)
                        .tw_text_xs()
                        .tooltip(tooltip::text(d.cwd.clone()))
                        .child(mono_text(i18n::in_a_row([&d.machine_name, &d.cwd]))),
                ),
        )
        .child(
            div()
                .mt_4()
                // `disabled:opacity-60`, while the fork asked for waits.
                .child(
                    field_label(i18n::text(d.name_label))
                        .child(div().when(busy, |b| b.opacity(0.6)).child(field.clone())),
                ),
        )
        .children(account)
        .children(error_text(d.error.clone()).map(|e| div().mt_2().child(e)))
        .child(
            div()
                .mt_5()
                .flex()
                .justify_end()
                .gap_2()
                .child(pressable_button(
                    secondary("session-fork-cancel", i18n::text("common-cancel"), !busy),
                    focus.get(&Control::Cancel),
                    !busy,
                    cx,
                    |this, _, cx| this.close_modal(cx),
                ))
                .child(pressable_button(
                    primary(
                        "session-fork-run",
                        i18n::text(if busy {
                            "dialogs-fork-running"
                        } else {
                            "dialogs-fork-run"
                        }),
                        ready,
                    ),
                    focus.get(&Control::Confirm),
                    ready,
                    cx,
                    |this, _, cx| this.send_fork(cx),
                )),
        )
}

impl Root {
    /// Opens the dialog to fork the session, its name written and selected.
    pub(in crate::ui) fn ask_fork(
        &mut self,
        machine: &str,
        session_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(live) = self.live_mut().filter(|live| !live.modal_busy(cx)) else {
            return;
        };
        let Some((m, session)) = live.machines.session(machine, session_id) else {
            return;
        };
        let name = fork_name(&gasho_gpui::dashboard::session_label(session));
        let dialog = SessionFork::new(m, session);
        self.set_value(FORK_NAME, &name, cx);
        self.field(FORK_NAME, cx)
            .clone()
            .update(cx, |field, cx| field.select_all(cx));
        let opener = self.dialog_opener_now(window, cx);
        self.open_dialog(Dialog::SessionFork(dialog), cx);
        self.dialog_opener = opener;
        window.focus(&self.focus(FORK_NAME, cx), cx);
    }

    fn pick_fork_account(&mut self, account: &str, cx: &mut Context<Self>) {
        if let Some(Dialog::SessionFork(d)) = &mut self.overlay.as_mut(cx).dialog
            && d.busy.is_none()
        {
            d.account = Some(account.to_owned());
        }
    }

    pub(in crate::ui) fn send_fork(&mut self, cx: &mut Context<Self>) {
        if self.composing(&[FORK_NAME], cx) {
            return;
        }
        let name = self.value(FORK_NAME, cx);
        let mut overlay = self.overlay.as_mut(cx);
        let Some(Dialog::SessionFork(d)) = &mut overlay.dialog else {
            return;
        };
        if d.busy.is_some() || d.notice.is_some() {
            return;
        }
        if let Some(problem) = name_problem(&name) {
            d.error = Some(problem.into());
            return;
        }
        let (machine, session_id, account) = (d.machine.clone(), d.session_id.clone(), d.account_field());
        drop(overlay);
        let sent = self.send_command(|request_id| ClientToHub::SessionFork {
            request_id,
            machine,
            session_id,
            name: Some(name.trim().to_owned()),
            account,
        });
        if let Some(Dialog::SessionFork(d)) = &mut self.overlay.as_mut(cx).dialog {
            match sent {
                Ok(request_id) => {
                    d.busy = Some(request_id);
                    d.error = None;
                }
                Err(e) => d.error = Some(e),
            }
        }
        cx.notify();
    }

    /// The fork that started opens; the dialog closes unless it has something to tell.
    pub(super) fn forked(&mut self, machine: &str, opened: Option<String>, close: bool, cx: &mut Context<Self>) {
        if close && let Some(live) = self.live_mut() {
            live.drop_dialog(cx);
        }
        if let Some(session_id) = opened {
            self.open_session(machine, &session_id, cx);
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn machine(accounts: Value) -> MachineInfo {
        serde_json::from_value(json!({
            "id": "m1", "name": "box", "connected": true, "canPickAccount": true,
            "accounts": {"claude": {"accounts": accounts}}
        }))
        .unwrap()
    }

    fn session(account: Option<&str>) -> SessionInfo {
        SessionInfo {
            session_id: "s1".into(),
            account: account.map(str::to_owned),
            ..SessionInfo::default()
        }
    }

    fn api() -> Value {
        json!({"id": "q1", "status": "available", "default": false, "api": {"name": "社内", "model": "qwen3"}})
    }

    fn labels(d: &SessionFork) -> Vec<(&str, &str)> {
        d.accounts
            .iter()
            .map(|(id, name)| (id.as_str(), name.as_ref()))
            .collect()
    }

    // 「通常のアカウントと API 接続があるとき、…API 接続が `<名前> · <モデル名>` と出る」: gasho-web's `NameDialog`
    // names each by `accountChoiceName`, the session's own said so.
    #[test]
    fn the_fork_names_an_api_connection_with_its_model() {
        let m = machine(json!([
            {"id": "home", "status": "available", "default": true, "email": "home@example.com"},
            api()
        ]));
        let d = SessionFork::new(&m, &session(None));
        assert_eq!(
            labels(&d),
            [
                ("home", "home@example.com（元のセッションと同じ）"),
                ("q1", "社内 · qwen3")
            ]
        );
        assert_eq!(d.account_field(), None, "the session's own");
        let d = SessionFork::new(&m, &session(Some("q1")));
        assert_eq!(labels(&d)[1], ("q1", "社内 · qwen3（元のセッションと同じ）"));
    }

    // 「使えるアカウントが API 接続 1 件だけのとき、…そのアカウントを選べ、送るペイロードが Web と同じになる」: the only
    // one offered is picked, and sent, as the session's own (the default's) is not among them.
    #[test]
    fn a_fork_where_an_api_connection_alone_is_usable_runs_with_it() {
        let m = machine(json!([{"id": "home", "status": "loginRequired", "default": true}, api()]));
        let d = SessionFork::new(&m, &session(None));
        assert_eq!(labels(&d), [("q1", "社内 · qwen3")]);
        assert_eq!(d.account.as_deref(), Some("q1"));
        assert_eq!(d.account_field().as_deref(), Some("q1"));
    }

    // gasho-web's `forkName` and `nameProblem`.
    #[test]
    fn a_fork_is_named_after_its_session_within_60_characters() {
        assert_eq!(fork_name("調査"), "調査 のフォーク");
        let long = "あ".repeat(60);
        let named = fork_name(&long);
        assert_eq!(named.encode_utf16().count(), 60);
        assert!(named.ends_with(" のフォーク"));
        assert_eq!(
            fork_name(&format!("{} b", "a".repeat(53))),
            format!("{} のフォーク", "a".repeat(53))
        );
        assert_eq!(name_problem("  ").as_deref(), Some("名前を入れてください。"));
        assert_eq!(name_problem(&"a".repeat(61)).as_deref(), Some("名前は60文字までです。"));
        assert_eq!(
            name_problem("a\u{7}b").as_deref(),
            Some("名前に改行や制御文字は使えません。")
        );
        assert_eq!(name_problem(" ok "), None);
    }
}
