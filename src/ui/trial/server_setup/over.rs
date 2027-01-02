// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The setup over 設定 › 端末 (4rtofl/Gasho.Epic#2165): a machine more is connected to over SSH and takes a gasho-daemon of
//! the Gasho server this app is on, one added from this device is connected to again and its gasho-daemon started again,
//! and what is beside Gasho is installed and logged in to, a machine at a time. The dialogs are the setup's; what is
//! under them is `ui/settings/machines.rs`, which reads the rest here.
//!
//! How a machine is connected to stays on this device ([`KeptMachines`]), and a password is kept nowhere.

use std::time::Duration;

use gasho_gpui::server_setup::hosts::PORT;
use gasho_gpui::server_setup::install::TakenIn;
use gasho_gpui::server_setup::machines::{Fault, System, Written};
use gasho_gpui::server_setup::software::At;
use gasho_gpui::server_setup::ssh::aside;

use super::*;

/// How long a gasho-daemon started again is waited for before it is said not to have come.
const COMES_BACK: Duration = Duration::from_secs(60);

/// What the one over the settings waits for.
#[derive(Default)]
pub(super) struct Over {
    /// The machines a gasho-daemon goes on, until the Gasho server tells of them.
    coming: Vec<Coming>,
    /// The gasho-daemons being started again, by what the Gasho server knows them as: none, or why they were not.
    restarts: HashMap<String, Restart>,
    /// The machine whose page is open, as the Gasho server knows it: its tools alone are asked for.
    page: Option<String>,
    /// The numbers the setup knows the machines by, each for what the Gasho server knows one as.
    numbers: HashMap<String, u64>,
}

struct Coming {
    machine: u64,
    /// What the Gasho server knows it as, once it is registered: its install may still go on.
    device: Option<String>,
    /// Its install ended, and the Gasho server knows it.
    came: bool,
    failed: Option<String>,
    _works: Option<Task<()>>,
    _registers: Option<Task<()>>,
}

impl Coming {
    /// Whether the row of the machine itself is there, among those `told`.
    fn is_told(&self, told: &[MachineInfo]) -> bool {
        (self.device.as_ref()).is_some_and(|device| told.iter().any(|machine| machine.id == *device))
    }
}

struct Restart {
    failed: Option<String>,
    _works: Option<Task<()>>,
}

/// A machine a gasho-daemon goes on, as its row shows it.
pub(in crate::ui) struct ComingRow {
    pub(in crate::ui) machine: u64,
    pub(in crate::ui) name: String,
    pub(in crate::ui) os: String,
    pub(in crate::ui) failed: Option<String>,
}

/// Runs what waits for ssh on a thread of its own: none where that thread is gone.
pub(super) async fn on_thread<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    let (tells, told) = async_channel::bounded(1);
    aside(move || {
        tells.try_send(work()).ok();
    });
    told.recv().await.ok()
}

/// The one over 設定 › 端末, made as the settings first open.
pub(in crate::ui) fn open_setup_over(root: &mut Root, cx: &mut Context<Root>) {
    if root.setup.over.is_none() {
        let of = cx.weak_entity();
        // Where the settings cannot be kept, neither can the machines.
        let config = root.path.clone().unwrap_or_default();
        let focus = root.focus.clone();
        let over = cx.new(|cx| Setup::new(of, config, Some(focus), cx));
        cx.observe(&over, |root, _, cx| App::notify(cx, root.settings.entity_id()))
            .detach();
        root.setup.over = Some(over);
        // The devices registered are listed there too.
        cx.observe(&root.devices.clone(), |root, _, cx| {
            if root.settings_modal_open() {
                App::notify(cx, root.settings.entity_id());
            }
        })
        .detach();
    } else if let Some(over) = &root.setup.over {
        // The setup may have added more meanwhile.
        over.update(cx, |over, _| over.machines.read());
    }
    follow_over(root, cx);
}

pub(in crate::ui) fn setup_over(root: &Root) -> Option<&Entity<Setup>> {
    root.setup.over.as_ref()
}

/// What is drawn of it over the settings: the dialog open.
pub(in crate::ui) fn setup_over_view(root: &Root) -> Option<AnyView> {
    setup_over(root).cloned().map(Into::into)
}

/// Whether a dialog of it is open, which takes the keys itself.
pub(in crate::ui) fn setup_over_asks(root: &Root, cx: &App) -> bool {
    setup_over(root).is_some_and(|setup| setup.read(cx).dialog.is_some())
}

/// Tells it of the machines and the connection, while there is someone to see it.
pub(super) fn follow_over(root: &mut Root, cx: &mut Context<Root>) {
    let (Some(setup), Screen::Connected(live)) = (root.setup.over.clone(), &root.screen) else {
        return;
    };
    if !root.settings_modal_open() {
        return;
    }
    let online = matches!(live.link, Link::Online);
    let machines: Vec<MachineInfo> = live.machines.list.iter().cloned().collect();
    setup.update(cx, |setup, cx| setup.follow_registered(online, machines, cx));
}

impl Setup {
    fn follow_registered(&mut self, online: bool, machines: Vec<MachineInfo>, cx: &mut Context<Self>) {
        let Some(over) = &mut self.over else {
            return;
        };
        let mut workers = Vec::new();
        for machine in &machines {
            let next = over.numbers.len() as u64 + 1;
            let number = *over.numbers.entry(machine.id.clone()).or_insert(next);
            workers.push((number, machine.id.clone(), machine.name.clone()));
            if online && machine.connected {
                over.restarts.remove(&machine.id);
            }
        }
        (over.coming).retain(|coming| !(coming.came && coming.is_told(&machines)));
        let install = Install::of_registered(workers);
        self.software.follow(install.workers());
        self.install = Some(install);
        self.follow(online, machines, cx);
    }

    /// Whether the tools of a machine are to be asked for: all the machines' in the setup itself, and here those of the one
    /// whose page is open.
    pub(super) fn is_looked_at(&self, machine: u64) -> bool {
        (self.over.as_ref()).is_none_or(|over| over.page.is_some() && over.page == self.id_of(machine))
    }

    /// The page of the machine the Gasho server knows as `device` is open, or none is.
    pub(in crate::ui) fn look_at(&mut self, device: Option<String>, cx: &mut Context<Self>) {
        let (online, told) = (self.online, std::mem::take(&mut self.told));
        if let Some(over) = &mut self.over {
            over.page = device;
        }
        self.follow(online, told, cx);
    }

    /// How far a product is on the machine the Gasho server knows as `device`: none until it has told.
    pub(in crate::ui) fn product_at(&self, device: &str, product: Product) -> Option<At> {
        self.software.at(self.machine_of(device)?, product)
    }

    pub(in crate::ui) fn product_version(&self, device: &str, product: Product) -> Option<String> {
        self.software.tool(self.machine_of(device)?, product)?.version.clone()
    }

    /// The button of a product: its terms, its login, or what failed once more.
    pub(in crate::ui) fn act_on_device(&mut self, device: &str, product: Product, cx: &mut Context<Self>) {
        let Some(machine) = self.machine_of(device) else {
            return;
        };
        match self.software.at(machine, product) {
            Some(At::Failed(_) | At::Manual(_)) => self.act_again_on(machine, product, cx),
            _ => self.act(product, Some(machine), cx),
        }
    }

    /// How the machine is connected to, where this app installed its gasho-daemon.
    pub(in crate::ui) fn place_of(&self, device: &str) -> Option<&Place> {
        self.machines.of_device(device).map(|machine| &machine.place)
    }

    /// The machines a gasho-daemon goes on that have no row of their own yet, and those it did not go on whole.
    pub(in crate::ui) fn coming(&self) -> Vec<ComingRow> {
        let coming = self.over.iter().flat_map(|over| &over.coming);
        coming
            .filter(|coming| coming.failed.is_some() || !coming.is_told(&self.told))
            .filter_map(|coming| {
                let place = &self.machines.get(coming.machine)?.place;
                Some(ComingRow {
                    machine: coming.machine,
                    name: place.shown().to_owned(),
                    os: place.os.clone(),
                    failed: coming.failed.clone(),
                })
            })
            .collect()
    }

    /// 「マシンを追加する」.
    pub(in crate::ui) fn add_over(&mut self, cx: &mut Context<Self>) {
        self.open_add(false, cx);
    }

    /// What was written, where no machine the Gasho server knows is there.
    pub(super) fn not_there(&self, new: Written) -> Result<Written, Fault> {
        let Some(over) = &self.over else {
            return Ok(new);
        };
        let taken = self.machines.at_written(&new).any(|machine| {
            let known = |device: &String| self.told.iter().any(|told| told.id == *device);
            let comes = |coming: &Coming| coming.machine == machine.id && coming.failed.is_none();
            machine.place.device.as_ref().is_some_and(known) || over.coming.iter().any(comes)
        });
        if taken { Err(Fault::Added(new.host)) } else { Ok(new) }
    }

    /// 「接続内容を編集」.
    pub(in crate::ui) fn edit_over(&mut self, device: &str, cx: &mut Context<Self>) {
        let Some(machine) = self.machines.of_device(device) else {
            return;
        };
        let (id, place) = (machine.id, machine.place.clone());
        let more = place.port != PORT;
        let host = if place.user.is_empty() {
            place.host.clone()
        } else {
            format!("{}@{}", place.user, place.host)
        };
        let port = if more { place.port.to_string() } else { String::new() };
        // The name it has in Gasho, which may have been changed from another device.
        let name = (self.told.iter().find(|told| told.id == device)).map_or(place.shown(), |told| &told.name);
        Self::write(&self.fields.name, name, cx);
        Self::write(&self.fields.host, &host, cx);
        Self::write(&self.fields.port, &port, cx);
        self.show(
            Dialog::Add {
                for_relay: false,
                more,
                of: Some(id),
            },
            cx,
        );
    }

    /// 「保存」 of it: its name is changed in Gasho too.
    pub(super) fn rewritten(&mut self, id: u64, cx: &mut Context<Self>) {
        self.dialog = None;
        self.restage(cx);
        let Some(place) = self.machines.get(id).map(|machine| &machine.place) else {
            return;
        };
        let (Some(device), name) = (place.device.clone(), place.shown().to_owned()) else {
            return;
        };
        if (self.told.iter()).any(|told| told.id == device && told.name != name) {
            let root = self.root.clone();
            cx.defer(move |cx| {
                root.update(cx, |root, cx| root.rename_machine(device, name, cx)).ok();
            });
        }
    }

    /// A machine was connected to.
    pub(super) fn joined_over(&mut self, what: Joins, place: Place, os: String, cx: &mut Context<Self>) {
        if matches!(self.dialog, Some(Dialog::Connect)) {
            self.dialog = None;
            self.restage(cx);
        }
        let id = self.machines.change(|machines| {
            let id = machines.joined(place, os, false);
            machines.leave(id);
            id
        });
        match what {
            Joins::New { .. } => self.take_in(id, cx),
            Joins::Listed(_) => self.start_again(id, cx),
        }
        cx.notify();
    }

    fn change_coming(&mut self, machine: u64, change: impl FnOnce(&mut Coming)) {
        let Some(over) = &mut self.over else {
            return;
        };
        if let Some(coming) = over.coming.iter_mut().find(|coming| coming.machine == machine) {
            change(coming);
        }
    }

    /// Puts a gasho-daemon on a machine connected to, registered with the Gasho server this app is on.
    fn take_in(&mut self, machine: u64, cx: &mut Context<Self>) {
        let Some(place) = self.machines.get(machine).map(|machine| machine.place.clone()) else {
            return;
        };
        let windows = System::of(&place.os) == System::Windows;
        let (tells, told) = async_channel::bounded(1);
        let registers = (!windows).then(|| {
            cx.spawn(async move |this, cx| {
                let Ok(device) = told.recv().await else {
                    return;
                };
                this.update(cx, |this, cx| {
                    this.change_coming(machine, |coming| coming.device = Some(device));
                    cx.notify();
                })
                .ok();
            })
        });
        let works = (!windows).then(|| {
            let (root, ssh) = (self.root.clone(), self.ssh.clone());
            cx.spawn(async move |this, cx| {
                let registered = move |id: &str| {
                    tells.try_send(id.to_owned()).ok();
                };
                let came = Self::taken_in(&root, ssh, place, registered, cx).await;
                this.update(cx, |this, cx| this.came_in(machine, came, cx)).ok();
            })
        });
        let Some(over) = &mut self.over else {
            return;
        };
        over.coming.retain(|coming| coming.machine != machine);
        over.coming.push(Coming {
            machine,
            device: None,
            came: false,
            failed: windows.then(|| i18n::text("setup-confirm-windows").into_owned()),
            _works: works,
            _registers: registers,
        });
        cx.notify();
    }

    /// The id of the gasho-daemon that was put on `place`, which the Gasho server itself says it knows. `registered` is told
    /// it as soon as it says so itself.
    async fn taken_in(
        root: &WeakEntity<Root>,
        ssh: Ssh,
        place: Place,
        registered: impl FnOnce(&str) + Send + 'static,
        cx: &mut gpui::AsyncApp,
    ) -> Result<String, String> {
        let offline = || i18n::text("common-not-connected").into_owned();
        let asks = root.update(cx, |root, _| {
            let connected = root.connection.connected()?;
            Some((root.agent.clone(), connected.server.clone(), connected.device.clone()))
        });
        let (agent, server, device) = asks.ok().flatten().ok_or_else(offline)?;
        let code = {
            let (agent, server, device) = (agent.clone(), server.clone(), device.clone());
            let asked = cx
                .background_executor()
                .spawn(async move { hub::create_pairing_code(&agent, &server, &device).await });
            asked.await.map_err(|e| e.to_string())?.code
        };
        let TakenIn { id, server: at, came } = {
            let (ssh, place, server) = (ssh.clone(), place.clone(), server.clone());
            let installs = on_thread(move || install::take_in(&ssh, &place, &server, &code, registered));
            installs.await.ok_or_else(offline)??
        };
        let listed = cx
            .background_executor()
            .spawn(async move { hub::list_devices(&agent, &server, &device).await });
        let why = match listed.await {
            Ok(devices) if devices.iter().any(|device| device.id == id) => return came.map(|()| id),
            Ok(_) => i18n::text_with("setup-relay-another", [("server", at.into())]),
            Err(e) => e.to_string(),
        };
        let told = why.clone();
        Err((on_thread(move || install::take_back(&ssh, &place, &id, told)).await).unwrap_or(why))
    }

    fn came_in(&mut self, machine: u64, came: Result<String, String>, cx: &mut Context<Self>) {
        match came {
            Ok(device) => {
                (self.machines).change(|machines| machines.registered(machine, &device));
                let told = self.told.iter().any(|told| told.id == device);
                if let Some(over) = self.over.as_mut().filter(|_| told) {
                    over.coming.retain(|coming| coming.machine != machine);
                }
                self.change_coming(machine, |coming| {
                    coming.device = Some(device);
                    coming.came = true;
                });
                let root = self.root.clone();
                cx.defer(move |cx| {
                    root.update(cx, |root, cx| root.devices_reload(cx)).ok();
                });
            }
            Err(why) => self.change_coming(machine, |coming| coming.failed = Some(why)),
        }
        cx.notify();
    }

    /// 「もう一度」 of a machine no gasho-daemon came on.
    pub(in crate::ui) fn take_in_again(&mut self, machine: u64, cx: &mut Context<Self>) {
        self.take_in(machine, cx);
    }

    /// Takes the row of a machine no gasho-daemon came on away.
    pub(in crate::ui) fn give_up_coming(&mut self, machine: u64, cx: &mut Context<Self>) {
        if let Some(over) = &mut self.over {
            over.coming.retain(|coming| coming.machine != machine);
        }
        cx.notify();
    }

    /// 「Daemon を起動し直す」: the machine is connected to first, where the person may be asked for a password.
    pub(in crate::ui) fn restart(&mut self, device: &str, cx: &mut Context<Self>) {
        let Some(machine) = self.machines.of_device(device).filter(|_| self.joining.is_none()) else {
            return;
        };
        let (id, place) = (machine.id, machine.place.clone());
        if let Some(over) = &mut self.over {
            over.restarts.remove(device);
        }
        self.join_known(id, place, cx);
    }

    /// Whether the gasho-daemon is being started again…
    pub(in crate::ui) fn restarts(&self, device: &str) -> bool {
        let joins = self
            .machines
            .of_device(device)
            .is_some_and(|machine| self.connects(machine.id));
        let restart = self.over.as_ref().and_then(|over| over.restarts.get(device));
        joins || restart.is_some_and(|restart| restart.failed.is_none())
    }

    /// …and why it was not, the last time.
    pub(in crate::ui) fn not_restarted(&self, device: &str) -> Option<&str> {
        self.over.as_ref()?.restarts.get(device)?.failed.as_deref()
    }

    /// That the machine `id` was not connected to is why its gasho-daemon was not started again.
    pub(super) fn not_started_again(&mut self, id: u64, why: String) {
        let device = self.machines.get(id).and_then(|machine| machine.place.device.clone());
        if let (Some(over), Some(device)) = (&mut self.over, device) {
            let restart = Restart {
                failed: Some(why),
                _works: None,
            };
            over.restarts.insert(device, restart);
        }
    }

    fn start_again(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(place) = self.machines.get(id).map(|machine| machine.place.clone()) else {
            return;
        };
        let (Some(device), ssh) = (place.device.clone(), self.ssh.clone()) else {
            return;
        };
        let host = place.host.clone();
        let works = cx.spawn(async move |this, cx| {
            let started = on_thread(move || install::start_again(&ssh, &place)).await;
            let why = match started {
                Some(Ok(())) => {
                    // It is done once the Gasho server tells that the machine came (`follow_registered`).
                    cx.background_executor().timer(COMES_BACK).await;
                    i18n::text_with("devices-lost-machine-latin", [("name", host.into())])
                }
                Some(Err(why)) => why,
                None => i18n::text("common-no-reply").into_owned(),
            };
            this.update(cx, |this, cx| {
                this.not_started_again(id, why);
                cx.notify();
            })
            .ok();
        });
        if let Some(over) = &mut self.over {
            let restart = Restart {
                failed: None,
                _works: Some(works),
            };
            over.restarts.insert(device, restart);
        }
        cx.notify();
    }
}
