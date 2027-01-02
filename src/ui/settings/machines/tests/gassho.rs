// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The easter egg of the 🙏 of 「Gasho App」, and 合掌モード it switches (4rtofl/Gasho.GPUI#1279), by the mouse and the keys
//! in a window: a test named `cN_…` is of its 完了の条件 N. Its times are tried in `ui/gassho/egg/tests.rs`.

use std::cell::Cell;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use gasho_gpui::config;
use gpui::{KeyUpEvent, Keystroke};

use super::*;
use crate::ui::settings::screen_tests::config_path;
use crate::ui::sound_output::{DEVICE, Shared, Unplayed};

const LOGO: &str = "machines-app-logo";
const EGG: &str = "gassho";
const OFF: &str = "machines-gassho-off";

thread_local! {
    /// How many sounds were to be played.
    static ASKED: Cell<usize> = const { Cell::new(0) };
}

/// A computer that plays no sound.
fn no_device(_: Shared, _: Arc<AtomicBool>) -> Result<(), Unplayed> {
    ASKED.set(ASKED.get() + 1);
    Err(Unplayed::NoDevice)
}

/// The list of the machines, over a file of settings.
fn app_card(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext, PathBuf) {
    DEVICE.set(Some(no_device));
    ASKED.set(0);
    let (root, cx, _sent) = opened(app, &two(), NEW);
    root.update(cx, |root, cx| root.show_machines(cx));
    let path = config_path();
    root.update(cx, |root, _| root.path = Ok(path.clone()));
    cx.update(|window, _| window.activate_window());
    redraw(&root, cx);
    (root, cx, path)
}

fn wait(root: &Entity<Root>, cx: &mut VisualTestContext, millis: u64) {
    cx.executor().advance_clock(Duration::from_millis(millis));
    cx.run_until_parked();
    redraw(root, cx);
}

fn tap(root: &Entity<Root>, cx: &mut VisualTestContext, gaps: &[u64]) {
    press(root, cx, LOGO);
    for gap in gaps {
        wait(root, cx, *gap);
        press(root, cx, LOGO);
    }
}

/// The egg, with its hands in the middle.
fn started(root: &Entity<Root>, cx: &mut VisualTestContext) {
    tap(root, cx, &[1500, 1500]);
    assert!(drawn(cx, EGG).is_some());
    wait(root, cx, 1000);
}

/// Whether the mode is on, as the app has it and as it is kept.
fn mode(root: &Entity<Root>, cx: &mut VisualTestContext, path: &std::path::Path) -> (bool, bool) {
    let kept = config::load(path).unwrap().unwrap().gassho_mode;
    (root.read_with(cx, |root, _| trial::gassho_mode(root)), kept)
}

/// Holds the left button for `millis`, and lets it go.
fn hold(root: &Entity<Root>, cx: &mut VisualTestContext, millis: u64) {
    let middle = at(cx, EGG).center();
    cx.simulate_mouse_down(middle, MouseButton::Left, Modifiers::none());
    wait(root, cx, millis);
    cx.simulate_mouse_up(middle, MouseButton::Left, Modifiers::none());
}

fn key_up(cx: &mut VisualTestContext, key: &'static str) {
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse(key).unwrap(),
    });
}

#[gpui::test]
fn c1_three_clicks_one_to_three_seconds_apart_open_it(app: &mut TestAppContext) {
    let (root, cx, _) = app_card(app);
    for gaps in [[500, 500], [1500, 500], [1500, 3500]] {
        tap(&root, cx, &gaps);
        assert!(drawn(cx, EGG).is_none(), "{gaps:?}");
        wait(&root, cx, 5000);
    }
    tap(&root, cx, &[1500, 1500]);
    let egg = at(cx, EGG);
    assert_eq!(egg.size, size(px(1200.), px(1600.)), "over the whole window");
}

#[gpui::test]
fn c2_held_and_let_go_it_claps_switches_the_mode_and_closes(app: &mut TestAppContext) {
    let (root, cx, path) = app_card(app);
    for on in [true, false] {
        started(&root, cx);
        hold(&root, cx, 600);
        assert_eq!(mode(&root, cx, &path), (!on, !on), "not before the hands meet");
        wait(&root, cx, 300);
        assert_eq!(mode(&root, cx, &path), (on, on));
        wait(&root, cx, 2000);
        assert!(drawn(cx, EGG).is_none());
        assert_eq!(mode(&root, cx, &path), (on, on), "once");
    }
    assert_eq!(ASKED.get(), 2, "a clap each time");
    assert!(drawn(cx, "plugin-toast-2").is_some(), "it says so");
}

#[gpui::test]
fn c2_the_space_and_enter_keys_hold_it_too(app: &mut TestAppContext) {
    let (root, cx, path) = app_card(app);
    for (key, on) in [("space", true), ("enter", false)] {
        started(&root, cx);
        cx.simulate_keystrokes(key);
        wait(&root, cx, 800);
        key_up(cx, key);
        wait(&root, cx, 300);
        assert_eq!(mode(&root, cx, &path), (on, on), "{key}");
        wait(&root, cx, 2000);
        assert!(drawn(cx, EGG).is_none());
    }
}

#[gpui::test]
fn c2_a_short_press_switches_nothing_and_leaves_it_open(app: &mut TestAppContext) {
    let (root, cx, path) = app_card(app);
    started(&root, cx);
    hold(&root, cx, 400);
    wait(&root, cx, 3000);
    assert_eq!(mode(&root, cx, &path), (false, false));
    assert!(drawn(cx, EGG).is_some());
    assert_eq!(ASKED.get(), 0);
}

#[gpui::test]
fn c2_escape_the_close_button_and_another_window_close_it_and_switch_nothing(app: &mut TestAppContext) {
    let (root, cx, path) = app_card(app);
    type Leave = fn(&mut VisualTestContext);
    let ways: [(&str, Leave); 3] = [
        ("escape", |cx| cx.simulate_keystrokes("escape")),
        ("close", |cx| {
            let close = at(cx, "gassho-close").center();
            cx.simulate_click(close, Modifiers::none());
        }),
        ("blur", VisualTestContext::deactivate_window),
    ];
    for (name, leave) in ways {
        for held in [false, true] {
            cx.update(|window, _| window.activate_window());
            started(&root, cx);
            if held {
                cx.simulate_keystrokes("space");
                wait(&root, cx, 1000);
            }
            leave(cx);
            key_up(cx, "space");
            wait(&root, cx, 2000);
            assert!(drawn(cx, EGG).is_none(), "{name} {held}");
            assert_eq!(mode(&root, cx, &path), (false, false), "{name} {held}");
            assert!(drawn(cx, "machines-app").is_some(), "the settings stay: {name}");
        }
    }
    assert_eq!(ASKED.get(), 0);
}

#[gpui::test]
fn c2_it_closes_with_the_screen_it_is_of(app: &mut TestAppContext) {
    let (root, cx, path) = app_card(app);
    started(&root, cx);
    cx.simulate_keystrokes("space");
    wait(&root, cx, 1000);
    root.update(cx, |root, cx| root.close_settings(cx));
    redraw(&root, cx);
    assert!(drawn(cx, EGG).is_none());
    key_up(cx, "space");
    wait(&root, cx, 1000);
    assert_eq!(mode(&root, cx, &path), (false, false));
}

#[gpui::test]
fn c3_while_it_is_on_the_card_has_a_button_that_switches_it_off(app: &mut TestAppContext) {
    let (root, cx, path) = app_card(app);
    assert_eq!(mode(&root, cx, &path), (false, false), "off at first");
    assert!(drawn(cx, OFF).is_none());
    for width in [1200., 320.] {
        cx.simulate_resize(size(px(width), px(1600.)));
        root.update(cx, |root, cx| root.set_gassho_mode(true, cx));
        redraw(&root, cx);
        assert_eq!(mode(&root, cx, &path), (true, true));
        let (card, off) = (at(cx, "machines-app"), at(cx, OFF));
        assert!(
            card.contains(&off.origin) && card.contains(&off.bottom_right()),
            "{width}"
        );
        press(&root, cx, OFF);
        assert_eq!(mode(&root, cx, &path), (false, false), "{width}");
        assert!(drawn(cx, OFF).is_none(), "{width}");
    }
}

#[gpui::test]
fn c3_a_mode_that_could_not_be_kept_is_switched_and_says_why(app: &mut TestAppContext) {
    let (root, cx, _) = app_card(app);
    root.update(cx, |root, cx| {
        root.path = Err("設定ファイルの場所が分かりません。".into());
        root.set_gassho_mode(true, cx);
    });
    redraw(&root, cx);
    assert!(root.read_with(cx, |root, _| trial::gassho_mode(root)));
    assert!(drawn(cx, "plugin-notice-1").is_some());
}

#[gpui::test]
fn c5_without_a_device_to_play_the_clap_the_mode_is_switched_all_the_same(app: &mut TestAppContext) {
    let (root, cx, path) = app_card(app);
    started(&root, cx);
    hold(&root, cx, 600);
    wait(&root, cx, 300);
    assert_eq!(ASKED.get(), 1, "the clap was to be heard");
    assert_eq!(mode(&root, cx, &path), (true, true));
    wait(&root, cx, 10_000);
    assert!(drawn(cx, EGG).is_none() && drawn(cx, OFF).is_some());
    assert!(drawn(cx, "plugin-notice-1").is_none(), "nothing is said of the sound");
}
