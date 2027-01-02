// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The machines of the setup: those this one has connected to, those the person adds, and the one picked as the relay
//! (gasho-hub's machine). Nothing here connects to anything.

use super::hosts::{PORT, Place};
use crate::i18n;

/// What a machine runs, from what it told of itself ([`Place::os`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum System {
    Linux,
    Mac,
    Windows,
    /// It has not told yet.
    Unknown,
}

impl System {
    pub fn of(os: &str) -> Self {
        match os {
            "" => Self::Unknown,
            os if os.starts_with("macOS") => Self::Mac,
            os if os.starts_with("Windows") => Self::Windows,
            _ => Self::Linux,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Machine {
    pub id: u64,
    pub place: Place,
    /// Connected to, and picked by the person for the setup.
    pub added: bool,
    /// Added for the relay alone: no agent works on it.
    pub relay_only: bool,
}

impl Machine {
    pub fn system(&self) -> System {
        System::of(&self.place.os)
    }
}

/// Why what the person wrote is not taken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    /// 「マシンを追加」 without the name or the address.
    NoNameOrHost,
    /// 「接続内容を編集」 without the user or the address.
    NoUserOrHost,
    Port,
    /// The address is an added machine's.
    Added(String),
    /// The address is another machine's of the list.
    Listed(String),
}

impl Fault {
    pub fn text(&self) -> String {
        match self {
            Self::NoNameOrHost => i18n::text("setup-add-required").into_owned(),
            Self::NoUserOrHost => i18n::text("setup-edit-required").into_owned(),
            Self::Port => i18n::text("setup-port-invalid").into_owned(),
            Self::Added(host) => i18n::text_with("setup-add-already", [("host", host.as_str().into())]),
            Self::Listed(host) => i18n::text_with("setup-edit-listed", [("host", host.as_str().into())]),
        }
    }
}

/// What the person wrote in 「マシンを追加」: `user` and `port` where they wrote them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Written {
    pub name: String,
    pub host: String,
    pub user: Option<String>,
    pub port: Option<u16>,
}

impl Written {
    fn is_at(&self, place: &Place) -> bool {
        (place.ssh == self.host || place.host.eq_ignore_ascii_case(&self.host))
            && self.port.is_none_or(|port| port == place.port)
    }
}

/// What an edit came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edited {
    /// What ssh connects to is another one now, and the machine was added: it is connected to again.
    pub rejoin: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Machines {
    list: Vec<Machine>,
    last: u64,
    /// The relay the person picked: the recommended one until then.
    relay: Option<u64>,
}

fn port(written: &str) -> Result<Option<u16>, Fault> {
    match written.trim() {
        "" => Ok(None),
        written => match written.parse() {
            Ok(port @ 1..) if written.bytes().all(|b| b.is_ascii_digit()) => Ok(Some(port)),
            _ => Err(Fault::Port),
        },
    }
}

/// What ssh would take for an option, or for several words, is no address.
fn is_host(host: &str) -> bool {
    !host.is_empty() && !host.starts_with('-') && !host.contains(|c: char| c.is_whitespace() || c.is_control())
}

impl Machines {
    /// The list, with the machines kept from before first.
    pub fn new(kept: Vec<Place>) -> Self {
        let mut machines = Self::default();
        machines.know(kept);
        machines
    }

    /// Lists the machines of `places` that are not listed.
    pub fn know(&mut self, places: Vec<Place>) {
        for place in places {
            if self.at(&place.host, place.port).is_none() {
                self.push(place, false, false);
            }
        }
    }

    /// Takes `places` as another list has them now. A machine that is at another address since is told by what gasho-hub
    /// knows it as.
    pub fn take_in(&mut self, places: impl IntoIterator<Item = Place>) {
        for place in places {
            let device = place.device.as_deref();
            let known = (self.at(&place.host, place.port)).or_else(|| self.of_device(device?));
            let Some(id) = known.map(|machine| machine.id) else {
                self.push(place, false, false);
                continue;
            };
            if let Some(device) = device {
                self.registered(id, device);
            }
            if let Some(machine) = self.get_mut(id) {
                machine.place = place;
            }
        }
    }

    fn push(&mut self, place: Place, added: bool, relay_only: bool) -> u64 {
        self.last += 1;
        self.list.push(Machine {
            id: self.last,
            place,
            added,
            relay_only,
        });
        self.last
    }

    pub fn get(&self, id: u64) -> Option<&Machine> {
        self.list.iter().find(|machine| machine.id == id)
    }

    fn get_mut(&mut self, id: u64) -> Option<&mut Machine> {
        self.list.iter_mut().find(|machine| machine.id == id)
    }

    fn at(&self, host: &str, port: u16) -> Option<&Machine> {
        self.list.iter().find(|machine| machine.place.is_at(host, port))
    }

    /// The machines of the list: one added for the relay alone is not among them.
    pub fn shown(&self) -> impl Iterator<Item = &Machine> {
        self.list.iter().filter(|machine| !machine.relay_only)
    }

    fn added(&self) -> impl Iterator<Item = &Machine> {
        self.list.iter().filter(|machine| machine.added)
    }

    /// What the person wrote in 「マシンを追加」 (`user@host` in `host`).
    pub fn write(&self, name: &str, host: &str, at: &str) -> Result<Written, Fault> {
        let (user, host) = match host.trim().rsplit_once('@') {
            Some((user, host)) => (Some(user.trim()).filter(|user| !user.is_empty()), host.trim()),
            None => (None, host.trim()),
        };
        let name = name.trim();
        if name.is_empty() || !is_host(host) {
            return Err(Fault::NoNameOrHost);
        }
        let written = Written {
            name: name.to_owned(),
            host: host.to_owned(),
            user: user.map(str::to_owned),
            port: port(at)?,
        };
        if self.added().any(|machine| written.is_at(&machine.place)) {
            return Err(Fault::Added(written.host));
        }
        Ok(written)
    }

    /// The machine whose gasho-daemon gasho-hub knows as `device`.
    pub fn of_device(&self, device: &str) -> Option<&Machine> {
        (self.list.iter()).find(|machine| machine.place.device.as_deref() == Some(device))
    }

    /// The machines at the address written.
    pub fn at_written<'a>(&'a self, written: &'a Written) -> impl Iterator<Item = &'a Machine> {
        self.list.iter().filter(|machine| written.is_at(&machine.place))
    }

    /// The gasho-daemon installed on a machine is registered as `device`.
    pub fn registered(&mut self, id: u64, device: &str) {
        for machine in &mut self.list {
            if machine.id == id {
                machine.place.device = Some(device.to_owned());
            } else if machine.place.device.as_deref() == Some(device) {
                machine.place.device = None;
            }
        }
    }

    /// Takes what the person wrote in place of how a machine whose gasho-daemon runs is connected to (`user@host` in
    /// `host`): it is connected to only once it is needed again.
    pub fn rewrite(&mut self, id: u64, name: &str, host: &str, at: &str) -> Result<(), Fault> {
        let written = self.write(name, host, at)?;
        let port = written.port.unwrap_or(PORT);
        if self.at(&written.host, port).is_some_and(|other| other.id != id) {
            return Err(Fault::Listed(written.host));
        }
        if let Some(Machine { place, .. }) = self.get_mut(id) {
            if place.host != written.host {
                // Its Host in the config leads to the address of before.
                place.ssh.clone_from(&written.host);
            }
            place.name = (written.name != written.host).then_some(written.name);
            place.host = written.host;
            place.user = written.user.unwrap_or_default();
            place.port = port;
        }
        Ok(())
    }

    /// Takes what the person wrote in 「接続内容を編集」 of a machine.
    pub fn edit(&mut self, id: u64, name: &str, user: &str, host: &str, at: &str) -> Result<Edited, Fault> {
        let (name, user, host) = (name.trim(), user.trim(), host.trim());
        if user.is_empty() || user.starts_with('-') || !is_host(host) {
            return Err(Fault::NoUserOrHost);
        }
        let port = port(at)?.unwrap_or(PORT);
        if self.at(host, port).is_some_and(|other| other.id != id) {
            return Err(Fault::Listed(host.to_owned()));
        }
        let Some(machine) = self.get_mut(id) else {
            return Ok(Edited { rejoin: false });
        };
        let place = &mut machine.place;
        let moved = place.host != host || place.port != port;
        let other = moved || place.user != user;
        if place.host != host {
            // Its Host in the config leads to the address of before.
            host.clone_into(&mut place.ssh);
            host.clone_into(&mut place.host);
        }
        if moved {
            place.os.clear();
        }
        user.clone_into(&mut place.user);
        place.port = port;
        place.name = (!name.is_empty() && name != host).then(|| name.to_owned());
        let rejoin = other && std::mem::take(&mut machine.added);
        if rejoin && self.relay == Some(id) {
            self.relay = None;
        }
        Ok(Edited { rejoin })
    }

    /// Adds `place`, which ssh connected to and which said that it runs `os`. One added for the relay is the relay.
    pub fn joined(&mut self, mut place: Place, os: String, for_relay: bool) -> u64 {
        place.os = os;
        let id = match self.at(&place.host, place.port).map(|machine| machine.id) {
            Some(id) => {
                let Some(machine) = self.get_mut(id) else { return id };
                let was_added = std::mem::replace(&mut machine.added, true);
                machine.relay_only = for_relay && !was_added;
                place.device = machine.place.device.take();
                machine.place = place;
                id
            }
            None => self.push(place, true, for_relay),
        };
        if for_relay {
            self.relay = Some(id);
        }
        id
    }

    /// Takes a machine off the setup: it stays listed.
    pub fn leave(&mut self, id: u64) {
        if let Some(machine) = self.get_mut(id) {
            machine.added = false;
        }
        if self.relay == Some(id) {
            self.relay = None;
        }
    }

    /// Whether the person has added a machine to go on with.
    pub fn any_added(&self) -> bool {
        self.added().any(|machine| !machine.relay_only)
    }

    /// The machines gasho-daemon goes on: not Windows, where it does not run yet (4rtofl/Gasho.Epic#1565).
    pub fn workers(&self) -> Vec<&Machine> {
        (self.added())
            .filter(|machine| !machine.relay_only && machine.system() != System::Windows)
            .collect()
    }

    /// Whether a machine added takes no gasho-daemon.
    pub fn leaves_windows_out(&self) -> bool {
        (self.added()).any(|machine| !machine.relay_only && machine.system() == System::Windows)
    }

    /// The machines that may be the relay, of which the words in `find` are part.
    pub fn relays(&self, find: &str) -> Vec<&Machine> {
        let find = find.trim().to_lowercase();
        (self.added())
            .filter(|Machine { place, .. }| {
                [place.shown(), &place.host, &place.user]
                    .iter()
                    .any(|text| text.to_lowercase().contains(&find))
            })
            .collect()
    }

    /// The machine best for the relay: a server rather than somebody's Mac or PC, which sleeps or is closed, and of those
    /// a Mac, where the app installs gasho-hub, rather than Windows. The first of its kind in the list.
    pub fn recommended(&self) -> Option<&Machine> {
        let rank = |machine: &&Machine| match machine.system() {
            System::Linux => 0,
            System::Unknown => 1,
            System::Mac => 2,
            System::Windows => 3,
        };
        (self.added().filter(|machine| !machine.relay_only)).min_by_key(rank)
    }

    /// The relay: the one the person picked, or the recommended one.
    pub fn relay(&self) -> Option<&Machine> {
        (self.relay.and_then(|id| self.get(id)))
            .filter(|machine| machine.added)
            .or_else(|| self.recommended())
    }

    pub fn pick_relay(&mut self, id: u64) {
        self.relay = Some(id);
    }

    /// What this device keeps of them ([`super::kept`]): those connected to, now or before.
    pub fn kept(&self) -> Vec<Place> {
        (self.list.iter())
            .filter(|machine| !machine.place.os.is_empty())
            .map(|machine| machine.place.clone())
            .collect()
    }

    /// `kept` with what changed in this list since it was `before`, and nothing else of it.
    pub fn kept_since(&self, before: &Self, kept: &[Place]) -> Vec<Place> {
        let told = |machine: &Machine| (!machine.place.os.is_empty()).then(|| machine.place.clone());
        let mut kept = kept.to_vec();
        for machine in &self.list {
            let (was, is) = (before.get(machine.id).and_then(told), told(machine));
            if was == is {
                continue;
            }
            let at = (was.iter().chain(&is))
                .find_map(|place| (kept.iter()).position(|other| other.is_at(&place.host, place.port)));
            match (at, is) {
                (Some(at), Some(place)) => kept[at] = place,
                (Some(at), None) => {
                    kept.remove(at);
                }
                (None, Some(place)) => kept.push(place),
                (None, None) => {}
            }
        }
        kept
    }
}
