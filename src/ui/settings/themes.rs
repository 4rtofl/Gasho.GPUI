// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「テーマ」 in 設定 › 表示 (the trial feature theme-setting, 4rtofl/Gasho.Epic#1255, Gasho Canary's alone): the themes
//! the app has ([`BuiltinTheme`]), each beside a small picture of it. The one picked is drawn with at once, and is kept on
//! this device: gasho-hub is told nothing. Until one is picked, the theme plugin enabled on gasho-hub is followed.

use gasho_gpui::config::Config;
use gasho_gpui::plugin::{PluginEntry, PluginInfo, Tone};
use gpui::{Context, Div, div};

use super::super::Root;
use super::super::theme::builtin::BuiltinTheme;
use super::Page;

#[cfg(all(test, target_os = "linux"))]
mod tests;

/// The theme picked on this device, as the settings kept it.
pub(in crate::ui) fn picked(_: Option<&Config>) -> Option<BuiltinTheme> {
    None
}

/// The theme drawn with: the one picked, or else the one whose plugin is enabled.
pub(in crate::ui) fn in_use(picked: Option<BuiltinTheme>, plugins: &[PluginInfo]) -> BuiltinTheme {
    picked.unwrap_or_else(|| BuiltinTheme::of_plugins(plugins))
}

/// The card, first in 「表示」.
pub(in crate::ui) fn card(_: &Page, _: &Context<Root>) -> Div {
    div()
}

/// Whether `entry`, installed or not, is a theme plugin.
pub(in crate::ui) fn is_theme(entry: &PluginEntry) -> bool {
    entry.info.is_some_and(|info| info.manifest.theme.is_some()) || entry.genre.as_deref() == Some("theme")
}

/// `status`, what a theme plugin's card says of it, with where themes are picked.
pub(in crate::ui) fn plugin_status(status: Vec<(String, Tone)>) -> Vec<(String, Tone)> {
    status
}
