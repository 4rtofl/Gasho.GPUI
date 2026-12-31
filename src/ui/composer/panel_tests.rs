// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! While the agent waits for an answer, what it asks is in a panel at the top of the message box's own frame, and the
//! box stays under it to write in (4rtofl/Gasho.Epic#1751). What else on the session's screen says that it waits, and
//! where it says that its working server is offline (4rtofl/Gasho.Epic#1807).

use std::time::Duration;

use gasho_gpui::state::TranscriptEntry;
use gpui::{Bounds, Entity, Modifiers, Pixels, ScrollHandle, TestAppContext, VisualTestContext, point, px, size};
use serde_json::{Value, json};

use super::super::parts::window_for_test;
use super::super::test_hub::ws_hub;
use super::super::tests::{connect_for_test, root_for_test};
use super::super::{Root, Screen};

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
            root.redraw_conversation(cx);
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
        let mut transcript = root.detail_mut().expect("the session is open").transcript_mut();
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
        drop(transcript);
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
    root.read_with(cx, |root, cx| root.message_box(cx).read(cx).text().to_owned())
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
            // Gasho Canary's header leaves the dot of one at work to its tab (4rtofl/Gasho.GPUI#1070).
            let says = state != "header-state" || !cfg!(feature = "canary");
            assert_eq!(drawn(cx, state), says, "{width}: that it works");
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
                for said in ["composer-bubble", state] {
                    assert!(!drawn(cx, said), "paged: {paged}, {width}: {said}");
                }
                let note = bounds(cx, "offline-note");
                assert!(note.bottom() <= box_top(cx), "{note:?}");
            }
        }
    }

    // Its conversation not read yet: in its place.
    let mut app = TestAppContext::single();
    let (root, cx, _) = window(&mut app, 1400., false, json!({}));
    root.update(cx, |root, _| {
        let mut transcript = root.detail_mut().expect("the session is open").transcript_mut();
        transcript.loaded = false;
        transcript.entries = Vec::new();
    });
    change(&root, cx, false, json!({}));
    assert!(drawn(cx, "offline-note"));
}

/// The top of the message box, with what is asked at its top.
#[track_caller]
fn box_top(cx: &mut VisualTestContext) -> Pixels {
    let frame = if drawn(cx, "asking-box") {
        "asking-box"
    } else {
        "message-box"
    };
    bounds(cx, frame).top()
}

/// A window of a computer, and one of a phone.
const SIZES: [(f32, f32); 2] = [(1400., 900.), (390., 844.)];

/// [`window`] of the size `(width, height)`, on a conversation whose reply is much higher than the window, read from
/// its top.
fn long_window(
    app: &mut TestAppContext,
    (width, height): (f32, f32),
    paged: bool,
    state: Value,
) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx, _) = window(app, width, paged, state);
    root.update(cx, |root, _| {
        let mut transcript = root.detail_mut().expect("the session is open").transcript_mut();
        transcript.entries = serde_json::from_value(json!([
            {"uuid": "e0", "role": "user", "blocks": [{"type": "text", "text": "直して"}]},
            {"uuid": "a0", "role": "assistant", "blocks": [
                {"type": "text", "text": "読み返す行です。\n\n".repeat(80)}
            ]}
        ]))
        .expect("entries");
        transcript.revision += 1;
    });
    cx.simulate_resize(size(px(width), px(height)));
    settle(&root, cx);
    (root, cx)
}

/// A turn more in the conversation of [`long_window`], a short one, with the page of the turn before it shown where it
/// is `paged`: the long reply is whole, whatever the session does.
fn another_turn(root: &Entity<Root>, cx: &mut VisualTestContext, paged: bool) {
    root.update(cx, |root, cx| {
        let mut transcript = root.detail_mut().expect("the session is open").transcript_mut();
        let mut more: Vec<TranscriptEntry> = serde_json::from_value(json!([
            {"uuid": "e1", "role": "user", "blocks": [{"type": "text", "text": "次"}]},
            {"uuid": "a1", "role": "assistant", "blocks": [{"type": "text", "text": "調べます。"}]}
        ]))
        .expect("entries");
        transcript.entries.append(&mut more);
        transcript.revision += 1;
        if paged {
            transcript.turns = Some(
                serde_json::from_value(json!([
                    {"index": 0, "uuid": "e0", "prompt": "直して"}, {"index": 2, "uuid": "e1", "prompt": "次"}
                ]))
                .expect("the turns"),
            );
            drop(transcript);
            root.go_page(0, cx);
        }
    });
    settle(root, cx);
}

/// What scrolls the conversation.
fn scroll(root: &Entity<Root>, cx: &mut VisualTestContext, paged: bool) -> ScrollHandle {
    root.read_with(cx, |root, _| {
        let detail = root.detail_ref().expect("the session is open");
        let scroll = if paged { &detail.paging.scroll } else { &detail.scroll };
        scroll.clone()
    })
}

/// The conversation is scrolled down to `y` (at its top, 0), and drawn there.
fn scroll_to(root: &Entity<Root>, cx: &mut VisualTestContext, scroll: &ScrollHandle, y: Pixels) {
    scroll.set_offset(point(px(0.), y));
    settle(root, cx);
}

fn scroll_to_end(root: &Entity<Root>, cx: &mut VisualTestContext, scroll: &ScrollHandle) {
    scroll.scroll_to_bottom();
    settle(root, cx);
}

/// The note is whole over the message box, within the conversation and in its column.
#[track_caller]
fn note_in_sight(cx: &mut VisualTestContext, case: &str) -> Bounds<Pixels> {
    let note = bounds(cx, "offline-note");
    let column = bounds(cx, "composer-column");
    let conversation = bounds(cx, "conversation");
    assert!(note.bottom() <= box_top(cx), "{case}: over the box: {note:?}");
    assert!(
        note.top() > conversation.top() && note.size.height >= px(40.),
        "{case}: whole: {note:?} in {conversation:?}"
    );
    assert_eq!(
        (note.left(), note.right()),
        (column.left(), column.right()),
        "{case}: in the column"
    );
    note
}

// 4rtofl/Gasho.GPUI#924, 完了の条件 1 (`paged`) and 2.
#[test]
fn in_a_conversation_higher_than_the_window_that_the_server_is_offline_is_said_over_the_message_box() {
    for paged in [true, false] {
        for window_size in SIZES {
            for session in [json!({"status": "idle"}), waiting(bash())] {
                let mut app = TestAppContext::single();
                let (root, cx) = long_window(&mut app, window_size, paged, session.clone());
                // While the session is at work, its latest reply is among the steps of its card.
                if session["status"] != "idle" {
                    another_turn(&root, cx, paged);
                }
                change(&root, cx, false, session.clone());
                let case = format!("paged: {paged}, {window_size:?}, {session}");
                let higher = scroll(&root, cx, paged).max_offset().y;
                assert!(higher > px(600.), "{case}: the reply is higher: {higher:?}");
                note_in_sight(cx, &case);
            }
        }
    }
}

// 完了の条件 3.
#[test]
fn the_conversation_stays_where_it_is_read_as_the_server_goes_offline_and_comes_back() {
    for paged in [true, false] {
        for window_size in SIZES {
            // A session at work has its work shown at the end of the conversation while its server is connected.
            for status in ["idle", "busy"] {
                let session = json!({"status": status});
                let mut app = TestAppContext::single();
                let (root, cx) = long_window(&mut app, window_size, paged, session.clone());
                if status == "busy" {
                    another_turn(&root, cx, paged);
                }
                let scroll = scroll(&root, cx, paged);
                scroll_to_end(&root, cx, &scroll);
                let end = scroll.offset().y;
                assert!(
                    end < px(-600.),
                    "paged: {paged}, {window_size:?}, {status}: the reply is higher: {end:?}"
                );
                // The last is near enough to the end for the conversation to follow what comes.
                let mut places = vec![px(0.), px(-300.), end + px(110.)];
                // At its very end, what goes with the work is no longer there to be read.
                if status == "idle" {
                    places.push(end);
                }
                for place in places {
                    let case = format!("paged: {paged}, {window_size:?}, {status}, {place:?} of {end:?}");
                    scroll_to(&root, cx, &scroll, place);
                    assert_eq!(scroll.offset().y, place, "{case}: before");
                    let top = scroll.bounds().top();
                    change(&root, cx, false, session.clone());
                    assert!(drawn(cx, "offline-note"), "{case}");
                    assert_eq!(
                        (scroll.offset().y, scroll.bounds().top()),
                        (place, top),
                        "{case}: offline"
                    );
                    change(&root, cx, true, session.clone());
                    assert!(!drawn(cx, "offline-note"), "{case}");
                    assert_eq!((scroll.offset().y, scroll.bounds().top()), (place, top), "{case}: back");
                }
            }
        }
    }
}

// 完了の条件 4.
#[test]
fn scrolled_to_its_end_the_reply_ends_over_what_says_that_the_server_is_offline() {
    for paged in [true, false] {
        for window_size in SIZES {
            let case = format!("paged: {paged}, {window_size:?}");
            let mut app = TestAppContext::single();
            let (root, cx) = long_window(&mut app, window_size, paged, json!({"status": "idle"}));
            let scroll = scroll(&root, cx, paged);
            // Where the reply ends, by the rows of the conversation, whose last is the room under them.
            let end = |cx: &mut VisualTestContext| {
                if paged {
                    return bounds(cx, "page-turn").bottom();
                }
                let last = scroll.children_count() - 2;
                scroll.bounds_for_item(last).expect("the last row").bottom() + scroll.offset().y
            };
            scroll_to_end(&root, cx, &scroll);
            let over = box_top(cx) - end(cx);
            change(&root, cx, false, json!({"status": "idle"}));
            scroll_to_end(&root, cx, &scroll);
            let note = note_in_sight(cx, &case);
            let left = note.top() - end(cx);
            assert!(left >= px(0.), "{case}: {left:?}");
            assert!(
                (left - over).abs() < px(1.),
                "{case}: as far over it as over the box: {left:?}, {over:?}"
            );
        }
    }
}

// 完了の条件 5.
#[test]
fn that_the_server_is_offline_is_said_in_one_place_however_long_the_conversation_and_wherever_it_is_read() {
    for paged in [true, false] {
        for window_size in SIZES {
            let case = format!("paged: {paged}, {window_size:?}");
            let idle = json!({"status": "idle"});
            let mut app = TestAppContext::single();
            let (root, cx) = long_window(&mut app, window_size, paged, idle.clone());
            change(&root, cx, false, idle.clone());
            let note = note_in_sight(cx, &case);
            // It is not among what scrolls, where there would be another.
            let scroll = scroll(&root, cx, paged);
            scroll_to(&root, cx, &scroll, px(-300.));
            assert_eq!(note_in_sight(cx, &case), note, "{case}: scrolled");
            scroll_to_end(&root, cx, &scroll);
            assert_eq!(note_in_sight(cx, &case), note, "{case}: at the end");

            // A short one, and one with nothing said yet.
            for entries in [
                json!([{"uuid": "e0", "role": "user", "blocks": [{"type": "text", "text": "直して"}]}]),
                json!([]),
            ] {
                root.update(cx, |root, _| {
                    let mut transcript = root.detail_mut().expect("the session is open").transcript_mut();
                    if paged && entries == json!([]) {
                        transcript.turns = Some(Vec::new());
                    }
                    transcript.entries = serde_json::from_value(entries.clone()).expect("entries");
                    transcript.revision += 1;
                });
                settle(&root, cx);
                let short = note_in_sight(cx, &format!("{case}, {entries}"));
                assert_eq!(short.size, note.size, "{case}, {entries}");
            }
        }
    }
}

// What else is over the message box is not under the note, nor over it.
#[test]
fn what_says_that_the_server_is_offline_is_clear_of_the_ways_to_the_latest_and_of_the_bubble() {
    for window_size in SIZES {
        let idle = json!({"status": "idle"});
        let mut app = TestAppContext::single();
        let (root, cx) = long_window(&mut app, window_size, false, idle.clone());
        change(&root, cx, false, idle.clone());
        let note = note_in_sight(cx, "whole");
        let latest = bounds(cx, "to-latest");
        assert!(latest.bottom() <= note.top(), "{latest:?} {note:?}");

        root.update(cx, |root, cx| {
            root.detail_mut().expect("the session is open").error = Some("送れませんでした".into());
            cx.notify();
        });
        settle(&root, cx);
        let (note, bubble) = (note_in_sight(cx, "a bubble"), bounds(cx, "composer-bubble"));
        assert!(note.bottom() <= bubble.top(), "{note:?} {bubble:?}");
        assert!(bubble.bottom() <= box_top(cx), "{bubble:?}");

        let mut app = TestAppContext::single();
        let (root, cx) = long_window(&mut app, window_size, true, idle.clone());
        another_turn(&root, cx, true);
        change(&root, cx, false, idle);
        let (note, pill) = (note_in_sight(cx, "a page before"), bounds(cx, "page-latest"));
        assert!(pill.bottom() <= note.top(), "{pill:?} {note:?}");
        assert_eq!(
            bounds(cx, "session-page").bottom(),
            note.top(),
            "the page stops over the note"
        );
    }
}
