// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The header over a session in Gasho Canary (4rtofl/Gasho.GPUI#1070): one row of 44px. The buttons of the plugins'
//! panels in it are tested in `plugin_view/tests/header.rs`.

use std::sync::Arc;

use gasho_gpui::i18n;
use gasho_gpui::state::{HubToClient, MachineHookEvent};
use gpui::{Bounds, Entity, Pixels, TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};

use super::super::detail::layer_tests::Written;
use super::super::parts::window_for_test;
use super::super::tests::root_for_test;
use super::super::tooltip::said_over;
use super::super::{Root, Screen};

/// A window on s1 of m1, at work in /home/a/repo, `session` and `machine` besides.
fn window(app: &mut TestAppContext, session: Value, machine: Value) -> (Entity<Root>, &mut VisualTestContext) {
    let mut s1 = json!({"sessionId": "s1", "cwd": "/home/a/repo", "managed": true, "status": "busy",
        "lastActivityAt": 1, "costUSD": 1.84});
    s1.as_object_mut().unwrap().extend(session.as_object().unwrap().clone());
    let mut m1 = json!({"id": "m1", "name": "box", "connected": true, "daemonVersion": "1.0.0", "sessions": [s1]});
    m1.as_object_mut().unwrap().extend(machine.as_object().unwrap().clone());
    let (root, cx) = window_for_test(app, move |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = vec![serde_json::from_value(m1).unwrap()].into();
        root
    });
    resize(&root, 1400., cx);
    (root, cx)
}

fn resize(root: &Entity<Root>, width: f32, cx: &mut VisualTestContext) {
    cx.simulate_resize(size(px(width), px(900.)));
    root.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
}

fn on_github() -> Value {
    json!({"gitBranch": "feat/a", "github": {"owner": "o", "name": "repo", "url": "https://github.com/o/repo"}})
}

/// Coming back, which the header says in words.
fn coming_back() -> Value {
    let mut session = on_github();
    session["status"] = json!("idle");
    session["hibernation"] = json!("resuming");
    session
}

fn laid(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is drawn"))
}

fn press(cx: &mut VisualTestContext, selector: &'static str) {
    let at = laid(cx, selector).center();
    cx.simulate_click(at, Default::default());
    cx.run_until_parked();
}

/// 4rtofl/Gasho.GPUI#1070 (1).
#[test]
fn the_header_is_one_row_of_where_the_session_is_its_state_its_use_and_the_buttons() {
    let mut app = TestAppContext::single();
    let (_, cx) = window(&mut app, coming_back(), json!({}));
    let header = laid(cx, "session-header");
    assert_eq!(header.size.height, px(44.));
    let row = [
        "meta-repo",
        "meta-branch-graph",
        "header-state",
        "header-last-active",
        "header-cost",
        "meta-files",
    ]
    .map(|part| (part, laid(cx, part)));
    for (part, at) in &row {
        assert!(
            at.top() >= header.top() && at.bottom() <= header.bottom(),
            "{part}: {at:?}"
        );
    }
    for pair in row.windows(2) {
        assert!(pair[0].1.right() <= pair[1].1.left(), "{pair:?}");
    }
    // What the tabs, the sidebar and GitHub's panel have.
    for gone in [
        "back-home",
        "header-place",
        "header-account",
        "meta-pr-0",
        "meta-branch-link",
    ] {
        assert!(cx.debug_bounds(gone).is_none(), "{gone}");
    }
}

/// 4rtofl/Gasho.GPUI#1070 (1): the state is there where it is told in words. The dot of a session at work or at rest is on
/// its tab, right over the header.
#[test]
fn the_header_says_the_state_only_in_words() {
    for (session, said) in [
        (json!({"status": "busy"}), false),
        (json!({"status": "idle"}), false),
        (json!({"status": "waiting"}), false),
        (json!({"status": "unknown"}), true),
        (coming_back(), true),
    ] {
        let mut app = TestAppContext::single();
        let (_, cx) = window(&mut app, session.clone(), json!({}));
        assert_eq!(cx.debug_bounds("header-state").is_some(), said, "{session}");
    }

    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({"status": "idle"}), json!({}));
    root.update(cx, |root, cx| {
        let live = root.live_mut().expect("the tests' window is connected");
        live.machines.apply(HubToClient::Event {
            event: MachineHookEvent {
                machine: "m1".into(),
                session_id: "s1".into(),
                event: "StopFailure".into(),
                ..Default::default()
            },
        });
        cx.notify();
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("header-state").is_some());
    assert!(cx.debug_bounds("status-failed").is_some(), "an error stopped it");
}

/// 4rtofl/Gasho.GPUI#1070 (6): several repositories are listed from where the name of the one is, and the one picked opens
/// on GitHub.
#[test]
fn several_repositories_are_picked_from_where_the_repository_s_name_is() {
    let github = json!({"owner": "o", "name": "a", "url": "https://github.com/o/a"});
    let a = json!({"path": "/home/a/repo/a", "branch": "dev", "github": github});
    let repos = json!({"repos": [a, {"path": "/home/a/repo/b"}]});
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, repos, json!({}));
    for width in [1400., 800.] {
        resize(&root, width, cx);
        assert!(cx.debug_bounds("meta-repo").is_none());
        assert!(laid(cx, "meta-repos").right() <= laid(cx, "meta-branches").left());
        for open in [true, false] {
            press(cx, "meta-repos");
            assert_eq!(cx.debug_bounds("repos-popover").is_some(), open, "{width}");
            // Longer than the press that closed it is minded for.
            std::thread::sleep(std::time::Duration::from_millis(310));
        }
    }
    press(cx, "meta-repos");
    press(cx, "repo-pick-0");
    assert_eq!(cx.opened_url().as_deref(), Some("https://github.com/o/a"));
    assert!(cx.debug_bounds("repos-popover").is_none());
}

/// 4rtofl/Gasho.GPUI#1070 (7).
#[test]
fn where_the_session_is_says_its_working_server_folder_and_account_under_the_pointer() {
    let accounts = json!({"canPickAccount": true, "accounts": {"claude": {"accounts": [
        {"id": "home", "status": "available", "default": true},
        {"id": "a1", "status": "available", "default": false, "email": "work@example.com"},
        {"id": "q1", "status": "available", "default": false, "api": {"name": "社内", "model": "qwen3"}}
    ]}}});
    for (account, says) in [
        ("home", "box · /home/a/repo"),
        ("a1", "box · /home/a/repo\nアカウント：work@example.com"),
        (
            "q1",
            "box · /home/a/repo\nアカウント：社内\nこのセッションの API 接続（qwen3）",
        ),
    ] {
        let mut session = on_github();
        session["account"] = json!(account);
        let mut app = TestAppContext::single();
        let (_, cx) = window(&mut app, session, accounts.clone());
        for (part, opens) in [
            ("meta-repo", "GitHub で開く"),
            ("meta-branch-graph", "ブランチグラフを開く"),
        ] {
            let (said, _) = said_over(cx, part).expect(part);
            assert_eq!(said, format!("{opens}\n{says}"), "{account}");
        }
    }
}

/// 4rtofl/Gasho.GPUI#1070 (8): what goes first is when it was last used and its cost, then the repository's name.
#[test]
fn a_narrow_header_leaves_out_its_use_first_and_keeps_the_buttons() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, coming_back(), json!({}));
    let mut seen = Vec::new();
    for width in [1400., 1100., 1000., 940., 900., 860., 800., 780.] {
        resize(&root, width, cx);
        let header = laid(cx, "session-header");
        let drawn = |cx: &mut VisualTestContext, part: &'static str| cx.debug_bounds(part).is_some();
        let used = drawn(cx, "header-last-active");
        assert_eq!(used, drawn(cx, "header-cost"), "{width}");
        assert_eq!(used, header.size.width >= px(700.), "{header:?}");
        let repo = drawn(cx, "meta-repo");
        assert_eq!(repo, header.size.width >= px(560.), "{header:?}");
        for part in ["meta-branch-graph", "header-state", "meta-files"] {
            let at = laid(cx, part);
            assert!(
                at.left() >= header.left() && at.right() <= header.right(),
                "{part}: {at:?}"
            );
        }
        seen.push((used, repo));
    }
    seen.dedup();
    assert_eq!(seen, [(true, true), (false, true), (false, false)]);
}

#[test]
fn the_cost_in_the_header_and_its_tooltip_follow_the_language() {
    for (lang, shown, tip) in [
        (&i18n::GERMAN, "1,84\u{00A0}$", "Kosten: 1,84\u{00A0}$"),
        (&i18n::FRENCH, "1,84\u{00A0}$", "Coût\u{00A0}: 1,84\u{00A0}$"),
        (&i18n::BRAZILIAN_PORTUGUESE, "US$\u{00A0}1,84", "Custo: US$\u{00A0}1,84"),
        (&i18n::ENGLISH, "$1.84", "Cost $1.84"),
    ] {
        i18n::use_language_on_this_thread(lang);
        let written = Arc::new(Written::default());
        let mut app = TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, written.clone());
        let (_, cx) = window(&mut app, json!({}), json!({}));
        assert!(written.drew(shown), "{}: expected {shown}", lang.tag);
        let (said, _) = said_over(cx, "header-cost").expect("header-cost tooltip");
        assert_eq!(said, tip, "{}", lang.tag);
    }
    i18n::use_language_on_this_thread(&i18n::JAPANESE);
}
