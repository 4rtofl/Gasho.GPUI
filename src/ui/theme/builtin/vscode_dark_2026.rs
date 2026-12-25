// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: 2015 - present Microsoft Corporation
//
// SPDX-License-Identifier: MPL-2.0 AND MIT

//! VS Code Dark 2026's colors, as the `theme` of the plugin vscode-dark-2026 1.0.4 (4rtofl/Gasho.Plugins) sets them:
//! taken from `2026-dark.json` of microsoft/vscode. The plugin's README tells which are not VS Code's. Those of the
//! variables this app does not draw with are left out. Those of a code, which the plugin does not have, are from the
//! `tokenColors` of the same file.

pub(super) const VALUES: &[(&str, &str)] = &[
    ("background", "#121314"),
    ("foreground", "#BBBEBF"),
    ("card", "#202122"),
    ("surface", "#191A1B"),
    ("surface-raised", "#202122"),
    ("surface-hover", "#FFFFFF14"),
    ("primary", "#297AA0"),
    ("primary-foreground", "#FFFFFF"),
    ("muted-foreground", "#8C8C8C"),
    ("destructive", "#f48771"),
    ("border", "#2A2B2C"),
    ("input", "#333536"),
    ("ring", "#49C8FF"),
    ("neutral-400", "oklch(0.743 0 0)"),
    ("neutral-500", "oklch(0.587 0 0)"),
    ("neutral-600", "oklch(0.469 0 0)"),
    ("neutral-700", "oklch(0.402 0 0)"),
    ("neutral-800", "#2A2B2C"),
    ("neutral-900", "#202122"),
    ("neutral-950", "#191A1B"),
    ("code-comment", "#8b949e"),
    ("code-string", "#a5d6ff"),
    ("code-keyword", "#ff7b72"),
    ("code-constant", "#79c0ff"),
    ("code-function", "#d2a8ff"),
    ("code-type", "#ffa657"),
    ("code-tag", "#7ee787"),
    ("code-deleted", "#ffa198"),
    ("code-inserted", "#7ee787"),
];
