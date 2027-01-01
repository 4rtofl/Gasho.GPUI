// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui::i18n::ARABIC;
use gpui::{
    ClipboardItem, Entity, Modifiers, MouseButton, Point, ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext,
};
use serde_json::{Value, json};

use super::super::super::input::InputEvent;
use super::super::super::parts::window_for_test;
use super::super::super::scrollbar::{painted_ids, thumbs_on};
use super::super::super::tab_stops::session_tests::{at, settle, tab};
use super::super::super::tests::{hub_event, root_for_test};
use super::super::super::{INPUT, Root, Screen};
use super::*;

/// More rows than are ever in view of a window 900px high, with those that are drawn out of it (the first, those up to
/// the first card, those from the last on).
const FEW: usize = 30;

fn said(uuid: String, role: &str, text: String) -> Value {
    json!({"uuid": uuid, "role": role, "blocks": [{"type": "text", "text": text}]})
}

/// The messages `turns`, each with a reply of a paragraph, a list, a code block and a table too wide for the column.
fn turns(turns: Range<usize>) -> Vec<Value> {
    turns
        .flat_map(|n| {
            let wide = "abcdefghij".repeat(30);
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

/// As [`turns`], without boxes that scroll sideways: the room of their bars comes a frame after the rows, which moves
/// what is read by as much, whether it is drawn in part or not.
fn plain(turns: Range<usize>) -> Vec<Value> {
    turns
        .flat_map(|n| {
            let reply = format!("{}終わり {n}。", "段落。\n\n".repeat(8));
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

/// The next frame, with nothing asked to be drawn again but what asked for it itself.
fn next_frame(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.simulate_next_frame(cx));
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

/// How far down the window each of `rows` is, with the conversation scrolled by `offset`.
fn tops(rows: &[Bounds<Pixels>], offset: Pixels) -> Vec<Pixels> {
    rows.iter().map(|row| row.top() + offset).collect()
}

/// That the text is drawn of each row in view and of the one after them, where a paragraph picked by a triple click ends.
/// The conversation is `first` and the messages after it.
#[track_caller]
fn has_its_text(root: &Entity<Root>, cx: &mut VisualTestContext, first: usize, when: &str) {
    let (bounds, _) = places(root, cx);
    let (view, offset) = read(root, cx, |detail| (detail.scroll.bounds(), detail.scroll.offset().y));
    let drawn = pieces(root, cx);
    // The first is the one above them all, and a turn has two; the last are the ones after them.
    let rows = &bounds[1..bounds.len() - 1];
    let shown =
        |bounds: &Bounds<Pixels>| bounds.top() + offset < view.bottom() && bounds.bottom() + offset > view.top();
    let from = rows
        .iter()
        .position(shown)
        .unwrap_or_else(|| panic!("no row is in view: {when}"));
    let to = rows.iter().rposition(shown).expect("a row") + 1;
    for row in from..=to.min(rows.len() - 1) {
        let n = first + row / 2;
        let text = if row % 2 == 0 {
            format!("お願い {n}")
        } else {
            format!("終わり {n}。")
        };
        assert!(drawn.contains(&text), "{text} is not drawn: {when}");
    }
}

/// Left alone until the conversation is drawn in part.
#[track_caller]
fn rest(root: &Entity<Root>, cx: &mut VisualTestContext) {
    redraw(root, cx);
    cx.executor().advance_clock(SETTLES * 2);
    redraw(root, cx);
    redraw(root, cx);
    assert!(in_part(root, cx), "it has come to rest");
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
        let (root, cx) = window(&mut app, turns(0..count));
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
    the_rows_lie_as_they_do_with_all_of_them_made();
}

#[test]
fn so_they_do_on_screens_read_from_right_to_left() {
    i18n::use_language_on_this_thread(&ARABIC);
    the_rows_lie_as_they_do_with_all_of_them_made();
}

fn the_rows_lie_as_they_do_with_all_of_them_made() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, turns(0..60));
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
    let (root, cx) = window(&mut app, turns(0..60));
    let max = places(&root, cx).1;
    wheel(cx, 200.);
    for part in [0.5, 0.1, 0.8] {
        scroll_to(&root, cx, max * part);
        has_its_text(&root, cx, 0, &format!("at {part}"));
    }
}

#[test]
fn the_rows_read_stay_and_the_end_is_followed_as_entries_come_before_and_after() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, turns(10..50));
    root.update(cx, |root, _| {
        let detail = root.detail_mut().expect("the session is open");
        detail.transcript_mut().start = 20;
        detail.transcript_mut().total = 100;
        detail.scroll.set_offset(point(px(0.), px(-3000.)));
    });
    // The window too, as it is once such a conversation is open.
    settle(&root, cx);
    rest(&root, cx);
    has_its_text(&root, cx, 10, "before the older come");
    let offset = |cx: &mut VisualTestContext| read(&root, cx, |detail| detail.scroll.offset().y);
    let view = |cx: &mut VisualTestContext| read(&root, cx, |detail| detail.scroll.bounds());
    let (before, max) = places(&root, cx);
    let room = view(cx);
    let before = tops(&before, offset(cx));
    let event = json!({"type": "transcript.page", "machine": "m1", "sessionId": "s1", "entries": plain(0..10),
        "start": 0, "total": 100, "before": 20});
    root.update_in(cx, |root, _, cx| {
        (root.detail_mut().expect("the session is open")).set_awaited(super::super::super::Page::Older);
        root.ws_event(hub_event(event), cx);
    });
    cx.run_until_parked();
    rest(&root, cx);
    has_its_text(&root, cx, 0, "after the older came");
    let (after, longer) = places(&root, cx);
    assert_eq!(view(cx), room, "it has the same room");
    assert!(longer > max + px(1000.));
    let after = tops(&after, offset(cx));
    // The first in view, 20 rows further down now.
    let first = (1..before.len())
        .find(|&row| before[row] > px(100.))
        .expect("a row in view");
    let moved = after[first + 20] - before[first];
    assert!(
        moved.abs() < px(1.),
        "row {first} moved by {moved:?}: {before:?} {after:?}"
    );

    scroll_to(&root, cx, longer);
    assert!(in_part(&root, cx));
    let event = json!({"type": "transcript.append", "machine": "m1", "sessionId": "s1", "entries": plain(50..51)});
    root.update_in(cx, |root, _, cx| root.ws_event(hub_event(event), cx));
    cx.run_until_parked();
    rest(&root, cx);
    let longest = places(&root, cx).1;
    assert!(longest > longer);
    assert_eq!(offset(cx), -longest, "it follows its end");
    has_its_text(&root, cx, 0, "at the new end");
}

#[test]
fn each_frame_on_the_way_to_a_message_sent_has_the_rows_it_goes_by() {
    let mut app = TestAppContext::single();
    app.update(|cx| super::super::super::anim::set_motion_reduced(cx, false));
    let (root, cx) = window(&mut app, turns(0..40));
    let max = places(&root, cx).1;
    scroll_to(&root, cx, max);
    // The third message: the first child is the row above them all.
    root.update(cx, |root, cx| root.pick_sent_prompt(5, cx));
    let mut on_the_way = 0;
    for step in 0..40 {
        cx.executor().advance_clock(Duration::from_millis(25));
        redraw(&root, cx);
        assert!(in_part(&root, cx), "at step {step}");
        has_its_text(&root, cx, 0, &format!("at step {step}"));
        let offset = read(&root, cx, |detail| detail.scroll.offset().y);
        on_the_way += usize::from(offset > -max && offset < px(-3000.));
    }
    assert!(on_the_way > 1, "it glides there");
    let (bounds, _) = places(&root, cx);
    let (view, offset) = read(&root, cx, |detail| (detail.scroll.bounds(), detail.scroll.offset().y));
    let there = bounds[5].top() + offset - view.top();
    assert!(there >= px(0.) && there < px(100.), "{there:?}");
}

#[test]
fn the_thumb_dragged_shows_the_rows_it_goes_to() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, turns(0..60));
    let max = places(&root, cx).1;
    scroll_to(&root, cx, max);
    let bars = thumbs_on("transcript").expect("its bars");
    let from = bars[0].center();
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    for up in [100., 400., 250.] {
        let to = from - point(px(0.), px(up));
        cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
        cx.run_until_parked();
        assert!(in_part(&root, cx), "{up} up");
        assert!(read(&root, cx, |detail| detail.scroll.offset().y) > -max, "{up} up");
        has_its_text(&root, cx, 0, &format!("{up} up"));
    }
    cx.simulate_mouse_up(from, MouseButton::Left, Modifiers::none());
}

#[test]
fn a_row_that_turns_out_otherwise_than_it_was_measured_puts_the_others_right() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, turns(0..40));
    let whole = places(&root, cx);
    // What was asked for before is no help to it.
    for _ in 0..3 {
        next_frame(cx);
    }
    read(&root, cx, |detail| {
        let mut state = detail.row_heights.0.borrow_mut();
        let measured = state.measured.take().expect("measured");
        let mut heights = measured.heights.clone();
        heights[41] += px(50.);
        state.measured = Some(Rc::new(Measured {
            heights,
            still: measured.still.clone(),
            cards: measured.cards.clone(),
            texts: measured.texts.clone(),
        }));
    });
    let to = whole.0[42].top() - whole.0[0].top() - px(100.);
    read(&root, cx, |detail| detail.scroll.set_offset(point(px(0.), -to)));
    wheel(cx, 1.);
    next_frame(cx);
    assert!(in_part(&root, cx));
    let restless = read(&root, cx, |detail| detail.row_heights.0.borrow().restless.clone());
    assert_eq!(restless, BTreeSet::from([41]));
    assert_eq!(places(&root, cx).1, whole.1);
}

#[test]
fn a_change_draws_all_of_the_rows_until_they_have_settled() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, turns(0..40));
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
    let (root, cx) = window(&mut app, turns(0..40));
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
    let (root, cx) = window(&mut app, turns(0..12));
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
        settle(&root, cx);
        assert!(cx.debug_bounds("to-latest").is_some());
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
    let (root, cx) = window(&mut app, turns(0..40));
    let max = places(&root, cx).1;
    scroll_to(&root, cx, max * 0.5);
    let texts = |n: usize| [format!("let code_{n} = \"{}\";", "x".repeat(200)), format!("値 {n}")];
    let at = |cx: &mut VisualTestContext, n: usize| {
        texts(n).map(|text| read(&root, cx, |detail| detail.text_picks.place_in(&text, 0)))
    };
    let in_view = |place: &Option<Point<Pixels>>| place.is_some_and(|at| at.y > px(100.) && at.y < px(650.));
    let n = (0..40)
        .find(|&n| at(cx, n).iter().all(in_view))
        .expect("a turn's code and table in view");
    let before = at(cx, n).map(|place| place.expect("in view"));
    let rows = places(&root, cx);
    for place in before {
        // Turned sideways over a box in it, the wheel takes the conversation down too.
        scroll_to(&root, cx, max * 0.5);
        cx.simulate_event(ScrollEvent {
            position: place + point(px(20.), px(0.)),
            delta: ScrollDelta::Pixels(point(px(-120.), px(0.))),
            ..Default::default()
        });
        cx.run_until_parked();
    }
    scroll_to(&root, cx, max * 0.5);
    let across = before.map(|place| Some(place - point(px(120.), px(0.))));
    assert_eq!(at(cx, n), across, "scrolled sideways");
    scroll_to(&root, cx, px(0.));
    assert_eq!(at(cx, n), [None, None], "out of view");
    scroll_to(&root, cx, max * 0.5);
    // In the first frame it is in view again.
    assert_eq!(at(cx, n), across);
    assert_eq!(places(&root, cx), rows);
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
    assert!(!still("- ```mermaid\n  flowchart LR\n  ```"));

    let mut app = TestAppContext::single();
    let mut entries = turns(0..40);
    entries[41] = said("a20".into(), "assistant", "```gasho-ui\n{}\n```".into());
    let (root, cx) = window(&mut app, entries);
    wheel(cx, 200.);
    assert!(in_part(&root, cx));
    let measured = read(&root, cx, |detail| detail.row_heights.0.borrow().measured.clone());
    let still = &measured.expect("measured").still;
    let moving: Vec<usize> = (0..still.len()).filter(|&row| !still[row]).collect();
    assert_eq!(moving, [41, 79], "the figure's, and the latest");
}

#[test]
fn it_goes_on_to_a_message_sent_by_the_frames_it_asks_for() {
    let mut app = TestAppContext::single();
    app.update(|cx| super::super::super::anim::set_motion_reduced(cx, false));
    let (root, cx) = window(&mut app, turns(0..40));
    let max = places(&root, cx).1;
    scroll_to(&root, cx, max);
    root.update(cx, |root, cx| root.pick_sent_prompt(5, cx));
    cx.run_until_parked();
    for step in 0..40 {
        cx.executor().advance_clock(Duration::from_millis(25));
        next_frame(cx);
        assert!(in_part(&root, cx), "at step {step}");
        has_its_text(&root, cx, 0, &format!("at step {step}"));
    }
    let (bounds, _) = places(&root, cx);
    let (view, offset) = read(&root, cx, |detail| (detail.scroll.bounds(), detail.scroll.offset().y));
    let there = bounds[5].top() + offset - view.top();
    assert!(there >= px(0.) && there < px(100.), "{there:?}");
}

#[test]
fn the_keys_come_into_the_conversation_and_all_of_its_rows_are_made_at_once() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, turns(0..40));
    wheel(cx, 200.);
    assert!(in_part(&root, cx));
    let message = root.read_with(cx, |root, cx| root.focus(INPUT, cx));
    cx.update(|window, cx| window.focus(&message, cx));
    let in_it = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            let detail = root.read(cx).detail_ref().expect("the session is open");
            detail.stops.focused_stop(window).is_some()
        })
    };
    // Back from the message box, by what is between.
    let mut presses = 0;
    while !in_it(cx) {
        assert!(presses < 20, "the keys do not come to it");
        presses += 1;
        // The tests' window does not hear it from the message box.
        let from_box = cx.update(|window, cx| {
            root.update(cx, |root, cx| {
                let focused = root.focus(INPUT, cx).is_focused(window);
                if focused {
                    root.input_event(INPUT, &InputEvent::Tab { back: true }, window, cx);
                }
                focused
            })
        });
        if !from_box {
            cx.simulate_keystrokes("shift-tab");
        }
        cx.run_until_parked();
    }
    cx.simulate_keystrokes("shift-tab");
    cx.run_until_parked();
    assert!(in_it(cx) && !in_part(&root, cx));
}

#[test]
fn what_is_not_drawn_by_rows_does_not_keep_its_boxes() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, turns(10..50));
    root.update(cx, |root, _| {
        let detail = root.detail_mut().expect("the session is open");
        detail.transcript_mut().start = 20;
        detail.transcript_mut().total = 100;
    });
    settle(&root, cx);
    rest(&root, cx);
    let by_rows = |cx: &mut VisualTestContext| read(&root, cx, |detail| detail.text_picks.row_bars().is_some());
    assert!(by_rows(cx));
    // Waited for, it is shown by its pages.
    root.update(cx, |root, _| {
        (root.detail_mut().expect("the session is open")).set_awaited(super::super::super::Page::Older);
    });
    redraw(&root, cx);
    let pages = root.read_with(cx, |root, _| {
        let Screen::Connected(live) = &root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.pages().is_some()
    });
    assert!(pages);
    assert!(!by_rows(cx));

    // Its boxes start anew: its rows are measured again.
    root.update(cx, |root, _| root.detail_mut().expect("the session is open").set_idle());
    redraw(&root, cx);
    assert!(by_rows(cx) && !in_part(&root, cx));
    rest(&root, cx);
}

#[test]
fn a_bar_held_across_goes_on_once_its_row_is_in_view_again() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, turns(0..40));
    let max = places(&root, cx).1;
    let code = |n: usize| format!("let code_{n} = \"{}\";", "x".repeat(200));
    let place =
        |cx: &mut VisualTestContext, n: usize| read(&root, cx, |detail| detail.text_picks.place_in(&code(n), 0));
    // With all of the rows made, for each bar to be where it was painted last.
    read(&root, cx, |detail| {
        *detail.row_heights.0.borrow_mut() = State::default()
    });
    scroll_to(&root, cx, max * 0.5);
    assert!(!in_part(&root, cx));
    let (n, at) = (0..40)
        .find_map(|n| Some((n, place(cx, n).filter(|at| at.y > px(100.) && at.y < px(650.))?)))
        .expect("a turn's code in view");
    let thumb = painted_ids()
        .iter()
        .filter_map(|id| thumbs_on(id.strip_suffix("-scrollbars")?)?.first().copied())
        .find(|thumb| thumb.size.width > thumb.size.height && thumb.top() > at.y && thumb.top() < at.y + px(50.))
        .expect("the bar of the code");
    cx.executor().advance_clock(SETTLES * 2);
    redraw(&root, cx);
    redraw(&root, cx);
    assert!(in_part(&root, cx));
    assert_eq!(place(cx, n), Some(at));

    let from = thumb.center();
    cx.simulate_mouse_move(from, None, Modifiers::none());
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    for by in [2000., -2000.] {
        wheel(cx, by);
        assert!(in_part(&root, cx));
    }
    assert_eq!(place(cx, n), Some(at));
    let to = from + point(px(60.), px(0.));
    cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
    cx.run_until_parked();
    let dragged = place(cx, n).expect("in view");
    assert!(dragged.x < at.x - px(20.), "{dragged:?}, from {at:?}");
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    wheel(cx, 2000.);
    assert_eq!(place(cx, n), None, "let go of, it is left out");
}

#[test]
fn rows_without_text_are_not_made_out_of_view_for_a_pick_to_end_in() {
    let mut app = TestAppContext::single();
    let entries = (0..100)
        .flat_map(|n| {
            [
                said(format!("u{n}"), "user", "***".into()),
                said(format!("a{n}"), "assistant", "***".into()),
            ]
        })
        .collect();
    let (root, cx) = window(&mut app, entries);
    scroll_to(&root, cx, px(0.));
    assert!(in_part(&root, cx));
    let measured = read(&root, cx, |detail| detail.row_heights.0.borrow().measured.clone());
    let without = (measured.expect("measured").texts.iter())
        .filter(|text| !**text)
        .count();
    assert!(without > 100, "{without} rows have no text");
    MADE.set(0);
    wheel(cx, -100.);
    let made = MADE.get();
    assert!((1..=60).contains(&made), "{made} rows made");
}

#[test]
fn a_paragraph_picked_by_a_triple_click_is_copied_alone() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, turns(0..40));
    let max = places(&root, cx).1;
    scroll_to(&root, cx, max * 0.5);
    assert!(in_part(&root, cx));
    let last = |n: usize| format!("終わり {n}。");
    let place =
        |cx: &mut VisualTestContext, n: usize| read(&root, cx, |detail| detail.text_picks.place_in(&last(n), 0));
    let (n, at) = (0..40)
        .find_map(|n| Some((n, place(cx, n).filter(|at| at.y > px(100.) && at.y < px(650.))?)))
        .expect("the end of a turn in view");
    // What comes after it is out of view, below.
    let (view, offset) = read(&root, cx, |detail| (detail.scroll.bounds(), detail.scroll.offset().y));
    scroll_to(&root, cx, at.y - offset - (view.bottom() - px(12.)));
    assert!(in_part(&root, cx));
    let at = place(cx, n).expect("in view") + point(px(3.), px(0.));
    read(&root, cx, |detail| detail.text_picks.press(at, false, 3));
    redraw(&root, cx);
    assert!(!in_part(&root, cx), "more is picked than is in view");
    let copied = read(&root, cx, |detail| detail.text_picks.text()).expect("a text");
    assert_eq!(copied.trim_end(), last(n));
}

/// A window on a long conversation read at its end, picked from its second message to its last with Shift and a press
/// that is let go of before a frame, with a plugin that adds to what is picked.
#[cfg(feature = "canary")]
fn picked_between_two_frames(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window(app, turns(0..40));
    root.update(cx, |root, _| {
        root.live_mut().expect("connected").machines.plugins = serde_json::from_value(json!([{"id": "p",
            "enabled": true, "daemon": {"m1": {"state": "running", "wasm": true}}, "manifest": {"id": "p", "name": "p",
            "version": "1.0.0", "api": "1.21", "wasm": {"api": "2.0", "daemon": "daemon.wasm",
            "contributes": {"answerSelection": [{"id": "v", "label": "p の画面"}]}}}}]))
        .expect("a plugin");
    });
    let max = places(&root, cx).1;
    let place = |cx: &mut VisualTestContext, text: &str| -> Point<Pixels> {
        read(&root, cx, |detail| detail.text_picks.place_in(text, 0)).unwrap_or_else(|| panic!("{text} is not drawn"))
    };
    scroll_to(&root, cx, px(0.));
    let from = place(cx, "お願い 1");
    cx.simulate_mouse_move(from, None, Modifiers::none());
    cx.simulate_click(from, Modifiers::none());
    scroll_to(&root, cx, max);
    assert!(in_part(&root, cx));
    let to = place(cx, "お願い 39");
    cx.simulate_mouse_move(to, None, Modifiers::none());
    cx.update(|window, cx| {
        let down = gpui::MouseDownEvent {
            position: to,
            modifiers: Modifiers::shift(),
            click_count: 1,
            button: MouseButton::Left,
            ..Default::default()
        };
        let up = gpui::MouseUpEvent {
            position: to,
            modifiers: Modifiers::shift(),
            click_count: 1,
            button: MouseButton::Left,
        };
        window.dispatch_event(gpui::PlatformInput::MouseDown(down), cx);
        window.dispatch_event(gpui::PlatformInput::MouseUp(up), cx);
    });
    (root, cx)
}

#[cfg(feature = "canary")]
#[test]
fn the_plugins_are_offered_all_that_is_picked_between_two_frames() {
    let mut app = TestAppContext::single();
    let (root, cx) = picked_between_two_frames(&mut app);
    for _ in 0..3 {
        next_frame(cx);
    }
    let offered = root
        .update(cx, |root, _| root.offered_for_pick())
        .expect("the plugins' menu");
    for n in 1..39 {
        assert!(
            offered.contains(&format!("終わり {n}。")),
            "turn {n} is not in {offered}"
        );
    }
}

#[cfg(feature = "canary")]
#[test]
fn the_plugins_are_not_offered_another_pick_begun_since() {
    let mut app = TestAppContext::single();
    let (root, cx) = picked_between_two_frames(&mut app);
    let at = read(&root, cx, |detail| detail.text_picks.place_in("お願い 39", 0)).expect("in view");
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(at + point(px(40.), px(0.)), Some(MouseButton::Left), Modifiers::none());
    assert!(read(&root, cx, |detail| detail.text_picks.picked()));
    for _ in 0..3 {
        next_frame(cx);
    }
    assert_eq!(root.update(cx, |root, _| root.offered_for_pick()), None);
}
