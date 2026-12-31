// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use std::collections::BTreeMap;

use gasho_gpui::plugin::{PluginInfo, enabled_themes};

/// The values of the theme to use of `plugins`, by name, as gasho-web's `enabledThemes(plugins)[0]`
/// ([`enabled_themes`]). Empty when none is: Gasho's own colors. Only the values that are text are kept, as only they
/// are a CSS value.
pub(in crate::ui) fn of_plugins(plugins: &[PluginInfo]) -> BTreeMap<String, String> {
    enabled_themes(plugins)
        .first()
        .and_then(|p| p.manifest.theme.as_ref()?.as_object())
        .map(|theme| {
            theme
                .iter()
                .filter_map(|(name, value)| Some((name.clone(), value.as_str()?.to_owned())))
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use gpui::rgba;
    use serde_json::Value;

    use super::super::*;
    use super::*;

    fn info(id: &str, enabled: bool, theme: Option<Value>) -> PluginInfo {
        serde_json::from_value(serde_json::json!({
            "id": id,
            "enabled": enabled,
            "hash": "h",
            "manifest": { "id": id, "name": id, "version": "1.0.0", "api": "1.6", "theme": theme },
        }))
        .unwrap()
    }

    /// GashoPlugins' ayu-dark 1.0.3, as its manifest sets its colors.
    fn ayu() -> PluginInfo {
        info(
            "ayu-dark",
            true,
            Some(serde_json::json!({
                "background": "#10141c",
                "foreground": "#fcf8ecbd",
                "muted-foreground": "#c4d6fe6b",
                "border": "#1b1f29",
                "surface-hover": "#47526640",
                "neutral-500": "oklch(0.556 0.025 250)",
                "neutral-800": "#1b1f29",
            })),
        )
    }

    #[test]
    fn ayu_dark_colors_the_screen_and_disabling_it_gives_gasho_s_own_back() {
        assert!(!set(&of_plugins(&[])));
        assert_eq!(BACKGROUND(), rgb(0x0a0a0a));

        assert!(set(&of_plugins(&[ayu()])));
        assert_eq!(BACKGROUND(), rgb(0x10141c));
        assert_eq!(FOREGROUND(), rgba(0xfcf8ecbd));
        assert_eq!(MUTED_FG(), rgba(0xc4d6fe6b));
        assert_eq!(border(), rgb(0x1b1f29));
        assert_eq!(SIDEBAR_BORDER(), rgb(0x1b1f29));
        assert_eq!(SURFACE_HOVER(), rgba(0x47526640));
        assert_eq!(SUBTLE_FG(), NEUTRAL_500());
        assert_ne!(SUBTLE_FG(), rgb(0x737373));
        // What it leaves out stays Gasho's own.
        assert_eq!(CARD(), rgb(0x171717));
        assert_eq!(input_border(), rgba(0xffffff26));
        // The same theme again changes nothing.
        assert!(!set(&of_plugins(&[ayu()])));

        let mut disabled = ayu();
        disabled.enabled = false;
        assert!(set(&of_plugins(&[disabled])));
        assert_eq!(BACKGROUND(), rgb(0x0a0a0a));
        assert_eq!(FOREGROUND(), rgb(0xfafafa));
        assert_eq!(border(), rgba(0xffffff1a));
    }

    #[test]
    fn of_two_themes_enabled_the_first_by_id_is_used() {
        let other = info("aaa-light", true, Some(serde_json::json!({ "background": "#ffffff" })));
        assert_eq!(of_plugins(&[ayu(), other.clone()])["background"], "#ffffff");
        assert_eq!(of_plugins(&[other, ayu()])["background"], "#ffffff");

        let off = info("aaa-light", false, Some(serde_json::json!({ "background": "#ffffff" })));
        assert_eq!(of_plugins(&[off, ayu()])["background"], "#10141c");
    }

    #[test]
    fn a_plugin_without_a_theme_or_a_version_in_use_is_not_one() {
        let plain = info("aaa", true, None);
        assert_eq!(of_plugins(&[plain, ayu()])["background"], "#10141c");

        let mut unusable = info("aaa", true, Some(serde_json::json!({ "background": "#ffffff" })));
        unusable.hash = None;
        assert_eq!(of_plugins(&[unusable, ayu()])["background"], "#10141c");

        // An empty theme is one: it leaves every color Gasho's own.
        let empty = info("aaa", true, Some(serde_json::json!({})));
        assert!(of_plugins(&[empty, ayu()]).is_empty());
    }
}
