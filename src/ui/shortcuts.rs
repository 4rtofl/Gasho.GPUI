// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The window's keys of a browser and an editor, of the trial feature tab-shortcuts (4rtofl/Gasho.Epic#1097, Gasho
//! Canary's):
//! Ctrl+Tab and Ctrl+Shift+Tab go over the open worktree's tabs, ⌘1–⌘8 to one of them and ⌘9 to the last, ⌘N opens the
//! launch form and ⌘, the settings (Ctrl on Windows and Linux).

use gpui::{Action, Context, Entity, InteractiveElement, KeyBinding, Window};

use super::key_bindings::{KeyBindings, Stage};
use super::{APPLE, LaunchPlacement, Root, Route, Screen, key_actions};

/// Which of the open worktree's tabs a key goes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TabKey {
    /// The one after the open one, or before it with `back`: from an end round to the other.
    Step {
        back: bool,
    },
    /// The one at this place, from 0.
    At(usize),
    Last,
}

impl TabKey {
    /// The tab this goes to among `tabs`, from `open`'s. With `open` not among them, a step goes to the first, or back
    /// to the last.
    pub(super) fn pick<'a>(self, tabs: &'a [String], open: &str) -> Option<&'a String> {
        match self {
            Self::Step { back } => {
                let len = tabs.len();
                if len == 0 {
                    return None;
                }
                let to = match (tabs.iter().position(|id| id == open), back) {
                    (Some(i), false) => (i + 1) % len,
                    (Some(i), true) => (i + len - 1) % len,
                    (None, false) => 0,
                    (None, true) => len - 1,
                };
                tabs.get(to)
            }
            Self::At(i) => tabs.get(i),
            Self::Last => tabs.last(),
        }
    }
}

/// What a key of the feature does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Action)]
#[action(namespace = gasho, no_json)]
pub(super) enum Shortcut {
    Tab(TabKey),
    NewSession,
    Settings,
}

/// The keys of the feature.
pub(super) fn key_bindings() -> Vec<KeyBinding> {
    // Ctrl on macOS too, as its browsers': ⌘Tab is the system's.
    let step = |key, back| KeyBinding::new(key, Shortcut::Tab(TabKey::Step { back }), Some("Tabs"));
    let mut bindings = vec![step("ctrl-tab", false), step("ctrl-shift-tab", true)];
    for (ctrl, cmd, shortcut) in [
        ("ctrl-1", "cmd-1", Shortcut::Tab(TabKey::At(0))),
        ("ctrl-2", "cmd-2", Shortcut::Tab(TabKey::At(1))),
        ("ctrl-3", "cmd-3", Shortcut::Tab(TabKey::At(2))),
        ("ctrl-4", "cmd-4", Shortcut::Tab(TabKey::At(3))),
        ("ctrl-5", "cmd-5", Shortcut::Tab(TabKey::At(4))),
        ("ctrl-6", "cmd-6", Shortcut::Tab(TabKey::At(5))),
        ("ctrl-7", "cmd-7", Shortcut::Tab(TabKey::At(6))),
        ("ctrl-8", "cmd-8", Shortcut::Tab(TabKey::At(7))),
        ("ctrl-9", "cmd-9", Shortcut::Tab(TabKey::Last)),
        ("ctrl-n", "cmd-n", Shortcut::NewSession),
        ("ctrl-,", "cmd-,", Shortcut::Settings),
    ] {
        bindings.push(KeyBinding::new(ctrl, shortcut, Some("Tabs && !apple")));
        bindings.push(KeyBinding::new(cmd, shortcut, Some("Tabs && apple")));
    }
    bindings
}

/// `shell`, around the whole window, takes the keys of the feature before the field with the focus, whose Ctrl+Tab would
/// move the focus; but not those without ⌘ in the terminal or the browser's page, which are the shell's or the page's.
pub(super) fn take_keys<E: InteractiveElement>(shell: E, root: &Entity<Root>, window: &Window) -> E {
    let to = root.clone();
    shell
        .on_action(window.listener_for(root, Root::take_shortcut))
        .capture_key_down(move |event, window, cx| {
            let Some(shortcut) = KeyBindings::of(cx).action(Stage::Tabs, &event.keystroke, APPLE, false) else {
                return;
            };
            if event.keystroke.modifiers.platform || !to.read(cx).keys_go_out(window, cx) {
                key_actions::dispatch(&to, &*shortcut, window, cx);
            }
        })
}

impl Root {
    /// Not while what is open over the screen holds the keys, as the window's other keys leave them to it, nor while the
    /// IME converts.
    fn take_shortcut(&mut self, shortcut: &Shortcut, window: &mut Window, cx: &mut Context<Self>) {
        let taken = matches!(self.screen, Screen::Connected(_))
            && !self.keys_owned(cx)
            && !self.viewing()
            && !self.composing_in_focus(window, cx)
            && match *shortcut {
                Shortcut::Tab(key) => self.open_tab(key, cx),
                Shortcut::NewSession => {
                    self.new_session(LaunchPlacement::Modal, cx);
                    true
                }
                Shortcut::Settings => {
                    self.go(Route::Settings, cx);
                    true
                }
            };
        if taken {
            cx.notify();
        } else {
            cx.propagate();
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::Keystroke;

    use super::*;

    #[test]
    fn the_keys_of_a_browser_go_over_the_tabs_and_open_the_launch_form_and_the_settings() {
        // `Keystroke::parse` takes a `&'static str`, and some of these keys are made with `format!`.
        let keys = KeyBindings::default();
        let key = |key: &str| {
            let keystroke = Keystroke::parse(key.to_owned().leak()).unwrap();
            let action = keys.action(Stage::Tabs, &keystroke, APPLE, false)?;
            action.as_any().downcast_ref::<Shortcut>().copied()
        };
        let held = if cfg!(target_os = "macos") { "cmd" } else { "ctrl" };
        assert_eq!(key("ctrl-tab"), Some(Shortcut::Tab(TabKey::Step { back: false })));
        assert_eq!(key("ctrl-shift-tab"), Some(Shortcut::Tab(TabKey::Step { back: true })));
        for n in 1..=8 {
            assert_eq!(
                key(&format!("{held}-{n}")),
                Some(Shortcut::Tab(TabKey::At(n - 1))),
                "{n}"
            );
        }
        assert_eq!(key(&format!("{held}-9")), Some(Shortcut::Tab(TabKey::Last)));
        assert_eq!(key(&format!("{held}-n")), Some(Shortcut::NewSession));
        assert_eq!(key(&format!("{held}-,")), Some(Shortcut::Settings));
        let others = ["tab", "shift-tab", "alt-tab", "ctrl-alt-tab", "n", "1", ","]
            .map(String::from)
            .into_iter()
            .chain(["0", "shift-n", "alt-1", "shift-,"].map(|k| format!("{held}-{k}")));
        for other in others {
            assert_eq!(key(&other), None, "{other}");
        }
        if cfg!(target_os = "macos") {
            for other in ["ctrl-1", "ctrl-n", "cmd-tab", "cmd-ctrl-1"] {
                assert_eq!(key(other), None, "{other}");
            }
        }
    }

    #[test]
    fn a_step_from_an_end_goes_round_to_the_other() {
        let tabs = ["a", "b", "c"].map(String::from);
        let pick = |key: TabKey, open: &str| key.pick(&tabs, open).map(String::as_str);
        let (next, back) = (TabKey::Step { back: false }, TabKey::Step { back: true });
        assert_eq!(pick(next, "a"), Some("b"));
        assert_eq!(pick(next, "c"), Some("a"));
        assert_eq!(pick(back, "b"), Some("a"));
        assert_eq!(pick(back, "a"), Some("c"));
        assert_eq!(pick(TabKey::At(0), "b"), Some("a"));
        assert_eq!(pick(TabKey::At(3), "b"), None, "no fourth");
        assert_eq!(pick(TabKey::Last, "a"), Some("c"));
        assert_eq!(pick(next, "gone"), Some("a"));
        assert_eq!(pick(back, "gone"), Some("c"));
        for key in [next, back, TabKey::At(0), TabKey::Last] {
            assert_eq!(key.pick(&[], "a"), None);
        }
    }

    #[cfg(target_os = "linux")]
    mod in_window {
        use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, px, size};
        use serde_json::{Value, json};

        use super::super::super::dialogs::{Dialog, Repos};
        use super::super::super::parts::window_for_test;
        use super::super::super::tests::root_for_test;
        use super::super::super::{INPUT, Live};
        use super::super::*;

        fn session(id: &str, started_at: f64) -> Value {
            json!({"sessionId": id, "cwd": "/repo", "managed": true, "status": "idle", "startedAt": started_at})
        }

        /// A window on s1 of m1's worktree /repo, whose tabs are s1, s2 and s3 in the order they started.
        fn window(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
            let (root, cx) = window_for_test(app, move |cx| {
                let mut root = root_for_test("m1", "s1", cx);
                let live = live(&mut root);
                live.machines.list = vec![
                    serde_json::from_value(json!({
                        "id": "m1", "name": "box", "connected": true, "canLaunch": true, "daemonVersion": "1.60.0",
                        "sessions": [session("s1", 1.), session("s2", 2.), session("s3", 3.)]
                    }))
                    .expect("a machine"),
                ]
                .into();
                live.follow_open_session();
                root
            });
            cx.simulate_resize(size(px(1200.), px(900.)));
            cx.run_until_parked();
            (root, cx)
        }

        fn live(root: &mut Root) -> &mut Live {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live
        }

        fn route(root: &Entity<Root>, cx: &mut VisualTestContext) -> Route {
            root.update(cx, |root, _| live(root).route.clone())
        }

        fn on(session_id: &str) -> Route {
            Route::Session {
                machine: "m1".into(),
                session_id: session_id.into(),
            }
        }

        /// `key` pressed in the message box.
        fn in_message_box(root: &Entity<Root>, cx: &mut VisualTestContext, key: &str) {
            cx.update(|window, cx| root.update(cx, |root, cx| window.focus(&root.focus(INPUT, cx), cx)));
            cx.simulate_keystrokes(key);
        }

        fn launching(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
            root.update(cx, |root, cx| live(root).launcher_at(LaunchPlacement::Modal, cx))
        }

        #[test]
        fn from_the_message_box_the_keys_go_over_the_tabs_round_from_an_end() {
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app);
            for (key, to) in [
                ("ctrl-tab", "s2"),
                ("ctrl-tab", "s3"),
                ("ctrl-tab", "s1"),
                ("ctrl-shift-tab", "s3"),
                ("ctrl-shift-tab", "s2"),
                ("ctrl-1", "s1"),
                ("ctrl-3", "s3"),
                ("ctrl-2", "s2"),
                ("ctrl-9", "s3"),
                ("ctrl-4", "s3"),
            ] {
                in_message_box(&root, cx, key);
                assert_eq!(route(&root, cx), on(to), "{key}");
            }
        }

        #[test]
        fn n_opens_the_launch_form_and_the_comma_the_settings() {
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app);
            in_message_box(&root, cx, "ctrl-n");
            assert!(launching(&root, cx));
            // The form over the screen holds the keys.
            cx.simulate_keystrokes("ctrl-tab");
            cx.simulate_keystrokes("ctrl-,");
            assert_eq!(route(&root, cx), on("s1"));

            root.update(cx, |root, cx| {
                root.close_launcher(cx);
                cx.notify();
            });
            in_message_box(&root, cx, "ctrl-,");
            assert!(root.read_with(cx, |root, _| root.settings_modal_open()));
            assert_eq!(route(&root, cx), on("s1"), "over the session");
        }

        /// Opens s2 by a press on its card on the home, and presses nothing else.
        fn open_from_the_home(root: &Entity<Root>, cx: &mut VisualTestContext) {
            // Tall enough for the card to be in the window.
            cx.simulate_resize(size(px(1200.), px(3000.)));
            root.update(cx, |root, cx| root.go(Route::Home, cx));
            cx.run_until_parked();
            let card = cx.debug_bounds("home-card-s2").expect("the card is drawn");
            cx.simulate_click(card.center(), Modifiers::none());
            assert_eq!(route(root, cx), on("s2"));
        }

        #[test]
        fn from_a_card_of_the_home_just_pressed_ctrl_tab_goes_over_the_tabs() {
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app);
            for (key, to) in [("ctrl-tab", "s3"), ("ctrl-shift-tab", "s1")] {
                open_from_the_home(&root, cx);
                cx.simulate_keystrokes(key);
                assert_eq!(route(&root, cx), on(to), "{key}");
            }
        }

        #[test]
        fn from_a_card_of_the_home_just_pressed_the_comma_opens_the_settings() {
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app);
            open_from_the_home(&root, cx);
            // 「Ctrl+Enter で送信する」, of the settings' first category.
            assert!(cx.debug_bounds("ctrl-enter-send").is_none());
            cx.simulate_keystrokes("ctrl-,");
            cx.run_until_parked();
            assert!(cx.debug_bounds("ctrl-enter-send").is_some());
        }

        #[test]
        fn from_a_card_of_the_home_just_pressed_the_numbers_go_to_the_tabs_and_n_opens_the_launch_form() {
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app);
            for (key, to) in [("ctrl-1", "s1"), ("ctrl-3", "s3"), ("ctrl-9", "s3")] {
                open_from_the_home(&root, cx);
                cx.simulate_keystrokes(key);
                assert_eq!(route(&root, cx), on(to), "{key}");
            }
            open_from_the_home(&root, cx);
            assert!(!launching(&root, cx));
            cx.simulate_keystrokes("ctrl-n");
            assert!(launching(&root, cx));
        }

        const KEYS: [&str; 6] = ["ctrl-tab", "ctrl-shift-tab", "ctrl-2", "ctrl-9", "ctrl-n", "ctrl-,"];

        #[test]
        fn over_the_palette_or_a_dialog_the_keys_change_nothing_behind_it() {
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app);
            for key in KEYS {
                in_message_box(&root, cx, "ctrl-k");
                assert!(root.update(cx, |root, cx| root.palette_open(cx)));
                cx.simulate_keystrokes(key);
                assert_eq!(route(&root, cx), on("s1"), "{key} over the palette");
                assert!(!launching(&root, cx), "{key} over the palette");
                root.update(cx, |root, cx| root.close_palette(cx));
            }
            root.update(cx, |root, cx| {
                live(root).show_dialog(Dialog::Repos(Repos::default()), cx);
                cx.notify();
            });
            for key in KEYS {
                cx.simulate_keystrokes(key);
                assert_eq!(route(&root, cx), on("s1"), "{key} over a dialog");
                assert!(!launching(&root, cx), "{key} over a dialog");
            }
        }
    }
}
