// SPDX-FileCopyrightText: 2026 4rtofl
// SPDX-FileCopyrightText: David Heinemeier Hansson
// SPDX-FileCopyrightText: 2018-present Enkia
//
// SPDX-License-Identifier: MPL-2.0 AND MIT

//! Tokyo Night's colors (4rtofl/Gasho.Epic#2022): taken from `themes/tokyo-night/colors.toml` of omacom/omarchy, and
//! its code colors from the same palette and `tokyo-night-color-theme.json` of enkia/tokyo-night-vscode-theme
//! (`enkia.tokyo-night`, named by Omarchy's `themes/tokyo-night/vscode.json`). `muted-foreground` and `code-comment`
//! are lightened from `dark_foreground` (`#565f89`) to reach 4.5:1 contrast on the grounds.

pub(super) const VALUES: &[(&str, &str)] = &[
    ("background", "#1a1b26"),
    ("foreground", "#a9b1d6"),
    ("card", "#24283b"),
    ("surface", "#13141c"),
    ("surface-raised", "#24283b"),
    ("surface-hover", "#292e42"),
    ("selected-foreground", "#7aa2f7"),
    ("selected-background", "#292e42"),
    ("row-hover", "#1f2335"),
    ("input-focus", "#7aa2f7"),
    ("primary", "#7aa2f7"),
    ("primary-foreground", "#1a1b26"),
    ("muted-foreground", "#8b95c2"),
    ("destructive", "#f7768e"),
    ("border", "#414868"),
    ("border-hover", "#565f89"),
    ("input", "#414868"),
    ("ring", "#7aa2f7"),
    ("neutral-50", "oklch(0.985 0.010 265)"),
    ("neutral-100", "oklch(0.965 0.016 265)"),
    ("neutral-200", "oklch(0.910 0.028 265)"),
    ("neutral-300", "#c0caf5"),
    ("neutral-400", "#8b95c2"),
    ("neutral-500", "oklch(0.655 0.045 265)"),
    ("neutral-600", "#565f89"),
    ("neutral-700", "#414868"),
    ("neutral-800", "#292e42"),
    ("neutral-900", "#24283b"),
    ("neutral-950", "#13141c"),
    ("code-comment", "#8b95c2"),
    ("code-string", "#9ece6a"),
    ("code-keyword", "#bb9af7"),
    ("code-constant", "#ff9e64"),
    ("code-function", "#7aa2f7"),
    ("code-type", "#0db9d7"),
    ("code-tag", "#f7768e"),
    ("code-deleted", "#f7768e"),
    ("code-inserted", "#9ece6a"),
];
