// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 「Stable のビルドには trial の機能の画面が無く、Canary のビルドにはある」 (4rtofl/Gasho.GPUI#630): one window, on
//! a working server whose gasho-daemon has every trial feature, drawn by each build. Each feature's own tests (beside
//! its code) try it further.

use std::time::Duration;

use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use serde_json::json;

use super::super::parts::window_for_test;
#[cfg(not(feature = "canary"))]
use super::super::session_tabs::{Unread, session_status_dot};
use super::super::tests::root_for_test;
#[cfg(not(feature = "canary"))]
use super::super::theme::{Ping, StatusDot};
use super::super::{INPUT, LaunchPlacement, Root, Route, Screen, ws};

/// A window on the session s1 of m1, whose gasho-daemon pins tabs, switches accounts, keeps messages to send later and
/// Reactions, and switches the model, the effort, Ultracode and Fast; s2 is pinned.
fn window(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    let machine = json!({
        "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.99.0",
        "features": ["model", "effort", "ultracode", "fast", "files"],
        "canPinSessions": true, "canSwitchAccount": true, "canPickAccount": true, "canScheduleMessages": true,
        "canReactions": true, "canAutomations": true, "automations": [],
        "accounts": {"claude": {"accounts": [
            {"id": "home", "status": "available", "email": "home@example.com", "default": true},
            {"id": "work", "status": "available", "email": "work@example.com", "default": false}
        ]}},
        "sessions": [
            {"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle", "account": "home", "startedAt": 1},
            {"sessionId": "s2", "cwd": "/repo", "managed": true, "status": "idle", "pinned": true, "startedAt": 2}
        ]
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
    cx.simulate_resize(size(px(1400.), px(900.)));
    for _ in 0..2 {
        cx.executor().advance_clock(Duration::from_secs(1));
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }
    (root, cx)
}

fn drawn(cx: &mut VisualTestContext, selector: &'static str) -> bool {
    cx.debug_bounds(selector).is_some()
}

/// The ids of the items the open session's 「＋」 has.
fn plus_ids(root: &Entity<Root>, cx: &mut VisualTestContext) -> Vec<&'static str> {
    root.read_with(cx, |root, _| {
        root.plus_items().into_iter().map(|item| item.id).collect()
    })
}

/// Gasho: the message box keeps its attach button and has no button of the tools, the 「＋」 has neither 「メッセージを
/// 予約」 nor 「アカウントを切り替え」, a tab told pinned shows as any other, and the sidebar has 「自動処理」, not the
/// Reactions.
#[cfg(not(feature = "canary"))]
#[test]
fn gasho_has_none_of_the_trial_features() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    assert_eq!(plus_ids(&root, cx), Vec::<&str>::new());
    assert!(!drawn(cx, "plus-menu-button"));
    assert!(drawn(cx, "attach-files"));
    assert!(!drawn(cx, "pick-tools"), "prompt-tools");
    assert!(drawn(cx, "tab-label-s2"), "session-tab-pin: s2 shows as any other tab");
    assert!(drawn(cx, "tab-close-s2"));
    assert!(!drawn(cx, "reactions-heading"), "reactions");
}

/// The route and whether the launch form is open, after `key` is pressed in the message box.
fn after_key(root: &Entity<Root>, cx: &mut VisualTestContext, key: &str) -> (Route, bool) {
    cx.update(|window, cx| root.update(cx, |root, cx| window.focus(&root.focus(INPUT, cx), cx)));
    cx.simulate_keystrokes(key);
    root.update(cx, |root, _| {
        let Screen::Connected(live) = &root.screen else {
            unreachable!("the tests' window is connected")
        };
        (live.route.clone(), live.launcher_at(LaunchPlacement::Modal).is_some())
    })
}

#[cfg(not(feature = "canary"))]
fn on_s1() -> Route {
    Route::Session {
        machine: "m1".into(),
        session_id: "s1".into(),
    }
}

/// Gasho: the keys of tab-shortcuts do what they did, going to no tab, opening no launch form and no settings.
#[cfg(not(feature = "canary"))]
#[test]
fn gasho_has_no_keys_over_the_tabs() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    for key in ["ctrl-tab", "ctrl-shift-tab", "ctrl-2", "ctrl-9", "ctrl-n", "ctrl-,"] {
        assert_eq!(after_key(&root, cx, key), (on_s1(), false), "{key}");
    }
}

/// Gasho Canary: Ctrl+Tab goes to the next tab (s2), and ⌘N opens the launch form.
#[cfg(feature = "canary")]
#[test]
fn gasho_canary_has_keys_over_the_tabs() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let to_s2 = Route::Session {
        machine: "m1".into(),
        session_id: "s2".into(),
    };
    assert_eq!(after_key(&root, cx, "ctrl-tab").0, to_s2);
    assert!(after_key(&root, cx, "ctrl-n").1);
}

/// gasho-hub tells s2 is idle, and then that it waits for an answer: a session waiting as it is first seen owes no
/// bubble.
fn s2_waits(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for s2 in ["idle", "waiting"] {
        let machine = json!({"type": "machine", "machine": {
            "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.99.0",
            "sessions": [
                {"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle", "startedAt": 1},
                {"sessionId": "s2", "cwd": "/repo", "managed": true, "status": s2, "startedAt": 2}
            ]
        }});
        let event = ws::Event::Message(serde_json::from_value(machine).expect("a machine"));
        root.update(cx, |root, cx| root.ws_event(event, cx));
        for _ in 0..4 {
            cx.executor().advance_clock(Duration::from_millis(100));
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
        }
    }
}

/// Gasho: a session that comes to wait has no bubble 「✋質問」 under its tab (tab-question-bubble); its dot pings in
/// amber, as it did.
#[cfg(not(feature = "canary"))]
#[test]
fn gasho_shows_no_bubble_under_a_tab() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    s2_waits(&root, cx);
    assert!(!drawn(cx, "question-bubble-s2"));
    let dot = root.read_with(cx, |root, _| {
        let Screen::Connected(live) = &root.screen else {
            unreachable!("the tests' window is connected")
        };
        let machine = &live.machines.list[0];
        let session = machine.sessions.iter().find(|s| s.session_id == "s2").expect("s2");
        session_status_dot(machine, session, &Unread::of(&live.machines))
    });
    assert!(
        matches!(
            dot,
            StatusDot::Dot {
                ping: Ping::Pinging,
                ..
            }
        ),
        "{dot:?}"
    );
}

/// Gasho Canary: it has the bubble.
#[cfg(feature = "canary")]
#[test]
fn gasho_canary_shows_the_bubble_under_a_tab() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    s2_waits(&root, cx);
    assert!(drawn(cx, "question-bubble-s2"));
}

/// Gasho Canary: the same window has each of them.
#[cfg(feature = "canary")]
#[test]
fn gasho_canary_has_the_trial_features() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    assert_eq!(plus_ids(&root, cx), ["schedule", "switch-account"]);
    assert!(drawn(cx, "plus-menu-button"));
    assert!(drawn(cx, "pick-tools"), "prompt-tools");
    assert!(
        !drawn(cx, "tab-label-s2"),
        "session-tab-pin: pinned, s2 shows its status and agent only"
    );
    assert!(!drawn(cx, "tab-close-s2"));
    assert!(drawn(cx, "reactions-heading"), "reactions");
}

/// Gasho (4rtofl/Gasho.GPUI#661): a zip Claude sent is saved as it is pressed, one the person sent opens nothing, and
/// the file panel only says that it does not show one, of which gasho-hub is asked nothing. (Gasho Canary's Viewer is
/// tried in `file_viewer/tests.rs`.)
#[cfg(not(feature = "canary"))]
#[test]
fn gasho_opens_no_viewer_of_a_file() {
    use gpui::Modifiers;

    use super::super::test_hub::{Server, not_found};

    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    let hub = Server::start(|_| not_found());
    let url = hub.url.clone();
    let redraw = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        for _ in 0..2 {
            root.update(cx, |root, cx| {
                root.parts.conversation.update(cx, |_, cx| cx.notify());
                cx.notify();
            });
            cx.run_until_parked();
        }
    };
    let viewing = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        root.read_with(cx, |root, _| root.detail_ref().expect("the session is open").viewing())
    };
    root.update(cx, |root, _| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.connected.server = url;
        let detail = live.detail.as_mut().expect("the session is open");
        detail.transcript.entries = [
            json!({"uuid": "u", "role": "user", "blocks": [
                {"type": "text", "text": "見て\n@/home/me/gasho/attachments/s1/20261222T123456-1-a.zip"}
            ]}),
            json!({"uuid": "a", "role": "assistant", "blocks": [
                {"type": "tool_use", "id": "t1", "name": "SendUserFile",
                 "sent": {"files": [{"path": "/repo/a.zip", "kind": "file"}]}}
            ]}),
        ]
        .map(|entry| serde_json::from_value(entry).expect("an entry"))
        .to_vec();
        detail.transcript.revision += 1;
    });
    redraw(&root, cx);

    let chip = cx.debug_bounds("attachment-chip").expect("the person's file is drawn");
    cx.simulate_click(chip.center(), Modifiers::none());
    redraw(&root, cx);
    assert!(!viewing(&root, cx));
    assert!(!cx.did_prompt_for_new_path());

    let chip = cx.debug_bounds("sent-file-chip").expect("Claude's file is drawn");
    cx.simulate_click(chip.center(), Modifiers::none());
    redraw(&root, cx);
    assert!(!viewing(&root, cx));
    assert!(cx.did_prompt_for_new_path(), "where to save it is asked");
    cx.simulate_new_path_selection(|_| None);

    root.update(cx, |root, cx| {
        root.open_file("a.zip".into(), cx);
        let file = json!({"path": "a.zip", "size": 4, "mtime": 1, "binary": true, "writable": true});
        root.panel_file_received(serde_json::from_value(file).expect("a file"), cx);
        cx.notify();
    });
    redraw(&root, cx);
    assert!(!viewing(&root, cx));
    assert!(drawn(cx, "panel-content"));
    assert!(!drawn(cx, "panel-file-viewer"));
    assert_eq!(hub.routes(), Vec::<String>::new());
}
