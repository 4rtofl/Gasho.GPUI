// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Which key is which action of the window ([`super::key_actions`]), as gpui's [`KeyBinding`]s in a [`Keymap`] of our
//! own.
//!
//! They are not given to gpui (`cx.bind_keys`), which acts on a bound key before any element hears of it. The window
//! looks its keys up here instead, where it has always taken them.

use gpui::{Action, App, Global, KeyBinding, KeyContext, Keymap, Keystroke};

use super::key_actions::{
    CopyPicked, PasteImages, RemoveSession, SaveFile, StepSorted, StepWorktree, TogglePalette, ToggleSidebar, Travel,
};
use super::trail::Way;
use super::{APPLE, reading, trial};

/// Where the window takes a key. Each has bindings of its own, which the others do not see: a key left by one goes on
/// to the next as any other key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stage {
    /// Before what has the focus, to copy what is picked.
    Copy,
    /// Before what has the focus, for the keys of tab-shortcuts (Gasho Canary's).
    #[cfg(feature = "canary")]
    Tabs,
    /// After what has the focus.
    Window,
}

impl Stage {
    /// What the bindings' contexts call it.
    fn name(self) -> &'static str {
        match self {
            Self::Copy => "Copy",
            #[cfg(feature = "canary")]
            Self::Tabs => "Tabs",
            Self::Window => "Window",
        }
    }
}

/// The bindings of the window. Each is of one keystroke.
pub(super) struct KeyBindings(Keymap);

impl Global for KeyBindings {}

/// `$key` with Ctrl in the context `$ctrl`, with ⌘ in `$cmd` and with both in `$both`; whether fn is held or not, which
/// macOS says it is with the arrows.
macro_rules! held {
    ($key:literal, $action:expr, $ctrl:literal, $cmd:literal, $both:literal) => {
        [
            KeyBinding::new(concat!("ctrl-", $key), $action, Some($ctrl)),
            KeyBinding::new(concat!("ctrl-fn-", $key), $action, Some($ctrl)),
            KeyBinding::new(concat!("cmd-", $key), $action, Some($cmd)),
            KeyBinding::new(concat!("cmd-fn-", $key), $action, Some($cmd)),
            KeyBinding::new(concat!("ctrl-cmd-", $key), $action, Some($both)),
            KeyBinding::new(concat!("ctrl-cmd-fn-", $key), $action, Some($both)),
        ]
    };
}

/// A shortcut of gasho-web's `shortcutOf`: with ⌘ on a Mac, and Ctrl too but not in a box that text is written in, where
/// Ctrl with a letter moves the cursor; with Ctrl elsewhere.
macro_rules! shortcut {
    ($key:literal, $action:expr) => {
        held!(
            $key,
            $action,
            "Window && (!apple || !typing)",
            "Window && apple",
            "Window"
        )
    };
}

impl Default for KeyBindings {
    fn default() -> Self {
        let mut keymap = Keymap::default();
        keymap.add_bindings(held!("c", CopyPicked, "Copy && !apple", "Copy && apple", "Copy"));
        keymap.add_bindings(shortcut!("b", ToggleSidebar));
        keymap.add_bindings(shortcut!("k", TogglePalette));
        keymap.add_bindings(shortcut!("s", SaveFile));
        keymap.add_bindings(shortcut!("v", PasteImages));
        // The worktree over or under the open one, without Shift as gasho-web's.
        keymap.add_bindings(shortcut!("alt-up", StepWorktree(-1)));
        keymap.add_bindings(shortcut!("alt-down", StepWorktree(1)));
        keymap.add_bindings([
            KeyBinding::new("ctrl-alt-w", RemoveSession, Some("Window && (!apple || !typing)")),
            KeyBinding::new("cmd-alt-w", RemoveSession, Some("Window && apple")),
            KeyBinding::new("alt-up", StepSorted(-1), Some("Window")),
            KeyBinding::new("alt-down", StepSorted(1), Some("Window")),
            // A browser's keys: Alt+←/→ (the other way round where the screens are read from right to left), or ⌘[ / ⌘]
            // on macOS, whose Option+←/→ move by words in a field.
            KeyBinding::new("cmd-[", Travel(Way::Back), Some("Window && apple")),
            KeyBinding::new("cmd-]", Travel(Way::Forward), Some("Window && apple")),
            KeyBinding::new("alt-left", Travel(Way::Back), Some("Window && !apple && !turned")),
            KeyBinding::new("alt-right", Travel(Way::Forward), Some("Window && !apple && !turned")),
            KeyBinding::new("alt-left", Travel(Way::Forward), Some("Window && !apple && turned")),
            KeyBinding::new("alt-right", Travel(Way::Back), Some("Window && !apple && turned")),
        ]);
        keymap.add_bindings(trial::key_bindings());
        Self(keymap)
    }
}

impl KeyBindings {
    pub(super) fn of(cx: &mut App) -> &Self {
        if !cx.has_global::<Self>() {
            cx.set_global(Self::default());
        }
        cx.global()
    }

    /// The action of `keystroke` at `stage`. `apple`: the keys are a Mac's. `typing`: a box that text is written in has
    /// the focus.
    pub(super) fn action(
        &self,
        stage: Stage,
        keystroke: &Keystroke,
        apple: bool,
        typing: bool,
    ) -> Option<Box<dyn Action>> {
        let mut context = KeyContext::default();
        context.add(stage.name());
        for (name, is) in [
            ("apple", apple),
            ("typing", typing),
            ("turned", reading::along("left") != "left"),
        ] {
            if is {
                context.add(name);
            }
        }
        // By the key alone: gpui would match the character it types as well, as Option or AltGr gives.
        let pressed = Keystroke {
            key_char: None,
            ..keystroke.clone()
        };
        let (bindings, _) = self.0.bindings_for_input(&[pressed], &[context]);
        bindings.first().map(|binding| binding.action().boxed_clone())
    }

    /// Which way over the trail `keystroke` goes.
    pub(super) fn way(&self, keystroke: &Keystroke) -> Option<Way> {
        let action = self.action(Stage::Window, keystroke, APPLE, false)?;
        action.as_any().downcast_ref().map(|Travel(way)| *way)
    }

    /// Where `keystroke` moves the row or heading of the sidebar: up (-1) or down (1).
    pub(super) fn sort_step(&self, keystroke: &Keystroke) -> Option<isize> {
        let action = self.action(Stage::Window, keystroke, APPLE, false)?;
        action.as_any().downcast_ref().map(|StepSorted(step)| *step)
    }
}

#[cfg(test)]
mod tests {
    use gasho_gpui::i18n::{ARABIC, JAPANESE, use_language_on_this_thread};
    use gpui::Modifiers;

    use super::*;

    /// What told the keys before they were bound, for the bindings to be held to. Only `cfg!(target_os = "macos")` is
    /// the argument `apple` here.
    mod before {
        use super::*;

        pub(super) fn copy(keystroke: &Keystroke, apple: bool) -> Option<Box<dyn Action>> {
            let m = keystroke.modifiers;
            let secondary = if apple { m.platform } else { m.control };
            (keystroke.key == "c" && secondary && !m.alt && !m.shift).then(|| Box::new(CopyPicked) as _)
        }

        pub(super) fn shortcut(keystroke: &Keystroke, apple: bool, typing: bool) -> Option<Box<dyn Action>> {
            if let Some(way) = way(keystroke, apple) {
                return Some(Box::new(Travel(way)));
            }
            if let Some(step) = worktree_key(keystroke, apple, typing) {
                return Some(Box::new(StepWorktree(step)));
            }
            if let Some(step) = sort_key(keystroke) {
                return Some(Box::new(StepSorted(step)));
            }
            if remove_session_key(keystroke, apple, typing) {
                return Some(Box::new(RemoveSession));
            }
            let m = keystroke.modifiers;
            if !shortcut_modifier(m, apple, typing) || m.alt || m.shift {
                return None;
            }
            match keystroke.key.as_str() {
                "b" => Some(Box::new(ToggleSidebar)),
                "k" => Some(Box::new(TogglePalette)),
                "s" => Some(Box::new(SaveFile)),
                "v" => Some(Box::new(PasteImages)),
                _ => None,
            }
        }

        fn way(keystroke: &Keystroke, apple: bool) -> Option<Way> {
            let m = keystroke.modifiers;
            let (held, back, forward) = if apple {
                (m.platform, "[", "]")
            } else {
                (m.alt, "left", "right")
            };
            if !held || m.number_of_modifiers() != 1 {
                return None;
            }
            match reading::along(&keystroke.key) {
                key if key == back => Some(Way::Back),
                key if key == forward => Some(Way::Forward),
                _ => None,
            }
        }

        fn arrow_step(keystroke: &Keystroke) -> Option<isize> {
            match keystroke.key.as_str() {
                "up" => Some(-1),
                "down" => Some(1),
                _ => None,
            }
        }

        fn shortcut_modifier(m: Modifiers, apple: bool, typing: bool) -> bool {
            if apple {
                m.platform || (m.control && !typing)
            } else {
                m.control
            }
        }

        fn worktree_key(keystroke: &Keystroke, apple: bool, typing: bool) -> Option<isize> {
            let m = keystroke.modifiers;
            (shortcut_modifier(m, apple, typing) && m.alt && !m.shift)
                .then(|| arrow_step(keystroke))
                .flatten()
        }

        fn sort_key(keystroke: &Keystroke) -> Option<isize> {
            let m = keystroke.modifiers;
            (m.alt && !m.control && !m.platform && !m.shift && !m.function)
                .then(|| arrow_step(keystroke))
                .flatten()
        }

        fn remove_session_key(keystroke: &Keystroke, apple: bool, typing: bool) -> bool {
            let m = keystroke.modifiers;
            keystroke.key == "w" && shortcut_modifier(m, apple, typing) && m.alt && m.number_of_modifiers() == 2
        }

        #[cfg(feature = "canary")]
        pub(super) fn tabs(keystroke: &Keystroke, apple: bool) -> Option<Box<dyn Action>> {
            use super::super::super::shortcuts::{Shortcut, TabKey};
            let of_key = || {
                let m = keystroke.modifiers;
                if keystroke.key == "tab" {
                    return (m.control && !m.alt && !m.platform && !m.function)
                        .then_some(Shortcut::Tab(TabKey::Step { back: m.shift }));
                }
                let secondary = if apple { m.platform } else { m.control };
                if !secondary || m.number_of_modifiers() != 1 {
                    return None;
                }
                match keystroke.key.as_str() {
                    "n" => Some(Shortcut::NewSession),
                    "," => Some(Shortcut::Settings),
                    "9" => Some(Shortcut::Tab(TabKey::Last)),
                    key => match key.parse::<usize>() {
                        Ok(n @ 1..=8) => Some(Shortcut::Tab(TabKey::At(n - 1))),
                        _ => None,
                    },
                }
            };
            of_key().map(|shortcut| Box::new(shortcut) as _)
        }
    }

    /// Every way the modifiers can be held.
    fn all_modifiers() -> impl Iterator<Item = Modifiers> {
        (0..32).map(|bits| Modifiers {
            control: bits & 1 != 0,
            alt: bits & 2 != 0,
            shift: bits & 4 != 0,
            platform: bits & 8 != 0,
            function: bits & 16 != 0,
        })
    }

    /// The keys gpui names: what a US keyboard types, with Shift too, what others type in its place, and those that type
    /// nothing.
    fn all_keys() -> impl Iterator<Item = String> {
        let typed = (' '..='~').chain("¥§£€éßøжあ１［、".chars()).map(String::from);
        let named = [
            "",
            "space",
            "tab",
            "enter",
            "escape",
            "backspace",
            "delete",
            "insert",
            "up",
            "down",
            "left",
            "right",
            "home",
            "end",
            "pageup",
            "pagedown",
            "back",
            "forward",
            "f1",
            "f12",
            "shift",
            "control",
            "alt",
            "platform",
            "function",
        ];
        typed.chain(named.map(String::from))
    }

    fn assert_as_before(keys: &KeyBindings, keystroke: &Keystroke, apple: bool, typing: bool) {
        let told = [
            (Stage::Copy, before::copy(keystroke, apple)),
            #[cfg(feature = "canary")]
            (Stage::Tabs, before::tabs(keystroke, apple)),
            (Stage::Window, before::shortcut(keystroke, apple, typing)),
        ];
        for (stage, before) in told {
            let now = keys.action(stage, keystroke, apple, typing);
            let same = match (&now, &before) {
                (Some(now), Some(before)) => now.partial_eq(&**before),
                (None, None) => true,
                _ => false,
            };
            assert!(
                same,
                "{keystroke:?} at {stage:?}, apple: {apple}, typing: {typing}: {now:?}, before: {before:?}"
            );
        }
    }

    #[test]
    fn every_key_with_every_modifier_is_the_action_it_was_before_the_keys_were_bound() {
        let keys = KeyBindings::default();
        for language in [&JAPANESE, &ARABIC] {
            use_language_on_this_thread(language);
            for (apple, typing) in [(false, false), (false, true), (true, false), (true, true)] {
                for modifiers in all_modifiers() {
                    for key in all_keys() {
                        let keystroke = Keystroke {
                            modifiers,
                            key,
                            key_char: None,
                        };
                        assert_as_before(&keys, &keystroke, apple, typing);
                    }
                }
            }
        }
    }

    // As with AltGr or Option, or on a layout whose key is another: gpui's own keymap goes by the character too.
    #[test]
    fn the_character_a_key_types_is_no_shortcut() {
        let keys = KeyBindings::default();
        for typed in ["b", "c", "k", "s", "v", "w", "n", ",", "1", "9", "[", "]"] {
            for (apple, typing) in [(false, false), (false, true), (true, false), (true, true)] {
                for modifiers in all_modifiers() {
                    for key in ["q", "k", "8", "up"] {
                        let keystroke = Keystroke {
                            modifiers,
                            key: key.to_owned(),
                            key_char: Some(typed.to_owned()),
                        };
                        assert_as_before(&keys, &keystroke, apple, typing);
                    }
                }
            }
        }
    }

    // A second keystroke would never come: the window does not wait for one.
    #[test]
    fn a_binding_is_of_one_keystroke() {
        for binding in KeyBindings::default().0.bindings() {
            assert_eq!(binding.keystrokes().len(), 1, "{binding:?}");
        }
    }
}
