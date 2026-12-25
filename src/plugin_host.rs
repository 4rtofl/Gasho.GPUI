// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What came to this app with plugin API 2.2 (4rtofl/Gasho.Epic#1677) and needs no window: what it tells the plugins of
//! itself ([`Now`]), what they keep on this device ([`keep`]), and the pictures the host gave a tree ([`asset_of`]).

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use crate::plugin::{PluginDaemonState, PluginInfo};
use crate::state::MachineInfo;

/// The most the names and the texts a plugin keeps take together, in bytes of UTF-8.
pub const MOST_KEPT: usize = 16 * 1024;

/// What a plugin keeps on this device (`keep`), by name.
pub type Kept = BTreeMap<String, String>;

/// Whether a gasho-hub that says it relays the plugin API 2 `api` (`ServerInfo.wasmApi`) knows what came with 2.`minor`:
/// "2.10" is after "2.2". One before 2.2 says none.
pub fn relays(api: Option<&str>, minor: u32) -> bool {
    let number = |digits: &str| -> Option<u32> {
        (digits.bytes().all(|b| b.is_ascii_digit()))
            .then(|| digits.parse().ok())
            .flatten()
    };
    let said = api.and_then(|api| api.split_once('.'));
    said.and_then(|(major, minor)| Some((number(major)?, number(minor)?)))
        .is_some_and(|said| said >= (2, minor))
}

/// What a plugin is told of this app with each render, by a gasho-hub that [`relays`] 2.2.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Now {
    /// How many minutes the person's clock is ahead of UTC.
    pub utc_offset: i64,
    /// Whether the person can see the app.
    pub visible: bool,
    pub kept: Kept,
}

impl Now {
    /// Puts it in `app`, protocol's `PluginAppInfo`: what is as usual is left out.
    pub fn tell(&self, app: &mut Value) {
        app["utcOffset"] = self.utc_offset.into();
        if !self.visible {
            app["visible"] = false.into();
        }
        if !self.kept.is_empty() {
            app["kept"] = json!(self.kept);
        }
    }
}

/// Why a component that ran on a working server is away, and is to be there again.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Away {
    /// The working server is.
    #[default]
    Offline,
    /// The working server is there, and starts it.
    Starting,
    /// The gasho-daemon there is too old for it.
    Old,
}

/// Where the daemon parts were last seen to run as components, by plugin and working server. While a working server is
/// away, and until its gasho-daemon has started its plugins again, gasho-hub does not say: it is then as it was before, so
/// that the views stay on the screen (gasho-web's `runsComponent`).
#[derive(Debug, Default)]
pub struct Ran(BTreeSet<(String, String)>);

impl Ran {
    /// The plugins stand as `plugins` say.
    pub fn told(&mut self, plugins: &[PluginInfo]) {
        let before = std::mem::take(&mut self.0);
        for info in plugins {
            for (machine, daemon) in &info.daemon {
                let of = (info.id.clone(), machine.clone());
                let ran = daemon.wasm
                    || match daemon.state {
                        // Of a plugin with no web part, nothing else than its component could run there.
                        PluginDaemonState::Offline => info.manifest.web.is_none() || before.contains(&of),
                        PluginDaemonState::Old | PluginDaemonState::Stopped => before.contains(&of),
                        _ => false,
                    };
                if ran {
                    self.0.insert(of);
                }
            }
        }
    }

    /// Whether `info`'s component on `machine`, which ran there, is away, and is to be there again.
    pub fn away(&self, info: &PluginInfo, machine: &MachineInfo) -> bool {
        self.why_away(info, machine).is_some()
    }

    /// Why it is, if it is.
    pub fn why_away(&self, info: &PluginInfo, machine: &MachineInfo) -> Option<Away> {
        if !self.0.contains(&(info.id.clone(), machine.id.clone())) {
            return None;
        }
        let state = info.daemon.get(&machine.id).map(|daemon| daemon.state);
        match state {
            _ if !machine.connected => Some(Away::Offline),
            Some(PluginDaemonState::Offline) => Some(Away::Offline),
            Some(PluginDaemonState::Stopped) => Some(Away::Starting),
            // Of a gasho-daemon that has not told of its plugins yet, as it has just connected, gasho-hub says so too.
            Some(PluginDaemonState::Old) if machine.plugin_api.is_none() => Some(Away::Starting),
            Some(PluginDaemonState::Old) => Some(Away::Old),
            _ => None,
        }
    }
}

/// Keeps `value` under `name` for `plugin` in `all`, or forgets it without one: whether anything changed. One that goes
/// past [`MOST_KEPT`] is not kept.
pub fn keep(all: &mut BTreeMap<String, Kept>, plugin: &str, name: &str, value: Option<&str>) -> bool {
    let Some(value) = value else {
        let Some(kept) = all.get_mut(plugin) else {
            return false;
        };
        let forgot = kept.remove(name).is_some();
        if kept.is_empty() {
            all.remove(plugin);
        }
        return forgot;
    };
    let kept = all.get(plugin);
    if kept.and_then(|kept| kept.get(name)).is_some_and(|now| now == value) {
        return false;
    }
    let rest: usize = (kept.into_iter().flatten())
        .filter(|(other, _)| *other != name)
        .map(|(name, value)| name.len() + value.len())
        .sum();
    if rest + name.len() + value.len() > MOST_KEPT {
        return false;
    }
    (all.entry(plugin.to_owned()).or_default()).insert(name.to_owned(), value.to_owned());
    true
}

/// The working server and the SHA-256 of a picture the host gave (`gasho-asset:<working server>/<SHA-256>`), which
/// gasho-hub hands out to the screens of the tree's plugin alone ([`crate::hub::fetch_plugin_asset`]). None for any other
/// source.
pub fn asset_of(src: &str) -> Option<(&str, &str)> {
    let (machine, sha256) = src.strip_prefix("gasho-asset:")?.split_once('/')?;
    let named = (1..=200).contains(&machine.chars().count())
        && !machine.contains(char::is_whitespace)
        && !matches!(machine, "." | "..");
    let hashed = sha256.len() == 64 && sha256.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    (named && hashed).then_some((machine, sha256))
}
