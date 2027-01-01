// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The hardware monitor (the trial feature monitor, 4rtofl/Gasho.Epic#2234): what gasho-hub was told is watched, and the
//! values that came of each working server over the last five minutes, as the lines the screen draws.

use std::collections::VecDeque;

pub use gasho_gpui_protocol::monitor::{
    GpuUnreadable, GpuVendor, MonitorCpu, MonitorDisk, MonitorDiskIo, MonitorGpu, MonitorMemory, MonitorNet,
    MonitorSample,
};

use crate::i18n;
use crate::state::{ClientToHub, MachineMemory};
use crate::usage::memory_amount;

/// How long a line is, in ms.
const SHOWN: f64 = 5. * 60. * 1000.;
/// How many values of a working server are kept: one every two seconds over [`SHOWN`].
pub const MOST: usize = 150;
/// A line breaks where its next value is later than this, in ms.
const BROKEN: f64 = 5000.;

/// What a line is of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Series<'a> {
    /// In percent.
    Cpu,
    /// In percent.
    Memory,
    /// Of the GPU of this id, in percent.
    Gpu(&'a str),
    /// Of the disks, in bytes a second.
    Read,
    Written,
    /// Of the network, in bytes a second.
    Received,
    Sent,
}

/// A piece of a line, between two breaks: how far along the line each of its values is (0 to 1, at its end), and the
/// value.
pub type Piece = Vec<(f32, f64)>;

/// The values of a working server over the last five minutes, by its clock.
#[derive(Debug, Default)]
pub struct History {
    points: VecDeque<Point>,
    latest: Option<MonitorSample>,
}

/// What is kept of a value for the lines.
#[derive(Debug)]
struct Point {
    at: f64,
    cpu: Option<f64>,
    memory: Option<f64>,
    gpus: Vec<(String, f64)>,
    disk: Option<(f64, f64)>,
    net: Option<(f64, f64)>,
}

impl Point {
    fn of(sample: &MonitorSample) -> Self {
        Self {
            at: sample.at,
            cpu: sample.cpu.as_ref().map(|cpu| cpu.usage),
            memory: sample.memory.as_ref().map(|memory| share(memory.used, memory.total)),
            gpus: (sample.gpus.iter().flatten())
                .filter_map(|gpu| Some((gpu.id.clone(), gpu.usage?)))
                .collect(),
            disk: sample
                .disk_io
                .as_ref()
                .map(|io| (io.read_bytes_per_sec, io.write_bytes_per_sec)),
            net: sample
                .net
                .as_ref()
                .map(|net| (net.rx_bytes_per_sec, net.tx_bytes_per_sec)),
        }
    }

    fn value(&self, series: Series) -> Option<f64> {
        match series {
            Series::Cpu => self.cpu,
            Series::Memory => self.memory,
            Series::Gpu(id) => self.gpus.iter().find(|(of, _)| of == id).map(|(_, usage)| *usage),
            Series::Read => self.disk.map(|(read, _)| read),
            Series::Written => self.disk.map(|(_, written)| written),
            Series::Received => self.net.map(|(received, _)| received),
            Series::Sent => self.net.map(|(_, sent)| sent),
        }
    }
}

impl History {
    /// Takes the next value. One of the same time as the last is in its place, and one before it, the machine's clock
    /// being set back, starts anew.
    pub fn push(&mut self, sample: MonitorSample) {
        match self.points.back().map(|last| last.at.total_cmp(&sample.at)) {
            Some(std::cmp::Ordering::Equal) => {
                self.points.pop_back();
            }
            Some(std::cmp::Ordering::Greater) => self.points.clear(),
            _ => {}
        }
        self.points.push_back(Point::of(&sample));
        let old = |point: &Point| sample.at - point.at > SHOWN;
        while self.points.len() > MOST || self.points.front().is_some_and(old) {
            self.points.pop_front();
        }
        self.latest = Some(sample);
    }

    pub fn latest(&self) -> Option<&MonitorSample> {
        self.latest.as_ref()
    }

    /// The line of `series`, which ends with the last value that came, of whatever it is.
    pub fn line(&self, series: Series) -> Vec<Piece> {
        let Some(end) = self.points.back().map(|last| last.at) else {
            return Vec::new();
        };
        let mut pieces: Vec<Piece> = Vec::new();
        let mut before = None;
        for point in &self.points {
            let Some(value) = point.value(series) else {
                continue;
            };
            let along = (1. - (end - point.at) / SHOWN) as f32;
            match pieces.last_mut() {
                Some(piece) if before.is_some_and(|before| point.at - before <= BROKEN) => piece.push((along, value)),
                _ => pieces.push(vec![(along, value)]),
            }
            before = Some(point.at);
        }
        pieces
    }
}

/// From what to what the values of `line` go.
pub fn ends(line: &[Piece]) -> Option<(f64, f64)> {
    (line.iter().flatten().map(|&(_, value)| (value, value)))
        .reduce(|(low, high), (value, _)| (low.min(value), high.max(value)))
}

/// The working server gasho-hub was last told is watched (`monitor.watch`), on this connection.
#[derive(Debug, Default)]
pub struct Watch {
    told: Option<String>,
}

impl Watch {
    /// A new connection: gasho-hub takes none to be watched.
    pub fn forget(&mut self) {
        self.told = None;
    }

    pub fn watches(&self, machine: &str) -> bool {
        self.told.as_deref() == Some(machine)
    }

    /// Whether gasho-hub knows that `machine` is watched, or that none is.
    pub fn knows(&self, machine: Option<&str>) -> bool {
        self.told.as_deref() == machine
    }

    /// Has gasho-hub know that `machine` is watched, or none, by `send`, which says whether it sent it: kept only then,
    /// so that it is told again. Whether another is watched now.
    pub fn tell(&mut self, machine: Option<&str>, send: impl FnOnce(&ClientToHub) -> bool) -> bool {
        if self.knows(machine) {
            return false;
        }
        let machine = machine.map(str::to_owned);
        let sent = send(&ClientToHub::MonitorWatch {
            machine: machine.clone(),
        });
        if sent {
            self.told = machine;
        }
        sent
    }
}

/// How much `used` is of `total`, in percent.
fn share(used: f64, total: f64) -> f64 {
    if total > 0. {
        (used / total * 100.).clamp(0., 100.)
    } else {
        0.
    }
}

/// How much of it is in use, in percent: whole, as it is shown.
pub fn percent(used: f64, total: f64) -> u32 {
    whole(share(used, total))
}

/// A share as it is shown: whole, within 0-100.
pub fn whole(percent: f64) -> u32 {
    percent.round().clamp(0., 100.) as u32
}

/// "17.0 / 32.0 GB".
pub fn bytes_of(used: f64, total: f64) -> String {
    memory_amount(&MachineMemory { total, used })
}

/// As [`bytes_of`], and whole where the disk is large: "412 / 512 GB".
pub fn disk_amount(disk: &MonitorDisk) -> String {
    const GB: f64 = 1024. * 1024. * 1024.;
    if disk.total < 10. * GB {
        return bytes_of(disk.used, disk.total);
    }
    let amount = format!("{:.0} / {:.0}", disk.used / GB, disk.total / GB);
    i18n::bytes("number-gigabytes", &amount)
}

/// So many bytes, in the unit that keeps the number short: "820 B", "1.5 KB", "118 MB".
pub fn amount(bytes: f64) -> String {
    let units = [
        "number-bytes",
        "number-kilobytes",
        "number-megabytes",
        "number-gigabytes",
    ];
    let (mut number, mut unit) = (bytes.max(0.), 0);
    while number.round() >= 1024. && unit + 1 < units.len() {
        number /= 1024.;
        unit += 1;
    }
    let digits = usize::from(unit > 0 && number < 10.);
    i18n::bytes(units[unit], &format!("{number:.digits$}"))
}

/// What a GPU is called: its name, or who made it.
pub fn gpu_name(gpu: &MonitorGpu) -> String {
    if let Some(name) = gpu.name.as_deref().map(str::trim).filter(|name| !name.is_empty()) {
        return name.to_owned();
    }
    let maker = match gpu.vendor {
        Some(GpuVendor::Nvidia) => "NVIDIA ",
        Some(GpuVendor::Amd) => "AMD ",
        Some(GpuVendor::Intel) => "Intel ",
        Some(GpuVendor::Apple) => "Apple ",
        Some(GpuVendor::Other) | None => "",
    };
    format!("{maker}GPU")
}
