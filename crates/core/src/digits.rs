// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The digits of a number as the screens write them. It uses nothing else of the app, as what draws the texts
//! ([`crate::i18n`]) and what makes the state shown both use it.

/// `digits` in groups of three, with `mark` between them: 1847 → "1,847" with a comma. The mark is the language's, so
/// what is shown is written with [`crate::i18n::grouped`].
pub fn in_threes(digits: &str, mark: &str) -> String {
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 * mark.len());
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push_str(mark);
        }
        out.push(c);
    }
    out
}
