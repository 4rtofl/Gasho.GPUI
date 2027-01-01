// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 4rtofl/Gasho.GPUI#883: `/model`, `/effort`, `/ultracode`, `/fast` and `/usage` written in the message box are done by
//! Gasho Canary, and sent as they were by Gasho.

#[cfg(feature = "canary")]
use std::time::Duration;

use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};

use super::super::parts::window_for_test;
use super::super::test_hub::ws_hub;
use super::super::tests::{connect_for_test, root_for_test};
use super::super::{INPUT, Root, Screen};

/// A window on the session s1 of m1, idle on Opus 5.5 at High, with what `session` says of it besides. The working
/// server switches the model, the effort level, Ultracode and Fast. `modelsAt` in `session` is the machine's: when it
/// read the names of the models.
fn window(app: &mut TestAppContext, session: Value) -> (Entity<Root>, &mut VisualTestContext) {
    let mut info = json!({
        "sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle", "model": "Opus 5.5", "effort": "high"
    });
    (info.as_object_mut().expect("an object")).extend(session.as_object().expect("an object").clone());
    let models_at = info.as_object_mut().expect("an object").remove("modelsAt");
    let machine = json!({
        "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.99.0",
        "features": ["model", "effort", "ultracode", "fast", "files"], "modelsAt": models_at,
        "models": [
            {"id": "default", "name": "Opus 5.5"}, {"id": "opus", "name": "Opus 5.5"},
            {"id": "sonnet", "name": "Sonnet 5.5"}, {"id": "haiku", "name": "Haiku 5.5"}
        ],
        "sessions": [info]
    });
    let (root, cx) = window_for_test(app, move |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = vec![serde_json::from_value(machine).expect("a machine")].into();
        live.follow_open_session();
        root
    });
    cx.simulate_resize(size(px(1200.), px(900.)));
    cx.run_until_parked();
    (root, cx)
}

/// Writes `text` in the message box and presses Enter there.
fn enter(root: &Entity<Root>, cx: &mut VisualTestContext, text: &str) {
    cx.update(|window, cx| {
        root.update(cx, |root, cx| {
            root.message_box(cx).update(cx, |input, cx| input.set_text(text, cx));
            root.submit(INPUT, window, cx);
        });
    });
    cx.run_until_parked();
}

/// What the message box holds.
fn written(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
    root.read_with(cx, |root, cx| root.message_box(cx).read(cx).text().to_owned())
}

/// Whether `selector` is drawn, once what moves has come to rest.
#[cfg(feature = "canary")]
fn drawn(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &'static str) -> bool {
    cx.executor().advance_clock(Duration::from_secs(1));
    root.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
    cx.debug_bounds(selector).is_some()
}

/// What the message box says of the last input.
fn error(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<String> {
    root.read_with(cx, |root, _| {
        let detail = root.detail_ref().expect("the session is open");
        detail.error.as_ref().map(ToString::to_string)
    })
}

/// What `sent` asks to switch.
#[cfg(feature = "canary")]
fn switched(mut sent: Value) -> Value {
    for key in ["type", "requestId", "machine", "sessionId"] {
        sent.as_object_mut().expect("an object").remove(key);
    }
    sent
}

/// What goes with "hi" after `commands` on a session with what `session` says of it: the commands themselves are not
/// sent, or the first of them would be what is told here.
#[cfg(feature = "canary")]
fn sent_after(session: Value, commands: &[&str]) -> Value {
    let (url, next) = ws_hub(&["session.input"]);
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, session);
    root.update(cx, |root, cx| connect_for_test(root, &url, cx));
    for command in commands {
        enter(&root, cx, command);
        assert_eq!(written(&root, cx), "", "{command}");
        assert_eq!(error(&root, cx), None, "{command}");
    }
    enter(&root, cx, "hi");
    switched(next())
}

// 完了の条件 1.
#[cfg(feature = "canary")]
#[test]
fn model_alone_opens_the_list_of_models_empties_the_box_and_is_not_sent() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    assert!(!drawn(&root, cx, "model-picker"));
    enter(&root, cx, "/model");
    assert!(drawn(&root, cx, "model-picker"));
    assert_eq!(written(&root, cx), "");
    // The keys are the list's: ↓ and Enter pick Sonnet, after Opus.
    cx.simulate_keystrokes("down enter");
    assert!(!drawn(&root, cx, "model-picker"));
    let picked = root.read_with(cx, |root, _| root.detail_ref().unwrap().picks.model.clone());
    assert_eq!(picked.as_deref(), Some("sonnet"));

    assert_eq!(sent_after(json!({}), &["/model"]), json!({"text": "hi"}));
}

// 完了の条件 2: as Sonnet picked in the list, the session is switched to it with the next message.
#[cfg(feature = "canary")]
#[test]
fn model_with_a_name_switches_the_session_to_it() {
    for command in ["/model sonnet", "/model Sonnet 5.5", " /MODEL  SONNET "] {
        assert_eq!(
            sent_after(json!({}), &[command]),
            json!({"text": "hi", "model": "sonnet"}),
            "{command}"
        );
    }
    for command in ["/model default", "/model 既定"] {
        assert_eq!(
            sent_after(json!({}), &[command]),
            json!({"text": "hi", "model": "default"}),
            "{command}"
        );
    }
    // Where the list marks the model the default stands for, the default has no row: it is that model.
    let marked = json!({"model": "Sonnet 5.5", "modelsAt": 9e15});
    for command in ["/model default", "/model 既定"] {
        assert_eq!(
            sent_after(marked.clone(), &[command]),
            json!({"text": "hi", "model": "opus"}),
            "{command}"
        );
    }
    // The one it uses: nothing to switch, and what was picked before is not either.
    assert_eq!(
        sent_after(json!({}), &["/model sonnet", "/model opus"]),
        json!({"text": "hi"})
    );
}

// 完了の条件 3.
#[cfg(feature = "canary")]
#[test]
fn effort_alone_opens_the_list_of_effort_levels() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    enter(&root, cx, "/effort");
    assert!(drawn(&root, cx, "effort-picker"));
    assert_eq!(written(&root, cx), "");
    assert_eq!(sent_after(json!({}), &["/effort"]), json!({"text": "hi"}));
}

// 完了の条件 4.
#[cfg(feature = "canary")]
#[test]
fn effort_with_a_level_switches_the_session_to_it() {
    for (command, level) in [("/effort max", "max"), ("/effort xHigh", "xhigh")] {
        assert_eq!(
            sent_after(json!({}), &[command]),
            json!({"text": "hi", "effort": level}),
            "{command}"
        );
    }
}

// 完了の条件 5.
#[cfg(feature = "canary")]
#[test]
fn ultracode_turns_it_on_and_again_off() {
    let on = json!({"text": "hi", "ultracode": true});
    let off = json!({"text": "hi", "ultracode": false});
    assert_eq!(sent_after(json!({}), &["/ultracode"]), on);
    assert_eq!(
        sent_after(json!({}), &["/ultracode", "/ultracode"]),
        json!({"text": "hi"})
    );
    assert_eq!(sent_after(json!({"ultracode": true}), &["/ultracode"]), off);
    assert_eq!(sent_after(json!({}), &["/ultracode on", "/ultracode on"]), on);
    assert_eq!(sent_after(json!({"ultracode": true}), &["/ultracode off"]), off);
}

// 完了の条件 6.
#[cfg(feature = "canary")]
#[test]
fn fast_on_turns_it_on_and_fast_off_turns_it_off() {
    let on = json!({"text": "hi", "fast": true});
    let off = json!({"text": "hi", "fast": false});
    assert_eq!(sent_after(json!({}), &["/fast on"]), on);
    assert_eq!(sent_after(json!({}), &["/fast on", "/fast off"]), json!({"text": "hi"}));
    assert_eq!(sent_after(json!({"fast": true}), &["/fast off"]), off);
    assert_eq!(sent_after(json!({}), &["/fast"]), on);
    assert_eq!(sent_after(json!({"fast": true}), &["/fast"]), off);
}

// 完了の条件 7 / 4rtofl/Gasho.GPUI#1156 (6).
#[cfg(feature = "canary")]
#[test]
fn usage_opens_the_usage_details() {
    let session = json!({
        "context": {"used": 100_000, "size": 200_000, "percent": 50, "at": 0},
        "limits": {
            "at": 1,
            "fiveHour": {"percent": 20, "resetsAt": 4_102_444_800_000_f64},
        },
    });
    for command in ["/usage", "/cost", "/stats"] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, session.clone());
        assert!(!drawn(&root, cx, "usage-details"));
        enter(&root, cx, command);
        assert!(drawn(&root, cx, "usage-details"), "{command}");
        assert!(cx.debug_bounds("usage-limit-5時間の上限").is_some(), "{command}");
        assert!(cx.debug_bounds("usage-context").is_none(), "{command}");
        assert_eq!(written(&root, cx), "", "{command}");
        assert_eq!(sent_after(json!({}), &[command]), json!({"text": "hi"}), "{command}");
    }
}

/// `command` is sent, refused by gasho-daemon, and back in the box with why.
fn refused(command: &str) {
    let (url, next) = ws_hub(&["session.input"]);
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    root.update(cx, |root, cx| connect_for_test(root, &url, cx));
    enter(&root, cx, command);
    let sent = next();
    assert_eq!(sent["text"], command);
    assert!(root.read_with(cx, |root, _| root.popover.is_none()), "{command}");
    let reason = "Gasho からは送れません。";
    let result = serde_json::from_value(json!({"ok": false, "error": reason})).expect("a result");
    root.update(cx, |root, cx| {
        root.handle_input_result(sent["requestId"].as_str().expect("its id"), &result, cx);
    });
    assert_eq!(written(&root, cx), command);
    assert_eq!(error(&root, cx).as_deref(), Some(reason), "{command}");
}

// 完了の条件 8: in either app.
#[test]
fn rewind_is_refused_as_before_and_stays_in_the_box() {
    for command in ["/rewind", "/help", "/status", "/memory", "/hooks"] {
        refused(command);
    }
}

// 完了の条件 9.
#[cfg(not(feature = "canary"))]
#[test]
fn gasho_sends_the_commands_as_they_are() {
    for command in [
        "/model",
        "/model sonnet",
        "/effort",
        "/effort max",
        "/ultracode",
        "/fast on",
        "/usage",
        "/cost",
        "/stats",
    ] {
        refused(command);
    }
}

// 「当てはまらない名前や値のときは一覧を開く」
#[cfg(feature = "canary")]
#[test]
fn a_name_or_a_value_that_is_none_of_the_list_opens_it() {
    for (command, list) in [
        ("/model xyz", "model-picker"),
        ("/effort hogehoge", "effort-picker"),
        ("/ultracode maybe", "tools-picker"),
        ("/fast maybe", "tools-picker"),
    ] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({}));
        enter(&root, cx, command);
        assert!(drawn(&root, cx, list), "{command}");
        assert_eq!(written(&root, cx), "", "{command}");
        assert_eq!(error(&root, cx), None, "{command}");
    }
}

// 「そのセッションで使えないものは、吹き出しで言う」: Fast on Sonnet.
#[cfg(feature = "canary")]
#[test]
fn what_the_session_cannot_use_is_said() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({"model": "Sonnet 5.5"}));
    enter(&root, cx, "/fast");
    assert_eq!(
        error(&root, cx).as_deref(),
        Some("いまのモデルでは Fast を使えません。")
    );
    assert!(drawn(&root, cx, "bubble-failed"), "in the bubble over the box");
    assert_eq!(written(&root, cx), "");
    let fast = root.read_with(cx, |root, _| root.detail_ref().unwrap().picks.fast);
    assert_eq!(fast, None);
    // What is done next takes it away.
    enter(&root, cx, "/ultracode");
    assert_eq!(error(&root, cx), None);
    assert!(!drawn(&root, cx, "bubble-failed"));
}

// The send button does as Enter in the box, also while the list it opens is open (a press outside closes that first).
#[cfg(feature = "canary")]
#[test]
fn the_send_button_does_the_command_written() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    for _ in 0..2 {
        root.update(cx, |root, cx| {
            root.message_box(cx)
                .update(cx, |input, cx| input.set_text("/model", cx));
        });
        assert!(drawn(&root, cx, "send"));
        let send = cx.debug_bounds("send").expect("the send button is drawn");
        cx.simulate_click(send.center(), gpui::Modifiers::none());
        assert!(drawn(&root, cx, "model-picker"));
        assert_eq!(written(&root, cx), "");
    }
}

// ↑ in the box brings the command back, as it does what was sent.
#[cfg(feature = "canary")]
#[test]
fn a_command_done_is_in_the_history_of_the_box() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    enter(&root, cx, "/effort max");
    root.read_with(cx, |root, cx| {
        let key = ("m1".to_owned(), "s1".to_owned());
        assert_eq!(
            root.composer.read(cx).prompt_histories[&key].entries(),
            ["/effort max".to_owned()]
        );
    });
}
