use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use gasho_gpui::{
    bulk_update::{self, UpdateAll, UpdateTarget, version_key},
    hub::{self, DeviceInfo, PairingCode},
    state::{AgentStateLine, ClientToHub, CommandResult, DbWriteFailure, LatestVersions, UpdateInfo},
    usage::{db_write_warning, now_ms, relative_time},
};
use gpui::{
    AnyElement, Context, Div, ElementId, Entity, Focusable, FontWeight, PromptButton, PromptLevel, SharedString,
    Stateful, Subscription, Task, Window, div, prelude::*, px, rgb, rgba,
};

use super::{
    Link, Live, Root, Route, Screen,
    icons::icon,
    input::{InputEvent, TextInput},
    theme::{
        AMBER, BACKGROUND, CARD, DESTRUCTIVE, EMERALD, FOREGROUND, MONO, MUTED_FG, RADIUS_2XL, RADIUS_MD, RADIUS_XL,
        SUBTLE_FG, border, border_hover, button, command_line, danger_button, edge, soft,
    },
};

const DAEMON_INSTALL: &str = "curl -fsSL https://gasho.4rtofl.org/daemon/install.sh | sh";
const HUB_INSTALL: &str = "npx @4rtofl/gasho-hub@latest service install";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Sort {
    Name,
    Kind,
    Created,
    Seen,
}

struct Rename {
    id: String,
    input: Entity<TextInput>,
    _submit: Subscription,
}

enum DeviceRequest {
    List,
    Pairing,
    Rename { id: String, name: String },
    Revoke(String),
}

struct DeviceHttp {
    listing: bool,
    _task: Task<()>,
}

impl DeviceHttp {
    fn blocks(&self, request: &DeviceRequest) -> bool {
        !self.listing || matches!(request, DeviceRequest::List)
    }
}

enum DeviceReply {
    List(Vec<DeviceInfo>),
    Pairing(PairingCode),
    Changed,
}

pub(super) struct Devices {
    search: Entity<TextInput>,
    rows: Option<Vec<DeviceInfo>>,
    code: Option<PairingCode>,
    error: Option<String>,
    http: Option<DeviceHttp>,
    reload: bool,
    clock: Option<Task<()>>,
    rename: Option<Rename>,
    sort: Sort,
    reverse: bool,
    pending: HashMap<String, (UpdateTarget, f64)>,
    started: HashMap<Option<String>, String>,
    /// 「すべて更新」: the run under way, or the last one, whose failures the rows keep saying until the next.
    all: Option<UpdateAll>,
}

impl Devices {
    pub(super) fn new(cx: &mut Context<Root>) -> Self {
        let search = cx.new(|cx| TextInput::new(false, "", "検索…", cx).bare());
        cx.observe(&search, |_, _, cx| cx.notify()).detach();
        Self {
            search,
            rows: None,
            code: None,
            error: None,
            http: None,
            reload: false,
            clock: None,
            rename: None,
            sort: Sort::Created,
            reverse: false,
            pending: HashMap::new(),
            started: HashMap::new(),
            all: None,
        }
    }

    pub(super) fn connection_lost(&mut self) {
        self.pending.clear();
        self.all = None;
    }

    /// Leaving the screen: the one being updated goes on, the rest are not started.
    pub(super) fn leave(&mut self) {
        if let Some(all) = &mut self.all {
            all.cancel();
        }
    }

    fn updating_all(&self) -> bool {
        self.all.as_ref().is_some_and(|all| !all.is_finished())
    }

    pub(super) fn inputs(&self) -> impl Iterator<Item = &Entity<TextInput>> {
        std::iter::once(&self.search).chain(self.rename.as_ref().map(|rename| &rename.input))
    }

    fn change_sort(&mut self, sort: Sort) {
        self.reverse = self.sort == sort && !self.reverse;
        self.sort = sort;
    }

    fn update_pending(&self, machine: Option<&str>) -> bool {
        self.pending
            .values()
            .any(|(target, _)| target.machine.as_deref() == machine)
    }
}

impl Root {
    pub(super) fn devices_open(&self) -> bool {
        matches!(&self.screen, Screen::Connected(live) if live.route == Route::Devices)
    }

    pub(super) fn devices_reset(&mut self, cx: &mut Context<Self>) {
        self.devices = Devices::new(cx);
    }

    pub(super) fn devices_reload(&mut self, cx: &mut Context<Self>) {
        if !self.devices_open() || self.task.is_some() {
            return;
        }
        if self.devices.clock.is_none() {
            let executor = cx.background_executor().clone();
            self.devices.clock = Some(cx.spawn(async move |this, cx| {
                loop {
                    executor.timer(Duration::from_secs(1)).await;
                    let keep = this.update(cx, |this, cx| {
                        if !this.devices_open() && this.devices.pending.is_empty() {
                            this.devices.clock = None;
                            return false;
                        }
                        let now = now_ms();
                        let pending = this.devices.pending.len();
                        this.devices.pending.retain(|_, (_, at)| now - *at < 20_000.);
                        if this.devices.pending.len() != pending {
                            this.devices.error = Some("更新の開始を確認できませんでした。".into());
                        }
                        if pending > 0 || this.devices_open() {
                            cx.notify();
                        }
                        true
                    });
                    if !matches!(keep, Ok(true)) {
                        break;
                    }
                }
            }));
        }
        if self.devices.http.is_some() {
            self.devices.reload = true;
        } else {
            self.device_request(DeviceRequest::List, cx);
        }
    }

    fn device_request(&mut self, request: DeviceRequest, cx: &mut Context<Self>) {
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        if self.task.is_some() || self.devices.http.as_ref().is_some_and(|http| http.blocks(&request)) {
            return;
        }
        // The blocking GET can still finish, but its result could be stale after this action.
        if self.devices.http.take().is_some() {
            self.devices.reload = true;
        }
        let listing = matches!(request, DeviceRequest::List);
        let server = live.connected.server.clone();
        let device = live.connected.device.clone();
        let agent = self.agent.clone();
        self.devices.error = None;
        let work = cx.background_executor().spawn(async move {
            match request {
                DeviceRequest::List => hub::list_devices(&agent, &server, &device).map(DeviceReply::List),
                DeviceRequest::Pairing => hub::create_pairing_code(&agent, &server, &device).map(DeviceReply::Pairing),
                DeviceRequest::Rename { id, name } => {
                    hub::rename_device(&agent, &server, &device, &id, &name).map(|()| DeviceReply::Changed)
                }
                DeviceRequest::Revoke(id) => {
                    hub::revoke_device(&agent, &server, &device, &id).map(|()| DeviceReply::Changed)
                }
            }
        });
        let task = cx.spawn(async move |this, cx| {
            let result = work.await;
            this.update(cx, |this, cx| {
                this.devices.http = None;
                let reload = std::mem::take(&mut this.devices.reload) || matches!(result, Ok(DeviceReply::Changed));
                if reload {
                    this.devices_reload(cx);
                }
                match result {
                    Ok(DeviceReply::List(rows)) => this.devices.rows = Some(rows),
                    Ok(DeviceReply::Pairing(code)) => this.devices.code = Some(code),
                    Ok(DeviceReply::Changed) => this.devices.rename = None,
                    Err(error) => this.devices.error = Some(error.to_string()),
                }
                cx.notify();
            })
            .ok();
        });
        self.devices.http = Some(DeviceHttp { listing, _task: task });
        cx.notify();
    }

    fn begin_device_rename(&mut self, id: &str, name: &str, window: &mut Window, cx: &mut Context<Self>) {
        let input = cx.new(|cx| TextInput::new(false, name, "新しい名前", cx));
        let submit = cx.subscribe(&input, |this, _, event, cx| {
            if matches!(event, InputEvent::Submit) {
                this.save_device_name(cx);
            }
        });
        window.focus(&input.read(cx).focus_handle(cx));
        self.devices.rename = Some(Rename {
            id: id.to_owned(),
            input,
            _submit: submit,
        });
        cx.notify();
    }

    fn save_device_name(&mut self, cx: &mut Context<Self>) {
        let Some(rename) = &self.devices.rename else {
            return;
        };
        let input = rename.input.read(cx);
        let name = input.text().trim();
        if !input.is_composing() && !name.is_empty() {
            if self
                .devices
                .rows
                .iter()
                .flatten()
                .any(|d| d.id == rename.id && d.name == name)
            {
                self.devices.rename = None;
                cx.notify();
            } else {
                self.device_request(
                    DeviceRequest::Rename {
                        id: rename.id.clone(),
                        name: name.to_owned(),
                    },
                    cx,
                );
            }
        }
    }

    pub(super) fn cancel_device_rename(&mut self, cx: &mut Context<Self>) -> bool {
        if self.devices.rename.take().is_none() {
            return false;
        }
        cx.notify();
        true
    }

    fn confirm_device_action(&mut self, action: Confirm, window: &mut Window, cx: &mut Context<Self>) {
        let (title, detail, label) = match &action {
            Confirm::Revoke { name, .. } => (
                format!("「{name}」の登録を取り消しますか？"),
                "取り消すと、もう一度登録するまで使えません。".to_owned(),
                "取り消す",
            ),
            Confirm::Logout => (
                "この端末からログアウトしますか？".into(),
                "この端末の登録を取り消し、登録コードの入力に戻ります。".to_owned(),
                "ログアウト",
            ),
            Confirm::UpdateAll(targets) => {
                let Screen::Connected(live) = &self.screen else {
                    return;
                };
                (
                    format!("{} 件を更新しますか？", targets.len()),
                    bulk_update::describe(&live.machines, targets),
                    "更新する",
                )
            }
            Confirm::Update(target) => (
                format!(
                    "{} を {} に{}ますか？",
                    target.name,
                    target.version,
                    if target.back { "戻し" } else { "更新し" }
                ),
                if target.machine.is_some() {
                    "動かし直すあいだ、この working server の様子が届きません。セッションは動き続けます。".to_owned()
                } else {
                    "起動し直すあいだ、Gasho との接続が切れます。セッションは working server で動き続けます。"
                        .to_owned()
                },
                if target.back { "戻す" } else { "更新する" },
            ),
        };
        let answer = window.prompt(
            PromptLevel::Warning,
            &title,
            Some(&detail),
            &[
                PromptButton::Ok(label.into()),
                PromptButton::Cancel("キャンセル".into()),
            ],
            cx,
        );
        cx.spawn(async move |this, cx| {
            if answer.await == Ok(0) {
                this.update(cx, |this, cx| {
                    if !this.devices_open() {
                        return;
                    }
                    match action {
                        Confirm::Revoke { id, .. } => this.device_request(DeviceRequest::Revoke(id), cx),
                        Confirm::Logout => this.logout(cx),
                        Confirm::Update(target) => this.start_device_update(target, cx),
                        Confirm::UpdateAll(targets) => this.start_update_all(targets, cx),
                    }
                })
                .ok();
            }
        })
        .detach();
    }

    fn check_latest(&mut self, cx: &mut Context<Self>) {
        if let Screen::Connected(live) = &self.screen
            && matches!(live.link, Link::Online)
        {
            self.devices.error = live
                .send(&ClientToHub::LatestCheck)
                .err()
                .map(|error| error.to_string());
            cx.notify();
        }
    }

    fn start_device_update(&mut self, target: UpdateTarget, cx: &mut Context<Self>) {
        if self.devices.update_pending(target.machine.as_deref()) || self.devices.updating_all() {
            return;
        }
        if !matches!(&self.screen, Screen::Connected(live) if matches!(live.link, Link::Online)) {
            return;
        }
        if let Some(all) = &mut self.devices.all {
            all.failures.remove(&target.machine);
        }
        self.devices.error = self.send_update(target).err();
        cx.notify();
    }

    /// Sends the command that updates `target`, and waits for its answer (`devices_result`).
    fn send_update(&mut self, target: UpdateTarget) -> Result<String, String> {
        if self.devices.update_pending(target.machine.as_deref()) {
            return Err("更新を始めています".into());
        }
        let request_id = self.request_id();
        let Screen::Connected(live) = &self.screen else {
            return Err("gasho-hub に接続していません".into());
        };
        if !matches!(live.link, Link::Online) {
            return Err("gasho-hub に接続していません".into());
        }
        let message = match &target.machine {
            Some(machine) => ClientToHub::DaemonUpdate {
                request_id: request_id.clone(),
                machine: machine.clone(),
                version: target.version.clone(),
            },
            None => ClientToHub::HubUpdate {
                request_id: request_id.clone(),
                version: target.version.clone(),
            },
        };
        live.send(&message).map_err(|error| error.to_string())?;
        self.devices.pending.insert(request_id.clone(), (target, now_ms()));
        Ok(request_id)
    }

    fn start_update_all(&mut self, targets: Vec<UpdateTarget>, cx: &mut Context<Self>) {
        if targets.is_empty() || self.devices.updating_all() {
            return;
        }
        self.devices.error = None;
        self.devices.all = Some(UpdateAll::new(targets));
        self.update_all_step(cx);
    }

    /// Goes on with 「すべて更新」: looks at the update being waited for, and starts the next once it is done.
    pub(super) fn update_all_step(&mut self, cx: &mut Context<Self>) {
        if !self.devices.updating_all() {
            return;
        }
        loop {
            let Screen::Connected(live) = &self.screen else {
                return;
            };
            let Some(all) = &mut self.devices.all else {
                return;
            };
            let now = Instant::now();
            all.observe(&live.machines, now);
            let Some(target) = all.begin_next(&live.machines, now) else {
                break;
            };
            let daemon = target.machine.is_some();
            let sent = self.send_update(target);
            let Some(all) = &mut self.devices.all else {
                return;
            };
            match sent {
                Ok(request_id) => {
                    all.sent(request_id);
                    if daemon {
                        // Looked at again when the wait is over, though no message comes.
                        cx.spawn(async move |this, cx| {
                            cx.background_executor()
                                .timer(bulk_update::WAIT + Duration::from_secs(1))
                                .await;
                            this.update(cx, |this, cx| this.update_all_step(cx)).ok();
                        })
                        .detach();
                    }
                }
                Err(error) => all.send_failed(&error),
            }
        }
        cx.notify();
    }

    pub(super) fn devices_result(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        let Some((target, _)) = self.devices.pending.remove(request_id) else {
            return;
        };
        let in_all = self
            .devices
            .all
            .as_mut()
            .is_some_and(|all| all.answered(request_id, result.ok, result.error.as_deref()));
        if result.ok {
            self.devices.started.insert(target.machine, target.version);
        } else if !in_all {
            self.devices.error = Some(super::failed("更新を始められませんでした", result).to_string());
        }
        self.update_all_step(cx);
        cx.notify();
    }
}

enum Confirm {
    Revoke { id: String, name: String },
    Logout,
    Update(UpdateTarget),
    UpdateAll(Vec<UpdateTarget>),
}

pub(super) fn render(
    live: &Live,
    devices: &Devices,
    idle: bool,
    width: f32,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let enabled = idle && devices.http.as_ref().is_none_or(|http| http.listing);
    let http_idle = idle && devices.http.is_none();
    let now = now_ms();
    div()
        .id("devices")
        .size_full()
        .flex_1()
        .min_w_0()
        .overflow_y_scroll()
        .child(
            div()
                .w_full()
                .max_w(px(1024.))
                .mx_auto()
                .p_6()
                .flex()
                .flex_col()
                .gap_5()
                .child(
                    row()
                        .items_end()
                        .justify_between()
                        .gap_3()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(div().text_xl().font_weight(FontWeight::SEMIBOLD).child("端末"))
                                .child(
                                    div()
                                        .text_size(px(13.))
                                        .text_color(rgb(MUTED_FG))
                                        .child("Gasho サーバーに登録したブラウザと working server です。"),
                                ),
                        )
                        .child(
                            small_button("devices-reload", "更新", Some("refresh-cw"), false, http_idle)
                                .when(http_idle, |b| {
                                    b.on_click(cx.listener(|this, _, _, cx| this.devices_reload(cx)))
                                }),
                        ),
                )
                .child(pairing_card(live, devices, enabled, now, cx))
                .child(updates_card(live, devices, now, cx))
                .when_some(devices.error.clone(), |b, error| {
                    b.child(div().text_sm().text_color(rgb(DESTRUCTIVE)).child(error))
                })
                .child(device_table(live, devices, enabled, width < 700., now, cx))
                .child(
                    div().flex().justify_end().child(
                        danger_button("devices-logout", "この端末からログアウト", enabled)
                            .h_7()
                            .text_xs()
                            .border_1()
                            .border_color(edge(DESTRUCTIVE))
                            .child(icon("log-out", 14., rgb(DESTRUCTIVE)))
                            .when(enabled, |b| {
                                b.on_click(cx.listener(|this, _, window, cx| {
                                    this.confirm_device_action(Confirm::Logout, window, cx)
                                }))
                            }),
                    ),
                ),
        )
}

pub(super) fn row() -> Div {
    div().flex().items_center()
}

pub(super) fn card() -> Div {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .p_4()
        .rounded(px(RADIUS_2XL))
        .bg(rgba(0x12121266))
        .border_1()
        .border_color(border())
}

fn title(name: &'static str, label: &'static str) -> Div {
    row()
        .gap_2()
        .text_sm()
        .font_weight(FontWeight::MEDIUM)
        .child(icon(name, 16., rgb(FOREGROUND)))
        .child(div().flex_1().min_w_0().child(label))
}

pub(super) fn note(text: impl Into<SharedString>) -> Div {
    div()
        .text_xs()
        .line_height(px(16.))
        .text_color(rgb(MUTED_FG))
        .child(text.into())
}

pub(super) fn small_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    glyph: Option<&'static str>,
    danger: bool,
    enabled: bool,
) -> Stateful<Div> {
    let color = if danger { DESTRUCTIVE } else { FOREGROUND };
    row()
        .id(id)
        .flex_none()
        .whitespace_nowrap()
        .gap_1()
        .px_2()
        .py_1()
        .rounded(px(RADIUS_MD))
        .border_1()
        .border_color(if danger { edge(DESTRUCTIVE) } else { border() })
        .text_xs()
        .text_color(rgb(color))
        .when_some(glyph, |b, glyph| b.child(icon(glyph, 14., rgb(color))))
        .child(label.into())
        .when(enabled, |b| {
            b.cursor_pointer()
                .hover(move |b| b.border_color(if danger { rgb(DESTRUCTIVE) } else { border_hover() }))
        })
        .when(!enabled, |b| b.opacity(0.5))
}

fn pairing_card(live: &Live, devices: &Devices, enabled: bool, now: f64, cx: &Context<Root>) -> Div {
    card()
        .child(
            row()
                .flex_wrap()
                .justify_between()
                .gap_3()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(title("key-round", "登録コード"))
                        .child(note(
                            "新しいブラウザや working server を登録するときに使います。10分間有効で、1回だけ使えます。",
                        )),
                )
                .child(
                    button(
                        "devices-code",
                        if devices.code.is_some() {
                            "新しいコードを発行"
                        } else {
                            "コードを発行"
                        },
                        enabled,
                    )
                    .when(enabled, |b| {
                        b.on_click(cx.listener(|this, _, _, cx| this.device_request(DeviceRequest::Pairing, cx)))
                    }),
                ),
        )
        .when_some(devices.code.as_ref(), |b, code| {
            let seconds = ((code.expires_at - now) / 1000.).round().max(0.) as u64;
            let code = code.code.to_uppercase();
            let command = format!(
                "{DAEMON_INSTALL} -s -- --server {} --code {code}",
                live.connected.server
            );
            b.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_4()
                    .rounded(px(RADIUS_XL))
                    .bg(rgb(BACKGROUND))
                    .border_1()
                    .border_color(border())
                    .child(
                        row()
                            .flex_wrap()
                            .justify_between()
                            .gap_2()
                            .child(div().font_family(MONO).text_size(px(30.)).child(code))
                            .child(
                                note(if seconds == 0 {
                                    "期限切れ".into()
                                } else {
                                    format!("あと {} 分 {} 秒", seconds / 60, seconds % 60)
                                })
                                .when(seconds == 0, |b| b.text_color(rgb(DESTRUCTIVE))),
                            ),
                    )
                    .child(note("• ブラウザ：新しい端末で Gasho を開き、このコードを入力する"))
                    .child(note("• working server：そのマシンで次を実行する"))
                    .child(command_line("pairing-command", command)),
            )
        })
}

fn updates_card(live: &Live, devices: &Devices, now: f64, cx: &Context<Root>) -> Div {
    let latest = live.machines.latest.as_ref();
    let online = matches!(live.link, Link::Online);
    let checking = latest.is_some_and(|v| v.checking);
    let checkable = online && !checking;
    let server = live.machines.server.as_ref();
    let hub = UpdateRow {
        machine: None,
        name: "Gasho サーバー",
        version: server.map(|s| s.version.as_str()),
        update: server.and_then(|s| s.update.as_ref()),
        published: latest.and_then(|v| v.hub.as_deref()),
        online,
        last_seen: None,
        db_write_failed: server.and_then(|s| s.db_write_failed.as_ref()),
        agents: vec![],
    };
    let hub_version = server.map(|s| s.version.as_str());
    let targets = bulk_update::targets(&live.machines);
    let all = devices.all.as_ref().and_then(|all| all.progress());
    let all_label = match all {
        Some((index, total, name)) => format!("更新しています（{index}/{total}）：{name}"),
        None => format!("すべて更新（{}）", targets.len()),
    };
    let all_shown = all.is_some() || !targets.is_empty();
    let all_enabled = online && all.is_none() && !devices.updating_all();
    card()
        .child(
            row()
                .flex_wrap()
                .justify_between()
                .gap_3()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(title("circle-arrow-up", "Gasho サーバーと gasho-daemon の更新"))
                        .child(note(latest_label(latest, now)))
                        .when_some(latest.and_then(|v| v.error.as_ref()), |b, error| {
                            b.child(note(error.clone()).text_color(rgb(DESTRUCTIVE)))
                        })
                        .when_some(latest.and_then(|v| v.hub_error.as_ref()), |b, error| {
                            b.child(note(error.clone()))
                        }),
                )
                .child(
                    row()
                        .flex_wrap()
                        .justify_end()
                        .gap_2()
                        .when(all_shown, |b| {
                            b.child(button("devices-update-all", all_label, all_enabled).text_xs().when(
                                all_enabled,
                                |b| {
                                    b.on_click(cx.listener(move |this, _, window, cx| {
                                        this.confirm_device_action(Confirm::UpdateAll(targets.clone()), window, cx)
                                    }))
                                },
                            ))
                        })
                        .child(
                            small_button(
                                "devices-latest",
                                if checking {
                                    "調べています…"
                                } else {
                                    "今すぐ調べる"
                                },
                                Some("refresh-cw"),
                                false,
                                checkable,
                            )
                            .when(checkable, |b| {
                                b.on_click(cx.listener(|this, _, _, cx| this.check_latest(cx)))
                            }),
                        ),
                ),
        )
        .child(update_row(0, hub, devices, now, cx))
        .children(live.machines.list.iter().enumerate().map(|(i, m)| {
            update_row(
                i + 1,
                UpdateRow {
                    machine: Some(&m.id),
                    name: &m.name,
                    version: m.daemon_version.as_deref(),
                    update: m.update.as_ref(),
                    published: latest.and_then(|v| v.daemon.as_deref()),
                    online: online && m.connected,
                    last_seen: m.last_seen,
                    db_write_failed: None,
                    agents: if online { m.agent_states(hub_version) } else { vec![] },
                },
                devices,
                now,
                cx,
            )
        }))
}

fn latest_label(latest: Option<&LatestVersions>, now: f64) -> String {
    let Some(latest) = latest else {
        return "この Gasho サーバーは、公開されている最新のバージョンを調べていません。".into();
    };
    let versions = [
        latest.hub.as_ref().map(|v| format!("Gasho サーバー {v}")),
        latest.daemon.as_ref().map(|v| format!("gasho-daemon {v}")),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join("・");
    if versions.is_empty() {
        return if latest.checking {
            "公開されている最新のバージョンを調べています…"
        } else {
            "公開されている最新のバージョンは、まだわかりません。"
        }
        .into();
    }
    let checked = latest
        .checked_at
        .map(|at| format!("（{}に調べました）", relative_time(at, now)))
        .unwrap_or_default();
    format!("公開されている最新のバージョン：{versions}{checked}")
}

struct UpdateRow<'a> {
    machine: Option<&'a str>,
    name: &'a str,
    version: Option<&'a str>,
    update: Option<&'a UpdateInfo>,
    published: Option<&'a str>,
    online: bool,
    last_seen: Option<f64>,
    /// gasho-hub's writes to its database fail (its row only).
    db_write_failed: Option<&'a DbWriteFailure>,
    /// Its agents and whether each can be used (a working server's row only).
    agents: Vec<AgentStateLine>,
}

fn update_row(i: usize, item: UpdateRow<'_>, devices: &Devices, now: f64, cx: &Context<Root>) -> Div {
    let hub = item.machine.is_none();
    let newer = item
        .published
        .filter(|v| item.version.is_none_or(|current| version_key(v) > version_key(current)));
    let progress = item.update.and_then(|update| update.progress.as_ref());
    let trial = progress.is_some_and(|p| p.step == "trial");
    let reinstall = !hub
        && item.published.is_some_and(|v| version_key(v)[0] >= 1)
        && item.version.is_some_and(|v| version_key(v)[0] == 0);
    let can_update = item.update.is_some_and(|u| u.can_update) && !reinstall;
    let can_start = can_update && item.online && (progress.is_none() || trial);
    let previous = item
        .update
        .and_then(|u| u.previous.as_deref())
        .filter(|v| can_start && Some(*v) != newer);
    let pending = devices.update_pending(item.machine);
    // 「すべて更新」 is going: its own turn for each, so none by hand.
    let busy = pending || devices.updating_all();
    let all_failure = devices
        .all
        .as_ref()
        .and_then(|all| all.failures.get(&item.machine.map(str::to_owned)));
    let db_failed = item.db_write_failed.filter(|_| item.online);
    let id = item.machine.map(str::to_owned);
    let updated = !trial
        && item.online
        && devices
            .started
            .get(&id)
            .is_some_and(|v| Some(v.as_str()) == item.version);
    let reported = progress.filter(|p| item.online || p.step == "restart");
    let (status, command) = if let Some(p) = reported {
        let step = match p.step.as_str() {
            "install" => "新しいバージョンを取り込んでいます",
            "check" if hub => "起動できるか、データベースを開けるかを確かめています",
            "check" => "起動できるか確かめています",
            "drain" => "処理中の命令が終わるのを待っています",
            "wait" => "送るのを待っている入力を、送り終えるまで待っています",
            "restart" => "切り替えて、起動し直しています",
            "trial" => "新しいバージョンを確かめています",
            _ => "処理中です",
        };
        (format!("{}：{step}", p.version), None)
    } else if !item.online {
        let status = if hub {
            "Gasho サーバーにつながっていません。".into()
        } else {
            format!("オフライン・最後の接続 {}", time_label(item.last_seen, now))
        };
        (status, None)
    } else if item.update.is_none() || reinstall {
        if hub {
            ("このバージョンの Gasho サーバーは、Gasho からは更新できません。Gasho サーバーのマシンでこのコマンドを一度実行すると、これからは Gasho から更新できます。".into(), Some(HUB_INSTALL))
        } else {
            ("このバージョンの gasho-daemon は、Gasho からは更新できません。working server でこのコマンドを一度実行すると、最新のバージョンになり、これからは Gasho から更新できます。".into(), Some(DAEMON_INSTALL))
        }
    } else if !can_update {
        let update = item.update.expect("checked above");
        (
            update
                .reason
                .clone()
                .unwrap_or_else(|| "Gasho からは更新できません。".into()),
            update.command.as_deref(),
        )
    } else if pending {
        ("更新を始めています…".into(), None)
    } else if updated {
        (format!("{} に更新しました。", item.version.unwrap_or_default()), None)
    } else if let Some(v) = newer {
        (format!("{v} に更新できます。"), None)
    } else {
        (
            item.published
                .map(|_| "最新のバージョンです。")
                .unwrap_or_default()
                .into(),
            None,
        )
    };
    let version = item.version.map_or_else(
        || "バージョンは不明".into(),
        |v| format!("{} {v}", if hub { "gasho-hub" } else { "gasho-daemon" }),
    );
    let rollback = item.update.and_then(|u| u.rolled_back.as_ref()).filter(|_| item.online);
    let failed = item
        .update
        .and_then(|u| u.failed.as_ref())
        .filter(|_| item.online && (progress.is_none() || trial));
    div()
        .flex()
        .items_start()
        .flex_wrap()
        .gap_3()
        .p_3()
        .rounded(px(RADIUS_XL))
        .bg(rgb(BACKGROUND))
        .border_1()
        .border_color(border())
        .child(
            div()
                .flex_1()
                .min_w(px(160.))
                .child(
                    row()
                        .flex_wrap()
                        .gap_2()
                        .child(div().font_weight(FontWeight::MEDIUM).child(item.name.to_owned()))
                        .child(note(version).font_family(MONO)),
                )
                .when_some(
                    newer.filter(|_| !can_update && item.online && item.update.is_some() && reported.is_none()),
                    |b, v| b.child(note(format!("{v} が公開されています。")).text_color(rgb(FOREGROUND))),
                )
                .when(!status.is_empty(), |b| {
                    b.child(note(status).when(updated, |b| b.text_color(rgb(EMERALD))))
                })
                .when_some(command, |b, command| {
                    b.child(
                        div()
                            .mt_1()
                            .child(command_line(("update-command", i), command.to_owned())),
                    )
                })
                .children(item.agents.iter().enumerate().map(|(j, agent)| {
                    div()
                        .mt_1()
                        .child(
                            row()
                                .flex_wrap()
                                .child(note(agent.agent.clone()).font_family(MONO))
                                .child(note(format!("：{}", agent.state))),
                        )
                        .when_some(agent.login, |b, command| {
                            b.child(note("working server でこのコマンドを実行して、ログインしてください。").mt_1())
                                .child(div().mt_1().child(command_line(
                                    SharedString::from(format!("agent-login-{i}-{j}")),
                                    command.to_owned(),
                                )))
                        })
                }))
                .when_some(rollback, |b, r| {
                    b.child(
                        note(format!(
                            "{} がうまく起動しなかったので、{} に自動で戻しました（{}）。{}",
                            r.from,
                            r.to,
                            relative_time(r.at, now),
                            r.error.as_deref().unwrap_or_default()
                        ))
                        .mt_1()
                        .text_color(rgb(AMBER)),
                    )
                })
                .when_some(all_failure, |b, why| {
                    b.child(note(why.clone()).mt_1().text_color(rgb(DESTRUCTIVE)))
                })
                .when_some(db_failed, |b, f| {
                    b.child(note(db_write_warning(f, now)).mt_1().text_color(rgb(DESTRUCTIVE)))
                })
                .when_some(failed, |b, f| {
                    b.child(
                        note(format!(
                            "{} への更新に失敗しました（{}）。{}",
                            f.version,
                            relative_time(f.at, now),
                            f.error
                        ))
                        .mt_1()
                        .text_color(rgb(DESTRUCTIVE)),
                    )
                }),
        )
        .children(previous.map(|v| {
            let target = item.target(v, true);
            small_button(("update-back", i), format!("{v} に戻す"), None, false, !busy).when(!busy, |b| {
                b.on_click(cx.listener(move |this, _, window, cx| {
                    this.confirm_device_action(Confirm::Update(target.clone()), window, cx)
                }))
            })
        }))
        .children(newer.filter(|_| can_start).map(|v| {
            let target = item.target(v, false);
            button(("update-start", i), format!("{v} に更新"), !busy)
                .text_xs()
                .when(!busy, |b| {
                    b.on_click(cx.listener(move |this, _, window, cx| {
                        this.confirm_device_action(Confirm::Update(target.clone()), window, cx)
                    }))
                })
        }))
}

impl UpdateRow<'_> {
    fn target(&self, version: &str, back: bool) -> UpdateTarget {
        UpdateTarget {
            machine: self.machine.map(str::to_owned),
            name: if self.machine.is_some() {
                format!("「{}」の gasho-daemon", self.name)
            } else {
                self.name.to_owned()
            },
            version: version.to_owned(),
            back,
        }
    }
}

fn kind_label(kind: &str) -> &str {
    match kind {
        "machine" => "working server",
        "browser" => "ブラウザ",
        other => other,
    }
}

fn time_label(at: Option<f64>, now: f64) -> String {
    at.filter(|&at| at > 0.)
        .map_or_else(|| "—".into(), |at| relative_time(at, now))
}

fn badge(label: &'static str, with_dot: bool) -> Div {
    row()
        .flex_none()
        .whitespace_nowrap()
        .gap_1()
        .px_3()
        .py_1()
        .rounded_full()
        .bg(soft(EMERALD))
        .text_color(rgb(EMERALD))
        .text_xs()
        .when(with_dot, |b| {
            b.child(div().size(px(6.)).rounded_full().bg(rgb(EMERALD)))
        })
        .child(label)
}

fn device_table(
    live: &Live,
    devices: &Devices,
    enabled: bool,
    narrow: bool,
    now: f64,
    cx: &Context<Root>,
) -> AnyElement {
    let Some(all_rows) = &devices.rows else {
        return if devices.error.is_none() {
            note("読み込み中…").into_any_element()
        } else {
            div().into_any_element()
        };
    };
    let query = devices.search.read(cx).text().trim().to_lowercase();
    let mut rows: Vec<_> = all_rows
        .iter()
        .filter(|d| {
            d.name.to_lowercase().contains(&query) || kind_label(&d.kind).contains(&query) || d.kind.contains(&query)
        })
        .collect();
    rows.sort_by(|a, b| {
        let order = match devices.sort {
            Sort::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            Sort::Kind => kind_label(&a.kind).cmp(kind_label(&b.kind)),
            Sort::Created => a.created_at.total_cmp(&b.created_at),
            Sort::Seen => a
                .last_seen_at
                .unwrap_or_default()
                .total_cmp(&b.last_seen_at.unwrap_or_default()),
        };
        if devices.reverse { order.reverse() } else { order }
    });
    let sort_header = |sort, label, width: Option<f32>| {
        let active = devices.sort == sort;
        row()
            .id(label)
            .gap_1()
            .cursor_pointer()
            .when_some(width, |b, width| b.w(px(width)).flex_none())
            .when(width.is_none(), |b| b.flex_1())
            .when(matches!(sort, Sort::Created | Sort::Seen), |b| b.justify_end())
            .text_color(rgb(if active { FOREGROUND } else { SUBTLE_FG }))
            .child(label)
            .child(icon(
                if active {
                    if devices.reverse { "arrow-down" } else { "arrow-up" }
                } else {
                    "chevrons-up-down"
                },
                11.,
                rgb(if active { FOREGROUND } else { SUBTLE_FG }),
            ))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.devices.change_sort(sort);
                cx.notify();
            }))
    };
    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(
            row()
                .justify_between()
                .gap_3()
                .child(
                    row()
                        .flex_1()
                        .max_w(px(320.))
                        .min_w_0()
                        .h_9()
                        .gap_2()
                        .px_3()
                        .rounded(px(RADIUS_XL))
                        .bg(rgb(CARD))
                        .child(icon("search", 14., rgb(MUTED_FG)))
                        .child(div().flex_1().min_w_0().child(devices.search.clone())),
                )
                .child(
                    div()
                        .flex_none()
                        .text_xs()
                        .text_color(rgb(SUBTLE_FG))
                        .child(format!("{} 件", rows.len())),
                ),
        )
        .when(rows.is_empty(), |b| {
            b.child(note(if all_rows.is_empty() {
                "登録済みの端末はありません。"
            } else {
                "検索に一致する端末はありません。"
            }))
        })
        .when(!rows.is_empty(), |b| {
            b.child(
                div()
                    .flex()
                    .flex_col()
                    .rounded(px(RADIUS_2XL))
                    .overflow_hidden()
                    .when(!narrow, |b| {
                        b.child(
                            row()
                                .gap_3()
                                .h_11()
                                .px_3()
                                .text_xs()
                                .child(sort_header(Sort::Name, "名前", None))
                                .child(sort_header(Sort::Kind, "種類", Some(140.)))
                                .child(sort_header(Sort::Created, "登録", Some(98.)))
                                .child(sort_header(Sort::Seen, "最後の接続", Some(98.)))
                                .child(div().w(px(198.)).flex_none()),
                        )
                    })
                    .children(
                        rows.into_iter()
                            .enumerate()
                            .map(|(i, device)| device_row(i, device, live, devices, enabled, narrow, now, cx)),
                    ),
            )
        })
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn device_row(
    i: usize,
    device: &DeviceInfo,
    live: &Live,
    devices: &Devices,
    enabled: bool,
    narrow: bool,
    now: f64,
    cx: &Context<Root>,
) -> Div {
    let machine = device.kind == "machine";
    let online = machine
        && matches!(live.link, Link::Online)
        && live.machines.list.iter().any(|m| m.id == device.id && m.connected);
    let rename = devices.rename.as_ref().filter(|r| r.id == device.id);
    let name = row()
        .flex_1()
        .min_w_0()
        .gap_2()
        .child(icon(if machine { "monitor" } else { "laptop" }, 16., rgb(SUBTLE_FG)))
        .when_some(rename, |b, r| b.child(div().flex_1().min_w_0().child(r.input.clone())))
        .when(rename.is_none(), |b| {
            b.child(
                div()
                    .min_w_0()
                    .truncate()
                    .font_weight(FontWeight::MEDIUM)
                    .child(device.name.clone()),
            )
        })
        .when(device.current && rename.is_none(), |b| {
            b.child(badge("この端末", false))
        });
    let kind = row()
        .flex_none()
        .whitespace_nowrap()
        .when(!narrow, |b| b.w(px(140.)))
        .when(online, |b| b.child(badge("接続中", true)))
        .when(!online, |b| b.child(note(kind_label(&device.kind).to_owned())));
    let time = |label, at| {
        div()
            .text_right()
            .text_sm()
            .flex_none()
            .when(narrow, |b| b.text_xs().text_color(rgb(MUTED_FG)))
            .when(!narrow, |b| b.w(px(98.)))
            .child(if narrow {
                format!("{label} {}", time_label(at, now))
            } else {
                time_label(at, now)
            })
    };
    let actions = row().justify_end().gap_2().flex_none().when(!narrow, |b| b.w(px(198.)));
    let actions = if rename.is_some() {
        actions
            .child(
                small_button(("device-save-name", i), "保存", None, false, enabled).when(enabled, |b| {
                    b.on_click(cx.listener(|this, _, _, cx| this.save_device_name(cx)))
                }),
            )
            .child(
                small_button(("device-cancel-name", i), "キャンセル", None, false, enabled).when(enabled, |b| {
                    b.on_click(cx.listener(|this, _, _, cx| {
                        this.cancel_device_rename(cx);
                    }))
                }),
            )
    } else {
        let id = device.id.clone();
        let name = device.name.clone();
        let current = device.current;
        actions
            .child(
                small_button(("device-rename", i), "名前を変更", None, false, enabled).when(enabled, |b| {
                    b.on_click(cx.listener(move |this, _, window, cx| this.begin_device_rename(&id, &name, window, cx)))
                }),
            )
            .child(
                small_button(("device-revoke", i), "取り消す", None, true, enabled).when(enabled, |b| {
                    let id = device.id.clone();
                    let name = device.name.clone();
                    b.on_click(cx.listener(move |this, _, window, cx| {
                        let action = if current {
                            Confirm::Logout
                        } else {
                            Confirm::Revoke {
                                id: id.clone(),
                                name: name.clone(),
                            }
                        };
                        this.confirm_device_action(action, window, cx);
                    }))
                }),
            )
    };
    let base = div()
        .flex()
        .gap_3()
        .px_3()
        .py_3()
        .border_t_1()
        .border_color(rgba(0xffffff12));
    if narrow {
        base.flex_col()
            .child(row().justify_between().gap_2().child(name).child(kind))
            .child(
                row()
                    .flex_wrap()
                    .gap_3()
                    .child(time("登録", Some(device.created_at)))
                    .child(time("最後の接続", device.last_seen_at)),
            )
            .child(actions)
    } else {
        base.items_center()
            .min_h(px(60.))
            .child(name)
            .child(kind)
            .child(time("登録", Some(device.created_at)))
            .child(time("最後の接続", device.last_seen_at))
            .child(actions)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_actions_can_supersede_a_list_but_cannot_be_superseded() {
        let list = DeviceHttp {
            listing: true,
            _task: Task::ready(()),
        };
        let action = DeviceHttp {
            listing: false,
            _task: Task::ready(()),
        };
        assert!(list.blocks(&DeviceRequest::List));
        assert!(action.blocks(&DeviceRequest::List));
        for request in [
            DeviceRequest::Pairing,
            DeviceRequest::Rename {
                id: "dev2".into(),
                name: "build".into(),
            },
            DeviceRequest::Revoke("dev2".into()),
        ] {
            assert!(!list.blocks(&request));
            assert!(action.blocks(&request));
        }
    }
}
