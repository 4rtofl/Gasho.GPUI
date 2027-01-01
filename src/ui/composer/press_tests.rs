// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The message box, the cards over it and the way to the latest message lie over the end of a conversation shown whole:
//! what is pressed there is theirs, and nothing of the conversation hidden under them is.

use std::time::Duration;

use gpui::{
    Bounds, ClipboardItem, Entity, Modifiers, MouseButton, Pixels, Point, ScrollDelta, ScrollEvent, TestAppContext,
    VisualTestContext, point, px, size,
};
use serde_json::{Value, json};

use super::super::parts::window_for_test;
use super::super::tests::root_for_test;
use super::super::theme::RADIUS_COMPOSER;
use super::super::{INPUT, Popover, Root, Screen};

/// A window of a computer, and one narrower than gasho-web's `sm`.
pub(super) const WIDTHS: [f32; 2] = [1400., 600.];

pub(super) const HREF: &str = "https://a.example/steps";

/// The text of the link in the first reply: longer than a line, for its first to go all across the column.
pub(super) fn link() -> String {
    "手順の頁".repeat(20)
}

pub(super) fn said(uuid: &str, role: &str, text: &str) -> Value {
    json!({"uuid": uuid, "role": role, "blocks": [{"type": "text", "text": text}]})
}

/// A window `width` wide on the session s1, managed, with `session`'s fields: a long reply that ends with the link, then
/// a turn done.
pub(super) fn window(app: &mut TestAppContext, width: f32, session: Value) -> (Entity<Root>, &mut VisualTestContext) {
    let mut fields = json!({"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"});
    let session = session.as_object().expect("an object").clone();
    fields.as_object_mut().expect("an object").extend(session);
    let reply = "一つの段落。\n\n".repeat(60) + &format!("[{}]({HREF})", link());
    let entries = json!([
        said("u0", "user", "調べて"),
        said("a0", "assistant", &reply),
        said("u1", "user", "続けて"),
        said("a1", "assistant", "終わりました。"),
    ]);
    let (root, cx) = window_for_test(app, move |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = serde_json::from_value(json!([{
            "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.60.0", "sessions": [fields]
        }]))
        .expect("a machine");
        live.follow_open_session();
        let mut transcript = live.detail.as_mut().expect("the session is open").transcript_mut();
        transcript.entries = serde_json::from_value(entries).expect("entries");
        drop(transcript);
        root
    });
    root.update(cx, |root, cx| root.sync_forms(cx));
    cx.simulate_resize(size(px(width), px(900.)));
    settle(&root, cx);
    (root, cx)
}

/// Drawn again once what moves has come to rest.
pub(super) fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..2 {
        cx.executor().advance_clock(Duration::from_secs(1));
        root.update(cx, |root, cx| {
            root.redraw_conversation(cx);
            cx.notify();
        });
        cx.run_until_parked();
    }
}

#[track_caller]
pub(super) fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is not drawn"))
}

/// Where the byte `at` of the text `text` of the conversation is.
#[track_caller]
fn place(root: &Entity<Root>, cx: &mut VisualTestContext, text: &str, at: usize) -> Point<Pixels> {
    let picks = root.read_with(cx, |root, _| {
        root.detail_ref().expect("the session is open").text_picks.clone()
    });
    picks
        .place_in(text, at)
        .unwrap_or_else(|| panic!("no piece {text:?} in {:?}", picks.pieces()))
}

/// A place on the link's first line, near its start.
#[track_caller]
pub(super) fn on_link(root: &Entity<Root>, cx: &mut VisualTestContext) -> Point<Pixels> {
    place(root, cx, &link(), "手順".len())
}

/// How far down the message box's text is.
fn field(cx: &mut VisualTestContext) -> Pixels {
    bounds(cx, "message-box").top() + px(24.)
}

/// `up` over the message box and what is over it.
fn above(cx: &mut VisualTestContext, up: f32) -> Pixels {
    bounds(cx, "composer-column").top() - px(up)
}

pub(super) fn wheel(cx: &mut VisualTestContext, position: Point<Pixels>, y: Pixels) {
    cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.), y)),
        ..Default::default()
    });
}

/// Scrolls the conversation with the wheel until what `find` finds is `y` down the window, and tells where it is.
#[track_caller]
pub(super) fn bring(
    root: &Entity<Root>,
    cx: &mut VisualTestContext,
    y: Pixels,
    find: impl Fn(&Entity<Root>, &mut VisualTestContext) -> Point<Pixels>,
) -> Point<Pixels> {
    let from = find(root, cx);
    let over = bounds(cx, "conversation").origin + point(px(10.), px(100.));
    wheel(cx, over, y - from.y);
    settle(root, cx);
    let to = find(root, cx);
    assert!((to.y - y).abs() <= px(1.), "at {to:?} from {from:?}, not {y:?} down");
    point(to.x, y)
}

pub(super) fn click(root: &Entity<Root>, cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.simulate_click(at, Modifiers::none());
    settle(root, cx);
}

/// Whether what is typed goes to the message box, as its lists take it.
fn typing(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| {
        let root = root.read(cx);
        root.focus(INPUT, cx).is_focused(window) && !root.detail_ref().expect("the session is open").left_box
    })
}

pub(super) fn scrolled(root: &Entity<Root>, cx: &mut VisualTestContext) -> Pixels {
    root.read_with(cx, |root, _| {
        root.detail_ref().expect("the session is open").scroll.offset().y
    })
}

/// The link brought into sight is opened by a click: it was the one hidden.
#[track_caller]
fn the_link_opens_in_sight(root: &Entity<Root>, cx: &mut VisualTestContext) {
    let y = above(cx, 80.);
    let at = bring(root, cx, y, on_link);
    click(root, cx, at);
    assert_eq!(cx.opened_url().as_deref(), Some(HREF));
}

// 4rtofl/Gasho.Epic#1541, as it was found: 「再生成」 under the message box, and the box pressed there. With no Gasho
// server to send to, the card says so once the button is pressed.
#[test]
fn a_press_on_the_message_box_does_not_send_the_message_again_by_the_button_hidden_under_it() {
    for width in WIDTHS {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, width, json!({}));
        let regenerate = |_: &Entity<Root>, cx: &mut VisualTestContext| bounds(cx, "reply-regenerate").center();
        let y = field(cx);
        let hidden = bring(&root, cx, y, regenerate);
        // The conversation's margin, which takes the box's place for the keys.
        let margin = bounds(cx, "conversation").origin + point(px(10.), px(100.));
        click(&root, cx, margin);
        assert!(!typing(&root, cx), "{width}");

        click(&root, cx, hidden);
        let said = cx.debug_bounds("reply-card-error");
        assert!(said.is_none(), "{width}: nothing is sent");
        assert!(typing(&root, cx), "{width}: the box is written in");

        // In sight, it is pressed.
        let y = above(cx, 40.);
        let shown = bring(&root, cx, y, regenerate);
        click(&root, cx, shown);
        assert!(cx.debug_bounds("reply-card-error").is_some(), "{width}");
    }
}

#[test]
fn a_press_on_the_message_box_or_around_it_opens_no_link_and_copies_nothing_hidden_there() {
    for width in WIDTHS {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, width, json!({}));
        let field = field(cx);
        // Under the box, where the conversation shows through (`pb-2`).
        let foot = bounds(cx, "conversation").bottom() - px(4.);
        for y in [field, foot] {
            let hidden = bring(&root, cx, y, on_link);
            click(&root, cx, hidden);
            assert_eq!(cx.opened_url(), None, "{width}, {y:?} down");
        }

        cx.write_to_clipboard(ClipboardItem::new_string("前の控え".into()));
        let copy = |_: &Entity<Root>, cx: &mut VisualTestContext| bounds(cx, "reply-copy").center();
        let copied = |cx: &mut VisualTestContext| cx.read_from_clipboard().and_then(|item| item.text());
        let hidden = bring(&root, cx, field, copy);
        click(&root, cx, hidden);
        assert_eq!(copied(cx).as_deref(), Some("前の控え"), "{width}");

        let y = above(cx, 40.);
        let shown = bring(&root, cx, y, copy);
        click(&root, cx, shown);
        assert_eq!(copied(cx).as_deref(), Some("終わりました。"), "{width}");
        the_link_opens_in_sight(&root, cx);
    }
}

#[test]
fn a_press_on_a_card_over_the_message_box_is_the_card_s_and_opens_no_link_under_it() {
    let asked = |request: Value| json!({"status": "waiting", "permissionRequests": [request]});
    for width in WIDTHS {
        let mut app = TestAppContext::single();
        let options = json!([{"label": "A", "preview": "│ 案 │"}, {"label": "B"}]);
        let questions = json!([{"question": "どちらにしますか", "options": options}]);
        let request = json!({"id": "p1", "toolName": "AskUserQuestion", "input": "{}", "questions": questions});
        let (root, cx) = window(&mut app, width, asked(request));
        let option = bounds(cx, "option-0-0");
        let hidden = bring(&root, cx, option.center().y, on_link);
        assert!(option.contains(&hidden), "{width}: {hidden:?} in {option:?}");
        assert!(cx.debug_bounds("question-preview-0").is_none());
        click(&root, cx, hidden);
        assert_eq!(cx.opened_url(), None, "{width}");
        assert!(cx.debug_bounds("question-preview-0").is_some(), "{width}: it is chosen");
        the_link_opens_in_sight(&root, cx);

        let mut app = TestAppContext::single();
        let request = json!({"id": "p1", "toolName": "Bash", "input": "npm test"});
        let (root, cx) = window(&mut app, width, asked(request));
        let card = bounds(cx, "permission-card");
        let y = bounds(cx, "perm-tool").center().y;
        let hidden = bring(&root, cx, y, on_link);
        assert!(card.contains(&hidden), "{width}: {hidden:?} in {card:?}");
        click(&root, cx, hidden);
        assert_eq!(cx.opened_url(), None, "{width}");
        the_link_opens_in_sight(&root, cx);
    }
}

#[test]
fn a_press_on_the_way_to_the_latest_message_goes_there_and_opens_no_link_under_it() {
    for width in WIDTHS {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, width, json!({}));
        let near_end = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| root.detail_ref().expect("the session is open").near_end())
        };
        // 40px, 12px over the column (`mb-3`), in its middle.
        let column = bounds(cx, "composer-column");
        let button = point(column.center().x, column.top() - px(12. + 20.));
        let across = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            let text = link();
            (text.char_indices())
                .map(|(at, _)| place(root, cx, &text, at))
                .find(|place| (place.x - button.x).abs() < px(12.))
                .expect("the link goes under it")
        };
        let hidden = bring(&root, cx, button.y, across);
        assert!(!near_end(&root, cx), "{width}: the button is drawn");
        click(&root, cx, hidden);
        assert_eq!(cx.opened_url(), None, "{width}");
        assert!(near_end(&root, cx), "{width}: at the latest");
        the_link_opens_in_sight(&root, cx);
    }
}

// What a press on the box is kept from is a press of the conversation alone.
#[test]
fn over_the_message_box_the_wheel_scrolls_the_conversation_and_a_pick_or_a_list_ends() {
    for width in WIDTHS {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, width, json!({}));
        let y = above(cx, 80.);
        let from = bring(&root, cx, y, |root, cx| place(root, cx, &link(), 0));
        let before = scrolled(&root, cx);
        let field = point(from.x, field(cx));
        wheel(cx, field, px(-30.));
        settle(&root, cx);
        assert_eq!(scrolled(&root, cx), before - px(30.), "{width}");

        // From the conversation's text, let go of over the box.
        let from = place(&root, cx, &link(), 0);
        let to = place(&root, cx, &link(), "手順".len());
        cx.simulate_mouse_move(from, None, Modifiers::none());
        cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
        let picks = root.read_with(cx, |root, _| {
            root.detail_ref().expect("the session is open").text_picks.clone()
        });
        assert_eq!(picks.text().as_deref(), Some("手順"), "{width}");
        cx.simulate_mouse_up(field, MouseButton::Left, Modifiers::none());
        assert!(!picks.dragging(), "{width}: let go of");
        assert!(picks.text().is_some(), "{width}: and kept");

        root.update(cx, |root, cx| {
            root.popover = Some(Popover::SentPrompts);
            cx.notify();
        });
        settle(&root, cx);
        assert!(cx.debug_bounds("sent-prompt-0").is_some(), "{width}: the list is open");
        let foot = point(from.x, bounds(cx, "conversation").bottom() - px(4.));
        click(&root, cx, foot);
        assert_eq!(root.read_with(cx, |root, _| root.popover), None, "{width}");
        assert_eq!(picks.text(), None, "{width}: a press out of the text lets go of it");
    }
}

// Shown in pages, the conversation ends above the message box, but for the box's top corners.
#[test]
fn a_link_of_a_page_is_opened_in_sight_and_not_under_the_message_box_s_top() {
    for width in WIDTHS {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, width, json!({}));
        root.update(cx, |root, cx| {
            let mut transcript = root.detail_mut().expect("the session is open").transcript_mut();
            transcript.turns = serde_json::from_value(json!([
                {"index": 0, "uuid": "u0", "prompt": "調べて", "endTs": "2026-12-13T03:10:00Z"},
                {"index": 2, "uuid": "u1", "prompt": "続けて", "endTs": "2026-12-13T03:40:00Z"}
            ]))
            .expect("turns");
            drop(transcript);
            root.go_page(0, cx);
        });
        settle(&root, cx);
        assert!(cx.debug_bounds("session-page").is_some(), "{width}: in pages");
        let corners = bounds(cx, "message-box").top() + px(RADIUS_COMPOSER / 2.);
        let hidden = bring(&root, cx, corners, on_link);
        click(&root, cx, hidden);
        assert_eq!(cx.opened_url(), None, "{width}");
        the_link_opens_in_sight(&root, cx);
    }
}
