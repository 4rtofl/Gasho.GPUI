//! What the command palette (Ctrl+K / ⌘K) finds: every word typed must be in an item's label, its second line or its
//! group, as gasho-web's `command-palette.tsx` matches them.

/// A row of the palette, as it is searched.
#[derive(Debug, Clone, PartialEq)]
pub struct PaletteItem {
    /// The heading it is under. The groups show in the order of their first rows.
    pub group: String,
    pub label: String,
    pub description: String,
}

/// `text` as it is compared: in lower case, full-width letters, digits and spaces (typed with a Japanese input method
/// left on) as their ASCII ones.
pub fn fold(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '\u{3000}' => ' ',
            '\u{ff01}'..='\u{ff5e}' => char::from_u32(c as u32 - 0xfee0).unwrap_or(c),
            _ => c,
        })
        .flat_map(char::to_lowercase)
        .collect()
}

/// Whether every word of `query` is in the item.
pub fn matches(item: &PaletteItem, query: &str) -> bool {
    let query = fold(query);
    let text = fold(&format!("{} {} {}", item.label, item.description, item.group));
    query.split_whitespace().all(|word| text.contains(word))
}

/// The indexes of the items `query` finds, in the order they show: the rows of a group together, the groups in the
/// order of their first rows.
pub fn shown(items: &[PaletteItem], query: &str) -> Vec<usize> {
    let found: Vec<usize> = (0..items.len()).filter(|&i| matches(&items[i], query)).collect();
    let mut groups: Vec<&str> = Vec::new();
    for &i in &found {
        if !groups.contains(&items[i].group.as_str()) {
            groups.push(&items[i].group);
        }
    }
    groups
        .iter()
        .flat_map(|g| found.iter().copied().filter(move |&i| items[i].group == *g))
        .collect()
}

/// The row `step` rows from `active` among `len`, going round at the ends.
pub fn step(active: usize, len: usize, step: isize) -> usize {
    if len == 0 {
        return 0;
    }
    (active as isize + step).rem_euclid(len as isize) as usize
}
