// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The Chat page as a view of its own (4rtofl/Gasho.Epic#1884): what is done in it does not draw the rest of the
//! window's state again, and it keeps where its list is scrolled to, its focus and what is typed in it.

use gpui::{
    Bounds, Entity, EntityInputHandler, Focusable, Modifiers, Pixels, Point, ScrollDelta, ScrollEvent, TestAppContext,
    VisualTestContext, point, px, size,
};

use super::super::anim;
use super::super::input::TextInput;
use super::super::parts::{drawn, window_for_test};
use super::super::tests::root_for_test;
use super::*;

/// What the page keeps.
fn page<'a>(root: &'a Root, _: &'a App) -> &'a ChatPage {
    let Screen::Connected(live) = &root.screen else {
        unreachable!("the tests' window is connected")
    };
    &live.chat
}

fn change_page<T>(root: &Entity<Root>, cx: &mut VisualTestContext, change: impl FnOnce(&mut ChatPage) -> T) -> T {
    root.update(cx, |root, _| change(&mut root.chat_live().unwrap().chat))
}

/// The field of the open chat's new name.
fn name_field(root: &Root, _: &App) -> Entity<TextInput> {
    root.inputs[RENAME].clone()
}

/// As `Root::new` listens to the page's fields.
fn listen(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update_in(cx, |root, window, cx| {
        for index in [INPUT, RENAME] {
            cx.subscribe_in(
                &root.inputs[index].clone(),
                window,
                move |root, _, event, window, cx| root.input_event(index, event, window, cx),
            )
            .detach();
        }
    });
}

/// The page of a working server with 40 chats, the first open, on its session s1.
fn chats(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    app.update(|cx| anim::set_motion_reduced(cx, true));
    let (root, cx) = window_for_test(app, |cx| root_for_test("", "", cx));
    root.update(cx, |root, _| {
        let live = root.chat_live().unwrap();
        live.route = Route::JustChat;
        live.detail = None;
        live.link = Link::Online;
        live.machines.list = serde_json::from_value(json!([{
            "id": "m1", "name": "box", "connected": true, "profiles": ["chat"],
            "agents": {"claude": {"status": "available", "canLaunch": true}},
            "sessions": [{
                "sessionId": "s1", "cwd": "/chats/c0", "managed": true, "status": "idle", "agent": "claude",
                "profile": "chat"
            }]
        }]))
        .unwrap();
        live.machines.plugins = serde_json::from_value(json!([{
            "id": "just-chat", "enabled": true, "manifest": {"api": "1.30"}, "daemon": {"m1": {"state": "running"}}
        }]))
        .unwrap();
    });
    change_page(&root, cx, |page| {
        let chats = (0..40).map(|i| {
            serde_json::from_value(json!({
                "id": format!("c{i}"), "agent": "claude", "createdAt": 1_796_700_000_000_f64 - f64::from(i) * 1000.,
                "cwd": format!("/chats/c{i}"), "sessionId": (i == 0).then_some("s1")
            }))
            .unwrap()
        });
        page.snapshot = true;
        page.requested.insert("m1".into());
        page.lists.insert("m1".into(), Ok(chats.collect()));
        page.select(Page::Chat(Key::new("m1", "c0")));
    });
    root.update(cx, |root, cx| {
        root.chat_sync(cx);
        let detail = root.detail_mut().expect("the chat's session is open");
        detail.loading = None;
        detail.transcript.loaded = true;
    });
    listen(&root, cx);
    cx.update(|window, _| window.activate_window());
    cx.simulate_resize(size(px(1400.), px(700.)));
    for _ in 0..3 {
        redraw(&root, cx);
    }
    (root, cx)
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

/// How many times the window's state and the conversation of the session screen were drawn again as `act` was done.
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

/// gpui draws the whole window again as the keyboard is used after the mouse.
fn on_the_keyboard(cx: &mut VisualTestContext) {
    cx.simulate_keystrokes("f1");
    cx.run_until_parked();
}

fn text(field: &Entity<TextInput>, cx: &mut VisualTestContext) -> String {
    field.read_with(cx, |field, _| field.text().to_owned())
}

fn focused(field: &Entity<TextInput>, cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| field.focus_handle(cx).is_focused(window))
}

/// The chat open is being renamed, its field with the focus.
fn rename(root: &Entity<Root>, cx: &mut VisualTestContext) -> Entity<TextInput> {
    root.update(cx, |root, cx| root.chat_rename(cx));
    let field = root.read_with(cx, |root, cx| name_field(root, cx));
    cx.update(|window, cx| window.focus(&field.focus_handle(cx), cx));
    redraw(root, cx);
    field
}

fn message_box(root: &Entity<Root>, cx: &mut VisualTestContext) -> Entity<TextInput> {
    let field = root.read_with(cx, |root, _| root.inputs[INPUT].clone());
    cx.update(|window, cx| window.focus(&field.focus_handle(cx), cx));
    redraw(root, cx);
    field
}

// 完了の条件 2.
#[gpui::test]
fn the_pointer_over_the_chats_draws_only_the_page(app: &mut TestAppContext) {
    let (root, cx) = chats(app);
    let row = at(cx, "chat-row/m1/c1").center();
    move_to(cx, row);
    cx.run_until_parked();
    for id in ["chat-row/m1/c2", "chat-new", "chat-rename", "chat-remove"] {
        let over = at(cx, id).center();
        assert_eq!(drawn_by(&root, cx, |cx| move_to(cx, over)), (0, 0), "over {id}");
    }
}

// 完了の条件 2.
#[gpui::test]
fn scrolling_the_chats_draws_only_the_page_and_they_stay_scrolled(app: &mut TestAppContext) {
    let (root, cx) = chats(app);
    let offset = |cx: &mut VisualTestContext| root.read_with(cx, |root, cx| page(root, cx).list_scroll.offset().y);
    let over = at(cx, "chat-row/m1/c3").center();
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
    assert_eq!(offset(cx), px(-30.));
    redraw(&root, cx);
    assert_eq!(offset(cx), px(-30.), "the window's state drawn again");
}

// 完了の条件 2.
#[gpui::test]
fn typing_a_chat_s_name_draws_only_the_page_and_stays_as_the_rest_is_drawn(app: &mut TestAppContext) {
    let (root, cx) = chats(app);
    let field = rename(&root, cx);
    on_the_keyboard(cx);
    assert_eq!(drawn_by(&root, cx, |cx| cx.simulate_input("調べもの")), (0, 0));
    redraw(&root, cx);
    assert!(focused(&field, cx));
    assert_eq!(text(&field, cx), "調べもの");
}

// 完了の条件 1.
#[gpui::test]
fn a_chat_s_name_is_typed_in_none_of_the_window_s_fields(app: &mut TestAppContext) {
    let (root, cx) = chats(app);
    let field = rename(&root, cx);
    assert!(focused(&field, cx));
    cx.simulate_input("調べもの");
    root.read_with(cx, |root, cx| {
        assert!(root.inputs.iter().all(|own| own.entity_id() != field.entity_id()));
        assert!(root.inputs.iter().all(|own| own.read(cx).text() != "調べもの"));
    });
}

// 完了の条件 2.
#[gpui::test]
fn typing_in_a_chat_s_box_draws_only_the_page(app: &mut TestAppContext) {
    let (root, cx) = chats(app);
    let field = message_box(&root, cx);
    on_the_keyboard(cx);
    assert_eq!(drawn_by(&root, cx, |cx| cx.simulate_input("hi")), (0, 0));
    redraw(&root, cx);
    assert!(focused(&field, cx));
    assert_eq!(text(&field, cx), "hi");
}

// What the box shows for what is typed does not wait for the rest of the window to be drawn.
#[gpui::test]
fn the_emoji_of_the_name_typed_in_a_chat_s_box_are_listed_and_picked(app: &mut TestAppContext) {
    let (root, cx) = chats(app);
    let field = message_box(&root, cx);
    on_the_keyboard(cx);
    cx.simulate_input(":rocket");
    cx.run_until_parked();
    assert!(root.read_with(cx, |root, _| root.emoji_matches().is_some()));
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert!(text(&field, cx).starts_with('🚀'), "{}", text(&field, cx));
}

// What a text sent before failed for goes as the next is typed.
#[gpui::test]
fn what_a_chat_s_box_says_goes_as_it_is_typed_in(app: &mut TestAppContext) {
    let (root, cx) = chats(app);
    message_box(&root, cx);
    root.update(cx, |root, cx| {
        root.detail_mut().unwrap().error = Some("断られました。".into());
        cx.notify();
    });
    cx.run_until_parked();
    at(cx, "bubble-failed");
    cx.simulate_input("a");
    cx.run_until_parked();
    assert!(cx.debug_bounds("bubble-failed").is_none());
}

// A row that Tab came to keeps the focus as the rest of the window is drawn again.
#[gpui::test]
fn a_chat_of_the_list_keeps_the_focus_as_the_rest_is_drawn(app: &mut TestAppContext) {
    let (root, cx) = chats(app);
    let row = root.read_with(cx, |root, cx| page(root, cx).stops.get("chat-row/m1/c1", cx));
    cx.update(|window, cx| window.focus(&row, cx));
    redraw(&root, cx);
    redraw(&root, cx);
    assert!(cx.update(|window, _| row.is_focused(window)));
}

// What the IME converts takes the keys first: Esc does not leave the name.
#[gpui::test]
fn the_keys_of_what_is_being_converted_do_not_reach_the_chat(app: &mut TestAppContext) {
    let (root, cx) = chats(app);
    let field = rename(&root, cx);
    let editing = |cx: &mut VisualTestContext| root.read_with(cx, |root, cx| page(root, cx).editing);
    cx.update(|window, cx| {
        field.update(cx, |field, cx| {
            field.replace_and_mark_text_in_range(None, "しらべ", None, window, cx);
        })
    });
    cx.simulate_keystrokes("escape");
    assert!(editing(cx), "Esc is the IME's");
    cx.update(|window, cx| field.update(cx, |field, cx| field.unmark_text(window, cx)));
    cx.simulate_keystrokes("escape");
    assert!(!editing(cx), "converted, Esc leaves the name");
}

// What the page is drawn from is the window's state too: changed, the page is drawn again.
#[gpui::test]
fn the_chats_show_what_the_window_s_state_comes_to(app: &mut TestAppContext) {
    let (root, cx) = chats(app);
    assert!(cx.debug_bounds("chat-note").is_none());
    change_page(&root, cx, |page| page.lists.clear());
    redraw(&root, cx);
    at(cx, "chat-note");
}

// The light round the box of a chat at work is drawn under the page, and is gone with it.
#[gpui::test]
fn the_light_of_a_chat_at_work_is_drawn_under_the_page(app: &mut TestAppContext) {
    let (root, cx) = chats(app);
    cx.update(|_, cx| anim::set_motion_reduced(cx, false));
    let lit = |cx: &mut VisualTestContext| root.read_with(cx, |root, cx| root.parts.under_the_chat(cx));
    assert!(lit(cx).is_empty(), "it does nothing");
    root.update(cx, |root, cx| {
        root.chat_live().unwrap().machines.list[0].sessions[0].status = gasho_gpui::state::SessionStatus::Busy;
        cx.notify();
    });
    cx.run_until_parked();
    assert_eq!(lit(cx), ["composer-glow-pulse"]);
    // The page drawn alone keeps it.
    let row = at(cx, "chat-row/m1/c1").center();
    move_to(cx, row);
    cx.run_until_parked();
    assert_eq!(lit(cx), ["composer-glow-pulse"]);
    root.update(cx, |root, cx| root.go(Route::Devices, cx));
    redraw(&root, cx);
    assert!(lit(cx).is_empty());
}

// The connection lost, the page stays as it is, with the name being written; signed out, nothing of it is left for who
// signs in next.
#[gpui::test]
fn the_chats_outlive_a_lost_connection_and_not_a_sign_out(app: &mut TestAppContext) {
    let (root, cx) = chats(app);
    let field = rename(&root, cx);
    cx.simulate_input("調べもの");
    root.update(cx, |root, cx| {
        root.ws_event(ws::Event::Reconnecting { error: "lost".into() }, cx);
    });
    redraw(&root, cx);
    at(cx, "chat-row/m1/c1");
    assert!(root.read_with(cx, |root, cx| page(root, cx).editing));
    assert_eq!(text(&field, cx), "調べもの");

    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &root.screen else {
            unreachable!("the tests' window is connected")
        };
        let again = live.connected.clone();
        root.ws_event(ws::Event::Unauthorized, cx);
        assert!(matches!(root.screen, Screen::Pair));
        root.connected(again, cx);
        // Nothing is connected to.
        root.chat_live().unwrap().ws = None;
        let page = page(root, cx);
        assert!(page.lists.is_empty() && page.page == Page::Latest && !page.editing);
    });
}

#[gpui::test]
#[ignore = "run with --nocapture for timings"]
fn profile_the_pointer_over_the_chats(app: &mut TestAppContext) {
    let (root, cx) = chats(app);
    root.update(cx, |root, cx| {
        let sessions = &mut root.chat_live().unwrap().machines.list[0].sessions;
        sessions.extend((0..500).map(|i| SessionInfo {
            session_id: format!("w{i}"),
            cwd: format!("/worktrees/{i}"),
            managed: true,
            ..Default::default()
        }));
        cx.notify();
    });
    cx.run_until_parked();
    let over = ["chat-row/m1/c1", "chat-row/m1/c2"].map(|row| at(cx, row).center());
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
