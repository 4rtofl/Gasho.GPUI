// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gpui::{ClipboardItem, Entity, Modifiers, Point, ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use super::super::super::parts::window_for_test;
use super::super::super::tab_stops::session_tests::{at, tab};
use super::super::super::tests::root_for_test;
use super::super::super::{INPUT, Root, Screen};
use super::*;

/// More rows than are ever in view of a window 900px high, with those that are drawn out of it (the first, those up to
/// the first card, those from the last on).
const FEW: usize = 30;

fn said(uuid: String, role: &str, text: String) -> Value {
    json!({"uuid": uuid, "role": role, "blocks": [{"type": "text", "text": text}]})
}

/// `turns` messages, each with a reply of a paragraph, a list, a code block and a table too wide for the column.
fn turns(turns: usize) -> Vec<Value> {
    (0..turns)
        .flat_map(|n| {
            let wide = "とても長い見出しの列".repeat(12);
            let reply = format!(
                "返答 {n}。\n\n- 一つめ\n- 二つめ\n\n```rust\nlet code_{n} = \"{}\";\n```\n\n| 名前 | {wide} |\n| --- | --- |\n| 値 {n} | b |\n\n終わり {n}。",
                "x".repeat(200)
            );
            [
                said(format!("u{n}"), "user", format!("お願い {n}")),
                said(format!("a{n}"), "assistant", reply),
            ]
        })
        .collect()
}

/// A window on the session s1, idle, with the conversation `entries`, read at its end.
fn window(app: &mut TestAppContext, entries: Vec<Value>) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window_for_test(app, move |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = serde_json::from_value(json!([{"id": "m1", "name": "box", "connected": true,
            "sessions": [{"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"}]}]))
        .expect("a machine");
        live.follow_open_session();
        let mut transcript = live.detail.as_mut().expect("the session is open").transcript_mut();
        transcript.loaded = true;
        transcript.entries = serde_json::from_value(json!(entries)).expect("entries");
        transcript.revision += 1;
        drop(transcript);
        root
    });
    root.update(cx, |root, cx| root.sync_forms(cx));
    cx.update(|window, _| window.activate_window());
    cx.simulate_resize(size(px(1400.), px(900.)));
    cx.run_until_parked();
    // As it is left alone for a while, and drawn as it is scrolled then.
    cx.executor().advance_clock(SETTLES * 2);
    redraw(&root, cx);
    (root, cx)
}

fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| root.redraw_conversation(cx));
    cx.run_until_parked();
}

fn read<T>(root: &Entity<Root>, cx: &mut VisualTestContext, f: impl FnOnce(&Detail) -> T) -> T {
    root.read_with(cx, |root, _| f(root.detail_ref().expect("the session is open")))
}

fn in_part(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    read(root, cx, |detail| detail.text_picks.drawn_in_part().is_some())
}

fn pieces(root: &Entity<Root>, cx: &mut VisualTestContext) -> Vec<String> {
    let pieces = read(root, cx, |detail| detail.text_picks.pieces());
    pieces.iter().map(ToString::to_string).collect()
}

/// Turns the wheel over the conversation by `by`, down where it is negative.
fn wheel(cx: &mut VisualTestContext, by: f32) {
    cx.simulate_event(ScrollEvent {
        position: point(px(800.), px(300.)),
        delta: ScrollDelta::Pixels(point(px(0.), px(by))),
        ..Default::default()
    });
    cx.run_until_parked();
}

/// Scrolls the conversation to `to` px from its top.
fn scroll_to(root: &Entity<Root>, cx: &mut VisualTestContext, to: Pixels) {
    read(root, cx, |detail| detail.scroll.set_offset(point(px(0.), -to)));
    redraw(root, cx);
}

/// Where each row lies, and how far the conversation scrolls.
fn places(root: &Entity<Root>, cx: &mut VisualTestContext) -> (Vec<Bounds<Pixels>>, Pixels) {
    read(root, cx, |detail| {
        let rows = 0..detail.scroll.children_count();
        let bounds = rows.map(|row| detail.scroll.bounds_for_item(row).expect("a row"));
        (bounds.collect(), detail.scroll.max_offset().y)
    })
}

/// How many rows a turn of the wheel made.
fn made(cx: &mut VisualTestContext) -> usize {
    MADE.set(0);
    wheel(cx, 200.);
    MADE.get()
}

#[test]
fn a_turn_of_the_wheel_makes_as_many_rows_of_a_long_conversation_as_of_a_short_one() {
    let made = [40, 200].map(|count| {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, turns(count));
        wheel(cx, 200.);
        assert!(in_part(&root, cx), "{count} turns");
        let made = made(cx);
        assert!((1..=FEW).contains(&made), "{made} rows made of {count} turns");
        made
    });
    assert!(made[0].abs_diff(made[1]) <= 2, "{made:?}");
}

#[test]
fn the_rows_lie_where_they_do_with_all_of_them_made_wherever_it_is_scrolled() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, turns(60));
    assert!(!in_part(&root, cx), "measured");
    let whole = places(&root, cx);
    for part in [1., 0.73, 0.5, 0.21, 0., 0.9] {
        scroll_to(&root, cx, whole.1 * part);
        assert!(in_part(&root, cx), "at {part}");
        let (bounds, max) = places(&root, cx);
        assert_eq!(max, whole.1, "at {part}");
        for (row, (now, was)) in bounds.iter().zip(&whole.0).enumerate() {
            assert!(
                (now.top() - was.top()).abs() <= px(1.) && (now.bottom() - was.bottom()).abs() <= px(1.),
                "row {row} at {part}: {now:?}, not {was:?}"
            );
        }
    }
    let restless = read(&root, cx, |detail| detail.row_heights.0.borrow().restless.clone());
    assert!(restless.is_empty(), "measured otherwise than made: {restless:?}");
}

#[test]
fn a_far_jump_shows_the_rows_it_comes_to_in_its_first_frame() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, turns(60));
    let max = places(&root, cx).1;
    wheel(cx, 200.);
    for part in [0.5, 0.1, 0.8] {
        scroll_to(&root, cx, max * part);
        let (bounds, _) = places(&root, cx);
        let view = read(&root, cx, |detail| detail.scroll.bounds());
        let drawn = pieces(&root, cx);
        for n in 0..60 {
            // The first row is the one above them all, and a turn has two.
            let message = bounds[1 + 2 * n];
            let top = message.top() - max * part;
            if top >= view.top() && top < view.bottom() {
                let text = format!("お願い {n}");
                assert!(drawn.contains(&text), "{text} at {part} is not drawn");
            }
        }
    }
}

#[test]
fn a_change_draws_all_of_the_rows_until_they_have_settled() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, turns(40));
    wheel(cx, 200.);
    assert!(in_part(&root, cx));

    cx.simulate_resize(size(px(1100.), px(900.)));
    cx.run_until_parked();
    assert!(!in_part(&root, cx), "narrower");
    wheel(cx, 20.);
    assert!(!in_part(&root, cx), "at once");
    cx.executor().advance_clock(SETTLES * 2);
    wheel(cx, 20.);
    assert!(!in_part(&root, cx), "measured");
    wheel(cx, 20.);
    assert!(in_part(&root, cx), "after a while");
}

#[test]
fn a_pick_from_a_row_far_out_of_view_has_the_rows_between_when_shift_ends_it() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, turns(40));
    let max = places(&root, cx).1;
    scroll_to(&root, cx, px(0.));
    let place = |root: &Entity<Root>, cx: &mut VisualTestContext, text: &str, at: usize| -> Point<Pixels> {
        read(root, cx, |detail| detail.text_picks.place_in(text, at)).unwrap_or_else(|| panic!("{text} is not drawn"))
    };
    let from = place(&root, cx, "お願い 1", 0);
    cx.simulate_mouse_move(from, None, Modifiers::none());
    cx.simulate_click(from, Modifiers::none());
    scroll_to(&root, cx, max);
    assert!(in_part(&root, cx), "a press alone picks nothing");
    let last = "お願い 39";
    let to = place(&root, cx, last, last.len());
    cx.simulate_mouse_move(to, None, Modifiers::none());
    cx.simulate_click(to, Modifiers::shift());
    cx.run_until_parked();

    cx.write_to_clipboard(ClipboardItem::new_string(String::new()));
    cx.simulate_keystrokes("ctrl-c");
    let copied = (cx.read_from_clipboard().and_then(|item| item.text())).expect("a text");
    for n in 1..39 {
        assert!(copied.contains(&format!("終わり {n}。")), "turn {n} is not in {copied}");
    }
    assert!(copied.starts_with("お願い 1") && copied.ends_with(last), "{copied}");
}

#[test]
fn tab_goes_through_the_controls_out_of_view_as_it_does_with_all_of_the_rows_made() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, turns(12));
    let goes = |cx: &mut VisualTestContext, back: bool| -> Vec<String> {
        let message = root.read_with(cx, |root, cx| root.focus(INPUT, cx));
        cx.update(|window, cx| window.focus(&message, cx));
        cx.run_until_parked();
        (0..60)
            .map(|_| {
                tab(&root, cx, back);
                at(&root, cx)
            })
            .collect()
    };
    let max = places(&root, cx).1;
    // From the same place each time: scrolled up, there is a control to go to what was sent.
    let scrolled_up = |cx: &mut VisualTestContext| {
        let message = root.read_with(cx, |root, cx| root.focus(INPUT, cx));
        cx.update(|window, cx| window.focus(&message, cx));
        scroll_to(&root, cx, max);
        for _ in 0..3 {
            wheel(cx, 100.);
        }
    };
    for back in [false, true] {
        // Measured anew: all of the rows are made meanwhile.
        read(&root, cx, |detail| {
            *detail.row_heights.0.borrow_mut() = State::default()
        });
        scrolled_up(cx);
        assert!(!in_part(&root, cx), "back: {back}");
        let whole = goes(cx, back);
        assert!(!in_part(&root, cx), "back: {back}");
        cx.executor().advance_clock(SETTLES * 2);
        scrolled_up(cx);
        assert!(in_part(&root, cx), "back: {back}");
        assert_eq!(goes(cx, back), whole, "back: {back}");
    }
}

#[test]
fn a_table_and_code_scrolled_sideways_are_as_they_were_once_they_are_in_view_again() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, turns(40));
    let max = places(&root, cx).1;
    scroll_to(&root, cx, max * 0.5);
    scroll_to(&root, cx, max * 0.5);
    let boxes = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        let code = cx.debug_bounds("code-scroll").expect("a code block");
        (code, places(root, cx))
    };
    let before = boxes(&root, cx);
    cx.simulate_event(ScrollEvent {
        position: before.0.center(),
        delta: ScrollDelta::Pixels(point(px(-120.), px(0.))),
        ..Default::default()
    });
    cx.run_until_parked();
    scroll_to(&root, cx, px(0.));
    scroll_to(&root, cx, max * 0.5);
    // In the first frame it is in view again.
    assert_eq!(boxes(&root, cx), before);
    let restless = read(&root, cx, |detail| detail.row_heights.0.borrow().restless.len());
    assert_eq!(restless, 0);
}

#[test]
fn a_figure_a_picture_and_what_is_open_are_drawn_out_of_view_too() {
    let still = |text: &str| still_blocks(&markdown::parse(text, Html::Skip));
    assert!(still(
        "段落。\n\n- `a`\n\n| a | b |\n| - | - |\n| c | d |\n\n```sh\nls\n```"
    ));
    assert!(!still("- ![図](a.png)"));
    assert!(!still("> ```gasho-ui\n> {}\n> ```"));

    let mut app = TestAppContext::single();
    let mut entries = turns(40);
    entries[41] = said("a20".into(), "assistant", "```gasho-ui\n{}\n```".into());
    let (root, cx) = window(&mut app, entries);
    wheel(cx, 200.);
    assert!(in_part(&root, cx));
    let measured = read(&root, cx, |detail| detail.row_heights.0.borrow().measured.clone());
    let still = &measured.expect("measured").still;
    let moving: Vec<usize> = (0..still.len()).filter(|&row| !still[row]).collect();
    assert_eq!(moving, [41, 79], "the figure's, and the latest");
}
