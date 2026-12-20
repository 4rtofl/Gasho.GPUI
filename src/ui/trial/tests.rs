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
use super::super::tests::root_for_test;
use super::super::{Root, Screen};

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
    assert!(!drawn(cx, "tools-picker"), "prompt-tools");
    assert!(drawn(cx, "tab-label-s2"), "session-tab-pin: s2 shows as any other tab");
    assert!(drawn(cx, "tab-close-s2"));
    assert!(!drawn(cx, "reactions-heading"), "reactions");
}

/// Gasho Canary: the same window has each of them.
#[cfg(feature = "canary")]
#[test]
fn gasho_canary_has_the_trial_features() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app);
    assert_eq!(plus_ids(&root, cx), ["schedule", "switch-account"]);
    assert!(drawn(cx, "plus-menu-button"));
    assert!(drawn(cx, "tools-picker"), "prompt-tools");
    assert!(
        !drawn(cx, "tab-label-s2"),
        "session-tab-pin: pinned, s2 shows its status and agent only"
    );
    assert!(!drawn(cx, "tab-close-s2"));
    assert!(drawn(cx, "reactions-heading"), "reactions");
}
