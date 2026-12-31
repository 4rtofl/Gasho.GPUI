// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The one tab of the sessions a Reaction started (4rtofl/Gasho.Epic#2135), after "+": the run it shows is picked in
//! the row under the tabs.

use gasho_gpui::state::GashoNotification;

use super::super::super::tests::hub_event;
use super::super::super::theme::StatusDot;
use super::super::super::trial;
use super::super::reaction_tab;
use super::*;

/// s1 to s4, of which a Reaction started s2 and s4, and `pinned` are pinned.
fn reacted(pinned: &[&str]) -> Vec<Value> {
    FOUR.iter()
        .map(|id| {
            let mut s = json!({"sessionId": id, "pinned": pinned.contains(id)});
            if ["s2", "s4"].contains(id) {
                s["reactionId"] = json!("r1");
            }
            s
        })
        .collect()
}

fn open(root: &Entity<Root>, cx: &mut VisualTestContext, id: &str) {
    root.update(cx, |root, cx| root.open_session("m1", id, cx));
    settle(root, cx);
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

fn click(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &'static str) {
    let on = cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is drawn"));
    cx.simulate_click(on.center(), Modifiers::none());
    settle(root, cx);
}

/// That the tabs are those of `persons`, "+" and the Reaction tab, and no tab of a run.
fn assert_one_tab(cx: &mut VisualTestContext, persons: &[&str], why: &str) {
    let all = [persons, &["reaction"][..]].concat();
    assert_eq!(shown(cx, &all), all, "{why}");
    assert!(plus_between(cx, persons.last().unwrap(), "reaction"), "{why}");
    let line = cx.debug_bounds("tabs-reactions").expect("the line before it");
    assert!(line.right() <= tab(cx, "reaction").left(), "{why}");
    for run in ["s2", "s4"] {
        assert!(!has(cx, format!("tab-{run}")), "{why}: {run}");
    }
}

fn done(path: &Path) {
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

// 完了の条件 1: one for one run and for more of them, pinned or not; none without them.
#[test]
fn the_sessions_a_reaction_started_have_one_tab_after_the_plus() {
    let path = config_file(BTreeMap::new());
    let cases: [(usize, &[&str], &[&str]); 4] = [
        (2, &[], &["s1"]),
        (4, &[], &["s1", "s3"]),
        (4, &["s2"], &["s1", "s3"]),
        (4, &["s2", "s4"], &["s1", "s3"]),
    ];
    for (count, pinned, persons) in cases {
        let mut app = TestAppContext::single();
        let (_, cx) = window_of(&mut app, &path, &reacted(pinned)[..count], 1400.);
        assert_one_tab(cx, persons, &format!("{count} sessions, {pinned:?} pinned"));
        assert!(has(cx, "tab-label-reaction".into()));
        assert!(!has(cx, "tab-active-reaction".into()), "a person's is open");
        assert!(!has(cx, "reaction-runs".into()), "none to pick");
    }
    let mut app = TestAppContext::single();
    let (_, cx) = window_of(&mut app, &path, &four(&[]), 1400.);
    assert_eq!(shown(cx, &FOUR), FOUR);
    assert!(!has(cx, "tab-reaction".into()) && !has(cx, "tabs-reactions".into()));
    done(&path);
}

// 完了の条件 1: also once connected again, the run open staying open.
#[test]
fn once_connected_again_they_still_have_one_tab() {
    let path = config_file(BTreeMap::new());
    let mut app = TestAppContext::single();
    let (root, cx) = window_of(&mut app, &path, &reacted(&["s2"]), 1400.);
    open(&root, cx, "s2");
    let snapshot = json!({"type": "snapshot", "machines": [machine_of(&reacted(&["s2"]))]});
    root.update(cx, |root, cx| root.ws_event(hub_event(snapshot), cx));
    settle(&root, cx);
    assert_one_tab(cx, &["s1", "s3"], "connected again");
    assert_eq!(opened(&root, cx), "s2");
    assert!(has(cx, "tab-active-reaction".into()) && has(cx, "reaction-runs".into()));
    done(&path);
}

// 完了の条件 2: it opens the run started last, then the one opened last.
#[test]
fn the_reaction_tab_opens_the_run_opened_last_else_the_latest() {
    let path = config_file(BTreeMap::new());
    let mut app = TestAppContext::single();
    let (root, cx) = window_of(&mut app, &path, &reacted(&[]), 1400.);
    click(&root, cx, "tab-reaction");
    assert_eq!(opened(&root, cx), "s4");
    open(&root, cx, "s2");
    click(&root, cx, "tab-reaction");
    assert_eq!(opened(&root, cx), "s2", "open already");
    open(&root, cx, "s1");
    click(&root, cx, "tab-reaction");
    assert_eq!(opened(&root, cx), "s2");
    done(&path);
}

// 完了の条件 2: the row under the tabs lists the runs, the latest first, and opens the one picked.
#[test]
fn the_run_shown_is_picked_in_the_row_under_the_tabs() {
    let path = config_file(BTreeMap::new());
    let mut app = TestAppContext::single();
    let (root, cx) = window_of(&mut app, &path, &reacted(&[]), 1400.);
    open(&root, cx, "s2");
    assert_one_tab(cx, &["s1", "s3"], "a run is open");
    assert!(has(cx, "tab-active-reaction".into()));
    let bar = cx.debug_bounds("tab-bar").expect("the row of the tabs");
    let runs = cx.debug_bounds("reaction-runs").expect("the row under it");
    assert_eq!(runs.top(), bar.bottom());
    root.read_with(cx, |root, _| {
        let Screen::Connected(live) = &root.screen else {
            unreachable!()
        };
        assert_eq!(reaction_tab::height(live), f32::from(runs.bottom() - bar.top()));
    });

    assert!(has(cx, "reaction-run-dot-s2".into()) && !has(cx, "reaction-run-dot-s4".into()));
    click(&root, cx, "reaction-run-field");
    assert!(has(cx, "reaction-run-dot-s4".into()), "each with its state");
    assert!(has(cx, "reaction-run-option-1".into()) && !has(cx, "reaction-run-option-2".into()));
    click(&root, cx, "reaction-run-option-0");
    assert_eq!(opened(&root, cx), "s4");
    assert_one_tab(cx, &["s1", "s3"], "another is picked");

    open(&root, cx, "s1");
    assert!(!has(cx, "reaction-runs".into()));
    root.read_with(cx, |root, _| {
        let Screen::Connected(live) = &root.screen else {
            unreachable!()
        };
        assert_eq!(reaction_tab::height(live), ROW);
    });
    done(&path);
}

// 完了の条件 2: runs of one Reaction have the same name: each is told by when it started too.
#[test]
fn a_run_is_named_with_when_it_started() {
    let run = |more: Value| {
        let told = with(
            json!({"sessionId": "s2", "cwd": "/repo", "status": "idle", "managed": true, "name": "ci-fix"}),
            more,
        );
        reaction_tab::run_name(&serde_json::from_value(told).unwrap(), 9 * 3600)
    };
    // 2026-12-15T05:04:00Z.
    assert_eq!(run(json!({"startedAt": 1_797_311_040_000_f64})), "ci-fix · 12/15 14:04");
    assert_eq!(run(json!({})), "ci-fix");
}

// 完了の条件 2 と 3: a right-click on the row has the menu of the run shown, which renames, forks and removes it.
#[test]
fn the_row_has_the_menu_of_the_run_shown() {
    let path = config_file(BTreeMap::new());
    let mut app = TestAppContext::single();
    let (root, cx) = window_of(&mut app, &path, &reacted(&["s2"]), 1400.);
    open(&root, cx, "s2");
    let at = cx.debug_bounds("reaction-run-field").expect("the field").center();
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    root.read_with(cx, |root, _| {
        let menu = root.menu.as_ref().map(|open| &open.menu);
        assert!(matches!(menu, Some(Menu::Session { session_id, .. }) if session_id == "s2"));
    });
    for run in ["s2", "s4"] {
        assert_eq!(pin_item(&root, cx, run), None, "{run} is not pinned nor unpinned");
    }
    done(&path);
}

// 完了の条件 2: what one of them waits for is not missed behind the tab.
#[test]
fn the_reaction_tab_shows_the_most_pressing_state_of_its_runs() {
    let dot = |s2: Value, s4: Value, notified: Option<&str>| {
        let more = [json!({}), s2, json!({"status": "waiting"}), s4];
        let sessions: Vec<Value> = (reacted(&[]).into_iter().zip(more))
            .map(|(session, more)| with(session, more))
            .collect();
        let mut machines = Machines::default();
        machines.list = vec![serde_json::from_value(machine_of(&sessions)).unwrap()].into();
        machines.notifications = (notified.into_iter())
            .map(|id| -> GashoNotification {
                let told = json!({"id": "n1", "machine": "m1", "sessionId": id, "kind": "done", "at": 1});
                serde_json::from_value(told).unwrap()
            })
            .collect();
        let machine = &machines.list[0];
        let runs: Vec<&SessionInfo> = machine.sessions.iter().filter(|s| reaction_tab::is_run(s)).collect();
        reaction_tab::dot(machine, &runs, &Unread::of(&machines))
    };
    let colored = |dot: Option<StatusDot>| match dot {
        Some(StatusDot::Dot { color, .. }) => color,
        other => panic!("{other:?}"),
    };
    let (idle, busy, waiting) = (json!({}), json!({"status": "busy"}), json!({"status": "waiting"}));
    assert_eq!(
        colored(dot(idle.clone(), idle.clone(), None)),
        rgb(EMERALD),
        "a person's waits"
    );
    assert_eq!(colored(dot(busy, idle.clone(), None)), rgb(AMBER));
    assert_eq!(colored(dot(idle.clone(), waiting, None)), rgb(AMBER));
    assert_eq!(dot(idle.clone(), idle.clone(), Some("s2")), Some(StatusDot::Bell));
    assert_ne!(dot(idle.clone(), idle, Some("s1")), Some(StatusDot::Bell), "a person's");
}

// 完了の条件 3: the person's tabs keep their name, their "×" and their order, also one kept as the runs had tabs.
#[test]
fn the_tabs_of_the_person_s_sessions_are_as_before() {
    let path = config_file(BTreeMap::from([(repo(), ids(&["s4", "s3", "s2", "s1"]))]));
    let mut app = TestAppContext::single();
    let (root, cx) = window_of(&mut app, &path, &reacted(&[]), 1400.);
    assert_one_tab(cx, &["s3", "s1"], "in the order kept");
    for id in ["s1", "s3"] {
        assert!(
            has(cx, format!("tab-label-{id}")) && has(cx, format!("tab-close-{id}")),
            "{id}"
        );
    }
    let to = tab(cx, "s3").center();
    drag(&root, cx, "s1", to);
    assert_one_tab(cx, &["s1", "s3"], "dragged");
    done(&path);
}

// 完了の条件 3: a run removed goes to another run, and a person's session to a person's; else to one of the others.
#[test]
fn the_page_of_a_session_removed_stays_among_its_kind() {
    let after = |sessions: &[Value], removed: &str| {
        let path = config_file(BTreeMap::new());
        let mut app = TestAppContext::single();
        let (root, cx) = window_of(&mut app, &path, sessions, 1400.);
        open(&root, cx, removed);
        let to = root.read_with(cx, |root, cx| {
            let Screen::Connected(live) = &root.screen else {
                unreachable!()
            };
            let (machine, session) = live.machines.session("m1", removed).unwrap();
            trial::route_after_removal(root, "m1", removed, cx).unwrap_or_else(|| route_after_removal(machine, session))
        });
        done(&path);
        match to {
            Route::Session { session_id, .. } => session_id,
            Route::Worktree { path, .. } => path,
            other => panic!("{other:?}"),
        }
    };
    let all = reacted(&[]);
    for (removed, to) in [("s1", "s3"), ("s3", "s1"), ("s2", "s4"), ("s4", "s2")] {
        assert_eq!(after(&all, removed), to, "{removed}");
    }
    assert_eq!(after(&all[..3], "s2"), "s3", "the last run");
    assert_eq!(after(&all[..2], "s1"), "s2", "the last of the person's");
}

// 完了の条件 3: the keys go over the tabs as they show, the Reaction tab among them once.
#[cfg(feature = "canary")]
#[test]
fn the_keys_go_over_the_reaction_tab_once() {
    use super::super::super::shortcuts::TabKey;
    let path = config_file(BTreeMap::new());
    let mut app = TestAppContext::single();
    let (root, cx) = window_of(&mut app, &path, &reacted(&[]), 1400.);
    for (from, key, to) in [
        ("s1", TabKey::Last, "s4"),
        ("s2", TabKey::Step { back: false }, "s1"),
        ("s2", TabKey::Step { back: true }, "s3"),
        ("s3", TabKey::Step { back: false }, "s2"),
        ("s2", TabKey::At(2), "s2"),
    ] {
        open(&root, cx, from);
        root.update(cx, |root, cx| root.open_tab(key, cx));
        assert_eq!(opened(&root, cx), to, "{key:?} from {from}");
    }
    done(&path);
}
