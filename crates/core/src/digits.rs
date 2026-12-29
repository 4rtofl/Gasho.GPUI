// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The digits of a number as the screens write them. It uses nothing else of the app, as what draws the texts
//! ([`crate::i18n`]) and what makes the state shown both use it.

/// `n` with a comma every three digits (`toLocaleString`): 1847 → "1,847".
pub fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}
