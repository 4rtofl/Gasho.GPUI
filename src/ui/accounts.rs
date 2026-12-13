use std::collections::HashMap;
use std::time::Duration;

use gasho_gpui::state::{
    AccountLogin, AgentAccount, AgentAccounts, CLAUDE, CODEX, ClientToHub, CommandResult, MachineInfo, Machines,
    SessionStatus, agent_name, display_name,
};
use gasho_gpui::usage::account_usage_line;
use gpui::{
    AnyElement, ClipboardItem, Context, ElementId, Entity, FontWeight, SharedString, Subscription, Window, div,
    prelude::*, px, rgb,
};

use super::anim::{self, Slots};
use super::input::{InputEvent, TextInput};
use super::scrollbar::ScrollbarsExt;
use super::theme::{
    DESTRUCTIVE, EMERALD, FOREGROUND, MUTED_FG, RADIUS_MD, RADIUS_XL, SURFACE, TwShadow, TwText, border, command_line,
    quiet_button,
};
use super::{Link, Live, Root, Screen, sidebar};

const AGENTS: [&str; 2] = [CLAUDE, CODEX];
const NO_REPLY: &str = "応答がありませんでした。";

#[derive(Default)]
pub(super) struct Accounts {
    pub open: bool,
    machines: HashMap<String, HashMap<&'static str, AgentUi>>,
}

#[derive(Default)]
struct AgentUi {
    pending: Option<(String, Operation)>,
    notice: Option<Result<String, String>>,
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
    Logout {
        account: String,
        in_use: Vec<String>,
    },
    Switch(String),
}

impl Operation {
    fn timeout(&self) -> Duration {
        Duration::from_secs(match self {
            Self::Start(_) => 25,
            Self::Code(_) => 45,
            Self::Switch(_) | Self::Logout { .. } => 75,
            Self::Cancel(_) => 30,
        })
    }

    fn busy_label(&self) -> &'static str {
        match self {
            Self::Start(_) => "ログインを準備しています…",
            Self::Code(_) => "コードを送信しています…",
            Self::Cancel(_) => "ログインを取り消しています…",
            Self::Logout { .. } => "ログアウトしています…",
            Self::Switch(_) => "既定のアカウントを切り替えています…",
        }
    }
}

impl AgentUi {
    fn clear_login(&mut self) {
        self.login = None;
        self.code = None;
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
            if self.pending.is_none() {
                self.notice = Some(if count > login.count {
                    Ok("ログインしました。".into())
                } else {
                    Err(login.info.error.clone().unwrap_or_else(|| {
                        "ログインが終了しました。有効期限が切れたか、別の画面で取り消されました。".into()
                    }))
                });
            }
            self.clear_login();
        }
    }

    fn finish(&mut self, operation: Operation, result: &CommandResult, count: usize) {
        if let Operation::Logout { account, .. } = &operation
            && !result.in_use.is_empty()
        {
            self.confirm = Some(Operation::Logout {
                account: account.clone(),
                in_use: result.in_use.clone(),
            });
            return;
        }
        if !result.ok {
            self.notice = Some(Err(result
                .error
                .clone()
                .unwrap_or_else(|| "操作に失敗しました。".into())));
            return;
        }
        let done = match operation {
            Operation::Start(before) => {
                if self.login.is_some() {
                    return;
                }
                if count > before {
                    "ログインしました。"
                } else if let Some(info) = &result.login {
                    self.login = Some(LoginProgress {
                        info: info.clone(),
                        count: before,
                        reported: false,
                    });
                    return;
                } else {
                    self.notice = Some(Err("認証のページを取得できませんでした。".into()));
                    return;
                }
            }
            Operation::Code(ref id) | Operation::Cancel(ref id) => {
                if self.login.as_ref().is_some_and(|l| l.info.login_id == *id) {
                    self.finished_login = Some(id.clone());
                    self.clear_login();
                }
                if matches!(operation, Operation::Code(_)) {
                    "ログインしました。"
                } else {
                    "ログインを取り消しました。"
                }
            }
            Operation::Logout { .. } => "ログアウトしました。",
            Operation::Switch(_) => "既定のアカウントを切り替えました。新しく始めるセッションから使います。",
        };
        let mut done = done.to_owned();
        if let Some(turns) = result.stopped_turns.filter(|&n| n > 0) {
            done.push_str(&format!("Codex のターンが {turns} 個止まりました。"));
        }
        self.notice = Some(Ok(done));
    }
}

impl Accounts {
    pub fn inputs(&self) -> impl Iterator<Item = &Entity<TextInput>> {
        self.machines
            .values()
            .flat_map(|agents| agents.values())
            .filter_map(|row| row.code.as_ref().map(|code| &code.field))
            .filter(|_| self.open)
    }

    pub fn sync(&mut self, machines: &[MachineInfo]) {
        self.machines.retain(|id, _| machines.iter().any(|m| m.id == *id));
        for machine in machines.iter().filter(|m| m.connected && m.can_manage_accounts) {
            for agent in AGENTS {
                let known = machine.agent_accounts(agent);
                if known.is_some() || self.machines.get(&machine.id).is_some_and(|m| m.contains_key(agent)) {
                    self.machines
                        .entry(machine.id.clone())
                        .or_default()
                        .entry(agent)
                        .or_default()
                        .sync(known);
                }
            }
        }
    }

    pub fn connection_lost(&mut self) {
        for row in self.machines.values_mut().flat_map(|agents| agents.values_mut()) {
            if row.pending.take().is_some() {
                row.notice = Some(Err("Gasho サーバーとの接続が切れました。".into()));
            }
            row.code = None;
            row.confirm = None;
        }
    }

    pub fn result(&mut self, machines: &[MachineInfo], machine: &str, id: &str, result: &CommandResult) {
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
                break;
            }
        }
    }

    pub fn prepare_inputs(&mut self, cx: &mut Context<Root>) {
        if !self.open {
            return;
        }
        for (machine, agents) in &mut self.machines {
            for (&agent, row) in agents {
                if let Some(login) = &row.login
                    && login.info.needs_code
                    && row.code.is_none()
                {
                    let field = cx.new(|cx| TextInput::new(false, "", "コード", cx).code());
                    let machine = machine.clone();
                    let id = login.info.login_id.clone();
                    let submit = cx.subscribe(&field, move |root, _, event, cx| {
                        if matches!(event, InputEvent::Submit) {
                            root.send_account(&machine, agent, Operation::Code(id.clone()), cx);
                        }
                    });
                    row.code = Some(CodeInput { field, _submit: submit });
                }
            }
        }
    }
}

fn agent_status<'a>(machine: &'a MachineInfo, agent: &str) -> Option<&'a str> {
    machine
        .agent_accounts(agent)
        .and_then(|a| a.accounts.iter().find(|a| a.is_default))
        .map(|a| a.status.as_str())
        .or_else(|| machine.agents.get(agent).map(|a| a.status.as_str()))
}

pub(super) fn needs_login(machines: &[MachineInfo]) -> bool {
    machines.iter().any(|m| {
        m.connected
            && AGENTS
                .iter()
                .any(|agent| agent_status(m, agent) == Some("loginRequired"))
    })
}

fn status_label(status: Option<&str>) -> &'static str {
    match status {
        Some("available") => "ログイン済み",
        Some("loginRequired") => "要ログイン",
        _ => "ログイン状態は不明です",
    }
}

pub(super) fn account_name(account: &AgentAccount) -> &str {
    account.email.as_deref().unwrap_or(if account.id == "home" {
        "この機械の既存のログイン"
    } else {
        "アドレスの分からないアカウント"
    })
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
    pub(super) fn toggle_accounts(&mut self, cx: &mut Context<Self>) {
        if self.accounts.open {
            self.close_accounts(cx);
        } else {
            self.accounts.open = true;
            if let Screen::Connected(live) = &mut self.screen {
                live.read_account_usage(None);
            }
            cx.notify();
        }
    }

    pub(super) fn close_accounts(&mut self, cx: &mut Context<Self>) {
        self.accounts.open = false;
        for row in self
            .accounts
            .machines
            .values_mut()
            .flat_map(|agents| agents.values_mut())
        {
            row.code = None;
            row.confirm = None;
        }
        cx.notify();
    }

    fn confirm_account(&mut self, machine: &str, agent: &'static str, operation: Operation, cx: &mut Context<Self>) {
        let row = self
            .accounts
            .machines
            .entry(machine.to_owned())
            .or_default()
            .entry(agent)
            .or_default();
        row.confirm = Some(operation);
        row.notice = None;
        cx.notify();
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
        let row = self
            .accounts
            .machines
            .entry(machine.to_owned())
            .or_default()
            .entry(agent)
            .or_default();
        if row.pending.is_some() {
            return;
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
                let Some(field) = &row.code else { return };
                let field = field.field.read(cx);
                let code = field.text().trim();
                if code.is_empty() || field.is_composing() {
                    return;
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
            Operation::Logout { account, in_use } => ClientToHub::AccountLogout {
                request_id,
                machine: target,
                agent,
                account: account.clone(),
                force: (!in_use.is_empty()).then_some(true),
            },
            Operation::Switch(account) => ClientToHub::AccountDefaultSet {
                request_id,
                machine: target,
                agent,
                account: account.clone(),
            },
        };
        row.confirm = None;
        row.notice = None;
        match live.send(&message) {
            Ok(()) => {
                let wait = operation.timeout();
                row.pending = Some((id.clone(), operation));
                if let ClientToHub::AccountLoginCode { .. } = message
                    && let Some(field) = &row.code
                {
                    field.field.update(cx, |field, cx| field.set_text("", cx));
                }
                let machine = machine.to_owned();
                cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(wait).await;
                    this.update(cx, |this, cx| {
                        if let Screen::Connected(live) = &this.screen {
                            this.accounts.result(
                                &live.machines.list,
                                &machine,
                                &id,
                                &CommandResult {
                                    error: Some(NO_REPLY.into()),
                                    ..Default::default()
                                },
                            );
                            cx.notify();
                        }
                    })
                    .ok();
                })
                .detach();
            }
            Err(error) => row.notice = Some(Err(error.to_string())),
        }
        cx.notify();
    }
}

pub(super) fn render(root: &Root, live: &Live, window: &Window, cx: &Context<Root>) -> AnyElement {
    let window_size = window.viewport_size();
    let sidebar_width = px(if root.sidebar.collapsed {
        sidebar::COLLAPSED
    } else {
        root.sidebar.width
    });
    let width = px(424.).min((window_size.width - px(24.)).max(px(0.)));
    let left = (sidebar_width + px(8.)).min(window_size.width - width - px(12.));
    let height = px(576.).min((window_size.height - px(68.)).max(px(0.)));
    let mut machines: Vec<_> = live.machines.list.iter().collect();
    machines.sort_by_key(|m| !m.connected);
    let layer = &root.parts.overlays_motion;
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
                .bottom(px(52.))
                .w(width)
                .h(height)
                .flex()
                .flex_col()
                .rounded(px(RADIUS_XL))
                .border_1()
                .border_color(border())
                .bg(rgb(SURFACE))
                .shadow(TwShadow::Xl.layers())
                .on_click(|_, _, cx| cx.stop_propagation())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .p_3()
                        .child(div().font_weight(FontWeight::SEMIBOLD).child("アカウント"))
                        .child(
                            quiet_button("close", "閉じる", true)
                                .on_click(cx.listener(|this, _, _, cx| this.close_accounts(cx))),
                        ),
                )
                .child(
                    div()
                        .id("account-list")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .px_3()
                        .pb_3()
                        .when(machines.is_empty(), |b| {
                            b.child(if live.machines.received {
                                "working server がまだありません。"
                            } else {
                                "working server の一覧を待っています…"
                            })
                        })
                        .children(machines.into_iter().map(|m| {
                            div()
                                .id(SharedString::from(m.id.clone()))
                                .flex_none()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .p_3()
                                .rounded(px(RADIUS_MD))
                                .border_1()
                                .border_color(border())
                                .child(
                                    div()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(m.name.clone())
                                        .when(!m.connected, |b| {
                                            b.child(div().tw_text_xs().text_color(rgb(MUTED_FG)).child("オフライン"))
                                        }),
                                )
                                .children(AGENTS.map(|agent| {
                                    render_agent(
                                        m,
                                        &live.machines,
                                        agent,
                                        root.accounts.machines.get(&m.id).and_then(|agents| agents.get(agent)),
                                        m.connected && m.can_manage_accounts && matches!(live.link, Link::Online),
                                        layer,
                                        cx,
                                    )
                                }))
                                .when(!m.can_manage_accounts && m.connected, |b| {
                                    b.child(
                                        div()
                                            .tw_text_xs()
                                            .text_color(rgb(MUTED_FG))
                                            .child("この gasho-daemon は画面からのアカウント管理に対応していません。"),
                                    )
                                })
                        }))
                        .scrollbars(),
                ),
        )
        .into_any_element()
}

fn render_agent(
    machine: &MachineInfo,
    machines: &Machines,
    agent: &'static str,
    ui: Option<&AgentUi>,
    online: bool,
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
    let enabled = online && pending.is_none();
    let can_edit = enabled && login.is_none() && confirm.is_none() && ui.is_none_or(|row| row.finished_login.is_none());
    let status = agent_status(machine, agent);
    let send = |operation: Operation| {
        let id = machine.id.clone();
        cx.listener(move |this, _: &gpui::ClickEvent, _, cx| this.send_account(&id, agent, operation.clone(), cx))
    };
    let ask = |operation: Operation| {
        let id = machine.id.clone();
        cx.listener(move |this, _: &gpui::ClickEvent, _, cx| this.confirm_account(&id, agent, operation.clone(), cx))
    };
    div()
        .id(agent)
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(div().flex_1().child(agent_name(agent)))
                .when(
                    machine.can_manage_accounts
                        && login.is_none()
                        && (known.is_some() || machine.agents.contains_key(agent)),
                    |b| {
                        let label = if accounts.iter().any(|a| a.status == "available") {
                            "アカウントを追加"
                        } else {
                            "ログイン"
                        };
                        b.child(
                            quiet_button("start", label, can_edit)
                                .when(doing(|op| matches!(op, Operation::Start(_))), |b| {
                                    spinning(b, "start-spin", layer)
                                })
                                .when(can_edit, |b| b.on_click(send(Operation::Start(accounts.len())))),
                        )
                    },
                ),
        )
        .child(div().tw_text_xs().text_color(rgb(MUTED_FG)).child(status_label(status)))
        .when(!machine.can_manage_accounts && status == Some("loginRequired"), |b| {
            b.child(
                div()
                    .tw_text_xs()
                    .child("working server でこのコマンドを実行してください。"),
            )
            .child(command_line(
                "cli",
                if agent == CLAUDE {
                    "claude auth login"
                } else {
                    "codex login"
                }
                .into(),
            ))
        })
        .children(accounts.into_iter().map(|a| {
            let switch = Operation::Switch(a.id.clone());
            let usage = machine
                .can_read_account_usage
                .then(|| account_usage_line(machines.usage_of(&machine.id, agent, Some(&a.id)), agent))
                .flatten();
            div()
                .id(SharedString::from(a.id.clone()))
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(div().truncate().child(account_name(a).to_owned()))
                        .child(
                            div().tw_text_xs().text_color(rgb(MUTED_FG)).child(
                                [
                                    a.is_default.then_some("既定"),
                                    a.plan.as_deref(),
                                    (a.status != "available").then(|| status_label(Some(&a.status))),
                                ]
                                .into_iter()
                                .flatten()
                                .collect::<Vec<_>>()
                                .join(" · "),
                            ),
                        )
                        .children(usage.map(|usage| {
                            div().tw_text_xs().tabular_nums().text_color(rgb(MUTED_FG)).child(usage)
                        })),
                )
                .when(!a.is_default && a.status == "available", |b| {
                    let switching = pending.is_some_and(|(_, op)| matches!(op, Operation::Switch(id) if *id == a.id));
                    let button = quiet_button("default", "既定にする", can_edit)
                        .when(switching, |b| spinning(b, "default-spin", layer));
                    b.child(button.when(can_edit, |b| {
                        if codex_turns(machine, agent) > 0 {
                            b.on_click(ask(switch))
                        } else {
                            b.on_click(send(switch))
                        }
                    }))
                })
                .when(a.status != "loginRequired", |b| {
                    b.child(
                        quiet_button("logout", "ログアウト", can_edit)
                            .when(can_edit, |b| {
                                b.on_click(ask(Operation::Logout {
                                    account: a.id.clone(),
                                    in_use: vec![],
                                }))
                            }),
                    )
                })
        }))
        .when_some(login, |b, l| {
            let url = l
                .url
                .parse::<tungstenite::http::Uri>()
                .ok()
                .filter(|u| u.scheme_str() == Some("https") && u.host().is_some());
            let code = ui.and_then(|r| r.code.as_ref()).map(|code| code.field.clone());
            let invalid_url = url.is_none();
            b.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .p_2()
                    .rounded(px(RADIUS_MD))
                    .border_1()
                    .border_color(border())
                    .when_some(url, |b, url| {
                        let url = url.to_string();
                        let copy = url.clone();
                        b.child(
                            div()
                                .flex()
                                .gap_2()
                                .child(
                                    quiet_button("auth-page", "認証のページを開く", enabled)
                                        .when(enabled, |b| b.on_click(move |_, _, cx| cx.open_url(&url))),
                                )
                                .child(quiet_button("copy-url", "URL をコピー", enabled).when(enabled, |b| {
                                    b.on_click(move |_, _, cx| {
                                        cx.write_to_clipboard(ClipboardItem::new_string(copy.clone()));
                                    })
                                })),
                        )
                    })
                    .when(invalid_url, |b| {
                        b.child(
                            div()
                                .tw_text_xs()
                                .text_color(rgb(DESTRUCTIVE))
                                .child("認証ページの URL が正しくありません。"),
                        )
                    })
                    .when_some(l.user_code.as_ref(), |b, code| {
                        b.child(div().tw_text_xs().child("認証ページで次のコードを入力してください。"))
                            .child(command_line("device-code", code.clone()))
                    })
                    .when_some(code, |b, field| {
                        b.child(div().tw_text_xs().child("認証ページに出たコードを貼り付けてください。"))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(div().flex_1().min_w_0().child(field))
                                    .child(
                                        quiet_button("send-code", "送る", enabled)
                                            .when(doing(|op| matches!(op, Operation::Code(_))), |b| {
                                                spinning(b, "send-code-spin", layer)
                                            })
                                            .when(enabled, |b| b.on_click(send(Operation::Code(l.login_id.clone())))),
                                    ),
                            )
                    })
                    .when(!l.needs_code && l.error.is_none(), |b| {
                        b.child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.))
                                .tw_text_xs()
                                .child(
                                    anim::spinner("waiting-spin", "loader-circle", 12., rgb(FOREGROUND)).over(layer),
                                )
                                .child("ログインが終わるのを待っています…"),
                        )
                    })
                    .when(l.error.is_some() && ui.is_none_or(|r| r.notice.is_none()), |b| {
                        b.child(
                            div()
                                .tw_text_xs()
                                .text_color(rgb(DESTRUCTIVE))
                                .child(l.error.clone().unwrap_or_default()),
                        )
                    })
                    .child(
                        div().flex().justify_end().child(
                            quiet_button("cancel-login", "取り消す", enabled)
                                .when(doing(|op| matches!(op, Operation::Cancel(_))), |b| {
                                    spinning(b, "cancel-login-spin", layer)
                                })
                                .when(enabled, |b| b.on_click(send(Operation::Cancel(l.login_id.clone())))),
                        ),
                    ),
            )
        })
        .when_some(confirm, |b, operation| {
            let id = machine.id.clone();
            let (text, label) = match operation {
                Operation::Switch(_) => (
                    format!(
                        "切り替えると実行中の Codex のターンが {} 個止まります。切り替えますか？",
                        codex_turns(machine, agent)
                    ),
                    "切り替える",
                ),
                Operation::Logout { account: id, in_use } => {
                    let account = known.and_then(|a| a.accounts.iter().find(|a| a.id == *id));
                    let name = account.map_or("このアカウント", account_name);
                    let mut text = if in_use.is_empty() {
                        format!("{name} をログアウトしますか？")
                    } else {
                        let sessions = in_use
                            .iter()
                            .map(|id| {
                                machine
                                    .sessions
                                    .iter()
                                    .find(|s| s.session_id == *id)
                                    .map_or_else(|| id.chars().take(8).collect(), display_name)
                            })
                            .collect::<Vec<_>>()
                            .join("、");
                        format!("{name} は、動いているか休止しているセッション（{sessions}）が使っています。それでもログアウトしますか？")
                    };
                    if account.is_some_and(|a| a.is_default && a.id != "home") {
                        text.push_str("既定はこの機械の既存のログインに戻ります。");
                        let turns = codex_turns(machine, agent);
                        if turns > 0 {
                            text.push_str(&format!("実行中の Codex のターンが {turns} 個止まります。"));
                        }
                    }
                    (text, "ログアウトする")
                }
                _ => unreachable!(),
            };
            b.child(div().tw_text_xs().child(text)).child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(
                        quiet_button("dismiss", "やめる", true).on_click(cx.listener(move |this, _, _, cx| {
                            if let Some(row) = this.accounts.machines.get_mut(&id).and_then(|rows| rows.get_mut(agent))
                            {
                                row.confirm = None;
                            }
                            cx.notify();
                        })),
                    )
                    .child(
                        quiet_button("confirm", label, enabled).when(enabled, |b| b.on_click(send(operation.clone()))),
                    ),
            )
        })
        .when_some(pending, |b, (_, op)| {
            b.child(div().tw_text_xs().text_color(rgb(FOREGROUND)).child(op.busy_label()))
        })
        .when_some(ui.and_then(|row| row.notice.as_ref()), |b, notice| {
            let (text, color) = match notice {
                Ok(text) => (text, EMERALD),
                Err(text) => (text, DESTRUCTIVE),
            };
            b.child(div().tw_text_xs().text_color(rgb(color)).child(text.clone()))
        })
}

/// `button`, disabled while what it does goes on, with a `LoaderCircle` turning before what it says (`size-3
/// animate-spin`).
fn spinning<B: Styled + ParentElement>(button: B, id: impl Into<ElementId>, layer: &Slots) -> B {
    button
        .flex_row_reverse()
        .child(anim::spinner(id, "loader-circle", 12., anim::dimmed(FOREGROUND)).over(layer))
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
        let mut accounts = Accounts::default();
        accounts.sync(&machines);
        accounts
            .machines
            .get_mut("first")
            .unwrap()
            .get_mut(CODEX)
            .unwrap()
            .pending = Some(("switch".into(), Operation::Switch("other".into())));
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

        row.pending = Some(("retry".into(), Operation::Switch("other".into())));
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
            "既定のアカウントを切り替えました。新しく始めるセッションから使います。Codex のターンが 2 個止まりました。"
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
            in_use,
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
        let Some(Operation::Logout { account, in_use }) = &row.confirm else {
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
        assert_eq!(row.notice, Some(Ok("ログアウトしました。".into())));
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
        assert_eq!(row.notice, failed.error.map(Err));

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
}
