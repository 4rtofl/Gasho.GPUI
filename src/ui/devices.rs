// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use std::{borrow::Cow, cell::Cell, collections::HashMap, time::Duration};

use gasho_gpui::{
    bulk_update::{self, UpdateAll, UpdateTarget},
    direct,
    hub::{self, DeviceInfo, PairingCode},
    i18n,
    state::{ClientToHub, CommandResult, not_connected},
    trial::devices_text,
    usage::now_ms,
};
use gasho_gpui_ui_kit::confirm::{ConfirmText, Confirmed};
use gpui::{
    App, Context, Div, ElementId, Entity, FontWeight, ScrollHandle, SharedString, Stateful, Task, Window, div,
    prelude::*, px,
};
use web_time::Instant;

use super::accounts::unified::Triggers;
use super::anim::{HoverColorsExt, Hovered};
use super::tab_stops::Stops;
use super::theme::TwText;
use super::trial;
use super::{
    Link, Live, Root, Route, Screen,
    clock::Clock,
    dialogs::{
        Answer, Asked, Control, Dialog, DialogFocus, error_text, field_label, pressable_button, primary, secondary,
        sent_field,
    },
    icons::icon,
    input::{InputEvent, TextInput},
    theme::{BACKGROUND, FOREGROUND, MONO, MUTED_FG, RADIUS_XL, border},
    tooltip,
};

pub(super) mod cards;
pub(super) mod register;
mod view;
#[cfg(all(test, target_os = "linux"))]
mod view_tests;

pub(super) use cards::AppUpdate;
pub(super) use view::DevicesView;

/// What the dialog of an update asks before it starts (gasho-web's `ConfirmUpdate`, `ConfirmServerUpdate` and
/// `ConfirmUpdateEverything`), and this app's own.
pub enum UpdateAsk {
    One(UpdateTarget),
    All(Vec<UpdateTarget>),
    /// This app, to the version.
    #[cfg_attr(
        any(feature = "canary", target_family = "wasm", target_os = "android"),
        allow(dead_code)
    )]
    App(String),
    /// Several at once, or a Senju alone, in Gasho Canary (update-together).
    #[cfg_attr(not(feature = "canary"), allow(dead_code))]
    Together(trial::TogetherAsk),
}

/// Updating one, or all with 「すべて更新」, asked in a dialog over the screen first.
pub struct UpdateDialog {
    pub ask: UpdateAsk,
    /// The update's command, until it is answered: the dialog stays open, 「始めています…」.
    pub busy: Option<Asked>,
}

/// Revoking a device's registration, in a dialog over the screen.
pub struct DeviceRevoke {
    /// What is revoked now: of a machine, each of `beside` in its turn, and the one refused once more.
    pub id: String,
    /// Its name when the dialog opened, which the dialog says.
    pub name: String,
    pub kind: String,
    /// It is this device: revoking it takes this one back to the pairing screen.
    pub current: bool,
    /// What else is registered from the same machine and is left, whose registrations are revoked after its own.
    beside: Vec<String>,
    /// It opened with something in `beside`.
    of_several: bool,
    /// Who waits for the answer to the request sent.
    pub busy: Option<Answer>,
    /// The files not saved were asked about, and are left.
    leaves: bool,
}

impl DeviceRevoke {
    pub(super) fn new(device: &DeviceInfo) -> Self {
        Self {
            id: device.id.clone(),
            name: device.name.clone(),
            kind: device.kind.clone(),
            current: device.current,
            beside: vec![],
            of_several: false,
            busy: None,
            leaves: false,
        }
    }
}

/// Renaming another device, in a dialog over the screen.
pub struct DeviceDialog {
    pub id: String,
    /// Its name when the dialog opened, which the dialog says.
    pub name: String,
    /// The request was sent and its answer is still to come.
    pub busy: bool,
    /// Why gasho-hub did not do it: the dialog stays open to try again.
    pub error: Option<SharedString>,
}

impl DeviceDialog {
    pub(super) fn new(device: &DeviceInfo) -> Self {
        Self {
            id: device.id.clone(),
            name: device.name.clone(),
            busy: false,
            error: None,
        }
    }

    /// Its request was sent.
    fn waits(&mut self) {
        self.busy = true;
        self.error = None;
    }

    fn refused(&mut self, error: SharedString) {
        self.busy = false;
        self.error = Some(error);
    }
}

/// Whether 「変更する」 renames the device to the name written: another name than it has.
pub(super) fn rename_ready(d: &DeviceDialog, name: &Entity<TextInput>, cx: &App) -> bool {
    let input = name.read(cx);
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

/// What is said of a device gasho-hub does not have any more, over the screen: with it gone, its dialog has nothing left
/// to do. The band has a button that reads the list again ([`Root::read_devices_again`]).
pub(super) fn device_gone() -> Cow<'static, str> {
    i18n::text("devices-gone")
}

/// Why gasho-hub did not do what was asked of the devices.
#[derive(Debug, PartialEq, Eq)]
enum Refusal {
    /// The device to rename or to revoke is not registered any more.
    Gone,
    Said(String),
}

impl From<&str> for Refusal {
    fn from(said: &str) -> Self {
        Self::Said(said.into())
    }
}

/// The refusal `error` is, of a request that names a device or not.
fn refusal(names_device: bool, error: hub::Error) -> Refusal {
    match error {
        hub::Error::NotFound(_) if names_device => Refusal::Gone,
        error => Refusal::Said(error.to_string()),
    }
}

/// What the 端末 screen keeps and shows ([`DevicesView`]).
pub(super) struct Devices {
    /// The devices registered, as gasho-hub listed them.
    pub(super) rows: Option<Vec<DeviceInfo>>,
    /// Why they were not read, which shows in the browsers' place.
    pub(super) error: Option<String>,
    http: Option<DeviceHttp>,
    reload: bool,
    clock: Option<Task<()>>,
    /// When a time the screen shows, as last drawn, first reads otherwise: the clock draws it again only then.
    pub(super) redraw_at: Cell<f64>,
    pending: HashMap<String, (UpdateTarget, f64)>,
    started: HashMap<Option<String>, String>,
    /// 「すべて更新」: the run under way, or the last one, whose failures the cards say until the next or until the screen
    /// is left.
    all: Option<UpdateAll>,
    /// Where the page is scrolled to.
    pub(super) scroll: ScrollHandle,
    /// The page is to be scrolled to the updates as it is next drawn (gasho-web's `#/devices` with `section: "updates"`).
    to_updates: Cell<bool>,
    /// The focus of the screen's controls Tab goes among.
    pub(super) stops: Stops,
    /// Where the cards' 「…」s were laid out, by card: their menus open under them.
    pub(super) triggers: Triggers,
}

impl Devices {
    pub(super) fn new() -> Self {
        Self {
            rows: None,
            error: None,
            http: None,
            reload: false,
            clock: None,
            redraw_at: Cell::new(0.),
            pending: HashMap::new(),
            started: HashMap::new(),
            all: None,
            scroll: ScrollHandle::new(),
            to_updates: Cell::new(false),
            stops: Stops::default(),
            triggers: Triggers::default(),
        }
    }

    /// Scrolls the page to the updates as it is next drawn.
    pub(super) fn show_updates(&self) {
        self.to_updates.set(true);
    }

    /// The connection was lost: 「すべて更新」 keeps what it did, and goes on once this app is connected again (gasho-web's
    /// run, which the connection does not end).
    pub(super) fn connection_lost(&mut self) {
        self.pending.clear();
        if let Some(all) = &mut self.all {
            all.connection_lost();
        }
    }

    /// Leaving the screen: the one being updated goes on, the rest are not started, and the failures are forgotten.
    pub(super) fn leave(&mut self) {
        if let Some(all) = &mut self.all {
            all.cancel();
        }
    }

    fn updating_all(&self) -> bool {
        self.all.as_ref().is_some_and(|all| !all.is_finished())
    }

    fn update_pending(&self, machine: Option<&str>) -> bool {
        self.pending
            .values()
            .any(|(target, _)| target.machine.as_deref() == machine)
    }
}

impl Root {
    pub(super) fn devices_open(&self, cx: &App) -> bool {
        matches!(&self.screen, Screen::Connected(live) if live.route == Route::Devices)
            || trial::machines_shown(self, cx)
    }

    pub(super) fn devices_reset(&mut self, cx: &mut Context<Self>) {
        self.devices.update(cx, |devices, cx| devices.reset(cx));
        self.together = trial::Together::default();
    }

    pub(super) fn devices_reload(&mut self, cx: &mut Context<Self>) {
        if !self.devices_open(cx) || self.task.is_some() {
            return;
        }
        if self.devices.read(cx).page.clock.is_none() {
            let executor = cx.background_executor().clone();
            let clock = cx.spawn(async move |this, cx| {
                loop {
                    executor.timer(Duration::from_secs(1)).await;
                    let keep = this.update(cx, |this, cx| {
                        if !this.devices_open(cx) && this.devices.read(cx).page.pending.is_empty() {
                            this.devices.update(cx, |devices, _| devices.page.clock = None);
                            return false;
                        }
                        this.devices_tick(now_ms(), cx);
                        true
                    });
                    if !matches!(keep, Ok(true)) {
                        break;
                    }
                }
            });
            self.devices.update(cx, |devices, _| devices.page.clock = Some(clock));
        }
        let waits = self.devices.update(cx, |devices, _| {
            let waits = devices.page.http.is_some();
            devices.page.reload |= waits;
            waits
        });
        // gasho-daemon alone, on its direct way, has no list of devices.
        let listed = (self.connection.connected()).is_some_and(|connected| !direct::is_direct(&connected.server));
        if !waits && listed {
            self.device_request(DeviceRequest::List, cx);
        }
    }

    /// What a second's passing does: an update not started in time is given up. Draws again what reads otherwise, and
    /// says whether any does.
    fn devices_tick(&mut self, now: f64, cx: &mut Context<Self>) -> bool {
        let open = self.devices_open(cx);
        let (given_up, waiting, due) = self.devices.update(cx, |devices, _| {
            let page = &mut devices.page;
            let pending = page.pending.len();
            page.pending.retain(|_, (_, at)| now - *at < 20_000.);
            let waiting: Vec<String> = page.pending.keys().cloned().collect();
            (waiting.len() != pending, waiting, open && now >= page.redraw_at.get())
        });
        if given_up {
            let asked = self.change_update_dialog(cx, |d| {
                let asked = d.busy.take_if(|asked| !waiting.contains(&asked.request_id))?;
                // As gasho-web's `sendCommand` that is not answered.
                asked.answer.failed(SharedString::from(i18n::text("common-no-reply")));
                Some(())
            });
            // Of 「すべて更新」 left with the screen, gasho-web does not tell.
            if asked.flatten().is_none() && open {
                self.notice = Some(i18n::text("devices-start-unconfirmed").into());
            }
        }
        if given_up {
            cx.notify();
        } else if due {
            // The registration over the screen counts down by the same clock.
            if self.registering(cx) {
                self.overlay.update(cx, |_, cx| cx.notify());
            }
            self.devices.update(cx, |_, cx| cx.notify());
        }
        given_up || due
    }

    /// Sends `request` unless another waits for its answer: whether it was sent.
    fn device_request(&mut self, request: DeviceRequest, cx: &mut Context<Self>) -> bool {
        let Some(connected) = self.connection.connected() else {
            return false;
        };
        let http = self.devices.read(cx).page.http.as_ref();
        if self.task.is_some() || http.is_some_and(|http| http.blocks(&request)) {
            return false;
        }
        let listing = matches!(request, DeviceRequest::List);
        let in_dialog = matches!(
            request,
            DeviceRequest::Pairing | DeviceRequest::Rename { .. } | DeviceRequest::Revoke(_)
        );
        let names_device = matches!(request, DeviceRequest::Rename { .. } | DeviceRequest::Revoke(_));
        let server = connected.server.clone();
        let device = connected.device.clone();
        let agent = self.agent.clone();
        let work = cx.background_executor().spawn(async move {
            match request {
                DeviceRequest::List => hub::list_devices(&agent, &server, &device).await.map(DeviceReply::List),
                DeviceRequest::Pairing => hub::create_pairing_code(&agent, &server, &device)
                    .await
                    .map(DeviceReply::Pairing),
                DeviceRequest::Rename { id, name } => hub::rename_device(&agent, &server, &device, &id, &name)
                    .await
                    .map(|()| DeviceReply::Renamed { id, name }),
                DeviceRequest::Revoke(id) => hub::revoke_device(&agent, &server, &device, &id)
                    .await
                    .map(|()| DeviceReply::Revoked(id)),
            }
        });
        let task = cx.spawn(async move |this, cx| {
            let result = work.await;
            this.update(cx, |this, cx| {
                this.devices.update(cx, |devices, _| devices.page.http = None);
                this.device_answered(in_dialog, result.map_err(|error| refusal(names_device, error)), cx);
            })
            .ok();
        });
        self.devices.update(cx, |devices, cx| {
            let page = &mut devices.page;
            page.error = None;
            let before = page.http.replace(DeviceHttp { listing, _task: task });
            // The GET can still finish, but its result could be stale after this action.
            page.reload |= before.is_some();
            cx.notify();
        });
        true
    }

    /// What gasho-hub answered: a change closes its dialog and shows in the list, a refusal stays in the dialog, unless
    /// the device is gone. The list, or why it was not read, shows in the screen alone.
    fn device_answered(&mut self, in_dialog: bool, result: Result<DeviceReply, Refusal>, cx: &mut Context<Self>) {
        // One of a machine's that is gone meanwhile is as it was asked to be: what is left of the machine goes on.
        let result = match (result, &self.overlay.read(cx).dialog) {
            (Err(Refusal::Gone), Some(Dialog::DeviceRevoke(d))) if d.of_several && d.busy.is_some() => {
                Ok(DeviceReply::Revoked(d.id.clone()))
            }
            (result, _) => result,
        };
        let changed = matches!(result, Ok(DeviceReply::Renamed { .. } | DeviceReply::Revoked(_)));
        let reload = (self.devices).update(cx, |devices, _| std::mem::take(&mut devices.page.reload));
        if reload || changed {
            self.devices_reload(cx);
        }
        match result {
            Ok(DeviceReply::List(rows)) => {
                self.devices.update(cx, |devices, cx| {
                    devices.page.rows = Some(rows);
                    cx.notify();
                });
                return;
            }
            Ok(DeviceReply::Pairing(code)) => self.code_issued(Ok(code), cx),
            Ok(DeviceReply::Renamed { id, name }) => {
                self.devices.update(cx, |devices, _| {
                    if let Some(row) = devices.page.rows.iter_mut().flatten().find(|d| d.id == id) {
                        row.name = name;
                    }
                });
                self.close_device_dialog(cx);
            }
            Ok(DeviceReply::Revoked(id)) => {
                self.devices.update(cx, |devices, _| {
                    if let Some(rows) = &mut devices.page.rows {
                        rows.retain(|d| d.id != id);
                    }
                });
                // The dialog is of the next one from now on: pressed again after a refusal, it asks for that one.
                let next = match &mut self.overlay.as_mut(cx).dialog {
                    Some(Dialog::DeviceRevoke(d)) => d.beside.pop().inspect(|next| d.id.clone_from(next)),
                    _ => None,
                };
                match next {
                    None => self.close_device_dialog(cx),
                    Some(next) => {
                        if !self.device_request(DeviceRequest::Revoke(next), cx)
                            && let Some(Dialog::DeviceRevoke(d)) = &mut self.overlay.as_mut(cx).dialog
                        {
                            // Not asked for: the dialog stays, to be pressed again.
                            d.busy = None;
                        }
                    }
                }
            }
            Err(Refusal::Gone) => {
                self.close_device_dialog(cx);
                self.notice = Some(device_gone().into());
            }
            Err(Refusal::Said(error)) if in_dialog && self.registering(cx) => self.code_issued(Err(error), cx),
            Err(Refusal::Said(error)) if in_dialog => {
                // Else its dialog went with the screen it was over.
                if !self.device_refused(error.clone().into(), cx) {
                    self.notice = Some(error.into());
                }
            }
            Err(Refusal::Said(error)) => {
                self.devices.update(cx, |devices, cx| {
                    devices.page.error = Some(error);
                    cx.notify();
                });
                return;
            }
        }
        cx.notify();
    }

    /// 「一覧を読み込み直す」 of the band [`device_gone`]: the devices' screen, its list read again.
    pub(super) fn read_devices_again(&mut self, cx: &mut Context<Self>) {
        self.notice = None;
        if self.devices_open(cx) {
            self.devices_reload(cx);
        } else {
            trial::open_devices(self, cx);
        }
        cx.notify();
    }

    /// The dialog open that renames a device.
    fn change_device_rename(&self, cx: &mut App, change: impl FnOnce(&mut DeviceDialog)) {
        if let Some(Dialog::DeviceRename(d, _)) = &mut self.overlay.as_mut(cx).dialog {
            change(d);
        }
    }

    /// What the dialog open asked of a device was refused: whether it was there to say why.
    pub(super) fn device_refused(&self, error: SharedString, cx: &mut App) -> bool {
        match &mut self.overlay.as_mut(cx).dialog {
            Some(Dialog::DeviceRename(d, _)) => d.refused(error),
            Some(Dialog::DeviceRevoke(d)) => {
                if let Some(answer) = d.busy.take() {
                    answer.failed(error);
                }
            }
            _ => return false,
        }
        true
    }

    fn close_device_dialog(&mut self, cx: &mut App) {
        let closed = (self.overlay.as_mut(cx).dialog)
            .take_if(|dialog| matches!(dialog, Dialog::DeviceRename(..) | Dialog::DeviceRevoke(_)));
        if let Some(Dialog::DeviceRevoke(DeviceRevoke { busy: Some(answer), .. })) = closed {
            answer.done();
        }
    }

    /// A machine has another name where this app keeps how it is connected to: so it is named in Gasho too.
    #[cfg(feature = "canary")]
    pub(super) fn rename_machine(&mut self, id: String, name: String, cx: &mut Context<Self>) {
        self.device_request(DeviceRequest::Rename { id, name }, cx);
    }

    /// Opens the dialog that renames `device`, with its name written: whether it opened.
    fn open_device_rename(&mut self, device: &DeviceInfo, cx: &mut Context<Self>) -> bool {
        if !matches!(&self.screen, Screen::Connected(live) if !live.modal_busy(cx)) {
            return false;
        }
        // As gasho-web's: the name written, selected.
        let name = self.devices.read(cx).name.clone();
        name.update(cx, |input, cx| {
            input.set_text(&device.name, cx);
            // The whole name selected, to be typed over (gasho-web's `input.select()`).
            input.select_all(cx);
        });
        self.open_dialog(Dialog::DeviceRename(DeviceDialog::new(device), name), cx);
        true
    }

    pub(super) fn open_device_revoke(
        &mut self,
        device: &DeviceInfo,
        beside: Vec<String>,
        cx: &mut Context<Self>,
    ) -> bool {
        if !matches!(&self.screen, Screen::Connected(live) if !live.modal_busy(cx)) {
            return false;
        }
        let revoke = DeviceRevoke {
            of_several: !beside.is_empty(),
            beside,
            ..DeviceRevoke::new(device)
        };
        self.open_dialog(Dialog::DeviceRevoke(revoke), cx);
        true
    }

    /// Renames the device to the name written, unless it is empty or the same.
    pub(super) fn save_device_name(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::DeviceRename(d, name)) = (match &self.screen {
            Screen::Connected(live) => live.dialog(cx),
            _ => None,
        }) else {
            return;
        };
        let name = name.read(cx);
        if name.is_composing() {
            return;
        }
        let name = name.text().trim().to_owned();
        if d.busy || name.is_empty() || name == d.name {
            return;
        }
        let id = d.id.clone();
        if self.device_request(DeviceRequest::Rename { id, name }, cx) {
            self.change_device_rename(cx, DeviceDialog::waits);
        }
        cx.notify();
    }

    /// 「取り消す」 of the dialog. Of this device, it goes back to the pairing screen: gasho-web reloads the page then,
    /// which asks first while a file is not saved.
    pub(super) fn confirm_device_revoke(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Confirmed {
        let asks = match &mut self.overlay.as_mut(cx).dialog {
            Some(Dialog::DeviceRevoke(d)) => d.current && !std::mem::take(&mut d.leaves),
            _ => false,
        };
        if !asks || !self.unsaved_files(cx) {
            return self.revoke_device(cx);
        }
        self.leave_unsaved(window, cx, |this, window, cx| {
            if let Some(Dialog::DeviceRevoke(d)) = &mut this.overlay.as_mut(cx).dialog {
                d.leaves = true;
            }
            this.confirm_again(window, cx);
        });
        Confirmed::NotStarted
    }

    fn revoke_device(&mut self, cx: &mut Context<Self>) -> Confirmed {
        let (id, current) = match &self.overlay.read(cx).dialog {
            Some(Dialog::DeviceRevoke(d)) if d.busy.is_none() => (d.id.clone(), d.current),
            _ => return Confirmed::NotStarted,
        };
        // This one's own registration is taken back by signing out, which shows the pairing screen.
        let begins = if current {
            self.task.is_none()
        } else {
            self.device_request(DeviceRequest::Revoke(id), cx)
        };
        if !begins {
            return Confirmed::NotStarted;
        }
        let (answer, awaited) = Answer::new();
        if let Some(Dialog::DeviceRevoke(d)) = &mut self.overlay.as_mut(cx).dialog {
            d.busy = Some(answer);
        }
        if current {
            self.logout(true, cx);
        }
        cx.notify();
        awaited.confirmed(cx)
    }

    /// The field a registered device's new name is typed in, while it can be: its dialog is open, with nothing over it,
    /// and the name sent does not wait for its answer (gasho-web's `disabled={busy}`).
    pub(super) fn device_name_field<'a>(&self, cx: &'a App) -> Option<&'a Entity<TextInput>> {
        match &self.screen {
            Screen::Connected(live) if !self.palette_open(cx) => match live.dialog(cx) {
                Some(Dialog::DeviceRename(d, name)) if !d.busy => Some(name),
                _ => None,
            },
            _ => None,
        }
    }

    /// What the field of a device's new name says, as [`Root::input_event`] takes it from the window's own fields.
    pub(super) fn device_name_event(&mut self, event: &InputEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.device_name_field(cx).is_none() {
            return;
        }
        match event {
            InputEvent::Submit => self.save_device_name(cx),
            InputEvent::Edited => self.device_name_edited(cx),
            InputEvent::Tab { back } => {
                self.tab_dialog(*back, window, cx);
            }
            _ => {}
        }
    }

    /// The name is written again: what was refused for the last one no longer stands.
    pub(super) fn device_name_edited(&mut self, cx: &mut Context<Self>) {
        self.change_device_rename(cx, |d| {
            if !d.busy {
                d.error = None;
            }
        });
    }

    pub(super) fn confirm_device_action(&mut self, ask: UpdateAsk, window: &Window, cx: &mut Context<Self>) {
        // Closed, the dialog gives the focus back to the button it was opened from, as Radix's does.
        let opener = self.dialog_opener_now(window, cx);
        self.open_dialog(Dialog::DeviceUpdate(UpdateDialog { ask, busy: None }), cx);
        self.dialog_opener = opener;
    }

    /// 「すべて更新」: asked first, with what it updates in its order.
    pub(super) fn ask_update_all(&mut self, window: &Window, cx: &mut Context<Self>) {
        if trial::ask_update_together(self, window, cx) {
            return;
        }
        let Screen::Connected(live) = &self.screen else {
            return;
        };
        let targets = bulk_update::targets(&live.machines);
        if !targets.is_empty() && !self.devices.read(cx).page.updating_all() {
            self.confirm_device_action(UpdateAsk::All(targets), window, cx);
        }
    }

    fn update_dialog<'a>(&self, cx: &'a App) -> Option<&'a UpdateDialog> {
        match &self.overlay.read(cx).dialog {
            Some(Dialog::DeviceUpdate(d)) => Some(d),
            _ => None,
        }
    }

    fn change_update_dialog<T>(&self, cx: &mut App, change: impl FnOnce(&mut UpdateDialog) -> T) -> Option<T> {
        match &mut self.overlay.as_mut(cx).dialog {
            Some(Dialog::DeviceUpdate(d)) => Some(change(d)),
            _ => None,
        }
    }

    /// 「更新する」 of the dialog: one update starts and the dialog waits for its answer; 「すべて更新」 closes it and
    /// its run starts, and so does this app's download, which its card tells of.
    pub(super) fn run_device_update(&mut self, cx: &mut Context<Self>) -> Confirmed {
        if trial::run_update_together(self, cx) {
            return Confirmed::NotStarted;
        }
        let Some(d) = self.update_dialog(cx).filter(|d| d.busy.is_none()) else {
            return Confirmed::NotStarted;
        };
        match &d.ask {
            UpdateAsk::All(targets) => {
                let targets = targets.clone();
                self.overlay.as_mut(cx).dialog = None;
                self.start_update_all(targets, cx);
            }
            UpdateAsk::App(_) => {
                self.overlay.as_mut(cx).dialog = None;
                self.start_update(cx);
            }
            UpdateAsk::Together(_) => {}
            UpdateAsk::One(target) => {
                let target = target.clone();
                let page = &self.devices.read(cx).page;
                if page.update_pending(target.machine.as_deref()) || page.updating_all() {
                    return Confirmed::NotStarted;
                }
                self.devices.update(cx, |devices, _| {
                    if let Some(all) = &mut devices.page.all {
                        all.failures.remove(&target.machine);
                    }
                });
                let sent = self.send_update(target, cx).map_err(SharedString::from);
                cx.notify();
                return self.awaits(sent, cx);
            }
        }
        cx.notify();
        Confirmed::NotStarted
    }

    pub(super) fn check_latest(&mut self, cx: &mut Context<Self>) {
        if let Screen::Connected(live) = &self.screen
            && matches!(live.link, Link::Online)
            && let Err(error) = live.send(&ClientToHub::LatestCheck)
        {
            self.notice = Some(error.to_string().into());
            cx.notify();
        }
    }

    /// Sends the command that updates `target`, and waits for its answer (`devices_result`).
    fn send_update(&mut self, target: UpdateTarget, cx: &mut Context<Self>) -> Result<String, String> {
        if self.devices.read(cx).page.update_pending(target.machine.as_deref()) {
            return Err(i18n::text("devices-already-starting").into());
        }
        let request_id = self.request_id();
        let Screen::Connected(live) = &self.screen else {
            return Err(not_connected().into());
        };
        if !matches!(live.link, Link::Online) {
            return Err(not_connected().into());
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
        self.devices.update(cx, |devices, _| {
            let pending = &mut devices.page.pending;
            pending.insert(request_id.clone(), (target, now_ms()));
        });
        Ok(request_id)
    }

    fn start_update_all(&mut self, targets: Vec<UpdateTarget>, cx: &mut Context<Self>) {
        if targets.is_empty() || self.devices.read(cx).page.updating_all() {
            return;
        }
        self.devices
            .update(cx, |devices, _| devices.page.all = Some(UpdateAll::new(targets)));
        self.update_all_step(cx);
    }

    /// Goes on with 「すべて更新」: looks at the update being waited for, and starts the next once it is done.
    pub(super) fn update_all_step(&mut self, cx: &mut Context<Self>) {
        trial::update_together_step(self, cx);
        if !self.devices.read(cx).page.updating_all() {
            return;
        }
        loop {
            let Screen::Connected(live) = &self.screen else {
                return;
            };
            let now = Instant::now();
            let online = matches!(live.link, Link::Online);
            let next = self.devices.update(cx, |devices, _| {
                let all = devices.page.all.as_mut()?;
                all.observe(&live.machines, online, now);
                // The next waits for the connection.
                online.then(|| all.begin_next(&live.machines, now)).flatten()
            });
            let Some(target) = next else {
                break;
            };
            let sent = self.send_update(target, cx);
            let started = sent.is_ok();
            self.devices.update(cx, |devices, _| {
                if let Some(all) = &mut devices.page.all {
                    match sent {
                        Ok(request_id) => all.sent(request_id),
                        Err(error) => all.send_failed(&error),
                    }
                }
            });
            if started {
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
        cx.notify();
    }

    pub(super) fn devices_result(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        if trial::update_together_result(self, request_id, result, cx) {
            return;
        }
        let answered = self.devices.update(cx, |devices, _| {
            let page = &mut devices.page;
            let (target, _) = page.pending.remove(request_id)?;
            let in_all =
                (page.all.as_mut()).is_some_and(|all| all.answered(request_id, result.ok, result.error.as_deref()));
            if result.ok {
                page.started.insert(target.machine, target.version);
            }
            Some(in_all)
        });
        let Some(in_all) = answered else {
            return;
        };
        let asked = self.change_update_dialog(cx, |d| {
            let asked = Asked::take(&mut d.busy, request_id)?;
            if result.ok {
                asked.answer.done();
            } else {
                let error = result.error.clone();
                let error = error.unwrap_or_else(|| i18n::text("devices-start-failed").into());
                asked.answer.failed(SharedString::from(error));
            }
            Some(())
        });
        if asked.flatten().is_some() {
            if result.ok {
                self.overlay.as_mut(cx).dialog = None;
            }
        } else if !result.ok && !in_all && self.devices_open(cx) {
            // Off the screen, as `devices_tick`.
            self.notice = Some(super::failed(&i18n::text("devices-start-failed-why"), result));
        }
        self.update_all_step(cx);
        cx.notify();
    }
}

impl Clock {
    /// The whole seconds left until `at`, rounded.
    fn seconds_until(&self, at: f64) -> u64 {
        let seconds = ((at - self.now) / 1000.).round().max(0.);
        if seconds > 0. {
            self.changes_at(at - (seconds - 0.5) * 1000.);
        }
        seconds as u64
    }
}

/// Where the sentence at the top is among what the page holds: under its heading.
const UPDATES_ITEM: usize = 1;

/// Renaming another device: its name written over, as gasho-web's `RenameDialog`.
pub(super) fn render_rename(
    d: &DeviceDialog,
    name: &Entity<TextInput>,
    focus: &DialogFocus,
    cx: &Context<Root>,
) -> impl IntoElement {
    let ready = rename_ready(d, name, cx);
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .tw_text_base()
                .debug_selector(|| "device-rename-title".into())
                .font_weight(FontWeight::SEMIBOLD)
                .child(i18n::text("common-rename")),
        )
        .child(
            div()
                .debug_selector(|| "device-rename-field".into())
                .mt_4()
                .child(field_label(i18n::text("common-name")).child(sent_field(name, d.busy))),
        )
        .children(error_text(d.error.clone()).map(|e| div().mt_2().child(e)))
        .child(
            div()
                .mt_5()
                .flex()
                .justify_end()
                .gap_2()
                .child(pressable_button(
                    secondary("device-rename-cancel", i18n::text("common-cancel"), !d.busy),
                    focus.get(&Control::Cancel),
                    !d.busy,
                    cx,
                    |this, _, cx| this.close_modal(cx),
                ))
                .child(pressable_button(
                    primary(
                        "device-rename-save",
                        i18n::text(if d.busy { "common-changing" } else { "common-change" }),
                        ready,
                    ),
                    focus.get(&Control::Confirm),
                    ready,
                    cx,
                    |this, _, cx| this.save_device_name(cx),
                )),
        )
}

/// The link to the changes from the running version to the one an update takes it to, on GitHub (gasho-web's
/// `ChangesLink`).
fn changes_link(id: impl Into<ElementId>, from: &str, url: String, cx: &Context<Root>) -> Hovered<Stateful<Div>> {
    let id = id.into();
    row()
        .debug_selector(|| id.to_string())
        .id(id)
        .gap_1()
        .cursor_pointer()
        .text_color(FOREGROUND())
        .hover_now(|s| s.underline())
        .child(i18n::text_with("devices-changes-since", [("version", from.into())]))
        .child(icon("external-link", 14., FOREGROUND()))
        .on_click(cx.listener(move |_, _, _, cx| cx.open_url(&url)))
}

/// What the dialog of one update says it does (gasho-web's `ConfirmUpdate` and `ConfirmServerUpdate`): its title,
/// its lines, and the version it goes from where it shows the changes.
pub(super) fn one_update_text(live: &Live, target: &UpdateTarget) -> (String, Vec<String>, Option<String>) {
    let back = target.back;
    let v = &target.version;
    let with_version = |id: &str| i18n::text_with(id, [("version", v.as_str().into())]);
    match &target.machine {
        Some(id) => {
            let machine = live.machines.list.iter().find(|m| m.id == *id);
            let update = machine.and_then(|m| m.update.as_ref());
            let installed = update.is_some_and(|u| u.installed.contains(v));
            let (inputs, requests) = machine.map(bulk_update::pending_work).unwrap_or_default();
            let mut lines = vec![
                with_version(if installed {
                    "devices-machine-switches"
                } else {
                    "devices-machine-installs"
                }),
                i18n::text(devices_text("devices-machine-restart")).into(),
            ];
            // A version older than the running one may not go back by itself.
            if let Some(ms) = update.and_then(|u| u.trial_ms).filter(|_| !back) {
                lines.push(i18n::text_with(
                    "devices-machine-goes-back",
                    [("length", bulk_update::trial_length(ms).into())],
                ));
            }
            if inputs > 0 {
                lines.push(i18n::text_with("devices-inputs-wait", [("count", i18n::plain(inputs))]));
            }
            if requests > 0 {
                lines.push(i18n::text_with(
                    "devices-requests-wait",
                    [("count", i18n::plain(requests))],
                ));
            }
            let from = machine.and_then(|m| m.daemon_version.clone()).filter(|_| !back);
            let title = i18n::text_with(
                if back {
                    "devices-revert-machine-title"
                } else {
                    "devices-update-machine-title"
                },
                [("name", target.name.as_str().into()), ("version", v.as_str().into())],
            );
            (title, lines, from)
        }
        None => {
            let server = live.machines.server.as_ref();
            let lines = vec![
                i18n::text("devices-hub-restart").into(),
                i18n::text("devices-goes-back").into(),
            ];
            let from = server.map(|s| s.version.clone()).filter(|_| !back);
            let title = with_version(devices_text(if back {
                "devices-revert-hub-title"
            } else {
                "devices-update-hub-title"
            }));
            (title, lines, from)
        }
    }
}

/// What the dialog of this app's update to `version` says it does: its title and its lines.
pub(super) fn app_update_text(version: &str) -> (String, Vec<String>) {
    let lines = vec![
        i18n::text("devices-app-installs").into(),
        i18n::text("devices-goes-back").into(),
    ];
    let title = i18n::text_with("devices-update-app-title", [("version", version.into())]);
    (title, lines)
}

/// What the dialog of an update asks and its button, which waits for the answer where it updates one.
pub(super) fn update_text(live: &Live, d: &UpdateDialog) -> ConfirmText {
    let run = SharedString::from(i18n::text("devices-update-run"));
    let (title, confirm) = match &d.ask {
        UpdateAsk::Together(ask) => trial::together_text(live, ask),
        UpdateAsk::One(target) => {
            let run = if target.back {
                i18n::text("devices-revert-run").into()
            } else {
                run
            };
            return ConfirmText {
                title: one_update_text(live, target).0.into(),
                confirm: run,
                working: i18n::text("devices-update-starting").into(),
            };
        }
        UpdateAsk::App(version) => (app_update_text(version).0, run),
        UpdateAsk::All(targets) => (
            bulk_update::all_title(&bulk_update::items(&live.machines, targets)),
            run,
        ),
    };
    ConfirmText {
        title: title.into(),
        working: confirm.clone(),
        confirm,
    }
}

/// What the dialog of an update says under its title: of one, what it does, over the link to its changes; of all of
/// 「すべて更新」, a box that lists them in the order they are updated.
pub(super) fn update_body(live: &Live, d: &UpdateDialog, cx: &Context<Root>) -> Div {
    // The version it goes from, and where its changes are.
    let one = |lines: Vec<String>, changes: Option<(String, String)>| {
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .children(lines.into_iter().map(|line| div().child(line)))
            .children(changes.map(|(from, url)| changes_link("update-changes", &from, url, cx)))
    };
    match &d.ask {
        UpdateAsk::Together(ask) => trial::together_body(live, ask, cx),
        UpdateAsk::One(target) => {
            let (_, mut lines, from) = one_update_text(live, target);
            lines.extend(trial::update_lock_line(target.back));
            let changes = from.map(|from| {
                let url = bulk_update::changes_url(target.machine.is_none(), &from, &target.version);
                (from, url)
            });
            one(lines, changes)
        }
        UpdateAsk::App(version) => {
            let (_, mut lines) = app_update_text(version);
            lines.extend(trial::update_lock_line(false));
            let this = env!("CARGO_PKG_VERSION");
            let changes = (this.to_owned(), bulk_update::app_changes_url(this, version));
            one(lines, Some(changes))
        }
        UpdateAsk::All(targets) => {
            let items = bulk_update::items(&live.machines, targets);
            let list = div()
                .flex()
                .flex_col()
                .rounded(px(RADIUS_XL))
                .border_1()
                .border_color(border())
                .bg(BACKGROUND())
                .children(targets.iter().zip(&items).enumerate().map(|(i, (target, item))| {
                    let glyph = if target.machine.is_some() { "monitor" } else { "server" };
                    let versions = match &item.from {
                        Some(from) => i18n::from_to(Some(from), &item.to),
                        None => item.to.clone(),
                    };
                    let versions = note(versions)
                        .id(("update-all-versions", i))
                        .debug_selector(|| format!("update-all-versions-{i}"))
                        .flex_none()
                        .font_family(MONO);
                    let versions = match item.changes.clone() {
                        Some(url) => versions
                            .cursor_pointer()
                            .tooltip(tooltip::text(i18n::text("devices-changes-tip")))
                            .hover_now(|s| s.underline().text_color(FOREGROUND()))
                            .on_click(cx.listener(move |_, _, _, cx| cx.open_url(&url)))
                            .into_any_element(),
                        None => versions.into_any_element(),
                    };
                    // What waits on it: gasho-web does not say it here.
                    let inputs = (item.inputs > 0).then(|| {
                        div()
                            .debug_selector(|| format!("update-all-inputs-{i}"))
                            .child(i18n::text_with(
                                "devices-inputs-wait-one",
                                [("count", i18n::plain(item.inputs))],
                            ))
                    });
                    let requests = (item.requests > 0).then(|| {
                        div()
                            .debug_selector(|| format!("update-all-requests-{i}"))
                            .child(i18n::text_with(
                                "devices-requests-wait",
                                [("count", i18n::plain(item.requests))],
                            ))
                    });
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .px(px(14.))
                        .py(px(10.))
                        .when(i > 0, |b| b.border_t_1().border_color(border()))
                        .child(
                            row()
                                .min_w_0()
                                .gap(px(10.))
                                .child(
                                    div()
                                        .debug_selector(|| format!("update-all-icon-{i}"))
                                        .flex_none()
                                        .child(icon(glyph, 16., MUTED_FG())),
                                )
                                .child(
                                    div()
                                        .debug_selector(|| format!("update-all-name-{i}"))
                                        .flex_1()
                                        .min_w_0()
                                        .truncate()
                                        .text_color(FOREGROUND())
                                        .child(item.name.clone()),
                                )
                                .child(versions),
                        )
                        .children([inputs, requests].into_iter().flatten().map(|waits| waits.tw_text_xs()))
                }));
            listed().child(list).child(div().child(bulk_update::all_note()))
        }
    }
}

/// The body of the dialog of several updates: the box that lists them, over what is said of them.
pub(super) fn listed() -> Div {
    div()
        // Under the title by 14px, 8 of which are the dialog's.
        .mt(px(6.))
        .flex()
        .flex_col()
        .gap(px(14.))
        .text_size(px(13.))
}

/// The device a dialog is for: its kind and its name when the dialog opened.
fn target_label(d: &DeviceRevoke) -> String {
    i18n::text_with(
        "devices-named",
        [("kind", kind_label(&d.kind).into()), ("name", d.name.as_str().into())],
    )
}

/// This device is 「この端末」, as its row's badge says, where gasho-web's says this browser.
pub(super) fn revoke_title(d: &DeviceRevoke) -> String {
    if d.current {
        i18n::text("devices-unregister-this-title").into()
    } else if let Some(title) = trial::revoke_title(&d.name) {
        title
    } else {
        i18n::text_with("devices-unregister-title", [("device", target_label(d).into())])
    }
}

pub(super) fn revoke_description(d: &DeviceRevoke) -> String {
    if d.current {
        i18n::text_with("devices-unregister-this-note", [("name", d.name.as_str().into())])
    } else {
        i18n::text("devices-unregister-note").into()
    }
}

pub(super) fn row() -> Div {
    div().flex().items_center()
}

pub(super) fn note(text: impl Into<SharedString>) -> Div {
    div().tw_text_xs().text_color(MUTED_FG()).child(text.into())
}

fn kind_label(kind: &str) -> Cow<'_, str> {
    match kind {
        "machine" => i18n::text("devices-kind-machine"),
        "browser" => i18n::text("devices-kind-browser"),
        "senju" => "Senju".into(),
        other => other.into(),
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

#[cfg(all(test, target_os = "linux"))]
mod dialog_tests {
    use super::cards::{app_version, render};
    use super::register::{RegisterDialog, RegisterTab};
    use super::*;
    use crate::ui::anim::{Layer, Slots};
    use crate::ui::dialogs::told;
    use crate::ui::tests::root_for_test;
    use gasho_gpui::state::{LatestVersions, MachineInfo, UpdateInfo};

    pub(super) fn device(id: &str, name: &str, kind: &str, current: bool) -> DeviceInfo {
        DeviceInfo {
            id: id.into(),
            kind: kind.into(),
            name: name.into(),
            created_at: 1.,
            last_seen_at: None,
            current,
        }
    }

    fn dialog<'a>(root: &Root, cx: &'a App) -> Option<&'a Dialog> {
        match &root.screen {
            Screen::Connected(live) => live.dialog(cx),
            _ => None,
        }
    }

    fn open_rename<'a>(root: &Root, cx: &'a App) -> &'a DeviceDialog {
        match dialog(root, cx) {
            Some(Dialog::DeviceRename(d, _)) => d,
            _ => panic!("the rename dialog must be open"),
        }
    }

    fn open_revoke<'a>(root: &Root, cx: &'a App) -> &'a DeviceRevoke {
        match dialog(root, cx) {
            Some(Dialog::DeviceRevoke(d)) => d,
            _ => panic!("the revoke dialog must be open"),
        }
    }

    fn names<'a>(root: &Root, cx: &'a App) -> Vec<&'a str> {
        let rows = page(root, cx).rows.iter().flatten();
        rows.map(|d| d.name.as_str()).collect()
    }

    fn page<'a>(root: &Root, cx: &'a App) -> &'a Devices {
        &root.devices.read(cx).page
    }

    /// Changes what the screen keeps, as what it waits for does.
    fn change<R>(root: &Root, cx: &mut Context<Root>, change: impl FnOnce(&mut Devices) -> R) -> R {
        root.devices.update(cx, |devices, _| change(&mut devices.page))
    }

    fn write_name(root: &Root, name: &str, cx: &mut Context<Root>) {
        let field = root.devices.read(cx).name.clone();
        field.update(cx, |field, cx| field.set_text(name, cx));
    }

    /// The devices' screen listing this device and a working server named "build".
    fn devices_root(cx: &mut Context<Root>) -> Root {
        let mut root = root_for_test("m1", "s1", cx);
        if let Screen::Connected(live) = &mut root.screen {
            live.route = Route::Devices;
            live.detail = None;
            live.machines.received = true;
        }
        let rows = Some(vec![
            device("dev", "この Mac", "browser", true),
            device("dev2", "build", "machine", false),
        ]);
        change(&root, cx, |page| page.rows = rows);
        root
    }

    /// gasho-hub's answer to the request sent, in place of the one that would come over HTTP.
    fn answer(root: &mut Root, result: Result<DeviceReply, Refusal>, cx: &mut Context<Root>) {
        let sent = change(root, cx, |page| page.http.take().is_some());
        assert!(sent, "a request must have been sent");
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
                    let _ = render(
                        live,
                        page(root, cx),
                        &root.together,
                        AppUpdate::default(),
                        800.,
                        800.,
                        &over,
                        cx,
                    );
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
                // The sentence at the top tells of the update under way, and offers no check meanwhile.
                assert_eq!(moving(root, cx), ["card-busy-m1", "devices-summary-busy"]);

                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!();
                };
                live.machines.list[0].update = None;
                assert_eq!(moving(root, cx), ["devices-summary-busy", "devices-checking"]);

                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!();
                };
                live.machines.latest = Some(LatestVersions::default());
                assert_eq!(moving(root, cx), Vec::<String>::new());
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn the_update_of_all_turns_the_mark_of_the_sentence_until_it_is_done() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(devices_root);
            root.update(cx, |root, cx| {
                let moving = |root: &Root, cx: &Context<Root>| {
                    let Screen::Connected(live) = &root.screen else {
                        unreachable!();
                    };
                    let over = Slots::default();
                    let _ = render(
                        live,
                        page(root, cx),
                        &root.together,
                        AppUpdate::default(),
                        800.,
                        800.,
                        &over,
                        cx,
                    );
                    Layer::new(over).laid_out_ids()
                };
                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!();
                };
                live.machines.server = Some(gasho_gpui::state::ServerInfo {
                    version: "1.60.0".into(),
                    update: Some(UpdateInfo {
                        can_update: true,
                        ..UpdateInfo::default()
                    }),
                    ..Default::default()
                });
                live.machines.latest = Some(LatestVersions {
                    hub: Some("1.61.0".into()),
                    ..LatestVersions::default()
                });
                let mut all = UpdateAll::new(vec![UpdateTarget {
                    machine: None,
                    name: "Gasho サーバー".into(),
                    version: "1.61.0".into(),
                    back: false,
                }]);
                assert!(all.begin_next(&live.machines, Instant::now()).is_some());
                all.sent("r1".into());
                change(root, cx, |page| page.all = Some(all));
                assert_eq!(moving(root, cx), ["devices-summary-busy"]);

                // gasho-hub restarts once it is told to: the run waits until it runs the new version past its trial.
                let answered = change(root, cx, |page| {
                    let all = page.all.as_mut().expect("the run goes on");
                    all.answered("r1", true, None)
                });
                assert!(answered);
                assert_eq!(moving(root, cx), ["devices-summary-busy"]);
                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!();
                };
                live.machines.server = Some(gasho_gpui::state::ServerInfo {
                    version: "1.61.0".into(),
                    update: Some(UpdateInfo {
                        can_update: true,
                        ..UpdateInfo::default()
                    }),
                    ..Default::default()
                });
                let machines = &live.machines;
                root.devices.update(cx, |devices, _| {
                    let all = devices.page.all.as_mut().expect("the run goes on");
                    all.observe(machines, true, Instant::now());
                });
                assert_eq!(moving(root, cx), Vec::<String>::new());
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // gasho-web's run of 「すべて更新」 is not ended by a lost connection: the update waited for is waited for on, and the
    // next is sent once this app is connected again.
    #[test]
    fn the_update_of_all_goes_on_once_connected_again() {
        use crate::ui::{test_hub::ws_hub, tests::connect_for_test};
        use gasho_gpui::ws;
        use serde_json::json;

        let (url, next) = ws_hub(&["daemon.update"]);
        let event = |message| ws::Event::Message(serde_json::from_value(message).unwrap());
        let snapshot = |m1: &str| {
            let machine = |id: &str, version: &str| json!({"id": id, "name": id, "connected": true, "daemonVersion": version, "update": {"canUpdate": true}});
            json!({
                "type": "snapshot", "machines": [machine("m1", m1), machine("m2", "1.0.0")], "latest": {"daemon": "1.5.0"}
            })
        };
        gpui_platform::headless().run(move |cx| {
            let root = cx.new(devices_root);
            root.update(cx, |root, cx| {
                connect_for_test(root, &url, cx);
                root.ws_event(event(snapshot("1.0.0")), cx);
                let Screen::Connected(live) = &root.screen else {
                    unreachable!();
                };
                let targets = bulk_update::targets(&live.machines);
                assert_eq!(targets.len(), 2);
                root.start_update_all(targets, cx);
                let first = next();
                assert_eq!(first["machine"], "m1");
                root.ws_event(
                    event(json!({"type": "command.result", "requestId": first["requestId"], "machine": "m1", "result": {"ok": true}})),
                    cx,
                );

                // The connection is lost while m1 updates; it is seen on the new version meanwhile.
                root.ws_event(ws::Event::Reconnecting { error: "lost".into() }, cx);
                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!();
                };
                live.machines.list[0].daemon_version = Some("1.5.0".into());
                root.update_all_step(cx);
                let all = page(root, cx).all.as_ref().expect("the run is kept");
                assert_eq!(all.progress(), None, "m2 waits for the connection");
                assert!(!all.is_finished());

                root.ws_event(ws::Event::Connected, cx);
                root.ws_event(event(snapshot("1.5.0")), cx);
                assert_eq!(next()["machine"], "m2");
                let all = page(root, cx).all.as_ref().expect("the run goes on");
                assert_eq!(all.progress().map(|p| p.0), Some(2));
                assert!(all.failures.is_empty());
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn an_update_asked_in_the_dialog_waits_for_its_answer_and_says_a_refusal_in_it() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(devices_root);
            root.update(cx, |root, cx| {
                let target = UpdateTarget {
                    machine: None,
                    name: "Gasho サーバー".into(),
                    version: "1.61.0".into(),
                    back: false,
                };
                let dialog = |root: &Root, cx: &App| root.update_dialog(cx).map(|d| (d.busy.is_some(), told::last()));
                root.open_dialog(
                    Dialog::DeviceUpdate(UpdateDialog {
                        ask: UpdateAsk::One(target.clone()),
                        busy: None,
                    }),
                    cx,
                );
                assert_eq!(dialog(root, cx), Some((false, None)));
                // Not connected: it says so in the dialog, which stays open.
                root.run_device_update(cx);
                assert_eq!(dialog(root, cx), Some((false, Some(not_connected().into()))));

                // Sent: 「始めています…」 until the answer comes; a refusal shows in the dialog.
                change(root, cx, |page| {
                    page.pending.insert("r1".into(), (target.clone(), now_ms()))
                });
                root.change_update_dialog(cx, |d| d.busy = Some(Asked::for_test("r1")))
                    .unwrap();
                let refused = CommandResult {
                    error: Some("処理中の命令があります".into()),
                    ..Default::default()
                };
                root.devices_result("r1", &refused, cx);
                assert_eq!(dialog(root, cx), Some((false, Some("処理中の命令があります".into()))));
                assert!(page(root, cx).error.is_none(), "said in the dialog, not on the screen");

                // Started: the dialog closes.
                change(root, cx, |page| page.pending.insert("r2".into(), (target, now_ms())));
                root.change_update_dialog(cx, |d| d.busy = Some(Asked::for_test("r2")))
                    .unwrap();
                root.devices_result(
                    "r2",
                    &CommandResult {
                        ok: true,
                        ..Default::default()
                    },
                    cx,
                );
                assert!(root.update_dialog(cx).is_none());
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    // 完了の条件 10 (4rtofl/Gasho.GPUI#885).
    #[test]
    fn the_dialog_of_the_gasho_server_s_update_says_two_sentences() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(devices_root);
            root.update(cx, |root, _| {
                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!();
                };
                live.machines.server = Some(gasho_gpui::state::ServerInfo {
                    version: "1.60.0".into(),
                    ..Default::default()
                });
                for (back, asks, from) in [(false, "更新しますか", Some("1.60.0")), (true, "戻しますか", None)]
                {
                    let target = UpdateTarget {
                        machine: None,
                        name: "Gasho サーバー".into(),
                        version: "1.61.0".into(),
                        back,
                    };
                    let (title, lines, changes_from) = one_update_text(live, &target);
                    // 「端末」 of Gasho Canary calls it 「中継サーバー」 (4rtofl/Gasho.GPUI#1268).
                    let hub = if cfg!(feature = "canary") {
                        "中継サーバー"
                    } else {
                        "Gasho サーバー"
                    };
                    assert_eq!(title, format!("{hub}を 1.61.0 に{asks}？"));
                    assert_eq!(
                        lines,
                        [
                            "起動し直すあいだ（数秒）、Gasho につながりません。セッションは動き続けます。",
                            "うまく起動しなかったときは、自動で前のバージョンに戻します。"
                        ]
                    );
                    assert_eq!(changes_from.as_deref(), from);
                }
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn the_dialog_of_one_update_says_what_waits_and_how_long_it_is_tried() {
        gpui_platform::headless().run(|cx| {
            let root = cx.new(devices_root);
            root.update(cx, |root, _| {
                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!();
                };
                let (id, name) = ("m9".to_owned(), "build".to_owned());
                live.machines.list = vec![gasho_gpui::state::MachineInfo {
                    id: id.clone(),
                    name: name.clone(),
                    connected: true,
                    daemon_version: Some("1.80.0".into()),
                    update: Some(UpdateInfo {
                        can_update: true,
                        trial_ms: Some(120_000.),
                        ..UpdateInfo::default()
                    }),
                    sessions: vec![gasho_gpui::state::SessionInfo {
                        session_id: "s9".into(),
                        pending_inputs: 2,
                        ..Default::default()
                    }],
                    ..Default::default()
                }]
                .into();
                let target = UpdateTarget {
                    machine: Some(id),
                    name: name.clone(),
                    version: "1.82.0".into(),
                    back: false,
                };
                let (title, lines, from) = one_update_text(live, &target);
                assert_eq!(title, format!("「{name}」の gasho-daemon を 1.82.0 に更新しますか？"));
                assert!(lines[0].starts_with("1.82.0 を取り込み、"), "{lines:?}");
                assert!(
                    lines.iter().any(|l| l.contains("（2分のうちに止まったとき）")),
                    "{lines:?}"
                );
                assert!(
                    lines.iter().any(|l| l.contains("送るのを待っている入力が 2 件")),
                    "{lines:?}"
                );
                assert_eq!(from.as_deref(), Some("1.80.0"));
                // Going back: no trial to go back from, and no changes to show.
                let back = UpdateTarget {
                    version: "1.79.0".into(),
                    back: true,
                    ..target
                };
                let (title, lines, from) = one_update_text(live, &back);
                assert!(title.ends_with("に戻しますか？"));
                assert!(!lines.iter().any(|l| l.contains("のうちに止まったとき")));
                assert_eq!(from, None);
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
                    let _ = render(
                        live,
                        page(root, cx),
                        &root.together,
                        AppUpdate::default(),
                        800.,
                        800.,
                        &root.parts.root_motion,
                        cx,
                    );
                    page(root, cx).redraw_at.get()
                };
                let rows = Some(vec![DeviceInfo {
                    last_seen_at: Some(now - 30_000.),
                    ..device("dev2", "build", "machine", false)
                }]);
                change(root, cx, |page| page.rows = rows);
                // 「たった今」 until 45 seconds have passed since (gasho-web's `relativeTime`).
                assert_eq!(drawn(root, cx), now + 15_000.);
                assert!(!root.devices_tick(now + 14_000., cx));
                assert!(root.devices_tick(now + 15_000., cx));

                // The seconds left of the code of the registration over the screen: drawn again as the next is to be
                // shown, and once the copy button's check is to go.
                let register = |root: &mut Root, cx: &mut App, expires_at: f64, copied_at: Option<f64>| {
                    if let Screen::Connected(live) = &mut root.screen {
                        live.show_dialog(
                            Dialog::DeviceRegister(RegisterDialog {
                                tab: RegisterTab::Browser,
                                code: Some(PairingCode {
                                    code: "ABCD-EFGH".into(),
                                    expires_at,
                                }),
                                error: None,
                                copied_at,
                            }),
                            cx,
                        );
                    }
                };
                register(root, cx, now + 10_400., None);
                assert_eq!(drawn(root, cx), now + 900.);
                register(root, cx, now - 1., Some(now - 500.));
                assert_eq!(drawn(root, cx), now + 1_500.);
                register(root, cx, now - 1., None);
                assert_eq!(drawn(root, cx), now + 15_000., "nothing more once it has expired");
                if let Screen::Connected(live) = &mut root.screen {
                    live.drop_dialog(cx);
                }

                // An update not started in time is given up, and said to be.
                let target = UpdateTarget {
                    machine: Some("m1".into()),
                    name: "m1".into(),
                    version: "1.0.0".into(),
                    back: false,
                };
                // Asked 10 seconds ago, so that it is given up before the time shown reads otherwise.
                change(root, cx, |page| {
                    page.pending.insert("r1".into(), (target, now - 10_000.))
                });
                assert!(!root.devices_tick(now + 9_000., cx));
                assert!(root.devices_tick(now + 10_000., cx));
                assert!(page(root, cx).pending.is_empty());
                assert_eq!(root.notice.as_deref(), Some("更新の開始を確認できませんでした。"));

                // Off the screen, nothing it shows is drawn.
                if let Screen::Connected(live) = &mut root.screen {
                    live.route = Route::Home;
                }
                assert!(!root.devices_tick(now + 60_000., cx));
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
                let d = open_rename(root, cx);
                assert_eq!(d.name, "build");
                assert_eq!(root.devices.read(cx).name.read(cx).text(), "build");
                root.close_modal(cx);
                assert!(dialog(root, cx).is_none());
                assert!(page(root, cx).http.is_none());
                assert_eq!(names(root, cx), ["この Mac", "build"]);

                // The same name, or none, is not sent.
                assert!(root.open_device_rename(&build, cx));
                for name in ["build", "   "] {
                    write_name(root, name, cx);
                    root.save_device_name(cx);
                    assert!(!open_rename(root, cx).busy);
                    assert!(page(root, cx).http.is_none());
                }

                // While the answer is awaited, the dialog cannot be closed.
                write_name(root, " ci ", cx);
                root.save_device_name(cx);
                assert!(open_rename(root, cx).busy);
                root.close_modal(cx);
                assert!(open_rename(root, cx).busy);

                // gasho-hub refuses: the dialog stays, saying why, and the name can be sent again.
                let refusal = "Gasho サーバーが 400 を返しました: 名前が長すぎます";
                answer(root, Err(refusal.into()), cx);
                let d = open_rename(root, cx);
                assert!(!d.busy);
                assert_eq!(d.error.as_ref().map(|e| e.as_ref()), Some(refusal));
                assert!(page(root, cx).error.is_none());
                assert_eq!(names(root, cx), ["この Mac", "build"]);
                root.device_name_edited(cx);
                assert!(open_rename(root, cx).error.is_none());

                root.save_device_name(cx);
                assert!(open_rename(root, cx).busy);
                answer(
                    root,
                    Ok(DeviceReply::Renamed {
                        id: "dev2".into(),
                        name: "ci".into(),
                    }),
                    cx,
                );
                assert!(dialog(root, cx).is_none());
                assert_eq!(names(root, cx), ["この Mac", "ci"]);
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

                root.open_device_revoke(&build, vec![], cx);
                assert_eq!(
                    revoke_title(open_revoke(root, cx)),
                    // Gasho Canary says a machine's name alone.
                    if cfg!(feature = "canary") {
                        "「build」の登録を取り消しますか？"
                    } else {
                        "working server「build」の登録を取り消しますか？"
                    }
                );
                root.close_modal(cx);
                assert!(dialog(root, cx).is_none());
                assert!(page(root, cx).http.is_none());
                assert_eq!(names(root, cx), ["この Mac", "build"]);

                root.open_device_revoke(&build, vec![], cx);
                root.revoke_device(cx);
                assert!(open_revoke(root, cx).busy.is_some());
                root.close_modal(cx);
                assert!(open_revoke(root, cx).busy.is_some());

                let refusal = "Gasho サーバーが 403 を返しました: 取り消せません";
                answer(root, Err(refusal.into()), cx);
                assert!(open_revoke(root, cx).busy.is_none());
                assert_eq!(told::last().as_deref(), Some(refusal));
                assert_eq!(names(root, cx), ["この Mac", "build"]);

                root.revoke_device(cx);
                assert_eq!(told::last(), None);
                answer(root, Ok(DeviceReply::Revoked("dev2".into())), cx);
                assert!(dialog(root, cx).is_none());
                assert_eq!(names(root, cx), ["この Mac"]);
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
                root.open_device_revoke(&this, vec![], cx);
                let d = open_revoke(root, cx);
                assert!(d.current);
                // This app, where gasho-web's says this browser: 「この端末」, as its row's badge.
                assert_eq!(revoke_title(d), "この端末の登録を取り消しますか？");
                assert_eq!(
                    revoke_description(d),
                    "いま使っているこの端末（「この Mac」）です。取り消すと登録の画面に戻り、もう一度登録するまで使えません。"
                );
            });
            cx.spawn(async |cx| cx.update(|cx| cx.quit())).detach();
        });
    }

    #[test]
    fn a_browser_is_named_as_one() {
        let d = DeviceRevoke::new(&device("dev3", "Firefox", "browser", false));
        assert_eq!(
            revoke_title(&d),
            if cfg!(feature = "canary") {
                "「Firefox」の登録を取り消しますか？"
            } else {
                "ブラウザ「Firefox」の登録を取り消しますか？"
            }
        );
        assert_eq!(revoke_description(&d), "取り消すと、もう一度登録するまで使えません。");
    }

    /// A window on the 端末 screen, wide enough for the Gasho server's cards side by side: the Gasho server 1.60.0, the
    /// working server m1 ("box"), one registered that never connected ("build"), and the browsers alpha (this one),
    /// beta and gamma.
    pub(super) fn screen(app: &mut gpui::TestAppContext) -> (Entity<Root>, &mut gpui::VisualTestContext) {
        let (root, cx) = crate::ui::parts::window_for_test(app, |cx| {
            let mut root = devices_root(cx);
            if let Screen::Connected(live) = &mut root.screen {
                live.machines.server = Some(gasho_gpui::state::ServerInfo {
                    version: "1.60.0".into(),
                    update: Some(UpdateInfo {
                        can_update: true,
                        ..UpdateInfo::default()
                    }),
                    ..Default::default()
                });
                live.machines.list = vec![MachineInfo {
                    id: "m1".into(),
                    name: "box".into(),
                    connected: true,
                    daemon_version: Some("1.60.0".into()),
                    update: Some(UpdateInfo {
                        can_update: true,
                        ..UpdateInfo::default()
                    }),
                    ..MachineInfo::default()
                }]
                .into();
            }
            let rows = Some(vec![
                device("alpha", "alpha", "browser", true),
                device("beta", "beta", "browser", false),
                device("gamma", "gamma", "browser", false),
                device("build", "build", "machine", false),
            ]);
            change(&root, cx, |page| page.rows = rows);
            root
        });
        cx.update(|window, _| window.activate_window());
        cx.simulate_resize(gpui::size(px(1000.), px(1200.)));
        redraw(&root, cx);
        (root, cx)
    }

    pub(super) fn redraw(root: &Entity<Root>, cx: &mut gpui::VisualTestContext) {
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }

    pub(super) fn bounds(cx: &mut gpui::VisualTestContext, selector: &'static str) -> gpui::Bounds<gpui::Pixels> {
        cx.debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is drawn"))
    }

    fn registration<'a>(root: &Root, cx: &'a App) -> &'a RegisterDialog {
        match dialog(root, cx) {
            Some(Dialog::DeviceRegister(d)) => d,
            _ => panic!("the registration must be open"),
        }
    }

    fn has_focus(root: &Entity<Root>, cx: &mut gpui::VisualTestContext, control: Control) -> bool {
        cx.update(|window, cx| (root.read(cx).dialog_focus.get(&control)).is_some_and(|f| f.handle.is_focused(window)))
    }

    // gasho-web's `DevicesCards`: the sentence at the top, then the cards; the table and the rows of the updates are gone.
    #[gpui::test]
    fn the_screen_is_cards_without_the_table_and_the_rows_of_the_updates(app: &mut gpui::TestAppContext) {
        let (_root, cx) = screen(app);
        for drawn in [
            "devices-summary",
            "devices-card-hub",
            "devices-card-app",
            "devices-machine-m1",
            "devices-machine-build",
            "devices-browser-alpha",
            "devices-browser-beta",
            "devices-browser-gamma",
        ] {
            bounds(cx, drawn);
        }
        for gone in ["device-row-alpha", "device-row-build", "devices-browser-build"] {
            assert!(cx.debug_bounds(gone).is_none(), "{gone} is not drawn");
        }
        // This app's card, with its version, beside the Gasho server's (`grid sm:grid-cols-2 gap-3`).
        let (hub, app) = (bounds(cx, "devices-card-hub"), bounds(cx, "devices-card-app"));
        assert_eq!(hub.top(), app.top());
        assert_eq!(app.left() - hub.right(), px(12.));
        assert_eq!(app_version(), format!("gasho-gpui {}", env!("CARGO_PKG_VERSION")));
    }

    /// The window `width` wide, with 1.61.0 out for the Gasho server and box: the sentence offers 「変更を見る」,
    /// 「すべて更新（2）」 and 「今すぐ調べる」.
    fn offer_updates(root: &Entity<Root>, cx: &mut gpui::VisualTestContext, width: f32) {
        root.update(cx, |root, _| {
            if let Screen::Connected(live) = &mut root.screen {
                live.machines.latest = Some(LatestVersions {
                    hub: Some("1.61.0".into()),
                    daemon: Some("1.61.0".into()),
                    ..LatestVersions::default()
                });
            }
        });
        cx.simulate_resize(gpui::size(px(width), px(1200.)));
        // Laid out in the room the sidebar left as the window was drawn last.
        redraw(root, cx);
        redraw(root, cx);
    }

    /// Whether `a` and `b` are the same but for the half pixel a layout rounds to.
    fn near(a: gpui::Pixels, b: gpui::Pixels) -> bool {
        (a - b).abs() <= px(1.)
    }

    /// Whether what `selector` is has a `title`, which shows once the pointer rests on it.
    fn titled(cx: &mut gpui::VisualTestContext, selector: &'static str) -> bool {
        let at = bounds(cx, selector).center();
        cx.simulate_mouse_move(at, None, gpui::Modifiers::none());
        cx.executor().advance_clock(Duration::from_millis(600));
        cx.run_until_parked();
        let shown = cx.debug_bounds("tooltip").is_some();
        cx.simulate_mouse_move(gpui::point(px(1.), px(1.)), None, gpui::Modifiers::none());
        cx.run_until_parked();
        shown
    }

    /// The Gasho server, to be updated to 1.61.0.
    fn hub_target() -> UpdateTarget {
        UpdateTarget {
            machine: None,
            name: "Gasho サーバー".into(),
            version: "1.61.0".into(),
            back: false,
        }
    }

    fn refused() -> CommandResult {
        CommandResult {
            error: Some("処理中の命令があります".into()),
            ..Default::default()
        }
    }

    // gasho-web's `CardHeader`: a card's name is the page's own 16px, on a line of 24px.
    #[gpui::test]
    fn the_names_of_the_cards_are_16px(app: &mut gpui::TestAppContext) {
        let (_root, cx) = screen(app);
        for name in ["card-name-hub", "card-name-m1", "card-name-build"] {
            assert_eq!(bounds(cx, name).size.height, px(24.), "{name}");
        }
    }

    // gasho-web's `relativeTime` of no time.
    #[test]
    fn a_device_not_known_to_have_connected_shows_a_hyphen() {
        assert_eq!(cards::last_seen(None, |_| unreachable!("no time to tell")), "-");
        assert_eq!(cards::last_seen(Some(1.), |at| format!("{at}")), "1");
    }

    // gasho-web's `title`s of the buttons that are only an icon, of the code, and of a browser's last connection.
    #[gpui::test]
    fn the_buttons_without_words_say_what_they_do_under_the_pointer(app: &mut gpui::TestAppContext) {
        let (root, cx) = screen(app);
        offer_updates(&root, cx, 1000.);
        for part in [
            "devices-latest",
            "devices-register-machine",
            "devices-register-browser",
            "devices-last-seen-beta",
        ] {
            assert!(titled(cx, part), "{part}");
        }
        cx.update(|window, cx| {
            root.update(cx, |root, cx| {
                root.open_device_register(RegisterTab::Browser, window, cx)
            })
        });
        root.update(cx, |root, cx| {
            let code = PairingCode {
                code: "ABCD-EFGH".into(),
                expires_at: now_ms() + 600_000.,
            };
            answer(root, Ok(DeviceReply::Pairing(code)), cx);
        });
        redraw(&root, cx);
        redraw(&root, cx);
        for part in ["register-code", "register-copy-copy"] {
            assert!(titled(cx, part), "{part}");
        }
    }

    // gasho-web's `ConfirmAll`: each on a line, its icon, its name, and its versions, which open its changes on GitHub;
    // what waits on a working server is this app's own. Gasho Canary lists all it updates at once, the Gasho server
    // first (`src/ui/trial/update_together/tests.rs`).
    #[cfg(not(feature = "canary"))]
    #[gpui::test]
    fn the_dialog_of_update_all_has_each_on_a_line_with_its_changes_and_says_what_waits(
        app: &mut gpui::TestAppContext,
    ) {
        let (root, cx) = screen(app);
        root.update(cx, |root, _| {
            if let Screen::Connected(live) = &mut root.screen {
                live.machines.list[0].sessions = vec![gasho_gpui::state::SessionInfo {
                    session_id: "s1".into(),
                    pending_inputs: 2,
                    ..Default::default()
                }];
            }
        });
        offer_updates(&root, cx, 1000.);
        let all = bounds(cx, "devices-update-all");
        cx.simulate_click(all.center(), gpui::Modifiers::none());
        redraw(&root, cx);
        redraw(&root, cx);
        for (icon, name, versions) in [
            ("update-all-icon-0", "update-all-name-0", "update-all-versions-0"),
            ("update-all-icon-1", "update-all-name-1", "update-all-versions-1"),
        ] {
            let [icon, name, versions] = [icon, name, versions].map(|part| bounds(cx, part));
            assert!(near(icon.center().y, name.center().y), "{icon:?} before {name:?}");
            assert!(
                near(versions.center().y, name.center().y),
                "{versions:?} after {name:?}"
            );
            assert!(near(name.left() - icon.right(), px(10.)), "{icon:?} before {name:?}");
            assert!(
                near(versions.left() - name.right(), px(10.)),
                "{versions:?} after {name:?}"
            );
        }
        bounds(cx, "update-all-inputs-0");
        for none in ["update-all-requests-0", "update-all-inputs-1", "update-all-requests-1"] {
            assert!(cx.debug_bounds(none).is_none(), "{none} waits for nothing");
        }
        assert!(titled(cx, "update-all-versions-0"));
        let hub = bounds(cx, "update-all-versions-1");
        cx.simulate_click(hub.center(), gpui::Modifiers::none());
        assert_eq!(
            cx.opened_url().as_deref(),
            Some("https://github.com/4rtofl/Gasho.Hub/compare/hub-v1.60.0...hub-v1.61.0")
        );
    }

    // gasho-web's 「ブラウザ」 has only why the list was not read in its place: what else went wrong is said over the
    // screen, and the browsers stay listed.
    #[gpui::test]
    fn what_was_not_sent_or_refused_is_said_over_the_screen_and_the_browsers_stay_listed(
        app: &mut gpui::TestAppContext,
    ) {
        let (root, cx) = screen(app);
        type Fail = fn(&mut Root, &mut Context<Root>);
        let offline = not_connected();
        let failures: [(&str, Fail); 3] = [
            (&*offline, |root, cx| root.check_latest(cx)),
            (
                "更新を始められませんでした: 処理中の命令があります",
                |root, cx| {
                    change(root, cx, |page| {
                        page.pending.insert("r1".into(), (hub_target(), now_ms()))
                    });
                    root.devices_result("r1", &refused(), cx);
                },
            ),
            ("更新の開始を確認できませんでした。", |root, cx| {
                change(root, cx, |page| {
                    page.pending.insert("r2".into(), (hub_target(), now_ms() - 20_000.))
                });
                assert!(root.devices_tick(now_ms(), cx));
            }),
        ];
        for (why, fail) in failures {
            root.update(cx, |root, cx| {
                root.notice = None;
                fail(root, cx);
                assert_eq!(root.notice.as_deref(), Some(why));
                assert_eq!(page(root, cx).error, None, "{why}");
            });
            redraw(&root, cx);
            redraw(&root, cx);
            bounds(cx, "notice-text");
            bounds(cx, "devices-browser-alpha");
        }
        root.update(cx, |root, cx| {
            root.device_answered(false, Err("読めませんでした".into()), cx);
            assert_eq!(page(root, cx).error.as_deref(), Some("読めませんでした"));
        });
        redraw(&root, cx);
        redraw(&root, cx);
        assert!(cx.debug_bounds("devices-browser-alpha").is_none());
    }

    // 4rtofl/Gasho.Epic#1753: gasho-hub answers 404 of a device revoked meanwhile. Its dialog has nothing left to do.
    #[gpui::test]
    fn a_device_gone_closes_its_dialog_and_a_band_reads_the_list_again(app: &mut gpui::TestAppContext) {
        assert_eq!(
            refusal(true, hub::Error::NotFound("Gasho サーバーが 404 を返しました".into())),
            Refusal::Gone
        );
        for (names_device, error) in [
            (false, hub::Error::NotFound("404".into())),
            (true, hub::Error::Other("400".into())),
        ] {
            let said = error.to_string();
            assert_eq!(refusal(names_device, error), Refusal::Said(said));
        }

        let (root, cx) = screen(app);
        type Open = fn(&mut Root, &DeviceInfo, &mut Context<Root>) -> bool;
        let opened: [Open; 2] = [Root::open_device_rename, |root, device, cx| {
            root.open_device_revoke(device, vec![], cx)
        }];
        for open in opened {
            root.update(cx, |root, cx| {
                let device = page(root, cx).rows.as_ref().expect("listed")[0].clone();
                assert!(open(root, &device, cx));
                root.device_answered(true, Err(Refusal::Gone), cx);
                assert!(dialog(root, cx).is_none());
                assert_eq!(
                    root.notice.as_deref(),
                    Some("端末が見つかりません。ほかの画面で登録を取り消したかもしれません。")
                );
                change(root, cx, |page| (page.http, page.error) = (None, None));
            });
            redraw(&root, cx);
            redraw(&root, cx);
            let action = bounds(cx, "notice-action");
            cx.simulate_click(action.center(), gpui::Modifiers::none());
            root.read_with(cx, |root, cx| {
                assert_eq!(root.notice, None);
                // Asked, or already answered that nothing is there to ask.
                assert!(page(root, cx).http.is_some() || page(root, cx).error.is_some());
            });
            root.update(cx, |root, cx| {
                change(root, cx, |page| (page.http, page.error) = (None, None));
            });
        }
        // Another notice has only its ×.
        root.update(cx, |root, _| root.notice = Some("送れませんでした".into()));
        redraw(&root, cx);
        redraw(&root, cx);
        bounds(cx, "notice-close");
        assert!(cx.debug_bounds("notice-action").is_none());
    }

    // gasho-web's `transition-[width] duration-1000` of the bar.
    #[gpui::test]
    fn the_bar_of_an_update_moves_to_its_new_width_over_a_second(app: &mut gpui::TestAppContext) {
        let (root, cx) = screen(app);
        let step = |cx: &mut gpui::VisualTestContext, step: &str| {
            root.update(cx, |root, _| {
                if let Screen::Connected(live) = &mut root.screen {
                    live.machines.list[0].update = serde_json::from_value(serde_json::json!({
                        "canUpdate": true, "progress": {"version": "1.61.0", "step": step, "at": 0}
                    }))
                    .expect("an update under way");
                }
            });
            redraw(&root, cx);
        };
        let filled = |cx: &mut gpui::VisualTestContext| f32::from(bounds(cx, "devices-summary-bar").size.width);
        let after = |cx: &mut gpui::VisualTestContext, millis: u64| {
            cx.executor().advance_clock(Duration::from_millis(millis));
            redraw(&root, cx);
            filled(cx)
        };
        // The second of the five steps, then the fourth: 20%, then 60%.
        step(cx, "check");
        let from = filled(cx);
        assert!(from > 0.);
        step(cx, "restart");
        assert!((filled(cx) - from).abs() <= 1., "set off from {from}: {}", filled(cx));
        let half = after(cx, 500);
        let to = after(cx, 500);
        assert!(from < half && half < to, "from {from}, {half}, to {to}");
        assert!((to - 3. * from).abs() <= 2., "from {from} to {to}");
    }

    // gasho-web's failures of 「すべて更新」 are the screen's own: gone with it, and the one left to go on is not told of.
    #[gpui::test]
    fn leaving_the_screen_forgets_what_update_all_could_not_do(app: &mut gpui::TestAppContext) {
        let (root, cx) = screen(app);
        offer_updates(&root, cx, 1000.);
        root.update(cx, |root, cx| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("connected")
            };
            let mut all = UpdateAll::new(bulk_update::targets(&live.machines));
            assert!(all.begin_next(&live.machines, Instant::now()).is_some());
            all.send_failed("つながっていません");
            assert!(all.begin_next(&live.machines, Instant::now()).is_some());
            all.sent("r1".into());
            change(root, cx, |page| {
                page.all = Some(all);
                page.pending.insert("r1".into(), (hub_target(), now_ms()));
            });
        });
        redraw(&root, cx);
        redraw(&root, cx);
        bounds(cx, "machine-m1-note-0");
        root.update(cx, |root, cx| {
            root.go(Route::Home, cx);
            root.devices_result("r1", &refused(), cx);
            assert_eq!(root.notice, None);
            root.go(Route::Devices, cx);
            // Its list is not read again here.
            change(root, cx, |page| page.http = None);
        });
        redraw(&root, cx);
        redraw(&root, cx);
        bounds(cx, "devices-machine-m1");
        assert!(cx.debug_bounds("machine-m1-note-0").is_none());
    }

    // gasho-web's `SummaryPanel` under 40rem (4rtofl/Gasho.Epic#970): 「今すぐ調べる」 stays at the right of the
    // sentence's line, and only 「変更を見る」 and 「すべて更新」 go under the sentence, 「変更を見る」's words in line with
    // it (`-ml-2`).
    #[gpui::test]
    fn in_a_narrow_window_only_the_changes_and_update_all_go_under_the_sentence(app: &mut gpui::TestAppContext) {
        let (root, cx) = screen(app);
        offer_updates(&root, cx, 560.);
        let (panel, mark, check) = (
            bounds(cx, "devices-summary"),
            bounds(cx, "devices-summary-mark"),
            bounds(cx, "devices-latest"),
        );
        assert!(
            near(check.center().y, mark.center().y),
            "on the sentence's line: {check:?} beside {mark:?}"
        );
        assert_eq!(
            check.right(),
            panel.right() - px(21.),
            "at its right, in its border and `px-5`"
        );
        let (changes, all) = (bounds(cx, "devices-changes"), bounds(cx, "devices-update-all"));
        assert!(all.top() > mark.bottom(), "under the sentence: {all:?} under {mark:?}");
        assert!(near(changes.center().y, all.center().y));
        assert_eq!(changes.left(), mark.right() + px(8.));
        assert_eq!(all.left() - changes.right(), px(8.));
    }

    // At 40rem and wider, 「変更を見る」 and 「すべて更新」 lie beside the sentence, 8px from 「今すぐ調べる」 (`-mr-2`
    // against the column's gap).
    #[gpui::test]
    fn in_a_wide_window_the_changes_and_update_all_lie_beside_the_sentence(app: &mut gpui::TestAppContext) {
        let (root, cx) = screen(app);
        offer_updates(&root, cx, 1600.);
        let (mark, check) = (bounds(cx, "devices-summary-mark"), bounds(cx, "devices-latest"));
        let (changes, all) = (bounds(cx, "devices-changes"), bounds(cx, "devices-update-all"));
        for (what, at) in [("changes", changes), ("update all", all), ("check", check)] {
            assert!(
                near(at.center().y, mark.center().y),
                "{what} on the sentence's line: {at:?} beside {mark:?}"
            );
        }
        assert_eq!(check.left() - all.right(), px(8.));
        assert_eq!(all.left() - changes.right(), px(8.));
    }

    // gasho-web's `SummaryPanel` goes by its DOM: Tab goes 「変更を見る」, 「すべて更新」, then 「今すぐ調べる」, also under
    // 40rem, where 「今すぐ調べる」 stays on the sentence's line above the other two.
    #[gpui::test]
    fn tab_goes_from_the_changes_to_update_all_then_to_check_now_however_wide(app: &mut gpui::TestAppContext) {
        let (root, cx) = screen(app);
        for width in [560., 1600.] {
            offer_updates(&root, cx, width);
            let changes = root.read_with(cx, |root, cx| page(root, cx).stops.get("changes", cx));
            cx.update(|window, cx| window.focus(&changes, cx));
            let mut gone = vec!["changes".to_owned()];
            for _ in 0..2 {
                cx.simulate_keystrokes("tab");
                redraw(&root, cx);
                gone.extend(cx.update(|window, cx| {
                    page(root.read(cx), cx)
                        .stops
                        .focused_id(window)
                        .map(|id| id.to_string())
                }));
            }
            assert_eq!(gone, ["changes", "update-all", "latest"], "{width}px wide");
        }
    }

    // gasho-web's sizes: the sentence's mark `size-11`, a card's head `min-h-[60px]` in its border, a 「＋」 `size-8`, a
    // 「…」 `size-9`.
    #[gpui::test]
    fn the_cards_are_as_large_as_gasho_web_s(app: &mut gpui::TestAppContext) {
        let (_root, cx) = screen(app);
        assert_eq!(bounds(cx, "devices-summary-mark").size, gpui::size(px(44.), px(44.)));
        assert_eq!(bounds(cx, "devices-card-hub").size.height, px(62.));
        assert_eq!(
            bounds(cx, "devices-register-machine").size,
            gpui::size(px(32.), px(32.))
        );
        assert_eq!(bounds(cx, "devices-card-menu-m1").size, gpui::size(px(36.), px(36.)));
    }

    // gasho-web's `RegisterDialog`: opened on the tab of the 「＋」 pressed, it issues a code as it opens, once; the code
    // copies, and its button shows a check for 2 seconds (`COPIED_MS`).
    #[gpui::test]
    fn a_plus_opens_the_registration_which_issues_a_code_once_and_copies_it(app: &mut gpui::TestAppContext) {
        let (root, cx) = screen(app);
        let plus = bounds(cx, "devices-register-browser");
        cx.simulate_click(plus.center(), gpui::Modifiers::none());
        assert_eq!(
            root.read_with(cx, |root, cx| registration(root, cx).tab),
            RegisterTab::Browser
        );
        root.update(cx, |root, cx| root.close_modal(cx));
        root.update(cx, |root, cx| change(root, cx, |page| page.http = None));
        redraw(&root, cx);

        cx.update(|window, cx| {
            root.update(cx, |root, cx| {
                root.open_device_register(RegisterTab::Machine, window, cx)
            })
        });
        root.update(cx, |root, cx| {
            let d = registration(root, cx);
            assert_eq!((d.tab, d.code.as_ref()), (RegisterTab::Machine, None));
            let code = PairingCode {
                code: "ABCD-EFGH".into(),
                expires_at: now_ms() + 600_000.,
            };
            answer(root, Ok(DeviceReply::Pairing(code)), cx);
        });
        redraw(&root, cx);
        redraw(&root, cx);
        root.read_with(cx, |root, cx| {
            assert_eq!(
                registration(root, cx).code.as_ref().map(|c| c.code.as_str()),
                Some("ABCD-EFGH")
            );
            assert!(page(root, cx).http.is_none(), "no other code is asked for");
        });
        assert!(cx.debug_bounds("register-left").is_some());

        let copy = bounds(cx, "register-copy-copy");
        cx.simulate_click(copy.center(), gpui::Modifiers::none());
        redraw(&root, cx);
        assert_eq!(
            cx.read_from_clipboard().and_then(|item| item.text()).as_deref(),
            Some("ABCD-EFGH")
        );
        assert!(cx.debug_bounds("register-copy-check").is_some());
        let copied = |root: &Entity<Root>, cx: &mut gpui::VisualTestContext, ago: f64| {
            root.update(cx, |root, cx| {
                if let Screen::Connected(live) = &mut root.screen
                    && let Some(Dialog::DeviceRegister(d)) = &mut live.overlay.as_mut(cx).dialog
                {
                    d.copied_at = Some(now_ms() - ago);
                }
            });
            redraw(root, cx);
        };
        copied(&root, cx, register::COPIED_MS - 500.);
        assert!(cx.debug_bounds("register-copy-check").is_some());
        copied(&root, cx, register::COPIED_MS + 1.);
        assert!(cx.debug_bounds("register-copy-copy").is_some());
    }

    // Radix's `Dialog` and `Tabs`: the focus goes to ✕ as it opens; Tab goes through the code, its copy button, the tab
    // picked and the command, round the ends; ← → pick the other tab, which keeps the focus.
    #[gpui::test]
    fn tab_goes_through_the_registration_and_the_arrows_pick_its_tabs(app: &mut gpui::TestAppContext) {
        let (root, cx) = screen(app);
        cx.update(|window, cx| {
            root.update(cx, |root, cx| {
                root.open_device_register(RegisterTab::Machine, window, cx)
            })
        });
        root.update(cx, |root, cx| {
            let code = PairingCode {
                code: "ABCD-EFGH".into(),
                expires_at: now_ms() + 600_000.,
            };
            answer(root, Ok(DeviceReply::Pairing(code)), cx);
        });
        redraw(&root, cx);
        redraw(&root, cx);
        assert!(has_focus(&root, cx, Control::Close));
        for control in [
            Control::Code,
            Control::CopyCode,
            Control::RegisterTab,
            Control::Command,
            Control::Close,
        ] {
            cx.simulate_keystrokes("tab");
            redraw(&root, cx);
            assert!(has_focus(&root, cx, control.clone()), "{control:?}");
        }
        cx.simulate_keystrokes("shift-tab shift-tab");
        redraw(&root, cx);
        assert!(has_focus(&root, cx, Control::RegisterTab));
        cx.simulate_keystrokes("left");
        redraw(&root, cx);
        assert_eq!(
            root.read_with(cx, |root, cx| registration(root, cx).tab),
            RegisterTab::Browser
        );
        assert!(has_focus(&root, cx, Control::RegisterTab));
        // The browser's tab has no command: Tab goes round to ✕.
        cx.simulate_keystrokes("tab");
        redraw(&root, cx);
        assert!(has_focus(&root, cx, Control::Close));
        cx.simulate_keystrokes("shift-tab right");
        redraw(&root, cx);
        assert_eq!(
            root.read_with(cx, |root, cx| registration(root, cx).tab),
            RegisterTab::Machine
        );
        assert_eq!(bounds(cx, "register-tab-machine").size.height, px(32.));
    }

    // gasho-web's buttons: Tab goes through the 「＋」s and the cards' 「…」s as a browser's; a 「…」 opened by Enter is
    // gone through by ↓, 「登録を取り消す」 asks, and the dialog closed gives the focus back to the 「…」.
    #[gpui::test]
    fn tab_goes_through_the_cards_and_their_menus_ask_by_the_keys(app: &mut gpui::TestAppContext) {
        let (root, cx) = screen(app);
        let on = |root: &Entity<Root>, cx: &mut gpui::VisualTestContext| {
            cx.update(|window, cx| {
                page(root.read(cx), cx)
                    .stops
                    .focused_id(window)
                    .map(|id| id.to_string())
            })
        };
        let plus = root.read_with(cx, |root, cx| page(root, cx).stops.get("register-machine", cx));
        cx.update(|window, cx| window.focus(&plus, cx));
        let mut gone = vec!["register-machine".to_owned()];
        for _ in 0..6 {
            cx.simulate_keystrokes("tab");
            redraw(&root, cx);
            gone.extend(on(&root, cx));
        }
        let described = cx.update(|window, cx| root.read(cx).focus_described(window, cx));
        assert_eq!(
            gone,
            [
                "register-machine",
                "menu-m1",
                "menu-build",
                "register-browser",
                "menu-alpha",
                "menu-beta",
                "menu-gamma",
            ],
            "now on {described}"
        );
        let beta = root.read_with(cx, |root, cx| page(root, cx).stops.get("menu-beta", cx));
        cx.update(|window, cx| window.focus(&beta, cx));
        cx.simulate_keystrokes("enter");
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("enter").unwrap(),
        });
        redraw(&root, cx);
        assert!(root.read_with(cx, |root, _| root.menu.is_some()), "the 「…」 is open");
        cx.simulate_keystrokes("down down enter");
        redraw(&root, cx);
        assert_eq!(root.read_with(cx, |root, cx| open_revoke(root, cx).id.clone()), "beta");
        cx.simulate_keystrokes("escape");
        redraw(&root, cx);
        assert!(root.read_with(cx, |root, cx| dialog(root, cx).is_none()));
        assert_eq!(on(&root, cx).as_deref(), Some("menu-beta"));
    }

    // gasho-web's `RegisterDialog`: the command 6px under the sentence that asks to run it (`CommandLine`'s own
    // `mt-1.5`).
    #[gpui::test]
    fn the_registration_s_command_is_6px_under_its_sentence(app: &mut gpui::TestAppContext) {
        let (root, cx) = screen(app);
        cx.update(|window, cx| {
            root.update(cx, |root, cx| {
                root.open_device_register(RegisterTab::Machine, window, cx)
            })
        });
        root.update(cx, |root, cx| {
            let code = PairingCode {
                code: "ABCD-EFGH".into(),
                expires_at: now_ms() + 600_000.,
            };
            answer(root, Ok(DeviceReply::Pairing(code)), cx);
        });
        redraw(&root, cx);
        redraw(&root, cx);
        let (hint, command) = (bounds(cx, "register-command-hint"), bounds(cx, "register-command"));
        assert_eq!(command.top() - hint.bottom(), px(6.));
    }

    // gasho-web's `Notes` and `MachineCard`: a note's command 6px under its text, an agent's 6px under its line and in
    // by its `pl-4`, each by `CommandLine`'s own `mt-1.5`.
    #[gpui::test]
    fn the_cards_commands_are_6px_under_what_they_follow(app: &mut gpui::TestAppContext) {
        let (root, cx) = screen(app);
        root.update(cx, |root, _| {
            if let Screen::Connected(live) = &mut root.screen {
                // No update known: its note asks to update it by a command. Claude Code not logged in: its line too.
                live.machines.list = vec![MachineInfo {
                    id: "m1".into(),
                    name: "box".into(),
                    connected: true,
                    daemon_version: Some("1.60.0".into()),
                    agents: [(
                        "claude".into(),
                        gasho_gpui::state::AgentInfo {
                            status: "loginRequired".into(),
                            ..Default::default()
                        },
                    )]
                    .into(),
                    ..MachineInfo::default()
                }]
                .into();
            }
        });
        redraw(&root, cx);
        redraw(&root, cx);
        let (note, command) = (bounds(cx, "machine-m1-note-0"), bounds(cx, "machine-m1-command-0"));
        assert_eq!(command.top() - note.bottom(), px(6.));
        let (agent, login) = (bounds(cx, "agent-m1-0"), bounds(cx, "agent-command-m1-0"));
        assert_eq!(login.top() - agent.bottom(), px(6.));
        assert_eq!(login.left() - agent.left(), px(16.));
    }

    // gasho-web's `disabled={busy}` on the name of the devices' `RenameDialog`: while the name sent waits for gasho-hub,
    // nothing is typed in the field and a click gives it no focus, Tab passes it over, it lets the focus go, as Chromium
    // does a field being disabled, and the pointer over it is the arrow; refused, the field can be typed in again.
    #[gpui::test]
    fn a_device_s_name_takes_nothing_while_it_is_sent(app: &mut gpui::TestAppContext) {
        use gpui::{CursorStyle, Focusable, Modifiers, VisualTestContext, point};

        use crate::ui::dialogs::Stop;
        use crate::ui::parts::cursor_at;

        let (root, cx) = screen(app);
        root.update(cx, |root, cx| {
            assert!(root.open_device_rename(&device("dev2", "build", "machine", false), cx));
        });
        redraw(&root, cx);
        let field = root.read_with(cx, |root, cx| root.devices.read(cx).name.clone());
        let waits = |cx: &mut VisualTestContext| field.read_with(cx, |field, _| field.is_read_only());
        let focused = |cx: &mut VisualTestContext| cx.update(|window, cx| field.focus_handle(cx).is_focused(window));
        let tab_stop = |cx: &mut VisualTestContext| {
            root.read_with(cx, |root, cx| {
                let stops = root.dialog_stops(cx).expect("the dialog's stops");
                stops.contains(&(Stop::DeviceName, true))
            })
        };
        cx.update(|window, cx| window.focus(&field.focus_handle(cx), cx));
        root.update(cx, |root, cx| {
            write_name(root, "ci", cx);
            root.save_device_name(cx);
            // Answered below, in place of gasho-hub.
            let sent = change(root, cx, |page| page.http.take().is_some());
            assert!(sent, "a request must have been sent");
        });
        redraw(&root, cx);
        root.read_with(cx, |root, cx| {
            assert!(open_rename(root, cx).busy, "it waits for gasho-hub")
        });
        assert!(waits(cx), "nothing is typed in it");
        assert!(!focused(cx), "it lets the focus go");
        assert!(!tab_stop(cx), "Tab passes it over");
        let at = field.read_with(cx, |field, _| field.painted().expect("drawn").0) + point(px(2.), px(2.));
        assert_eq!(cursor_at(cx, at), CursorStyle::Arrow);
        cx.simulate_click(at, Modifiers::none());
        cx.run_until_parked();
        assert!(!focused(cx), "a click gives it no focus");

        root.update(cx, |root, cx| root.device_answered(true, Err("refused".into()), cx));
        redraw(&root, cx);
        assert!(!waits(cx), "refused, it can be typed in again");
        assert!(tab_stop(cx));
        assert_eq!(cursor_at(cx, at), CursorStyle::IBeam);
    }
}
