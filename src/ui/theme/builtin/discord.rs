// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Discord's colors (4rtofl/Gasho.Epic#2023): a palette based on Discord's standard dark theme (Ash / Dark), with
//! cool-toned dark grays and Blurple accents. `muted-foreground`, `destructive` and `code-*` are tuned so text keeps
//! at least 4.5:1 WCAG contrast on every card, surface and code ground.

pub(super) const VALUES: &[(&str, &str)] = &[
    ("background", "#313338"),
    ("foreground", "#dbdee1"),
    ("card", "#383a40"),
    ("surface", "#2b2d31"),
    ("surface-raised", "#383a40"),
    ("surface-hover", "#404249"),
    ("primary", "#5865f2"),
    ("primary-foreground", "#ffffff"),
    ("muted-foreground", "#a3aab3"),
    ("destructive", "#ff7a7e"),
    ("border", "#ffffff24"),
    ("border-hover", "#ffffff3d"),
    ("input", "#ffffff2e"),
    ("ring", "#5865f2"),
    ("neutral-50", "#f8f9fa"),
    ("neutral-100", "#f2f3f5"),
    ("neutral-200", "#e3e5e8"),
    ("neutral-300", "#dbdee1"),
    ("neutral-400", "#b5bac1"),
    ("neutral-500", "#989fa8"),
    ("neutral-600", "#6d6f78"),
    ("neutral-700", "#4e5058"),
    ("neutral-800", "#3f4147"),
    ("neutral-900", "#2b2d31"),
    ("neutral-950", "#1e1f22"),
    ("code-comment", "#a6aeb8"),
    ("code-string", "#7ce6b8"),
    ("code-keyword", "#c9b6ff"),
    ("code-constant", "#ffd66b"),
    ("code-function", "#91c9ff"),
    ("code-type", "#7ee6f2"),
    ("code-tag", "#ffa3a8"),
    ("code-deleted", "#ffa3a8"),
    ("code-inserted", "#7ce6b8"),
];
