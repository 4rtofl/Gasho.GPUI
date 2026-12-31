// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What the agent asks while the person types in a plugin's view (4rtofl/Gasho.GPUI#853, 13): it does not take the keys.

use super::super::part_tests::showing;
use super::super::typing_tests::{self, focus, focused, of, row, typed};
use super::*;

/// The question `id`, of two options.
fn question(id: &str) -> Value {
    json!({"id": id, "toolName": "AskUserQuestion", "input": "{}",
        "questions": [{"question": "どちら？", "options": [{"label": "A"}, {"label": "B"}]}]})
}

/// The agent of s1 asks `request`, over the message box of the pages of its turns.
fn asks(root: &Entity<Root>, request: Value, cx: &mut VisualTestContext) {
    let id = request["id"].as_str().unwrap().to_owned();
    root.update(cx, |root, cx| {
        let session = &mut root.live_mut().unwrap().machines.list[0].sessions[0];
        session.status = serde_json::from_value(json!("waiting")).unwrap();
        session.permission_requests = serde_json::from_value(json!([request])).unwrap();
        let mut transcript = root.detail_mut().unwrap().transcript_mut();
        transcript.turns = serde_json::from_value(json!([{"index": 0, "uuid": "u1", "prompt": "こんにちは"}])).unwrap();
        drop(transcript);
        root.sync_forms(cx);
        cx.notify();
    });
    redraw(root, cx);
    redraw(root, cx);
    assert!(root.read_with(cx, |root, _| root.card_keyed(&id)));
}

/// Whether the keys are on the first option of the question `id`.
fn on_option(root: &Entity<Root>, id: &str, cx: &mut VisualTestContext) -> bool {
    let first = root.read_with(cx, |root, _| {
        let question = root.form(id).unwrap().question.as_ref().unwrap();
        question.choice(0, 0).handle.clone()
    });
    cx.update(|window, _| first.is_focused(window))
}

fn answered(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    root.read_with(cx, |root, _| !root.detail_ref().unwrap().answers.is_empty())
}

/// The agent asks the question p1.
pub(super) fn asks_a_question(root: &Entity<Root>, cx: &mut VisualTestContext) {
    asks(root, question("p1"), cx);
}

/// The person leaves where they typed as p1 came: the keys do not go to its options, and it is not answered. The next
/// question, which finds them in the message box with nothing written, has them.
#[track_caller]
pub(super) fn leaves_unanswered(root: &Entity<Root>, cx: &mut VisualTestContext) {
    assert!(!on_option(root, "p1", cx) && !answered(root, cx));
    cx.update(|window, cx| window.blur(cx));
    redraw(root, cx);
    redraw(root, cx);
    assert!(!on_option(root, "p1", cx));
    cx.simulate_keystrokes("space enter");
    redraw(root, cx);
    assert!(!on_option(root, "p1", cx) && !answered(root, cx));

    root.update_in(cx, |root, window, cx| {
        root.set_value(INPUT, "", cx);
        window.focus(&root.focus(INPUT, cx), cx);
    });
    redraw(root, cx);
    assert!(!on_option(root, "p1", cx));
    asks(root, question("p2"), cx);
    assert!(on_option(root, "p2", cx));
}

/// 4rtofl/Gasho.GPUI#853 (13): a question that comes as a field of a view is typed in leaves the keys there: what is typed
/// next, Space and Enter too, goes on in the field, and does not answer.
#[gpui::test]
fn a_question_does_not_take_the_keys_from_a_view_s_field(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tree = of(&[typing_tests::field("t", json!({"kind": "multiline"})), row(&[0])]);
    let view = showing(&root, &sent, tree, cx);
    focus(&root, &view, "t", cx);
    cx.simulate_keystrokes("a");
    asks_a_question(&root, cx);
    assert!(focused(&view, "t", cx));
    cx.simulate_keystrokes("b space enter c");
    redraw(&root, cx);
    assert!(focused(&view, "t", cx));
    assert_eq!(typed(&view, "t", cx), "ab \nc");
    leaves_unanswered(&root, cx);
}

/// 4rtofl/Gasho.GPUI#853 (13): nor does a permission asked for, whose keys are 1, 2 and 3.
#[gpui::test]
fn a_permission_does_not_take_the_keys_from_a_view_s_field(app: &mut TestAppContext) {
    let (root, cx, sent) = window(app);
    let tree = of(&[typing_tests::field("t", json!({})), row(&[0])]);
    let view = showing(&root, &sent, tree, cx);
    focus(&root, &view, "t", cx);
    asks(&root, json!({"id": "p1", "toolName": "Bash", "input": "npm test"}), cx);
    cx.simulate_keystrokes("1 space 3");
    redraw(&root, cx);
    assert!(focused(&view, "t", cx) && !answered(&root, cx));
    assert_eq!(typed(&view, "t", cx), "1 3");
}
