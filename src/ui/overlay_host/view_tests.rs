// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The palettes and the dialogs as a view of their own (4rtofl/Gasho.Epic#1884): what is done in them draws neither the
//! rest of the window's state nor the conversation again, and they keep where they are scrolled to, their focus and what
//! is typed in them. What takes the keys first, where the focus goes back to, and what a lost connection and a sign-out
//! leave of them are as they were when they were the window's own.

use gasho_gpui::state::{CloneableRepo, MachineInfo, result_lost};
use gasho_gpui::{worktree, ws};
use gpui::{
    Bounds, Context, Entity, EntityInputHandler, FocusHandle, Focusable, Modifiers, Pixels, Point, ScrollDelta,
    ScrollEvent, TestAppContext, VisualTestContext, Window, point, px, size,
};
use serde_json::{Value, json};

use super::super::clone_palette::Step;
use super::super::dialogs::{Dialog, Repos};
use super::super::input::TextInput;
use super::super::parts::{drawn, window_for_test};
use super::super::tests::root_for_test;
use super::super::{
    CLONE_QUERY, FORK_NAME, INPUT, Live, NAMES_REPLACE, NAMES_SEARCH, PALETTE, REACTION_NAME, Root, Route,
    SESSION_NAME, Screen, WORKTREE_NAME, anim,
};

/// The fields of the palettes and the dialogs.
const FIELDS: [usize; 8] = [
    PALETTE,
    CLONE_QUERY,
    WORKTREE_NAME,
    NAMES_SEARCH,
    NAMES_REPLACE,
    SESSION_NAME,
    FORK_NAME,
    REACTION_NAME,
];

/// The session s1 open on m1, which has 40 worktrees, wt-0 to wt-39, with a session in each, and clones repositories.
fn window(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    app.update(|cx| anim::set_motion_reduced(cx, true));
    let worktrees: Vec<Value> = (0..40)
        .map(|i| json!({"path": format!("/wt/{i}"), "branch": format!("wt-{i}")}))
        .collect();
    let mut sessions: Vec<Value> = (0..40)
        .map(|i| {
            json!({
                "sessionId": format!("w{i}"), "cwd": format!("/wt/{i}"), "managed": true, "status": "idle",
                "worktree": {"path": format!("/wt/{i}"), "repo": "/repo", "branch": format!("wt-{i}")}
            })
        })
        .collect();
    sessions.push(json!({"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"}));
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        live(&mut root).machines.list = serde_json::from_value(json!([{
            "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.60.0", "canRemoveWorktree": true,
            "canLaunch": true, "canNameWorktree": true,
            "folders": (0..40).map(|i| format!("/home/me/f{i}")).collect::<Vec<_>>(),
            "repos": [{"path": "/repo", "worktrees": worktrees}],
            "sessions": sessions
        }]))
        .expect("a working server");
        root
    });
    cx.update(|window, _| window.activate_window());
    cx.simulate_resize(size(px(1280.), px(1000.)));
    root.update_in(cx, |root, window, cx| {
        // As `Root::new` listens to the fields.
        for index in FIELDS {
            let field = root.field(index, cx).clone();
            cx.subscribe_in(&field, window, move |root, _, event, window, cx| {
                root.input_event(index, event, window, cx)
            })
            .detach();
        }
    });
    settle(&root, cx);
    (root, cx)
}

fn live(root: &mut Root) -> &mut Live {
    let Screen::Connected(live) = &mut root.screen else {
        unreachable!("the tests' window is connected")
    };
    live
}

/// The row of the command palette picked, while it is open.
fn palette(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<usize> {
    root.read_with(cx, |root, cx| {
        let list = root.overlay.read(cx).palette.as_ref()?;
        Some(list.highlighted().unwrap_or_default())
    })
}

/// What `read` makes of the dialog open, the clone palette among them.
fn dialog<T>(root: &Entity<Root>, cx: &mut VisualTestContext, read: impl FnOnce(&Dialog) -> T) -> Option<T> {
    root.read_with(cx, |root, cx| match &root.screen {
        Screen::Connected(live) => live.dialog(cx).map(read),
        _ => None,
    })
}

/// The row picked of the clone palette.
fn clone_row(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<usize> {
    dialog(root, cx, |dialog| match dialog {
        Dialog::ClonePalette(d) => d.list.highlighted().unwrap_or_default(),
        _ => usize::MAX,
    })
}

fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
}

/// Drawn until what is measured as it is drawn is known.
fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..3 {
        redraw(root, cx);
    }
}

/// Does `f` in the window, as a press does, and draws it; then the keyboard is used, after which gpui draws all of the
/// window again.
fn act(root: &Entity<Root>, cx: &mut VisualTestContext, f: impl FnOnce(&mut Root, &mut Window, &mut Context<Root>)) {
    root.update_in(cx, f);
    cx.simulate_keystrokes("f1");
    settle(root, cx);
}

fn open_palette(root: &Entity<Root>, cx: &mut VisualTestContext) {
    act(root, cx, |root, window, cx| root.toggle_palette(window, cx));
}

fn open_clone(root: &Entity<Root>, cx: &mut VisualTestContext) {
    act(root, cx, |root, window, cx| root.open_clone_palette(window, cx));
}

fn wt(i: usize) -> String {
    worktree::key("m1", &format!("/wt/{i}"))
}

fn at(cx: &mut VisualTestContext, id: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} is not drawn"))
}

/// How many times the window's state and the conversation were drawn again as `act` was done.
fn drawn_by(
    root: &Entity<Root>,
    cx: &mut VisualTestContext,
    act: impl FnOnce(&mut VisualTestContext),
) -> (usize, usize) {
    let conversation = root.read_with(cx, |root, _| root.conversation_shown());
    let times = || (drawn::times(root.entity_id()), drawn::times(conversation));
    let before = times();
    act(cx);
    cx.run_until_parked();
    let after = times();
    (after.0 - before.0, after.1 - before.1)
}

fn move_to(cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_mouse_move(at, None, Modifiers::none());
}

/// The mouse at `at`, whose first move after the keyboard draws all of the window again.
fn rest_at(cx: &mut VisualTestContext, at: Point<Pixels>) {
    move_to(cx, at);
    cx.run_until_parked();
}

fn scroll(cx: &mut VisualTestContext, at: Point<Pixels>, by: f32) {
    cx.simulate_event(ScrollEvent {
        position: at,
        delta: ScrollDelta::Pixels(point(px(0.), px(by))),
        ..Default::default()
    });
}

fn value(root: &Entity<Root>, cx: &mut VisualTestContext, index: usize) -> String {
    root.read_with(cx, |root, cx| root.value(index, cx))
}

fn focus_of(root: &Entity<Root>, cx: &mut VisualTestContext, index: usize) -> FocusHandle {
    root.read_with(cx, |root, cx| root.focus(index, cx))
}

fn focused(cx: &mut VisualTestContext, focus: &FocusHandle) -> bool {
    cx.update(|window, _| focus.is_focused(window))
}

/// The IME converting `text` in the field `index`.
fn convert(root: &Entity<Root>, cx: &mut VisualTestContext, index: usize, text: &str) -> Entity<TextInput> {
    let field = root.read_with(cx, |root, cx| root.field(index, cx).clone());
    cx.update(|window, cx| {
        field.update(cx, |field, cx| {
            field.replace_and_mark_text_in_range(None, text, None, window, cx)
        })
    });
    field
}

// 完了の条件 1.
#[gpui::test]
fn the_palettes_and_the_dialogs_are_typed_in_none_of_the_window_s_fields(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    root.read_with(cx, |root, cx| {
        for index in FIELDS {
            let field = root.field(index, cx);
            assert!(!root.inputs.contains(field), "{index} is theirs");
            assert!(root.message_box(cx) != *field, "{index} is theirs");
        }
    });
}

// 完了の条件 2.
#[gpui::test]
fn the_pointer_over_the_palette_picks_its_rows_and_draws_only_it(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    open_palette(&root, cx);
    let from = at(cx, "palette-search").center();
    rest_at(cx, from);
    for (row, id) in [(1, "palette-row-1"), (3, "palette-row-3"), (0, "palette-row-0")] {
        let over = at(cx, id).center();
        assert_eq!(drawn_by(&root, cx, |cx| move_to(cx, over)), (0, 0), "over {id}");
        assert_eq!(palette(&root, cx), Some(row));
    }
}

// 完了の条件 2: another search starts from the first row, though the window's state is not drawn.
#[gpui::test]
fn typing_and_the_arrows_in_the_palette_draw_only_it(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    open_palette(&root, cx);
    let drawn = drawn_by(&root, cx, |cx| {
        cx.simulate_keystrokes("down");
        cx.simulate_keystrokes("down");
    });
    assert_eq!((drawn, palette(&root, cx)), ((0, 0), Some(2)));
    let drawn = drawn_by(&root, cx, |cx| cx.simulate_input("wt-3"));
    assert_eq!((drawn, palette(&root, cx)), ((0, 0), Some(0)), "the first row again");
    assert_eq!(value(&root, cx, PALETTE), "wt-3");
    let drawn = drawn_by(&root, cx, |cx| cx.simulate_keystrokes("up"));
    assert_eq!(drawn, (0, 0));
    assert!(palette(&root, cx) > Some(1), "round to the last");
}

// 完了の条件 2.
#[gpui::test]
fn scrolling_the_palette_draws_only_it_and_it_stays_scrolled(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    open_palette(&root, cx);
    let over = at(cx, "palette-row-3").center();
    rest_at(cx, over);
    let top = at(cx, "palette-row-5").top();
    assert_eq!(drawn_by(&root, cx, |cx| scroll(cx, over, -60.)), (0, 0));
    assert_eq!(at(cx, "palette-row-5").top(), top - px(60.));
    settle(&root, cx);
    assert_eq!(
        at(cx, "palette-row-5").top(),
        top - px(60.),
        "the window's state drawn again"
    );
}

// 完了の条件 2.
#[gpui::test]
fn the_pointer_the_keys_and_typing_in_the_clone_palette_draw_only_it(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    open_clone(&root, cx);
    let drawn = drawn_by(&root, cx, |cx| cx.simulate_input("owner/repo"));
    assert_eq!(drawn, (0, 0), "typing");
    cx.simulate_keystrokes("enter");
    settle(&root, cx);
    let drawn = drawn_by(&root, cx, |cx| {
        cx.simulate_keystrokes("down");
        cx.simulate_keystrokes("down");
    });
    assert_eq!((drawn, clone_row(&root, cx)), ((0, 0), Some(2)), "the arrows");
    let drawn = drawn_by(&root, cx, |cx| cx.simulate_input("f"));
    assert_eq!((drawn, clone_row(&root, cx)), ((0, 0), Some(0)), "the first row again");

    let list = at(cx, "clone-palette-scroll");
    let field = at(cx, "clone-palette-box").center();
    rest_at(cx, field);
    let drawn = drawn_by(&root, cx, |cx| {
        move_to(cx, list.center());
        cx.run_until_parked();
        move_to(cx, list.center() + point(px(0.), px(80.)));
    });
    assert_eq!(drawn, (0, 0), "the pointer");
    assert!(clone_row(&root, cx) > Some(0), "the row under it is picked");
}

// 完了の条件 2.
#[gpui::test]
fn scrolling_the_clone_palette_draws_only_it_and_it_stays_scrolled(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    open_clone(&root, cx);
    cx.simulate_input("owner/repo");
    cx.simulate_keystrokes("enter");
    settle(&root, cx);
    let over = at(cx, "clone-palette-scroll").center();
    rest_at(cx, over);
    let top = at(cx, "clone-palette-list").top();
    assert_eq!(drawn_by(&root, cx, |cx| scroll(cx, over, -40.)), (0, 0));
    assert_eq!(at(cx, "clone-palette-list").top(), top - px(40.));
    settle(&root, cx);
    assert_eq!(
        at(cx, "clone-palette-list").top(),
        top - px(40.),
        "the window's state drawn again"
    );
}

// 完了の条件 2: the names say what they become, though the window's state is not drawn.
#[gpui::test]
fn typing_in_the_dialogs_draws_only_them(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    act(&root, cx, |root, window, cx| {
        root.open_worktree_name(&wt(0), window, cx)
    });
    assert_eq!(drawn_by(&root, cx, |cx| cx.simulate_input("調べもの")), (0, 0));
    assert_eq!(value(&root, cx, WORKTREE_NAME), "調べもの");

    act(&root, cx, |root, window, cx| {
        root.close_modal(cx);
        root.open_worktree_names(vec![wt(1), wt(2)], cx);
        window.focus(&root.focus(NAMES_SEARCH, cx), cx);
    });
    assert_eq!(drawn_by(&root, cx, |cx| cx.simulate_input("wt")), (0, 0));
    cx.simulate_keystrokes("tab");
    settle(&root, cx);
    assert_eq!(drawn_by(&root, cx, |cx| cx.simulate_input("feat")), (0, 0));
    assert_eq!(
        (value(&root, cx, NAMES_SEARCH), value(&root, cx, NAMES_REPLACE)),
        ("wt".to_owned(), "feat".to_owned())
    );
}

// 完了の条件 2.
#[gpui::test]
fn the_pointer_over_a_dialog_and_ticking_its_box_draw_only_it(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    act(&root, cx, |root, _, cx| root.open_worktree_remove(&wt(0), cx));
    let ticked = |cx: &mut VisualTestContext| {
        dialog(&root, cx, |dialog| match dialog {
            Dialog::WorktreeRemove(d) => d.delete_branch,
            _ => panic!("another dialog"),
        })
    };
    assert_eq!(ticked(cx), Some(true));
    let dialog = at(cx, "worktree-remove-dialog");
    let tick = at(cx, "delete-branch-box").center();
    rest_at(cx, dialog.origin + point(px(8.), px(8.)));
    assert_eq!(drawn_by(&root, cx, |cx| move_to(cx, tick)), (0, 0), "over its box");
    // gpui draws all of the window as an element that can be clicked is pressed and as it is let go: Space, which does
    // not, tells what the box itself draws. The first key draws all of it too.
    cx.simulate_click(tick, Modifiers::none());
    cx.simulate_keystrokes("f1");
    cx.run_until_parked();
    assert_eq!(ticked(cx), Some(false));
    let drawn = drawn_by(&root, cx, |cx| cx.simulate_keystrokes("space"));
    assert_eq!((drawn, ticked(cx)), ((0, 0), Some(true)));
}

// 完了の条件 2.
#[gpui::test]
fn scrolling_a_dialog_draws_only_it_and_it_stays_scrolled(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    cx.simulate_resize(size(px(1280.), px(260.)));
    act(&root, cx, |root, window, cx| root.open_repos(window, cx));
    let frame = at(cx, "repos-dialog");
    // On its title, over none of the lists in it.
    let over = point(frame.left() + px(60.), frame.top() + px(30.));
    rest_at(cx, over);
    let field = focus_of_repo_field(&root, cx);
    assert!(focused(cx, &field), "the field of the first working server");
    let seen = |cx: &mut VisualTestContext| at(cx, "registered-repos-m1").top();
    let top = seen(cx);
    assert_eq!(drawn_by(&root, cx, |cx| scroll(cx, over, -30.)), (0, 0));
    assert_eq!(seen(cx), top - px(30.));
    settle(&root, cx);
    assert_eq!(seen(cx), top - px(30.), "the window's state drawn again");
    assert!(focused(cx, &field), "it keeps the focus");
}

fn focus_of_repo_field(root: &Entity<Root>, cx: &mut VisualTestContext) -> FocusHandle {
    root.read_with(cx, |root, cx| {
        root.dialog_focus.repo_fields["m1"].read(cx).focus_handle(cx)
    })
}

// 完了の条件 2.
#[gpui::test]
fn a_palette_s_and_a_dialog_s_fields_keep_the_focus_and_the_text_as_the_rest_is_drawn(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    open_palette(&root, cx);
    cx.simulate_input("wt-1");
    settle(&root, cx);
    let search = focus_of(&root, cx, PALETTE);
    assert!(focused(cx, &search));
    assert_eq!(value(&root, cx, PALETTE), "wt-1");
    cx.simulate_keystrokes("escape");
    act(&root, cx, |root, window, cx| {
        root.open_worktree_name(&wt(0), window, cx)
    });
    cx.simulate_input("調べもの");
    settle(&root, cx);
    let name = focus_of(&root, cx, WORKTREE_NAME);
    assert!(focused(cx, &name));
    assert_eq!(value(&root, cx, WORKTREE_NAME), "調べもの");
}

/// The row of the open palette the highlight lies on, of the first four.
fn lit(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<usize> {
    settle(root, cx);
    let highlight = cx.debug_bounds("spotlight-search-highlight")?;
    ["palette-row-0", "palette-row-1", "palette-row-2", "palette-row-3"]
        .into_iter()
        .position(|row| {
            cx.debug_bounds(row)
                .is_some_and(|row| (row.top(), row.size.height) == (highlight.top(), highlight.size.height))
        })
}

/// How many rows the command palette finds.
fn found(root: &Entity<Root>, cx: &mut VisualTestContext) -> usize {
    root.read_with(cx, |root, cx| root.palette_rows(cx, |_, rows| rows.len()))
}

/// The working servers become those `machines` lists, and what they were is given back.
fn served(root: &Entity<Root>, cx: &mut VisualTestContext, machines: Vec<MachineInfo>) -> Vec<MachineInfo> {
    let mut before = Vec::new();
    act(root, cx, |root, _, cx| {
        let list = &mut live(root).machines.list;
        before = list.to_vec();
        *list = machines.into();
        cx.notify();
    });
    before
}

// 4rtofl/Gasho.GPUI#1129 の完了の条件 1: 端で回り、Tab は行を動かさず、Enter は選んだ行を行い、Esc は閉じる.
#[gpui::test]
fn the_arrows_go_round_the_palette_and_enter_runs_the_row_lit(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    open_palette(&root, cx);
    cx.simulate_input("wt-7");
    // The worktree and its session.
    assert_eq!((found(&root, cx), lit(&root, cx)), (2, Some(0)));
    for (key, row) in [("up", 1), ("down", 0), ("down", 1), ("tab", 1)] {
        cx.simulate_keystrokes(key);
        assert_eq!((palette(&root, cx), lit(&root, cx)), (Some(row), Some(row)), "{key}");
    }
    cx.simulate_keystrokes("escape");
    assert_eq!(palette(&root, cx), None);
    open_palette(&root, cx);
    assert_eq!(
        (palette(&root, cx), value(&root, cx, PALETTE)),
        (Some(0), String::new())
    );

    cx.simulate_input("wt-7");
    cx.simulate_keystrokes("down enter");
    cx.run_until_parked();
    assert_eq!(palette(&root, cx), None);
    root.read_with(cx, |root, _| {
        let Screen::Connected(live) = &root.screen else {
            panic!("connected")
        };
        assert!(matches!(&live.route, Route::Session { session_id, .. } if session_id == "w7"));
    });
}

// 4rtofl/Gasho.GPUI#1129 の完了の条件 1・5: 同じ検索のまま行が消えて戻っても、選んだ所に戻る. 行が無いあいだに ↑↓ を押すと、最初の行になる.
#[gpui::test]
fn the_row_of_the_palette_keeps_its_place_as_the_rows_come_and_go_but_not_past_the_arrows(app: &mut TestAppContext) {
    for (keys, row) in [("f1", 1), ("down", 0), ("up", 0)] {
        let (root, cx) = window(app);
        open_palette(&root, cx);
        cx.simulate_input("wt-7");
        cx.simulate_keystrokes("down");
        assert_eq!(lit(&root, cx), Some(1));
        let machines = served(&root, cx, Vec::new());
        assert_eq!(found(&root, cx), 0);
        // There is nothing to run.
        cx.simulate_keystrokes("enter");
        cx.simulate_keystrokes(keys);
        assert!(palette(&root, cx).is_some());
        served(&root, cx, machines);
        assert_eq!((found(&root, cx), lit(&root, cx)), (2, Some(row)), "{keys}");
    }
}

// 4rtofl/Gasho.GPUI#1129 の完了の条件 1: 行が減ると最後の行が選ばれ、Enter と ↑↓ はそこから続く.
#[gpui::test]
fn with_fewer_rows_than_the_one_picked_the_palette_picks_its_last(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    open_palette(&root, cx);
    cx.simulate_input("wt-7");
    cx.simulate_keystrokes("down");
    let machines = served(&root, cx, Vec::new());
    let mut fewer = machines.clone();
    fewer[0].sessions.retain(|s| s.session_id != "w7");
    served(&root, cx, fewer);
    assert_eq!((found(&root, cx), lit(&root, cx)), (1, Some(0)));
    served(&root, cx, machines.clone());
    assert_eq!(lit(&root, cx), Some(1), "back where it was");

    let mut fewer = machines.clone();
    fewer[0].sessions.retain(|s| s.session_id != "w7");
    served(&root, cx, fewer);
    cx.simulate_keystrokes("down");
    served(&root, cx, machines);
    assert_eq!(lit(&root, cx), Some(0), "round from the last of the fewer");
}

// 4rtofl/Gasho.GPUI#1129 の完了の条件 1.
#[gpui::test]
fn the_arrows_go_round_the_clone_palette_and_each_step_starts_at_its_first_row(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    act(&root, cx, |root, _, _| {
        let live = live(root);
        live.cloneable.sent("m1", "read".into());
        let repos = ["web", "app"].map(|name| CloneableRepo {
            owner: "me".into(),
            name: name.into(),
            description: None,
            language: None,
        });
        live.cloneable
            .answered("read", Ok(repos.to_vec()), web_time::Instant::now());
    });
    let picked = |cx: &mut VisualTestContext| {
        dialog(&root, cx, |dialog| match dialog {
            Dialog::ClonePalette(d) => d.step.clone(),
            _ => panic!("another dialog"),
        })
    };
    open_clone(&root, cx);
    for (key, row) in [("up", 1), ("down", 0), ("down", 1)] {
        cx.simulate_keystrokes(key);
        assert_eq!(clone_row(&root, cx), Some(row), "{key}");
    }
    cx.simulate_keystrokes("enter");
    settle(&root, cx);
    assert!(matches!(picked(cx), Some(Step::Place { .. })));
    // The box is as empty as it was.
    assert_eq!(clone_row(&root, cx), Some(0), "the next step");

    cx.simulate_keystrokes("up");
    let last = clone_row(&root, cx).expect("it is open");
    assert!(last > 1);
    let machines = served(&root, cx, Vec::new());
    cx.simulate_keystrokes("down");
    let mut fewer = machines.clone();
    fewer[0].folders.truncate(1);
    fewer[0].repos = None;
    served(&root, cx, fewer);
    served(&root, cx, machines);
    assert_eq!(clone_row(&root, cx), Some(last), "back where it was");
    // Tab goes to what was picked, and leaves the row.
    cx.simulate_keystrokes("tab");
    assert_eq!(clone_row(&root, cx), Some(last));
    cx.simulate_keystrokes("tab");
    cx.simulate_keystrokes("down down enter");
    settle(&root, cx);
    assert!(matches!(picked(cx), Some(Step::Name { place, .. }) if place.path == "/home/me/f1"));

    cx.simulate_keystrokes("escape");
    assert!(dialog(&root, cx, |_| ()).is_none());
}

// The last opened is on top, and Esc closes one at a time from there; the focus goes back where each took it from.
#[gpui::test]
fn esc_closes_the_palette_over_a_dialog_before_it_and_the_focus_goes_back_by_turns(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    let message = focus_of(&root, cx, INPUT);
    act(&root, cx, |_, window, cx| window.focus(&message, cx));
    act(&root, cx, |root, window, cx| {
        root.open_worktree_name(&wt(0), window, cx)
    });
    let name = focus_of(&root, cx, WORKTREE_NAME);
    assert!(focused(cx, &name));
    open_palette(&root, cx);
    let search = focus_of(&root, cx, PALETTE);
    assert!(focused(cx, &search));

    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(palette(&root, cx), None);
    assert!(dialog(&root, cx, |_| ()).is_some(), "the dialog under it stays");
    assert!(focused(cx, &name));

    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(dialog(&root, cx, |_| ()).is_none());
    assert!(focused(cx, &message));
}

// What the IME converts takes the keys first: Enter runs no row and Esc closes nothing.
#[gpui::test]
fn the_keys_of_what_is_being_converted_reach_neither_the_palettes_nor_the_dialogs(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    open_palette(&root, cx);
    let field = convert(&root, cx, PALETTE, "せっしょん");
    for key in ["enter", "escape", "down"] {
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
        assert_eq!(palette(&root, cx), Some(0), "{key} is the IME's");
    }
    cx.update(|window, cx| field.update(cx, |field, cx| field.unmark_text(window, cx)));
    cx.simulate_keystrokes("escape");
    assert_eq!(palette(&root, cx), None, "converted, Esc closes the palette");

    open_clone(&root, cx);
    let field = convert(&root, cx, CLONE_QUERY, "おーなー");
    for key in ["enter", "escape", "down"] {
        cx.simulate_keystrokes(key);
        cx.run_until_parked();
        assert_eq!(clone_row(&root, cx), Some(0), "{key} is the IME's");
    }
    cx.update(|window, cx| field.update(cx, |field, cx| field.unmark_text(window, cx)));
    cx.simulate_keystrokes("escape");
    assert!(dialog(&root, cx, |_| ()).is_none(), "converted, Esc closes it");
}

// Back and forward, a press and the wheel are not the screen's while something is over it.
#[gpui::test]
fn what_is_under_a_palette_or_a_dialog_gets_neither_the_keys_nor_the_mouse(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    act(&root, cx, |root, _, cx| root.go(Route::Home, cx));
    let back = if cfg!(target_os = "macos") { "cmd-[" } else { "alt-left" };
    let home = |cx: &mut VisualTestContext| {
        root.read_with(
            cx,
            |root, _| matches!(&root.screen, Screen::Connected(live) if live.route == Route::Home),
        )
    };
    let away = point(px(20.), px(990.));
    type Open = fn(&mut Root, &mut Window, &mut Context<Root>);
    let opens: [(&str, Open); 3] = [
        ("the palette", |root, window, cx| root.toggle_palette(window, cx)),
        ("the clone palette", |root, window, cx| {
            root.open_clone_palette(window, cx)
        }),
        ("a dialog", |root, _, cx| root.open_worktree_remove(&wt(0), cx)),
    ];
    for (name, open) in opens {
        act(&root, cx, open);
        cx.simulate_keystrokes(back);
        cx.run_until_parked();
        assert!(home(cx), "back, under {name}");
        // A press beside it closes it, and presses nothing under it.
        cx.simulate_click(away, Modifiers::none());
        cx.run_until_parked();
        assert_eq!(palette(&root, cx), None, "{name}");
        assert!(dialog(&root, cx, |_| ()).is_none(), "{name}");
        assert!(home(cx), "a press beside {name}");
    }
    cx.simulate_keystrokes(back);
    cx.run_until_parked();
    assert!(!home(cx), "with none open, back goes back");
}

/// Removing wt-0, waiting for its answer.
fn waiting(root: &mut Root, cx: &mut Context<Root>) {
    root.open_worktree_remove(&wt(0), cx);
    if let Some(Dialog::WorktreeRemove(d)) = &mut root.overlay.as_mut(cx).dialog {
        d.busy = Some("r1".into());
    }
    cx.notify();
}

// The connection lost, a dialog stays and says that what it waited for is not known; the palette stays too.
#[gpui::test]
fn a_dialog_and_the_palette_outlive_a_lost_connection(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    act(&root, cx, |root, _, cx| waiting(root, cx));
    cx.simulate_keystrokes("escape");
    assert!(dialog(&root, cx, Dialog::busy) == Some(true), "it waits for its answer");
    open_palette(&root, cx);
    root.update(cx, |root, cx| {
        root.ws_event(ws::Event::Reconnecting { error: "lost".into() }, cx);
        cx.notify();
    });
    cx.run_until_parked();
    assert_eq!(palette(&root, cx), Some(0));
    let told = dialog(&root, cx, |dialog| match dialog {
        Dialog::WorktreeRemove(d) => (d.busy.clone(), d.error.clone()),
        _ => panic!("another dialog"),
    });
    assert_eq!(told, Some((None, Some(result_lost().into()))));
}

// Signed out, nothing of them is left for who signs in next: neither open nor typed.
#[gpui::test]
fn nothing_of_the_palettes_and_the_dialogs_outlives_a_sign_out(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    act(&root, cx, |root, window, cx| {
        root.open_worktree_name(&wt(0), window, cx)
    });
    cx.simulate_input("調べもの");
    open_palette(&root, cx);
    cx.simulate_input("wt-1");
    root.update(cx, |root, cx| {
        root.ws_event(ws::Event::Unauthorized, cx);
        cx.notify();
    });
    cx.run_until_parked();
    assert_eq!(palette(&root, cx), None);
    assert!(cx.debug_bounds("palette").is_none());
    assert!(cx.debug_bounds("worktree-name-dialog").is_none());
    for index in FIELDS {
        assert_eq!(value(&root, cx, index), "", "{index}");
    }
    root.read_with(cx, |root, cx| assert!(!root.dialog_open(cx)));
}

// A dialog opened in place of another closes it, and the palette with it.
#[gpui::test]
fn a_dialog_opened_closes_the_palette_and_the_dialog_before_it(app: &mut TestAppContext) {
    let (root, cx) = window(app);
    act(&root, cx, |root, _, cx| root.open_worktree_remove(&wt(0), cx));
    open_palette(&root, cx);
    act(&root, cx, |root, _, cx| {
        root.open_dialog(Dialog::Repos(Repos::default()), cx);
    });
    assert_eq!(palette(&root, cx), None);
    assert!(cx.debug_bounds("worktree-remove-dialog").is_none());
    assert_eq!(dialog(&root, cx, |d| matches!(d, Dialog::Repos(_))), Some(true));
}
