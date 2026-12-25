// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2016 Ike Kurghinyan
// SPDX-FileCopyrightText: Konstantin Pschera <me@kons.ch> (kons.ch)
//
// SPDX-License-Identifier: MPL-2.0 AND MIT

//! ayu Dark's colors, as the `theme` of the plugin ayu-dark 1.0.4 (4rtofl/Gasho.Plugins) sets them: taken from
//! `ayu-dark.json` of ayu-theme/vscode-ayu, which makes them from ayu-theme/ayu-colors. The plugin's README tells which
//! are not ayu's. Those of the variables this app does not draw with are left out.

pub(super) const VALUES: &[(&str, &str)] = &[
    ("background", "#10141c"),
    ("foreground", "#fcf8ecbd"),
    ("card", "#141821"),
    ("surface", "#0d1017"),
    ("surface-raised", "#141821"),
    ("surface-hover", "#47526640"),
    ("primary", "#e6b450"),
    ("primary-foreground", "#10141c"),
    ("muted-foreground", "#c4d6fe6b"),
    ("destructive", "#d95757"),
    ("border", "#1b1f29"),
    ("input", "#c4d6fe6b"),
    ("ring", "#e6b450"),
    ("neutral-50", "oklch(0.985 0.007 250)"),
    ("neutral-100", "oklch(0.97 0.014 250)"),
    ("neutral-200", "oklch(0.922 0.025 250)"),
    ("neutral-300", "oklch(0.87 0.025 250)"),
    ("neutral-400", "oklch(0.708 0.025 250)"),
    ("neutral-500", "oklch(0.556 0.025 250)"),
    ("neutral-600", "oklch(0.439 0.025 250)"),
    ("neutral-700", "oklch(0.371 0.025 250)"),
    ("neutral-800", "#1b1f29"),
    ("neutral-900", "#141821"),
    ("neutral-950", "#0d1017"),
];
