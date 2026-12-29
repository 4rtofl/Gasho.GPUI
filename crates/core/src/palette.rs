// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the command palette (Ctrl+K / ⌘K) finds: every word typed must be in an item's label, its second line or its
//! group, as gasho-web's `command-palette.tsx` matches them.

use icu_normalizer::ComposingNormalizerBorrowed;

/// A row of the palette, as it is searched.
#[derive(Debug, Clone, PartialEq)]
pub struct PaletteItem {
    /// The heading it is under. The groups show in the order of their first rows.
    pub group: String,
    pub label: String,
    pub description: String,
}

/// `text` as it is compared: in lower case, and in NFKC, where full-width letters, digits and spaces (typed with a
/// Japanese input method left on) are their ASCII ones, half-width kana are the full-width ones, ① is 1, and a kana and
/// its mark apart are the one letter (gasho-web's `normalize("NFKC").toLowerCase()`).
pub fn fold(text: &str) -> String {
    let mut folded = String::with_capacity(text.len());
    fold_into(text, &mut folded);
    folded
}

fn fold_into(text: &str, folded: &mut String) {
    if text.is_ascii() {
        let start = folded.len();
        folded.push_str(text);
        folded[start..].make_ascii_lowercase();
        return;
    }
    let text = ComposingNormalizerBorrowed::new_nfkc().normalize(text);
    folded.extend(text.chars().flat_map(char::to_lowercase));
}

/// The text and group of each command, folded once for all the searches while the commands stay the same.
pub struct PaletteIndex {
    rows: Vec<(usize, String)>,
    groups: usize,
}

impl PaletteIndex {
    pub fn new<'a>(items: impl IntoIterator<Item = &'a PaletteItem>) -> Self {
        let mut groups = std::collections::HashMap::new();
        let rows = items
            .into_iter()
            .map(|item| {
                let next = groups.len();
                let group = *groups.entry(item.group.as_str()).or_insert(next);
                (group, search_text(item))
            })
            .collect();
        Self {
            rows,
            groups: groups.len(),
        }
    }

    /// Matching rows together by group, in the order of each group's first match.
    pub fn shown(&self, query: &str) -> Vec<usize> {
        let query = fold(query);
        let words: Vec<_> = query.split_whitespace().collect();
        let mut order = Vec::new();
        let mut groups = vec![Vec::new(); self.groups];
        for (i, (group, text)) in self.rows.iter().enumerate() {
            if words.iter().all(|word| text.contains(word)) {
                if groups[*group].is_empty() {
                    order.push(*group);
                }
                groups[*group].push(i);
            }
        }
        let mut order = order.into_iter();
        let Some(first) = order.next() else { return Vec::new() };
        let mut rows = std::mem::take(&mut groups[first]);
        for i in order {
            rows.append(&mut groups[i]);
        }
        rows
    }
}

fn search_text(item: &PaletteItem) -> String {
    let mut text = String::with_capacity(item.label.len() + item.description.len() + item.group.len() + 2);
    fold_into(&item.label, &mut text);
    text.push(' ');
    fold_into(&item.description, &mut text);
    text.push(' ');
    fold_into(&item.group, &mut text);
    text
}

/// Whether every word of `query` is in the item.
pub fn matches(item: &PaletteItem, query: &str) -> bool {
    let text = search_text(item);
    fold(query).split_whitespace().all(|word| text.contains(word))
}

/// The indexes of the items `query` finds, in the order they show.
pub fn shown(items: &[PaletteItem], query: &str) -> Vec<usize> {
    PaletteIndex::new(items).shown(query)
}

/// The row `step` rows from `active` among `len`, going round at the ends.
pub fn step(active: usize, len: usize, step: isize) -> usize {
    if len == 0 {
        return 0;
    }
    (active as isize + step).rem_euclid(len as isize) as usize
}
