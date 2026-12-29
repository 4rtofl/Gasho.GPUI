// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A terminal beside the conversation and one in a plugin's view, open at once (4rtofl/Gasho.Epic#2030): neither takes,
//! nor closes, what gasho-hub answers the other.

use super::super::super::builtin_plugins::TERMINAL_TEST;
use super::super::super::{terminal, trial};
use super::super::embed_tests::{embedding, next, on_session};
use super::super::part_tests::{of, showing};
use super::*;

/// What `terminal` shows.
fn shown(terminal: &Entity<terminal::Panel>, cx: &mut VisualTestContext) -> String {
    let shown = terminal.read_with(cx, |panel, cx| panel.shown(cx));
    shown.trim_end().to_owned()
}

/// Both waiting for their answers: the one beside the conversation (of s1) and the view's (of s2), and what each was asked
/// for as.
struct Both {
    beside: Entity<terminal::Panel>,
    in_view: Entity<terminal::Panel>,
    requests: [Value; 2],
}

fn both(root: &Entity<Root>, sent: &impl Fn() -> Option<Value>, cx: &mut VisualTestContext) -> Both {
    root.update_in(cx, |root, window, cx| {
        let test = json!({"id": TERMINAL_TEST.id(), "enabled": true, "manifest": {"id": TERMINAL_TEST.id(),
            "name": "端末", "version": "1.0.0", "api": TERMINAL_TEST.api(), "permissions": ["terminal"]}});
        let plugins = &mut root.live_mut().unwrap().machines.plugins;
        plugins.push(serde_json::from_value(test).unwrap());
        root.open_terminal(TERMINAL_TEST, window, cx);
    });
    redraw(root, cx);
    let beside_request = next(sent, "terminal.open");
    assert_eq!(beside_request["sessionId"], "s1");
    showing(root, sent, of(&[on_session("t", "terminal", "s2")]), cx);
    let view_request = next(sent, "terminal.open");
    assert_eq!(view_request["sessionId"], "s2");
    assert_ne!(beside_request["requestId"], view_request["requestId"]);
    let (beside, in_view) = root.read_with(cx, |root, cx| {
        let beside = root.dock.read(cx).terminal.clone().expect("beside the conversation");
        let in_view = trial::plugin_terminals(root).next().expect("in the view").0.clone();
        (beside, in_view)
    });
    Both {
        beside,
        in_view,
        requests: [beside_request, view_request],
    }
}

fn answers(root: &Entity<Root>, request: &Value, terminal: &str, cx: &mut VisualTestContext) {
    let opened = json!({"type": "terminal.opened", "requestId": request["requestId"], "machine": "m1",
        "terminal": terminal});
    says(root, opened, cx);
    says(
        root,
        json!({"type": "terminal.output", "terminal": terminal, "data": terminal}),
        cx,
    );
}

// 完了の条件 2: whichever is answered first.
#[gpui::test]
fn each_terminal_takes_its_own_answer_and_closes_none(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let Both {
        beside,
        in_view,
        requests: [first, second],
    } = both(&root, &sent, cx);
    answers(&root, &second, "view", cx);
    assert_eq!(
        (shown(&beside, cx).as_str(), shown(&in_view, cx).as_str()),
        ("", "view")
    );
    answers(&root, &first, "beside", cx);
    assert_eq!(
        (shown(&beside, cx).as_str(), shown(&in_view, cx).as_str()),
        ("beside", "view")
    );
    assert_eq!(sent(), None, "none is closed");
}

// 完了の条件 2: the terminal beside the conversation closed and opened again, with the view's still waiting.
#[gpui::test]
fn the_late_answer_to_one_closes_it_and_leaves_the_other(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let Both {
        in_view,
        requests: [first, second],
        ..
    } = both(&root, &sent, cx);
    root.update(cx, |root, cx| root.close_panel(cx));
    redraw(&root, cx);
    answers(&root, &first, "late", cx);
    assert_eq!(next(&sent, "terminal.close")["terminal"], "late");
    answers(&root, &second, "view", cx);
    assert_eq!(shown(&in_view, cx), "view");
    assert_eq!(sent(), None);
}

// 完了の条件 2: the view closed before its answer.
#[gpui::test]
fn the_late_answer_to_the_view_s_leaves_the_one_beside_the_conversation(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let Both {
        beside,
        requests: [first, second],
        ..
    } = both(&root, &sent, cx);
    answers(&root, &first, "beside", cx);
    assert!(root.update(cx, |root, cx| root.close_bubble(cx)));
    redraw(&root, cx);
    answers(&root, &second, "late", cx);
    assert_eq!(next(&sent, "terminal.close")["terminal"], "late");
    assert_eq!(shown(&beside, cx), "beside");
    assert_eq!(sent(), None);
}
