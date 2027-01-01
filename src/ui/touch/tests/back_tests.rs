// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Esc in the message box of a session at work (4rtofl/Gasho.GPUI#1240): on Android it is the button back, pressed again
//! once the keyboard is closed, which leaves the work alone; elsewhere it stops the work.

use gasho_gpui::state::ClientToHub;

use super::super::super::INPUT;
use super::super::super::test_hub::ws_hub;
use super::super::super::tests::connect_for_test;
use super::*;

/// The window of [`window`] with s1 at work and the keys in its message box, on Android or not (`android`), and the next
/// stop that gasho-hub hears of, or what [`nothing_stopped`] asks for. Used by touch, the box was touched, and the
/// keyboard that came is closed again.
fn at_work(
    app: &mut TestAppContext,
    touch: bool,
    android: bool,
) -> (Entity<Root>, &mut VisualTestContext, impl Fn() -> Value + use<>) {
    let (url, next) = ws_hub(&["session.interrupt", "latest.check"]);
    let (root, cx) = window(app, touch, 0);
    root.update(cx, |root, cx| {
        assert!(!root.esc_is_back, "on Android alone");
        root.esc_is_back = android;
        connect_for_test(root, &url, cx);
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list[0].sessions[0].status = SessionStatus::Busy;
        cx.notify();
    });
    settle(&root, cx);
    let message_box = root.read_with(cx, |root, cx| root.focus(INPUT, cx));
    if touch {
        let at = laid(cx, "message-input").center();
        tap(cx, at);
        see(&root, cx, KEYBOARD);
        see(&root, cx, HEIGHT - FOOT);
    } else {
        cx.update(|window, cx| window.focus(&message_box, cx));
        settle(&root, cx);
    }
    assert!(cx.update(|window, _| message_box.is_focused(window)));
    (root, cx, next)
}

/// No stop was sent: what is asked for now is the next gasho-hub hears of.
#[track_caller]
fn nothing_stopped(root: &Entity<Root>, cx: &mut VisualTestContext, next: &impl Fn() -> Value) {
    root.read_with(cx, |root, _| {
        let Screen::Connected(live) = &root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.send(&ClientToHub::LatestCheck).expect("sent");
    });
    assert_eq!(next(), json!({"type": "latest.check"}));
}

#[track_caller]
fn stopped(next: &impl Fn() -> Value) {
    let sent = next();
    assert_eq!(
        (&sent["type"], &sent["sessionId"]),
        (&json!("session.interrupt"), &json!("s1"))
    );
}

// 完了の条件 1.
#[test]
fn back_pressed_again_after_it_closed_the_keyboard_leaves_the_work_alone_on_android() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = at_work(&mut app, true, true);
    cx.simulate_keystrokes("escape");
    settle(&root, cx);
    nothing_stopped(&root, cx, &next);
}

// Back goes on to what Esc closes after the work it stops elsewhere, and then is the system's.
#[test]
fn back_in_the_message_box_closes_the_drawer_over_the_work_on_android() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = at_work(&mut app, true, true);
    root.update(cx, |root, cx| {
        root.open_drawer(cx);
        assert!(root.escape_last(true, cx));
        assert!(!root.sidebar.drawer);
        assert!(!root.escape_last(true, cx));
    });
    nothing_stopped(&root, cx, &next);
}

// 完了の条件 2.
#[test]
fn the_round_button_stops_the_work_on_android() {
    let mut app = TestAppContext::single();
    let (_, cx, next) = at_work(&mut app, true, true);
    let button = laid(cx, "send").center();
    tap(cx, button);
    stopped(&next);
}

// 完了の条件 3. In a page, by the very steps that leave the work alone on Android.
#[test]
fn esc_in_the_message_box_stops_the_work_on_a_computer_and_in_a_page() {
    for touch in [false, true] {
        let mut app = TestAppContext::single();
        let (_, cx, next) = at_work(&mut app, touch, false);
        cx.simulate_keystrokes("escape");
        stopped(&next);
    }
}
