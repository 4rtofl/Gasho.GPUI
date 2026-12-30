// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「アカウントを切り替え」 in the 「＋」 of a session started from Gasho (gasho-web's `components/switch-account.tsx`, the
//! trial feature session-account-switch, 4rtofl/Gasho.Epic#994, Gasho Canary's): gasho-daemon hibernates a session of Claude Code and
//! wakes it with the account picked, on the same conversation (`session.switchAccount`). The item says why it cannot
//! be chosen in the words gasho-daemon refuses with; what the screen cannot see (work scheduled in the session, say)
//! gasho-daemon refuses, and the dialog shows its answer. gasho-web has the same item and dialog, with the same words.

use std::borrow::Cow;
use std::time::Duration;

use gasho_gpui::i18n;
use gasho_gpui::state::{AgentAccount, CLAUDE, ClientToHub, CommandResult, MachineInfo, SessionInfo, SessionStatus};
use gpui::{Context, FocusHandle, FontWeight, SharedString, Window, div, prelude::*, px};

use super::super::accounts::{account_choice_name, plan_label};
use super::super::focus_ring::FocusRingExt;
use super::super::plus_menu::PlusItem;
use super::super::radios::Radios;
use super::super::screens::radio;
use super::super::theme::*;
use super::{Control, Dialog, DialogFocus, Root, Screen, error_text, lost, pressable_button, primary, secondary};
use crate::ui::Live;

/// As long as gasho-web waits (`SWITCH_WAIT_MS`): the session hibernates, then starts again with the account.
const WAIT: Duration = Duration::from_secs(120);

/// The texts that say why ([`refused`]), by their ids.
pub(in crate::ui) const NOT_CLAUDE: &str = "accounts-switch-not-claude";
pub(in crate::ui) const API_STAYS: &str = "accounts-switch-api-stays";
pub(in crate::ui) const IN_TURN: &str = "accounts-switch-in-turn";
pub(in crate::ui) const INPUT_WAITS: &str = "accounts-switch-input-waits";
pub(in crate::ui) const BACKGROUND: &str = "accounts-switch-background";
pub(in crate::ui) const NO_TARGET: &str = "accounts-switch-no-target";

/// What the dialog says the switch does: a hibernated session only takes the account, for when it wakes.
pub(in crate::ui) fn about(hibernated: bool) -> Cow<'static, str> {
    i18n::text(if hibernated {
        "accounts-switch-about-paused"
    } else {
        "accounts-switch-about"
    })
}

fn claude_accounts(m: &MachineInfo) -> &[AgentAccount] {
    m.agent_accounts(CLAUDE)
        .map(|a| a.accounts.as_slice())
        .unwrap_or_default()
}

/// The Claude Code account the session runs with: its own, else the default one.
fn current_account<'a>(m: &'a MachineInfo, s: &SessionInfo) -> Option<&'a AgentAccount> {
    let accounts = claude_accounts(m);
    match &s.account {
        Some(id) => accounts.iter().find(|a| a.id == *id),
        None => accounts.iter().find(|a| a.is_default),
    }
}

/// The accounts the session can be switched to: those logged in but its own, the default first.
pub(in crate::ui) fn targets<'a>(m: &'a MachineInfo, s: &SessionInfo) -> Vec<&'a AgentAccount> {
    let own = s
        .account
        .as_deref()
        .or_else(|| current_account(m, s).map(|a| a.id.as_str()));
    let mut targets: Vec<_> = claude_accounts(m)
        .iter()
        .filter(|a| a.status == "available" && Some(a.id.as_str()) != own)
        .collect();
    targets.sort_by_key(|a| !a.is_default);
    targets
}

/// Why the session cannot be switched to another account now, by the id of the text the item and the dialog say it
/// with, the first that holds in this order; none while it can. A hibernated session is switched whatever it was doing.
pub(in crate::ui) fn refused(m: &MachineInfo, s: &SessionInfo) -> Option<&'static str> {
    if s.agent() != CLAUDE {
        return Some(NOT_CLAUDE);
    }
    if current_account(m, s).is_some_and(|a| a.api.is_some()) {
        return Some(API_STAYS);
    }
    match s.hibernation.as_deref() {
        Some("resuming") => return Some(IN_TURN),
        Some("hibernated") => {}
        _ if s.status != SessionStatus::Idle => return Some(IN_TURN),
        _ if s.pending_inputs > 0 => return Some(INPUT_WAITS),
        _ if !s.background.is_empty() => return Some(BACKGROUND),
        _ => {}
    }
    targets(m, s).is_empty().then_some(NO_TARGET)
}

/// The item of the open session's 「＋」, where its gasho-daemon switches: none from an older gasho-daemon, nor for a
/// session not started from Gasho.
pub(in crate::ui) fn plus_item(live: &Live) -> Option<PlusItem> {
    let (m, s) = live.open_session()?;
    let offered = m.can_switch_account && s.managed;
    offered.then(|| PlusItem {
        id: "switch-account",
        label: i18n::text("accounts-switch-title").into(),
        icon: "arrow-left-right",
        disabled: refused(m, s).map(|why| i18n::text(why).into()),
        run: |root, window, cx| root.ask_switch_account(window, cx),
    })
}

pub struct SwitchAccount {
    pub machine: String,
    pub session_id: String,
    /// The account picked, by its id: the first to switch to unless another is.
    pub account: Option<String>,
    /// The `requestId` of the `session.switchAccount` not answered yet.
    pub busy: Option<String>,
    pub error: Option<SharedString>,
}

impl SwitchAccount {
    pub(super) fn connection_lost(&mut self) {
        if self.busy.take().is_some() {
            self.error = Some(lost());
        }
    }

    /// The answer to `request_id`, if it is its: whether the dialog closes.
    pub(super) fn answered(&mut self, request_id: &str, result: &CommandResult) -> Option<bool> {
        self.busy.take_if(|r| r == request_id)?;
        if result.ok {
            return Some(true);
        }
        let error = (result.error.clone()).unwrap_or_else(|| i18n::text("accounts-switch-failed").into());
        self.error = Some(error.into());
        Some(false)
    }

    /// The session as it stands now: it may start working while the dialog is open.
    fn session<'a>(&self, live: &'a Live) -> Option<(&'a MachineInfo, &'a SessionInfo)> {
        live.machines.session(&self.machine, &self.session_id)
    }

    fn picked<'a>(&self, targets: &[&'a AgentAccount]) -> Option<&'a AgentAccount> {
        targets
            .iter()
            .find(|a| Some(&a.id) == self.account.as_ref())
            .or(targets.first())
            .copied()
    }

    /// The account 「切り替える」 sends, while it can be pressed.
    fn to_send(&self, live: &Live) -> Option<String> {
        let (m, s) = self.session(live)?;
        if self.busy.is_some() || refused(m, s).is_some() {
            return None;
        }
        self.picked(&targets(m, s)).map(|a| a.id.clone())
    }

    /// What Tab goes through: the accounts to switch to, then the buttons.
    pub(super) fn stops(&self, live: &Live) -> Vec<(Control, bool)> {
        let free = self.busy.is_none();
        let mut stops = vec![];
        if self.session(live).is_some_and(|(m, s)| !targets(m, s).is_empty()) {
            stops.push((TARGETS, free));
        }
        stops.push((Control::Cancel, free));
        stops.push((Control::Confirm, self.to_send(live).is_some()));
        stops
    }
}

/// The dialog's radio buttons: the accounts to switch to.
const TARGETS: Control = Control::Choices(0);

/// An account to switch to: its circle, ringed while the keys brought `focus` to it, its name, and its plan at the
/// right where it is known.
fn target_row(
    account: &AgentAccount,
    on: bool,
    enabled: bool,
    focus: Option<&FocusHandle>,
) -> gpui::Stateful<gpui::Div> {
    let selector = format!("switch-account-target-{}", account.id);
    let id = SharedString::from(selector.clone());
    div()
        .id(id)
        .debug_selector(move || selector.clone())
        .flex()
        .items_start()
        .gap(px(10.))
        .px_3()
        .py_2()
        .rounded(px(RADIUS_LG))
        .border_1()
        .border_color(if on { alpha(PRIMARY(), 0xb3) } else { border() })
        .when(on, |b| b.bg(alpha(PRIMARY(), 0x0f)))
        .when(enabled, |b| b.cursor_pointer())
        .when(!enabled, |b| b.opacity(0.5))
        .child(radio(on).focus_ring(focus).browser_outline())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .tw_text_sm()
                .child(account_choice_name(account)),
        )
        .children(
            plan_label(account.plan.as_deref())
                .map(|plan| div().flex_none().tw_text_xs().text_color(MUTED_ON_GRAY()).child(plan)),
        )
}

pub(super) fn render(
    live: &Live,
    d: &SwitchAccount,
    focus: &DialogFocus,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let free = d.busy.is_none();
    let found = d.session(live);
    let targets = found.map(|(m, s)| targets(m, s)).unwrap_or_default();
    let picked = d.picked(&targets).map(|a| a.id.as_str());
    let ids: Vec<String> = targets.iter().map(|a| a.id.clone()).collect();
    let radios = Radios::new(
        vec![free; targets.len()],
        targets.iter().position(|a| picked == Some(a.id.as_str())),
        focus.get(&TARGETS),
        &focus.panel,
        cx,
        move |this, i, cx| this.pick_switch_account(&ids[i], cx),
    );
    let hibernated = found.is_some_and(|(_, s)| s.hibernation.as_deref() == Some("hibernated"));
    let own = found.and_then(|(m, s)| current_account(m, s)).map(account_choice_name);
    // Not while it switches: what the session does meanwhile is the switch's own.
    let blocked = found.and_then(|(m, s)| refused(m, s)).filter(|_| free);
    let ready = d.to_send(live).is_some();
    let rows = targets
        .iter()
        .enumerate()
        .map(|(i, a)| radios.option(i, target_row(a, picked == Some(a.id.as_str()), free, radios.focus(i))));
    let error = (d.error.clone()).or_else(|| blocked.map(|why| i18n::text(why).into()));
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .tw_text_base()
                .font_weight(FontWeight::SEMIBOLD)
                .child(i18n::text("accounts-switch-title")),
        )
        .child(
            div()
                .debug_selector(|| "switch-account-about".into())
                .mt_2()
                .flex()
                .flex_col()
                .gap(px(6.))
                .tw_text_sm()
                .text_color(MUTED_FG())
                .child(about(hibernated))
                .children(own.map(|name| i18n::text_with("accounts-switch-current", [("name", name.into())]))),
        )
        .child(div().mt_4().flex().flex_col().gap(px(6.)).children(rows))
        .children(error_text(error).map(|e| div().debug_selector(|| "switch-account-error".into()).mt_3().child(e)))
        .child(
            div()
                .mt_5()
                .flex()
                .justify_end()
                .gap_2()
                .child(
                    div()
                        .debug_selector(|| "switch-account-cancel".into())
                        .child(pressable_button(
                            secondary("switch-account-cancel", i18n::text("common-cancel"), free),
                            focus.get(&Control::Cancel),
                            free,
                            cx,
                            |this, _, cx| this.close_modal(cx),
                        )),
                )
                .child(
                    div()
                        .debug_selector(|| "switch-account-confirm".into())
                        .child(pressable_button(
                            primary(
                                "switch-account-confirm",
                                i18n::text(if free {
                                    "accounts-switch-run"
                                } else {
                                    "accounts-switch-running"
                                }),
                                ready,
                            ),
                            focus.get(&Control::Confirm),
                            ready,
                            cx,
                            |this, _, cx| this.send_switch_account(cx),
                        )),
                ),
        )
}

impl Root {
    /// 「アカウントを切り替え」 of the open session's 「＋」: the dialog, with the first account to switch to picked.
    pub(in crate::ui) fn ask_switch_account(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        if live.modal_busy(cx) {
            return;
        }
        let Some((m, s)) = live.open_session() else {
            return;
        };
        let dialog = SwitchAccount {
            machine: m.id.clone(),
            session_id: s.session_id.clone(),
            account: targets(m, s).first().map(|a| a.id.clone()),
            busy: None,
            error: None,
        };
        let opener = self.dialog_opener_now(window, cx);
        self.open_dialog(Dialog::SwitchAccount(dialog), cx);
        self.dialog_opener = opener;
    }

    fn pick_switch_account(&mut self, account: &str, cx: &mut Context<Self>) {
        if let Some(Dialog::SwitchAccount(d)) = &mut self.overlay.as_mut(cx).dialog
            && d.busy.is_none()
        {
            d.account = Some(account.to_owned());
            d.error = None;
        }
    }

    /// The dialog's 「切り替える」: `session.switchAccount`, answered by the session's gasho-daemon once the session has
    /// started again with the account, or else after [`WAIT`] with that there was no answer.
    fn send_switch_account(&mut self, cx: &mut Context<Self>) {
        let Some(live) = self.live_mut() else {
            return;
        };
        let Some(Dialog::SwitchAccount(d)) = live.dialog(cx) else {
            return;
        };
        let Some(account) = d.to_send(live) else {
            return;
        };
        let (machine, session_id) = (d.machine.clone(), d.session_id.clone());
        let sent = self.send_command(|request_id| ClientToHub::SessionSwitchAccount {
            request_id,
            machine,
            session_id,
            account,
        });
        let waited = sent.as_ref().ok().cloned();
        if let Some(Dialog::SwitchAccount(d)) = &mut self.overlay.as_mut(cx).dialog {
            match sent {
                Ok(request_id) => {
                    d.busy = Some(request_id);
                    d.error = None;
                }
                Err(e) => d.error = Some(e),
            }
        }
        if let Some(request_id) = waited {
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(WAIT).await;
                this.update(cx, |this, cx| {
                    let none = CommandResult {
                        error: Some(i18n::text("common-no-reply").into()),
                        ..Default::default()
                    };
                    this.dialog_result(&request_id, &none, cx);
                })
                .ok();
            })
            .detach();
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn machine(sessions: Value) -> MachineInfo {
        serde_json::from_value(json!({
            "id": "m1", "name": "box", "connected": true, "canSwitchAccount": true, "canPickAccount": true,
            "accounts": {"claude": {"accounts": [
                {"id": "home", "status": "available", "email": "home@example.com", "default": true},
                {"id": "work", "status": "available", "email": "work@example.com", "plan": "max", "default": false},
                {"id": "api", "status": "available", "default": false, "api": {"name": "社内", "model": "claude-opus-5-5"}},
                {"id": "out", "status": "loginRequired", "email": "out@example.com", "default": false}
            ]}},
            "sessions": sessions
        }))
        .expect("a machine")
    }

    fn session(fields: Value) -> SessionInfo {
        let mut s = json!({"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"});
        s.as_object_mut()
            .expect("an object")
            .extend(fields.as_object().expect("an object").clone());
        serde_json::from_value(s).expect("a session")
    }

    fn ids(targets: &[&AgentAccount]) -> Vec<String> {
        targets.iter().map(|a| a.id.clone()).collect()
    }

    // 「ターンの最中は、『アカウントを切り替え』が押せず、理由が出る」, and the rest in gasho-daemon's order and words.
    #[test]
    fn what_keeps_a_session_from_being_switched_in_order_and_a_hibernated_one_is_switched_whatever_it_was_doing() {
        let m = machine(json!([]));
        assert_eq!(refused(&m, &session(json!({}))), None);
        assert_eq!(refused(&m, &session(json!({"agent": "codex"}))), Some(NOT_CLAUDE));
        assert_eq!(refused(&m, &session(json!({"status": "busy"}))), Some(IN_TURN));
        assert_eq!(refused(&m, &session(json!({"status": "waiting"}))), Some(IN_TURN));
        assert_eq!(refused(&m, &session(json!({"hibernation": "resuming"}))), Some(IN_TURN));
        assert_eq!(refused(&m, &session(json!({"pendingInputs": 1}))), Some(INPUT_WAITS));
        let background = json!({"background": [{"id": "t", "kind": "shell", "title": "cargo test"}]});
        assert_eq!(refused(&m, &session(background)), Some(BACKGROUND));
        let hibernated = json!({"hibernation": "hibernated", "status": "unknown", "pendingInputs": 1});
        assert_eq!(refused(&m, &session(hibernated)), None);
        let alone: MachineInfo = serde_json::from_value(json!({
            "id": "m1", "name": "box", "connected": true,
            "accounts": {"claude": {"accounts": [{"id": "home", "status": "available", "default": true}]}}
        }))
        .expect("a machine");
        assert_eq!(refused(&alone, &session(json!({}))), Some(NO_TARGET));
    }

    // 「API 接続で動いている会話は、ほかのアカウントへ切り替えられない。API 接続への切り替えはできる」
    #[test]
    fn a_conversation_of_an_api_connection_stays_on_it_and_another_may_go_to_one() {
        let m = machine(json!([]));
        assert_eq!(refused(&m, &session(json!({"account": "api"}))), Some(API_STAYS));
        assert_eq!(ids(&targets(&m, &session(json!({})))), ["work", "api"]);
    }

    // 「ログインしていない・保存されていないアカウントへは切り替えられない」: those offered are logged in, and not the
    // session's own.
    #[test]
    fn the_accounts_to_switch_to_are_those_logged_in_but_the_sessions_own_the_default_first() {
        let m = machine(json!([]));
        assert_eq!(ids(&targets(&m, &session(json!({"account": "work"})))), ["home", "api"]);
        let api = m
            .agent_accounts(CLAUDE)
            .and_then(|a| a.accounts.iter().find(|a| a.id == "api"))
            .expect("the API connection");
        assert_eq!(account_choice_name(api), "社内 · claude-opus-5-5");
    }

    // 「選ぶと確認のダイアログが出て、キャッシュが切れることが書いてある」
    #[test]
    fn the_dialog_tells_that_the_prompt_cache_goes_and_a_hibernated_session_takes_the_account_when_it_wakes() {
        assert!(about(false).contains("プロンプトのキャッシュが切れる"));
        assert_eq!(
            about(true),
            "休止中のセッションは、次に再開するときに、選んだアカウントで動きます。"
        );
    }
}

/// The item in the session screen's 「＋」 and its dialog, as gasho-web's `switch-account.test.tsx` tries them.
#[cfg(all(test, target_os = "linux"))]
mod window_tests {
    use std::time::Duration;

    use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, size};
    use serde_json::{Value, json};

    use super::super::super::parts::window_for_test;
    use super::super::super::test_hub::ws_hub;
    use super::super::super::tests::{connect_for_test, hub_event, root_for_test};
    use super::*;

    const KINDS: &[&str] = &["session.switchAccount"];

    fn machine(session: &Value, extra: Value) -> Value {
        let mut m = json!({
            "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.99.0",
            "features": ["model", "effort", "files"], "canSwitchAccount": true, "canPickAccount": true,
            "accounts": {"claude": {"accounts": [
                {"id": "home", "status": "available", "email": "home@example.com", "default": true},
                {"id": "work", "status": "available", "email": "work@example.com", "default": false}
            ]}},
            "sessions": [session]
        });
        m.as_object_mut()
            .expect("an object")
            .extend(extra.as_object().expect("an object").clone());
        m
    }

    fn session(fields: Value) -> Value {
        let mut s = json!({"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle", "account": "home"});
        s.as_object_mut()
            .expect("an object")
            .extend(fields.as_object().expect("an object").clone());
        s
    }

    /// A window on the session s1 (`session`) of m1 (with `extra`), connected to a hub: what it is sent of [`KINDS`],
    /// one by one.
    fn window(
        app: &mut TestAppContext,
        session: Value,
        extra: Value,
    ) -> (Entity<Root>, &mut VisualTestContext, impl Fn() -> Value) {
        let (url, next) = ws_hub(KINDS);
        let m = machine(&session, extra);
        let (root, cx) = window_for_test(app, move |cx| {
            let mut root = root_for_test("m1", "s1", cx);
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.machines.list = vec![serde_json::from_value(m).expect("a machine")].into();
            live.follow_open_session();
            root
        });
        root.update(cx, |root, cx| {
            connect_for_test(root, &url, cx);
            root.sync_forms(cx);
        });
        cx.simulate_resize(size(px(1200.), px(900.)));
        draw(&root, cx);
        (root, cx, next)
    }

    fn draw(root: &Entity<Root>, cx: &mut VisualTestContext) {
        cx.executor().advance_clock(Duration::from_secs(1));
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    fn drawn(cx: &mut VisualTestContext, selector: &'static str) -> bool {
        cx.debug_bounds(selector).is_some()
    }

    fn click(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &'static str) {
        draw(root, cx);
        let at = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is drawn"));
        cx.simulate_click(at.center(), Modifiers::none());
        cx.run_until_parked();
    }

    /// The item of the open session's 「＋」, as the menu lists it.
    fn item(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<PlusItem> {
        root.read_with(cx, |root, _| {
            let Screen::Connected(live) = &root.screen else {
                unreachable!("connected")
            };
            plus_item(live)
        })
    }

    fn dialog<T>(root: &Entity<Root>, cx: &mut VisualTestContext, read: impl Fn(&SwitchAccount) -> T) -> Option<T> {
        root.read_with(cx, |root, cx| {
            let Screen::Connected(live) = &root.screen else {
                unreachable!("connected")
            };
            match live.dialog(cx) {
                Some(Dialog::SwitchAccount(d)) => Some(read(d)),
                _ => None,
            }
        })
    }

    fn answer(root: &Entity<Root>, cx: &mut VisualTestContext, wire: &Value, result: Value) {
        let event = hub_event(json!({
            "type": "command.result", "requestId": wire["requestId"], "machine": "m1", "result": result
        }));
        root.update(cx, |root, cx| root.ws_event(event, cx));
        draw(root, cx);
    }

    // 「Canary では、Claude Code のセッションの入力欄の『＋』に『アカウントを切り替え』が出る」 (Gasho has no such module:
    // [`crate::ui::trial`]'s tests)
    #[gpui::test]
    fn the_plus_has_the_item(app: &mut TestAppContext) {
        let (root, cx, _next) = window(app, session(json!({})), json!({}));
        click(&root, cx, "plus-menu-button");
        assert!(drawn(cx, "plus-switch-account"));
        assert_eq!(item(&root, cx).and_then(|i| i.disabled), None);
    }

    // 「古い gasho-daemon では、『アカウントを切り替え』が出ない」
    #[gpui::test]
    fn an_older_gasho_daemon_is_offered_no_item(app: &mut TestAppContext) {
        let (root, cx, _next) = window(app, session(json!({})), json!({"canSwitchAccount": null}));
        draw(&root, cx);
        assert!(item(&root, cx).is_none());
        assert!(!drawn(cx, "plus-menu-button"));
    }

    // 「ターンの最中は、『アカウントを切り替え』が押せず、理由が出る」
    #[gpui::test]
    fn mid_turn_the_item_cannot_be_chosen_and_says_why(app: &mut TestAppContext) {
        let (root, cx, _next) = window(app, session(json!({"status": "busy"})), json!({}));
        assert_eq!(
            item(&root, cx).and_then(|i| i.disabled).as_deref(),
            Some(&*i18n::text(IN_TURN))
        );
        click(&root, cx, "plus-menu-button");
        click(&root, cx, "plus-switch-account");
        assert!(dialog(&root, cx, |_| ()).is_none(), "nothing opens");
    }

    // 「アカウントを選んで確定すると、同じセッションが、選んだアカウントで続く」: session.switchAccount with the
    // session and the account picked; while it switches, the dialog stays; done, it closes.
    #[gpui::test]
    fn switching_sends_the_session_and_the_account_picked_and_closes_once_done(app: &mut TestAppContext) {
        let (root, cx, next) = window(app, session(json!({})), json!({}));
        click(&root, cx, "plus-menu-button");
        click(&root, cx, "plus-switch-account");
        assert_eq!(dialog(&root, cx, |d| d.account.clone()), Some(Some("work".to_owned())));
        assert!(drawn(cx, "switch-account-about"));
        assert!(!drawn(cx, "switch-account-target-home"), "not the session's own");
        click(&root, cx, "switch-account-confirm");
        let wire = next();
        assert_eq!(wire["type"], "session.switchAccount");
        assert_eq!(wire["machine"], "m1");
        assert_eq!(wire["sessionId"], "s1");
        assert_eq!(wire["account"], "work");
        assert_eq!(dialog(&root, cx, |d| d.busy.is_some()), Some(true));
        root.update(cx, |root, cx| root.close_modal(cx));
        assert!(dialog(&root, cx, |_| ()).is_some(), "it stays while it switches");
        answer(&root, cx, &wire, json!({"ok": true}));
        assert!(dialog(&root, cx, |_| ()).is_none());
    }

    // gasho-daemon refuses what the screen cannot see: the dialog stays open with its reason, and can be pressed again.
    #[gpui::test]
    fn when_gasho_daemon_cannot_switch_the_dialog_stays_with_its_reason(app: &mut TestAppContext) {
        let (root, cx, next) = window(app, session(json!({})), json!({}));
        click(&root, cx, "plus-menu-button");
        click(&root, cx, "plus-switch-account");
        click(&root, cx, "switch-account-confirm");
        let wire = next();
        let why = "セッションの中で予約した作業があります。終わるか取り消してから切り替えてください。";
        answer(&root, cx, &wire, json!({"ok": false, "error": why}));
        assert_eq!(
            dialog(&root, cx, |d| (d.busy.is_some(), d.error.clone())),
            Some((false, Some(why.into())))
        );
        assert!(drawn(cx, "switch-account-error"));
    }

    // Unanswered, it says so after the time gasho-web waits too.
    #[gpui::test]
    fn unanswered_it_says_so(app: &mut TestAppContext) {
        let (root, cx, next) = window(app, session(json!({})), json!({}));
        click(&root, cx, "plus-menu-button");
        click(&root, cx, "plus-switch-account");
        click(&root, cx, "switch-account-confirm");
        next();
        cx.executor().advance_clock(WAIT);
        cx.run_until_parked();
        assert_eq!(
            dialog(&root, cx, |d| (d.busy.is_some(), d.error.clone())),
            Some((false, Some(i18n::text("common-no-reply").into())))
        );
    }

    /// `keys` pressed one after another, and the control of the dialog that has the focus then.
    fn press(root: &Entity<Root>, cx: &mut VisualTestContext, keys: &str) -> Option<Control> {
        for key in keys.split(' ') {
            cx.simulate_keystrokes(key);
            draw(root, cx);
        }
        cx.update(|window, cx| {
            let mut controls = root.read(cx).dialog_focus.controls.iter();
            controls
                .find(|(_, focus)| focus.handle.is_focused(window))
                .map(|(control, _)| control.clone())
        })
    }

    // 4rtofl/Gasho.Epic#1236, 3-22: gasho-web's radio buttons, a browser's: Tab comes to the accounts once, at the one
    // picked, and ↑↓ pick the one before or after it, round the ends. Only 「切り替える」 switches.
    #[gpui::test]
    fn the_accounts_are_one_stop_and_the_arrows_pick_among_them(app: &mut TestAppContext) {
        let accounts = json!({"accounts": {"claude": {"accounts": [
            {"id": "home", "status": "available", "email": "home@example.com", "default": true},
            {"id": "work", "status": "available", "email": "work@example.com", "default": false},
            {"id": "side", "status": "available", "email": "side@example.com", "default": false}
        ]}}});
        let (root, cx, next) = window(app, session(json!({})), accounts);
        click(&root, cx, "plus-menu-button");
        click(&root, cx, "plus-switch-account");
        let picked = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            dialog(root, cx, |d| (d.account.clone(), d.busy.is_some() || d.error.is_some()))
        };
        let one = |account: &str| Some((Some(account.to_owned()), false));
        assert_eq!(picked(&root, cx), one("work"));
        for (key, account) in [
            ("down", "side"),
            ("down", "work"),
            ("up", "side"),
            ("up", "work"),
            ("down", "side"),
        ] {
            assert_eq!(press(&root, cx, key), Some(Control::Choices(0)), "{key}");
            assert_eq!(picked(&root, cx), one(account), "{key}");
        }
        press(&root, cx, "enter space");
        assert_eq!(picked(&root, cx), one("side"), "nothing is sent");

        assert_eq!(press(&root, cx, "tab"), Some(Control::Cancel));
        assert_eq!(press(&root, cx, "tab"), Some(Control::Confirm));
        assert_eq!(press(&root, cx, "tab"), Some(Control::Choices(0)));
        press(&root, cx, "shift-tab enter");
        assert_eq!(next()["account"], "side");
    }

    // 8-16: closed, the focus goes back to the 「＋」 it was opened from (gasho-web's `lib/focus-back.ts`).
    #[gpui::test]
    fn closed_it_gives_the_focus_back_to_the_plus(app: &mut TestAppContext) {
        let (root, cx, _next) = window(app, session(json!({})), json!({}));
        click(&root, cx, "plus-menu-button");
        click(&root, cx, "plus-switch-account");
        let on_plus = |cx: &mut VisualTestContext| {
            cx.update(|window, cx| root.read(cx).composer.read(cx).toolbar_focus.attach.is_focused(window))
        };
        assert!(!on_plus(cx), "the keys are the dialog's");
        press(&root, cx, "escape");
        assert!(dialog(&root, cx, |_| ()).is_none());
        assert!(on_plus(cx));
        let ringed = cx.update(|window, cx| {
            egpui::focus::is_focus_visible(&root.read(cx).composer.read(cx).toolbar_focus.attach, window, cx)
        });
        assert!(ringed, "closed by a key, the button shows its ring");
    }
}
