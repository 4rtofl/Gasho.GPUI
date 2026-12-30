// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The sidebar as a view of its own (4rtofl/Gasho.Epic#1890): what is done in it alone draws neither the rest of the
//! window's state nor the conversation again. What takes the keys first, what a lost connection and a sign-out leave of
//! it, and how the page follows its width are as they were when it was the window's own.

use std::time::Duration;

use gasho_gpui::worktree::grouping::Grouping;
use gasho_gpui::{worktree, ws};
use gpui::{
    Bounds, Context, Entity, Modifiers, MouseButton, Pixels, Point, ScrollDelta, ScrollEvent, TestAppContext,
    VisualTestContext, Window, point, px, size,
};
use serde_json::{Value, json};

use super::super::parts::{drawn, window_for_test};
use super::super::test_hub::temp_dir;
use super::super::tests::root_for_test;
use super::super::{Placing, Root, Route, Screen, anim};
use super::view::SidebarView;
use super::{COLLAPSED, WIDTH};

/// The session s1 open on m1, the first of its list, which has 40 worktrees of /repo, wt-0 to wt-39, with a session in each, wt-1 started
/// from wt-0, and one of /other. How the sidebar is left is kept in a file of the test's own.
fn window(app: &mut TestAppContext, grouping: Grouping) -> (Entity<Root>, &mut VisualTestContext) {
    app.update(|cx| anim::set_motion_reduced(cx, true));
    let session = |id: String, path: String, repo: &str, last: usize| {
        json!({
            "sessionId": id, "cwd": path, "managed": true, "status": "idle", "lastActivityAt": last,
            "worktree": {"path": path, "repo": repo, "branch": id}
        })
    };
    let mut sessions: Vec<Value> = (0..40)
        .map(|i| session(format!("w{i}"), format!("/wt/{i}"), "/repo", 1000 - i))
        .collect();
    sessions[1]["launchedBy"] = json!({"sessionId": "w0", "cwd": "/wt/0"});
    sessions.push(session("o".into(), "/other".into(), "/other", 10));
    sessions
        .push(json!({"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle", "lastActivityAt": 2000}));
    let path = temp_dir("sidebar-view").join("gpui.json");
    let paired = json!({"server": "http://127.0.0.1:7742", "deviceId": "dev", "token": "tok", "name": "test"});
    std::fs::write(&path, paired.to_string()).expect("the file is written");
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        root.path = Ok(path);
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = serde_json::from_value(json!([{
            "id": "m1", "name": "box", "connected": true, "canLaunch": true, "sessions": sessions
        }]))
        .expect("a working server");
        root
    });
    change(&root, cx, |state| state.grouping = grouping);
    cx.update(|window, _| window.activate_window());
    cx.simulate_resize(size(px(1280.), px(900.)));
    settle(&root, cx);
    (root, cx)
}

/// What `read` makes of what the sidebar keeps.
fn state<T>(root: &Entity<Root>, cx: &mut VisualTestContext, read: impl FnOnce(&SidebarView) -> T) -> T {
    root.read_with(cx, |root, cx| read(root.sidebar_view.read(cx)))
}

fn change(root: &Entity<Root>, cx: &mut VisualTestContext, change: impl FnOnce(&mut SidebarView)) {
    root.update(cx, |root, cx| root.update_sidebar(cx, change));
}

/// Drawn until what is measured as it is drawn is known.
fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..3 {
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }
}

fn act(root: &Entity<Root>, cx: &mut VisualTestContext, f: impl FnOnce(&mut Root, &mut Window, &mut Context<Root>)) {
    root.update_in(cx, f);
    cx.run_until_parked();
}

fn wt(i: usize) -> String {
    worktree::key("m1", &format!("/wt/{i}"))
}

/// Where the row of the worktree wt-`i` is drawn.
fn row(cx: &mut VisualTestContext, i: usize) -> Bounds<Pixels> {
    at(cx, &format!("sortable-{}", wt(i)))
}

fn at(cx: &mut VisualTestContext, id: &str) -> Bounds<Pixels> {
    // gpui looks up only a `&'static str`.
    cx.debug_bounds(id.to_owned().leak())
        .unwrap_or_else(|| panic!("{id} is not drawn"))
}

fn move_to(cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.run_until_parked();
}

/// The pointer over the sidebar's logo, and not over the list.
fn rest(cx: &mut VisualTestContext) {
    move_to(cx, point(px(120.), px(20.)));
}

/// How many times the window's state and the conversation were drawn again as `act` was done.
fn drawn_by(
    root: &Entity<Root>,
    cx: &mut VisualTestContext,
    act: impl FnOnce(&mut VisualTestContext),
) -> (usize, usize) {
    let conversation = root.read_with(cx, |root, _| root.parts.conversation.entity_id());
    let times = || (drawn::times(root.entity_id()), drawn::times(conversation));
    let before = times();
    act(cx);
    cx.run_until_parked();
    let after = times();
    (after.0 - before.0, after.1 - before.1)
}

/// What the pointer coming over another row draws beside the sidebar: nothing, as egpui's `SidebarRow` tells its own view
/// of its ground and its tip (0.3.9), and not the window.
const OVER_ANOTHER_ROW: (usize, usize) = (0, 0);

// 完了の条件 1: サイドバーの中だけの操作では、会話の本文も、画面全体の状態も描き直されない.
#[gpui::test]
fn the_pointer_and_the_wheel_over_the_list_draw_the_sidebar_alone(app: &mut TestAppContext) {
    let (root, cx) = window(app, Grouping::Flat);
    rest(cx);
    let (first, second) = (row(cx, 2).center(), row(cx, 3).center());
    let times = drawn_by(&root, cx, |cx| move_to(cx, first));
    assert!(state(&root, cx, |s| s.over_list), "the list is held under the pointer");
    assert!(times <= OVER_ANOTHER_ROW, "the pointer comes over a row: {times:?}");
    let within = first + point(px(6.), px(3.));
    assert_eq!(drawn_by(&root, cx, |cx| move_to(cx, within)), (0, 0), "within the row");
    let times = drawn_by(&root, cx, |cx| move_to(cx, second));
    assert!(times <= OVER_ANOTHER_ROW, "to the next row: {times:?}");
    let wheel = |by: f32, cx: &mut VisualTestContext| {
        drawn_by(&root, cx, |cx| {
            cx.simulate_event(ScrollEvent {
                position: second,
                delta: ScrollDelta::Pixels(point(px(0.), px(by))),
                ..Default::default()
            });
        })
    };
    assert_eq!(wheel(-6., cx), (0, 0), "the list is scrolled");
    let times = wheel(-114., cx);
    assert!(times <= OVER_ANOTHER_ROW, "scrolled to another row: {times:?}");
    assert_eq!(state(&root, cx, |s| s.list_scroll.offset().y), px(-120.));
    let times = drawn_by(&root, cx, rest);
    assert!(!state(&root, cx, |s| s.over_list));
    assert_eq!(times, (0, 0), "the pointer leaves the list");
}

// 完了の条件 1.
#[gpui::test]
fn a_row_dragged_draws_the_sidebar_alone_and_esc_puts_it_back(app: &mut TestAppContext) {
    let (root, cx) = window(app, Grouping::Flat);
    let (from, to) = (row(cx, 4).center(), row(cx, 2).center());
    rest(cx);
    move_to(cx, from);
    let (none, held) = (Modifiers::none(), Some(MouseButton::Left));
    cx.simulate_mouse_down(from, MouseButton::Left, none);
    cx.simulate_mouse_move(from - point(px(0.), px(6.)), held, none);
    cx.run_until_parked();
    assert!(state(&root, cx, |s| s.sort.dragging()));
    let before = row(cx, 4).top();
    let drag = |at: Point<Pixels>, cx: &mut VisualTestContext| {
        drawn_by(&root, cx, |cx| cx.simulate_mouse_move(at, held, none))
    };
    let times = drag(to, cx);
    assert!(times <= OVER_ANOTHER_ROW, "dragged over another row: {times:?}");
    let there = row(cx, 4).top();
    assert!(there < before, "it follows the pointer");
    for by in [2., 4., 6.] {
        assert_eq!(drag(to + point(px(0.), px(by)), cx), (0, 0), "dragged on by {by}");
    }
    assert!(row(cx, 4).top() > there, "it goes on following the pointer");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(!state(&root, cx, |s| s.sort.dragging()));
    assert!(state(&root, cx, |s| s.order.is_empty()), "nothing is kept of it");
    cx.simulate_mouse_up(to, MouseButton::Left, none);
}

// 完了の条件 1.
#[gpui::test]
fn what_the_list_shows_changes_without_the_window_s_state_drawn_again(app: &mut TestAppContext) {
    let (root, cx) = window(app, Grouping::Repo);
    type Act = fn(&mut Root, &mut Window, &mut Context<Root>);
    let acts: [(&str, Act); 6] = [
        ("a row folds those nested under it", |root, _, cx| {
            root.toggle_fold_worktree(&wt(0), cx)
        }),
        ("the worktrees are not nested", |root, _, cx| root.toggle_nesting(cx)),
        ("the list is narrowed to a repository", |root, _, cx| {
            root.pick_repo(Some(&worktree::key("m1", "/other")), cx)
        }),
        ("to all of them", |root, _, cx| root.pick_repo(None, cx)),
        ("rows are selected", |root, _, cx| root.select_worktrees_to(&wt(3), cx)),
        ("they are let go", |root, _, cx| root.clear_worktree_selection(cx)),
    ];
    for (name, f) in acts {
        let times = drawn_by(&root, cx, |cx| act(&root, cx, f));
        assert_eq!(times, (0, 0), "{name}");
    }
    assert!(state(&root, cx, |s| s.unnested && s.folded.contains(&wt(0))));
}

// 完了の条件 1.
#[gpui::test]
fn the_filter_s_menu_lights_the_item_under_the_pointer_without_the_window_s_state_drawn_again(
    app: &mut TestAppContext,
) {
    let (root, cx) = window(app, Grouping::Flat);
    act(&root, cx, |root, _, cx| root.toggle_filter(cx));
    settle(&root, cx);
    let places = ["/repo", "/other"].map(|repo| at(cx, &format!("repo-{}", worktree::key("m1", repo))).center());
    move_to(cx, places[0]);
    let lit = state(&root, cx, |s| s.filter_highlight);
    let times = drawn_by(&root, cx, |cx| {
        move_to(cx, places[1]);
    });
    assert!(lit.is_some() && state(&root, cx, |s| s.filter_highlight) != lit);
    assert_eq!(times, (0, 0));
}

// 完了の条件 2: Esc は、ドラッグ、メニュー、選んだ行の順に、1 つずつ効く.
#[gpui::test]
fn esc_ends_a_drag_then_closes_the_menu_then_lets_the_selection_go(app: &mut TestAppContext) {
    let (root, cx) = window(app, Grouping::Flat);
    // The page of a worktree has no field to take the keys.
    act(&root, cx, |root, _, cx| {
        root.go(
            Route::Worktree {
                machine: "m1".into(),
                path: "/wt/0".into(),
            },
            cx,
        );
        root.select_worktrees_to(&wt(3), cx);
    });
    settle(&root, cx);
    let kept = |cx: &mut VisualTestContext| {
        state(&root, cx, |s| {
            (s.sort.dragging(), s.filter_open, s.selection.is_empty())
        })
    };
    let from = row(cx, 4).center();
    let (none, held) = (Modifiers::none(), Some(MouseButton::Left));
    cx.simulate_mouse_down(from, MouseButton::Left, none);
    cx.simulate_mouse_move(from + point(px(0.), px(8.)), held, none);
    change(&root, cx, |state| state.filter_open = true);
    act(&root, cx, |_, _, cx| cx.notify());
    assert_eq!(kept(cx), (true, true, false));
    cx.simulate_keystrokes("escape");
    assert_eq!(kept(cx), (false, true, false), "the drag alone");
    cx.simulate_keystrokes("escape");
    assert_eq!(kept(cx), (false, false, false), "the menu alone");
    cx.simulate_keystrokes("escape");
    assert_eq!(kept(cx), (false, false, true), "the rows selected");
}

// 完了の条件 2: メニューが開いているあいだ、↑↓ と Enter はメニューが受ける.
#[gpui::test]
fn the_filter_s_menu_takes_the_arrows_and_enter_while_it_is_open(app: &mut TestAppContext) {
    let (root, cx) = window(app, Grouping::Flat);
    act(&root, cx, |root, window, cx| {
        root.toggle_filter(cx);
        window.focus(&root.focus, cx);
    });
    cx.simulate_keystrokes("down down");
    assert_eq!(state(&root, cx, |s| s.filter_highlight), Some(1));
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(state(&root, cx, |s| s.repos.len()), 1, "the repository lit is picked");
    assert!(state(&root, cx, |s| s.filter_open), "for another to be picked too");
}

// 接続が切れてもサイドバーはそのまま残り、ログアウトでは答えを待つ移動だけが消える.
#[gpui::test]
fn a_lost_connection_leaves_the_sidebar_and_a_sign_out_drops_what_waits_for_an_answer(app: &mut TestAppContext) {
    let (root, cx) = window(app, Grouping::Repo);
    act(&root, cx, |root, _, cx| {
        root.toggle_fold_worktree(&wt(0), cx);
        root.select_worktrees_to(&wt(3), cx);
    });
    change(&root, cx, |state| {
        state.placing.push(Placing {
            request_id: "r1".into(),
            key: wt(2),
            heading: None,
            from: "a".into(),
            before: Vec::new(),
            drop: (1, 0),
        });
    });
    let kept = |cx: &mut VisualTestContext| {
        state(&root, cx, |s| {
            (s.folded.len(), s.selection.is_empty(), s.grouping == Grouping::Repo)
        })
    };
    root.update(cx, |root, cx| {
        root.ws_event(ws::Event::Reconnecting { error: "lost".into() }, cx);
        cx.notify();
    });
    cx.run_until_parked();
    assert_eq!(kept(cx), (1, false, true));
    assert!(cx.debug_bounds("sidebar-list").is_some());
    root.update(cx, |root, cx| {
        root.ws_event(ws::Event::Unauthorized, cx);
        cx.notify();
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("sidebar-list").is_none(), "the pairing screen has none");
    assert!(state(&root, cx, |s| s.placing.is_empty()));
    assert_eq!(kept(cx), (1, false, true));
}

// 完了の条件 1: 会話・右のドック・重ねて出す画面だけが描き直されるとき、サイドバーは描き直されない.
#[gpui::test]
fn what_is_drawn_beside_the_sidebar_leaves_it_as_it_was_drawn(app: &mut TestAppContext) {
    let (root, cx) = window(app, Grouping::Flat);
    let (sidebar, beside) = root.read_with(cx, |root, _| {
        let conversation = root.parts.conversation.entity_id();
        (
            root.sidebar_view.entity_id(),
            [conversation, root.dock.entity_id(), root.overlay.entity_id()],
        )
    });
    let (before, conversation) = (drawn::times(sidebar), drawn::times(beside[0]));
    for view in beside {
        cx.update(|_, cx| cx.notify(view));
        cx.run_until_parked();
    }
    assert!(drawn::times(beside[0]) > conversation);
    assert_eq!(drawn::times(sidebar), before);
}

// 完了の条件 6: 畳む・広げる動きのあいだも、隣の画面はサイドバーの右端に付いてくる.
#[gpui::test]
fn the_page_follows_the_sidebar_s_edge_as_it_folds(app: &mut TestAppContext) {
    let (root, cx) = window(app, Grouping::Flat);
    app_motion(cx, false);
    settle(&root, cx);
    let edges = |cx: &mut VisualTestContext| {
        let page = root
            .read_with(cx, |root, _| root.parts.conversation_place())
            .expect("the page");
        (f32::from(at(cx, "sidebar-list").right()), f32::from(page.bounds.left()))
    };
    let (list, page) = edges(cx);
    let beside = page - list;
    assert_eq!(page, WIDTH);
    act(&root, cx, |root, _, cx| root.toggle_sidebar(cx));
    let mut between = 0;
    for _ in 0..80 {
        cx.executor().advance_clock(Duration::from_millis(16));
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        let (list, page) = edges(cx);
        assert!((page - list - beside).abs() < 1., "{page} beside {list}");
        between += usize::from(page > COLLAPSED + 1. && page < WIDTH - 1.);
    }
    assert!(between > 3, "it glides there");
    assert_eq!(edges(cx).1, COLLAPSED);
}

fn app_motion(cx: &mut VisualTestContext, reduced: bool) {
    cx.update(|_, cx| anim::set_motion_reduced(cx, reduced));
}
