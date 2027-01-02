// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gpui::Keystroke;

use super::key_actions::{RemoveSession, StepWorktree, TogglePalette};
use super::key_bindings::{KeyBindings, Stage};
use super::palette;

fn is(key: &'static str, apple: bool, typing: bool, action: &dyn gpui::Action) -> bool {
    KeyBindings::default()
        .action(Stage::Window, &Keystroke::parse(key).unwrap(), apple, typing)
        .is_some_and(|told| told.partial_eq(action))
}

#[test]
fn remove_shortcut_requires_alt_and_the_platform_modifier() {
    for apple in [false, true] {
        for (key, matches) in [
            ("cmd-alt-w", apple),
            ("ctrl-alt-w", true),
            ("cmd-w", false),
            ("ctrl-w", false),
            ("cmd-alt-shift-w", false),
            ("ctrl-alt-shift-w", false),
            ("ctrl-cmd-alt-w", false),
            ("cmd-alt-q", false),
            ("ctrl-alt-q", false),
        ] {
            assert_eq!(is(key, apple, false, &RemoveSession), matches, "{key}, apple: {apple}");
        }
    }
}

// gasho-web's `shortcutOf`: on a Mac, ⌘ or Ctrl, but not Ctrl in a box that text is written in, where Ctrl with a
// letter moves the cursor; elsewhere Ctrl alone.
#[test]
fn a_mac_takes_ctrl_for_the_shortcuts_outside_a_box_text_is_written_in() {
    for (key, apple, typing, takes) in [
        ("cmd-k", true, false, true),
        ("cmd-k", true, true, true),
        ("ctrl-k", true, false, true),
        ("ctrl-k", true, true, false),
        ("ctrl-k", false, false, true),
        ("ctrl-k", false, true, true),
        ("cmd-k", false, false, false),
    ] {
        assert_eq!(
            is(key, apple, typing, &TogglePalette),
            takes,
            "{key}, apple: {apple}, typing: {typing}"
        );
    }
    assert!(is("ctrl-alt-up", true, false, &StepWorktree(-1)));
    assert!(!is("ctrl-alt-down", true, true, &StepWorktree(1)));
    assert!(is("cmd-alt-down", true, true, &StepWorktree(1)));
    assert!(is("ctrl-alt-w", true, false, &RemoveSession));
    assert!(!is("ctrl-alt-w", true, true, &RemoveSession));
}

// gasho-web's `shortcutKeys`: each key a chip of its own.
#[test]
fn a_shortcut_s_keys_are_the_platform_s() {
    let (remove, palette) = if cfg!(target_os = "macos") {
        (["⌥", "⌘", "W"].as_slice(), ["⌘", "K"].as_slice())
    } else {
        (["Ctrl", "Alt", "W"].as_slice(), ["Ctrl", "K"].as_slice())
    };
    assert_eq!(palette::shortcut_keys(true, "W"), remove);
    assert_eq!(palette::shortcut_keys(false, "K"), palette);
}
