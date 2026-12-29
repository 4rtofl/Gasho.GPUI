// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Light's colors (4rtofl/Gasho.Epic#1256): `:root` of gasho-web's `apps/web/src/index.css`, and the steps of Tailwind's
//! gray the other way round, neutral-50 as neutral-950 and so on. The screens draw with the steps as they are named in
//! the dark, where the higher is the nearer the ground, as the lower is here.

pub(super) const VALUES: &[(&str, &str)] = &[
    // As CSS says that a page is a light one: the colors that are not a theme's go by it ([`super::super::Shade`]).
    ("color-scheme", "light"),
    ("background", "oklch(1 0 0)"),
    ("foreground", "oklch(0.145 0 0)"),
    ("card", "oklch(1 0 0)"),
    ("surface", "oklch(0.985 0 0)"),
    ("surface-raised", "oklch(1 0 0)"),
    ("surface-hover", "oklch(0.96 0 0)"),
    ("primary", "oklch(0.205 0 0)"),
    ("primary-foreground", "oklch(0.985 0 0)"),
    ("muted-foreground", "oklch(0.556 0 0)"),
    ("destructive", "oklch(0.577 0.245 27.325)"),
    ("border", "oklch(0.922 0 0)"),
    ("border-hover", "oklch(0.85 0 0)"),
    ("input", "oklch(0.922 0 0)"),
    ("ring", "oklch(0.708 0 0)"),
    ("neutral-50", "oklch(0.145 0 0)"),
    ("neutral-100", "oklch(0.205 0 0)"),
    ("neutral-200", "oklch(0.269 0 0)"),
    ("neutral-300", "oklch(0.371 0 0)"),
    ("neutral-400", "oklch(0.439 0 0)"),
    ("neutral-500", "oklch(0.556 0 0)"),
    ("neutral-600", "oklch(0.708 0 0)"),
    ("neutral-700", "oklch(0.87 0 0)"),
    // `--sidebar-border`.
    ("neutral-800", "oklch(0.922 0 0)"),
    ("neutral-900", "oklch(0.97 0 0)"),
    // `--sidebar`.
    ("neutral-950", "oklch(0.985 0 0)"),
    // Of a code, which gasho-web has no colors for: a gray, and of the colors of the dark the shades Light has in their
    // place.
    ("code-comment", "#5c5c5c"),
    ("code-string", "#006045"),
    ("code-keyword", "#7008e7"),
    ("code-constant", "#973c00"),
    ("code-function", "#1447e6"),
    ("code-type", "#005f78"),
    ("code-tag", "#c10007"),
    ("code-deleted", "#c10007"),
    ("code-inserted", "#006045"),
];
