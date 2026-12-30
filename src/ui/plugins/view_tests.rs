// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The プラグイン screen as a view of its own (4rtofl/Gasho.Epic#1884): what is done on it draws neither the rest of the
//! window's state nor the conversation again, it keeps where it is scrolled to and its focus, and what lies over it lies
//! over it still.

use std::sync::Arc;
use std::time::Duration;

use gasho_gpui::plugin::{self, PluginTab};
use gasho_gpui::state::not_connected;
use gpui::{
    Bounds, Entity, EntityInputHandler, Focusable, KeyUpEvent, Keystroke, Modifiers, Pixels, Point, ScrollDelta,
    ScrollEvent, TestAppContext, TestDispatcher, VisualTestContext, point, px, size,
};
use serde_json::json;

use super::super::anim::set_motion_reduced;
use super::super::detail::layer_tests::Written;
use super::super::dialogs::{Dialog, PluginAsk, PluginConfirm};
use super::super::parts::{drawn, window_for_test};
use super::super::sidebar::heading::tests::connect;
use super::super::tests::root_for_test;
use super::super::{Root, Route, Screen, input::TextInput};
use super::{INSTALL_WAIT, Plugins};

/// What the screen keeps.
fn page<T>(root: &Entity<Root>, cx: &mut VisualTestContext, read: impl FnOnce(&Plugins) -> T) -> T {
    root.read_with(cx, |root, cx| read(root.plugins_page(cx)))
}

/// How many times the screen was drawn.
fn screen_drawn(root: &Entity<Root>, cx: &mut VisualTestContext) -> usize {
    drawn::times(root.read_with(cx, |root, _| root.plugins.entity_id()))
}

/// A window on the プラグイン screen, on its tab 「探す」: the plugins a, installed and with an update, and p0 to p23,
/// each asking for something, those of even numbers of the genre `even`.
fn screen(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("", "", cx);
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.plugins = serde_json::from_value(json!([{
            "id": "a", "enabled": true, "values": {"size": 800},
            "manifest": {"name": "a", "version": "1.0.0", "permissions": ["terminal"], "settings": {
                "size": {"label": "文字数", "scope": "server", "type": "number", "min": 100, "max": 1000}
            }}
        }]))
        .expect("a plugin");
        let mut plugins = vec![json!({"id": "a", "version": "1.1.0", "api": "1.0", "permissions": ["terminal"]})];
        plugins.extend((0..24).map(|i| {
            let genre = if i % 2 == 0 { "even" } else { "odd" };
            json!({"id": format!("p{i}"), "name": format!("P{i}"), "version": "1.0.0", "api": "1.0",
                "permissions": ["terminal"], "genre": genre})
        }));
        live.machines.catalog = serde_json::from_value(json!({
            "repo": "r", "checkedAt": 1, "plugins": plugins, "genres": [{"id": "even", "name": "Even"}]
        }))
        .expect("the catalog");
        live.machines.received = true;
        root.go(Route::Plugins, cx);
        root
    });
    cx.update(|window, cx| {
        window.activate_window();
        // The dialogs come and go at once.
        set_motion_reduced(cx, true);
    });
    cx.simulate_resize(size(px(1280.), px(900.)));
    redraw(&root, cx);
    (root, cx)
}

/// [`screen`], and what is written on it.
fn written_screen() -> (Arc<Written>, TestAppContext) {
    let written = Arc::new(Written::default());
    let app = TestAppContext::build_with_text_system(TestDispatcher::new(0), None, written.clone());
    (written, app)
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
    cx.run_until_parked();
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

/// Gives the search the keys, by a press on its box.
fn press_search(root: &Entity<Root>, cx: &mut VisualTestContext) -> Entity<TextInput> {
    let at = bounds(cx, "search-bar");
    cx.simulate_click(point(at.left() + px(60.), at.center().y), Modifiers::none());
    cx.run_until_parked();
    let search = page(root, cx, |page| page.search.clone());
    assert!(cx.update(|window, cx| search.focus_handle(cx).is_focused(window)));
    search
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
fn the_pointer_over_the_plugins_draws_only_their_screen(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    let at = bounds(cx, "plugin-card-label-a").center();
    move_to(cx, at);
    for part in ["plugin-card-label-p0", "plugin-card-peek-p1", "plugin-card-label-p2"] {
        let at = bounds(cx, part).center();
        let before = screen_drawn(&root, cx);
        assert_eq!(drawn_by(&root, cx, |cx| move_to(cx, at)), (0, 0), "over {part}");
        assert!(screen_drawn(&root, cx) > before, "over {part}, the screen is");
    }
}

// 完了の条件 2.
#[gpui::test]
fn scrolling_the_plugins_draws_only_their_screen_and_they_stay_scrolled(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    let card = "plugin-card-label-p1";
    let at = bounds(cx, card);
    move_to(cx, at.center());
    let drawn = drawn_by(&root, cx, |cx| wheel(cx, at.center(), -100.));
    assert_eq!(drawn, (0, 0));
    assert_eq!(bounds(cx, card).top(), at.top() - px(100.));

    // The rest of the window's state drawn again, and the palette open over the screen and closed.
    redraw(&root, cx);
    assert_eq!(bounds(cx, card).top(), at.top() - px(100.));
    cx.simulate_keystrokes("ctrl-k");
    redraw(&root, cx);
    assert!(root.read_with(cx, |root, cx| root.palette_open(cx)));
    cx.simulate_keystrokes("escape");
    redraw(&root, cx);
    assert!(root.read_with(cx, |root, cx| !root.palette_open(cx)));
    assert_eq!(bounds(cx, card).top(), at.top() - px(100.));
}

// 完了の条件 1, 2: what is typed is in the screen's own field, and finds its cards without the rest drawn.
#[gpui::test]
fn the_search_is_the_screen_s_own_and_typing_in_it_draws_only_the_screen(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    press_search(&root, cx);
    cx.simulate_input("P");
    cx.run_until_parked();
    let drawn = drawn_by(&root, cx, |cx| cx.simulate_input("23"));
    assert_eq!(drawn, (0, 0));
    let in_root = root.read_with(cx, |root, cx| {
        root.own_fields(cx).any(|field| field.read(cx).text() == "P23")
    });
    assert!(!in_root, "in none of the window's fields");
    bounds(cx, "plugin-card-label-p23");
    redraw(&root, cx);
    redraw(&root, cx);
    assert!(cx.debug_bounds("plugin-card-label-p0").is_none());
}

// 完了の条件 2: the tabs and the genres.
#[gpui::test]
fn picking_a_tab_or_a_genre_draws_only_the_screen(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    cx.simulate_keystrokes("tab");
    let genre = root.read_with(cx, |root, cx| stops(root, cx).get("genre-1", cx));
    cx.update(|window, cx| window.focus(&genre, cx));
    redraw(&root, cx);
    assert_eq!(drawn_by(&root, cx, enter), (0, 0), "a genre");
    assert_eq!(page(&root, cx, |page| page.grid.genre.clone()).as_deref(), Some("even"));

    let tabs = page(&root, cx, |page| page.grid.tab_focus.clone().expect("the tabs' focus"));
    cx.update(|window, cx| window.focus(&tabs, cx));
    redraw(&root, cx);
    let drawn = drawn_by(&root, cx, |cx| cx.simulate_keystrokes("right"));
    assert_eq!(drawn, (0, 0), "a tab");
    assert!(page(&root, cx, |page| page.grid.tab == PluginTab::Updates));
}

fn stops<'a>(root: &'a Root, cx: &'a gpui::App) -> &'a super::Stops {
    &root.plugins_page(cx).grid.stops
}

// 完了の条件 2: what no answer came for, what was done for a while, and 「元に戻す」's count.
#[gpui::test]
fn what_the_plugins_do_by_themselves_draws_only_their_screen(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    let sent = root.update(cx, |root, cx| {
        let sent = connect(root, "plugin.update", cx);
        root.update_plugin("a", cx);
        sent
    });
    assert_eq!(sent().expect("it is sent")["plugin"], "a");
    redraw(&root, cx);
    assert!(cx.debug_bounds("plugin-card-status-a").is_none());
    let drawn = drawn_by(&root, cx, |cx| cx.executor().advance_clock(INSTALL_WAIT));
    assert_eq!(drawn, (0, 0), "no answer");
    bounds(cx, "plugin-card-status-a");

    root.update(cx, |root, cx| root.grid_done("a", false, cx));
    redraw(&root, cx);
    let before = screen_drawn(&root, cx);
    let drawn = drawn_by(&root, cx, |cx| cx.executor().advance_clock(Duration::from_secs(2)));
    assert_eq!(drawn, (0, 0), "「更新しました」 gone");
    assert!(page(&root, cx, |page| page.grid.done.is_empty()));
    assert!(screen_drawn(&root, cx) > before);

    root.update(cx, |root, cx| root.grid_remove("a", "a", cx));
    redraw(&root, cx);
    let toast = page(&root, cx, |page| page.grid.removal.toast.clone().expect("offered"));
    let drawn = drawn_by(&root, cx, |_| ());
    assert_eq!(drawn, (0, 0));
    let drawn = drawn_by(&root, cx, |cx| cx.update(|_, cx| cx.notify(toast.entity_id())));
    assert_eq!(drawn, (0, 0), "a frame of its count");
}

// 完了の条件 2: the catalog being read turns, and a frame of it draws its layer alone.
#[gpui::test]
fn a_frame_of_what_turns_on_the_plugins_draws_neither_their_screen_nor_the_rest(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.catalog.as_mut().expect("the catalog").loading = true;
        cx.notify();
    });
    cx.run_until_parked();
    let layer = root.read_with(cx, |root, _| root.parts.over_screen.clone());
    assert!(layer.read_with(cx, |layer, _| layer.drew()) > 0, "something turns");
    let before = screen_drawn(&root, cx);
    let rest = drawn_by(&root, cx, |cx| cx.update(|_, cx| cx.notify(layer.entity_id())));
    assert_eq!(rest, (0, 0));
    assert_eq!(screen_drawn(&root, cx), before);
}

// Drawn from gpui's cache, the screen misses nothing of what it is drawn from in the window's state.
#[gpui::test]
fn the_plugins_are_drawn_again_with_what_they_are_drawn_from(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    assert!(cx.debug_bounds("plugin-card-label-new").is_none());
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        let new = json!({"repo": "r", "checkedAt": 1, "plugins": [{"id": "new", "version": "1.0.0", "api": "1.0"}]});
        live.machines.catalog = serde_json::from_value(new).expect("the catalog");
        cx.notify();
    });
    cx.run_until_parked();
    bounds(cx, "plugin-card-label-new");
}

// 完了の条件 2: gasho-web's focus, which stays on the control as the screen is drawn again.
#[gpui::test]
fn the_focus_stays_on_a_card_s_button_as_the_plugins_are_drawn_again(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    let button = "plugins:card-button-a";
    tab_to(&root, cx, button);
    let at = bounds(cx, "plugin-card-label-p0").center();
    move_to(cx, at);
    assert_eq!(focused(&root, cx), button, "the screen drawn again");
    redraw(&root, cx);
    assert_eq!(focused(&root, cx), button, "the window's state drawn again");
    // Enter presses it: with no Gasho server here, its card says why it did not go.
    enter(cx);
    cx.run_until_parked();
    bounds(cx, "plugin-card-status-a");
    assert_eq!(focused(&root, cx), button, "pressed");
    cx.simulate_keystrokes("tab");
    cx.run_until_parked();
    assert_eq!(focused(&root, cx), "plugins:card-p0", "Tab goes on from it");
}

// What the IME converts takes the keys first: no shortcut of the window does.
#[gpui::test]
fn the_keys_of_a_search_being_converted_do_not_reach_the_window(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    let field = press_search(&root, cx);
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

// The connection lost, the screen stays as it was searched; so it does left for another, but for 「元に戻す」, which is
// offered no more. Signed out, nothing of it is left for who signs in next.
#[gpui::test]
fn the_plugins_outlive_a_lost_connection_and_not_a_sign_out(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    let search = page(&root, cx, |page| page.search.clone());
    search.update(cx, |field, cx| field.set_text("P1", cx));
    root.update(cx, |root, cx| root.grid_remove("a", "a", cx));
    let kept = |cx: &mut VisualTestContext| {
        redraw(&root, cx);
        root.read_with(cx, |root, _| root.plugins_open())
            .then(|| bounds(cx, "plugin-card-label-p1"));
        let text = page(&root, cx, |page| page.search.clone());
        let text = text.read_with(cx, |field, _| field.text().to_owned());
        (text, page(&root, cx, |page| page.grid.removal.toast.is_some()))
    };
    root.update(cx, |root, cx| {
        root.ws_event(gasho_gpui::ws::Event::Reconnecting { error: "lost".into() }, cx);
    });
    assert_eq!(kept(cx), ("P1".into(), true));
    root.update(cx, |root, cx| root.go(Route::Home, cx));
    assert_eq!(kept(cx), ("P1".into(), false));
    root.update(cx, |root, cx| root.go(Route::Plugins, cx));
    assert_eq!(kept(cx), ("P1".into(), false));
    root.update(cx, |root, cx| {
        root.plugins_reset(cx);
        cx.notify();
    });
    assert_eq!(kept(cx), (String::new(), false));
}

/// The place of the last box `size` large among those painted, which come in the order they are drawn over each other.
fn painted_at(cx: &mut VisualTestContext, what: &str, size: impl Fn(gpui::Size<Pixels>) -> bool) -> usize {
    let (scale, quads) = cx.update(|window, _| (window.scale_factor(), window.painted_quads()));
    (quads.iter())
        .rposition(|quad| size(quad.bounds.size.map(|at| px(at.0 / scale))))
        .unwrap_or_else(|| panic!("{what} is painted"))
}

/// Where the black behind the dialog just opened is, `after` it came.
fn backdrop(root: &Entity<Root>, cx: &mut VisualTestContext, after: Duration) -> usize {
    cx.executor().advance_clock(after);
    redraw(root, cx);
    let window = size(px(1280.), px(900.));
    painted_at(cx, "the backdrop", |size| {
        size.width >= window.width && size.height >= window.height
    })
}

// 完了の条件 4: what a card asks for, open by the pointer that rests on it, is under the detail the keys open.
#[gpui::test]
fn the_detail_of_a_plugin_is_over_what_its_card_asks_for(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    let at = bounds(cx, "plugin-card-peek-a").center();
    move_to(cx, at);
    cx.executor().advance_clock(Duration::from_secs(1));
    redraw(&root, cx);
    let peek = bounds(cx, "peek-card-ground").size;
    cx.update(|window, cx| root.update(cx, |root, cx| root.open_plugin_detail("a", window, cx)));
    redraw(&root, cx);
    bounds(cx, "plugin-detail-actions");
    // Before it has gone, as the pointer is on it no more (0.12s).
    let over = backdrop(&root, cx, Duration::from_millis(60));
    // It shrinks to 96% as it goes.
    let near = |a: Pixels, b: Pixels| a <= b + px(1.) && a >= b * 0.95;
    let peek = painted_at(cx, "what the card asks for", |size| {
        near(size.width, peek.width) && near(size.height, peek.height)
    });
    assert!(peek < over, "the detail, at {over}, is under it, at {peek}");
}

// 完了の条件 4: 「元に戻す」 is over the screen, and under the dialogs.
#[gpui::test]
fn undo_is_offered_over_the_screen_and_under_the_dialogs(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    root.update(cx, |root, cx| root.grid_remove("a", "a", cx));
    redraw(&root, cx);
    // It has come in.
    cx.executor().advance_clock(Duration::from_secs(1));
    redraw(&root, cx);
    // `max-w-sm`.
    let toast = |cx: &mut VisualTestContext| {
        painted_at(cx, "「元に戻す」", |size| (size.width - px(384.)).abs() < px(1.))
    };
    toast(cx);
    let center = |cx: &mut VisualTestContext| {
        let (scale, quads) = cx.update(|window, _| (window.scale_factor(), window.painted_quads()));
        let toast = (quads.iter()).find(|quad| (quad.bounds.size.width.0 / scale - 384.).abs() < 1.);
        toast.expect("「元に戻す」 is painted").bounds.center().x.0 / scale
    };
    let beside = root.read_with(cx, |root, _| 1280. - root.room());
    assert!(
        (center(cx) - (1280. + beside) / 2.).abs() < 1.,
        "in the middle of the page"
    );
    root.update(cx, |root, cx| {
        let ask = PluginConfirm::new(PluginAsk::UpdateAll(Vec::new()));
        root.open_dialog(Dialog::Plugin(ask), cx);
    });
    redraw(&root, cx);
    let (over, toast) = (backdrop(&root, cx, Duration::from_secs(1)), toast(cx));
    assert!(toast < over, "the dialog, at {over}, is under it, at {toast}");
}

// What the screen keeps shows in the settings and in a plugin's detail too: a change of it draws them again.
#[test]
fn the_settings_and_the_detail_are_drawn_again_with_what_the_screen_keeps() {
    let (written, mut app) = written_screen();
    let (root, cx) = screen(&mut app);
    // Its card, which would say it too, is not among those searched for.
    let search = page(&root, cx, |page| page.search.clone());
    search.update(cx, |field, cx| field.set_text("P1", cx));
    cx.update(|window, cx| root.update(cx, |root, cx| root.open_plugin_detail("a", window, cx)));
    redraw(&root, cx);
    written.clear();
    root.update(cx, |root, cx| root.update_plugin("a", cx));
    cx.run_until_parked();
    assert!(written.drew(&not_connected()), "in the detail");

    root.update(cx, |root, cx| {
        root.close_modal(cx);
        root.open_plugin_settings("a", cx);
    });
    redraw(&root, cx);
    let at = ("a".to_owned(), "size".to_owned());
    let field = page(&root, cx, |page| page.fields[&at].input.clone());
    field.update(cx, |field, cx| field.set_text("x", cx));
    cx.update(|window, cx| window.focus(&field.focus_handle(cx), cx));
    redraw(&root, cx);
    written.clear();
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    let why = plugin::parse_number("x").expect_err("not a number");
    assert!(written.drew(&why), "in the settings");
}

/// Moves the pointer between `over` in turn, and says how long each took to be drawn.
#[gpui::test]
#[ignore = "run with --nocapture for timings"]
fn profile_the_pointer_over_the_plugins(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        // 500 sessions in the sidebar.
        let sessions: Vec<_> = (0..500)
            .map(|i| json!({"sessionId": format!("many{i}"), "cwd": format!("/worktrees/{i}"), "managed": true}))
            .collect();
        let machine = json!([{"id": "m1", "name": "box", "connected": true, "sessions": sessions}]);
        live.machines.list = serde_json::from_value(machine).expect("a working server");
        cx.notify();
    });
    cx.run_until_parked();
    let over = ["plugin-card-label-p0", "plugin-card-label-p1"].map(|part| bounds(cx, part).center());
    let mut times: Vec<u128> = Vec::with_capacity(60);
    let drawn = drawn_by(&root, cx, |cx| {
        for i in 0..60 {
            let start = std::time::Instant::now();
            move_to(cx, over[i % 2]);
            times.push(start.elapsed().as_micros());
        }
    });
    times.sort_unstable();
    eprintln!(
        "the plugins: median {} µs, 95% {} µs, draws {drawn:?}",
        times[30], times[57]
    );
}
