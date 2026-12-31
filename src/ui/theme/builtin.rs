// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The themes picked from in 設定 › 表示 (the trial feature theme-setting, 4rtofl/Gasho.Epic#1255, Gasho Canary's alone):
//! Gasho's own colors, Light (4rtofl/Gasho.Epic#1256), those of the theme plugins ayu-dark and vscode-dark-2026 of
//! Gasho.Plugins (which need not be installed), Tokyo Night (4rtofl/Gasho.Epic#2022) and Discord
//! (4rtofl/Gasho.Epic#2023).

use std::collections::BTreeMap;

use gasho_gpui::i18n;
use gasho_gpui::plugin::{PluginInfo, enabled_themes};
use gpui::SharedString;

mod ayu_dark;
mod discord;
mod light;
mod tokyo_night;
mod vscode_dark_2026;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::ui) enum BuiltinTheme {
    Gasho,
    Light,
    AyuDark,
    VscodeDark2026,
    TokyoNight,
    Discord,
}

impl BuiltinTheme {
    /// In the order they are offered.
    pub(in crate::ui) const ALL: [Self; 6] = [
        Self::Gasho,
        Self::Light,
        Self::AyuDark,
        Self::VscodeDark2026,
        Self::TokyoNight,
        Self::Discord,
    ];

    /// What the settings keep it by ([`gasho_gpui::config::Config::picked_theme`]): the id of the plugin with its
    /// colors, where there is one.
    pub(in crate::ui) fn id(self) -> &'static str {
        match self {
            Self::Gasho => "gasho",
            Self::Light => "light",
            Self::AyuDark => "ayu-dark",
            Self::VscodeDark2026 => "vscode-dark-2026",
            Self::TokyoNight => "tokyo-night",
            Self::Discord => "discord",
        }
    }

    pub(in crate::ui) fn name(self) -> SharedString {
        match self {
            Self::Gasho => i18n::text("settings-theme-gasho").into(),
            Self::Light => i18n::text("settings-theme-light").into(),
            Self::AyuDark => "ayu Dark".into(),
            Self::VscodeDark2026 => "VS Code Dark 2026".into(),
            Self::TokyoNight => "Tokyo Night".into(),
            Self::Discord => "Discord".into(),
        }
    }

    /// None for one this version does not have, as a later one may have kept.
    pub(in crate::ui) fn of_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|theme| theme.id() == id)
    }

    /// The one whose plugin is enabled among `plugins`, or Gasho's own.
    pub(in crate::ui) fn of_plugins(plugins: &[PluginInfo]) -> Self {
        enabled_themes(plugins)
            .into_iter()
            .find_map(|plugin| Self::of_id(&plugin.id))
            .unwrap_or(Self::Gasho)
    }

    /// Its colors by the variables' names, for [`super::set`]: none for Gasho's own.
    pub(in crate::ui) fn values(self) -> BTreeMap<String, String> {
        let values: &[(&str, &str)] = match self {
            Self::Gasho => &[],
            Self::Light => light::VALUES,
            Self::AyuDark => ayu_dark::VALUES,
            Self::VscodeDark2026 => vscode_dark_2026::VALUES,
            Self::TokyoNight => tokyo_night::VALUES,
            Self::Discord => discord::VALUES,
        };
        values
            .iter()
            .map(|&(name, value)| (name.to_owned(), value.to_owned()))
            .collect()
    }
}
