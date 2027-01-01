// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The tab of a subtask open over the whole window (4rtofl/Gasho.Epic#2072, 4rtofl/Gasho.GPUI#1133): right after its
//! orchestrator's, as short as a pinned one.

use super::super::super::shortcuts::TabKey;
use super::super::super::trial;
use super::*;

/// [`window_of`] `sessions`, 1400px wide, with the subtask c1 open over it.
fn on_subtask<'a>(
    app: &'a mut TestAppContext,
    path: &Path,
    sessions: &[Value],
) -> (Entity<Root>, &'a mut VisualTestContext) {
    let (root, cx) = window_of(app, path, sessions, 1400.);
    open(&root, cx, "c1");
    (root, cx)
}

pub(super) fn open(root: &Entity<Root>, cx: &mut VisualTestContext, id: &str) {
    root.update(cx, |root, cx| root.open_session("m1", id, cx));
    settle(root, cx);
}

pub(super) fn opened(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
    root.read_with(cx, |root, _| match &root.screen {
        Screen::Connected(live) => match &live.route {
            Route::Session { session_id, .. } => session_id.clone(),
            other => panic!("no session is open: {other:?}"),
        },
        _ => panic!("expected connected screen"),
    })
}

/// The sessions a person started, s1 the orchestrator of c1, which it handed work to as the second of them.
fn three_and_subtask() -> Vec<Value> {
    vec![
        json!({"sessionId": "s1"}),
        subtask(json!({})),
        json!({"sessionId": "s2"}),
        json!({"sessionId": "s3"}),
    ]
}

const ALL: [&str; 4] = ["s1", "c1", "s2", "s3"];

/// That c1's tab lies right after s1's, as far from it as the tabs are from each other.
pub(super) fn assert_beside(cx: &mut VisualTestContext) {
    let (orchestrator, subtask) = (tab(cx, "s1"), tab(cx, "c1"));
    let gap = f32::from(subtask.left() - orchestrator.right());
    assert!((gap - 4.).abs() < 0.5, "{orchestrator:?} {subtask:?}");
    assert_eq!(subtask.top(), orchestrator.top());
}

pub(super) fn done(path: &Path) {
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

// 完了の条件 1.
#[test]
fn a_subtask_opened_has_a_short_tab_right_after_its_orchestrator_s_which_is_the_one_open() {
    let path = config_file(BTreeMap::new());
    let mut app = TestAppContext::single();
    let (_, cx) = on_subtask(&mut app, &path, &three_and_subtask());
    assert_beside(cx);
    assert!(
        has(cx, "tab-agent-c1".into()),
        "its agent, though only Claude Code runs"
    );
    assert!(!has(cx, "tab-label-c1".into()), "its name");
    assert!(!has(cx, "tab-close-c1".into()), "its ×");
    assert!(has(cx, "tab-active-c1".into()), "it is the one open");
    for id in ["s1", "s2", "s3"] {
        assert!(has(cx, format!("tab-label-{id}")), "{id}'s name");
        assert!(has(cx, format!("tab-close-{id}")), "{id}'s ×");
        assert!(!has(cx, format!("tab-active-{id}")), "{id} is not open");
    }
    done(&path);
}

// 完了の条件 2. An order kept by an earlier version may have c1 in it.
#[test]
fn a_subtask_s_tab_is_after_its_orchestrator_s_however_the_others_started_or_were_put() {
    for (order, expected) in [
        (None, ["s1", "c1", "s2", "s3"]),
        (Some(ids(&["s3", "s1", "s2"])), ["s3", "s1", "c1", "s2"]),
        (Some(ids(&["c1", "s3", "s2", "s1"])), ["s3", "s2", "s1", "c1"]),
    ] {
        let path = config_file(order.map(|order| (repo(), order)).into_iter().collect());
        let mut app = TestAppContext::single();
        let (_, cx) = on_subtask(&mut app, &path, &three_and_subtask());
        assert_eq!(shown(cx, &ALL), expected);
        assert_beside(cx);
        done(&path);
    }
    // Started after a session of its person's, which started after the orchestrator.
    let path = config_file(BTreeMap::new());
    let mut app = TestAppContext::single();
    let mut sessions = three_and_subtask();
    sessions.swap(1, 3);
    let (_, cx) = on_subtask(&mut app, &path, &sessions);
    assert_eq!(shown(cx, &ALL), ["s1", "c1", "s3", "s2"]);
    done(&path);
}

// 完了の条件 3.
#[test]
fn a_subtask_s_tab_is_after_its_orchestrator_s_pinned_or_started_by_a_reaction() {
    let like_s1 = |more: Value| {
        let told = |id: &str| with(json!({"sessionId": id}), more.clone());
        vec![told("s1"), subtask(json!({})), told("s2"), json!({"sessionId": "s3"})]
    };
    let path = config_file(BTreeMap::new());
    let mut app = TestAppContext::single();
    let (_, cx) = on_subtask(&mut app, &path, &like_s1(json!({"pinned": true})));
    assert_eq!(shown(cx, &ALL), ["s1", "c1", "s2", "s3"]);
    assert_beside(cx);

    let mut app = TestAppContext::single();
    let (root, cx) = on_subtask(&mut app, &path, &like_s1(json!({"reactionId": "r1"})));
    // The Reaction tab shows its orchestrator's run, though another started since (4rtofl/Gasho.Epic#2135).
    assert_eq!(shown(cx, &["s3", "reaction", "c1"]), ["s3", "reaction", "c1"]);
    assert!(plus_between(cx, "s3", "reaction"));
    let gap = f32::from(tab(cx, "c1").left() - tab(cx, "reaction").right());
    assert!((gap - 4.).abs() < 0.5, "{gap}");
    assert!(!has(cx, "tab-s1".into()) && !has(cx, "tab-s2".into()));
    assert!(!has(cx, "tab-active-reaction".into()) && !has(cx, "reaction-runs".into()));
    let to = tab(cx, "reaction").center();
    cx.simulate_click(to, Modifiers::none());
    settle(&root, cx);
    assert_eq!(opened(&root, cx), "s1");
    done(&path);
}

// 完了の条件 4, and 8 of one pinned from there.
#[test]
fn a_subtask_s_tab_says_its_name_under_the_pointer_and_opens_its_own_menu() {
    let (url, next) = ws_hub(&["session.pin"]);
    let path = config_file(BTreeMap::new());
    let sessions = |more: Value| vec![json!({"sessionId": "s1", "name": "司令塔"}), subtask(more)];
    let mut app = TestAppContext::single();
    let (root, cx) = on_subtask(&mut app, &path, &sessions(json!({"name": "調べる"})));
    root.update(cx, |root, cx| connect_for_test(root, &url, cx));
    settle(&root, cx);
    let (said, _) = tooltip::said_over(cx, "tab-c1").expect("it says its name");
    assert_eq!(said, "調べる");

    pick_pin(&root, cx, "c1");
    let sent = next();
    assert_eq!((&sent["sessionId"], &sent["pinned"]), (&json!("c1"), &json!(true)));
    let pinned = machine_of(&sessions(json!({"name": "調べる", "pinned": true})));
    answer(&root, cx, &sent, json!({"ok": true}), Some(pinned));
    assert_eq!(shown(cx, &["s1", "c1"]), ["c1", "s1"], "among the pinned tabs");
    done(&path);
}

// 完了の条件 5, of one that is over: one at work stays (4rtofl/Gasho.Epic#2083).
#[test]
fn a_subtask_s_tab_goes_as_another_tab_is_opened_and_leaves_the_others_where_they_were() {
    let path = config_file(BTreeMap::from([(repo(), ids(&["s3", "s1", "s2"]))]));
    let mut app = TestAppContext::single();
    let mut sessions = three_and_subtask();
    sessions[1] = subtask(json!({"subtask": {"firstSessionId": "c1", "outcome": "done"}}));
    let (root, cx) = window_of(&mut app, &path, &sessions, 1400.);
    let others = ["s3", "s1", "s2"];
    let before = others.map(|id| tab(cx, id));
    open(&root, cx, "c1");
    assert_ne!(tab(cx, "s2"), before[2], "it makes room for c1's");
    let to = tab(cx, "s2").center();
    cx.simulate_click(to, Modifiers::none());
    settle(&root, cx);
    assert_eq!(opened(&root, cx), "s2");
    assert!(!has(cx, "tab-c1".into()));
    assert_eq!(others.map(|id| tab(cx, id)), before);
    done(&path);
}

// 完了の条件 6.
#[test]
fn a_subtask_s_tab_is_dragged_with_its_orchestrator_s_alone_and_is_not_kept_in_the_order() {
    let path = config_file(BTreeMap::new());
    let mut app = TestAppContext::single();
    let (root, cx) = on_subtask(&mut app, &path, &three_and_subtask());
    let (none, held) = (Modifiers::none(), Some(MouseButton::Left));
    let (from, to) = (tab(cx, "s1").center(), tab(cx, "s3").center());
    cx.simulate_mouse_down(from, MouseButton::Left, none);
    cx.simulate_mouse_move(from + point(px(10.), px(0.)), held, none);
    assert_beside(cx);
    cx.simulate_mouse_move(to, held, none);
    cx.simulate_mouse_move(to, held, none);
    assert_beside(cx);
    cx.simulate_mouse_up(to, MouseButton::Left, none);
    settle(&root, cx);
    assert_eq!(shown(cx, &ALL), ["s2", "s3", "s1", "c1"]);
    let kept = BTreeMap::from([(repo(), ids(&["s2", "s3", "s1"]))]);
    assert_eq!(saved(&path), kept);

    // Its own is not dragged, nor is the orchestrator's by it.
    let (from, to) = (tab(cx, "c1"), tab(cx, "s2").center());
    cx.simulate_mouse_down(from.center(), MouseButton::Left, none);
    for at in [from.center() - point(px(10.), px(0.)), to, to] {
        cx.simulate_mouse_move(at, held, none);
        assert!(!root.read_with(cx, |root, cx| root.tabs(cx).sort.dragging()));
        assert_eq!(tab(cx, "c1"), from);
    }
    cx.simulate_mouse_up(to, MouseButton::Left, none);
    settle(&root, cx);
    assert_eq!(saved(&path), kept);
    assert_eq!(opened(&root, cx), "c1");

    // Another is dragged past the two of them.
    let to = tab(cx, "c1").center();
    drag(&root, cx, "s2", to);
    assert_eq!(shown(cx, &ALL), ["s3", "s1", "c1", "s2"]);
    assert_eq!(saved(&path), BTreeMap::from([(repo(), ids(&["s3", "s1", "s2"]))]));
    done(&path);
}

// 完了の条件 7.
#[test]
fn the_keys_go_over_the_tabs_as_they_show_with_a_subtask_s_among_them() {
    let path = config_file(BTreeMap::from([(repo(), ids(&["s3", "s1", "s2"]))]));
    let mut app = TestAppContext::single();
    let (root, cx) = window_of(&mut app, &path, &three_and_subtask(), 1400.);
    for (key, to) in [
        (TabKey::Step { back: false }, "s2"),
        (TabKey::Step { back: true }, "s1"),
        (TabKey::At(0), "s3"),
        (TabKey::At(1), "s1"),
        (TabKey::At(2), "c1"),
        (TabKey::At(3), "s2"),
        (TabKey::Last, "s2"),
    ] {
        open(&root, cx, "c1");
        assert!(root.update(cx, |root, cx| root.open_tab(key, cx)), "{key:?}");
        assert_eq!(opened(&root, cx), to, "{key:?}");
    }
    // At work, it shows once another is open too, and is passed over (4rtofl/Gasho.Epic#2083).
    open(&root, cx, "s1");
    assert_beside(cx);
    for (key, to) in [
        (TabKey::Step { back: false }, "s2"),
        (TabKey::Step { back: true }, "s3"),
        (TabKey::At(1), "s1"),
        (TabKey::At(2), "s2"),
        (TabKey::Last, "s2"),
    ] {
        open(&root, cx, "s1");
        root.update(cx, |root, cx| root.open_tab(key, cx));
        assert_eq!(opened(&root, cx), to, "{key:?} from s1");
    }
    done(&path);
}

// 4rtofl/Gasho.GPUI#1133 の「やること」の 3 つめ: the tab after it as they show, else the one before it; but a subtask
// beside its orchestrator goes to that one, whichever tab is after it.
#[test]
fn the_page_of_a_session_removed_goes_to_the_tab_beside_it_as_they_show() {
    for (is_pinned, removed) in [
        (false, [("s3", "s1"), ("s1", "s2"), ("s2", "s1"), ("c1", "s1")]),
        (true, [("s3", "s1"), ("s1", "s2"), ("s2", "s1"), ("c1", "s3")]),
    ] {
        let path = config_file(BTreeMap::from([(repo(), ids(&["s3", "s1", "s2"]))]));
        let mut sessions = three_and_subtask();
        sessions[1] = subtask(json!({"pinned": is_pinned}));
        let mut app = TestAppContext::single();
        let (root, cx) = window_of(&mut app, &path, &sessions, 1400.);
        for (removed, to) in removed {
            open(&root, cx, removed);
            let after = root.read_with(cx, |root, cx| trial::route_after_removal(root, "m1", removed, cx));
            let to = Route::Session {
                machine: "m1".into(),
                session_id: to.into(),
            };
            assert_eq!(after, Some(to), "{removed}, c1 pinned: {is_pinned}");
        }
        done(&path);
    }
}

// 完了の条件 8: as before (4rtofl/Gasho.Epic#1941).
#[test]
fn a_subtask_pinned_or_without_its_orchestrator_there_has_its_tab_as_before() {
    let path = config_file(BTreeMap::new());
    let elsewhere = json!({"cwd": "/repo-fix", "worktree": {"path": "/repo-fix", "repo": "/repo"}});
    let gone = json!({"launchedBy": {"sessionId": "gone", "cwd": "/repo"}});
    for (more, drawn, named, why) in [
        (json!({"pinned": true}), vec!["c1", "s1", "s2"], false, "pinned"),
        (gone, vec!["s1", "s2", "c1"], true, "its orchestrator is gone"),
        (elsewhere, vec!["c1"], true, "in a worktree of its own"),
    ] {
        let sessions = [json!({"sessionId": "s1"}), json!({"sessionId": "s2"}), subtask(more)];
        let mut app = TestAppContext::single();
        let (_, cx) = on_subtask(&mut app, &path, &sessions);
        assert_eq!(shown(cx, &drawn), drawn, "{why}");
        for id in ["s1", "s2"] {
            assert_eq!(has(cx, format!("tab-{id}")), drawn.contains(&id), "{why}: {id}");
        }
        assert_eq!(has(cx, "tab-label-c1".into()), named, "{why}");
        assert_eq!(has(cx, "tab-close-c1".into()), named, "{why}");
    }
    done(&path);
}

// 完了の条件 10, which the pictures of the PR show.
#[test]
fn a_subtask_s_tab_stays_in_view_after_a_long_name_among_many_tabs() {
    let path = config_file(BTreeMap::new());
    let many: Vec<Value> = (2..14).map(|i| json!({"sessionId": format!("s{i}")})).collect();
    let mut sessions = many.clone();
    let long = "とても長い名前の作業".repeat(12);
    sessions.splice(6..6, [json!({"sessionId": "s1", "name": long}), subtask(json!({}))]);
    for width in [1400., 720.] {
        let mut app = TestAppContext::single();
        let (root, cx) = window_of(&mut app, &path, &sessions, width);
        open(&root, cx, "c1");
        assert_beside(cx);
        let row = cx.debug_bounds("tabs").expect("the row of the tabs");
        let (orchestrator, subtask) = (tab(cx, "s1"), tab(cx, "c1"));
        assert_eq!(orchestrator.size.width, px(224.), "{width}: cut short");
        for tab in [orchestrator, subtask] {
            assert!(
                row.left() <= tab.left() && tab.right() <= row.right(),
                "{width}: {tab:?} in {row:?}"
            );
        }
        assert!(tab(cx, "s8").left() >= subtask.right(), "{width}: the next is after it");
    }
    done(&path);
}
