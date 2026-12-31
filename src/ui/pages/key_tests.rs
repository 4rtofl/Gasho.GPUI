// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The buttons of a worktree's page and of the page of a session that is not shown by the keys: Tab comes to them, and
//! Enter presses the one it is at, as gasho-web's.

use gasho_gpui::worktree::{Kept, Remembered};
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use serde_json::json;

use super::super::parts::window_for_test;
use super::super::tab_stops::session_tests::{at, press_and_let_go, redraw, tab_to};
use super::super::tests::root_for_test;
use super::super::{Root, Route, Screen};

/// A window on `route`, m1 running no session, with its worktree /work/docs kept in the sidebar.
fn window(app: &mut TestAppContext, route: Route) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window_for_test(app, |cx| root_for_test("m1", "s1", cx));
    root.update(cx, |root, cx| {
        let kept = Kept {
            worktrees: vec![Remembered {
                machine: "m1".into(),
                path: "/work/docs".into(),
                label: "docs".into(),
                repo: None,
                git: true,
                branch: Some("docs".into()),
                repo_folder: None,
            }],
            parents: Vec::new(),
        };
        let Screen::Connected(live) = &mut root.screen else {
            panic!("expected connected screen");
        };
        live.machines.list =
            serde_json::from_value(json!([{"id": "m1", "name": "box", "connected": true, "sessions": []}])).unwrap();
        live.machines.received = true;
        live.machines.list.keep(kept.clone());
        root.sidebar_view.as_mut(cx).kept = kept;
        if !matches!(route, Route::Session { .. }) {
            root.go(route, cx);
        }
    });
    cx.update(|window, _| window.activate_window());
    cx.simulate_resize(size(px(1400.), px(900.)));
    redraw(&root, cx);
    (root, cx)
}

fn docs() -> Route {
    Route::Worktree {
        machine: "m1".into(),
        path: "/work/docs".into(),
    }
}

fn at_home(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    root.read_with(
        cx,
        |root, _| matches!(&root.screen, Screen::Connected(live) if live.route == Route::Home),
    )
}

fn kept(root: &Entity<Root>, cx: &mut VisualTestContext) -> usize {
    root.read_with(cx, |root, cx| root.sidebar_view.read(cx).kept.worktrees.len())
}

#[gpui::test]
fn enter_goes_home_from_a_worktree_s_page(app: &mut TestAppContext) {
    let (root, cx) = window(app, docs());
    // With the focus on none of its buttons, the keys press none.
    for key in ["enter", "space"] {
        press_and_let_go(&root, cx, key);
        assert!(!at_home(&root, cx), "{key}");
    }
    tab_to(&root, cx, "tabs:worktree-home");
    press_and_let_go(&root, cx, "enter");
    assert!(at_home(&root, cx));
    assert_eq!(kept(&root, cx), 1, "it stays in the sidebar");
}

#[gpui::test]
fn enter_takes_a_worktree_off_the_sidebar_from_its_page(app: &mut TestAppContext) {
    let (root, cx) = window(app, docs());
    tab_to(&root, cx, "tabs:worktree-forget");
    assert_eq!(kept(&root, cx), 1);
    press_and_let_go(&root, cx, "enter");
    assert_eq!(kept(&root, cx), 0);
    assert!(at_home(&root, cx));
    assert_ne!(at(&root, cx), "tabs:worktree-forget", "gone with its page");
}

#[gpui::test]
fn enter_goes_home_from_the_page_of_a_session_not_shown(app: &mut TestAppContext) {
    let session = Route::Session {
        machine: "m1".into(),
        session_id: "s1".into(),
    };
    let (root, cx) = window(app, session);
    tab_to(&root, cx, "tabs:session-home");
    press_and_let_go(&root, cx, "enter");
    assert!(at_home(&root, cx));
}
