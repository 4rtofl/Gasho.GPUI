// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The launch form's dialog as a view of its own (4rtofl/Gasho.Epic#1884): what is done in it draws neither the rest
//! of the window's state nor the conversation again, and it keeps where it is scrolled to, its focus and what is typed
//! in it.

use gpui::{
    Bounds, EntityInputHandler, Focusable, Modifiers, Pixels, Point, ScrollDelta, ScrollEvent, TestAppContext,
    VisualTestContext, point, size,
};
use serde_json::json;

use super::super::input::TextInput;
use super::super::parts::{drawn, window_for_test};
use super::super::tests::root_for_test;
use super::super::{LAUNCH_FIELDS, Route};
use super::*;

/// The launch form in its dialog over the session s1, on m1, whose folders are /a and /b, with a folder to type in and
/// 「clone する」 open.
fn dialog(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    app.update(|cx| anim::set_motion_reduced(cx, true));
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        live(&mut root).machines.list = serde_json::from_value(json!([{
            "id": "m1", "name": "box", "connected": true, "canLaunch": true, "daemonVersion": "0.11.0",
            "folders": ["/a", "/b"],
            "sessions": [{"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"}]
        }]))
        .expect("a working server");
        root
    });
    cx.update(|window, _| window.activate_window());
    cx.simulate_resize(size(px(1280.), px(1000.)));
    root.update_in(cx, |root, window, cx| {
        root.new_session(LaunchPlacement::Modal, cx);
        root.pick_launch_folder(None, cx);
        root.set_value(FOLDER, "/work", cx);
        root.toggle_tool(Tool::Clone, window, cx);
        // As `Root::new` listens to the form's fields.
        for index in LAUNCH_FIELDS {
            let field = root.field(index, cx).clone();
            cx.subscribe_in(&field, window, move |root, _, event, window, cx| {
                root.input_event(index, event, window, cx)
            })
            .detach();
        }
    });
    redraw(&root, cx);
    (root, cx)
}

fn live(root: &mut Root) -> &mut Live {
    let Screen::Connected(live) = &mut root.screen else {
        unreachable!("the tests' window is connected")
    };
    live
}

fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
}

fn at(cx: &mut VisualTestContext, id: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} is not drawn"))
}

fn open(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    root.read_with(cx, |root, cx| root.dialog_open(cx))
}

fn value(root: &Entity<Root>, cx: &mut VisualTestContext, index: usize) -> String {
    root.read_with(cx, |root, cx| root.value(index, cx))
}

/// How many times the window's state and the conversation were drawn.
fn drawn_times(root: &Entity<Root>, cx: &mut VisualTestContext) -> (usize, usize) {
    let conversation = root.read_with(cx, |root, _| root.parts.conversation.entity_id());
    (drawn::times(root.entity_id()), drawn::times(conversation))
}

/// How many times each was drawn again as `act` was done.
fn drawn_by(
    root: &Entity<Root>,
    cx: &mut VisualTestContext,
    act: impl FnOnce(&mut VisualTestContext),
) -> (usize, usize) {
    let before = drawn_times(root, cx);
    act(cx);
    cx.run_until_parked();
    let after = drawn_times(root, cx);
    (after.0 - before.0, after.1 - before.1)
}

fn move_to(cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_mouse_move(at, None, Modifiers::none());
}

/// gpui draws the whole window again as the keyboard is used after the mouse.
fn on_the_keyboard(cx: &mut VisualTestContext) {
    cx.simulate_keystrokes("f1");
    cx.run_until_parked();
}

/// The field `index` of the form with the focus.
fn focus_field(root: &Entity<Root>, cx: &mut VisualTestContext, index: usize) -> Entity<TextInput> {
    let field = root.read_with(cx, |root, cx| root.field(index, cx).clone());
    cx.update(|window, cx| window.focus(&field.focus_handle(cx), cx));
    cx.run_until_parked();
    field
}

fn focused(field: &Entity<TextInput>, cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| field.focus_handle(cx).is_focused(window))
}

// 完了の条件 1.
#[gpui::test]
fn the_dialog_s_form_is_typed_in_none_of_the_window_s_fields(app: &mut TestAppContext) {
    let (root, cx) = dialog(app);
    for index in LAUNCH_FIELDS {
        let field = focus_field(&root, cx, index);
        let window_s = root.read_with(cx, |root, cx| {
            root.inputs.contains(&field) || root.message_box(cx) == field
        });
        assert!(!window_s, "{index} is the form's");
    }
    focus_field(&root, cx, LAUNCH_NAME);
    cx.simulate_input("調べもの");
    cx.run_until_parked();
    assert_eq!(value(&root, cx, LAUNCH_NAME), "調べもの", "it is what the form sends");
}

// 完了の条件 2.
#[gpui::test]
fn the_pointer_over_the_dialog_draws_only_its_form(app: &mut TestAppContext) {
    let (root, cx) = dialog(app);
    let from = at(cx, "launcher-header").center();
    move_to(cx, from);
    cx.run_until_parked();
    for id in ["launch", "launch-name-label", "clone-here", "launch-machine-label"] {
        let over = at(cx, id).center();
        assert_eq!(drawn_by(&root, cx, |cx| move_to(cx, over)), (0, 0), "over {id}");
    }
}

// 完了の条件 2.
#[gpui::test]
fn typing_in_the_dialog_s_form_draws_only_it(app: &mut TestAppContext) {
    let (root, cx) = dialog(app);
    for index in [LAUNCH_NAME, FOLDER, CLONE_REPO] {
        focus_field(&root, cx, index);
        on_the_keyboard(cx);
        assert_eq!(drawn_by(&root, cx, |cx| cx.simulate_input("a/b")), (0, 0), "in {index}");
    }
    // The folder's name says what the repository typed gives, though the window's state is not drawn.
    let name = root.read_with(cx, |root, cx| root.field(CLONE_AS, cx).clone());
    assert_eq!(name.read_with(cx, |name, _| name.placeholder().to_owned()), "b");
}

// 完了の条件 2.
#[gpui::test]
fn scrolling_the_dialog_draws_only_its_form_and_it_stays_scrolled(app: &mut TestAppContext) {
    let (root, cx) = dialog(app);
    cx.simulate_resize(size(px(1280.), px(300.)));
    redraw(&root, cx);
    let header = at(cx, "launcher-header");
    let over = header.center();
    move_to(cx, over);
    cx.run_until_parked();
    let drawn = drawn_by(&root, cx, |cx| {
        cx.simulate_event(ScrollEvent {
            position: over,
            delta: ScrollDelta::Pixels(point(px(0.), px(-30.))),
            ..Default::default()
        });
    });
    assert_eq!(drawn, (0, 0));
    assert_eq!(at(cx, "launcher-header").top(), header.top() - px(30.));
    redraw(&root, cx);
    assert_eq!(
        at(cx, "launcher-header").top(),
        header.top() - px(30.),
        "the window's state drawn again"
    );
}

// 完了の条件 2: what the form waits for turns, and a frame of it draws its layer alone.
#[gpui::test]
fn a_frame_of_what_turns_in_the_dialog_draws_neither_its_form_nor_the_rest(app: &mut TestAppContext) {
    let (root, cx) = dialog(app);
    root.update(cx, |root, cx| {
        root.change_launcher(cx, |launcher| launcher.working = Some((Tool::Clone, "clone".into())));
        cx.notify();
    });
    cx.run_until_parked();
    let (layer, form) = root.read_with(cx, |root, _| {
        (root.parts.over_launch.clone(), root.launch.dialog.entity_id())
    });
    assert!(layer.read_with(cx, |layer, _| layer.drew()) > 0, "something turns");
    let (form_drawn, layer_drawn) = (drawn::times(form), drawn::times(layer.entity_id()));
    let rest = drawn_by(&root, cx, |cx| cx.update(|_, cx| cx.notify(layer.entity_id())));
    assert_eq!(rest, (0, 0));
    assert_eq!(drawn::times(layer.entity_id()), layer_drawn + 1);
    assert_eq!(drawn::times(form), form_drawn);
}

// The home's form, and the dialog's over it, are two: what is typed in one is not in the other.
#[gpui::test]
fn the_dialog_s_form_and_the_home_s_under_it_keep_their_own(app: &mut TestAppContext) {
    let (root, cx) = dialog(app);
    root.update(cx, |root, cx| {
        root.close_modal(cx);
        root.go(Route::Home, cx);
        root.new_session(LaunchPlacement::Home, cx);
        root.set_value(LAUNCH_NAME, "ホームから", cx);
        root.new_session(LaunchPlacement::Modal, cx);
    });
    redraw(&root, cx);
    assert_eq!(value(&root, cx, LAUNCH_NAME), "");
    at(cx, "home-header");
    root.update(cx, |root, cx| root.close_modal(cx));
    redraw(&root, cx);
    assert_eq!(value(&root, cx, LAUNCH_NAME), "ホームから");
}

// 完了の条件 2.
#[gpui::test]
fn a_field_of_the_dialog_s_form_keeps_the_focus_and_the_text_as_the_rest_is_drawn(app: &mut TestAppContext) {
    let (root, cx) = dialog(app);
    let field = focus_field(&root, cx, LAUNCH_NAME);
    cx.simulate_input("調べもの");
    let over = at(cx, "launch").center();
    move_to(cx, over);
    redraw(&root, cx);
    assert!(focused(&field, cx));
    assert_eq!(value(&root, cx, LAUNCH_NAME), "調べもの");
}

// 完了の条件 2: so does a control, which Tab goes on from.
#[gpui::test]
fn a_control_of_the_dialog_s_form_keeps_the_focus_as_the_rest_is_drawn(app: &mut TestAppContext) {
    let (root, cx) = dialog(app);
    let tool = root.read_with(cx, |root, _| {
        root.dialog_focus
            .get(&Control::ToolClone)
            .expect("a tool")
            .handle
            .clone()
    });
    cx.update(|window, cx| window.focus(&tool, cx));
    cx.run_until_parked();
    redraw(&root, cx);
    assert!(cx.update(|window, _| tool.is_focused(window)));
    cx.simulate_keystrokes("tab");
    cx.run_until_parked();
    let repo = root.read_with(cx, |root, cx| root.field(CLONE_REPO, cx).clone());
    assert!(focused(&repo, cx), "the field drawn after it");
}

// What the form is drawn from is the window's state: changed, the form is drawn again.
#[gpui::test]
fn the_dialog_s_form_shows_what_the_window_s_state_comes_to(app: &mut TestAppContext) {
    let (root, cx) = dialog(app);
    assert!(cx.debug_bounds("launcher-no-machine").is_none());
    root.update(cx, |root, cx| {
        live(root).machines.list[0].connected = false;
        cx.notify();
    });
    cx.run_until_parked();
    at(cx, "launcher-no-machine");
}

// What the IME converts takes the keys first: Esc closes the dialog only once it is converted.
#[gpui::test]
fn the_keys_of_what_is_being_converted_do_not_reach_the_dialog(app: &mut TestAppContext) {
    let (root, cx) = dialog(app);
    let field = focus_field(&root, cx, LAUNCH_NAME);
    cx.update(|window, cx| {
        field.update(cx, |field, cx| {
            field.replace_and_mark_text_in_range(None, "しらべ", None, window, cx);
        })
    });
    cx.simulate_keystrokes("escape");
    assert!(open(&root, cx), "Esc is the IME's");
    cx.update(|window, cx| field.update(cx, |field, cx| field.unmark_text(window, cx)));
    cx.simulate_keystrokes("escape");
    assert!(!open(&root, cx), "converted, Esc closes the dialog");
}

// The connection lost, the form stays open with what was typed; signed out, it is gone, and opens empty.
#[gpui::test]
fn the_dialog_s_form_outlives_a_lost_connection_and_not_a_sign_out(app: &mut TestAppContext) {
    let (root, cx) = dialog(app);
    focus_field(&root, cx, LAUNCH_NAME);
    cx.simulate_input("調べもの");
    root.update(cx, |root, cx| {
        root.ws_event(gasho_gpui::ws::Event::Reconnecting { error: "lost".into() }, cx);
    });
    redraw(&root, cx);
    at(cx, "launcher-header");
    assert_eq!(value(&root, cx, LAUNCH_NAME), "調べもの");

    root.update(cx, |root, cx| {
        let again = root.connection.connected_for_test().clone();
        root.ws_event(gasho_gpui::ws::Event::Unauthorized, cx);
        assert!(matches!(root.screen, Screen::Pair));
        root.register_for_test(again, cx);
        // Nothing is connected to.
        live(root).ws = None;
        assert!(!root.dialog_open(cx));
        root.new_session(LaunchPlacement::Modal, cx);
    });
    redraw(&root, cx);
    assert_eq!(value(&root, cx, LAUNCH_NAME), "");
    assert_eq!(value(&root, cx, FOLDER), "");
}

#[gpui::test]
#[ignore = "run with --nocapture for timings"]
fn profile_the_pointer_over_the_dialog(app: &mut TestAppContext) {
    let (root, cx) = dialog(app);
    root.update(cx, |root, cx| {
        live(root).machines.list[0]
            .sessions
            .extend((0..500).map(|i| gasho_gpui::state::SessionInfo {
                session_id: format!("w{i}"),
                cwd: format!("/worktrees/{i}"),
                managed: true,
                ..Default::default()
            }));
        cx.notify();
    });
    cx.run_until_parked();
    let over = ["launch", "launch-name-label"].map(|part| at(cx, part).center());
    let mut times: Vec<u128> = Vec::new();
    let drawn = drawn_by(&root, cx, |cx| {
        for i in 0..60 {
            let start = std::time::Instant::now();
            move_to(cx, over[i % 2]);
            cx.run_until_parked();
            times.push(start.elapsed().as_micros());
        }
    });
    times.sort_unstable();
    eprintln!(
        "the pointer moved: median {} µs, 95% {} µs, draws {drawn:?}",
        times[30], times[57]
    );
}
