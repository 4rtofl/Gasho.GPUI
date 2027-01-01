// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the setup does as the person presses and as the machines answer. What waits for ssh or for the network runs on
//! threads of its own, and tells how it goes over a channel.

use gasho_gpui::server_setup::machines::{Fault, Written};
use gasho_gpui::server_setup::software::At;
use gasho_gpui::server_setup::ssh::{Ask, Password, Trouble, aside, same_fingerprint};
use gasho_gpui::state::SetupTool;
use gpui::ClipboardItem;

use super::*;
use crate::ui::dialogs::account_add::opens;

/// What the thread that connects tells.
enum Heard {
    /// What ssh connects to, once its config was read.
    Place(Place),
    /// ssh asks, and waits for the answer there.
    Asks(Ask, mpsc::Sender<Answer>),
    Ended(Result<String, Trouble>),
}

/// What is connected to: a machine as it is known, or as the person wrote it.
enum To {
    Place(Place),
    Written(Written),
}

fn said(error: Option<String>) -> String {
    error.unwrap_or_else(|| i18n::text("accounts-failed").into_owned())
}

// The machines.
impl Setup {
    /// Lists the machines ssh has connected to, once.
    pub(super) fn look_for_machines(&mut self, cx: &mut Context<Self>) {
        if std::mem::replace(&mut self.looked, true) {
            return;
        }
        let Some(home) = self.home.clone() else {
            return;
        };
        let ssh = self.ssh.clone();
        let known = cx.background_executor().spawn(async move { hosts::known(&ssh, &home) });
        cx.spawn(async move |this, cx| {
            let known = known.await;
            this.update(cx, |this, cx| {
                this.machines.know(known);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// A press on a machine of the list: it is connected to and added, or taken off again.
    pub(super) fn flip_machine(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(machine) = self.machines.get(id) else {
            return;
        };
        if machine.added {
            self.machines.leave(id);
        } else if self.joins(id) {
            self.joining = None;
        } else if self.joining.is_none() {
            let place = machine.place.clone();
            self.join(Joins::Listed(id), To::Place(place), cx);
        }
        cx.notify();
    }

    /// Whether the machine is being connected to.
    pub(super) fn joins(&self, id: u64) -> bool {
        (self.joining.as_ref()).is_some_and(|joining| joining.what == Joins::Listed(id))
    }

    /// Whether ssh runs for the machine: it does not any more once the machine refused.
    pub(super) fn connects(&self, id: u64) -> bool {
        self.joins(id) && (self.joining.as_ref()).is_some_and(|joining| joining.stage != Stage::Refused)
    }

    /// 「もう一度」 of a machine that did not answer, or that refused.
    pub(super) fn join_again(&mut self, cx: &mut Context<Self>) {
        let Some(joining) = self.joining.take() else {
            return;
        };
        self.join(joining.what, To::Place(joining.place), cx);
        if matches!(joining.what, Joins::New { .. }) {
            self.show(Dialog::Connect, cx);
        } else {
            self.dialog = None;
            self.restage(cx);
        }
    }

    /// `place` is connected to as the machine `id` of the list.
    pub(super) fn join_known(&mut self, id: u64, place: Place, cx: &mut Context<Self>) {
        self.join(Joins::Listed(id), To::Place(place), cx);
    }

    fn join(&mut self, what: Joins, to: To, cx: &mut Context<Self>) {
        if let Joins::Listed(id) = what {
            self.lost.remove(&id);
        }
        let place = match &to {
            To::Place(place) => place.clone(),
            To::Written(new) => Place {
                ssh: new.host.clone(),
                host: new.host.clone(),
                user: new.user.clone().unwrap_or_default(),
                port: new.port.unwrap_or(hosts::PORT),
                ..Place::default()
            },
        };
        let (ssh, running) = self.ssh.stoppable();
        let (tells, heard) = async_channel::unbounded();
        aside(move || {
            let place = match to {
                To::Place(place) => place,
                To::Written(new) => hosts::written(&ssh, &new),
            };
            tells.try_send(Heard::Place(place.clone())).ok();
            let ended = ssh.connect(&place.target(), |ask| {
                let (answer, answered) = mpsc::channel();
                if tells.try_send(Heard::Asks(ask, answer)).is_err() {
                    return Answer::GiveUp;
                }
                // Closed as the person goes on with something else.
                answered.recv().unwrap_or(Answer::GiveUp)
            });
            tells.try_send(Heard::Ended(ended)).ok();
        });
        let heard = cx.spawn(async move |this, cx| {
            while let Ok(heard) = heard.recv().await {
                if this.update(cx, |this, cx| this.joining_heard(heard, cx)).is_err() {
                    break;
                }
            }
        });
        self.joining = Some(Joining {
            what,
            place,
            stage: Stage::Going,
            asks: None,
            _running: running,
            _heard: heard,
        });
        cx.notify();
    }

    fn joining_heard(&mut self, heard: Heard, cx: &mut Context<Self>) {
        let Some(joining) = &mut self.joining else {
            return;
        };
        match heard {
            Heard::Place(place) => joining.place = place,
            Heard::Asks(ask, answer) => {
                joining.asks = Some(answer);
                let (stage, wrong) = match ask {
                    Ask::Fingerprint(print) => (Stage::Trust { print, written: false }, None),
                    Ask::Password { again } => (Stage::Password, again.then(|| i18n::text("setup-password-wrong"))),
                };
                joining.stage = stage;
                self.show(Dialog::Connect, cx);
                self.wrong = wrong.map(Into::into);
            }
            Heard::Ended(ended) => {
                let (what, place) = (joining.what, joining.place.clone());
                match ended {
                    Ok(os) => self.joined(what, place, os, cx),
                    Err(Trouble::GivenUp) => self.joining = None,
                    Err(Trouble::Refused) => {
                        joining.stage = Stage::Refused;
                        joining.asks = None;
                        self.show(Dialog::Connect, cx);
                    }
                    Err(Trouble::Unreachable(_)) => self.not_reached(what, &place, cx),
                }
            }
        }
        cx.notify();
    }

    fn joined(&mut self, what: Joins, place: Place, os: String, cx: &mut Context<Self>) {
        self.joining = None;
        if self.over.is_some() {
            return self.joined_over(what, place, os, cx);
        }
        let for_relay = what == Joins::New { for_relay: true };
        // A machine of the list may have been edited since to be another: it is the one connected to that is added.
        self.machines.joined(place, os, for_relay);
        self.keep_machines();
        if for_relay {
            self.show(Dialog::Confirm { picking: false }, cx);
        } else if matches!(self.dialog, Some(Dialog::Connect)) {
            self.dialog = None;
            self.restage(cx);
        }
    }

    fn not_reached(&mut self, what: Joins, place: &Place, cx: &mut Context<Self>) {
        self.joining = None;
        match what {
            Joins::Listed(id) => {
                self.lost.insert(id);
                self.not_started_again(id, unreachable_ssh(&place.host));
                if matches!(self.dialog, Some(Dialog::Connect)) {
                    self.dialog = None;
                    self.restage(cx);
                }
            }
            // What was written is there to be put right.
            Joins::New { for_relay } => {
                let more = !Self::field_text(&self.fields.port, cx).trim().is_empty();
                self.show(
                    Dialog::Add {
                        for_relay,
                        more,
                        of: None,
                    },
                    cx,
                );
                self.wrong = Some(unreachable_ssh(&place.host).into());
            }
        }
    }

    pub(super) fn keep_machines(&self) {
        // The list is only longer to make again where it cannot be kept.
        kept::save(&self.config, self.machines.kept()).ok();
    }

    pub(super) fn open_add(&mut self, for_relay: bool, cx: &mut Context<Self>) {
        for field in [&self.fields.name, &self.fields.host, &self.fields.port] {
            Self::write(field, "", cx);
        }
        self.show(
            Dialog::Add {
                for_relay,
                more: false,
                of: None,
            },
            cx,
        );
    }

    /// 「追加」.
    pub(super) fn add_machine(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::Add { for_relay, of, .. }) = self.dialog else {
            return;
        };
        let [name, host, port] =
            [&self.fields.name, &self.fields.host, &self.fields.port].map(|field| Self::field_text(field, cx));
        let written = match of {
            Some(id) => match self.machines.rewrite(id, &name, &host, &port) {
                Ok(()) => return self.rewritten(id, cx),
                Err(fault) => Err(fault),
            },
            None => self
                .machines
                .write(&name, &host, &port)
                .and_then(|new| self.not_there(new)),
        };
        match written {
            Ok(new) => {
                self.joining = None;
                self.show(Dialog::Connect, cx);
                self.join(Joins::New { for_relay }, To::Written(new), cx);
            }
            Err(fault) => {
                if let Some(Dialog::Add { more, .. }) = &mut self.dialog {
                    *more |= fault == Fault::Port;
                }
                self.wrong = Some(fault.text().into());
                cx.notify();
            }
        }
    }

    pub(super) fn open_edit(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(machine) = self.machines.get(id) else {
            return;
        };
        let place = machine.place.clone();
        Self::write(&self.fields.name, place.shown(), cx);
        Self::write(&self.fields.user, &place.user, cx);
        Self::write(&self.fields.address, &place.host, cx);
        Self::write(&self.fields.port, &place.port.to_string(), cx);
        self.show(Dialog::Edit(id), cx);
    }

    /// 「保存」 of 「接続内容を編集」.
    pub(super) fn save_edit(&mut self, id: u64, cx: &mut Context<Self>) {
        let [name, user, address, port] = [
            &self.fields.name,
            &self.fields.user,
            &self.fields.address,
            &self.fields.port,
        ]
        .map(|field| Self::field_text(field, cx));
        match self.machines.edit(id, &name, &user, &address, &port) {
            Ok(edited) => {
                self.lost.remove(&id);
                if self.joins(id) {
                    self.joining = None;
                }
                self.keep_machines();
                self.dialog = None;
                self.restage(cx);
                let place = self.machines.get(id).map(|machine| machine.place.clone());
                if let Some(place) = place.filter(|_| edited.rejoin && self.joining.is_none()) {
                    self.join(Joins::Listed(id), To::Place(place), cx);
                }
            }
            Err(fault) => {
                self.wrong = Some(fault.text().into());
                cx.notify();
            }
        }
    }

    /// Answers what ssh asks: the dialog says that it is being tried until ssh goes on.
    fn answer(&mut self, answer: Answer, cx: &mut Context<Self>) {
        if let Some(asks) = self.joining.as_mut().and_then(|joining| joining.asks.take()) {
            asks.send(answer).ok();
        }
        self.wrong = None;
        cx.notify();
    }

    /// Whether ssh waits for the person, and not the other way round.
    pub(super) fn ssh_waits(&self) -> bool {
        (self.joining.as_ref()).is_some_and(|joining| joining.asks.is_some())
    }

    /// 「はい」.
    pub(super) fn trust(&mut self, cx: &mut Context<Self>) {
        self.answer(Answer::Trust, cx);
    }

    /// 「フィンガープリントを入力」, and 「戻る」 from there.
    pub(super) fn write_print(&mut self, on: bool, cx: &mut Context<Self>) {
        if let Some(Stage::Trust { written, .. }) = self.joining.as_mut().map(|joining| &mut joining.stage) {
            *written = on;
            Self::write(&self.fields.print, "", cx);
            self.restage(cx);
        }
    }

    /// 「照合して接続」: on with the machine only where the fingerprint written is its.
    pub(super) fn match_print(&mut self, cx: &mut Context<Self>) {
        if !self.ssh_waits() {
            return;
        }
        let written = Self::field_text(&self.fields.print, cx);
        let Some(Stage::Trust { print, .. }) = self.joining.as_ref().map(|joining| &joining.stage) else {
            return;
        };
        if written.trim().is_empty() {
            self.wrong = Some(i18n::text("setup-print-required").into());
        } else if same_fingerprint(&written, print) {
            return self.answer(Answer::Trust, cx);
        } else {
            self.wrong = Some(i18n::text("setup-print-differs").into());
        }
        cx.notify();
    }

    /// 「接続」 with a password: the field keeps none of it.
    pub(super) fn give_password(&mut self, cx: &mut Context<Self>) {
        if !self.ssh_waits() {
            return;
        }
        let password = Self::field_text(&self.fields.password, cx);
        if password.is_empty() {
            self.wrong = Some(i18n::text("setup-password-required").into());
            return cx.notify();
        }
        Self::write(&self.fields.password, "", cx);
        self.answer(Answer::Password(Password::new(password)), cx);
    }
}

/// That no SSH server answers at `host`.
pub(super) fn unreachable_ssh(host: &str) -> String {
    i18n::text_with("setup-ssh-unreachable", [("host", host.into())])
}

// Gasho itself.
impl Setup {
    /// 「次へ」.
    pub(super) fn confirm(&mut self, cx: &mut Context<Self>) {
        if self.machines.any_added() {
            self.joining = None;
            self.show(Dialog::Confirm { picking: false }, cx);
        }
    }

    pub(super) fn pick_relay(&mut self, id: u64, cx: &mut Context<Self>) {
        self.machines.pick_relay(id);
        self.show(Dialog::Confirm { picking: false }, cx);
    }

    /// 「インストール」 of 「インストールの確認」.
    pub(super) fn start_install(&mut self, cx: &mut Context<Self>) {
        let Some(relay) = self.machines.relay() else {
            return;
        };
        let workers: Vec<_> = (self.machines.workers().into_iter())
            .map(|machine| (machine.id, machine.place.clone()))
            .collect();
        if workers.is_empty() {
            return;
        }
        let install = Install::new((relay.id, relay.place.clone()), workers);
        self.software = Software::new(install.workers());
        self.install = Some(install);
        self.dialog = None;
        self.restage(cx);
        self.go(Page::Software, cx);
        self.run_jobs();
    }

    /// Runs the jobs that may begin, each on a thread of its own.
    fn run_jobs(&mut self) {
        let works = self.install.as_mut().map(Install::start).unwrap_or_default();
        for work in works {
            let (ssh, ended) = (self.ssh.clone(), self.ended.clone());
            aside(move || {
                let came = work.run(&ssh);
                let (machine, part) = (work.machine, work.part);
                ended.try_send(Ended { machine, part, came }).ok();
            });
        }
    }

    pub(super) fn job_ended(&mut self, ended: Ended, cx: &mut Context<Self>) {
        let Some(install) = &mut self.install else {
            return;
        };
        if let Ok(Outcome::Code { server, code }) = &ended.came {
            let new = NewRelay {
                server: server.clone(),
                relay: install.relay().clone(),
                code: code.clone(),
                ssh: self.ssh.clone(),
            };
            self.root.update(cx, |root, cx| root.register_by_setup(new, cx)).ok();
        }
        if let Ok(Outcome::Registered(device)) = &ended.came {
            self.machines.registered(ended.machine, device);
            kept::save(&self.config, self.machines.kept()).ok();
        }
        install.ended(ended.machine, ended.part, ended.came);
        self.run_jobs();
        // The machine may have been told of before its id was known.
        self.ask_tools();
        self.send(cx);
    }

    pub(super) fn app_registered(&mut self, ended: Result<(), String>, cx: &mut Context<Self>) {
        if let Some(install) = &mut self.install {
            install.app_registered(ended);
        }
        self.run_jobs();
        cx.notify();
    }

    /// 「もう一度」 of what of Gasho failed.
    pub(super) fn install_again(&mut self, cx: &mut Context<Self>) {
        if let Some(install) = &mut self.install {
            install.again();
        }
        self.run_jobs();
        cx.notify();
    }

    /// Whether 「Gasho を開く」 opens it: this app is registered, and a machine has an agent.
    pub(super) fn may_open(&self) -> bool {
        if let Some(may) = self.may_open_own() {
            return may;
        }
        let app = (self.install.iter().flat_map(Install::jobs)).find(|job| job.part == Part::App);
        // The app it was opened from has its machine already.
        app.is_some_and(|job| job.state == install::State::Done) && (self.from_app || self.software.has_agent())
    }

    /// Whether the app it was opened from can be gone back to: what of Gasho failed is not to be tried again.
    pub(super) fn may_leave(&self) -> bool {
        let done = |job: &install::Job| job.part == Part::App && job.state == install::State::Done;
        self.from_app
            && self.install.as_ref().is_some_and(|install| {
                install.failed().next().is_some()
                    && !(install.jobs().iter()).any(|job| done(job) || job.state == install::State::Running)
            })
    }
}

// What the Gasho server tells.
impl Setup {
    /// The machine of the setup the Gasho server knows as `id`.
    pub(super) fn machine_of(&self, id: &str) -> Option<u64> {
        let install = self.install.as_ref()?;
        (install.workers())
            .map(|(machine, _)| machine)
            .find(|machine| install.registered(*machine) == Some(id))
    }

    /// What the Gasho server knows a machine as.
    pub(super) fn id_of(&self, machine: u64) -> Option<String> {
        self.install.as_ref()?.registered(machine).map(str::to_owned)
    }

    fn told_of(&self, machine: u64) -> Option<&MachineInfo> {
        let id = self.install.as_ref()?.registered(machine)?;
        self.told.iter().find(|info| info.id == id)
    }

    pub(super) fn follow(&mut self, online: bool, machines: Vec<MachineInfo>, cx: &mut Context<Self>) {
        self.online = online;
        self.told = machines;
        self.follow_own();
        self.ask_tools();
        self.set_defaults();
        self.follow_login(cx);
        self.send(cx);
    }

    /// A tool of a working server, as it is now.
    pub(super) fn tool_told(&mut self, machine: &str, tool: SetupTool, cx: &mut Context<Self>) {
        if let Some(id) = self.machine_of(machine) {
            self.software.told_one(id, tool);
            self.follow_login(cx);
            self.send(cx);
        }
    }

    fn ask(&mut self, asked: Asked, message: impl FnOnce(String) -> ClientToHub) {
        self.requests += 1;
        let request_id = format!("{REQUEST}{}", self.requests);
        self.asked.insert(request_id.clone(), asked);
        self.out.push(message(request_id));
    }

    /// Asks each machine that has come what it has, once on each connection.
    fn ask_tools(&mut self) {
        if !self.online {
            return;
        }
        let machines: Vec<u64> = (self.install.iter())
            .flat_map(Install::workers)
            .map(|(machine, _)| machine)
            .collect();
        for machine in machines {
            if !self.is_looked_at(machine) {
                continue;
            }
            let ready = (self.told_of(machine)).is_some_and(|info| info.connected && info.can_set_up_tools);
            if ready && !self.software.is_told(machine) {
                self.ask_tools_of(machine);
            }
        }
    }

    fn ask_tools_of(&mut self, id: u64) {
        let asked = (self.asked.values()).any(|asked| matches!(asked, Asked::Tools(of) if *of == id));
        if let Some(machine) = self.id_of(id).filter(|_| !asked) {
            self.ask(Asked::Tools(id), |request_id| ClientToHub::SetupGet {
                request_id,
                machine,
            });
        }
    }

    pub(super) fn look_again(&mut self, id: u64, cx: &mut Context<Self>) {
        self.ask_tools_of(id);
        self.send(cx);
    }

    /// Asks a machine for what the person agreed to have on it.
    fn ask_wanted(&mut self, id: u64) {
        let Some(machine) = self.id_of(id).filter(|_| self.online) else {
            return;
        };
        for product in self.software.take_wanted(id) {
            let machine = machine.clone();
            self.ask(Asked::Install(id, product), |request_id| ClientToHub::SetupInstall {
                request_id,
                machine,
                tool: product.id(),
                // What is wanted was agreed to ([`Software::install`]).
                terms_accepted: true,
            });
        }
    }

    pub(super) fn answered(&mut self, request_id: &str, result: &CommandResult, cx: &mut Context<Self>) {
        let Some(asked) = self.asked.remove(request_id) else {
            return;
        };
        let of = match &asked {
            Asked::Install(id, _) | Asked::Git(id) => Some(*id),
            Asked::Tools(_) | Asked::LoginStart | Asked::LoginCode | Asked::Default(_) | Asked::Nothing => None,
        };
        match asked {
            Asked::Tools(id) if result.ok => {
                self.software.told(id, result.setup_tools.clone());
                self.ask_wanted(id);
            }
            Asked::Tools(_) | Asked::Nothing => {}
            Asked::Default(id) => {
                // What was asked before may be told of the default there was.
                (self.asked).retain(|_, asked| !matches!(asked, Asked::Tools(of) if *of == id));
                self.ask_tools_of(id);
            }
            Asked::Install(id, product) => {
                let refused = (!result.ok).then(|| said(result.error.clone()));
                self.software.answered(id, product, refused);
            }
            Asked::Git(_) => self.git_saved(result, cx),
            Asked::LoginStart => {
                if let Some(Dialog::Login(login)) = &mut self.dialog {
                    match &result.login {
                        Some(started) if result.ok => login.started = Some(started.clone()),
                        _ => {
                            let why = (result.error.clone())
                                .unwrap_or_else(|| i18n::text("accounts-login-not-started").into_owned());
                            login.failed = Some(why);
                        }
                    }
                }
            }
            Asked::LoginCode => {
                if let Some(Dialog::Login(login)) = &mut self.dialog {
                    login.sending = false;
                    login.code_ok = result.ok;
                    if !result.ok {
                        let why =
                            (result.error.clone()).unwrap_or_else(|| i18n::text("accounts-code-refused").into_owned());
                        self.wrong = Some(why.into());
                    }
                }
            }
        }
        if let Some(id) = of {
            for tool in &result.setup_tools {
                self.software.told_one(id, tool.clone());
            }
        }
        self.follow_login(cx);
        self.send(cx);
    }

    pub(super) fn connection_lost(&mut self, cx: &mut Context<Self>) {
        self.online = false;
        self.software.connection_lost();
        let lost = || i18n::text("common-result-lost").into_owned();
        for (_, asked) in self.asked.drain() {
            match (asked, &mut self.dialog) {
                (Asked::LoginStart, Some(Dialog::Login(login))) => login.failed = Some(lost()),
                (Asked::LoginCode, Some(Dialog::Login(login))) => {
                    login.sending = false;
                    self.wrong = Some(lost().into());
                }
                (Asked::Git(_), Some(Dialog::Git { waits, .. })) => {
                    *waits = 0;
                    self.wrong = Some(lost().into());
                }
                _ => {}
            }
        }
        cx.notify();
    }
}

// The software beside Gasho.
impl Setup {
    /// The button of a card, for all the machines, or a row of its list, for the machine `only`.
    pub(super) fn act(&mut self, product: Product, only: Option<u64>, cx: &mut Context<Self>) {
        self.menu = None;
        let mut owes = self.software.owes(product);
        owes.retain(|id| only.is_none_or(|only| only == *id));
        if !owes.is_empty() {
            self.log_in(product, owes, cx);
        } else if let Some(terms) = self.software.terms(product, only) {
            self.show(Dialog::Terms(terms), cx);
        }
        cx.notify();
    }

    /// 「同意してインストール」.
    pub(super) fn agree(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::Terms(terms)) = self.dialog.take() else {
            return;
        };
        self.restage(cx);
        let machines = terms.machines.clone();
        self.software.install(terms.agree());
        for machine in machines {
            self.ask_wanted(machine);
        }
        self.send(cx);
    }

    /// 「もう一度」 of a card: what failed is asked for again, and where the person ran a command is looked at again.
    pub(super) fn act_again(&mut self, product: Product, cx: &mut Context<Self>) {
        for machine in self.software.manual(product) {
            self.ask_tools_of(machine);
        }
        let failed: Vec<u64> = (self.software.on(product))
            .filter(|(_, _, at)| matches!(at, At::Failed(_)))
            .map(|(id, ..)| id)
            .collect();
        self.software.again(product);
        for machine in failed {
            self.ask_wanted(machine);
        }
        self.send(cx);
    }

    /// [`Self::act_again`] on one machine.
    pub(super) fn act_again_on(&mut self, machine: u64, product: Product, cx: &mut Context<Self>) {
        if self.software.manual(product).contains(&machine) {
            self.ask_tools_of(machine);
        }
        self.software.again_on(product, Some(machine));
        self.ask_wanted(machine);
        self.send(cx);
    }

    fn log_in(&mut self, product: Product, mut machines: Vec<u64>, cx: &mut Context<Self>) {
        if product == Product::Git {
            self.show(Dialog::Git { machines, waits: 0 }, cx);
            return;
        }
        let machine = machines.remove(0);
        if !self.software.can_login(machine, product) {
            self.show(Dialog::AtTerminal { product, machine }, cx);
            return;
        }
        let before = (self.told_of(machine))
            .and_then(|info| info.agent_accounts(product.id()))
            .map(|known| known.accounts.iter().map(|account| account.id.clone()).collect())
            .unwrap_or_default();
        Self::write(&self.fields.code, "", cx);
        let login = Login {
            product,
            machine,
            rest: machines,
            started: None,
            was_told: false,
            before,
            opened: false,
            sending: false,
            code_ok: false,
            failed: None,
        };
        self.show(Dialog::Login(login), cx);
        self.start_login(cx);
    }

    /// Starts the login the dialog is of, or starts it again.
    pub(super) fn start_login(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::Login(login)) = &mut self.dialog else {
            return;
        };
        login.started = None;
        login.failed = (!self.online).then(|| i18n::text("common-not-connected").into_owned());
        if login.failed.is_some() {
            return cx.notify();
        }
        let (product, id) = (login.product, login.machine);
        let Some(machine) = self.id_of(id) else {
            return;
        };
        self.ask(Asked::LoginStart, |request_id| match product {
            Product::GitHub => ClientToHub::SetupGitHubLogin { request_id, machine },
            _ => ClientToHub::AccountLoginStart {
                request_id,
                machine,
                agent: product.id(),
            },
        });
        self.send(cx);
    }

    /// The login under way on a machine, as the machine tells it.
    fn told_login(&self, machine: u64, product: Product) -> Option<AccountLogin> {
        match product {
            Product::GitHub => self.software.tool(machine, product)?.github_login.clone(),
            _ => self.told_of(machine)?.agent_accounts(product.id())?.login.clone(),
        }
    }

    /// The login the dialog is of: as the machine tells it, or as it was started.
    pub(super) fn login_now(&self, login: &Login) -> Option<AccountLogin> {
        self.told_login(login.machine, login.product)
            .or_else(|| login.started.clone())
    }

    /// Whether the login the dialog is of has ended, logged in.
    fn login_ended(&self, login: &Login) -> bool {
        if login.product == Product::GitHub {
            let tool = self.software.tool(login.machine, login.product);
            return tool.is_some_and(|tool| tool.login.as_deref() == Some("available"));
        }
        let fresh = || {
            (self.told_of(login.machine))
                .and_then(|info| info.agent_accounts(login.product.id()))
                .is_some_and(|known| (known.accounts.iter()).any(|account| !login.before.contains(&account.id)))
        };
        login.code_ok || (self.told_login(login.machine, login.product).is_none() && (login.was_told || fresh()))
    }

    /// Goes on as the login of the dialog ends: to the next machine, or back to the cards.
    pub(super) fn follow_login(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::Login(login)) = &self.dialog else {
            return;
        };
        let told = self.told_login(login.machine, login.product).is_some();
        let ended = self.login_ended(login);
        let Some(Dialog::Login(login)) = &mut self.dialog else {
            return;
        };
        login.was_told |= told;
        if !ended {
            return;
        }
        let (product, machine) = (login.product, login.machine);
        let (rest, before) = (std::mem::take(&mut login.rest), std::mem::take(&mut login.before));
        self.dialog = None;
        self.restage(cx);
        if product.is_agent() {
            self.to_default.push((machine, product, before));
            self.set_defaults();
        }
        self.ask_tools_of(machine);
        if !rest.is_empty() {
            self.log_in(product, rest, cx);
        }
    }

    /// Makes the account that came with a login its machine's default, where there is none to use: gasho-daemon leaves the
    /// default as it was, and the machine's sessions would go on without a login.
    fn set_defaults(&mut self) {
        let waiting = std::mem::take(&mut self.to_default);
        for (id, product, before) in waiting {
            let known = (self.told_of(id)).and_then(|info| info.agent_accounts(product.id()));
            let Some(known) = known else {
                self.to_default.push((id, product, before));
                continue;
            };
            // The card asked for the login: the account there was may be told as a good one for a while after it ended.
            let asked = (self.software.tool(id, product)).is_some_and(|t| t.login.as_deref() == Some("loginRequired"));
            let usable = (known.accounts.iter()).any(|account| account.is_default && account.status == "available");
            if usable && !asked {
                continue;
            }
            let fresh = (known.accounts.iter())
                .find(|account| !before.contains(&account.id) && account.api.is_none())
                .map(|account| account.id.clone());
            match (fresh, self.id_of(id)) {
                (Some(account), Some(machine)) => {
                    self.ask(Asked::Default(id), |request_id| ClientToHub::AccountDefaultSet {
                        request_id,
                        machine,
                        agent: product.id(),
                        account,
                    });
                }
                _ => self.to_default.push((id, product, before)),
            }
        }
    }

    /// 「送る」.
    pub(super) fn send_code(&mut self, cx: &mut Context<Self>) {
        let code = Self::field_text(&self.fields.code, cx).trim().to_owned();
        let Some(Dialog::Login(login)) = &self.dialog else {
            return;
        };
        let Some(now) = self.login_now(login).filter(|now| now.needs_code) else {
            return;
        };
        let (Some(machine), false, false) = (self.id_of(login.machine), login.sending, code.is_empty()) else {
            return;
        };
        if let Some(Dialog::Login(login)) = &mut self.dialog {
            login.sending = true;
        }
        self.wrong = None;
        self.ask(Asked::LoginCode, |request_id| ClientToHub::AccountLoginCode {
            request_id,
            machine,
            login_id: now.login_id,
            code,
        });
        self.send(cx);
    }

    /// 「認証のページを開く」, or its URL copied.
    pub(super) fn open_login_page(&mut self, copy: bool, cx: &mut Context<Self>) {
        let Some(Dialog::Login(login)) = &self.dialog else {
            return;
        };
        let Some(now) = self.login_now(login) else {
            return;
        };
        if copy {
            cx.write_to_clipboard(ClipboardItem::new_string(now.url));
        } else if opens(&now) {
            cx.open_url(&now.url);
        }
        if let Some(Dialog::Login(login)) = &mut self.dialog {
            login.opened = true;
        }
        cx.notify();
    }

    pub(super) fn cancel_login(&mut self, login: &Login, cx: &mut Context<Self>) {
        let (Some(now), Some(machine)) = (self.login_now(login), self.id_of(login.machine)) else {
            return;
        };
        let login_id = now.login_id;
        self.ask(Asked::Nothing, |request_id| match login.product {
            Product::GitHub => ClientToHub::SetupGitHubLoginCancel {
                request_id,
                machine,
                login_id,
            },
            _ => ClientToHub::AccountLoginCancel {
                request_id,
                machine,
                login_id,
            },
        });
        self.send(cx);
    }

    /// 「保存」 of 「Git を設定」.
    pub(super) fn save_git(&mut self, cx: &mut Context<Self>) {
        let [name, email] = [&self.fields.git_name, &self.fields.git_email].map(|field| {
            let text = Self::field_text(field, cx);
            text.trim().to_owned()
        });
        let Some(Dialog::Git { machines, waits: 0 }) = &self.dialog else {
            return;
        };
        let machines: Vec<(u64, String)> = (machines.iter())
            .filter_map(|id| Some((*id, self.id_of(*id)?)))
            .collect();
        let fault = if name.is_empty() || email.is_empty() {
            Some("setup-git-required")
        } else if !looks_like_email(&email) {
            Some("setup-git-email-invalid")
        } else if !self.online {
            Some("common-not-connected")
        } else {
            None
        };
        if let Some(fault) = fault {
            self.wrong = Some(i18n::text(fault).into());
            return cx.notify();
        }
        self.wrong = None;
        if let Some(Dialog::Git { waits, .. }) = &mut self.dialog {
            *waits = machines.len();
        }
        for (id, machine) in machines {
            let (name, email) = (name.clone(), email.clone());
            self.ask(Asked::Git(id), |request_id| ClientToHub::SetupGit {
                request_id,
                machine,
                name,
                email,
            });
        }
        self.send(cx);
    }

    fn git_saved(&mut self, result: &CommandResult, cx: &mut Context<Self>) {
        let Some(Dialog::Git { waits, .. }) = &mut self.dialog else {
            return;
        };
        *waits = waits.saturating_sub(1);
        if !result.ok {
            self.wrong = Some(said(result.error.clone()).into());
        } else if *waits == 0 && self.wrong.is_none() {
            self.dialog = None;
            self.restage(cx);
        }
    }
}

/// Something before the @ and something after, neither with a space.
fn looks_like_email(text: &str) -> bool {
    text.split_once('@').is_some_and(|(user, host)| {
        !user.is_empty() && !host.is_empty() && !host.contains('@') && !text.contains(char::is_whitespace)
    })
}

// The Gasho server the person has.
impl Setup {
    /// 「Gasho サーバーを構築済み？」.
    pub(super) fn ask_for_server(&mut self, cx: &mut Context<Self>) {
        Self::write(&self.fields.relay, "", cx);
        self.show(Dialog::Relay { asking: None }, cx);
    }

    /// 「次へ」 of 「中継サーバーに接続」.
    pub(super) fn find_relay(&mut self, cx: &mut Context<Self>) {
        let Some(Dialog::Relay { asking: None }) = &self.dialog else {
            return;
        };
        let written = Self::field_text(&self.fields.relay, cx);
        if written.trim().is_empty() {
            self.wrong = Some(i18n::text("setup-hub-required").into());
            return cx.notify();
        }
        let Some((address, host)) = relay_address(&written) else {
            self.wrong = Some(i18n::text("setup-hub-invalid").into());
            return cx.notify();
        };
        let Ok(agent) = self.root.read_with(cx, |root, _| root.agent.clone()) else {
            return;
        };
        self.wrong = None;
        let found = cx
            .background_executor()
            .spawn(async move { hub::resolve_to_pair(&agent, &address).await });
        let asking = cx.spawn(async move |this, cx| {
            let found = found.await;
            this.update(cx, |this, cx| {
                match found {
                    Ok(server) => {
                        this.dialog = None;
                        this.restage(cx);
                        this.root
                            .update(cx, |root, cx| root.register_beside_setup(&server, cx))
                            .ok();
                    }
                    Err(e) => {
                        this.dialog = Some(Dialog::Relay { asking: None });
                        let why = match e {
                            Error::Unreachable => install::unreachable_relay(&host),
                            e => e.to_string(),
                        };
                        this.wrong = Some(why.into());
                    }
                }
                cx.notify();
            })
            .ok();
        });
        self.dialog = Some(Dialog::Relay { asking: Some(asking) });
        cx.notify();
    }
}

/// The URL of a relay written as its address alone, or as a URL, and its host: gasho-hub's port where neither a port nor
/// a scheme is written.
fn relay_address(written: &str) -> Option<(String, String)> {
    let written = written.trim().trim_end_matches('/');
    let has_scheme = written.contains("://");
    let full = if has_scheme {
        written.to_owned()
    } else {
        format!("http://{written}")
    };
    let mut url = url::Url::parse(&full).ok()?;
    if !matches!(url.scheme(), "http" | "https") || !url.username().is_empty() || url.password().is_some() {
        return None;
    }
    let host = url.host_str()?.to_owned();
    if !has_scheme && url.port().is_none() {
        url.set_port(Some(install::HUB_PORT)).ok()?;
    }
    Some((url.as_str().trim_end_matches('/').to_owned(), host))
}

#[cfg(test)]
mod checks {
    use super::{looks_like_email, relay_address};

    #[test]
    fn a_relay_is_written_as_an_address_or_a_url() {
        let read = |written| relay_address(written).map(|(url, _)| url);
        assert_eq!(read("192.168.1.20").as_deref(), Some("http://192.168.1.20:7742"));
        assert_eq!(read(" nas.local:8080/ ").as_deref(), Some("http://nas.local:8080"));
        assert_eq!(read("https://gasho.example").as_deref(), Some("https://gasho.example"));
        assert_eq!(
            read("http://192.168.1.20:7742").as_deref(),
            Some("http://192.168.1.20:7742")
        );
        assert_eq!(read("ssh://nas.local"), None);
        assert_eq!(read("two words"), None);
    }

    #[test]
    fn an_email_has_both_its_sides() {
        assert!(looks_like_email("dev@example.com"));
        for wrong in ["dev", "@example.com", "dev@", "a b@example.com", "a@b@c"] {
            assert!(!looks_like_email(wrong), "{wrong}");
        }
    }
}
