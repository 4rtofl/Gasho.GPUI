// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The scrollbars of the conversation's boxes, each where gasho-web's has one: `::-webkit-scrollbar` is of every box
//! that scrolls.

use std::time::Duration;

use gpui::{Bounds, Entity, Modifiers, MouseButton, Pixels, TestAppContext, VisualTestContext, point, px, size};
use serde_json::{Value, json};

use super::super::parts::window_for_test;
use super::super::tests::{bmp, root_for_test};
use super::super::theme::{RADIUS_LG, RADIUS_MD};
use super::super::{Popover, Root, Screen};
use super::*;
use gasho_gpui::media_controller::Outcome;

/// A window 1200px wide and `tall` high on the session s1, managed, with `session`'s fields, its conversation `entries`.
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
        transcript.entries = serde_json::from_value(entries).expect("entries");
        drop(transcript);
        root
    });
    root.update(cx, |root, cx| root.sync_forms(cx));
    cx.simulate_resize(size(px(1200.), px(tall)));
    settle(&root, cx);
    (root, cx)
}

/// Drawn again once what moves has come to rest, and once more after the scrollers find what overflows.
fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..2 {
        cx.executor().advance_clock(Duration::from_secs(1));
        root.update(cx, |root, cx| {
            root.redraw_conversation(cx);
            cx.notify();
        });
        cx.run_until_parked();
    }
}

fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is not drawn"))
}

/// The one thumb of the scroller `id`.
#[track_caller]
fn thumb(id: &str) -> Bounds<Pixels> {
    let thumbs = thumbs_on(id).unwrap_or_else(|| panic!("{id} has no scrollbar"));
    let [thumb] = thumbs[..] else {
        panic!("{id} has one thumb, not {thumbs:?}")
    };
    thumb
}

/// That the scroller `id` has a thumb down its right.
#[track_caller]
fn has_one_down(id: &str) {
    let thumb = thumb(id);
    assert!(
        thumb.size.width == px(6.) && thumb.size.height >= px(MIN_THUMB),
        "{id}: {thumb:?}"
    );
}

/// That the scroller of the Markdown whose id ends with `end` has a thumb along its foot.
#[track_caller]
fn has_one_across(end: &str) {
    let bars = format!("{end}-scrollbars");
    let painted = painted_ids();
    let id = (painted.iter().find(|id| id.ends_with(&bars)))
        .map(|id| id.trim_end_matches("-scrollbars").to_owned())
        .unwrap_or_else(|| panic!("no scrollbar on what ends with {end}: {painted:?}"));
    let thumb = thumb(&id);
    assert!(
        thumb.size.height == px(6.) && thumb.size.width >= px(MIN_THUMB),
        "{id}: {thumb:?}"
    );
}

fn lines(n: usize) -> String {
    (1..=n).map(|i| format!("{i} 行目")).collect::<Vec<_>>().join("\n")
}

fn paragraphs(n: usize) -> String {
    (1..=n)
        .map(|i| format!("{i} つ目の段落。"))
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn said(uuid: &str, role: &str, text: &str) -> Value {
    json!({"uuid": uuid, "role": role, "blocks": [{"type": "text", "text": text}]})
}

// `[scrollbar-gutter:stable_both-edges]`: the pages' column does not move as a page longer than the window is turned to.
#[test]
fn a_page_longer_than_the_window_has_a_thumb_at_its_right_and_lies_where_a_short_one_does() {
    let mut app = TestAppContext::single();
    let entries = json!([
        said("e0", "user", "短く"),
        said("e1", "assistant", "短い答え。"),
        said("e2", "user", "長く"),
        said("e3", "assistant", &paragraphs(80)),
    ]);
    let (root, cx) = window(&mut app, json!({}), entries, 900.);
    root.update(cx, |root, _| {
        let mut transcript = root.detail_mut().expect("the session is open").transcript_mut();
        transcript.turns = serde_json::from_value(json!([
            {"index": 0, "uuid": "e0", "prompt": "短く", "endTs": "2026-12-13T03:10:00Z"},
            {"index": 2, "uuid": "e2", "prompt": "長く", "endTs": "2026-12-13T03:40:00Z"}
        ]))
        .expect("turns");
    });
    settle(&root, cx);
    let page = bounds(cx, "session-page");
    let bar = thumb("session-page");
    assert_eq!((bar.right(), bar.size.width), (page.right(), px(6.)));
    let long = bounds(cx, "page-body");

    root.update(cx, |root, cx| root.go_page(0, cx));
    settle(&root, cx);
    assert_eq!(thumbs_on("session-page"), Some(vec![]), "a short page");
    let short = bounds(cx, "page-body");
    assert_eq!((long.left(), long.size.width), (short.left(), short.size.width));
}

// The box goes on behind the message box (its `footer` sticks in it): its bar is beside that too, for the thumb to be
// taken where the conversation is read at its end.
#[test]
fn the_conversation_shown_whole_is_scrolled_by_its_thumb_beside_the_message_box_and_picks_no_text() {
    let mut app = TestAppContext::single();
    let entries = json!([said("e0", "user", "長く"), said("e1", "assistant", &paragraphs(80))]);
    let (root, cx) = window(&mut app, json!({}), entries, 900.);
    root.update(cx, |root, _| {
        root.detail_mut().expect("the session is open").scroll_to_bottom();
    });
    settle(&root, cx);
    let conversation = bounds(cx, "conversation");
    let bar = thumb("transcript");
    assert_eq!((bar.right(), bar.size.width), (conversation.right(), px(6.)));
    assert!(
        (bar.bottom() - conversation.bottom()).abs() <= px(1.),
        "{bar:?} in {conversation:?}"
    );

    let scrolled = |cx: &mut VisualTestContext| {
        root.read_with(cx, |root, _| {
            root.detail_ref().expect("the session is open").scroll.offset().y
        })
    };
    let end = scrolled(cx);
    let held = point(bar.center().x, bar.bottom() - px(8.));
    cx.simulate_mouse_down(held, MouseButton::Left, Modifiers::none());
    let to = held - point(px(300.), px(100.));
    cx.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
    settle(&root, cx);
    assert!(scrolled(cx) > end, "up");
    assert!((thumb("transcript").bottom() - (bar.bottom() - px(100.))).abs() <= px(1.));
    root.read_with(cx, |root, _| {
        let picks = &root.detail_ref().expect("the session is open").text_picks;
        assert!(!picks.dragging() && picks.text().is_none());
    });
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
}

#[test]
fn what_scrolls_in_the_conversation_has_a_thumb_where_it_overflows() {
    let mut app = TestAppContext::single();
    let wide = "abcdefghij".repeat(60);
    let answer = format!("```sh\n{wide}\n```\n\n| 名前 | 値 |\n| --- | --- |\n| {wide} | 1 |");
    let shell = format!("<bash-stdout>{}</bash-stdout><bash-stderr></bash-stderr>", lines(60));
    let entries = json!([
        said("e0", "user", &shell),
        {"uuid": "e1", "role": "user", "compaction": "summary",
            "blocks": [{"type": "text", "text": paragraphs(60)}]},
        // An agent's own, in a fold of its own and not in the card's activity.
        {"uuid": "e2", "role": "assistant", "isSidechain": true, "blocks": [
            {"type": "tool_use", "id": "t1", "name": "Bash", "input": "{\"command\":\"ls\"}"}
        ]},
        {"uuid": "e3", "role": "user", "isSidechain": true, "blocks": [
            {"type": "tool_result", "toolUseId": "t1", "content": lines(60)}
        ]},
        said("e4", "assistant", &answer),
    ]);
    let (root, cx) = window(&mut app, json!({}), entries, 900.);
    root.update(cx, |root, _| {
        let toggled = root.detail_mut().expect("the session is open").toggled.make_mut();
        toggled.extend(["compaction-1", "2-0"].map(str::to_owned));
    });
    settle(&root, cx);
    has_one_down("shell-output-0");
    has_one_down("compaction-1-body");
    assert_eq!(thumbs_on("fold-body-2-0-0"), Some(vec![]), "the input, a line");
    has_one_down("fold-body-2-0-1");
    has_one_across("-code");
    has_one_across("-table");
}

#[test]
fn the_lists_of_what_was_sent_have_a_thumb_where_they_overflow() {
    let mut app = TestAppContext::single();
    let sent: Vec<Value> = (0..40)
        .map(|i| said(&format!("e{i}"), "user", &format!("{i} 番目の指示")))
        .collect();
    let (root, cx) = window(&mut app, json!({}), json!(sent), 900.);
    root.update(cx, |root, _| {
        root.detail_mut().expect("the session is open").scroll_to_bottom();
    });
    settle(&root, cx);
    root.update(cx, |root, _| root.popover = Some(Popover::SentPrompts));
    settle(&root, cx);
    has_one_down("sent-prompts-menu");

    root.update(cx, |root, _| {
        root.popover = None;
        let turns: Vec<Value> = (0..40)
            .map(|i| json!({"index": i, "uuid": format!("e{i}"), "prompt": format!("{i} 番目の指示")}))
            .collect();
        let detail = root.detail_mut().expect("the session is open");
        detail.transcript_mut().turns = Some(serde_json::from_value(json!(turns)).expect("turns"));
        detail.paging.list_open = true;
    });
    settle(&root, cx);
    has_one_down("turn-list");
}

#[test]
fn an_image_over_the_window_has_thumbs_where_it_does_not_fit() {
    const SENT: &str = "/repo/a.bmp";
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}), json!([]), 900.);
    let image = cx.update(|_, cx| {
        gpui::Image::from_bytes(gpui::ImageFormat::Bmp, bmp(2000, 1500))
            .to_image_data(cx.svg_renderer())
            .expect("a picture")
    });
    root.update(cx, |root, cx| {
        let media = &mut root.detail_mut().expect("the session is open").media;
        media.put(SENT, Outcome::Loaded(image));
        root.open_viewer(vec![SENT.into()], 0, cx);
        root.toggle_viewer_size(cx);
    });
    // Its stage is measured before the image is laid out in it.
    settle(&root, cx);
    settle(&root, cx);
    let thumbs = thumbs_on("viewer-stage").expect("at its own size");
    assert_eq!(thumbs.len(), 2, "down and across: {thumbs:?}");

    // `h-[70vh]` for the image: with the lines over and under it, past a low window's foot.
    root.update(cx, |root, cx| {
        root.close_viewer(cx);
        root.open_attached_image(SENT.into(), "a.bmp".into(), cx);
    });
    cx.simulate_resize(size(px(1200.), px(200.)));
    settle(&root, cx);
    has_one_down("attached-viewer-body");
}

#[test]
fn the_cards_of_what_claude_asks_have_a_thumb_where_they_overflow() {
    let asked = |requests: Value| json!({"status": "waiting", "permissionRequests": requests});
    let questions: Vec<Value> = (0..20)
        .map(|i| json!({"question": format!("{i} つ目の問い"), "options": [{"label": "A"}, {"label": "B"}]}))
        .collect();

    // Bash, with its input opened; and more cards than the window is high.
    let mut app = TestAppContext::single();
    let bash = |i: usize| json!({"id": format!("p{i}"), "toolName": "Bash", "input": lines(60)});
    let requests: Vec<Value> = (0..12).map(bash).collect();
    let (root, cx) = window(&mut app, asked(json!(requests)), json!([]), 900.);
    has_one_down("permissions");
    root.update(cx, |root, _| {
        let toggled = root.detail_mut().expect("the session is open").toggled.make_mut();
        toggled.insert("perm-input-p0".to_owned());
    });
    settle(&root, cx);
    has_one_down("perm-input-body-0");

    // To answer in the terminal.
    let mut app = TestAppContext::single();
    let request = json!({
        "id": "p1", "toolName": "AskUserQuestion", "input": "{}", "unanswerable": "expired", "questions": questions
    });
    window(&mut app, asked(json!([request])), json!([]), 900.);
    has_one_down("terminal-questions-0");

    // Questions, and the preview of a choice.
    let mut app = TestAppContext::single();
    let mut questions = questions;
    questions[0]["options"][0]["preview"] = json!(lines(60));
    let request = json!({"id": "p1", "toolName": "AskUserQuestion", "input": "{}", "questions": questions});
    let (root, cx) = window(&mut app, asked(json!([request])), json!([]), 900.);
    has_one_down("questions-0");
    let choice = bounds(cx, "option-0-0").center();
    cx.simulate_click(choice, Modifiers::none());
    settle(&root, cx);
    has_one_down("preview-0-0");

    // A plan.
    let mut app = TestAppContext::single();
    let request = json!({"id": "p1", "toolName": "ExitPlanMode", "input": "{}", "plan": paragraphs(60)});
    window(&mut app, asked(json!([request])), json!([]), 900.);
    has_one_down("plan-0");
}

#[test]
fn the_list_of_the_work_in_the_background_has_a_thumb_where_it_overflows() {
    let mut app = TestAppContext::single();
    let tasks: Vec<Value> = (0..8)
        .map(|i| json!({"id": format!("b{i}"), "kind": "shell", "title": format!("npm test {i}")}))
        .collect();
    let (root, cx) = window(&mut app, json!({ "background": tasks }), json!([]), 900.);
    root.update(cx, |root, _| {
        root.detail_mut().expect("the session is open").background_open = true;
    });
    settle(&root, cx);
    has_one_down("background-tasks");
}

// 4rtofl/Gasho.Epic#1907.
#[test]
fn the_thumbs_of_a_plan_and_of_a_summary_stay_inside_the_round_corners_of_their_boxes() {
    let inside = |cx: &mut VisualTestContext, id: &str, selector: &'static str, radius: f32| {
        let panel = bounds(cx, selector);
        let out = out_at_ends(cx, id, panel, radius);
        assert!(out.iter().all(|out| *out < 0.01), "{id}: {out:?}px out of {panel:?}");
    };

    let mut app = TestAppContext::single();
    let request = json!({"id": "p1", "toolName": "ExitPlanMode", "input": "{}", "plan": paragraphs(60)});
    let asked = json!({"status": "waiting", "permissionRequests": [request]});
    let (_, cx) = window(&mut app, asked, json!([]), 900.);
    inside(cx, "plan-0", "plan-0", RADIUS_LG);

    let mut app = TestAppContext::single();
    let summary = json!([{"uuid": "s", "role": "user", "compaction": "summary",
        "blocks": [{"type": "text", "text": paragraphs(60)}]}]);
    let (root, cx) = window(&mut app, json!({}), summary, 900.);
    let line = bounds(cx, "compaction").center();
    cx.simulate_click(line, Modifiers::none());
    settle(&root, cx);
    let painted = painted_ids();
    let id = (painted.iter())
        .find_map(|id| {
            id.strip_suffix("-body-scrollbars")
                .filter(|id| id.starts_with("compaction"))
        })
        .unwrap_or_else(|| panic!("no scrollbar on the summary: {painted:?}"));
    inside(cx, &format!("{id}-body"), "compaction-summary", RADIUS_MD);
}
