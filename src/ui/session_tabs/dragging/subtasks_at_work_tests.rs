// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The subtasks at work right after their orchestrator's tab, open or not (4rtofl/Gasho.Epic#2083,
//! 4rtofl/Gasho.GPUI#1209): three of them, those that ask first, and the others behind a button.

use gasho_gpui::i18n;

use super::super::super::SidePanel;
use super::super::super::shortcuts::TabKey;
use super::super::super::trail::Way;
use super::subtask_tests::{assert_beside, done, open, opened};
use super::*;

/// The subtask `id` of s1, at work, with the fields `more`.
fn child(id: &str, more: Value) -> Value {
    let session = json!({
        "sessionId": id, "name": format!("{id}'s work"), "status": "busy", "subtask": {"firstSessionId": id}
    });
    with(subtask(session), more)
}

/// The subtask `id` of s1, its turn over.
fn ended(id: &str) -> Value {
    child(
        id,
        json!({"status": "idle", "subtask": {"firstSessionId": id, "outcome": "done"}}),
    )
}

/// What a subtask that asks its person tells.
fn asks() -> Value {
    json!({"status": "waiting", "permissionRequests": [{"id": "p1", "toolName": "Bash", "input": "{}"}]})
}

/// What a subtask in a worktree of its own tells.
fn elsewhere() -> Value {
    json!({"cwd": "/repo-fix", "worktree": {"path": "/repo-fix", "repo": "/repo"}})
}

/// The orchestrator s1, then `children`, then s2 and s3, started in that order.
fn with_children(children: impl IntoIterator<Item = Value>) -> Vec<Value> {
    let own = |id: &str| json!({"sessionId": id});
    std::iter::once(own("s1"))
        .chain(children)
        .chain([own("s2"), own("s3")])
        .collect()
}

/// c1 to c`n`, at work.
fn at_work(n: usize) -> Vec<Value> {
    (1..=n).map(|i| child(&format!("c{i}"), json!({}))).collect()
}

/// The tabs drawn, and the button of the subtasks without one ("more-s1"), from left to right.
fn row(cx: &mut VisualTestContext) -> Vec<String> {
    let all = [
        "s1", "s2", "s3", "c1", "c2", "c3", "c4", "c5", "c6", "c7", "c8", "more-s1",
    ];
    let drawn: Vec<&str> = (all.into_iter()).filter(|id| has(cx, format!("tab-{id}"))).collect();
    shown(cx, &drawn)
}

/// gasho-hub tells the sessions of m1 as they are now.
fn told(root: &Entity<Root>, cx: &mut VisualTestContext, sessions: &[Value]) {
    let machine = machine_of(sessions);
    root.update(cx, |root, cx| {
        root.ws_event(hub_event(json!({"type": "machine", "machine": machine})), cx);
    });
    settle(root, cx);
}

fn press(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &'static str) {
    let on = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is drawn"));
    cx.simulate_click(on.center(), Modifiers::none());
    settle(root, cx);
}

/// The subtask whose conversation is in the panel beside the open session's.
fn in_panel(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<String> {
    let panel = root.read_with(cx, |root, _| match &root.panel {
        SidePanel::Subtask { session_id } => Some(session_id.clone()),
        _ => None,
    });
    assert_eq!(panel.is_some(), has(cx, "subtask-panel".into()), "{panel:?}");
    panel
}

/// How many the button of the subtasks without a tab says there are.
fn assert_more(cx: &mut VisualTestContext, count: usize) {
    let (said, _) = tooltip::said_over(cx, "tab-more-s1").expect("it says how many");
    let count = i18n::plain(count);
    assert_eq!(said, i18n::text_with("conversation-subtasks-more", [("count", count)]));
}

// 完了の条件 1.
#[test]
fn a_subtask_at_work_has_its_state_and_agent_after_its_orchestrator_s_tab_though_another_is_open() {
    let path = config_file(BTreeMap::new());
    for more in [json!({}), asks()] {
        let mut app = TestAppContext::single();
        let (root, cx) = window_of(&mut app, &path, &with_children([child("c1", more.clone())]), 1400.);
        for id in ["s1", "s2"] {
            open(&root, cx, id);
            assert_eq!(row(cx), ["s1", "c1", "s2", "s3"], "{id} open, {more}");
            assert_beside(cx);
            let (tab, agent) = (tab(cx, "c1"), cx.debug_bounds("tab-agent-c1").expect("its agent"));
            assert_eq!(agent.left() - tab.left(), px(28.), "after its dot");
            for part in ["label", "close", "active"] {
                assert!(!has(cx, format!("tab-{part}-c1")), "{part}");
            }
        }
    }
    done(&path);
}

// 完了の条件 2.
#[test]
fn a_subtask_goes_from_the_tabs_as_it_ends_and_leaves_the_others_where_they_were() {
    let path = config_file(BTreeMap::from([(repo(), ids(&["s3", "s1", "s2"]))]));
    let mut app = TestAppContext::single();
    let (root, cx) = window_of(&mut app, &path, &with_children([]), 1400.);
    let others = ["s3", "s1", "s2"];
    let before = others.map(|id| tab(cx, id));
    told(&root, cx, &with_children(at_work(2)));
    assert_eq!(row(cx), ["s3", "s1", "c1", "c2", "s2"]);
    told(&root, cx, &with_children([ended("c1"), child("c2", json!({}))]));
    assert_eq!(row(cx), ["s3", "s1", "c2", "s2"]);
    told(&root, cx, &with_children([ended("c1"), ended("c2")]));
    assert_eq!(row(cx), others);
    assert_eq!(others.map(|id| tab(cx, id)), before);
    done(&path);
}

// 完了の条件 3.
#[test]
fn a_subtask_in_a_worktree_of_its_own_is_after_its_orchestrator_s_tab_and_has_its_own_there() {
    let path = config_file(BTreeMap::new());
    let mut app = TestAppContext::single();
    let sessions = with_children([child("c1", elsewhere()), child("c2", json!({}))]);
    let (root, cx) = window_of(&mut app, &path, &sessions, 1400.);
    assert_eq!(row(cx), ["s1", "c1", "c2", "s2", "s3"]);
    assert!(!has(cx, "tab-label-c1".into()));
    open(&root, cx, "c1");
    assert_eq!(row(cx), ["c1"], "the tabs of its worktree");
    assert!(has(cx, "tab-label-c1".into()) && has(cx, "tab-close-c1".into()));
    done(&path);
}

// 完了の条件 4.
#[test]
fn three_subtasks_have_tabs_and_the_others_are_told_by_their_number() {
    let path = config_file(BTreeMap::new());
    for (n, expected, more) in [
        (3, &["s1", "c1", "c2", "c3", "s2", "s3"][..], None),
        (4, &["s1", "c1", "c2", "c3", "more-s1", "s2", "s3"][..], Some(1)),
        (8, &["s1", "c1", "c2", "c3", "more-s1", "s2", "s3"][..], Some(5)),
    ] {
        let mut app = TestAppContext::single();
        let (_, cx) = window_of(&mut app, &path, &with_children(at_work(n)), 1400.);
        assert_eq!(row(cx), expected, "{n}");
        if let Some(more) = more {
            assert_more(cx, more);
        }
    }
    done(&path);
}

// 完了の条件 5.
#[test]
fn the_subtasks_that_ask_come_first_then_as_they_started() {
    let path = config_file(BTreeMap::new());
    let mut app = TestAppContext::single();
    let mut children = at_work(8);
    let (root, cx) = window_of(&mut app, &path, &with_children(children.clone()), 1400.);
    assert_eq!(row(cx)[1..4], ["c1", "c2", "c3"]);
    for i in [5, 7] {
        children[i - 1] = child(&format!("c{i}"), asks());
    }
    told(&root, cx, &with_children(children));
    assert_eq!(row(cx)[1..5], ["c5", "c7", "c1", "more-s1"]);
    done(&path);
}

// 完了の条件 6.
#[test]
fn the_others_are_listed_with_their_names_and_open_in_the_panel() {
    let path = config_file(BTreeMap::new());
    let mut children = at_work(8);
    // Those that ask fill the tabs, and one of them is in the list.
    for i in [1, 2, 3, 4] {
        children[i - 1] = child(&format!("c{i}"), asks());
    }
    children[4] = child("c5", elsewhere());
    let mut app = TestAppContext::single();
    let (root, cx) = window_of(&mut app, &path, &with_children(children), 1400.);
    for from in ["s1", "s2"] {
        open(&root, cx, from);
        root.update(cx, |root, cx| root.close_panel(cx));
        settle(&root, cx);
        press(&root, cx, "tab-more-s1");
        for id in ["c1", "c2", "c3"] {
            assert!(!has(cx, format!("more-subtask-{id}")), "{id} has its tab");
        }
        let mut above = None;
        for (id, state) in [
            ("c4", "asking"),
            ("c5", "working"),
            ("c6", "working"),
            ("c7", "working"),
            ("c8", "working"),
        ] {
            let listed = format!("more-subtask-{id}");
            let row = cx.debug_bounds(listed.clone().leak()).expect("its row");
            assert!(above.is_none_or(|above| above <= row.top()), "{id}");
            above = Some(row.bottom());
            for part in ["agent", "name", state] {
                let part = cx.debug_bounds(format!("{listed}-{part}").leak());
                assert!(part.is_some_and(|part| row.contains(&part.center())), "{id}: {part:?}");
            }
        }
        press(&root, cx, "more-subtask-c5");
        assert_eq!(opened(&root, cx), "s1", "from {from}");
        assert_eq!(in_panel(&root, cx).as_deref(), Some("c5"), "from {from}");
        assert!(!has(cx, "context-menu".into()), "the list closes");
    }
    done(&path);
}

// 完了の条件 6, by the keys, of more than show at a time.
#[test]
fn the_keys_go_over_the_others_as_they_scroll() {
    let path = config_file(BTreeMap::new());
    let many: Vec<Value> = (1..=30).map(|i| child(&format!("c{i}"), json!({}))).collect();
    let mut app = TestAppContext::single();
    let (root, cx) = window_of(&mut app, &path, &with_children(many), 1400.);
    let stop = root.read_with(cx, |root, cx| root.tabs(cx).stop("tab-more-s1", cx));
    cx.update(|window, cx| window.focus(&stop.focus, cx));
    cx.simulate_keystrokes("enter");
    settle(&root, cx);
    let list = cx.debug_bounds("more-subtasks").expect("the list");
    assert!(list.bottom() <= px(900.) && list.size.height <= px(320.), "{list:?}");
    let under = |cx: &mut VisualTestContext| {
        let last = cx.debug_bounds("more-subtask-c30").expect("the last");
        last.bottom() > list.bottom() + px(1.)
    };
    assert!(under(cx));
    cx.simulate_keystrokes("end");
    settle(&root, cx);
    assert!(!under(cx), "it is scrolled into view");
    cx.simulate_keystrokes("enter");
    settle(&root, cx);
    assert_eq!(in_panel(&root, cx).as_deref(), Some("c30"));
    done(&path);
}

// 完了の条件 6: the list goes with the last of them.
#[test]
fn the_list_of_the_others_closes_once_there_are_none() {
    let path = config_file(BTreeMap::new());
    let mut app = TestAppContext::single();
    let (root, cx) = window_of(&mut app, &path, &with_children(at_work(4)), 1400.);
    press(&root, cx, "tab-more-s1");
    assert!(has(cx, "more-subtask-c4".into()));
    let mut children = at_work(4);
    children[0] = ended("c1");
    told(&root, cx, &with_children(children));
    assert!(!has(cx, "context-menu".into()));
    assert!(root.read_with(cx, |root, _| root.menu.is_none()));
    assert_eq!(row(cx)[..4], ["s1", "c2", "c3", "c4"]);
    done(&path);
}

// 完了の条件 7.
#[test]
fn a_subtask_pressed_opens_in_the_panel_of_its_orchestrator_s_conversation() {
    let path = config_file(BTreeMap::new());
    let mut app = TestAppContext::single();
    let sessions = with_children([child("c1", json!({})), child("c2", elsewhere())]);
    let (root, cx) = window_of(&mut app, &path, &sessions, 1400.);
    for id in ["c1", "c2"] {
        press(&root, cx, format!("tab-{id}").leak());
        assert_eq!(opened(&root, cx), "s1");
        assert_eq!(in_panel(&root, cx).as_deref(), Some(id));
        assert!(has(cx, "tab-active-s1".into()) && !has(cx, format!("tab-active-{id}")));
    }

    // From another tab, to the orchestrator's, and back in one step.
    open(&root, cx, "s2");
    assert_eq!(in_panel(&root, cx), None);
    press(&root, cx, "tab-c1");
    assert_eq!(opened(&root, cx), "s1");
    assert_eq!(in_panel(&root, cx).as_deref(), Some("c1"));
    root.update(cx, |root, cx| root.travel(Way::Back, cx));
    settle(&root, cx);
    assert_eq!((opened(&root, cx).as_str(), in_panel(&root, cx)), ("s2", None));

    // By the keys as well.
    let stop = root.read_with(cx, |root, cx| root.tabs(cx).stop("tab-open-c2", cx));
    cx.update(|window, cx| window.focus(&stop.focus, cx));
    cx.simulate_keystrokes("enter");
    settle(&root, cx);
    assert_eq!(opened(&root, cx), "s1");
    assert_eq!(in_panel(&root, cx).as_deref(), Some("c2"));
    done(&path);
}

// 完了の条件 8.
#[test]
fn a_subtask_not_open_says_its_name_under_the_pointer_and_opens_its_own_menu() {
    let path = config_file(BTreeMap::new());
    let mut app = TestAppContext::single();
    let (root, cx) = window_of(&mut app, &path, &with_children(at_work(2)), 1400.);
    let (said, _) = tooltip::said_over(cx, "tab-c2").expect("it says its name");
    assert_eq!(said, "c2's work");
    let at = tab(cx, "c2").center();
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    settle(&root, cx);
    let of = root.read_with(cx, |root, _| match root.menu.as_ref().map(|open| &open.menu) {
        Some(Menu::Session { session_id, .. }) => Some(session_id.clone()),
        _ => None,
    });
    assert_eq!(of.as_deref(), Some("c2"));
    assert_eq!(opened(&root, cx), "s1", "it is not opened");
    done(&path);
}

// 完了の条件 9.
#[test]
fn a_subtask_open_over_the_whole_window_is_one_of_the_three_and_the_one_open() {
    let path = config_file(BTreeMap::new());
    let mut app = TestAppContext::single();
    let (root, cx) = window_of(&mut app, &path, &with_children(at_work(5)), 1400.);
    for (id, expected) in [
        ("c1", ["s1", "c1", "c2", "c3", "more-s1", "s2", "s3"]),
        ("c3", ["s1", "c1", "c2", "c3", "more-s1", "s2", "s3"]),
        ("c4", ["s1", "c1", "c2", "c4", "more-s1", "s2", "s3"]),
        ("c5", ["s1", "c1", "c2", "c5", "more-s1", "s2", "s3"]),
    ] {
        open(&root, cx, id);
        assert_eq!(row(cx), expected, "{id} open");
        for other in ["s1", "c1", "c2", "c3", "c4", "c5"] {
            assert_eq!(
                has(cx, format!("tab-active-{other}")),
                other == id,
                "{other}, {id} open"
            );
        }
        // Each once: no room is left between them for another.
        for pair in expected[..5].windows(2) {
            let gap = f32::from(tab(cx, pair[1]).left() - tab(cx, pair[0]).right());
            assert!((gap - 4.).abs() < 0.5, "{pair:?}: {gap}, {id} open");
        }
        assert_more(cx, 2);
    }
    press(&root, cx, "tab-more-s1");
    assert!(has(cx, "more-subtask-c3".into()) && has(cx, "more-subtask-c4".into()));
    assert!(!has(cx, "more-subtask-c5".into()), "it has its tab");
    root.update(cx, |root, cx| root.close_menu(cx));
    settle(&root, cx);
    press(&root, cx, "tab-c5");
    assert_eq!(opened(&root, cx), "c5", "pressed, it stays open");

    // Over, it stays while it is open.
    let mut children = at_work(5);
    children[4] = ended("c5");
    told(&root, cx, &with_children(children));
    assert_eq!(row(cx), ["s1", "c1", "c2", "c5", "more-s1", "s2", "s3"]);
    open(&root, cx, "s1");
    assert_eq!(row(cx), ["s1", "c1", "c2", "c3", "more-s1", "s2", "s3"]);
    assert_more(cx, 1);
    done(&path);
}

// 完了の条件 10.
#[test]
fn a_subtask_pinned_or_without_its_orchestrator_is_among_the_tabs_as_before() {
    let path = config_file(BTreeMap::new());
    let gone = json!({"launchedBy": {"sessionId": "gone", "cwd": "/repo"}});
    for (more, expected, named) in [
        (json!({"pinned": true}), ["c1", "s1", "c2", "s2", "s3"], false),
        (gone, ["s1", "c2", "c1", "s2", "s3"], true),
    ] {
        let mut app = TestAppContext::single();
        let sessions = with_children([child("c1", more.clone()), child("c2", json!({}))]);
        let (_, cx) = window_of(&mut app, &path, &sessions, 1400.);
        assert_eq!(row(cx), expected, "{more}");
        assert_eq!(has(cx, "tab-label-c1".into()), named, "{more}");
    }
    done(&path);
}

// 完了の条件 11.
#[test]
fn the_subtasks_are_dragged_with_their_orchestrator_s_tab_alone_and_are_not_kept_in_the_order() {
    let path = config_file(BTreeMap::new());
    let mut app = TestAppContext::single();
    let (root, cx) = window_of(&mut app, &path, &with_children(at_work(5)), 1400.);
    let to = tab(cx, "s3").center();
    drag(&root, cx, "s1", to);
    let after = ["s2", "s3", "s1", "c1", "c2", "c3", "more-s1"];
    assert_eq!(row(cx), after);
    let kept = BTreeMap::from([(repo(), ids(&["s2", "s3", "s1"]))]);
    assert_eq!(saved(&path), kept);

    for part in ["c1", "more-s1"] {
        let to = tab(cx, "s2").center();
        drag(&root, cx, part, to);
        assert_eq!(row(cx), after, "{part}");
        assert_eq!(saved(&path), kept, "{part}");
        assert_eq!(in_panel(&root, cx), None, "{part}: nothing is opened");
        assert_eq!(opened(&root, cx), "s1", "{part}");
    }
    done(&path);
}

// 完了の条件 12.
#[test]
fn the_keys_pass_over_the_subtasks_not_open() {
    let path = config_file(BTreeMap::new());
    let mut app = TestAppContext::single();
    let (root, cx) = window_of(&mut app, &path, &with_children(at_work(5)), 1400.);
    for (from, key, to) in [
        ("s1", TabKey::Step { back: false }, "s2"),
        ("s2", TabKey::Step { back: true }, "s1"),
        ("s1", TabKey::At(1), "s2"),
        ("s1", TabKey::Last, "s3"),
        ("c5", TabKey::Step { back: false }, "s2"),
        ("c5", TabKey::At(1), "c5"),
        ("c5", TabKey::At(2), "s2"),
    ] {
        open(&root, cx, from);
        root.update(cx, |root, cx| root.open_tab(key, cx));
        assert_eq!(opened(&root, cx), to, "{key:?} from {from}");
    }
    done(&path);
}

// 完了の条件 14, which the pictures of the PR show.
#[test]
fn the_subtasks_keep_their_places_beside_a_long_name_among_many_tabs_in_a_narrow_window() {
    let path = config_file(BTreeMap::new());
    let long = "とても長い名前の作業".repeat(12);
    let named = json!({ "name": long });
    let mut sessions: Vec<Value> = (4..16).map(|i| json!({"sessionId": format!("s{i}")})).collect();
    let children = (1..=6).map(|i| child(&format!("c{i}"), named.clone()));
    let item: Vec<Value> = std::iter::once(with(json!({"sessionId": "s1"}), named.clone()))
        .chain(children)
        .collect();
    sessions.splice(6..6, item);
    for width in [1400., 720., 390.] {
        let mut app = TestAppContext::single();
        let (root, cx) = window_of(&mut app, &path, &sessions, width);
        for id in ["c1", "c6"] {
            open(&root, cx, id);
            let third = if id == "c6" { "c6" } else { "c3" };
            let item = ["s1", "c1", "c2", third, "more-s1"].map(|id| tab(cx, id));
            assert_eq!(item[0].size.width, px(224.), "{width}: cut short");
            for pair in item.windows(2) {
                let gap = f32::from(pair[1].left() - pair[0].right());
                assert!((gap - 4.).abs() < 0.5, "{width}: {pair:?}");
                assert_eq!(pair[0].size.height, pair[1].size.height, "{width}");
            }
            let row = cx.debug_bounds("tabs").expect("the row of the tabs");
            let opened = tab(cx, id);
            assert!(
                row.left() <= opened.left() && opened.right() <= row.right(),
                "{width}, {id} open: {opened:?} in {row:?}"
            );
            assert!(
                tab(cx, "s10").left() >= item[4].right(),
                "{width}: the next is after them"
            );
        }
        // The list keeps in the window, opened by the keys where its button is out of view.
        let stop = root.read_with(cx, |root, cx| root.tabs(cx).stop("tab-more-s1", cx));
        cx.update(|window, cx| window.focus(&stop.focus, cx));
        cx.simulate_keystrokes("enter");
        settle(&root, cx);
        let menu = cx.debug_bounds("context-menu").expect("the list");
        assert!(menu.left() >= px(0.) && menu.right() <= px(width), "{width}: {menu:?}");
        let (row, name) = (
            cx.debug_bounds("more-subtask-c5").expect("a row"),
            cx.debug_bounds("more-subtask-c5-name").expect("its name"),
        );
        let state = cx.debug_bounds("more-subtask-c5-working").expect("its state");
        assert!(
            menu.left() <= row.left() && row.right() <= menu.right(),
            "{width}: {row:?} in {menu:?}"
        );
        assert!(
            name.right() <= state.left() && state.right() <= row.right(),
            "{width}: {name:?} {state:?}"
        );
    }
    done(&path);
}
