// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Esc in the message box of a session at work (4rtofl/Gasho.GPUI#1240): on Android it is the button back, pressed again
//! once the keyboard is closed, which leaves the work alone; elsewhere it stops the work. And while a card waits for an
//! answer (4rtofl/Gasho.GPUI#1250): on Android it refuses nothing, and elsewhere it refuses.

use gasho_gpui::state::ClientToHub;

use super::super::super::INPUT;
use super::super::super::test_hub::ws_hub;
use super::super::super::tests::connect_for_test;
use super::*;

/// The window of [`window`] with s1 at work and the keys in its message box, on Android or not (`android`), and the next
/// stop or answer that gasho-hub hears of, or what [`nothing_sent`] asks for. Used by touch, the box was touched, and the
/// keyboard that came is closed again.
fn at_work(
    app: &mut TestAppContext,
    touch: bool,
    android: bool,
) -> (Entity<Root>, &mut VisualTestContext, impl Fn() -> Value + use<>) {
    let (url, next) = ws_hub(&["session.interrupt", "permission.answer", "latest.check"]);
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

/// Neither a stop nor an answer was sent: what is asked for now is the next gasho-hub hears of.
#[track_caller]
fn nothing_sent(root: &Entity<Root>, cx: &mut VisualTestContext, next: &impl Fn() -> Value) {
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
    nothing_sent(&root, cx, &next);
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
    nothing_sent(&root, cx, &next);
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

/// A card that asks, and the buttons that refuse it, one after the other.
type Card = (Value, &'static [&'static str]);

fn permission() -> Card {
    (
        json!({"id": "p1", "toolName": "Bash", "input": "{}", "summary": "ls"}),
        &["deny-0"],
    )
}

/// The cards besides a permission's: questions, a plan, and a screen tool's (in Gasho, as any permission's).
fn other_cards() -> [Card; 3] {
    let plan = json!({"id": "p1", "toolName": "ExitPlanMode", "input": "{}", "plan": "# 計画"});
    let screen = json!({
        "id": "p1", "toolName": "mcp__gasho__screenshot", "input": "{}", "summary": "DELL-PC",
        "screen": {"device": "d1", "deviceName": "DELL-PC", "level": "view"}
    });
    let refused_screen: &[&str] = if gasho_gpui::trial::SENJU {
        &["screen-deny-0", "screen-refuse-0"]
    } else {
        &["deny-0"]
    };
    [
        (questions(), &["deny-questions"]),
        (plan, &["plan-stop-0"]),
        (screen, refused_screen),
    ]
}

/// [`at_work`], where the work then asks `request` and its card takes the keys from the empty message box.
fn asked(
    app: &mut TestAppContext,
    touch: bool,
    android: bool,
    request: Value,
) -> (Entity<Root>, &mut VisualTestContext, impl Fn() -> Value + use<>) {
    let (root, cx, next) = at_work(app, touch, android);
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        let session = &mut live.machines.list[0].sessions[0];
        session.status = SessionStatus::Waiting;
        session.permission_requests = serde_json::from_value(json!([request])).expect("a request");
        let mut transcript = live.detail.as_mut().expect("the session is open").transcript_mut();
        transcript.turns =
            serde_json::from_value(json!([{"index": 0, "uuid": "e0", "prompt": "指示"}])).expect("turns");
        drop(transcript);
        root.sync_forms(cx);
    });
    settle(&root, cx);
    still_asks(&root, cx);
    let message_box = root.read_with(cx, |root, cx| root.focus(INPUT, cx));
    assert!(!cx.update(|window, _| message_box.is_focused(window)));
    (root, cx, next)
}

/// The card is there, not answered, and has the keys.
#[track_caller]
fn still_asks(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.read_with(cx, |root, _| {
        assert!(root.card_keyed("p1"));
        assert!(root.detail_ref().expect("the session is open").answers.is_empty());
    });
}

#[track_caller]
fn refused(next: &impl Fn() -> Value, asks: &Value) {
    let sent = next();
    assert_eq!(
        (&sent["type"], &sent["permissionId"], &sent["decision"]),
        (&json!("permission.answer"), &json!("p1"), &json!("deny")),
        "{asks}"
    );
}

/// Back pressed on Android, with the card of `request` just come.
fn back_leaves_the_card(request: Value) {
    let mut app = TestAppContext::single();
    let (root, cx, next) = asked(&mut app, true, true, request);
    cx.simulate_keystrokes("escape");
    settle(&root, cx);
    still_asks(&root, cx);
    nothing_sent(&root, cx, &next);
}

// 4rtofl/Gasho.GPUI#1250's 完了の条件 1.
#[test]
fn back_does_not_refuse_a_permission_on_android() {
    back_leaves_the_card(permission().0);
}

// 4rtofl/Gasho.GPUI#1250's 完了の条件 2.
#[test]
fn back_does_not_refuse_questions_a_plan_nor_a_screen_tool_on_android() {
    for (request, _) in other_cards() {
        back_leaves_the_card(request);
    }
}

// 4rtofl/Gasho.GPUI#1250's 完了の条件 3.
#[test]
fn back_closes_the_drawer_alone_over_a_card_on_android() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = asked(&mut app, true, true, permission().0);
    root.update(cx, |root, cx| {
        root.open_drawer(cx);
        assert!(root.sidebar.drawer);
    });
    settle(&root, cx);
    cx.simulate_keystrokes("escape");
    settle(&root, cx);
    assert!(!root.read_with(cx, |root, _| root.sidebar.drawer));
    still_asks(&root, cx);
    nothing_sent(&root, cx, &next);
}

// 4rtofl/Gasho.GPUI#1250's 完了の条件 4.
#[test]
fn the_buttons_of_a_card_refuse_it_on_android() {
    for (request, buttons) in [permission()].into_iter().chain(other_cards()) {
        let mut app = TestAppContext::single();
        let (root, cx, next) = asked(&mut app, true, true, request.clone());
        for button in buttons {
            let at = laid(cx, button).center();
            tap(cx, at);
            settle(&root, cx);
        }
        refused(&next, &request);
    }
}

// 4rtofl/Gasho.GPUI#1250's 完了の条件 5. In a page, by the very steps that leave the card on Android.
#[test]
fn esc_refuses_a_card_on_a_computer_and_in_a_page() {
    for touch in [false, true] {
        for (request, _) in [permission()].into_iter().chain(other_cards()) {
            let mut app = TestAppContext::single();
            let (_, cx, next) = asked(&mut app, touch, false, request.clone());
            cx.simulate_keystrokes("escape");
            refused(&next, &request);
        }
    }
}
