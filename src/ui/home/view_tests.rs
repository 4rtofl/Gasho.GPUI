// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The home as a view of its own (4rtofl/Gasho.Epic#1884): what is done in it draws neither the rest of the window's
//! state nor the conversation again, and it keeps where it is scrolled to, its focus and what is typed in its form.

use gpui::{
    Bounds, Entity, EntityInputHandler, Focusable, Modifiers, MouseButton, Pixels, Point, ScrollDelta, ScrollEvent,
    ScrollHandle, TestAppContext, VisualTestContext, point, px, size,
};
use serde_json::json;

use super::super::detail::layer_tests::Written;
use super::super::dialogs::Control;
use super::super::input::TextInput;
use super::super::parts::{drawn, window_for_test};
use super::super::tests::{hub_event, root_for_test};
use super::super::{CLONE_AS, CLONE_REPO, FOLDER, LAUNCH_FIELDS, LAUNCH_NAME, Tool};
use super::tile_sort_tests::config_file;
use super::*;

/// What the home keeps of its tiles.
fn tiles<'a>(root: &Root, cx: &'a App) -> &'a TileOrder {
    &root.home.read(cx).tiles
}

fn scroll(root: &Root, cx: &App) -> ScrollHandle {
    root.home.read(cx).scroll.clone()
}

/// The field `index` of the home's form, while it is open.
fn form_field(root: &Root, index: usize, cx: &App) -> Entity<TextInput> {
    root.launch.home.read(cx).fields[index].clone()
}

/// The home of a working server that starts sessions in /a or /b, with 11 sessions of Gasho's: high enough that all of
/// it is seen.
fn home(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    app.update(|cx| anim::set_motion_reduced(cx, true));
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let sessions: Vec<_> = (0..11)
            .map(|i| json!({"sessionId": format!("s{i}"), "cwd": "/repo", "managed": true, "status": "idle"}))
            .collect();
        let live = live(&mut root);
        live.machines.list = serde_json::from_value(json!([{
            "id": "m1", "name": "box", "connected": true, "canLaunch": true, "daemonVersion": "0.11.0",
            "folders": ["/a", "/b"], "sessions": sessions
        }]))
        .expect("a working server");
        live.route = Route::Home;
        live.detail = None;
        root
    });
    cx.update(|window, _| window.activate_window());
    cx.simulate_resize(size(px(1400.), px(3000.)));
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

fn at(cx: &mut VisualTestContext, id: &str) -> Bounds<Pixels> {
    // gpui looks up only a `&'static str`.
    cx.debug_bounds(id.to_owned().leak())
        .unwrap_or_else(|| panic!("{id} is not drawn"))
}

/// Where the tile `id` is taken to drag it.
fn handle(cx: &mut VisualTestContext, id: &str) -> Point<Pixels> {
    let tile = at(cx, &format!("home-tile-{id}"));
    point(tile.center().x, tile.top() + px(10.))
}

fn order(root: &Entity<Root>, cx: &mut VisualTestContext) -> Vec<&'static str> {
    root.read_with(cx, |root, cx| tiles(root, cx).ids.clone())
}

fn offset(root: &Entity<Root>, cx: &mut VisualTestContext) -> Pixels {
    root.read_with(cx, |root, cx| scroll(root, cx).offset().y)
}

/// How many times the window's state and the conversation were drawn.
fn drawn_times(root: &Entity<Root>, cx: &mut VisualTestContext) -> (usize, usize) {
    let conversation = root.read_with(cx, |root, _| root.conversation_shown());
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

/// The home's form opened, with 「clone する」 open in it.
fn open_form(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        root.new_session(LaunchPlacement::Home, cx);
        root.change_launcher(cx, |launcher| {
            launcher.folder = ("m1".into(), None);
            launcher.tool = Some(Tool::Clone);
        });
        root.set_value(FOLDER, "/work", cx);
    });
    // As `Root::new` listens to its fields.
    root.update_in(cx, |root, window, cx| {
        for index in LAUNCH_FIELDS {
            let field = form_field(root, index, cx);
            cx.subscribe_in(&field, window, move |root, _, event, window, cx| {
                root.input_event(index, event, window, cx)
            })
            .detach();
        }
    });
    redraw(root, cx);
}

/// The field `index` of the home's form with the focus.
fn focus_field(root: &Entity<Root>, cx: &mut VisualTestContext, index: usize) -> Entity<TextInput> {
    let field = root.read_with(cx, |root, cx| form_field(root, index, cx));
    cx.update(|window, cx| window.focus(&field.focus_handle(cx), cx));
    cx.run_until_parked();
    field
}

// 完了の条件 2.
#[gpui::test]
fn the_pointer_over_the_home_draws_only_it(app: &mut TestAppContext) {
    let (root, cx) = home(app);
    let card = at(cx, "home-card-s1").center();
    move_to(cx, card);
    cx.run_until_parked();
    for id in ["home-tile-machines", "home-card-s2", "home-tile-busy"] {
        let over = at(cx, id).center();
        assert_eq!(drawn_by(&root, cx, |cx| move_to(cx, over)), (0, 0), "over {id}");
    }
}

// 完了の条件 2.
#[gpui::test]
fn scrolling_the_home_draws_only_it_and_it_stays_scrolled(app: &mut TestAppContext) {
    let (root, cx) = home(app);
    cx.simulate_resize(size(px(1400.), px(400.)));
    redraw(&root, cx);
    let over = root.read_with(cx, |root, cx| scroll(root, cx).bounds().center());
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
    assert_eq!(offset(&root, cx), px(-30.));
    redraw(&root, cx);
    assert_eq!(offset(&root, cx), px(-30.), "the window's state drawn again");
}

// 完了の条件 2: what only the home shows, changed by a press.
#[gpui::test]
fn every_session_shown_draws_only_the_home(app: &mut TestAppContext) {
    let (root, cx) = home(app);
    let all = root.read_with(cx, |root, cx| {
        let buttons = tiles(root, cx).buttons.borrow();
        buttons.of("sessions").last().expect("すべて表示").clone()
    });
    cx.update(|window, cx| window.focus(&all.handle, cx));
    cx.run_until_parked();
    assert!(cx.debug_bounds("home-card-s10").is_none());
    // By a key: gpui draws the whole window again at a click itself.
    on_the_keyboard(cx);
    let drawn = drawn_by(&root, cx, |cx| cx.simulate_keystrokes("enter"));
    assert_eq!(drawn, (0, 0));
    assert!(root.read_with(cx, |root, cx| tiles(root, cx).all_sessions));
    at(cx, "home-card-s10");
}

// 完了の条件 2: the tile follows the pointer, and is kept where it is let go.
#[gpui::test]
fn a_tile_dragged_draws_only_the_home(app: &mut TestAppContext) {
    let path = config_file();
    let (root, cx) = home(app);
    root.update(cx, |root, _| root.path = Ok(path.clone()));
    let from = handle(cx, "busy");
    let idle = at(cx, "home-tile-idle");
    move_to(cx, from);
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    let to = point(idle.right() - px(10.), idle.center().y);
    let drawn = drawn_by(&root, cx, |cx| {
        cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
    });
    assert_eq!(drawn, (0, 0), "dragged");
    at(cx, "home-tile-place");
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(order(&root, cx)[..3], ["waiting", "idle", "busy"]);
    redraw(&root, cx);
    assert_eq!(order(&root, cx)[..3], ["waiting", "idle", "busy"]);
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

// A tile dragged as another screen opens is let go where it was.
#[gpui::test]
fn a_tile_is_not_dragged_on_once_another_screen_shows(app: &mut TestAppContext) {
    let (root, cx) = home(app);
    let from = handle(cx, "busy");
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(
        from + point(px(40.), px(0.)),
        Some(MouseButton::Left),
        Modifiers::none(),
    );
    let dragging = |cx: &mut VisualTestContext| root.read_with(cx, |root, cx| tiles(root, cx).sort.dragging());
    assert!(dragging(cx));
    root.update(cx, |root, cx| root.go(Route::Devices, cx));
    redraw(&root, cx);
    assert!(!dragging(cx));
    root.update(cx, |root, cx| root.go(Route::Home, cx));
    redraw(&root, cx);
    assert!(cx.debug_bounds("home-tile-place").is_none());
    assert_eq!(order(&root, cx), TILE_IDS);
}

// 完了の条件 2: the arrows on a tile's handle.
#[gpui::test]
fn a_tile_moved_by_a_key_draws_only_the_home_and_keeps_the_focus(app: &mut TestAppContext) {
    let path = config_file();
    let (root, cx) = home(app);
    root.update(cx, |root, _| root.path = Ok(path.clone()));
    let grip = root.read_with(cx, |root, cx| tiles(root, cx).focus["busy"].handle.clone());
    cx.update(|window, cx| window.focus(&grip, cx));
    cx.run_until_parked();
    let right = Keystroke::parse("right").expect("a key");
    let drawn = drawn_by(&root, cx, |cx| {
        root.update(cx, |root, cx| root.home_tile_key("busy", &right, cx));
    });
    assert_eq!(drawn, (0, 0));
    assert_eq!(order(&root, cx)[..2], ["waiting", "busy"]);
    redraw(&root, cx);
    assert!(cx.update(|window, _| grip.is_focused(window)), "it can be moved on");
    std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
}

// An order that could not be kept is said over the screen, which is the window's.
#[gpui::test]
fn an_order_not_kept_is_said_and_goes_back(app: &mut TestAppContext) {
    let (root, cx) = home(app);
    let right = Keystroke::parse("right").expect("a key");
    root.update(cx, |root, cx| root.home_tile_key("busy", &right, cx));
    cx.run_until_parked();
    let said = root.read_with(cx, |root, _| root.notice.clone());
    assert!(said.is_some_and(|said| said.starts_with("ホームの並びを保存できませんでした。")));
    assert_eq!(order(&root, cx), TILE_IDS);
}

// 完了の条件 1.
#[gpui::test]
fn the_home_s_form_is_typed_in_none_of_the_window_s_fields(app: &mut TestAppContext) {
    let (root, cx) = home(app);
    let own = |cx: &mut VisualTestContext| {
        root.read_with(cx, |root, cx| {
            let fields = root.inputs.iter().cloned().chain([root.message_box(cx)]);
            fields.map(|field| field.entity_id()).collect::<Vec<_>>()
        })
    };
    let window = own(cx);
    open_form(&root, cx);
    assert_eq!(own(cx), window, "the window keeps its own");
    for index in LAUNCH_FIELDS {
        let field = focus_field(&root, cx, index);
        assert!(!window.contains(&field.entity_id()), "{index} is the home's");
    }
    focus_field(&root, cx, LAUNCH_NAME);
    cx.simulate_input("調べもの");
    cx.run_until_parked();
    assert_eq!(
        root.read_with(cx, |root, cx| root.value(LAUNCH_NAME, cx)),
        "調べもの",
        "it is what the form sends"
    );
}

// 完了の条件 2.
#[gpui::test]
fn typing_in_the_home_s_form_draws_only_the_home(app: &mut TestAppContext) {
    let (root, cx) = home(app);
    open_form(&root, cx);
    for index in [LAUNCH_NAME, FOLDER, CLONE_REPO] {
        focus_field(&root, cx, index);
        on_the_keyboard(cx);
        let drawn = drawn_by(&root, cx, |cx| cx.simulate_input("a/b"));
        assert_eq!(drawn, (0, 0), "in {index}");
    }
    // The folder's name says what the repository typed gives, though the window's state is not drawn.
    let name = root.read_with(cx, |root, cx| form_field(root, CLONE_AS, cx));
    assert_eq!(name.read_with(cx, |name, _| name.placeholder().to_owned()), "b");
}

// The tool open shows once a folder is typed, and Tab comes to its button.
#[gpui::test]
fn a_button_that_comes_as_a_folder_is_typed_takes_the_focus(app: &mut TestAppContext) {
    let (root, cx) = home(app);
    open_form(&root, cx);
    root.update(cx, |root, cx| root.set_value(FOLDER, "", cx));
    redraw(&root, cx);
    let button =
        |cx: &mut VisualTestContext| root.read_with(cx, |root, _| root.dialog_focus.get(&Control::CloneHere).is_some());
    assert!(!button(cx));
    focus_field(&root, cx, FOLDER);
    cx.simulate_input("/");
    cx.run_until_parked();
    assert!(button(cx));
}

// 完了の条件 2.
#[gpui::test]
fn a_field_of_the_home_s_form_keeps_the_focus_and_the_text_as_the_rest_is_drawn(app: &mut TestAppContext) {
    let (root, cx) = home(app);
    open_form(&root, cx);
    let field = focus_field(&root, cx, LAUNCH_NAME);
    cx.simulate_input("調べもの");
    let over = at(cx, "home-card-s1").center();
    move_to(cx, over);
    redraw(&root, cx);
    assert!(cx.update(|window, cx| field.focus_handle(cx).is_focused(window)));
    assert_eq!(field.read_with(cx, |field, _| field.text().to_owned()), "調べもの");
}

// The form under a dialog is drawn with what was typed in it, and is typed in again once the dialog closes; the
// dialog's own is empty.
#[gpui::test]
fn the_home_s_form_waits_under_the_dialog_with_what_was_typed(app: &mut TestAppContext) {
    let (root, cx) = home(app);
    open_form(&root, cx);
    let field = focus_field(&root, cx, LAUNCH_NAME);
    cx.simulate_input("ホームから");
    let value = |cx: &mut VisualTestContext| root.read_with(cx, |root, cx| root.value(LAUNCH_NAME, cx));
    root.update(cx, |root, cx| root.new_session(LaunchPlacement::Modal, cx));
    redraw(&root, cx);
    assert_eq!(value(cx), "", "the dialog's");
    assert_eq!(field.read_with(cx, |field, _| field.text().to_owned()), "ホームから");
    root.update(cx, |root, cx| {
        root.set_value(LAUNCH_NAME, "ダイアログから", cx);
        root.close_modal(cx);
    });
    redraw(&root, cx);
    assert_eq!(value(cx), "ホームから");
    assert_eq!(
        root.read_with(cx, |root, cx| form_field(root, LAUNCH_NAME, cx).entity_id()),
        field.entity_id()
    );
}

// What the IME converts takes the keys first: Esc does not reach the form.
#[gpui::test]
fn the_keys_of_what_is_being_converted_do_not_reach_the_home(app: &mut TestAppContext) {
    let (root, cx) = home(app);
    open_form(&root, cx);
    let field = focus_field(&root, cx, LAUNCH_NAME);
    cx.update(|window, cx| {
        field.update(cx, |field, cx| {
            field.replace_and_mark_text_in_range(None, "しらべ", None, window, cx);
        })
    });
    cx.simulate_keystrokes("escape ctrl-k");
    assert!(root.read_with(cx, |root, cx| !root.palette_open(cx)), "the IME's");
    assert!(root.read_with(cx, |root, cx| root.launcher(cx).is_some()));
    cx.update(|window, cx| field.update(cx, |field, cx| field.unmark_text(window, cx)));
    cx.simulate_keystrokes("ctrl-k");
    assert!(root.read_with(cx, |root, cx| root.palette_open(cx)));
}

// What the home is drawn from is the window's state: changed, the home is drawn again.
#[gpui::test]
fn the_home_shows_what_the_window_s_state_comes_to(app: &mut TestAppContext) {
    let (root, cx) = home(app);
    root.update(cx, |root, cx| {
        live(root).machines.list[0].sessions[0].session_id = "new".into();
        cx.notify();
    });
    cx.run_until_parked();
    at(cx, "home-card-new");
}

// How long ago a session last did something updates on its own at the next relative-time boundary without redrawing
// `Root`, and its timer stops once the user leaves the home screen.
#[test]
fn the_home_s_times_update_on_their_own_and_stop_once_left() {
    struct ResetNow;
    impl Drop for ResetNow {
        fn drop(&mut self) {
            TEST_NOW.set(None);
        }
    }
    let _reset = ResetNow;
    let base = 1_765_000_000_000.;
    let last = base - 42_000.;
    TEST_NOW.set(Some(base));

    let written = std::sync::Arc::new(Written::default());
    let mut app = TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, written.clone());
    let (root, cx) = home(&mut app);
    let update = hub_event(json!({"type": "machine", "machine": {
        "id": "m1", "name": "box", "connected": true, "canLaunch": true, "daemonVersion": "0.11.0",
        "folders": ["/a", "/b"], "sessions": [
            {"sessionId": "s0", "cwd": "/repo", "managed": true, "status": "idle", "lastActivityAt": last},
            {"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"}
        ]
    }}));
    let first = relative_time(last, base);
    root.update(cx, |root, cx| root.ws_event(update, cx));
    cx.run_until_parked();
    assert!(written.drew(&first), "{first} is said");

    let next = base + 3_500.;
    let later = relative_time(last, next);
    assert_ne!(later, first);
    let root_before = drawn::times(root.entity_id());
    let home_id = root.read_with(cx, |root, _| root.home.entity_id());
    let home_before = drawn::times(home_id);

    TEST_NOW.set(Some(next));
    cx.executor().advance_clock(std::time::Duration::from_millis(3_500));
    cx.run_until_parked();
    assert!(written.drew(&later), "{later} is said without hub update");
    assert_eq!(drawn::times(root.entity_id()), root_before, "Root is not redrawn");
    assert!(drawn::times(home_id) > home_before, "HomeView is redrawn");

    // Leaving the home screen drops its relative-time timer task.
    assert!(root.read_with(cx, |root, cx| root.home.read(cx).has_clock()));
    root.update(cx, |root, cx| root.go(Route::Plugins, cx));
    cx.run_until_parked();
    assert!(
        !root.read_with(cx, |root, cx| root.home.read(cx).has_clock()),
        "timer task dropped after leaving home"
    );
    let home_after_leave = drawn::times(home_id);
    TEST_NOW.set(Some(next + 120_000.));
    cx.executor().advance_clock(std::time::Duration::from_secs(120));
    cx.run_until_parked();
    assert_eq!(
        drawn::times(home_id),
        home_after_leave,
        "timer stopped after leaving home"
    );
}

// The connection lost, the home stays as it is, with its form.
#[gpui::test]
fn the_home_outlives_a_lost_connection(app: &mut TestAppContext) {
    let (root, cx) = home(app);
    open_form(&root, cx);
    focus_field(&root, cx, LAUNCH_NAME);
    cx.simulate_input("調べもの");
    root.update(cx, |root, cx| {
        root.ws_event(gasho_gpui::ws::Event::Reconnecting { error: "lost".into() }, cx);
    });
    redraw(&root, cx);
    at(cx, "home");
    assert_eq!(root.read_with(cx, |root, cx| root.value(LAUNCH_NAME, cx)), "調べもの");
}

#[gpui::test]
#[ignore = "run with --nocapture for timings"]
fn profile_the_pointer_over_the_home(app: &mut TestAppContext) {
    let (root, cx) = home(app);
    root.update(cx, |root, cx| {
        live(root).machines.list[0].sessions = (0..500)
            .map(|i| SessionInfo {
                session_id: format!("s{i}"),
                cwd: format!("/worktrees/{i}"),
                managed: true,
                ..Default::default()
            })
            .collect();
        cx.notify();
    });
    cx.run_until_parked();
    let over = ["home-card-s0", "home-card-s1"].map(|part| at(cx, part).center());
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
