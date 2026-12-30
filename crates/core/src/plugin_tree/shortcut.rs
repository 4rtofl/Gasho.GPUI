// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The keys that press buttons (WIT `parts-2.shortcut`), which a plugin names as a browser does (`KeyboardEvent.key`).

/// The name of the key gpui calls `key`, with what it types where it types one letter.
pub fn key_name(key: &str, types: Option<&str>) -> String {
    let one = |text: &&str| text.chars().count() == 1;
    let named = match key {
        "space" => " ",
        "enter" => "Enter",
        "escape" => "Escape",
        "tab" => "Tab",
        "backspace" => "Backspace",
        "delete" => "Delete",
        "insert" => "Insert",
        "up" => "ArrowUp",
        "down" => "ArrowDown",
        "left" => "ArrowLeft",
        "right" => "ArrowRight",
        "home" => "Home",
        "end" => "End",
        "pageup" => "PageUp",
        "pagedown" => "PageDown",
        key if one(&key) => types.filter(one).unwrap_or(key),
        // The function keys.
        key => return key.to_uppercase(),
    };
    named.to_owned()
}

/// Whether these name the same key: of a letter, in either case.
pub fn same_key(a: &str, b: &str) -> bool {
    let letter = |key: &str| key.chars().count() == 1;
    a == b || letter(a) && letter(b) && a.to_lowercase() == b.to_lowercase()
}
