use std::{
    cell::Cell,
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
    time::{Duration, Instant},
};

use gasho_gpui::{
    bulk_update::{self, UpdateAll, UpdateTarget, version_key},
    hub::{self, DeviceInfo, PairingCode},
    motion::{DurationSpring, Tween},
    state::{AgentStateLine, ClientToHub, CommandResult, DbWriteFailure, LatestVersions, UpdateInfo},
    usage::{db_write_warning, elapsed_time_changes, now_ms, relative_time_changes},
};
use gpui::{
    AnyElement, App, Context, Div, ElementId, Entity, FontWeight, PromptButton, PromptLevel, ScrollHandle,
    SharedString, Stateful, Task, Window, div, prelude::*, px, rgb, rgba,
};

use super::anim::{HoverColorsExt, Hovered};
use super::scrollbar::ScrollbarsExt;
use super::theme::TwText;
use super::{
    DEVICE_NAME, Link, Live, Root, Route, Screen,
    anim::{self, Slots, Timing},
    clock::Clock,
    dialogs::{Control, Dialog, DialogFocus, danger, error_text, field_label, pressable_button, primary, secondary},
    icons::icon,
    input::TextInput,
    theme::{
        AMBER, BACKGROUND, CARD, DESTRUCTIVE, EMERALD, EMERALD_400, FOREGROUND, MONO, MUTED_FG, NEUTRAL_300,
        NEUTRAL_400, NEUTRAL_800, PRIMARY_FG, RADIUS_2XL, RADIUS_MD, RADIUS_XL, SUBTLE_FG, border, border_hover,
        button, button_marked, command_line, edge, soft, spinning,
    },
};

const DAEMON_INSTALL: &str = "curl -fsSL https://gasho.4rtofl.org/daemon/install.sh | sh";
const HUB_INSTALL: &str = "npx @4rtofl/gasho-hub@latest service install";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sort {
    Name,
    Kind,
    Created,
    Seen,
}

/// Renaming another device, or revoking its registration, in a dialog over the screen.
pub struct DeviceDialog {
    pub id: String,
    /// Its name when the dialog opened, which the dialog says.
    pub name: String,
    pub kind: String,
    /// It is this device: revoking it takes this one back to the pairing screen.
    pub current: bool,
    /// The request was sent and its answer is still to come.
    pub busy: bool,
    /// Why gasho-hub did not do it: the dialog stays open to try again.
    pub error: Option<SharedString>,
}

impl DeviceDialog {
    fn new(device: &DeviceInfo) -> Self {
        Self {
            id: device.id.clone(),
            name: device.name.clone(),
            kind: device.kind.clone(),
            current: device.current,
            busy: false,
            error: None,
        }
    }
}

/// Whether 「変更する」 renames the device to the name written: another name than it has.
pub(super) fn rename_ready(d: &DeviceDialog, inputs: &[Entity<TextInput>], cx: &App) -> bool {
    let input = inputs[DEVICE_NAME].read(cx);
    let typed = input.text().trim();
    !d.busy && !typed.is_empty() && typed != d.name && !input.is_composing()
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
    Renamed { id: String, name: String },
    Revoked(String),
}

pub(super) struct Devices {
    search: Entity<TextInput>,
    rows: Option<Vec<DeviceInfo>>,
    code: Option<PairingCode>,
    error: Option<String>,
    http: Option<DeviceHttp>,
    reload: bool,
    clock: Option<Task<()>>,
    /// When a time the screen shows, as last drawn, first reads otherwise: the clock draws it again only then.
    redraw_at: Cell<f64>,
    /// The column the rows are sorted by (none: as gasho-hub listed them), and whether the other way.
    sort: Option<Sort>,
    reverse: bool,
    pending: HashMap<String, (UpdateTarget, f64)>,
    started: HashMap<Option<String>, String>,
    /// 「すべて更新」: the run under way, or the last one, whose failures the rows keep saying until the next.
    all: Option<UpdateAll>,
    /// Where the page is scrolled to.
    scroll: ScrollHandle,
    /// The page is to be scrolled to the updates as it is next drawn (gasho-web's `#/devices` with `section: "updates"`).
    to_updates: Cell<bool>,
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
            redraw_at: Cell::new(0.),
            sort: Some(Sort::Created),
            reverse: false,
            pending: HashMap::new(),
            started: HashMap::new(),
            all: None,
            scroll: ScrollHandle::new(),
            to_updates: Cell::new(false),
        }
    }

    /// Scrolls the page to the updates as it is next drawn.
    pub(super) fn show_updates(&self) {
        self.to_updates.set(true);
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
        std::iter::once(&self.search)
    }

    /// A heading pressed: sorted by it, then the other way, then as listed (gasho-web's `DataTable`).
    fn change_sort(&mut self, sort: Sort) {
        (self.sort, self.reverse) = next_sort(self.sort, self.reverse, sort);
    }

    fn update_pending(&self, machine: Option<&str>) -> bool {
        self.pending
            .values()
            .any(|(target, _)| target.machine.as_deref() == machine)
    }
}

/// The order once the heading of `by` is pressed: by it, then the other way, then as listed.
fn next_sort(sort: Option<Sort>, reverse: bool, by: Sort) -> (Option<Sort>, bool) {
    match (sort == Some(by), reverse) {
        (false, _) => (Some(by), false),
        (true, false) => (Some(by), true),
        (true, true) => (None, false),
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
                        if this.devices_tick(now_ms()) {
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

    /// What a second's passing does: an update not started in time is given up. Whether the screen reads otherwise.
    fn devices_tick(&mut self, now: f64) -> bool {
        let pending = self.devices.pending.len();
        self.devices.pending.retain(|_, (_, at)| now - *at < 20_000.);
        let given_up = self.devices.pending.len() != pending;
        if given_up {
            self.devices.error = Some("更新の開始を確認できませんでした。".into());
        }
        given_up || (self.devices_open() && now >= self.devices.redraw_at.get())
    }

    /// Sends `request` unless another waits for its answer: whether it was sent.
    fn device_request(&mut self, request: DeviceRequest, cx: &mut Context<Self>) -> bool {
        let Screen::Connected(live) = &self.screen else {
            return false;
        };
        if self.task.is_some() || self.devices.http.as_ref().is_some_and(|http| http.blocks(&request)) {
            return false;
        }
        // The blocking GET can still finish, but its result could be stale after this action.
        if self.devices.http.take().is_some() {
            self.devices.reload = true;
        }
        let listing = matches!(request, DeviceRequest::List);
        let in_dialog = matches!(request, DeviceRequest::Rename { .. } | DeviceRequest::Revoke(_));
        let server = live.connected.server.clone();
        let device = live.connected.device.clone();
        let agent = self.agent.clone();
        self.devices.error = None;
        let work = cx.background_executor().spawn(async move {
            match request {
                DeviceRequest::List => hub::list_devices(&agent, &server, &device).map(DeviceReply::List),
                DeviceRequest::Pairing => hub::create_pairing_code(&agent, &server, &device).map(DeviceReply::Pairing),
                DeviceRequest::Rename { id, name } => {
                    hub::rename_device(&agent, &server, &device, &id, &name).map(|()| DeviceReply::Renamed { id, name })
                }
                DeviceRequest::Revoke(id) => {
                    hub::revoke_device(&agent, &server, &device, &id).map(|()| DeviceReply::Revoked(id))
                }
            }
        });
        let task = cx.spawn(async move |this, cx| {
            let result = work.await;
            this.update(cx, |this, cx| {
                this.devices.http = None;
                this.device_answered(in_dialog, result.map_err(|error| error.to_string()), cx);
            })
            .ok();
        });
        self.devices.http = Some(DeviceHttp { listing, _task: task });
        cx.notify();
        true
    }

    /// What gasho-hub answered: a change closes its dialog and shows in the list, a refusal stays in the dialog.
    fn device_answered(&mut self, in_dialog: bool, result: Result<DeviceReply, String>, cx: &mut Context<Self>) {
        let changed = matches!(result, Ok(DeviceReply::Renamed { .. } | DeviceReply::Revoked(_)));
        if std::mem::take(&mut self.devices.reload) || changed {
            self.devices_reload(cx);
        }
        match result {
            Ok(DeviceReply::List(rows)) => self.devices.rows = Some(rows),
            Ok(DeviceReply::Pairing(code)) => self.devices.code = Some(code),
            Ok(DeviceReply::Renamed { id, name }) => {
                if let Some(row) = self.devices.rows.iter_mut().flatten().find(|d| d.id == id) {
                    row.name = name;
                }
                self.close_device_dialog();
            }
            Ok(DeviceReply::Revoked(id)) => {
                if let Some(rows) = &mut self.devices.rows {
                    rows.retain(|d| d.id != id);
                }
                self.close_device_dialog();
            }
            Err(error) => match self.device_dialog().filter(|_| in_dialog) {
                Some(dialog) => {
                    dialog.busy = false;
                    dialog.error = Some(error.into());
                }
                None => self.devices.error = Some(error),
            },
        }
        cx.notify();
    }

    /// The device dialog open over the screen.
    pub(super) fn device_dialog(&mut self) -> Option<&mut DeviceDialog> {
        match &mut self.screen {
            Screen::Connected(live) => match &mut live.dialog {
                Some(Dialog::DeviceRename(d) | Dialog::DeviceRevoke(d)) => Some(d),
                _ => None,
            },
            _ => None,
        }
    }

    fn close_device_dialog(&mut self) {
        if self.device_dialog().is_some()
            && let Screen::Connected(live) = &mut self.screen
        {
            live.dialog = None;
        }
    }

    /// Opens the dialog that renames `device`, with its name written: whether it opened.
    fn open_device_rename(&mut self, device: &DeviceInfo, cx: &mut Context<Self>) -> bool {
        if !matches!(&self.screen, Screen::Connected(live) if !live.modal_busy()) {
            return false;
        }
        // As gasho-web's: the name written, selected.
        self.set_value(DEVICE_NAME, &device.name, cx);
        // The whole name selected, to be typed over (gasho-web's `input.select()`).
        self.inputs[DEVICE_NAME].update(cx, |input, cx| input.select_all(cx));
        self.open_dialog(Dialog::DeviceRename(DeviceDialog::new(device)), cx);
        true
    }

    fn open_device_revoke(&mut self, device: &DeviceInfo, cx: &mut Context<Self>) {
        if !matches!(&self.screen, Screen::Connected(live) if !live.modal_busy()) {
            return;
        }
        self.open_dialog(Dialog::DeviceRevoke(DeviceDialog::new(device)), cx);
    }

    /// Renames the device to the name written, unless it is empty or the same.
    pub(super) fn save_device_name(&mut self, cx: &mut Context<Self>) {
        if self.composing(&[DEVICE_NAME], cx) {
            return;
        }
        let name = self.value(DEVICE_NAME, cx);
        let Some(Dialog::DeviceRename(d)) = (match &self.screen {
            Screen::Connected(live) => live.dialog.as_ref(),
            _ => None,
        }) else {
            return;
        };
        if d.busy || name.is_empty() || name == d.name {
            return;
        }
        let id = d.id.clone();
        self.send_from_device_dialog(DeviceRequest::Rename { id, name }, cx);
    }

    fn revoke_device(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::DeviceRevoke(d)) = (match &self.screen {
            Screen::Connected(live) => live.dialog.as_ref(),
            _ => None,
        }) else {
            return;
        };
        if d.busy {
            return;
        }
        if d.current {
            // This one's own registration: taken back by signing out, which shows the pairing screen.
            if self.task.is_none()
                && let Some(d) = self.device_dialog()
            {
                d.busy = true;
                d.error = None;
                self.logout(true, cx);
            }
            return;
        }
        let id = d.id.clone();
        self.send_from_device_dialog(DeviceRequest::Revoke(id), cx);
    }

    fn send_from_device_dialog(&mut self, request: DeviceRequest, cx: &mut Context<Self>) {
        if self.device_request(request, cx)
            && let Some(d) = self.device_dialog()
        {
            d.busy = true;
            d.error = None;
        }
        cx.notify();
    }

    /// The name is written again: what was refused for the last one no longer stands.
    pub(super) fn device_name_edited(&mut self, cx: &mut Context<Self>) {
        if let Some(d) = self.device_dialog().filter(|d| !d.busy && d.error.is_some()) {
            d.error = None;
            cx.notify();
        }
    }

    fn confirm_device_action(&mut self, action: Confirm, window: &mut Window, cx: &mut Context<Self>) {
        let (title, detail, label) = match &action {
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
    Update(UpdateTarget),
    UpdateAll(Vec<UpdateTarget>),
}

impl Clock {
    fn db_write_warning(&self, failure: &DbWriteFailure) -> String {
        self.changes_at(elapsed_time_changes(failure.since, self.now));
        self.changes_at(relative_time_changes(failure.at, self.now));
        db_write_warning(failure, self.now)
    }

    /// The whole seconds left until `at`, rounded.
    fn seconds_until(&self, at: f64) -> u64 {
        let seconds = ((at - self.now) / 1000.).round().max(0.);
        if seconds > 0. {
            self.changes_at(at - (seconds - 0.5) * 1000.);
        }
        seconds as u64
    }
}

/// Where the updates are among what the page holds: under its heading and the pairing.
const UPDATES_ITEM: usize = 2;

/// The devices' page. What goes on moving in it is laid out `over` [`Root`]'s layer.
pub(super) fn render(
    live: &Live,
    devices: &Devices,
    idle: bool,
    width: f32,
    over: &Slots,
    cx: &Context<Root>,
) -> impl IntoElement + use<> {
    let enabled = idle && devices.http.as_ref().is_none_or(|http| http.listing);
    let http_idle = idle && devices.http.is_none();
    let clock = &Clock::new(now_ms());
    // What the page holds is the scrolled box's own, one after another, so that the updates are its item to scroll to.
    let item = |item: AnyElement| div().w_full().max_w(px(1024.)).mx_auto().px_6().child(item);
    if devices.to_updates.take() {
        devices.scroll.scroll_to_top_of_item(UPDATES_ITEM);
    }
    let screen = div()
        .id("devices")
        .size_full()
        .flex_1()
        .min_w_0()
        .overflow_y_scroll()
        .track_scroll(&devices.scroll)
        .py_6()
        .flex()
        .flex_col()
        .gap_5()
        .child(item(
            row()
                .items_end()
                .justify_between()
                .gap_3()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(div().tw_text_xl().font_weight(FontWeight::SEMIBOLD).child("端末"))
                        .child(
                            div()
                                .text_size(px(13.))
                                .text_color(rgb(MUTED_FG))
                                .child("Gasho サーバーに登録したブラウザと working server です。"),
                        ),
                )
                .child(
                    small_button("devices-reload", "更新", Some("refresh-cw"), false, http_idle).when(http_idle, |b| {
                        b.on_click(cx.listener(|this, _, _, cx| this.devices_reload(cx)))
                    }),
                )
                .into_any_element(),
        ))
        .child(item(pairing_card(live, devices, enabled, clock, cx).into_any_element()))
        .child(item(updates_card(live, devices, clock, over, cx).into_any_element()))
        .when_some(devices.error.clone(), |b, error| {
            b.child(item(
                div()
                    .tw_text_sm()
                    .text_color(rgb(DESTRUCTIVE))
                    .child(error)
                    .into_any_element(),
            ))
        })
        .child(item(
            device_table(live, devices, enabled, width < 700., clock, cx).into_any_element(),
        ))
        .scrollbars()
        .handle(&devices.scroll);
    devices.redraw_at.set(clock.changes.get());
    screen
}

/// Renaming another device: its name written over, as gasho-web's `RenameDialog`.
pub(super) fn render_rename(
    d: &DeviceDialog,
    inputs: &[Entity<TextInput>],
    focus: &DialogFocus,
    cx: &Context<Root>,
) -> impl IntoElement {
    let ready = rename_ready(d, inputs, cx);
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .tw_text_base()
                .font_weight(FontWeight::SEMIBOLD)
                .child("名前を変更"),
        )
        .child(
            div()
                .mt_2()
                .tw_text_sm()
                .text_color(rgb(MUTED_FG))
                .child(if d.kind == "machine" {
                    "端末の一覧とサイドバーに出る名前を変えます。どのブラウザにも同じ名前が出ます。"
                } else {
                    "端末の一覧に出る名前を変えます。どのブラウザにも同じ名前が出ます。"
                }),
        )
        .child(
            div()
                .mt_4()
                .child(field_label("名前").child(inputs[DEVICE_NAME].clone())),
        )
        .children(error_text(d.error.clone()).map(|e| div().mt_2().child(e)))
        .child(
            div()
                .mt_5()
                .flex()
                .justify_end()
                .gap_2()
                .child(pressable_button(
                    secondary("device-rename-cancel", "キャンセル", !d.busy),
                    focus.get(&Control::Cancel),
                    !d.busy,
                    cx,
                    |this, _, cx| this.close_modal(cx),
                ))
                .child(pressable_button(
                    primary(
                        "device-rename-save",
                        if d.busy {
                            "変更しています…"
                        } else {
                            "変更する"
                        },
                        ready,
                    ),
                    focus.get(&Control::Confirm),
                    ready,
                    cx,
                    |this, _, cx| this.save_device_name(cx),
                )),
        )
}

/// Revoking another device's registration, as gasho-web's `RevokeDialog`.
pub(super) fn render_revoke(d: &DeviceDialog, focus: &DialogFocus, cx: &Context<Root>) -> impl IntoElement {
    let current = d.current;
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .tw_text_base()
                .font_weight(FontWeight::SEMIBOLD)
                .child(revoke_title(d)),
        )
        .child(
            div()
                .mt_2()
                .tw_text_sm()
                .text_color(rgb(MUTED_FG))
                .child(if d.current {
                    format!(
                        "いま開いているこのブラウザ（「{}」）です。取り消すと登録の画面に戻り、もう一度登録するまで使えません。",
                        d.name
                    )
                } else {
                    "取り消すと、もう一度登録するまで使えません。".into()
                }),
        )
        .children(error_text(d.error.clone()).map(|e| div().mt_3().child(e)))
        .child(
            div()
                .mt_5()
                .flex()
                .justify_end()
                .gap_2()
                .child(pressable_button(
                    secondary("device-revoke-cancel", "キャンセル", !d.busy),
                    focus.get(&Control::Cancel),
                    !d.busy,
                    cx,
                    |this, _, cx| this.close_modal(cx),
                ))
                .child(pressable_button(
                    danger(
                        "device-revoke-run",
                        if d.busy {
                            "取り消しています…"
                        } else {
                            "登録を取り消す"
                        },
                        !d.busy,
                    ),
                    focus.get(&Control::Confirm),
                    !d.busy,
                    cx,
                    move |this, window, cx| {
                        // This one's own: gasho-web reloads the page then, which asks first while a file is not saved.
                        if current {
                            this.leave_unsaved(window, cx, |this, _, cx| this.revoke_device(cx));
                        } else {
                            this.revoke_device(cx);
                        }
                    },
                )),
        )
}

/// The device a dialog is for: its kind and its name when the dialog opened.
fn target_label(d: &DeviceDialog) -> String {
    format!("{}「{}」", kind_label(&d.kind), d.name)
}

fn revoke_title(d: &DeviceDialog) -> String {
    if d.current {
        "このブラウザの登録を取り消しますか？".into()
    } else {
        format!("{}の登録を取り消しますか？", target_label(d))
    }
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
        .tw_text_sm()
        .font_weight(FontWeight::MEDIUM)
        .child(icon(name, 16., rgb(FOREGROUND)))
        .child(div().flex_1().min_w_0().child(label))
}

pub(super) fn note(text: impl Into<SharedString>) -> Div {
    div().tw_text_xs().text_color(rgb(MUTED_FG)).child(text.into())
}

pub(super) fn small_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    glyph: Option<&'static str>,
    danger: bool,
    enabled: bool,
) -> Hovered<Stateful<Div>> {
    let color = if danger { DESTRUCTIVE } else { FOREGROUND };
    let mark = glyph.map(|glyph| icon(glyph, 14., rgb(color)).into_any_element());
    small_button_marked(id, label, mark, danger, enabled)
}

/// [`small_button`] with `mark` before its label.
fn small_button_marked(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    mark: Option<AnyElement>,
    danger: bool,
    enabled: bool,
) -> Hovered<Stateful<Div>> {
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
        .tw_text_xs()
        .text_color(rgb(color))
        .children(mark)
        .child(label.into())
        .when(enabled, |b| b.cursor_pointer())
        .hover_now(move |b| match (enabled, danger) {
            (false, _) => b,
            (true, true) => b.border_color(rgb(DESTRUCTIVE)),
            (true, false) => b.border_color(border_hover()),
        })
        .when(!enabled, |b| b.opacity(0.5))
}

fn pairing_card(live: &Live, devices: &Devices, enabled: bool, clock: &Clock, cx: &Context<Root>) -> Div {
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
                        b.on_click(cx.listener(|this, _, _, cx| {
                            this.device_request(DeviceRequest::Pairing, cx);
                        }))
                    }),
                ),
        )
        .when_some(devices.code.as_ref(), |b, code| {
            let seconds = clock.seconds_until(code.expires_at);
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
                            .child(div().font_family(MONO).tw_text_3xl().child(code))
                            .child(
                                note(if seconds == 0 {
                                    "期限切れ".into()
                                } else {
                                    format!("あと {} 分 {} 秒", seconds / 60, seconds % 60)
                                })
                                .when(seconds == 0, |b| b.text_color(rgb(DESTRUCTIVE))),
                            ),
                    )
                    .child(note("• ブラウザ：新しい端末で Gasho を開き、このコードを入力する").leading_relaxed())
                    .child(note("• working server：そのマシンで次を実行する").leading_relaxed())
                    .child(command_line("pairing-command", command)),
            )
        })
}

fn updates_card(live: &Live, devices: &Devices, clock: &Clock, over: &Slots, cx: &Context<Root>) -> Div {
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
                        .child(note(latest_label(latest, clock)))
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
                            let mark = all.is_some().then(|| {
                                anim::spinner("devices-updating-all", "loader-circle", 14., anim::dimmed(PRIMARY_FG))
                                    .over(over)
                                    .into_any_element()
                            });
                            b.child(
                                button_marked("devices-update-all", all_label, mark, all_enabled)
                                    .tw_text_xs()
                                    .when(all_enabled, |b| {
                                        b.on_click(cx.listener(move |this, _, window, cx| {
                                            this.confirm_device_action(Confirm::UpdateAll(targets.clone()), window, cx)
                                        }))
                                    }),
                            )
                        })
                        .child(
                            small_button_marked(
                                "devices-latest",
                                if checking {
                                    "調べています…"
                                } else {
                                    "今すぐ調べる"
                                },
                                // It turns while it checks (`animate-spin`), in the button's half opacity.
                                Some(if checking {
                                    spinning("devices-checking", "refresh-cw", 14., rgb(FOREGROUND), 0.5, over)
                                } else {
                                    icon("refresh-cw", 14., rgb(FOREGROUND)).into_any_element()
                                }),
                                false,
                                checkable,
                            )
                            .when(checkable, |b| {
                                b.on_click(cx.listener(|this, _, _, cx| this.check_latest(cx)))
                            }),
                        ),
                ),
        )
        .child(update_row(0, hub, devices, clock, over, cx))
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
                clock,
                over,
                cx,
            )
        }))
}

fn latest_label(latest: Option<&LatestVersions>, clock: &Clock) -> String {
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
        .map(|at| format!("（{}に調べました）", clock.relative(at)))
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

fn update_row(
    i: usize,
    item: UpdateRow<'_>,
    devices: &Devices,
    clock: &Clock,
    over: &Slots,
    cx: &Context<Root>,
) -> Div {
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
            format!("オフライン・最後の接続 {}", time_label(item.last_seen, clock))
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
                // An update on its way spins before its step (gasho-web's `daemon-updates.tsx`).
                .when(!status.is_empty(), |b| match reported {
                    Some(_) => b.child(
                        row()
                            .gap(px(6.))
                            .child(spinning(
                                ("update-progress", i),
                                "loader-circle",
                                14.,
                                rgb(MUTED_FG),
                                1.,
                                over,
                            ))
                            .child(note(status)),
                    ),
                    None => b.child(note(status).when(updated, |b| b.text_color(rgb(EMERALD)))),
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
                            clock.relative(r.at),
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
                    b.child(note(clock.db_write_warning(f)).mt_1().text_color(rgb(DESTRUCTIVE)))
                })
                .when_some(failed, |b, f| {
                    b.child(
                        note(format!(
                            "{} への更新に失敗しました（{}）。{}",
                            f.version,
                            clock.relative(f.at),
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
                .tw_text_xs()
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

fn time_label(at: Option<f64>, clock: &Clock) -> String {
    at.filter(|&at| at > 0.)
        .map_or_else(|| "—".into(), |at| clock.relative(at))
}

/// gasho-web's `Badge` (soft): `success` in emerald, else `neutral` (`bg-neutral-800 text-neutral-300`, its dot
/// `bg-neutral-400`).
fn badge(label: &'static str, with_dot: bool, success: bool) -> Div {
    let (ground, text, dot) = if success {
        (soft(EMERALD), rgb(EMERALD_400), rgb(EMERALD))
    } else {
        (rgb(NEUTRAL_800), rgb(NEUTRAL_300), rgb(NEUTRAL_400))
    };
    row()
        .flex_none()
        .whitespace_nowrap()
        .gap(px(6.))
        .h_6()
        .px(px(10.))
        .rounded_full()
        .bg(ground)
        .text_color(text)
        .tw_text_xs()
        .font_weight(FontWeight::MEDIUM)
        .when(with_dot, |b| b.child(div().size(px(6.)).rounded_full().bg(dot)))
        .child(label)
}

fn device_table(
    live: &Live,
    devices: &Devices,
    enabled: bool,
    narrow: bool,
    clock: &Clock,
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
        let Some(sort) = devices.sort else {
            return std::cmp::Ordering::Equal;
        };
        let order = match sort {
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
    // Each row moves to where it is laid out anew as the rows shown or their order change (gasho-web's
    // `layout="position"`), but where less motion is asked for.
    let order = {
        let mut hasher = DefaultHasher::new();
        rows.iter().for_each(|d| d.id.hash(&mut hasher));
        hasher.finish()
    };
    let slide: Timing = if anim::motion_reduced(cx) {
        Tween::TRANSITION.lasting(0).into()
    } else {
        ROW_SLIDE.into()
    };
    let sort_header = |sort, label, width: Option<f32>| {
        let active = devices.sort == Some(sort);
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
                        .tw_text_xs()
                        .tabular_nums()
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
                                .tw_text_xs()
                                .child(sort_header(Sort::Name, "名前", None))
                                .child(sort_header(Sort::Kind, "種類", Some(140.)))
                                .child(sort_header(Sort::Created, "登録", Some(98.)))
                                .child(sort_header(Sort::Seen, "最後の接続", Some(98.)))
                                .child(div().w(px(198.)).flex_none()),
                        )
                    })
                    .children(rows.into_iter().enumerate().map(|(i, device)| {
                        anim::Slide::new(
                            SharedString::from(format!("device-{}", device.id)),
                            order,
                            slide,
                            device_row(i, device, live, enabled, narrow, clock, cx),
                        )
                    })),
            )
        })
        .into_any_element()
}

/// How a row of the table slides to where it is laid out anew (gasho-web's `DataTable`).
const ROW_SLIDE: DurationSpring = DurationSpring::new(0.55, 0.04);

fn device_row(
    i: usize,
    device: &DeviceInfo,
    live: &Live,
    enabled: bool,
    narrow: bool,
    clock: &Clock,
    cx: &Context<Root>,
) -> Div {
    let machine = device.kind == "machine";
    let online = machine
        && matches!(live.link, Link::Online)
        && live.machines.list.iter().any(|m| m.id == device.id && m.connected);
    let name = row()
        .flex_1()
        .min_w_0()
        .gap_2()
        .child(icon(if machine { "monitor" } else { "laptop" }, 16., rgb(SUBTLE_FG)))
        .child(
            div()
                .min_w_0()
                .truncate()
                .font_weight(FontWeight::MEDIUM)
                .child(device.name.clone()),
        )
        .when(device.current, |b| b.child(badge("この端末", false, true)));
    let kind = row()
        .flex_none()
        .whitespace_nowrap()
        .when(!narrow, |b| b.w(px(140.)))
        // A working server is connected or not; a browser says only what it is (`text-xs text-neutral-400`).
        .when(machine, |b| {
            b.child(if online {
                badge("接続中", true, true)
            } else {
                badge("未接続", true, false)
            })
        })
        .when(!machine, |b| b.child(note("ブラウザ")));
    let time = |label, at| {
        div()
            .text_right()
            .tw_text_sm()
            .flex_none()
            .when(narrow, |b| b.tw_text_xs().text_color(rgb(MUTED_FG)))
            .when(!narrow, |b| b.w(px(98.)))
            .child(if narrow {
                format!("{label} {}", time_label(at, clock))
            } else {
                time_label(at, clock)
            })
    };
    let actions = row()
        .justify_end()
        .gap_2()
        .flex_none()
        .when(!narrow, |b| b.w(px(198.)))
        .child(
            small_button(("device-rename", i), "名前を変更", None, false, enabled).when(enabled, |b| {
                let device = device.clone();
                b.on_click(cx.listener(move |this, _, window, cx| {
                    let opener = this.dialog_opener_now(window, cx);
                    if this.open_device_rename(&device, cx) {
                        this.dialog_opener = opener;
                        window.focus(&this.focus(DEVICE_NAME, cx), cx);
                    }
                }))
            }),
        )
        .child(
            small_button(("device-revoke", i), "取り消す", None, true, enabled).when(enabled, |b| {
                let device = device.clone();
                b.on_click(cx.listener(move |this, _, _, cx| this.open_device_revoke(&device, cx)))
            }),
        );
    let id = device.id.clone();
    let base = div()
        .debug_selector(move || format!("device-row-{id}"))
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
    fn a_heading_pressed_three_times_sorts_by_it_the_other_way_and_then_not() {
        let mut sort = (Some(Sort::Created), false);
        let mut press = |by| {
            sort = next_sort(sort.0, sort.1, by);
            sort
        };
        assert_eq!(press(Sort::Name), (Some(Sort::Name), false));
        assert_eq!(press(Sort::Name), (Some(Sort::Name), true));
        assert_eq!(press(Sort::Name), (None, false));
        assert_eq!(press(Sort::Seen), (Some(Sort::Seen), false));
    }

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

#[cfg(all(test, target_os = "linux"))]
mod dialog_tests {
    use super::*;
    use crate::ui::anim::Layer;
    use crate::ui::tests::root_for_test;

    fn device(id: &str, name: &str, kind: &str, current: bool) -> DeviceInfo {
        DeviceInfo {
            id: id.into(),
            kind: kind.into(),
            name: name.into(),
            created_at: 1.,
            last_seen_at: None,
            current,
        }
    }

    fn dialog(root: &Root) -> Option<&Dialog> {
        match &root.screen {
            Screen::Connected(live) => live.dialog.as_ref(),
            _ => None,
        }
    }

    fn open_rename(root: &Root) -> &DeviceDialog {
        match dialog(root) {
            Some(Dialog::DeviceRename(d)) => d,
            _ => panic!("the rename dialog must be open"),
        }
    }

    fn open_revoke(root: &Root) -> &DeviceDialog {
        match dialog(root) {
            Some(Dialog::DeviceRevoke(d)) => d,
            _ => panic!("the revoke dialog must be open"),
        }
    }

    fn names(root: &Root) -> Vec<&str> {
        root.devices.rows.iter().flatten().map(|d| d.name.as_str()).collect()
    }

    /// The devices' screen listing this device and a working server named "build".
    fn devices_root(cx: &mut Context<Root>) -> Root {
        let mut root = root_for_test("m1", "s1", cx);
        if let Screen::Connected(live) = &mut root.screen {
            live.route = Route::Devices;
            live.detail = None;
        }
        root.devices.rows = Some(vec![
            device("dev", "この Mac", "browser", true),
            device("dev2", "build", "machine", false),
        ]);
        root
    }

    /// gasho-hub's answer to the request sent, in place of the one that would come over HTTP.
    fn answer(root: &mut Root, result: Result<DeviceReply, String>, cx: &mut Context<Root>) {
        assert!(root.devices.http.take().is_some(), "a request must have been sent");
        root.device_answered(true, result, cx);
    }

    #[test]
    fn a_check_for_versions_and_an_update_on_its_way_turn_while_they_go_on() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(devices_root);
            root.update(cx, |root, cx| {
                let moving = |root: &Root, cx: &Context<Root>| {
                    let Screen::Connected(live) = &root.screen else {
                        unreachable!();
                    };
                    let over = Slots::default();
                    let _ = render(live, &root.devices, true, 800., &over, cx);
                    Layer::new(over).laid_out_ids()
                };
                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!();
                };
                live.machines.list = vec![
                    serde_json::from_value(serde_json::json!({
                        "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.60.0",
                        "update": {"canUpdate": true, "progress": {"version": "1.61.0", "step": "install", "at": 0}}
                    }))
                    .unwrap(),
                ]
                .into();
                live.machines.latest = Some(LatestVersions {
                    checking: true,
                    ..LatestVersions::default()
                });
                assert_eq!(moving(root, cx), ["devices-checking", "update-progress-1"]);

                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!();
                };
                live.machines.latest = Some(LatestVersions::default());
                live.machines.list[0].update = None;
                assert_eq!(moving(root, cx), Vec::<String>::new());
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn the_update_of_all_turns_a_loader_on_its_button_until_it_is_done() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(devices_root);
            root.update(cx, |root, cx| {
                let moving = |root: &Root, cx: &Context<Root>| {
                    let Screen::Connected(live) = &root.screen else {
                        unreachable!();
                    };
                    let over = Slots::default();
                    let _ = render(live, &root.devices, true, 800., &over, cx);
                    Layer::new(over).laid_out_ids()
                };
                let Screen::Connected(live) = &root.screen else {
                    unreachable!();
                };
                let mut all = UpdateAll::new(vec![UpdateTarget {
                    machine: None,
                    name: "Gasho サーバー".into(),
                    version: "1.61.0".into(),
                    back: false,
                }]);
                assert!(all.begin_next(&live.machines, Instant::now()).is_some());
                all.sent("r1".into());
                root.devices.all = Some(all);
                assert_eq!(moving(root, cx), ["devices-updating-all"]);

                // gasho-hub restarts once it is told to: nothing more to wait for.
                let all = root.devices.all.as_mut().expect("the run goes on");
                assert!(all.answered("r1", true, None));
                assert_eq!(moving(root, cx), Vec::<String>::new());
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn the_clock_draws_the_screen_again_only_once_a_time_shown_reads_otherwise() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(devices_root);
            root.update(cx, |root, cx| {
                let now = now_ms();
                let drawn = |root: &Root, cx: &Context<Root>| {
                    let Screen::Connected(live) = &root.screen else {
                        unreachable!();
                    };
                    let _ = render(live, &root.devices, true, 800., &root.parts.root_motion, cx);
                    root.devices.redraw_at.get()
                };
                root.devices.rows = Some(vec![DeviceInfo {
                    last_seen_at: Some(now - 30_000.),
                    ..device("dev2", "build", "machine", false)
                }]);
                // 「たった今」 until 45 seconds have passed since (gasho-web's `relativeTime`).
                assert_eq!(drawn(root, cx), now + 15_000.);
                assert!(!root.devices_tick(now + 14_000.));
                assert!(root.devices_tick(now + 15_000.));

                // A code's seconds left: drawn again as the next is to be shown.
                root.devices.code = Some(PairingCode {
                    code: "abcd".into(),
                    expires_at: now + 10_400.,
                });
                assert_eq!(drawn(root, cx), now + 900.);
                root.devices.code = Some(PairingCode {
                    code: "abcd".into(),
                    expires_at: now - 1.,
                });
                assert_eq!(drawn(root, cx), now + 15_000., "nothing more once it has expired");

                // An update not started in time is given up, and said to be.
                root.devices.pending.insert(
                    "r1".into(),
                    (
                        UpdateTarget {
                            machine: Some("m1".into()),
                            name: "m1".into(),
                            version: "1.0.0".into(),
                            back: false,
                        },
                        // Asked 10 seconds ago, so that it is given up before the time shown reads otherwise.
                        now - 10_000.,
                    ),
                );
                assert!(!root.devices_tick(now + 9_000.));
                assert!(root.devices_tick(now + 10_000.));
                assert!(root.devices.pending.is_empty());
                assert!(root.devices.error.is_some());

                // Off the screen, nothing it shows is drawn.
                if let Screen::Connected(live) = &mut root.screen {
                    live.route = Route::Home;
                }
                assert!(!root.devices_tick(now + 60_000.));
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn renames_another_device_in_a_dialog_that_keeps_a_refusal() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(devices_root);
            root.update(cx, |root, cx| {
                let build = device("dev2", "build", "machine", false);

                // Cancelling changes nothing.
                assert!(root.open_device_rename(&build, cx));
                let d = open_rename(root);
                assert_eq!(target_label(d), "working server「build」");
                assert_eq!(root.value(DEVICE_NAME, cx), "build");
                root.close_modal(cx);
                assert!(dialog(root).is_none());
                assert!(root.devices.http.is_none());
                assert_eq!(names(root), ["この Mac", "build"]);

                // The same name, or none, is not sent.
                assert!(root.open_device_rename(&build, cx));
                for name in ["build", "   "] {
                    root.set_value(DEVICE_NAME, name, cx);
                    root.save_device_name(cx);
                    assert!(!open_rename(root).busy);
                    assert!(root.devices.http.is_none());
                }

                // While the answer is awaited, the dialog cannot be closed.
                root.set_value(DEVICE_NAME, " ci ", cx);
                root.save_device_name(cx);
                assert!(open_rename(root).busy);
                root.close_modal(cx);
                assert!(open_rename(root).busy);

                // gasho-hub refuses: the dialog stays, saying why, and the name can be sent again.
                let refusal = "gasho-hub が 400 を返しました: 名前が長すぎます";
                answer(root, Err(refusal.into()), cx);
                let d = open_rename(root);
                assert!(!d.busy);
                assert_eq!(d.error.as_ref().map(|e| e.as_ref()), Some(refusal));
                assert!(root.devices.error.is_none());
                assert_eq!(names(root), ["この Mac", "build"]);
                root.device_name_edited(cx);
                assert!(open_rename(root).error.is_none());

                root.save_device_name(cx);
                assert!(open_rename(root).busy);
                answer(
                    root,
                    Ok(DeviceReply::Renamed {
                        id: "dev2".into(),
                        name: "ci".into(),
                    }),
                    cx,
                );
                assert!(dialog(root).is_none());
                assert_eq!(names(root), ["この Mac", "ci"]);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn revokes_another_device_in_a_dialog_that_keeps_a_refusal() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(devices_root);
            root.update(cx, |root, cx| {
                let build = device("dev2", "build", "machine", false);

                root.open_device_revoke(&build, cx);
                assert_eq!(
                    revoke_title(open_revoke(root)),
                    "working server「build」の登録を取り消しますか？"
                );
                root.close_modal(cx);
                assert!(dialog(root).is_none());
                assert!(root.devices.http.is_none());
                assert_eq!(names(root), ["この Mac", "build"]);

                root.open_device_revoke(&build, cx);
                root.revoke_device(cx);
                assert!(open_revoke(root).busy);
                root.close_modal(cx);
                assert!(open_revoke(root).busy);

                let refusal = "gasho-hub が 404 を返しました: 端末が見つかりません";
                answer(root, Err(refusal.into()), cx);
                let d = open_revoke(root);
                assert!(!d.busy);
                assert_eq!(d.error.as_ref().map(|e| e.as_ref()), Some(refusal));
                assert_eq!(names(root), ["この Mac", "build"]);

                root.revoke_device(cx);
                assert!(open_revoke(root).error.is_none());
                answer(root, Ok(DeviceReply::Revoked("dev2".into())), cx);
                assert!(dialog(root).is_none());
                assert_eq!(names(root), ["この Mac"]);
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn this_device_is_revoked_in_the_same_dialog_that_says_it_is_this_one() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(devices_root);
            root.update(cx, |root, cx| {
                let this = device("dev", "この Mac", "browser", true);
                root.open_device_revoke(&this, cx);
                let d = open_revoke(root);
                assert!(d.current);
                assert_eq!(revoke_title(d), "このブラウザの登録を取り消しますか？");
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn a_browser_is_named_as_one() {
        let d = DeviceDialog::new(&device("dev3", "Firefox", "browser", false));
        assert_eq!(revoke_title(&d), "ブラウザ「Firefox」の登録を取り消しますか？");
    }

    /// A window on the devices' screen listing alpha, beta and gamma, registered in that order.
    fn table(app: &mut gpui::TestAppContext) -> (Entity<Root>, &mut gpui::VisualTestContext) {
        let (root, cx) = crate::ui::parts::window_for_test(app, |cx| {
            let mut root = devices_root(cx);
            root.devices.rows = Some(
                ["alpha", "beta", "gamma"]
                    .into_iter()
                    .enumerate()
                    .map(|(i, name)| DeviceInfo {
                        created_at: i as f64,
                        ..device(name, name, "browser", false)
                    })
                    .collect(),
            );
            root
        });
        redraw(&root, cx);
        (root, cx)
    }

    fn redraw(root: &Entity<Root>, cx: &mut gpui::VisualTestContext) {
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    fn top(cx: &mut gpui::VisualTestContext, id: &'static str) -> f32 {
        let selector: &'static str = format!("device-row-{id}").leak();
        f32::from(cx.debug_bounds(selector).expect("drawn").top())
    }

    // gasho-web's `DataTable`: `layout="position"` by `{ type: "spring", duration: 0.55, bounce: 0.04 }`.
    #[gpui::test]
    fn the_rows_slide_to_their_places_as_the_order_turns(app: &mut gpui::TestAppContext) {
        let (root, cx) = table(app);
        let (first, last) = (top(cx, "alpha"), top(cx, "gamma"));
        assert!(first < last);
        root.update(cx, |root, _| root.devices.change_sort(Sort::Created));
        redraw(&root, cx);
        assert_eq!(top(cx, "alpha"), first, "drawn where it was as it sets off");
        cx.executor().advance_clock(Duration::from_millis(150));
        redraw(&root, cx);
        let along = (top(cx, "alpha") - first) / (last - first);
        let want = ROW_SLIDE.run().at(0.15 / 0.55);
        // Within a pixel, as the rows are laid out to whole pixels.
        let pixel = 1. / (last - first);
        assert!((along - want).abs() <= pixel, "{along}, not {want}");
        cx.executor().advance_clock(Duration::from_millis(400));
        redraw(&root, cx);
        assert_eq!((top(cx, "alpha"), top(cx, "gamma")), (last, first));
        assert_eq!(ROW_SLIDE, DurationSpring::new(0.55, 0.04));
    }

    // `layout={reduce ? false : "position"}`.
    #[gpui::test]
    fn the_rows_go_to_their_places_at_once_where_less_motion_is_asked_for(app: &mut gpui::TestAppContext) {
        let (root, cx) = table(app);
        cx.update(|_, cx| anim::set_motion_reduced(cx, true));
        let (first, last) = (top(cx, "alpha"), top(cx, "gamma"));
        root.update(cx, |root, _| root.devices.change_sort(Sort::Created));
        redraw(&root, cx);
        assert_eq!((top(cx, "alpha"), top(cx, "gamma")), (last, first));
    }
}
