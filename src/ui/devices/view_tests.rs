// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The 端末 screen as a view of its own (4rtofl/Gasho.Epic#1884): what is done on it draws neither the rest of the
//! window's state nor the conversation again, and it keeps where it is scrolled to and its focus.

use std::time::Duration;

use gasho_gpui::usage::now_ms;
use gpui::{
    App, Entity, EntityInputHandler, Focusable, Modifiers, Pixels, Point, ScrollDelta, ScrollEvent, TestAppContext,
    VisualTestContext, point, px, size,
};
use serde_json::json;

use super::super::dialogs::Dialog;
use super::super::parts::drawn;
use super::super::{Root, Screen, input::TextInput};
use super::DeviceDialog;
use super::dialog_tests::{bounds, device, redraw, screen};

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

fn wheel(cx: &mut VisualTestContext, at: Point<Pixels>, by: f32) {
    cx.simulate_event(ScrollEvent {
        position: at,
        delta: ScrollDelta::Pixels(point(px(0.), px(by))),
        ..Default::default()
    });
}

fn dialog_open(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    root.read_with(
        cx,
        |root, cx| matches!(&root.screen, Screen::Connected(live) if live.dialog(cx).is_some()),
    )
}

fn name_field(root: &Root, cx: &App) -> Entity<TextInput> {
    root.devices.read(cx).name.clone()
}

/// The dialog that renames the browser beta, opened from its card's menu.
fn open_rename(root: &Entity<Root>, cx: &mut VisualTestContext) {
    let menu = bounds(cx, "devices-card-menu-beta");
    cx.simulate_click(menu.center(), Modifiers::none());
    redraw(root, cx);
    cx.simulate_keystrokes("down enter");
    redraw(root, cx);
    assert!(dialog_open(root, cx), "the dialog is open");
}

// 完了の条件 2.
#[gpui::test]
fn the_pointer_over_the_devices_draws_only_their_screen(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    let at = bounds(cx, "devices-heading-browsers").center();
    move_to(cx, at);
    cx.run_until_parked();
    for part in ["devices-card-menu-beta", "devices-register-browser"] {
        let at = bounds(cx, part).center();
        let drawn = drawn_by(&root, cx, |cx| move_to(cx, at));
        assert_eq!(drawn, (0, 0), "over {part}");
    }
}

// 完了の条件 2: the check for versions turns, and a frame of it draws its layer alone.
#[gpui::test]
fn a_frame_of_what_turns_on_the_devices_draws_neither_their_screen_nor_the_rest(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.latest = Some(gasho_gpui::state::LatestVersions {
            checking: true,
            ..Default::default()
        });
        cx.notify();
    });
    cx.run_until_parked();
    let (layer, view) = root.read_with(cx, |root, _| (root.parts.over_screen.clone(), root.devices.entity_id()));
    assert!(layer.read_with(cx, |layer, _| layer.drew()) > 0, "something turns");
    let (screen_drawn, layer_drawn) = (drawn::times(view), drawn::times(layer.entity_id()));
    let rest = drawn_by(&root, cx, |cx| cx.update(|_, cx| cx.notify(layer.entity_id())));
    assert_eq!(rest, (0, 0));
    assert_eq!(drawn::times(layer.entity_id()), layer_drawn + 1);
    assert_eq!(drawn::times(view), screen_drawn);
}

// Drawn from gpui's cache, the screen misses nothing of what it is drawn from: its own hover, and the window's state.
#[gpui::test]
fn the_devices_are_drawn_again_with_what_they_are_drawn_from(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    let view = root.read_with(cx, |root, _| root.devices.entity_id());
    let at = bounds(cx, "devices-card-menu-beta").center();
    let before = drawn::times(view);
    move_to(cx, at);
    cx.run_until_parked();
    assert_eq!(drawn::times(view), before + 1, "the pointer over a button");
    assert!(cx.debug_bounds("devices-machine-new").is_none());
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        let new = json!([{"id": "new", "name": "new", "connected": true}]);
        live.machines.list = serde_json::from_value(new).expect("a working server");
        cx.notify();
    });
    cx.run_until_parked();
    bounds(cx, "devices-machine-new");
}

// 完了の条件 2.
#[gpui::test]
fn scrolling_the_devices_draws_only_their_screen_and_they_stay_scrolled(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    cx.simulate_resize(size(px(1000.), px(400.)));
    redraw(&root, cx);
    let top = bounds(cx, "devices-summary").top();
    let over = bounds(cx, "devices-summary").center();
    move_to(cx, over);
    cx.run_until_parked();
    let drawn = drawn_by(&root, cx, |cx| wheel(cx, over, -120.));
    assert_eq!(drawn, (0, 0));
    assert_eq!(bounds(cx, "devices-summary").top(), top - px(120.));

    // The rest of the window's state drawn again, a dialog open over the screen and closed.
    redraw(&root, cx);
    assert_eq!(bounds(cx, "devices-summary").top(), top - px(120.));
    root.update(cx, |root, cx| {
        assert!(root.open_device_rename(&device("beta", "beta", "browser", false), cx));
    });
    redraw(&root, cx);
    root.update(cx, |root, cx| root.close_modal(cx));
    redraw(&root, cx);
    assert_eq!(bounds(cx, "devices-summary").top(), top - px(120.));
}

// 完了の条件 2: a time shown that reads otherwise, and the list read again.
#[gpui::test]
fn what_the_devices_hear_by_themselves_draws_only_their_screen(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    read_the_list(&root, cx);
    // Of the lines the clock reads anew: 「たった今」 of a device seen 45 seconds ago is 「1分前」.
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list[0].connected = false;
        live.machines.list[0].last_seen = Some(now_ms() - 44_800.);
        cx.notify();
    });
    cx.run_until_parked();
    std::thread::sleep(Duration::from_millis(300));
    let drawn = drawn_by(&root, cx, |cx| cx.executor().advance_clock(Duration::from_millis(1100)));
    assert_eq!(drawn, (0, 0), "a time reads otherwise");
}

#[cfg(feature = "canary")]
#[gpui::test]
fn offline_senju_card_records_its_next_redraw_time_on_the_devices_clock(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    // Use 30s ago so even under load the +45s boundary (15s ahead) is not passed before rendering.
    let last_seen = now_ms() - 30_000.;
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        // Working servers are connected (browsers in the fixture have last_seen_at: None), so only the offline Senju
        // sets redraw_at.
        for m in live.machines.list.iter_mut() {
            m.connected = true;
            m.last_seen = None;
        }
        live.machines.senju = serde_json::from_value(json!([
            {"id": "d1", "name": "DELL-PC", "connected": false, "lastSeen": last_seen, "screens": [], "policy": "ask"}
        ]))
        .expect("a senju");
        cx.notify();
    });
    redraw(&root, cx);
    let redraw_at = root.read_with(cx, |root, cx| root.devices.read(cx).page.redraw_at.get());
    assert!(
        redraw_at.is_finite() && redraw_at <= last_seen + 46_000.,
        "expected Senju card to schedule redraw near +45s, got {redraw_at}"
    );
}

/// Reads the list, which starts the screen's clock. No server answers here: why shows in the browsers' place.
fn read_the_list(root: &Entity<Root>, cx: &mut VisualTestContext) {
    cx.executor().allow_parking();
    let drawn = drawn_by(root, cx, |cx| {
        root.update(cx, |root, cx| root.devices_reload(cx));
        for _ in 0..200 {
            cx.run_until_parked();
            if cx.debug_bounds("devices-browser-beta").is_none() {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("the list is not answered");
    });
    assert_eq!(drawn, (0, 0), "the list read again");
}

// 完了の条件 2: gasho-web's focus, which stays on the control as the screen is drawn again.
#[gpui::test]
fn the_focus_stays_on_a_card_s_button_as_the_devices_are_drawn_again(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    let on = |cx: &mut VisualTestContext| cx.update(|window, cx| root.read(cx).focus_described(window, cx));
    let mut tabs = 0;
    while on(cx) != "devices:menu-beta" {
        cx.simulate_keystrokes("tab");
        tabs += 1;
        assert!(tabs < 60, "Tab does not come to it: on {}", on(cx));
    }
    let at = bounds(cx, "devices-register-browser").center();
    move_to(cx, at);
    cx.run_until_parked();
    assert_eq!(on(cx), "devices:menu-beta", "the screen drawn again");
    redraw(&root, cx);
    assert_eq!(on(cx), "devices:menu-beta", "the window's state drawn again");
    open_by_enter(cx);
    redraw(&root, cx);
    assert!(
        root.read_with(cx, |root, _| root.menu.is_some()),
        "Enter opens its menu"
    );
    cx.simulate_keystrokes("escape");
    redraw(&root, cx);
    assert_eq!(on(cx), "devices:menu-beta", "back from its menu");
}

fn open_by_enter(cx: &mut VisualTestContext) {
    cx.simulate_keystrokes("enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").expect("a key"),
    });
}

// 完了の条件 1.
#[gpui::test]
fn a_device_s_new_name_is_typed_in_none_of_the_window_s_fields(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    open_rename(&root, cx);
    // Selected as the dialog opens: what is typed takes its place.
    cx.simulate_input("ci");
    cx.run_until_parked();
    let typed = root.read_with(cx, |root, cx| {
        let mut fields = root.own_fields(cx);
        fields.any(|field| matches!(field.read(cx).text(), "ci" | "beta"))
    });
    assert!(!typed, "the name is not in Root's fields");
    // It is the one 「変更する」 sends.
    root.update(cx, |root, cx| {
        assert_eq!(name_field(root, cx).read(cx).text(), "ci");
        root.save_device_name(cx);
    });
    // Asked, or already answered that nothing is there to ask.
    let sent = renaming(&root, cx, |d| d.busy || d.error.is_some()) == Some(true);
    assert!(sent);
}

/// What `read` makes of the dialog open that renames a device.
fn renaming<T>(root: &Entity<Root>, cx: &mut VisualTestContext, read: impl FnOnce(&DeviceDialog) -> T) -> Option<T> {
    root.read_with(cx, |root, cx| match &root.overlay.read(cx).dialog {
        Some(Dialog::DeviceRename(d, _)) => Some(read(d)),
        _ => None,
    })
}

// What the IME converts takes the keys first: neither Esc nor Enter reaches the dialog.
#[gpui::test]
fn the_keys_of_a_name_being_converted_do_not_reach_the_dialog(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    open_rename(&root, cx);
    let field = root.read_with(cx, name_field);
    let focused = cx.update(|window, cx| field.focus_handle(cx).is_focused(window));
    assert!(focused, "the name has the focus as the dialog opens");
    cx.update(|window, cx| {
        field.update(cx, |field, cx| {
            field.replace_and_mark_text_in_range(None, "かいはつ", None, window, cx);
        })
    });
    cx.simulate_keystrokes("escape");
    assert!(dialog_open(&root, cx), "Esc is the IME's");
    root.update(cx, |root, cx| root.save_device_name(cx));
    let busy = renaming(&root, cx, |d| d.busy) == Some(true);
    assert!(!busy, "nothing is sent of it");
    cx.update(|window, cx| field.update(cx, |field, cx| field.unmark_text(window, cx)));
    cx.simulate_keystrokes("escape");
    assert!(!dialog_open(&root, cx), "converted, Esc closes the dialog");
}

// The connection lost, the screen stays and says so; signed out, nothing of it is left for who signs in next.
#[gpui::test]
fn the_devices_outlive_a_lost_connection_and_not_a_sign_out(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    let listed = |cx: &mut VisualTestContext| root.read_with(cx, |root, cx| root.devices.read(cx).page.rows.is_some());
    root.update(cx, |root, cx| {
        root.ws_event(gasho_gpui::ws::Event::Reconnecting { error: "lost".into() }, cx);
    });
    redraw(&root, cx);
    assert!(cx.debug_bounds("devices-browser-beta").is_none(), "not shown meanwhile");
    assert!(listed(cx), "kept");
    root.update(cx, |root, cx| {
        root.devices_reset(cx);
        cx.notify();
    });
    assert!(!listed(cx), "forgotten");
}

#[gpui::test]
#[ignore = "run with --nocapture for timings"]
fn profile_the_pointer_over_the_devices(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list[0].sessions = (0..500)
            .map(|i| gasho_gpui::state::SessionInfo {
                session_id: format!("s{i}"),
                cwd: format!("/worktrees/{i}"),
                managed: true,
                ..Default::default()
            })
            .collect();
        cx.notify();
    });
    cx.run_until_parked();
    let over = ["devices-card-menu-beta", "devices-card-menu-gamma"].map(|part| bounds(cx, part).center());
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
