// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The machines of 設定 › 端末 in Gasho Canary (4rtofl/Gasho.Epic#2165), a row each: the gasho-daemon, the gasho-senju and
//! the gasho-hub that say they are on the same machine ([`crate::state::MachineHost`]) are one row ([`rows`]). One that
//! says nothing of its machine, from an older version, has its own row, and is updated from there as the others are
//! ([`updates`]).

use crate::bulk_update;
use crate::i18n;
use crate::state::{MachineHost, MachineInfo, Machines, SenjuInfo};
use crate::trial::update_together::{Kind, Target, senju_update_to};

/// What a machine runs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Os {
    Mac,
    /// What it calls itself ("Ubuntu"), where it says so.
    Linux(Option<String>),
    Windows,
    #[default]
    Unknown,
}

impl Os {
    fn of_host(host: Option<&MachineHost>) -> Self {
        match host.and_then(|host| host.os.as_deref()) {
            Some("macos") => Self::Mac,
            Some("linux") => Self::Linux(host.and_then(|host| host.os_name.clone())),
            Some("windows") => Self::Windows,
            _ => Self::Unknown,
        }
    }

    /// A Senju's, which an older one tells by its desktop alone.
    fn of_senju(senju: &SenjuInfo) -> Self {
        match Self::of_host(senju.host.as_ref()) {
            Self::Unknown => match senju.platform.as_deref() {
                Some("macos") => Self::Mac,
                Some("x11" | "wayland") => Self::Linux(None),
                Some("windows") => Self::Windows,
                _ => Self::Unknown,
            },
            os => os,
        }
    }

    /// This one, or `other` where it is not known.
    fn or(self, other: Self) -> Self {
        if self == Self::Unknown { other } else { self }
    }

    /// As the setup names a system (`server_setup::hosts::Place::os`).
    pub fn name(&self) -> &str {
        match self {
            Self::Mac => "macOS",
            Self::Linux(name) => name.as_deref().unwrap_or("Linux"),
            Self::Windows => "Windows",
            Self::Unknown => "",
        }
    }
}

/// A program of Gasho on a machine, by the id it is registered by.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Part {
    Daemon(String),
    Senju(String),
    Hub,
}

/// A row: what runs on one machine.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Machine {
    pub name: String,
    pub os: Os,
    pub daemon: Option<String>,
    pub senju: Option<String>,
    /// gasho-hub runs on it.
    pub hub: bool,
    /// Whether it answers: its gasho-daemon, or what it has in its place.
    pub connected: bool,
}

impl Machine {
    /// What the row is told apart by: it stays the same as the other programs of the machine come and go.
    pub fn part(&self) -> Part {
        match (&self.daemon, &self.senju) {
            (Some(id), _) => Part::Daemon(id.clone()),
            (None, Some(id)) => Part::Senju(id.clone()),
            (None, None) => Part::Hub,
        }
    }

    pub fn has(&self, part: &Part) -> bool {
        match part {
            Part::Daemon(id) => self.daemon.as_ref() == Some(id),
            Part::Senju(id) => self.senju.as_ref() == Some(id),
            Part::Hub => self.hub,
        }
    }

    /// What its controls are named by.
    pub fn key(&self) -> &str {
        (self.daemon.as_deref()).or(self.senju.as_deref()).unwrap_or("hub")
    }

    fn is_of(&self, kind: &Kind) -> bool {
        match kind {
            Kind::Hub => self.hub,
            Kind::Daemon(id) => self.daemon.as_ref() == Some(id),
            Kind::Senju(id) => self.senju.as_ref() == Some(id),
            Kind::App => false,
        }
    }
}

/// The one of `list` (its mark and whether it is connected) that is on the machine of `mark`. Several say so once the
/// machine was copied with its mark, or registered twice: the only one connected of them, and none where that does not
/// tell them apart.
fn on_machine<'a>(list: impl Iterator<Item = (Option<&'a MachineHost>, bool)>, mark: &str) -> Option<usize> {
    let same: Vec<(usize, bool)> = list
        .enumerate()
        .filter(|(_, (host, _))| host.and_then(|host| host.mark.as_deref()) == Some(mark))
        .map(|(at, (_, connected))| (at, connected))
        .collect();
    if let [(at, _)] = same[..] {
        return Some(at);
    }
    let mut connected = same.into_iter().filter(|(_, connected)| *connected);
    let (at, _) = connected.next()?;
    connected.next().is_none().then_some(at)
}

/// The machines, a row each: the working servers as gasho-hub lists them, those of `never` (id and name), registered and
/// never connected, the Senjus on none of them, and gasho-hub, where it is on none of them. `online`: whether gasho-hub
/// answers.
pub fn rows(machines: &Machines, never: &[(String, String)], online: bool) -> Vec<Machine> {
    let senjus = machines.senju.as_deref().unwrap_or_default();
    let daemon_of = |host: Option<&MachineHost>| {
        let mark = host?.mark.as_deref()?;
        on_machine(machines.list.iter().map(|m| (m.host.as_ref(), m.connected)), mark)
    };
    // One Senju to a machine: another with the same mark has a row of its own.
    let senju_of = |host: Option<&MachineHost>| {
        let mark = host?.mark.as_deref()?;
        on_machine(senjus.iter().map(|s| (s.host.as_ref(), s.connected)), mark)
    };
    let mut rows: Vec<Machine> = (machines.list.iter())
        .map(|m| Machine {
            name: m.name.clone(),
            os: Os::of_host(m.host.as_ref()),
            daemon: Some(m.id.clone()),
            connected: online && m.connected,
            ..Machine::default()
        })
        .collect();
    let mut row_of_senju = vec![None; senjus.len()];
    for (at, senju) in senjus.iter().enumerate() {
        let host = senju.host.as_ref();
        if let Some(row) = daemon_of(host).filter(|_| senju_of(host) == Some(at)) {
            rows[row].senju = Some(senju.id.clone());
            rows[row].os = std::mem::take(&mut rows[row].os).or(Os::of_senju(senju));
            row_of_senju[at] = Some(row);
        }
    }
    rows.extend((never.iter()).map(|(id, name)| Machine {
        name: name.clone(),
        daemon: Some(id.clone()),
        ..Machine::default()
    }));
    for (at, senju) in senjus.iter().enumerate() {
        if row_of_senju[at].is_none() {
            row_of_senju[at] = Some(rows.len());
            rows.push(Machine {
                name: senju.name.clone(),
                os: Os::of_senju(senju),
                senju: Some(senju.id.clone()),
                connected: online && senju.connected,
                ..Machine::default()
            });
        }
    }
    if let Some(server) = &machines.server {
        let host = server.host.as_ref();
        let mark = host.and_then(|host| host.mark.as_deref());
        let marked = |m: &MachineInfo| m.host.as_ref().and_then(|host| host.mark.as_deref()) == mark;
        // With the Senju alone only where no working server has the mark: of several, none tells which machine it is.
        let row = if mark.is_some() && machines.list.iter().any(marked) {
            daemon_of(host)
        } else {
            senju_of(host).and_then(|at| row_of_senju[at])
        };
        match row {
            Some(row) => {
                rows[row].hub = true;
                rows[row].os = std::mem::take(&mut rows[row].os).or(Os::of_host(host));
            }
            None => rows.push(Machine {
                name: i18n::text("setup-relay").into_owned(),
                os: Os::of_host(host),
                hub: true,
                connected: online,
                ..Machine::default()
            }),
        }
    }
    rows
}

/// `rows` of a gasho-daemon this app is connected to directly (4rtofl/Gasho.Epic#2164): there is no gasho-hub, and what it
/// sends as the server's is its own.
pub fn without_hub(mut rows: Vec<Machine>) -> Vec<Machine> {
    rows.retain(|row| row.part() != Part::Hub);
    for row in &mut rows {
        row.hub = false;
    }
    rows
}

/// What 「更新」 of a row updates now: of what runs on that machine, in the order it is named. One that went back by itself
/// from that very version is among them, which 「すべて更新」 leaves to its row.
pub fn updates(machine: &Machine, machines: &Machines) -> Vec<Target> {
    let latest = machines.latest.as_ref();
    let hub = machines.server.as_ref().filter(|_| machine.hub).and_then(|server| {
        Some(Target {
            kind: Kind::Hub,
            name: machine.name.clone(),
            from: Some(server.version.clone()),
            to: bulk_update::hub_update_to(Some(server), latest)?,
        })
    });
    let daemon = (machines.list.iter().find(|m| Some(&m.id) == machine.daemon.as_ref())).and_then(|m| {
        Some(Target {
            kind: Kind::Daemon(m.id.clone()),
            name: m.name.clone(),
            from: m.daemon_version.clone(),
            to: bulk_update::daemon_update_to(m, latest)?,
        })
    });
    let senju = (machines
        .senju
        .iter()
        .flatten()
        .find(|s| Some(&s.id) == machine.senju.as_ref()))
    .and_then(|s| {
        Some(Target {
            kind: Kind::Senju(s.id.clone()),
            name: s.name.clone(),
            from: s.version.clone(),
            to: senju_update_to(s, latest)?,
        })
    });
    [hub, daemon, senju].into_iter().flatten().collect()
}

/// What is updated at once, a line to each machine, and one to this app: its name, what it runs, and what of it is
/// updated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub name: String,
    /// None: this app.
    pub os: Option<Os>,
    pub kinds: Vec<Kind>,
}

impl Line {
    /// 「中継サーバー、Daemon、Senju」: none for this app.
    pub fn parts(&self) -> String {
        i18n::listed(self.kinds.iter().filter_map(part_name))
    }
}

/// What runs on a machine, as the screens of it name it.
pub fn part_name(kind: &Kind) -> Option<String> {
    match kind {
        Kind::Hub => Some(i18n::text("setup-relay").into_owned()),
        Kind::Daemon(_) => Some(DAEMON.into()),
        Kind::Senju(_) => Some(SENJU.into()),
        Kind::App => None,
    }
}

pub const DAEMON: &str = "Daemon";
pub const SENJU: &str = "Senju";
/// This app, as the screen of the machines names it.
pub const APP: &str = "Gasho App";

/// `targets` a line to each machine of `rows`, in their order, then this app.
pub fn lines(targets: &[Target], rows: &[Machine]) -> Vec<Line> {
    let mut lines: Vec<Line> = vec![];
    for row in rows {
        let kinds: Vec<Kind> = (targets.iter().filter(|t| row.is_of(&t.kind)).map(|t| t.kind.clone())).collect();
        if !kinds.is_empty() {
            lines.push(Line {
                name: row.name.clone(),
                os: Some(row.os.clone()),
                kinds,
            });
        }
    }
    // One whose registration went meanwhile.
    for target in targets {
        if target.kind != Kind::App && !rows.iter().any(|row| row.is_of(&target.kind)) {
            lines.push(Line {
                name: target.name.clone(),
                os: Some(Os::Unknown),
                kinds: vec![target.kind.clone()],
            });
        }
    }
    if targets.iter().any(|t| t.kind == Kind::App) {
        lines.push(Line {
            name: APP.into(),
            os: None,
            kinds: vec![Kind::App],
        });
    }
    lines
}

/// 「Gasho App とマシン 3 台を更新できます」.
pub fn can_update(lines: &[Line]) -> Option<String> {
    let app = lines.iter().any(|line| line.os.is_none());
    let count = lines.iter().filter(|line| line.os.is_some()).count();
    Some(match (app, count) {
        (false, 0) => return None,
        (true, 0) => i18n::text("machines-can-update-app").into_owned(),
        (true, _) => i18n::text_with("machines-can-update-both", [("count", count.into())]),
        (false, _) => i18n::text_with("machines-can-update", [("count", count.into())]),
    })
}
