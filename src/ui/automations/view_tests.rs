// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The 「自動処理」 screen as a view of its own (4rtofl/Gasho.Epic#1884): what is done on it draws neither the rest of the
//! window's state nor the conversation again, and it keeps where it is scrolled to and its focus. So do the records of
//! the Reactions, the same table.

use gpui::{
    Bounds, Entity, EntityInputHandler, Focusable, KeyUpEvent, Keystroke, Modifiers, Pixels, Point, ScrollDelta,
    ScrollEvent, TestAppContext, VisualTestContext, point, px, size,
};
use serde_json::json;

use super::super::parts::{drawn, window_for_test};
use super::super::tests::root_for_test;
use super::super::{Root, Route, Screen, input::TextInput};
use super::{Automations, RunRow, WAIT};

const AT: f64 = 1_796_447_040_000.;

/// What the screen keeps.
fn page<T>(root: &Entity<Root>, cx: &mut VisualTestContext, read: impl FnOnce(&Automations) -> T) -> T {
    root.read_with(cx, |root, cx| read(&root.automations.read(cx).page))
}

fn change<T>(root: &Entity<Root>, cx: &mut VisualTestContext, change: impl FnOnce(&mut Automations) -> T) -> T {
    root.update(cx, |root, cx| {
        cx.notify();
        root.automations
            .update(cx, |automations, _| change(&mut automations.page))
    })
}

/// `count` runs of nightly, the latest first, and one of ci-fix before them.
fn runs(count: usize) -> Vec<RunRow> {
    let named = (0..count).map(|_| "nightly").chain(["ci-fix"]);
    named
        .enumerate()
        .map(|(i, name)| {
            let at = AT - 60_000. * i as f64;
            let run = json!({"id": format!("p{i}"), "automationId": name, "name": name, "at": at,
                "event": {"kind": "manual", "at": at}});
            RunRow {
                machine: "m1".into(),
                run: serde_json::from_value(run).expect("a run"),
            }
        })
        .collect()
}

/// A window on the 「自動処理」 screen: ci-fix and nightly of the working server m1, and 31 runs of theirs.
fn screen(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = serde_json::from_value(json!([{
            "id": "m1", "name": "box", "connected": true, "canAutomations": true,
            "sessions": [{"sessionId": "s1", "cwd": "/repo", "status": "idle", "managed": true}],
            "automations": [
                {"id": "a1", "name": "ci-fix", "enabled": true},
                {"id": "a2", "name": "nightly", "enabled": false}
            ]
        }]))
        .expect("a working server");
        live.machines.received = true;
        root.go(Route::Automations, cx);
        root
    });
    change(&root, cx, |page| (page.runs, page.runs_error) = (Some(runs(30)), None));
    cx.update(|window, _| window.activate_window());
    cx.simulate_resize(size(px(1280.), px(900.)));
    redraw(&root, cx);
    (root, cx)
}

fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
}

fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is drawn"))
}

/// How many times the window's state and the conversation were drawn again as `act` was done. gpui draws the whole window
/// again by itself as the keys take over from the pointer, or the pointer from the keys, and as the pointer presses a
/// control: what is counted here is neither.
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

fn move_to(cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_mouse_move(at, None, Modifiers::none());
}

fn click(cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_click(at, Modifiers::none());
}

fn wheel(cx: &mut VisualTestContext, at: Point<Pixels>, by: f32) {
    cx.simulate_event(ScrollEvent {
        position: at,
        delta: ScrollDelta::Pixels(point(px(0.), px(by))),
        ..Default::default()
    });
}

fn enter(cx: &mut VisualTestContext) {
    cx.simulate_keystrokes("enter");
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse("enter").expect("a key"),
    });
}

fn search(root: &Entity<Root>, cx: &mut VisualTestContext) -> Entity<TextInput> {
    page(root, cx, |page| page.search.clone())
}

/// Gives the search the keys, by a press on its box.
fn press_search(cx: &mut VisualTestContext) {
    let at = bounds(cx, "records-search");
    click(cx, point(at.left() + px(60.), at.center().y));
    cx.run_until_parked();
}

fn focused(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
    cx.update(|window, cx| root.read(cx).focus_described(window, cx))
}

fn tab_to(root: &Entity<Root>, cx: &mut VisualTestContext, control: &str) {
    for _ in 0..80 {
        if focused(root, cx) == control {
            return;
        }
        cx.simulate_keystrokes("tab");
        cx.run_until_parked();
    }
    panic!("Tab does not come to {control}: on {}", focused(root, cx));
}

// 完了の条件 2.
#[gpui::test]
fn the_pointer_over_the_automations_draws_only_their_screen(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    let at = bounds(cx, "automations-content").origin + point(px(30.), px(30.));
    move_to(cx, at);
    cx.run_until_parked();
    for part in [
        "automation-switch-m1-a1",
        "automation-run-at-m1-p0",
        "automation-run-at-m1-p2",
    ] {
        let at = bounds(cx, part).center();
        let drawn = drawn_by(&root, cx, |cx| move_to(cx, at));
        assert_eq!(drawn, (0, 0), "over {part}");
    }
}

// 完了の条件 2: the page, and the table in it.
#[gpui::test]
fn scrolling_the_automations_draws_only_their_screen_and_they_stay_scrolled(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    cx.simulate_resize(size(px(1280.), px(500.)));
    redraw(&root, cx);
    let top = bounds(cx, "automations-content").top();
    let over = bounds(cx, "automation-card-m1-a1").center();
    move_to(cx, over);
    cx.run_until_parked();
    let drawn = drawn_by(&root, cx, |cx| wheel(cx, over, -200.));
    assert_eq!(drawn, (0, 0), "the page");
    assert_eq!(bounds(cx, "automations-content").top(), top - px(200.));

    let row = bounds(cx, "automation-run-at-m1-p1");
    move_to(cx, row.center());
    cx.run_until_parked();
    let drawn = drawn_by(&root, cx, |cx| wheel(cx, row.center(), -40.));
    assert_eq!(drawn, (0, 0), "the table");
    let scrolled = |cx: &mut VisualTestContext| {
        (
            bounds(cx, "automations-content").top(),
            page(&root, cx, |page| page.table_scroll.offset().y),
            bounds(cx, "automation-run-at-m1-p1").top(),
        )
    };
    let there = scrolled(cx);
    assert_eq!(there.1, px(-40.));

    // The rest of the window's state drawn again, and the palette open over the screen and closed.
    redraw(&root, cx);
    assert_eq!(scrolled(cx), there);
    cx.simulate_keystrokes("ctrl-k");
    redraw(&root, cx);
    assert!(root.read_with(cx, |root, cx| root.palette_open(cx)));
    cx.simulate_keystrokes("escape");
    redraw(&root, cx);
    assert!(root.read_with(cx, |root, cx| !root.palette_open(cx)));
    assert_eq!(scrolled(cx), there);
}

// 完了の条件 1, 2: what is typed is in the screen's own field, and finds its records without the rest drawn.
#[gpui::test]
fn the_search_is_the_screen_s_own_and_typing_in_it_draws_only_the_screen(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    let last = "automation-run-at-m1-p30";
    assert!(cx.debug_bounds(last).is_none(), "past the twenty shown at first");
    press_search(cx);
    let field = search(&root, cx);
    assert!(cx.update(|window, cx| field.focus_handle(cx).is_focused(window)));
    cx.simulate_input("c");
    cx.run_until_parked();
    let drawn = drawn_by(&root, cx, |cx| cx.simulate_input("i-fix"));
    assert_eq!(drawn, (0, 0));
    let in_root = root.read_with(cx, |root, cx| {
        root.own_fields(cx).any(|field| field.read(cx).text() == "ci-fix")
    });
    assert!(!in_root, "in none of the window's fields");
    bounds(cx, last);
}

// 完了の条件 2: a heading, the rows after the first twenty, and what no answer came for.
#[gpui::test]
fn what_the_automations_do_by_themselves_draws_only_their_screen(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    cx.simulate_keystrokes("tab");
    for (control, done) in [("sort-Name", "sorted"), ("more", "more")] {
        let handle = cx.update(|_, cx| {
            let root = root.read(cx);
            page_stops(root, cx).get(control, cx)
        });
        cx.update(|window, cx| window.focus(&handle, cx));
        redraw(&root, cx);
        let drawn = drawn_by(&root, cx, enter);
        assert_eq!(drawn, (0, 0), "{done}");
    }
    assert!(page(&root, cx, |page| page.sort == Some((super::Column::Name, false))));
    assert_eq!(page(&root, cx, |page| page.limit), 2 * super::PAGE);

    change(&root, cx, |page| {
        page.waiting.insert("r1".into(), "m1".into());
    });
    root.update(cx, |root, cx| {
        root.automation_timeout("m1".into(), "r1".into(), cx);
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("records-error-応答がありませんでした。").is_none());
    let drawn = drawn_by(&root, cx, |cx| cx.executor().advance_clock(WAIT));
    assert_eq!(drawn, (0, 0), "no answer");
    bounds(cx, "records-error-応答がありませんでした。");
}

fn page_stops<'a>(root: &'a Root, cx: &'a gpui::App) -> &'a super::Stops {
    &root.automations.read(cx).page.stops
}

// Drawn from gpui's cache, the screen misses nothing of what it is drawn from in the window's state.
#[gpui::test]
fn the_automations_are_drawn_again_with_what_they_are_drawn_from(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    assert!(cx.debug_bounds("automation-card-m1-new").is_none());
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        let new = json!([{"id": "new", "name": "new", "enabled": true}]);
        live.machines.list[0].automations = serde_json::from_value(new).expect("an automation");
        cx.notify();
    });
    cx.run_until_parked();
    bounds(cx, "automation-card-m1-new");
}

// 完了の条件 2: gasho-web's focus, which stays on the control as the screen is drawn again.
#[gpui::test]
fn the_focus_stays_on_a_switch_as_the_automations_are_drawn_again(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    tab_to(&root, cx, "automations:switch-m1-a2");
    let at = bounds(cx, "automation-switch-m1-a1").center();
    move_to(cx, at);
    cx.run_until_parked();
    assert_eq!(focused(&root, cx), "automations:switch-m1-a2", "the screen drawn again");
    redraw(&root, cx);
    assert_eq!(
        focused(&root, cx),
        "automations:switch-m1-a2",
        "the window's state drawn again"
    );
    // Enter presses it: with no Gasho server here, its card says why it did not go.
    enter(cx);
    cx.run_until_parked();
    assert!(page(&root, cx, |page| page.error("m1", "a2").is_some()));
    assert_eq!(focused(&root, cx), "automations:switch-m1-a2", "pressed");
    // Tab goes on from it, and the search has its place among the controls.
    cx.simulate_keystrokes("tab");
    cx.run_until_parked();
    assert_eq!(focused(&root, cx), "a screen's search");
    cx.simulate_keystrokes("shift-tab");
    cx.run_until_parked();
    assert_eq!(focused(&root, cx), "automations:switch-m1-a2");
}

// What the IME converts takes the keys first: no shortcut of the window does.
#[gpui::test]
fn the_keys_of_a_search_being_converted_do_not_reach_the_window(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    press_search(cx);
    let field = search(&root, cx);
    let palette = |cx: &mut VisualTestContext| root.read_with(cx, |root, cx| root.palette_open(cx));
    cx.update(|window, cx| {
        field.update(cx, |field, cx| {
            field.replace_and_mark_text_in_range(None, "しらべ", None, window, cx);
        })
    });
    cx.simulate_keystrokes("ctrl-k");
    assert!(!palette(cx), "the keys are the IME's");
    cx.update(|window, cx| field.update(cx, |field, cx| field.unmark_text(window, cx)));
    cx.simulate_keystrokes("ctrl-k");
    assert!(palette(cx), "converted, the shortcut is the window's");
}

// The connection lost, the records stay and are read again once it is back; the screen left, as by a sign-out, nothing
// of it is left for the next time.
#[gpui::test]
fn the_automations_outlive_a_lost_connection_and_not_the_screen_left(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    change(&root, cx, |page| {
        page.waiting.insert("r1".into(), "m1".into());
        page.switching.insert("r2".into(), ("m1".into(), "a1".into()));
    });
    root.update(cx, |root, cx| {
        root.ws_event(gasho_gpui::ws::Event::Reconnecting { error: "lost".into() }, cx);
    });
    redraw(&root, cx);
    bounds(cx, "automation-run-at-m1-p0");
    let kept = page(&root, cx, |page| {
        (
            page.waiting.len(),
            page.switching.len(),
            page.asked.is_none(),
            page.runs.is_some(),
        )
    });
    assert_eq!(kept, (0, 0, true, true));

    search(&root, cx).update(cx, |field, cx| field.set_text("ci", cx));
    root.update(cx, |root, cx| {
        root.go(Route::Home, cx);
        root.go(Route::Automations, cx);
    });
    redraw(&root, cx);
    assert!(page(&root, cx, |page| page.runs.is_none()), "forgotten");
    assert_eq!(search(&root, cx).read_with(cx, |field, _| field.text().to_owned()), "");
}

// The cards of a narrow window: the list of the orders opens over them, and picks one.
#[gpui::test]
fn picking_the_order_of_the_cards_draws_only_their_screen(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    cx.simulate_resize(size(px(640.), px(900.)));
    redraw(&root, cx);
    let field = bounds(cx, "automation-runs-sort-field").center();
    click(cx, field);
    cx.run_until_parked();
    let by_name = bounds(cx, "automation-runs-sort-option-2").center();
    move_to(cx, by_name);
    cx.run_until_parked();
    click(cx, by_name);
    cx.run_until_parked();
    let sort = |cx: &mut VisualTestContext| page(&root, cx, |page| page.sort);
    assert_eq!(sort(cx), Some((super::Column::Name, true)));
    // Closed, its field has the keys, and ↑ and ↓ pick the order before and after.
    cx.simulate_keystrokes("up");
    cx.run_until_parked();
    assert_eq!(sort(cx), Some((super::Column::At, true)));
    let drawn = drawn_by(&root, cx, |cx| cx.simulate_keystrokes("down"));
    assert_eq!(drawn, (0, 0));
    assert_eq!(sort(cx), Some((super::Column::Name, true)));
}

/// The records of the Reactions, 31 runs of ci-fix.
#[cfg(feature = "canary")]
fn records(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    use super::super::reactions::screen_tests::window;

    let (root, cx) = window(app, 1280., true, Route::Automations);
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        for mut row in runs(30) {
            row.run.automation_id = "a1".into();
            live.reaction_records.told("m1", row.run);
        }
        root.open_reaction_runs(cx);
    });
    cx.update(|window, _| window.activate_window());
    redraw(&root, cx);
    (root, cx)
}

// 完了の条件 2: the Reactions' records, the same table.
#[cfg(feature = "canary")]
#[gpui::test]
fn what_is_done_on_the_reactions_records_draws_neither_their_list_nor_the_rest(app: &mut TestAppContext) {
    let (root, cx) = records(app);
    let at = bounds(cx, "records-count").center();
    move_to(cx, at);
    cx.run_until_parked();
    let row = bounds(cx, "automation-name-m1-p2").center();
    assert_eq!(drawn_by(&root, cx, |cx| move_to(cx, row)), (0, 0), "the pointer");
    let top = bounds(cx, "automation-name-m1-p2").top();
    assert_eq!(drawn_by(&root, cx, |cx| wheel(cx, row, -40.)), (0, 0), "scrolled");
    assert_eq!(bounds(cx, "automation-name-m1-p2").top(), top - px(40.));
    redraw(&root, cx);
    assert_eq!(bounds(cx, "automation-name-m1-p2").top(), top - px(40.));
    press_search(cx);
    cx.simulate_input("c");
    cx.run_until_parked();
    assert_eq!(drawn_by(&root, cx, |cx| cx.simulate_input("i-fix")), (0, 0), "searched");
    // A row's event opens its Reaction's conversation, in the records' place.
    let name = bounds(cx, "automation-name-m1-p2").center();
    click(cx, name);
    redraw(&root, cx);
    bounds(cx, "reaction-chat");
    assert!(cx.debug_bounds("reaction-records").is_none());
}

// A switch shows the pointer as what is empty does: the window is dragged beside its card, and not by it.
#[gpui::test]
fn on_windows_the_window_is_not_dragged_by_a_switch_scrolled_up_to_its_top(app: &mut TestAppContext) {
    use super::super::window_controls::{show_for_test, told};

    show_for_test(true);
    let (root, cx) = screen(app);
    let switch = "automation-switch-m1-a1";
    let at = bounds(cx, switch).center();
    wheel(cx, at, 20. - f32::from(at.y));
    redraw(&root, cx);
    let at = bounds(cx, switch).center();
    assert_eq!(at.y, px(20.), "under the window's top");
    assert!(!told::at(cx, at), "the switch");
    let page = bounds(cx, "automations-content").left();
    assert!(told::at(cx, point(page + px(4.), at.y)), "beside the card");
}

// Over the records too, a view beside the Reactions' list, the window is dragged by what is empty at its top.
#[cfg(feature = "canary")]
#[gpui::test]
fn on_windows_the_window_is_dragged_by_what_is_empty_over_the_reactions_records(app: &mut TestAppContext) {
    use super::super::window_controls::{show_for_test, told};

    show_for_test(true);
    let (root, cx) = records(app);
    let left = bounds(cx, "reaction-records").left();
    assert!(told::at(cx, point(left + px(8.), px(4.))));
    assert!(told::sweep(cx, left, px(1280.)) > 0);
    redraw(&root, cx);
    let list = bounds(cx, "reactions").left();
    assert!(told::at(cx, point(list + px(4.), px(4.))), "the list's top");
}

// Tab goes from the Reactions' list to their records, as it is laid out, and round.
#[cfg(feature = "canary")]
#[gpui::test]
fn tab_goes_from_the_reactions_list_to_their_records(app: &mut TestAppContext) {
    let (root, cx) = records(app);
    tab_to(&root, cx, "automations:reaction-row-m1/a1");
    cx.simulate_keystrokes("tab");
    cx.run_until_parked();
    assert_eq!(focused(&root, cx), "a screen's search");
    cx.simulate_keystrokes("tab");
    cx.run_until_parked();
    assert_eq!(focused(&root, cx), "automations:sort-At");
    cx.simulate_keystrokes("shift-tab shift-tab");
    cx.run_until_parked();
    assert_eq!(focused(&root, cx), "automations:reaction-row-m1/a1");
}

/// Moves the pointer between `over` in turn, and says how long each took to be drawn.
fn profile(root: &Entity<Root>, cx: &mut VisualTestContext, what: &str, over: [Point<Pixels>; 2]) {
    let mut times: Vec<u128> = Vec::with_capacity(60);
    let drawn = drawn_by(root, cx, |cx| {
        for i in 0..60 {
            let start = std::time::Instant::now();
            move_to(cx, over[i % 2]);
            cx.run_until_parked();
            times.push(start.elapsed().as_micros());
        }
    });
    times.sort_unstable();
    eprintln!("{what}: median {} µs, 95% {} µs, draws {drawn:?}", times[30], times[57]);
}

/// 500 sessions more in the sidebar.
fn crowd(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        let sessions = &mut live.machines.list[0].sessions;
        sessions.extend((0..500).map(|i| gasho_gpui::state::SessionInfo {
            session_id: format!("many{i}"),
            cwd: format!("/worktrees/{i}"),
            managed: true,
            ..Default::default()
        }));
        cx.notify();
    });
    cx.run_until_parked();
}

#[gpui::test]
#[ignore = "run with --nocapture for timings"]
fn profile_the_pointer_over_the_automations(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    crowd(&root, cx);
    let over = ["automation-run-at-m1-p0", "automation-run-at-m1-p1"].map(|part| bounds(cx, part).center());
    profile(&root, cx, "the automations", over);
}

#[cfg(feature = "canary")]
#[gpui::test]
#[ignore = "run with --nocapture for timings"]
fn profile_the_pointer_over_the_reactions(app: &mut TestAppContext) {
    let (root, cx) = records(app);
    crowd(&root, cx);
    let over = ["automation-name-m1-p0", "automation-name-m1-p1"].map(|part| bounds(cx, part).center());
    profile(&root, cx, "the Reactions' records", over);
    let list = ["reaction-row-m1/a1", "reaction-row-m1/a2"].map(|part| bounds(cx, part).center());
    profile(&root, cx, "their list beside the records", list);
    root.update(cx, |root, cx| root.open_reaction("m1", "a1", cx));
    redraw(&root, cx);
    profile(&root, cx, "their list beside a conversation", list);
}
