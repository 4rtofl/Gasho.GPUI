// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! While the agent waits for an answer, what it asks is in a panel at the top of the message box's own frame, and the
//! box stays under it to write in (4rtofl/Gasho.Epic#1751). What else on the session's screen says that it waits, and
//! where it says that its working server is offline.

use std::time::Duration;

use gpui::{Bounds, Entity, Modifiers, Pixels, TestAppContext, VisualTestContext, point, px, size};
use serde_json::{Value, json};

use super::super::parts::window_for_test;
use super::super::test_hub::ws_hub;
use super::super::tests::{connect_for_test, root_for_test};
use super::super::{INPUT, Root, Screen};

fn bash() -> Value {
    json!({"id": "p1", "toolName": "Bash", "input": "{\"command\":\"ls\"}", "summary": "ls", "always": "Bash(ls:*)"})
}

fn question() -> Value {
    json!({"id": "p1", "toolName": "AskUserQuestion", "input": "{}", "questions": [
        {"question": "どちら？", "options": [{"label": "A"}, {"label": "B"}]}
    ]})
}

fn plan() -> Value {
    json!({"id": "p1", "toolName": "ExitPlanMode", "input": "{}", "plan": "# 計画"})
}

fn waiting(request: Value) -> Value {
    json!({"status": "waiting", "waitingFor": "permission prompt", "permissionRequests": [request]})
}

/// The session s1 becomes what `state` says of it, on a working server named 作業機, `connected` or not.
fn change(root: &Entity<Root>, cx: &mut VisualTestContext, connected: bool, state: Value) {
    let mut s1 = json!({"sessionId": "s1", "cwd": "/repo", "status": "idle", "managed": true});
    s1.as_object_mut()
        .expect("an object")
        .extend(state.as_object().expect("an object").clone());
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = serde_json::from_value(json!([{
            "id": "m1", "name": "作業機", "connected": connected, "daemonVersion": "1.60.0", "sessions": [s1]
        }]))
        .expect("a machine");
        root.sync_forms(cx);
    });
    settle(root, cx);
}

/// Drawn again once what moves has come to rest.
fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..2 {
        cx.executor().advance_clock(Duration::from_secs(1));
        root.update(cx, |root, cx| {
            root.parts.conversation.update(cx, |_, cx| cx.notify());
            cx.notify();
        });
        cx.run_until_parked();
    }
}

/// A window `width` wide on the session s1, whose conversation is read, shown a turn at a time (`paged`) or whole; and
/// the answers it sends.
fn window(
    app: &mut TestAppContext,
    width: f32,
    paged: bool,
    state: Value,
) -> (Entity<Root>, &mut VisualTestContext, impl Fn() -> Value) {
    let (url, next) = ws_hub(&["permission.answer"]);
    let (root, cx) = window_for_test(app, move |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let transcript = &mut root.detail_mut().expect("the session is open").transcript;
        transcript.loaded = true;
        transcript.entries = serde_json::from_value(json!([
            {"uuid": "e0", "role": "user", "blocks": [{"type": "text", "text": "直して"}]},
            {"uuid": "a0", "role": "assistant", "blocks": [
                {"type": "tool_use", "id": "t1", "name": "Bash", "input": "{\"command\":\"ls\"}"}
            ]}
        ]))
        .expect("entries");
        if paged {
            transcript.turns =
                Some(serde_json::from_value(json!([{"index": 0, "uuid": "e0", "prompt": "直して"}])).expect("a turn"));
        }
        root
    });
    root.update(cx, |root, cx| connect_for_test(root, &url, cx));
    cx.simulate_resize(size(px(width), px(900.)));
    change(&root, cx, true, state);
    (root, cx, next)
}

fn drawn(cx: &mut VisualTestContext, selector: &'static str) -> bool {
    cx.debug_bounds(selector).is_some()
}

#[track_caller]
fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is not drawn"))
}

/// The message box is pressed where it is written in.
fn press_box(root: &Entity<Root>, cx: &mut VisualTestContext) {
    let message_box = bounds(cx, "message-box");
    let field = point(message_box.left() + px(80.), message_box.top() + px(24.));
    cx.simulate_click(field, Modifiers::none());
    settle(root, cx);
}

fn written(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
    root.read_with(cx, |root, cx| root.inputs[INPUT].read(cx).text().to_owned())
}

fn answers(root: &Entity<Root>, cx: &mut VisualTestContext) -> usize {
    root.read_with(cx, |root, _| {
        root.detail_ref().expect("the session is open").answers.len()
    })
}

// 完了の条件 1.
#[test]
fn what_is_asked_is_over_the_message_box_in_one_frame_and_the_box_is_written_in() {
    for paged in [true, false] {
        for width in [1400., 600.] {
            let mut app = TestAppContext::single();
            let (root, cx, _) = window(&mut app, width, paged, waiting(bash()));
            let frame = bounds(cx, "asking-box");
            let panel = bounds(cx, "asking-panel");
            let card = bounds(cx, "permission-card");
            let message_box = bounds(cx, "message-box");
            assert_eq!(
                (panel.left(), panel.right(), panel.top()),
                (frame.left(), frame.right(), frame.top())
            );
            assert_eq!(
                (message_box.left(), message_box.right(), message_box.bottom()),
                (frame.left(), frame.right(), frame.bottom())
            );
            // The line between them, and nothing else.
            assert_eq!(message_box.top(), panel.bottom(), "{panel:?} {message_box:?}");
            assert!(panel.contains(&card.center()), "{card:?} in {panel:?}");

            press_box(&root, cx);
            cx.simulate_input("続きも");
            assert_eq!(written(&root, cx), "続きも", "paged: {paged}, {width}");
            assert_eq!(answers(&root, cx), 0);
        }
    }
}

// 完了の条件 2.
#[test]
fn once_allowed_the_panel_alone_goes_and_what_was_being_written_stays_in_the_box() {
    for paged in [true, false] {
        let mut app = TestAppContext::single();
        let (root, cx, next) = window(&mut app, 1400., paged, waiting(bash()));
        press_box(&root, cx);
        cx.simulate_input("書きかけ");
        settle(&root, cx);
        let before = bounds(cx, "message-box").bottom();
        let allow = bounds(cx, "allow-0").center();
        cx.simulate_click(allow, Modifiers::none());
        let answer = next();
        assert_eq!(
            (&answer["permissionId"], &answer["decision"]),
            (&json!("p1"), &json!("allow"))
        );

        change(&root, cx, true, json!({"status": "busy"}));
        assert!(!drawn(cx, "asking-panel") && !drawn(cx, "permission-card"));
        assert!(!drawn(cx, "asking-box"));
        assert_eq!(
            bounds(cx, "message-box").bottom(),
            before,
            "paged: {paged}: the box stays where it is"
        );
        assert_eq!(written(&root, cx), "書きかけ");
    }
}

// What the keys do as a request comes: they answer while nothing is being written, and are written after what is.
#[test]
fn the_keys_are_the_panel_s_while_the_box_is_empty_and_the_box_s_while_it_is_written_in() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = window(&mut app, 1400., true, json!({"status": "busy"}));
    press_box(&root, cx);
    change(&root, cx, true, waiting(bash()));
    cx.simulate_keystrokes("1");
    assert_eq!(next()["decision"], "allow", "nothing is being written");
    assert_eq!(written(&root, cx), "");

    for request in [bash(), question()] {
        let mut app = TestAppContext::single();
        let (root, cx, _) = window(&mut app, 1400., true, json!({"status": "busy"}));
        press_box(&root, cx);
        cx.simulate_input("手順");
        settle(&root, cx);
        change(&root, cx, true, waiting(request.clone()));
        cx.simulate_keystrokes("1");
        settle(&root, cx);
        assert_eq!(written(&root, cx), "手順1", "{request}");
        assert_eq!(answers(&root, cx), 0, "{request}");
    }

    // The box pressed while it is empty takes them too.
    let mut app = TestAppContext::single();
    let (root, cx, _) = window(&mut app, 1400., true, waiting(bash()));
    press_box(&root, cx);
    cx.simulate_keystrokes("1");
    settle(&root, cx);
    assert_eq!(written(&root, cx), "1");
    assert_eq!(answers(&root, cx), 0);

    // And has them back once what had them is gone, though nothing is written there.
    let mut app = TestAppContext::single();
    let (root, cx, _) = window(&mut app, 1400., true, waiting(bash()));
    press_box(&root, cx);
    cx.update(|window, cx| {
        let focus = root.read(cx).focus.clone();
        window.focus(&focus, cx);
    });
    settle(&root, cx);
    cx.simulate_keystrokes("1");
    settle(&root, cx);
    assert_eq!(written(&root, cx), "1");
    assert_eq!(answers(&root, cx), 0);
}

// 完了の条件 4 and 6.
#[test]
fn over_the_conversation_nothing_says_that_the_session_waits() {
    for request in [bash(), question(), plan()] {
        for (width, state) in [(1400., "header-state"), (700., "top-bar-state")] {
            let mut app = TestAppContext::single();
            let (root, cx, _) = window(&mut app, width, true, json!({"status": "busy"}));
            assert!(drawn(cx, state), "{width}: that it works");
            change(&root, cx, true, waiting(request.clone()));
            for said in [state, "meta-waiting"] {
                assert!(!drawn(cx, said), "{width}: {said}, {request}");
            }
            assert!(drawn(cx, "asking-panel"), "{width}: {request}");
        }
    }
}

// 完了の条件 7.
#[test]
fn that_the_working_server_is_offline_is_said_once_in_the_conversation() {
    for paged in [true, false] {
        for (width, state) in [(1400., "header-state"), (700., "top-bar-state")] {
            for session in [json!({"status": "idle"}), waiting(bash())] {
                let mut app = TestAppContext::single();
                let (root, cx, _) = window(&mut app, width, paged, session.clone());
                assert!(!drawn(cx, "offline-note"));
                change(&root, cx, false, session);
                for said in ["session-status", "chat-said", state] {
                    assert!(!drawn(cx, said), "paged: {paged}, {width}: {said}");
                }
                let note = bounds(cx, "offline-note");
                assert!(note.bottom() <= bounds(cx, "composer-column").top(), "{note:?}");
            }
        }
    }

    // Its conversation not read yet: in its place.
    let mut app = TestAppContext::single();
    let (root, cx, _) = window(&mut app, 1400., false, json!({}));
    root.update(cx, |root, _| {
        let transcript = &mut root.detail_mut().expect("the session is open").transcript;
        transcript.loaded = false;
        transcript.entries = Vec::new();
    });
    change(&root, cx, false, json!({}));
    assert!(drawn(cx, "offline-note"));
}
