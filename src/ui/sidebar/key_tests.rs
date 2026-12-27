// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The sidebar by the keys, as gasho-web's, whose rows, headings and the buttons beside them are `button`s: Tab comes to
//! them, Enter and Space press the one it is at, and Alt+↑↓ moves the row or heading it is at.

use gasho_gpui::worktree;
use gasho_gpui::worktree::grouping::Grouping;
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};

use super::super::tab_stops::session_tests::{
    at, hub, press_and_let_go, redraw, round_from_the_box, session, settle, tab, tab_to,
};
use super::super::test_hub::temp_dir;
use super::super::{INPUT, Root, Route, Screen, trial};

/// The window of [`session`] on s1, which runs in /r1 of m1. s2 runs in /r1-wt, a worktree started from /r1, and s3 in
/// /r2, another repository, all of them listed in the sidebar as `grouping` has them.
fn window(app: &mut TestAppContext, grouping: Grouping) -> (Entity<Root>, &mut VisualTestContext) {
    let session_of = |id: &str, path: &str, repo: &str, last: f64| {
        json!({"sessionId": id, "managed": true, "cwd": path, "status": "idle", "lastActivityAt": last,
            "worktree": {"path": path, "repo": repo, "branch": id}})
    };
    let mut child = session_of("s2", "/r1-wt", "/r1", 250.);
    child["launchedBy"] = json!({"sessionId": "s1", "cwd": "/r1"});
    let sessions = json!([
        session_of("s1", "/r1", "/r1", 300.),
        child,
        session_of("s3", "/r2", "/r2", 200.)
    ]);
    listing(app, grouping, sessions)
}

/// The window of [`session`] on s1, m1 running `sessions`, their worktrees listed as `grouping` has them.
fn listing(app: &mut TestAppContext, grouping: Grouping, sessions: Value) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = session(app, true, json!([]), json!([]));
    root.update(cx, |root, cx| {
        // How the sidebar is left is kept in a file of the test's own.
        let path = temp_dir("sidebar-keys").join("gpui.json");
        let paired = json!({"server": "http://127.0.0.1:7742", "deviceId": "dev", "token": "tok", "name": "test"});
        std::fs::write(&path, paired.to_string()).unwrap();
        root.path = Ok(path);
        root.sidebar_view.as_mut(cx).grouping = grouping;
        let Screen::Connected(live) = &mut root.screen else {
            panic!("expected connected screen");
        };
        live.machines.list = serde_json::from_value(json!([
            {"id": "m1", "name": "box", "connected": true, "canLaunch": true, "sessions": sessions}
        ]))
        .unwrap();
        root.sync_forms(cx);
    });
    redraw(&root, cx);
    (root, cx)
}

fn row(path: &str) -> String {
    format!("sidebar:worktree-{}", worktree::key("m1", path))
}

fn route(root: &Entity<Root>, cx: &mut VisualTestContext) -> Route {
    root.read_with(cx, |root, _| match &root.screen {
        Screen::Connected(live) => live.route.clone(),
        _ => panic!("expected connected screen"),
    })
}

fn opened(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
    match route(root, cx) {
        Route::Session { session_id, .. } => session_id,
        other => panic!("no session is open: {other:?}"),
    }
}

/// The ids of the headings, from the top.
fn headings(root: &Entity<Root>, cx: &mut VisualTestContext) -> Vec<String> {
    root.read_with(cx, |root, cx| match &root.screen {
        Screen::Connected(live) => root.lists(live, cx).groups.iter().map(|g| g.id.clone()).collect(),
        _ => panic!("expected connected screen"),
    })
}

/// The paths of the worktrees, as the list ungrouped has them.
fn paths(root: &Entity<Root>, cx: &mut VisualTestContext) -> Vec<String> {
    root.read_with(cx, |root, cx| match &root.screen {
        Screen::Connected(live) => root.arranged(live, cx).into_iter().map(|e| e.path).collect(),
        _ => panic!("expected connected screen"),
    })
}

/// The sidebar's controls among where Tab went, besides its pages and the Reactions.
fn listed(gone: &[String]) -> Vec<&str> {
    gone.iter()
        .filter_map(|at| at.strip_prefix("sidebar:"))
        .filter(|id| !id.starts_with("nav-") && !id.starts_with("reactions-"))
        .collect()
}

/// The button beside the worktrees' title that brings a repository in.
const ADD: &str = if cfg!(feature = "canary") {
    "repo-add"
} else {
    "repo-clone"
};

// gasho-web's page: from the session, Tab goes on through the sidebar in the order it shows, and comes back.
#[gpui::test]
fn tab_goes_through_the_sidebar_s_rows_headings_and_the_buttons_beside_them(app: &mut TestAppContext) {
    let (root, cx) = window(app, Grouping::Repo);
    let groups = headings(&root, cx);
    let [one, two] = groups.as_slice() else {
        panic!("a heading for each repository: {groups:?}");
    };
    let key = |path: &str| worktree::key("m1", path);
    let expected = [
        "repo-filter".to_owned(),
        ADD.to_owned(),
        format!("group-{one}"),
        format!("group-launch-{one}"),
        format!("worktree-{}", key("/r1")),
        format!("fold-{}", key("/r1")),
        format!("worktree-{}", key("/r1-wt")),
        format!("group-{two}"),
        format!("group-launch-{two}"),
        format!("worktree-{}", key("/r2")),
        "sidebar-accounts".to_owned(),
    ];
    let gone = round_from_the_box(&root, cx, false);
    assert_eq!(listed(&gone), expected, "{gone:?}");
    let place = |id: &str| gone.iter().position(|at| at == id);
    let (home, settings) = (place("sidebar:nav-home"), place("sidebar:nav-settings"));
    assert!(home.is_some() && home < settings, "{gone:?}");
    assert!(
        settings < place("sidebar:repo-filter"),
        "the pages are over the list: {gone:?}"
    );

    let mut back = round_from_the_box(&root, cx, true);
    back.reverse();
    assert_eq!(back, gone, "Shift+Tab goes the other way");
}

// Folded to its icons, the sidebar has its rows alone: the buttons beside a heading and a row are gone with its text.
#[gpui::test]
fn tab_goes_through_the_rows_of_the_sidebar_folded_to_its_icons(app: &mut TestAppContext) {
    let (root, cx) = window(app, Grouping::Repo);
    root.update(cx, |root, _| root.sidebar.collapsed = true);
    redraw(&root, cx);
    let gone = round_from_the_box(&root, cx, false);
    let rows = ["/r1", "/r1-wt", "/r2"].map(|path| format!("worktree-{}", worktree::key("m1", path)));
    let expected: Vec<&str> = rows.iter().map(String::as_str).chain(["sidebar-accounts"]).collect();
    assert_eq!(listed(&gone), expected, "{gone:?}");
}

#[gpui::test]
fn enter_opens_the_worktree_or_the_page_of_the_row_tab_comes_to(app: &mut TestAppContext) {
    let (root, cx) = window(app, Grouping::Repo);
    tab_to(&root, cx, &row("/r2"));
    assert_eq!(opened(&root, cx), "s1", "Tab opens nothing by itself");
    press_and_let_go(&root, cx, "enter");
    assert_eq!(opened(&root, cx), "s3");
    settle(&root, cx);
    assert_eq!(at(&root, cx), row("/r2"), "the row keeps the keys");
    tab_to(&root, cx, &row("/r1-wt"));
    press_and_let_go(&root, cx, "space");
    assert_eq!(opened(&root, cx), "s2");

    tab_to(&root, cx, "sidebar:nav-settings");
    press_and_let_go(&root, cx, "enter");
    assert!(root.read_with(cx, |root, _| trial::settings_shown(root)));
}

#[gpui::test]
fn enter_folds_a_heading_and_what_is_nested_and_starts_a_session_from_the_button_beside_it(app: &mut TestAppContext) {
    let (root, cx) = window(app, Grouping::Repo);
    let launched = hub(&root, cx, &["session.launch"]);
    let groups = headings(&root, cx);
    let folded = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        root.read_with(cx, |root, cx| {
            root.sidebar_view
                .read(cx)
                .folded_groups
                .get(&Grouping::Repo)
                .cloned()
                .unwrap_or_default()
        })
    };
    let heading = format!("sidebar:group-{}", groups[1]);
    tab_to(&root, cx, &heading);
    press_and_let_go(&root, cx, "enter");
    assert_eq!(folded(&root, cx), [groups[1].clone()]);
    assert_eq!(at(&root, cx), heading, "the heading keeps the keys");
    press_and_let_go(&root, cx, "space");
    assert!(folded(&root, cx).is_empty(), "unfolded again");

    let fold = format!("sidebar:fold-{}", worktree::key("m1", "/r1"));
    tab_to(&root, cx, &fold);
    press_and_let_go(&root, cx, "enter");
    let nested = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        root.read_with(cx, |root, cx| root.sidebar_view.read(cx).folded.len())
    };
    assert_eq!(nested(&root, cx), 1);
    assert_eq!(opened(&root, cx), "s1", "its row is not opened with it");
    press_and_let_go(&root, cx, "enter");
    assert_eq!(nested(&root, cx), 0);

    tab_to(&root, cx, &format!("sidebar:group-launch-{}", groups[1]));
    press_and_let_go(&root, cx, "enter");
    assert_eq!(launched()["cwd"], json!("/r2"));
    assert!(folded(&root, cx).is_empty(), "its heading is not folded with it");
}

// Radix's `DropdownMenu`, opened by a key: its first item is highlighted, and Esc gives its button the focus back.
#[gpui::test]
fn enter_opens_the_filter_s_menu_and_esc_gives_its_button_the_keys_back(app: &mut TestAppContext) {
    let (root, cx) = window(app, Grouping::Repo);
    let menu = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        root.read_with(cx, |root, cx| {
            (
                root.sidebar_view.read(cx).filter_open,
                root.sidebar_view.read(cx).filter_highlight,
            )
        })
    };
    tab_to(&root, cx, "sidebar:repo-filter");
    press_and_let_go(&root, cx, "enter");
    assert_eq!(menu(&root, cx), (true, Some(0)));
    tab(&root, cx, false);
    assert_eq!(menu(&root, cx), (true, Some(0)), "Tab does not leave it");
    press_and_let_go(&root, cx, "down");
    assert_eq!(menu(&root, cx), (true, Some(1)), "the arrows go through it");
    press_and_let_go(&root, cx, "escape");
    assert!(!menu(&root, cx).0);
    settle(&root, cx);
    assert_eq!(at(&root, cx), "sidebar:repo-filter");
}

#[gpui::test]
fn enter_and_space_press_no_button_of_the_sidebar_without_the_focus(app: &mut TestAppContext) {
    let (root, cx) = window(app, Grouping::Repo);
    let left = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        root.read_with(cx, |root, cx| {
            (
                root.sidebar_view.read(cx).folded_groups.is_empty() && root.sidebar_view.read(cx).folded.is_empty(),
                root.sidebar_view.read(cx).menu_open()
                    || root.accounts_page(cx).open
                    || root.modal_open(cx)
                    || root.popover.is_some(),
            )
        })
    };
    // In the message box, then on one of the rows: no other is pressed.
    for key in ["enter", "space"] {
        press_and_let_go(&root, cx, key);
        assert_eq!(opened(&root, cx), "s1", "{key}");
        assert_eq!(left(&root, cx), (true, false), "{key}");
    }
    tab_to(&root, cx, &row("/r2"));
    for key in ["enter", "space"] {
        press_and_let_go(&root, cx, key);
        assert_eq!(opened(&root, cx), "s3", "{key}");
        assert_eq!(left(&root, cx), (true, false), "{key}");
    }
}

// gasho-web's `moveByKey`: the row or the heading with the focus moves, and keeps it.
#[gpui::test]
fn alt_up_and_down_move_the_row_tab_comes_to(app: &mut TestAppContext) {
    let (root, cx) = window(app, Grouping::Flat);
    assert_eq!(paths(&root, cx).first().map(String::as_str), Some("/r1"));
    tab_to(&root, cx, &row("/r2"));
    press_and_let_go(&root, cx, "alt-up");
    assert_eq!(paths(&root, cx).first().map(String::as_str), Some("/r2"));
    assert_eq!(at(&root, cx), row("/r2"));
    press_and_let_go(&root, cx, "alt-up");
    assert_eq!(
        paths(&root, cx).first().map(String::as_str),
        Some("/r2"),
        "already the first"
    );
    press_and_let_go(&root, cx, "alt-down");
    assert_eq!(paths(&root, cx).first().map(String::as_str), Some("/r1"));
    assert_eq!(opened(&root, cx), "s1", "moved, not opened");
}

#[gpui::test]
fn alt_up_and_down_move_the_heading_tab_comes_to(app: &mut TestAppContext) {
    let (root, cx) = window(app, Grouping::Repo);
    let before = headings(&root, cx);
    let heading = format!("sidebar:group-{}", before[1]);
    tab_to(&root, cx, &heading);
    press_and_let_go(&root, cx, "alt-up");
    assert_eq!(headings(&root, cx), [before[1].clone(), before[0].clone()]);
    assert_eq!(at(&root, cx), heading);
    press_and_let_go(&root, cx, "alt-down");
    assert_eq!(headings(&root, cx), before);
}

// The mouse, as before: a row pressed opens it, and the message box keeps the keys.
#[gpui::test]
fn a_row_pressed_with_the_mouse_opens_once_and_leaves_the_message_box_the_keys(app: &mut TestAppContext) {
    let (root, cx) = window(app, Grouping::Repo);
    let before = at(&root, cx);
    let selector: &'static str = format!("worktree-{}", worktree::key("m1", "/r2")).leak();
    let at_row = cx.debug_bounds(selector).expect("the row is drawn").center();
    cx.simulate_click(at_row, gpui::Modifiers::none());
    settle(&root, cx);
    assert_eq!(opened(&root, cx), "s3");
    assert_eq!(at(&root, cx), before);
}

// A browser scrolls to what Tab comes to: each row of a list longer than the window, one after another. In a low window
// the list scrolls with what is over it.
#[gpui::test]
fn tab_brings_the_rows_out_of_view_into_it(app: &mut TestAppContext) {
    let sessions: Vec<Value> = (0..20)
        .map(|i| {
            json!({"sessionId": format!("s{}", i + 1), "managed": true, "cwd": format!("/w{i:02}"), "status": "idle",
                "lastActivityAt": 1000. - f64::from(i)})
        })
        .collect();
    let (root, cx) = listing(app, Grouping::Flat, json!(sessions));
    let bounds = |cx: &mut VisualTestContext, i: usize| {
        let selector = format!("sortable-{}", worktree::key("m1", &format!("/w{i:02}"))).leak();
        cx.debug_bounds(selector).expect("the row is drawn")
    };
    for (height, scrolls) in [(700., "worktrees"), (360., "sidebar-list")] {
        cx.simulate_resize(size(px(1400.), px(height)));
        redraw(&root, cx);
        let view = cx.debug_bounds(scrolls).expect("what scrolls");
        assert!(
            bounds(cx, 19).bottom() > view.bottom(),
            "the last is out of view at first"
        );
        tab_to(&root, cx, &row("/w00"));
        for i in 1..20 {
            tab(&root, cx, false);
            assert_eq!(at(&root, cx), row(&format!("/w{i:02}")));
            redraw(&root, cx);
            let shown = bounds(cx, i);
            assert!(
                shown.top() >= view.top() && shown.bottom() <= view.bottom(),
                "{i}: {shown:?} in {view:?}"
            );
        }
        for i in (0..19).rev() {
            tab(&root, cx, true);
            assert_eq!(at(&root, cx), row(&format!("/w{i:02}")));
        }
        redraw(&root, cx);
        assert!(bounds(cx, 0).top() >= view.top(), "back at the top");
    }
}

/// The button of a narrow window's top bar that opens the sidebar.
const OPENER: &str = "sidebar:sidebar-open";

fn drawer(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    root.read_with(cx, |root, _| root.sidebar.drawer)
}

/// The window 600 wide, whose sidebar opens over the page.
fn narrowed(root: &Entity<Root>, cx: &mut VisualTestContext) {
    cx.simulate_resize(size(px(600.), px(900.)));
    settle(root, cx);
}

// gasho-web's `SidebarTrigger` is a `button`, the first of a narrow window's page: Tab goes on from it.
#[gpui::test]
fn tab_goes_on_from_the_button_that_opens_the_sidebar_of_a_narrow_window(app: &mut TestAppContext) {
    let (root, cx) = window(app, Grouping::Flat);
    // Gasho Canary's settings are over the page, and hold Tab.
    let (page, stops) = if trial::SETTINGS_MODAL {
        (Route::Devices, "devices:")
    } else {
        (Route::Settings, "settings:")
    };
    root.update(cx, |root, cx| root.go(page, cx));
    narrowed(&root, cx);
    let before = at(&root, cx);
    tab(&root, cx, false);
    assert_eq!(at(&root, cx), OPENER);
    tab(&root, cx, false);
    let next = at(&root, cx);
    assert!(next.starts_with(stops), "{next}");
    tab(&root, cx, true);
    assert_eq!(at(&root, cx), OPENER);

    // Beside the page again, the sidebar has no such button: the window has the keys.
    cx.simulate_resize(size(px(1400.), px(900.)));
    settle(&root, cx);
    assert_eq!(at(&root, cx), before);
}

#[gpui::test]
fn tab_goes_round_a_narrow_window_s_session_past_the_button_that_opens_the_sidebar(app: &mut TestAppContext) {
    let entries = json!([
        {"uuid": "u1", "role": "user", "blocks": [{"type": "text", "text": "直して"}]},
        {"uuid": "a1", "role": "assistant", "blocks": [
            {"type": "text", "text": "直しました。\n\n```rust\nfn main() {}\n```"}
        ]}
    ]);
    let (root, cx) = session(app, true, entries, json!([]));
    narrowed(&root, cx);
    let gone = round_from_the_box(&root, cx, false);
    let opener = gone.iter().position(|at| at == OPENER);
    let after = &gone[opener.unwrap_or_else(|| panic!("not in {gone:?}"))..];
    assert!(after.iter().any(|at| at.starts_with("session:")), "{gone:?}");
    let mut back = round_from_the_box(&root, cx, true);
    back.reverse();
    assert_eq!(back, gone);

    let message = at(&root, cx);
    tab_to(&root, cx, OPENER);
    cx.simulate_resize(size(px(1400.), px(900.)));
    settle(&root, cx);
    assert_eq!(at(&root, cx), message, "the button is gone");
}

// Open, the sidebar leaves the keys where it did before Tab came to its button.
#[gpui::test]
fn enter_on_the_button_that_opens_the_sidebar_opens_it_as_a_click_does(app: &mut TestAppContext) {
    let (root, cx) = window(app, Grouping::Flat);
    narrowed(&root, cx);
    let message = at(&root, cx);
    for key in ["enter", "space"] {
        press_and_let_go(&root, cx, key);
        assert!(!drawer(&root, cx), "{key} in the message box");
    }
    // Where Tab goes while it is open, and Esc closes it.
    let gone = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        assert!(drawer(root, cx));
        settle(root, cx);
        assert_eq!(at(root, cx), message);
        let gone: Vec<String> = (0..4)
            .map(|_| {
                tab(root, cx, false);
                at(root, cx)
            })
            .collect();
        assert!(!gone.iter().any(|at| at == OPENER), "{gone:?}");
        cx.simulate_keystrokes("escape");
        settle(root, cx);
        assert!(!drawer(root, cx), "Esc");
        gone
    };
    root.update(cx, |root, cx| root.open_drawer(cx));
    let opened = gone(&root, cx);
    for key in ["enter", "space"] {
        let message = root.read_with(cx, |root, cx| root.focus(INPUT, cx));
        cx.update(|window, cx| window.focus(&message, cx));
        settle(&root, cx);
        tab_to(&root, cx, OPENER);
        press_and_let_go(&root, cx, key);
        assert_eq!(gone(&root, cx), opened, "{key}");
    }
}
