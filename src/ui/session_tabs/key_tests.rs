// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The row of the tabs and the list of the past conversations by the keys, as gasho-web's, whose tabs, their ×, the
//! buttons beside them and the conversations listed are `button`s: Tab comes to them, and Enter and Space press the one
//! it is at.

use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};

use super::super::tab_stops::session_tests::{
    at, hub, press_and_let_go, redraw, round_from_the_box, session, settle, tab, tab_to,
};
use super::super::tests::hub_event;
use super::super::{Popover, Root, Route, Screen};

/// The window of [`session`] on s1, the sessions `ids` running in the same worktree, whose tabs can be closed and whose
/// past conversations can be opened again.
fn window<'a>(app: &'a mut TestAppContext, ids: &[String]) -> (Entity<Root>, &'a mut VisualTestContext) {
    let sessions: Vec<Value> = (ids.iter().enumerate())
        .map(|(i, id)| json!({"sessionId": id, "cwd": "/repo", "managed": true, "status": "idle", "startedAt": i}))
        .collect();
    let (root, cx) = session(app, true, json!([]), json!([]));
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            panic!("expected connected screen");
        };
        live.machines.list = serde_json::from_value(json!([{
            "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.0.0", "canLaunch": true,
            "canResume": true, "sessions": sessions
        }]))
        .unwrap();
        root.sync_forms(cx);
    });
    redraw(&root, cx);
    (root, cx)
}

fn ids(n: usize) -> Vec<String> {
    (1..=n).map(|i| format!("s{i}")).collect()
}

fn opened(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
    root.read_with(cx, |root, _| match &root.screen {
        Screen::Connected(live) => match &live.route {
            Route::Session { session_id, .. } => session_id.clone(),
            other => panic!("no session is open: {other:?}"),
        },
        _ => panic!("expected connected screen"),
    })
}

/// gasho-hub answers `asked` with `result`.
fn answer(root: &Entity<Root>, cx: &mut VisualTestContext, asked: &Value, result: Value) {
    root.update(cx, |root, cx| {
        let answer =
            json!({"type": "command.result", "requestId": asked["requestId"], "machine": "m1", "result": result});
        root.ws_event(hub_event(answer), cx);
    });
    redraw(root, cx);
}

#[gpui::test]
fn tab_goes_through_the_tabs_their_x_and_the_buttons_of_their_row(app: &mut TestAppContext) {
    let (root, cx) = window(app, &ids(2));
    let gone = round_from_the_box(&root, cx, false);
    let row: Vec<&str> = gone.iter().filter_map(|at| at.strip_prefix("tabs:")).collect();
    let expected = [
        "tabs-history",
        "tab-open-s1",
        "tab-close-s1",
        "tab-open-s2",
        "tab-close-s2",
        "tabs-launch",
        "tabs-header",
        // The header's own, in Gasho Canary alone.
        #[cfg(feature = "canary")]
        "header-browser",
        #[cfg(feature = "canary")]
        "meta-files",
    ];
    assert_eq!(row, expected, "{gone:?}");
}

#[gpui::test]
fn enter_opens_the_session_of_the_tab_tab_comes_to(app: &mut TestAppContext) {
    let (root, cx) = window(app, &ids(3));
    tab_to(&root, cx, "tabs:tab-open-s2");
    assert_eq!(opened(&root, cx), "s1", "Tab opens nothing by itself");
    press_and_let_go(&root, cx, "enter");
    assert_eq!(opened(&root, cx), "s2");
    settle(&root, cx);
    assert_eq!(at(&root, cx), "tabs:tab-open-s2", "the tab keeps the keys");
    tab_to(&root, cx, "tabs:tab-open-s3");
    press_and_let_go(&root, cx, "space");
    assert_eq!(opened(&root, cx), "s3");
}

#[gpui::test]
fn enter_presses_the_buttons_of_the_tabs_row_and_no_other(app: &mut TestAppContext) {
    let (root, cx) = window(app, &ids(2));
    let sent = hub(&root, cx, &["session.launch", "session.remove", "session.history"]);
    let header = |root: &Entity<Root>, cx: &mut VisualTestContext| root.read_with(cx, |root, _| root.header_open());
    let open = header(&root, cx);
    // In the message box, none of them is pressed.
    for key in ["enter", "space"] {
        press_and_let_go(&root, cx, key);
        assert_eq!((opened(&root, cx).as_str(), header(&root, cx)), ("s1", open), "{key}");
        assert!(root.read_with(cx, |root, _| root.popover.is_none()), "{key}");
    }
    tab_to(&root, cx, "tabs:tabs-header");
    press_and_let_go(&root, cx, "enter");
    assert_eq!(header(&root, cx), !open);
    press_and_let_go(&root, cx, "space");
    assert_eq!(header(&root, cx), open);

    tab_to(&root, cx, "tabs:tab-close-s2");
    press_and_let_go(&root, cx, "enter");
    let removal = sent();
    assert_eq!(
        (&removal["type"], &removal["sessionId"]),
        (&json!("session.remove"), &json!("s2"))
    );
    assert_eq!(opened(&root, cx), "s1", "the tab is not opened with its ×");

    tab_to(&root, cx, "tabs:tabs-launch");
    press_and_let_go(&root, cx, "enter");
    let launch = sent();
    assert_eq!(
        (&launch["type"], &launch["cwd"]),
        (&json!("session.launch"), &json!("/repo"))
    );
}

// A browser scrolls to what Tab comes to: the tabs of a row wider than the window, sideways.
#[gpui::test]
fn tab_brings_the_tabs_out_of_view_into_it(app: &mut TestAppContext) {
    let (root, cx) = window(app, &ids(16));
    cx.simulate_resize(size(px(900.), px(900.)));
    settle(&root, cx);
    let row = cx.debug_bounds("tabs").expect("the row of the tabs");
    let last = |cx: &mut VisualTestContext| cx.debug_bounds("tab-s16").expect("the tab is laid out");
    assert!(last(cx).right() > row.right(), "out of view at first");
    tab_to(&root, cx, "tabs:tab-open-s16");
    redraw(&root, cx);
    let shown = cx.debug_bounds("tab-label-s16").expect("its name");
    assert!(
        shown.left() >= row.left() && shown.right() <= row.right(),
        "{shown:?} in {row:?}"
    );
    // Back to the first, over all of them.
    for _ in 0..60 {
        if at(&root, cx) == "tabs:tab-open-s1" {
            break;
        }
        tab(&root, cx, true);
    }
    redraw(&root, cx);
    let shown = cx.debug_bounds("tab-label-s1").expect("its name");
    assert!(
        shown.left() >= row.left() && shown.right() <= row.right(),
        "{shown:?} in {row:?}"
    );
}

// gasho-web's popover (Radix's): opened by its button, it takes the focus, Tab goes round what is in it, and Enter on a
// conversation opens it again.
#[gpui::test]
fn the_past_conversations_open_again_by_the_keys_alone(app: &mut TestAppContext) {
    let (root, cx) = window(app, &ids(1));
    let sent = hub(&root, cx, &["session.history", "session.resume"]);
    tab_to(&root, cx, "tabs:tabs-history");
    press_and_let_go(&root, cx, "enter");
    assert_eq!(root.read_with(cx, |root, _| root.popover), Some(Popover::History));
    let asked = sent();
    assert_eq!(asked["type"], json!("session.history"));
    settle(&root, cx);
    assert_eq!(at(&root, cx), "history:history-popover", "nothing in it to come to yet");
    tab(&root, cx, false);
    assert_eq!(at(&root, cx), "history:history-popover", "Tab does not leave it");

    let past = |id: &str| json!({"sessionId": id, "title": id, "cwd": "/repo", "lastActivityAt": 1});
    answer(
        &root,
        cx,
        &asked,
        json!({"ok": true, "history": [past("c1"), past("c2"), past("c3")]}),
    );
    let mut gone = Vec::new();
    for _ in 0..4 {
        tab(&root, cx, false);
        gone.push(at(&root, cx));
    }
    let row = |id: &str| format!("history:history-{id}");
    assert_eq!(
        gone,
        [row("c1"), row("c2"), row("c3"), row("c1")],
        "round the list alone"
    );
    tab(&root, cx, true);
    tab(&root, cx, true);
    assert_eq!(at(&root, cx), row("c2"));

    press_and_let_go(&root, cx, "enter");
    let resumed = sent();
    assert_eq!(
        (&resumed["type"], &resumed["sessionId"]),
        (&json!("session.resume"), &json!("c2"))
    );
    settle(&root, cx);
    assert_eq!(
        at(&root, cx),
        "history:history-popover",
        "no row can be pressed meanwhile"
    );
    answer(&root, cx, &resumed, json!({"ok": true, "sessionId": "s9"}));
    assert_eq!(opened(&root, cx), "s9");
    assert_eq!(root.read_with(cx, |root, _| root.popover), None);
}

// A list longer than its place is scrolled to the conversation Tab comes to.
#[gpui::test]
fn tab_brings_the_past_conversations_out_of_view_into_it(app: &mut TestAppContext) {
    let (root, cx) = window(app, &ids(1));
    let sent = hub(&root, cx, &["session.history"]);
    tab_to(&root, cx, "tabs:tabs-history");
    press_and_let_go(&root, cx, "enter");
    let past: Vec<Value> = (0..30)
        .map(|i| json!({"sessionId": format!("c{i}"), "title": "会話", "cwd": "/repo", "lastActivityAt": 1}))
        .collect();
    answer(&root, cx, &sent(), json!({"ok": true, "history": past}));
    settle(&root, cx);
    let list = cx.debug_bounds("history-list").expect("the list");
    for i in 0..30 {
        tab(&root, cx, false);
        assert_eq!(at(&root, cx), format!("history:history-c{i}"));
    }
    redraw(&root, cx);
    let last = cx.debug_bounds("history-c29").expect("the last");
    assert!(
        last.top() >= list.top() && last.bottom() <= list.bottom(),
        "{last:?} in {list:?}"
    );
}

#[gpui::test]
fn esc_closes_the_past_conversations_and_gives_their_button_the_keys_back(app: &mut TestAppContext) {
    let (root, cx) = window(app, &ids(1));
    let sent = hub(&root, cx, &["session.history"]);
    tab_to(&root, cx, "tabs:tabs-history");
    press_and_let_go(&root, cx, "space");
    let past = json!([{"sessionId": "c1", "title": "会話", "cwd": "/repo", "lastActivityAt": 1}]);
    answer(&root, cx, &sent(), json!({"ok": true, "history": past}));
    tab(&root, cx, false);
    assert_eq!(at(&root, cx), "history:history-c1");
    press_and_let_go(&root, cx, "escape");
    assert_eq!(root.read_with(cx, |root, _| root.popover), None);
    settle(&root, cx);
    assert_eq!(at(&root, cx), "tabs:tabs-history");
    assert_eq!(opened(&root, cx), "s1", "nothing was opened");
}
