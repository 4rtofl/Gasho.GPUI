// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the keys do the other way round where the screens are read from right to left (4rtofl/Gasho.Epic#1310). Not the
//! cursor of a field, which goes by the text it is in, nor the terminal.

use gasho_gpui::i18n;

/// The key that does on screens read from left to right what `key` does on these: → for ←, and ← for →, where they are
/// read from right to left.
pub(super) fn along(key: &str) -> &str {
    match key {
        "left" if i18n::reads_right_to_left() => "right",
        "right" if i18n::reads_right_to_left() => "left",
        _ => key,
    }
}

/// Where `key`, ← or →, goes among what is side by side: -1 to the one before, 1 to the next.
pub(super) fn step(key: &str) -> isize {
    if along(key) == "left" { -1 } else { 1 }
}
