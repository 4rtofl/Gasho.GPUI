// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The hardware monitor (4rtofl/Gasho.Epic#2234), Gasho Canary's: what gasho-daemon reads of its machine while a screen
//! watches it ([`ClientToHub::MonitorWatch`]), every two seconds. What it could not read is left out, and so is what the
//! screen does not show (the swap, each network interface).
//!
//! [`ClientToHub::MonitorWatch`]: crate::messages::ClientToHub::MonitorWatch

use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer};
use serde_json::Value;

use crate::messages::readable_option;

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorSample {
    /// When it was read, in ms since the epoch by the machine's clock.
    pub at: f64,
    #[serde(default, deserialize_with = "readable_option")]
    pub cpu: Option<MonitorCpu>,
    #[serde(default, deserialize_with = "readable_option")]
    pub memory: Option<MonitorMemory>,
    /// None where they cannot be looked for, and empty where the machine has none.
    #[serde(default, deserialize_with = "readable_items")]
    pub gpus: Option<Vec<MonitorGpu>>,
    #[serde(default, deserialize_with = "readable_items")]
    pub disks: Option<Vec<MonitorDisk>>,
    #[serde(default, deserialize_with = "readable_option")]
    pub disk_io: Option<MonitorDiskIo>,
    #[serde(default, deserialize_with = "readable_option")]
    pub net: Option<MonitorNet>,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorCpu {
    /// The share of all its cores in use, 0 to 100.
    pub usage: f64,
    /// Each core's.
    #[serde(default, deserialize_with = "readable_option")]
    pub cores: Option<Vec<f64>>,
    /// The load over the last minute. None on Windows.
    #[serde(default, deserialize_with = "readable_option")]
    pub load1: Option<f64>,
}

/// In bytes.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorMemory {
    pub total: f64,
    pub used: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorGpu {
    /// The same in every sample: its PCI address, or `apple`.
    pub id: String,
    #[serde(default, deserialize_with = "readable_option")]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "readable_option")]
    pub vendor: Option<GpuVendor>,
    /// The share of it in use, 0 to 100.
    #[serde(default, deserialize_with = "readable_option")]
    pub usage: Option<f64>,
    /// In bytes.
    #[serde(default, deserialize_with = "readable_option")]
    pub memory_used: Option<f64>,
    #[serde(default, deserialize_with = "readable_option")]
    pub memory_total: Option<f64>,
    #[serde(default, deserialize_with = "readable_option")]
    pub clock_mhz: Option<f64>,
    #[serde(default, deserialize_with = "readable_option")]
    pub clock_max_mhz: Option<f64>,
    /// Why there is no `usage`.
    #[serde(default, deserialize_with = "readable_option")]
    pub unreadable: Option<GpuUnreadable>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GpuVendor {
    Nvidia,
    Amd,
    Intel,
    Apple,
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GpuUnreadable {
    /// The tool of its driver that tells it (`nvidia-smi`) is not there, or fails.
    Driver,
    /// Only an administrator may read it.
    Permission,
    /// Nothing tells it, or for a reason this app does not know.
    #[serde(other)]
    Unsupported,
}

/// A file system, in bytes.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorDisk {
    pub mount: String,
    pub total: f64,
    pub used: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorDiskIo {
    pub read_bytes_per_sec: f64,
    pub write_bytes_per_sec: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorNet {
    pub rx_bytes_per_sec: f64,
    pub tx_bytes_per_sec: f64,
}

/// A list of which the items this app can read are kept. None where it is absent, and where none of its items can be
/// read: it is told from an empty one.
fn readable_items<'de, D, T>(deserializer: D) -> Result<Option<Vec<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned,
{
    let items: Option<Vec<Value>> = readable_option(deserializer)?;
    Ok(items.and_then(|items| {
        let empty = items.is_empty();
        let read: Vec<T> = (items.into_iter())
            .filter_map(|item| serde_json::from_value(item).ok())
            .collect();
        (empty || !read.is_empty()).then_some(read)
    }))
}
