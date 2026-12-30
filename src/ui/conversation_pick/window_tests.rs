// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The texts around the replies that gasho-web lets be picked, as the rest of its page: what the tools, the shell and
//! the files say, the pages' headings, the cards over the message box, and the figures.

use std::time::Duration;

use gpui::{ClipboardItem, Entity, Modifiers, Pixels, Point, TestAppContext, VisualTestContext, point, px, size};
use serde_json::{Value, json};

use super::super::Screen;
use super::super::parts::window_for_test;
use super::super::tests::root_for_test;
use super::*;

/// A window 1400px wide and `tall` high on the session s1, managed, with `session`'s fields, its conversation
/// `entries`.
fn window(
    app: &mut TestAppContext,
    session: Value,
    entries: Value,
    tall: f32,
) -> (Entity<Root>, &mut VisualTestContext) {
    let mut fields = json!({"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"});
    let session = session.as_object().expect("an object").clone();
    fields.as_object_mut().expect("an object").extend(session);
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
        transcript.loaded = true;
        transcript.entries = serde_json::from_value(entries).expect("entries");
        drop(transcript);
        root
    });
    root.update(cx, |root, cx| root.sync_forms(cx));
    cx.simulate_resize(size(px(1400.), px(tall)));
    settle(&root, cx);
    (root, cx)
}

/// Drawn again once what moves has come to rest.
fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..2 {
        cx.executor().advance_clock(Duration::from_secs(1));
        redraw(root, cx);
    }
}

fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        root.redraw_conversation(cx);
        cx.notify();
    });
    cx.run_until_parked();
}

/// What is picked of the conversation, and of the cards over the message box.
fn picks(root: &Entity<Root>, cx: &mut VisualTestContext) -> (TextPicks, TextPicks) {
    root.read_with(cx, |root, _| {
        let detail = root.detail_ref().expect("the session is open");
        (detail.text_picks.clone(), detail.card_picks.clone())
    })
}

fn open(root: &Entity<Root>, cx: &mut VisualTestContext, folds: &[&str]) {
    root.update(cx, |root, _| {
        let toggled = root.detail_mut().expect("the session is open").toggled.make_mut();
        toggled.extend(folds.iter().map(|&fold| fold.to_owned()));
    });
    settle(root, cx);
}

fn said(uuid: &str, role: &str, text: &str) -> Value {
    json!({"uuid": uuid, "role": role, "blocks": [{"type": "text", "text": text}]})
}

fn lines(n: usize) -> String {
    (1..=n).map(|i| format!("{i} 行目")).collect::<Vec<_>>().join("\n")
}

#[track_caller]
fn place(picks: &TextPicks, text: &str, at: usize) -> Point<Pixels> {
    picks
        .place_in(text, at)
        .unwrap_or_else(|| panic!("no piece {text:?} in {:?}", picks.pieces()))
}

/// Presses at `from` and drags to `to`, the button held.
fn drag(cx: &mut VisualTestContext, from: Point<Pixels>, to: Point<Pixels>) {
    // Over the text first, which may show what it shows under the pointer.
    cx.simulate_mouse_move(from, None, Modifiers::none());
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
}

/// What Ctrl+C copies.
fn copy(cx: &mut VisualTestContext) -> String {
    cx.write_to_clipboard(ClipboardItem::new_string(String::new()));
    cx.simulate_keystrokes("ctrl-c");
    let copied = cx.read_from_clipboard().and_then(|item| item.text());
    copied.expect("a text")
}

/// What Ctrl+C copies once the mouse went from the start of the piece `first` to the end of the piece `last`.
#[track_caller]
fn copied(cx: &mut VisualTestContext, picks: &TextPicks, first: &str, last: &str) -> String {
    let (from, to) = (place(picks, first, 0), place(picks, last, last.len()));
    drag(cx, from, to);
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    copy(cx)
}

#[test]
fn what_a_tool_and_the_shell_printed_a_summary_and_a_system_line_are_picked_and_copied() {
    let mut app = TestAppContext::single();
    let entries = json!([
        said("e0", "user", "<bash-input>git status</bash-input>"),
        said("e1", "user", "<bash-stdout>変更なし</bash-stdout><bash-stderr>警告あり</bash-stderr>"),
        {"uuid": "e2", "role": "user", "compaction": "summary",
            "blocks": [{"type": "text", "text": "要約した**本文**。"}]},
        said("e3", "system", "システムの知らせ"),
        // An agent's own, in a fold of its own and not in the card's activity.
        {"uuid": "e4", "role": "assistant", "isSidechain": true, "blocks": [
            {"type": "tool_use", "id": "t1", "name": "Bash", "input": "{\"command\":\"ls\"}"}
        ]},
        {"uuid": "e5", "role": "user", "isSidechain": true, "blocks": [
            {"type": "tool_result", "toolUseId": "t1", "content": "a.txt\nb.txt"}
        ]},
    ]);
    let (root, cx) = window(&mut app, json!({}), entries, 1600.);
    open(&root, cx, &["compaction-2", "4-0"]);
    let (picks, _) = picks(&root, cx);
    for text in [
        "git status",
        "変更なし",
        "警告あり",
        "要約した本文。",
        "システムの知らせ",
        "a.txt\nb.txt",
    ] {
        assert_eq!(copied(cx, &picks, text, text), text);
    }
    assert_eq!(copied(cx, &picks, "変更なし", "警告あり"), "変更なし\n警告あり");
}

#[test]
fn what_claude_said_on_the_way_and_a_result_in_its_activity_are_picked_and_copied() {
    let mut app = TestAppContext::single();
    let entries = json!([
        said("e0", "user", "直して"),
        {"uuid": "e1", "role": "assistant", "blocks": [
            {"type": "text", "text": "**先に**調べます。"},
            {"type": "tool_use", "id": "t1", "name": "Bash", "input": "{\"command\":\"ls\"}"}
        ]},
        {"uuid": "e2", "role": "user", "blocks": [
            {"type": "tool_result", "toolUseId": "t1", "content": "a.txt"}
        ]},
    ]);
    let (root, cx) = window(&mut app, json!({"status": "busy"}), entries, 1600.);
    root.update(cx, |root, cx| {
        root.toggle_step("0", "1-0", cx);
        root.toggle_step("0", "1-1", cx);
    });
    settle(&root, cx);
    let (picks, _) = picks(&root, cx);
    // As written: the step says it in the monospace font, and not as Markdown.
    for text in ["**先に**調べます。", "a.txt"] {
        assert_eq!(copied(cx, &picks, text, text), text);
    }
}

#[test]
fn a_page_s_heading_what_was_answered_and_a_sent_file_s_caption_are_picked_and_copied() {
    let mut app = TestAppContext::single();
    let entries = json!([
        said("e0", "user", "直して"),
        {"uuid": "e1", "role": "assistant", "blocks": [
            {"type": "tool_use", "id": "f1", "name": "SendUserFile", "input": "{}",
                "sent": {"files": [{"path": "/repo/a.txt", "kind": "file"}], "caption": "直した所の説明"}}
        ]},
        {"uuid": "e2", "role": "user", "blocks": [{"type": "tool_result", "toolUseId": "f1", "content": "ok"}]},
        said("e3", "assistant", "直しました。"),
    ]);
    let (root, cx) = window(&mut app, json!({}), entries, 1600.);
    root.update(cx, |root, _| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.operations = serde_json::from_value(json!([
            {"machine": "m1", "sessionId": "s1", "event": "Gasho:permission.answer", "at": 1_797_131_100_000.0_f64,
                "summary": "[allow] Bash ls"}
        ]))
        .expect("what was done from Gasho");
        let mut transcript = live.detail.as_mut().expect("the session is open").transcript_mut();
        transcript.turns = serde_json::from_value(json!([{
            "index": 0, "uuid": "e0", "prompt": "直して", "ts": "2026-12-13T03:00:00Z",
            "endTs": "2026-12-13T03:40:00Z", "title": {"text": "見出しにした題", "state": "done", "by": "haiku"}
        }]))
        .expect("turns");
    });
    settle(&root, cx);
    let (picks, _) = picks(&root, cx);
    let answered = (picks.pieces().into_iter())
        .find(|text| text.ends_with("Bash ls を許可"))
        .expect("what was answered");
    for text in ["見出しにした題", answered.as_str(), "直した所の説明"] {
        assert_eq!(copied(cx, &picks, text, text), text);
    }
}

#[test]
fn the_text_of_what_claude_asks_is_picked_and_copied() {
    let asked = |request: Value| json!({"status": "waiting", "permissionRequests": [request]});

    let mut app = TestAppContext::single();
    let bash = json!({"id": "p1", "toolName": "Bash", "input": "npm test\n--watch"});
    let (root, cx) = window(&mut app, asked(bash), json!([]), 900.);
    open(&root, cx, &["perm-input-p1"]);
    let (_, picks_of_card) = picks(&root, cx);
    let input = "npm test\n--watch";
    assert_eq!(copied(cx, &picks_of_card, input, input), input);

    let mut app = TestAppContext::single();
    let plan = json!({"id": "p1", "toolName": "ExitPlanMode", "input": "{}", "plan": "# 計画\n\n先に試験を書く。"});
    let (root, cx) = window(&mut app, asked(plan), json!([]), 900.);
    let (_, picks_of_card) = picks(&root, cx);
    assert_eq!(
        copied(cx, &picks_of_card, "計画", "先に試験を書く。"),
        "計画\n先に試験を書く。"
    );

    let mut app = TestAppContext::single();
    let options = json!([{"label": "A", "preview": "│ 案 │"}, {"label": "B"}]);
    let questions = json!([{"question": "どちらにしますか", "options": options}]);
    let request = json!({"id": "p1", "toolName": "AskUserQuestion", "input": "{}", "questions": questions});
    let (root, cx) = window(&mut app, asked(request.clone()), json!([]), 900.);
    let option = cx.debug_bounds("option-0-0").expect("the first option").center();
    cx.simulate_click(option, Modifiers::none());
    settle(&root, cx);
    let (_, picks_of_card) = picks(&root, cx);
    for text in ["どちらにしますか", "│ 案 │"] {
        assert_eq!(copied(cx, &picks_of_card, text, text), text);
    }

    // To answer in the terminal.
    let mut app = TestAppContext::single();
    let mut request = request;
    request["unanswerable"] = json!("expired");
    let (root, cx) = window(&mut app, asked(request), json!([]), 900.);
    let (_, picks_of_card) = picks(&root, cx);
    assert_eq!(
        copied(cx, &picks_of_card, "どちらにしますか", "どちらにしますか"),
        "どちらにしますか"
    );
}

#[test]
fn a_pick_in_a_card_does_not_go_on_into_the_conversation_nor_one_there_into_the_card() {
    let mut app = TestAppContext::single();
    let session = json!({"status": "waiting", "permissionRequests": [
        {"id": "p1", "toolName": "Bash", "input": "npm test"}
    ]});
    let (root, cx) = window(&mut app, session, json!([said("e0", "user", "会話の文。")]), 900.);
    open(&root, cx, &["perm-input-p1"]);
    let (conversation, card) = picks(&root, cx);
    // The message is over the card, further right than the input's end.
    let input = place(&card, "npm test", 0);
    let message = place(&conversation, "会話の文。", "会話".len());

    drag(cx, input, message);
    cx.simulate_mouse_up(message, MouseButton::Left, Modifiers::none());
    assert_eq!(conversation.text(), None);
    assert_eq!(card.text().as_deref(), Some("npm test"));
    assert_eq!(copy(cx), "npm test");

    drag(cx, message, input);
    cx.simulate_mouse_up(input, MouseButton::Left, Modifiers::none());
    assert_eq!(card.text(), None, "let go of by the press out of it");
    assert_eq!(conversation.text().as_deref(), Some("会話"));
    assert_eq!(copy(cx), "会話");

    // Nor does one from the message box, which is over the conversation too.
    let field = cx.debug_bounds("message-box").expect("the message box").center();
    drag(cx, field, message);
    cx.simulate_mouse_up(message, MouseButton::Left, Modifiers::none());
    assert_eq!(conversation.text(), None);
}

#[test]
fn a_drag_past_the_foot_of_a_box_that_scrolls_scrolls_it_and_not_what_it_is_in() {
    let long = lines(60);
    let shell = format!("<bash-stdout>{long}</bash-stdout><bash-stderr></bash-stderr>");
    let session = json!({"status": "waiting", "permissionRequests": [
        {"id": "p1", "toolName": "Bash", "input": long}
    ]});
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, session, json!([said("e0", "user", &shell)]), 1600.);
    open(&root, cx, &["perm-input-p1"]);
    let (conversation, card) = picks(&root, cx);
    for (picks, id) in [(conversation, "shell-output-0"), (card, "perm-input-p1")] {
        let scroll = picks.scroll_of(id);
        let bounds = scroll.bounds();
        let from = place(&picks, &long, 0);
        assert!(bounds.contains(&from), "{id}: {from:?} in {bounds:?}");

        // The press alone, however near the edge, scrolls nothing.
        let edge = point(from.x, bounds.bottom() - px(4.));
        cx.simulate_mouse_move(edge, None, Modifiers::none());
        cx.simulate_mouse_down(edge, MouseButton::Left, Modifiers::none());
        redraw(&root, cx);
        cx.simulate_mouse_up(edge, MouseButton::Left, Modifiers::none());
        assert_eq!(scroll.offset().y, px(0.), "{id}");

        drag(cx, from, point(from.x, bounds.bottom() + px(30.)));
        redraw(&root, cx);
        let scrolled = scroll.offset().y;
        assert!(scrolled < px(0.), "{id} is scrolled down");
        assert_eq!(scroll.bounds(), bounds, "{id} stays where it is");
        let picked = picks.text().expect("a pick").len();
        redraw(&root, cx);
        assert!(scroll.offset().y < scrolled, "{id} goes on at each frame");
        assert!(picks.text().expect("a pick").len() > picked, "{id}: the pick goes on");

        cx.simulate_mouse_up(from, MouseButton::Left, Modifiers::none());
        let scrolled = scroll.offset().y;
        redraw(&root, cx);
        assert_eq!(scroll.offset().y, scrolled, "{id}: until the button is let go");
    }
}

#[test]
fn the_text_around_a_figure_and_its_table_is_picked_and_copied() {
    let block = r#"{"component": "bar-chart", "title": "週の件数", "caption": "補足の文", "source": "集計",
        "series": [{"key": "a", "label": "A"}], "data": [{"label": "月", "a": 1}, {"label": "火", "a": 2}]}"#;
    let mut app = TestAppContext::single();
    let reply = said("e0", "assistant", &format!("```gasho-ui\n{block}\n```"));
    let (root, cx) = window(&mut app, json!({}), json!([reply]), 1600.);
    let (picks_of_reply, _) = picks(&root, cx);
    assert_eq!(
        copied(cx, &picks_of_reply, "週の件数", "補足の文"),
        "週の件数\n\n補足の文"
    );
    assert_eq!(copied(cx, &picks_of_reply, "出どころ：", "集計"), "出どころ：集計");

    // Its button is pressed as before.
    let show = cx.debug_bounds("figure-show-table").expect("「表で見る」").center();
    cx.simulate_click(show, Modifiers::none());
    settle(&root, cx);
    assert_eq!(copied(cx, &picks_of_reply, "月", "2"), "月\t1\n火\t2");
}

#[test]
fn why_a_figure_cannot_be_drawn_is_picked_and_copied() {
    let block = r#"{"component": "bar-chart", "title": "週", "data": [{"label": "月", "a": "x"}]}"#;
    let mut app = TestAppContext::single();
    let reply = said("e0", "assistant", &format!("```gasho-ui\n{block}\n```"));
    let (root, cx) = window(&mut app, json!({}), json!([reply]), 1600.);
    let (picks, _) = picks(&root, cx);
    let pieces = picks.pieces();
    let heading = "図を描けませんでした（bar-chart）";
    let at = pieces
        .iter()
        .position(|piece| piece.as_str() == heading)
        .expect("the heading");
    for text in &pieces[at..at + 3] {
        assert_eq!(copied(cx, &picks, text, text), text.as_str());
    }
}

// In Gasho Canary (`reply-data-table`): the cells are egpui's DataTable's, which sorts by its headings and lights the
// row under the pointer.
#[cfg(feature = "canary")]
#[test]
fn a_data_table_s_cells_are_picked_and_it_is_sorted_and_its_rows_lit_as_before() {
    let block = r#"{"component": "data-table", "title": "見本", "columns": [
        {"key": "a", "label": "名前", "type": "text"}, {"key": "n", "label": "数", "type": "number"}],
        "rows": [{"a": "い", "n": 31}, {"a": "ろ", "n": 11}, {"a": "は", "n": 21}]}"#;
    let mut app = TestAppContext::single();
    let reply = said("e0", "assistant", &format!("```gasho-ui\n{block}\n```"));
    let (root, cx) = window(&mut app, json!({}), json!([reply]), 1600.);
    let (picks, _) = picks(&root, cx);
    assert_eq!(copied(cx, &picks, "い", "は"), "い\t31\nろ\t11\nは");

    // The grounds drawn at the middle of the second row.
    let grounds = |cx: &mut VisualTestContext| {
        let row = cx.debug_bounds("data-table-row-n1").expect("the second row");
        cx.update(|window, _| {
            let middle = row.center().scale(window.scale_factor());
            let quads = window.painted_quads().into_iter();
            (quads.filter(|quad| quad.bounds.contains(&middle)))
                .map(|quad| quad.background)
                .collect::<Vec<_>>()
        })
    };
    let away = point(px(1.), px(1.));
    cx.simulate_mouse_move(away, None, Modifiers::none());
    settle(&root, cx);
    let unlit = grounds(cx);
    let over = place(&picks, "ろ", 0) + point(px(2.), px(0.));
    cx.simulate_mouse_move(over, None, Modifiers::none());
    settle(&root, cx);
    assert_ne!(grounds(cx), unlit, "lit with the pointer over its text");
    cx.simulate_mouse_move(away, None, Modifiers::none());
    settle(&root, cx);

    // The heading of the numbers, over them (`h-11`).
    let first = cx.debug_bounds("data-table-row-n0").expect("the first row");
    let number = place(&picks, "31", 0);
    cx.simulate_click(point(number.x, first.top() - px(22.)), Modifiers::none());
    settle(&root, cx);
    // Told by the order they are drawn in: the rows glide to their places by the real clock, which the test's does not
    // move.
    let mut drawn = picks.pieces();
    drawn.retain(|text| ["31", "11", "21"].contains(&text.as_ref()));
    assert_eq!(drawn, ["11", "21", "31"], "sorted by the numbers");
}

// In Gasho Canary (`reply-data-table`): the pill of a delta is egpui's, what it says a cell's text.
#[cfg(feature = "canary")]
#[test]
fn what_a_data_table_s_delta_says_is_picked_with_its_row() {
    let block = r#"{"component": "data-table", "title": "見本", "columns": [
        {"key": "a", "label": "名前", "type": "text"}, {"key": "d", "label": "増減", "type": "delta"}],
        "rows": [{"a": "い", "d": 12.4}, {"a": "ろ", "d": -3.1}, {"a": "は", "d": 16777217.3}]}"#;
    let mut app = TestAppContext::single();
    let reply = said("e0", "assistant", &format!("```gasho-ui\n{block}\n```"));
    let (root, cx) = window(&mut app, json!({}), json!([reply]), 1600.);
    let (picks, _) = picks(&root, cx);
    // The arrow tells which way it went, and is no text. The last is 16777218 as an `f32`.
    assert_eq!(
        copied(cx, &picks, "い", "16777217.3%"),
        "い\t12.4%\nろ\t3.1%\nは\t16777217.3%"
    );
}

#[test]
fn a_link_in_a_plan_is_opened_by_a_click_and_a_button_pressed_twice_picks_nothing() {
    let mut app = TestAppContext::single();
    let session = json!({"status": "waiting", "permissionRequests": [
        {"id": "p1", "toolName": "ExitPlanMode", "input": "{}", "plan": "run tests first\n\n[手順の頁](https://a.example/steps)"}
    ]});
    let (root, cx) = window(&mut app, session, json!([]), 900.);
    let (_, card) = picks(&root, cx);
    let link = place(&card, "手順の頁", "手順".len());
    cx.simulate_click(link, Modifiers::none());
    assert_eq!(cx.opened_url().as_deref(), Some("https://a.example/steps"));
    assert_eq!(card.text(), None);

    let double = |cx: &mut VisualTestContext, at: Point<Pixels>| {
        for click_count in [1, 2] {
            cx.simulate_event(MouseDownEvent {
                button: MouseButton::Left,
                position: at,
                modifiers: Modifiers::none(),
                click_count,
                first_mouse: false,
            });
        }
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    };
    double(cx, place(&card, "run tests first", "run te".len()));
    assert_eq!(card.text().as_deref(), Some("tests"), "a word of the text");
    let plan = cx.debug_bounds("plan-0").expect("the plan");
    // Between the plan and the card's edge, where its buttons are.
    double(cx, point(plan.center().x, plan.bottom() + px(4.)));
    assert_eq!(card.text(), None);
}

// 4rtofl/Gasho.Epic#1310: a reply starts from the side its first letter is read from, and code from the left.
#[test]
fn replies_are_drawn_and_picked_from_the_side_they_are_read_from() {
    gasho_gpui::i18n::use_language_on_this_thread(&gasho_gpui::i18n::ARABIC);
    let (arabic, english, code) = ("مرحبا بالعالم", "Hello world", "let a = b;");
    let mut app = TestAppContext::single();
    let entries = json!([
        said("u", "user", "?"),
        said(
            "a",
            "assistant",
            &format!("{arabic}\n\n{english}\n\n```rust\n{code}\n```")
        ),
    ]);
    let (root, cx) = window(&mut app, json!({}), entries, 900.);
    let (picks, _) = picks(&root, cx);
    let conversation = cx.debug_bounds("conversation").expect("drawn");
    let [arabic_at, english_at, code_at] = [arabic, english, code].map(|text| place(&picks, text, 0).x);
    assert!(
        english_at < conversation.center().x,
        "{english_at:?} in {conversation:?}"
    );
    assert!(code_at < conversation.center().x, "{code_at:?} in {conversation:?}");
    assert!(arabic_at > conversation.center().x, "{arabic_at:?} in {conversation:?}");
    assert!(place(&picks, english, 5).x > english_at);
    assert!(place(&picks, code, 5).x > code_at);
    assert_eq!(copied(cx, &picks, english, english), english);
    assert_eq!(copied(cx, &picks, code, code), code);
    // With the code's language and the button that copies it.
    assert_eq!(
        copied(cx, &picks, arabic, code),
        format!("{arabic}\n\n{english}\n\nrust\n\nنسخ\n{code}")
    );
}
