// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// The comments on the page's elements, the camera and the Console, as gasho-hub hears them and tells of them. The
// numbers are those of 4rtofl/Gasho.GPUI#817's completion conditions.

use gasho_gpui::browser::console::{Entry, Level};
use gpui::{
    Entity, EntityInputHandler, Hsla, Modifiers, MouseButton, Rgba, TestAppContext, VisualTestContext, point, px, size,
};
use serde_json::{Value, json};

use super::super::anim::set_motion_reduced;
use super::super::parts::{PaintedBox, drawn, painted_boxes, run_until};
use super::super::registered_again::tests::registered_again;
use super::super::tab_stops::session_tests::hub;
use super::super::theme::{
    self, BACKGROUND, DESTRUCTIVE, FOREGROUND, NEUTRAL_100, SURFACE, SURFACE_HOVER, alpha, border,
    builtin::BuiltinTheme,
};
use super::super::touch::set_for_test;
use super::super::{Pending, PendingState, Screen, SidePanel, now_ms, trial, ws};
use super::tests::{bounds, browser, click, frame, on_page, open, redraw, state, tell, window};
use super::*;

const PAGE: &str = "http://localhost:3000/list?key=secret#top";

/// A page of t1 whose browser is open, drawn once; what was asked to open it.
fn page_open(root: &Entity<Root>, cx: &mut VisualTestContext, hub: &impl Fn() -> Value) -> Value {
    let asked = open(root, cx, hub);
    tell(root, cx, on_page());
    tell(root, cx, frame(1, &asked));
    asked
}

/// A frame with the rectangles `marks` ([id, x, y], or [id] for one that is not in the page).
fn marked(seq: u64, asked: &Value, marks: &[(&str, Option<(f32, f32)>)]) -> Value {
    let mut frame = frame(seq, asked);
    let marks: Vec<Value> = marks
        .iter()
        .map(|(id, at)| match at {
            Some((x, y)) => json!({"id": id, "rect": {"x": x, "y": y, "width": 80, "height": 30}}),
            None => json!({"id": id}),
        })
        .collect();
    frame["marks"] = marks.into();
    frame
}

/// The answer to `asked`: the button `name` at `x`, `y` of the page.
fn found(asked: &Value, name: &str, (x, y): (f32, f32)) -> Value {
    assert_eq!(asked["type"], "browser.element.get", "{asked}");
    json!({"type": "browser.element", "view": "v1", "requestId": asked["requestId"], "tab": asked["tab"],
        "element": {"label": "button.btn", "role": "button", "name": name, "selector": [format!("#{name}")],
            "url": PAGE, "rect": {"x": x, "y": y, "width": 80, "height": 30}}})
}

/// Presses the page at `x`, `y` of it.
fn press(root: &Entity<Root>, cx: &mut VisualTestContext, (x, y): (f32, f32)) {
    let at = bounds(cx, "browser-body").origin + point(px(x), px(y));
    cx.simulate_click(at, Modifiers::default());
    redraw(root, cx);
}

/// Picks the element at `x`, `y` of the page, which is `name`, for a comment. `hub` tells of the elements asked for.
fn pick(root: &Entity<Root>, cx: &mut VisualTestContext, hub: &impl Fn() -> Value, name: &str, at: (f32, f32)) {
    if !picking(root, cx) {
        click(root, cx, "browser-comment");
    }
    press(root, cx, (at.0 + 5., at.1 + 5.));
    let asked = loop {
        let told = hub();
        if told["type"] == "browser.element.get" {
            break told;
        }
    };
    tell(root, cx, found(&asked, name, at));
    bounds(cx, "browser-bubble");
}

/// Writes `text` in the bubble and adds it.
fn write(root: &Entity<Root>, cx: &mut VisualTestContext, text: &str) {
    cx.simulate_input(text);
    cx.simulate_keystrokes("enter");
    redraw(root, cx);
}

fn picking(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    browser(root, cx).read_with(cx, |browser, _| browser.picking())
}

/// How many comments of the stack are not sent.
fn kept(root: &Entity<Root>, cx: &mut VisualTestContext) -> usize {
    browser(root, cx).read_with(cx, |browser, _| browser.comments_kept())
}

/// How many messages wait for what came of them.
fn on_their_way(root: &Entity<Root>, cx: &mut VisualTestContext) -> usize {
    root.read_with(cx, |root, cx| root.composer.read(cx).sending_inputs.len())
}

/// The texts of the comments in the stack of the session shown.
fn stack(root: &Entity<Root>, cx: &mut VisualTestContext) -> Vec<String> {
    browser(root, cx).read_with(cx, |browser, _| {
        (browser.comments_shown())
            .iter()
            .map(|comment| comment.text.clone())
            .collect()
    })
}

/// What was typed into the bubble.
fn written(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
    browser(root, cx).read_with(cx, |browser, cx| browser.comments.field.read(cx).text().to_owned())
}

fn post_all(root: &Entity<Root>, cx: &mut VisualTestContext) {
    click(root, cx, "browser-comment-more");
    click(root, cx, "browser-comment-post-all");
}

/// `result` as the answer to the message `asked`.
fn answered(asked: &Value, result: Value) -> Value {
    json!({"type": "command.result", "requestId": asked["requestId"], "machine": "m1", "result": result})
}

fn answer(root: &Entity<Root>, cx: &mut VisualTestContext, asked: &Value, ok: bool) {
    let result = if ok {
        json!({"ok": true})
    } else {
        json!({"ok": false, "error": "セッションが応答しません。"})
    };
    tell(root, cx, answered(asked, result));
}

// 1: what is under the mouse has an edge; pressed, it has a bubble; and the page hears of none of it.
#[test]
fn an_element_picked_has_a_bubble_and_the_page_hears_nothing_of_the_picking() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(
        &root,
        cx,
        &[
            "browser.open",
            "browser.input",
            "browser.element.get",
            "browser.marks.set",
        ],
    );
    let asked = page_open(&root, cx, &hub);
    click(&root, cx, "browser-comment");
    let body = bounds(cx, "browser-body");
    let at = |x: f32, y: f32| body.origin + point(px(x), px(y));
    cx.simulate_mouse_move(at(120., 80.), None, Modifiers::default());
    let first = hub();
    assert!(
        (first["x"].as_f64().unwrap() - 120.).abs() < 0.6 && (first["y"].as_f64().unwrap() - 80.).abs() < 0.6,
        "{first}"
    );
    // One is waited for at a time: of the moves meanwhile only the last is asked for.
    cx.simulate_mouse_move(at(130., 80.), None, Modifiers::default());
    cx.simulate_mouse_move(at(140., 80.), None, Modifiers::default());
    tell(&root, cx, found(&first, "a", (100., 70.)));
    let edge = bounds(cx, "browser-picked");
    assert!((edge.left() - at(100., 70.).x).abs() < px(1.) && (edge.size.width - px(80.)).abs() < px(1.));
    let second = hub();
    assert!((second["x"].as_f64().unwrap() - 140.).abs() < 0.6, "{second}");

    // The press waits for the answer before it, and is asked for whatever the mouse does then.
    cx.simulate_click(at(140., 80.), Modifiers::default());
    cx.simulate_mouse_move(at(300., 300.), None, Modifiers::default());
    // Nothing typed meanwhile goes to the page.
    cx.simulate_keystrokes("a");
    tell(&root, cx, found(&second, "a", (100., 70.)));
    let third = hub();
    assert_eq!(third["type"], "browser.element.get");
    assert!((third["x"].as_f64().unwrap() - 140.).abs() < 0.6, "{third}");
    tell(&root, cx, found(&third, "a", (100., 70.)));
    let bubble = bounds(cx, "browser-bubble");
    assert!(bubble.top() > at(0., 100.).y, "under the element");
    // The element's place is asked for with each frame.
    let marks = hub();
    assert_eq!(
        (&marks["type"], &marks["marks"][0]["selector"]),
        (&json!("browser.marks.set"), &json!(["#a"]))
    );
    let id = marks["marks"][0]["id"].as_str().unwrap();
    tell(&root, cx, marked(2, &asked, &[(id, Some((100., 270.)))]));
    assert!(
        bounds(cx, "browser-bubble").top() > bubble.top() + px(150.),
        "it goes with it"
    );
    cx.simulate_input("変わらない");
    assert_eq!(written(&root, cx), "変わらない");

    // Esc closes the bubble, then ends the picking, then the mouse is the page's again.
    cx.simulate_keystrokes("escape");
    redraw(&root, cx);
    assert_eq!(cx.debug_bounds("browser-bubble"), None);
    assert!(picking(&root, cx));
    assert_eq!(hub()["marks"], json!([]));
    cx.simulate_keystrokes("escape");
    redraw(&root, cx);
    assert!(!picking(&root, cx) && root.read_with(cx, |root, _| root.browser_shown()));
    cx.simulate_mouse_down(at(50., 60.), MouseButton::Left, Modifiers::default());
    assert_eq!(hub()["type"], "browser.input", "the first the page hears");
}

// 1: an answer to what was asked before, or of another tab, gives no bubble.
#[test]
fn an_answer_that_comes_late_gives_no_bubble_to_another_element() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.element.get"]);
    page_open(&root, cx, &hub);
    click(&root, cx, "browser-comment");
    press(&root, cx, (120., 80.));
    let asked = hub();
    let mut other = found(&asked, "a", (100., 70.));
    other["requestId"] = "gpui-0".into();
    tell(&root, cx, other);
    assert_eq!(cx.debug_bounds("browser-bubble"), None);
    // Nothing is there: nothing comes of it, and the picking goes on.
    tell(
        &root,
        cx,
        json!({"type": "browser.element", "view": "v1", "requestId": asked["requestId"], "tab": "t1"}),
    );
    assert_eq!(cx.debug_bounds("browser-bubble"), None);
    press(&root, cx, (120., 80.));
    let asked = hub();
    let tabs = json!([{"id": "t1", "url": PAGE, "title": ""}, {"id": "t2", "url": PAGE, "title": ""}]);
    tell(&root, cx, state(tabs, "t2"));
    tell(&root, cx, found(&asked, "a", (100., 70.)));
    assert_eq!(cx.debug_bounds("browser-bubble"), None);
    assert!(!picking(&root, cx), "of the tab left");
}

// 1: of the picking, the list of a `<select>` and what an IME composes, the picking has the keys and the mouse: it
// gives up the other two as it begins, and a list that comes then.
#[test]
fn the_picking_gives_up_a_select_s_list_and_what_is_composed() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(
        &root,
        cx,
        &[
            "browser.open",
            "browser.input",
            "browser.select.choose",
            "browser.element.get",
        ],
    );
    page_open(&root, cx, &hub);
    let list = |id: &str| {
        json!({"type": "browser.select", "view": "v1", "tab": "t1", "id": id, "list": {
            "rect": {"x": 40, "y": 40, "width": 120, "height": 24}, "selected": [0], "options": [{"label": "赤"}]}})
    };
    let given_up = |id: &str| json!({"type": "browser.select.choose", "view": "v1", "tab": "t1", "id": id});
    click(&root, cx, "browser-body");
    while hub()["input"]["action"] != "up" {}
    let page = browser(&root, cx);
    page.update_in(cx, |page, window, cx| {
        page.replace_and_mark_text_in_range(None, "にほん", None, window, cx);
    });
    assert_eq!(hub()["input"]["text"], "にほん");
    tell(&root, cx, list("s1"));
    page.update(cx, |page, cx| page.toggle_picking(cx));
    redraw(&root, cx);
    let first = [hub(), hub()];
    assert!(first.contains(&given_up("s1")), "{first:?}");
    assert!(
        first
            .iter()
            .any(|told| told["input"]["type"] == "compose" && told["input"]["text"] == ""),
        "{first:?}"
    );
    tell(&root, cx, list("s2"));
    assert_eq!(hub(), given_up("s2"));
    assert_eq!(cx.debug_bounds("browser-select"), None);
    // An IME has nowhere to write, and what it writes all the same goes nowhere.
    page.update_in(cx, |page, window, cx| {
        assert!(!page.accepts_text_input(window, cx));
        page.replace_text_in_range(None, "日本", window, cx);
    });
    press(&root, cx, (120., 80.));
    assert_eq!(hub()["type"], "browser.element.get");
}

// 2, 4, 6: with 即時投稿 off, comments are kept, and sent together in one message in their order.
#[test]
fn comments_are_kept_in_the_stack_and_sent_together() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.element.get", "session.input"]);
    page_open(&root, cx, &hub);
    // 6: nothing is sent of an empty stack.
    post_all(&root, cx);
    assert_eq!(on_their_way(&root, cx), 0);
    cx.simulate_keystrokes("escape");
    redraw(&root, cx);

    pick(&root, cx, &hub, "a", (100., 70.));
    write(&root, cx, "一つ目");
    assert_eq!(stack(&root, cx), ["一つ目"]);
    assert_eq!(cx.debug_bounds("browser-bubble"), None);
    // The picking goes on.
    pick(&root, cx, &hub, "b", (100., 170.));
    // An empty one is none.
    write(&root, cx, "  ");
    assert_eq!(stack(&root, cx).len(), 1);
    cx.simulate_keystrokes("backspace backspace");
    write(&root, cx, "二つ目");
    assert_eq!(stack(&root, cx), ["一つ目", "二つ目"]);
    assert_eq!(on_their_way(&root, cx), 0, "2: nothing is sent");

    post_all(&root, cx);
    assert!(!picking(&root, cx));
    let sent = hub();
    assert_eq!(
        (&sent["type"], &sent["sessionId"]),
        (&json!("session.input"), &json!("s1"))
    );
    let text = sent["text"].as_str().unwrap();
    let place = |of: &str| text.find(of).unwrap_or_else(|| panic!("{of} is not in {text}"));
    assert!(place("> 一つ目") < place("> 二つ目"));
    assert!(place("#a") < place("> 一つ目") && place("#b") > place("> 一つ目"));
    assert!(text.contains(PAGE));
    // Not sent again as the button is pressed again; and still there until it is known to be sent.
    browser(&root, cx).update(cx, |browser, cx| browser.post_all_comments(cx));
    assert_eq!(on_their_way(&root, cx), 1);
    assert_eq!(stack(&root, cx).len(), 2);
    answer(&root, cx, &sent, true);
    assert!(stack(&root, cx).is_empty());
    // It shows in the conversation as what is sent from the message box does.
    root.read_with(cx, |root, _| {
        let key = ("m1".to_owned(), "s1".to_owned());
        assert_eq!(root.pending_inputs[&key].len(), 1);
    });
}

/// The conversation of s1 is `text` alone, recorded as what the person sent, with `turns` of pages.
fn recorded(root: &Entity<Root>, cx: &mut VisualTestContext, text: &str, turns: Value) {
    root.update(cx, |root, cx| {
        let entry = json!({"uuid": "u", "role": "user", "blocks": [{"type": "text", "text": text}]});
        let mut transcript = root.detail_mut().unwrap().transcript_mut();
        transcript.loaded = true;
        transcript.entries = vec![serde_json::from_value(entry).unwrap()];
        transcript.turns = serde_json::from_value(turns).unwrap();
        transcript.revision += 1;
        drop(transcript);
        root.pending_inputs.clear();
        root.redraw_conversation(cx);
    });
    redraw(root, cx);
}

// 12: what was sent is in the conversation as the prototype has it, a line of the element's name and the comment for
// each: on its way, and once it is recorded, in the conversation and on its page.
#[test]
fn comments_sent_are_in_the_conversation_as_the_elements_names_and_what_was_written() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.element.get", "session.input"]);
    page_open(&root, cx, &hub);
    pick(&root, cx, &hub, "a", (100., 70.));
    write(&root, cx, "一つ目");
    pick(&root, cx, &hub, "b", (100., 170.));
    write(&root, cx, &"長い二つ目。".repeat(30));
    post_all(&root, cx);
    let sent = hub();
    let shown = |cx: &mut VisualTestContext| {
        let rows = [bounds(cx, "comment-sent-0"), bounds(cx, "comment-sent-1")];
        let names = [bounds(cx, "comment-sent-name-0"), bounds(cx, "comment-sent-name-1")];
        assert!(rows[0].bottom() < rows[1].top(), "{rows:?}");
        for (row, name) in rows.iter().zip(&names) {
            assert!(
                name.left() == row.left() && name.right() < row.right(),
                "{row:?} {name:?}"
            );
            assert!(name.size.height < px(26.), "in one line: {name:?}");
        }
        // The long one is on lines of its own beside the name, within the bubble's width.
        assert!(rows[1].size.height > px(40.), "{rows:?}");
        assert_eq!(cx.debug_bounds("user-said"), None, "not the message as it is sent");
    };
    root.read_with(cx, |root, _| assert_eq!(root.pending_inputs.len(), 1));
    shown(cx);
    answer(&root, cx, &sent, true);
    shown(cx);

    let text = sent["text"].as_str().unwrap();
    let file = "@/home/me/gasho/attachments/s1/20261210T123456-1-comment-1.png";
    let text = format!("{}\n\n{file}", text.trim_end());
    recorded(&root, cx, &text, Value::Null);
    shown(cx);
    let bubble = bounds(cx, "user-bubble");
    assert!(bounds(cx, "comment-sent-1").right() <= bubble.right());
    assert!(cx.debug_bounds("attachment-chip").is_some() || cx.debug_bounds("attachment-thumbnail").is_some());
    recorded(&root, cx, &text, json!([{"index": 0, "uuid": "u", "prompt": "…"}]));
    bounds(cx, "page-prompt");
    shown(cx);

    // With words of the person's own around it, it is as it was written.
    recorded(&root, cx, &format!("これを見て。\n{text}"), Value::Null);
    bounds(cx, "user-said");
    assert_eq!(cx.debug_bounds("comment-sent-0"), None);
}

// 12: with the screens in English too, what is sent is read back as the elements' names and what was written: the agent
// is told of them in the same words.
#[test]
fn comments_sent_are_read_back_in_the_conversation_with_the_screens_in_english() {
    i18n::use_language_on_this_thread(&i18n::ENGLISH);
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.element.get", "session.input"]);
    page_open(&root, cx, &hub);
    pick(&root, cx, &hub, "a", (100., 70.));
    write(&root, cx, "Fix this");
    post_all(&root, cx);
    let sent = hub();
    let shown = |cx: &mut VisualTestContext| {
        bounds(cx, "comment-sent-0");
        bounds(cx, "comment-sent-name-0");
        assert_eq!(cx.debug_bounds("user-said"), None, "not the message as it is sent");
    };
    shown(cx);
    answer(&root, cx, &sent, true);
    for language in [&i18n::ENGLISH, &i18n::JAPANESE] {
        i18n::use_language_on_this_thread(language);
        recorded(&root, cx, sent["text"].as_str().unwrap(), Value::Null);
        shown(cx);
    }
}

// The stacks are in memory alone: the app is not updated, which opens it anew, before the person is asked.
#[test]
fn a_comment_not_sent_is_seen_before_the_app_is_opened_anew() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.element.get", "session.input"]);
    let seen = |cx: &mut VisualTestContext| root.read_with(cx, |root, cx| root.something_written(cx));
    page_open(&root, cx, &hub);
    pick(&root, cx, &hub, "a", (100., 70.));
    assert!(!seen(cx), "nothing is written yet");
    cx.simulate_input("一つ目");
    assert!(seen(cx), "in the bubble");
    cx.simulate_keystrokes("enter");
    redraw(&root, cx);
    assert_eq!(stack(&root, cx), ["一つ目"]);
    assert!(seen(cx), "in the stack");
    post_all(&root, cx);
    let sent = hub();
    assert!(seen(cx), "on its way");
    answer(&root, cx, &sent, true);
    assert!(!seen(cx), "sent");
}

/// Comments written in every way: of s1, one sent whose answer did not come, one in the stack and one in the bubble; of
/// s2, one sent.
fn commented(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    app.executor().allow_parking();
    let (root, cx) = window(app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.element.get", "session.input"]);
    page_open(&root, cx, &hub);
    pick(&root, cx, &hub, "a", (100., 70.));
    write(&root, cx, "一つ目");
    post_all(&root, cx);
    pick(&root, cx, &hub, "b", (100., 170.));
    write(&root, cx, "二つ目");
    pick(&root, cx, &hub, "c", (100., 270.));
    cx.simulate_input("三つ目");
    redraw(&root, cx);
    browser(&root, cx).update(cx, |browser, _| browser.comment_sent_for_test(&session("s2"), "r2"));
    assert_eq!(comments_left(&root, cx), [(2, 1), (1, 0)]);
    assert_eq!(written(&root, cx), "三つ目");
    assert_eq!(
        browser(&root, cx).read_with(cx, |browser, _| browser.comment_images_for_test(&session("s1"))),
        2
    );
    (root, cx)
}

fn session(id: &str) -> (String, String) {
    ("m1".to_owned(), id.to_owned())
}

/// Of s1 and of s2, how many comments there are, and how many of them are to be sent.
fn comments_left(root: &Entity<Root>, cx: &mut VisualTestContext) -> [(usize, usize); 2] {
    browser(root, cx).read_with(cx, |browser, _| {
        ["s1", "s2"].map(|id| browser.comments_left_for_test(&session(id)))
    })
}

fn assert_no_comment_is_left(root: &Entity<Root>, cx: &mut VisualTestContext, when: &str) {
    assert_eq!(comments_left(root, cx), [(0, 0); 2], "{when}");
    assert_eq!(written(root, cx), "", "{when}");
    root.read_with(cx, |root, cx| {
        assert!(root.browser(cx).read(cx).comments.bubble.is_none(), "{when}");
        let composer = root.composer.read(cx);
        assert!(
            composer.unsent.is_empty() && composer.sending_inputs.is_empty(),
            "{when}"
        );
    });
}

// As what is written in the message boxes: the machine this app runs on may be another person's to use next.
#[test]
fn no_comment_is_left_once_signed_out() {
    let mut app = TestAppContext::single();
    let (root, cx) = commented(&mut app);
    let dir = super::super::test_hub::temp_dir("comments-signed-out");
    root.update(cx, |root, cx| {
        root.live_mut().unwrap().ws = None;
        // With no registration saved, there is none to revoke at the server.
        root.path = Ok(dir.join("gpui.json"));
        root.logout(false, cx);
    });
    run_until(cx, |cx| {
        root.read_with(cx, |root, _| matches!(root.screen, Screen::Pair))
    });
    assert_no_comment_is_left(&root, cx, "signed out");
    std::fs::remove_dir_all(dir).unwrap();
}

// Its working servers and sessions may have the ids of the other's.
#[test]
fn no_comment_is_left_with_another_server() {
    let mut app = TestAppContext::single();
    let (root, cx) = commented(&mut app);
    root.update(cx, |root, cx| {
        let server = root.connection.connected_for_test().server.clone();
        registered_again(root, "http://127.0.0.1:10", cx);
        assert_ne!(root.connection.connected_for_test().server, server);
    });
    assert_no_comment_is_left(&root, cx, "another server");
}

// They are the person's still: what is in the bubble goes into the stack, as whenever its page goes.
#[test]
fn the_comments_stay_as_the_connection_comes_back_and_as_the_device_is_registered_with_its_server_again() {
    for again in [false, true] {
        let mut app = TestAppContext::single();
        let (root, cx) = commented(&mut app);
        root.update(cx, |root, cx| {
            if again {
                let server = root.connection.connected_for_test().server.clone();
                registered_again(root, &server, cx);
            } else {
                root.ws_event(ws::Event::Reconnecting { error: String::new() }, cx);
                root.ws_event(ws::Event::Connected, cx);
            }
        });
        assert_eq!(comments_left(&root, cx), [(3, 2), (1, 0)], "{again}");
        root.read_with(cx, |root, cx| {
            let browser = root.browser(cx).read(cx);
            assert_eq!(browser.comment_images_for_test(&session("s1")), 3, "{again}");
            assert_eq!(root.composer.read(cx).unsent[&session("s1")].len(), 1, "{again}");
        });
    }
}

// The browser is not for an iPhone (4rtofl/Gasho.Epic#1554), nor is any of what goes from its page to the agent: it is
// all in the panel, which does not open there.
#[test]
fn a_device_used_by_touch_has_no_way_to_the_comments() {
    for touch in [false, true] {
        set_for_test(touch);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({}));
        if touch {
            root.update(cx, |root, cx| root.open_panel(SidePanel::Browser, cx));
        } else {
            let hub = hub(&root, cx, &["browser.open"]);
            page_open(&root, cx, &hub);
        }
        // Not even with its stack left open.
        browser(&root, cx).update(cx, |browser, cx| browser.toggle_stack(cx));
        redraw(&root, cx);
        for id in [
            "browser-comment",
            "browser-comment-more",
            "browser-stack",
            "browser-camera",
            "browser-console-button",
        ] {
            assert_eq!(cx.debug_bounds(id).is_some(), !touch, "{id}");
        }
        let extra = root.read_with(cx, |root, cx| trial::panel_extra(root, root.dock.read(cx), cx));
        assert_eq!(extra > 0., !touch);
    }
}

// 3
#[test]
fn a_comment_goes_at_once_with_the_switch_on() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.element.get", "session.input"]);
    page_open(&root, cx, &hub);
    pick(&root, cx, &hub, "a", (100., 70.));
    cx.simulate_input("すぐ直して");
    click(&root, cx, "browser-bubble-now");
    assert_eq!(written(&root, cx), "すぐ直して");
    click(&root, cx, "browser-bubble-add");
    let sent = hub();
    assert!(sent["text"].as_str().unwrap().contains("> すぐ直して"), "{sent}");
    assert!(stack(&root, cx).is_empty());
    assert!(!picking(&root, cx));
    answer(&root, cx, &sent, true);
    assert!(stack(&root, cx).is_empty());

    // The switch stays as it was left. 5: one that could not be sent is kept in the stack.
    pick(&root, cx, &hub, "b", (100., 170.));
    write(&root, cx, "もう一つ");
    let sent = hub();
    answer(&root, cx, &sent, false);
    assert_eq!(stack(&root, cx), ["もう一つ"]);
    root.read_with(cx, |root, cx| {
        assert!(
            root.notice.as_ref().unwrap().contains("セッションが応答しません。"),
            "{:?}",
            root.notice
        );
        assert_eq!(root.message_box(cx).read(cx).text(), "", "not in the message box");
    });
}

// 5
#[test]
fn comments_that_could_not_be_sent_stay_in_the_stack() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.element.get", "session.input"]);
    page_open(&root, cx, &hub);
    pick(&root, cx, &hub, "a", (100., 70.));
    write(&root, cx, "一つ目");
    post_all(&root, cx);
    let sent = hub();
    assert_eq!((stack(&root, cx).len(), kept(&root, cx)), (1, 0));
    answer(&root, cx, &sent, false);
    assert_eq!((stack(&root, cx).len(), kept(&root, cx)), (1, 1));

    // The connection was lost before the answer: it may have been sent, so it is not sent again by itself.
    let lost = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        browser(root, cx).update(cx, |browser, cx| browser.post_all_comments(cx));
        root.update(cx, |root, cx| root.clear_inflight_inputs(cx));
        redraw(root, cx);
    };
    lost(&root, cx);
    hub();
    assert_eq!((stack(&root, cx).len(), kept(&root, cx)), (1, 0));
    // The person says it was not: it is to be sent again.
    root.update(cx, |root, cx| root.dismiss_unsent(cx));
    assert_eq!(kept(&root, cx), 1);
    // Put back in the message box, it is there and no more in the stack.
    lost(&root, cx);
    cx.update(|window, cx| root.update(cx, |root, cx| root.put_back_unsent(window, cx)));
    assert!(stack(&root, cx).is_empty());
    root.read_with(cx, |root, cx| {
        assert!(root.message_box(cx).read(cx).text().contains("> 一つ目"));
    });
}

// 5: what the bubble over the message box tells of no more, as the person writes there or a later instruction is
// delivered, is not known to have been sent: only what the conversation shows goes from the stack.
#[test]
fn comments_that_may_not_have_been_sent_go_from_the_stack_only_as_the_conversation_shows_them() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.element.get", "session.input"]);
    page_open(&root, cx, &hub);
    pick(&root, cx, &hub, "a", (100., 70.));
    write(&root, cx, "一つ目");
    let of = ("m1".to_owned(), "s1".to_owned());
    let left = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        redraw(root, cx);
        (stack(root, cx).len(), kept(root, cx))
    };
    // Sent, and the connection lost before the answer; what was sent, as gasho-daemon writes it, its files after it.
    let lose = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        browser(root, cx).update(cx, |browser, cx| browser.post_all_comments(cx));
        let text = root.update(cx, |root, cx| {
            root.clear_inflight_inputs(cx);
            let unsent = &root.composer.read(cx).unsent[&of][0];
            let mut text = unsent.text.clone();
            for (i, name) in unsent.attachments.names().iter().enumerate() {
                let path = format!("/home/me/gasho/attachments/s1/20261210T123456-{}-{name}", i + 1);
                text.push_str(&format!("\n@{path}"));
            }
            text
        });
        assert_eq!(left(root, cx), (1, 0));
        text
    };
    let show = |root: &Entity<Root>, cx: &mut VisualTestContext, text: &str| {
        root.update(cx, |root, cx| {
            let entry = json!({"uuid": text, "ts": "2100-01-01T00:00:00Z", "role": "user",
                "blocks": [{"type": "text", "text": text}]});
            let entry = serde_json::from_value(entry).unwrap();
            root.detail_mut().unwrap().transcript_mut().entries.push(entry);
            root.settle_open_pending(cx);
            assert!(root.pending_inputs.is_empty(), "{text} is delivered");
            assert!(
                root.composer.read(cx).unsent.is_empty(),
                "it is told of no more once {text} is there"
            );
        });
    };

    // As the app does (`Root::input_event`), which the tests' root is without.
    root.update(cx, |root, cx| {
        cx.subscribe(&root.message_box(cx), |root: &mut Root, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Edited) {
                root.box_rewritten(cx);
            }
        })
        .detach();
    });
    lose(&root, cx);
    root.update(cx, |root, cx| {
        root.message_box(cx)
            .update(cx, |input, cx| input.edit_text_at("次", "次".len(), cx));
    });
    assert_eq!(left(&root, cx), (1, 1));

    lose(&root, cx);
    root.update(cx, |root, _| {
        let next = Pending {
            text: "次の指示".into(),
            files: vec![],
            state: PendingState::Sent,
            request_id: "next".into(),
            after: 0,
            while_working: false,
            sent_at: None,
            page: false,
            at: now_ms(),
        };
        root.pending_inputs.insert(of.clone(), vec![next]);
    });
    show(&root, cx, "次の指示");
    assert_eq!(left(&root, cx), (1, 1));

    let sent = lose(&root, cx);
    show(&root, cx, &sent);
    assert_eq!(left(&root, cx), (0, 0));
}

// 5: while what Claude asks is over the message box, no comment is sent: it is to be answered first.
#[test]
fn comments_wait_in_the_stack_while_claude_asks_something_over_the_message_box() {
    let mut app = TestAppContext::single();
    let waiting = json!({"sessions": [
        {"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "waiting", "startedAt": 1,
            "permissionRequests": [{"id": "p1", "toolName": "Bash", "input": "{}"}]}
    ]});
    let (root, cx) = window(&mut app, waiting);
    // The conversation is shown a page at a time.
    root.update(cx, |root, _| {
        root.detail_mut().unwrap().transcript_mut().turns = Some(Vec::new())
    });
    let hub = hub(&root, cx, &["browser.open", "browser.element.get", "session.input"]);
    page_open(&root, cx, &hub);
    pick(&root, cx, &hub, "a", (100., 70.));
    write(&root, cx, "一つ目");
    let not_sent = |root: &Entity<Root>, cx: &mut VisualTestContext, kept: usize| {
        root.read_with(cx, |root, cx| {
            assert!(root.composer.read(cx).sending_inputs.is_empty());
            assert_eq!(root.browser(cx).read(cx).comments_kept(), kept);
            let said = root.notice.as_ref().unwrap();
            assert!(said.contains("答えてから"), "{said}");
        });
    };
    post_all(&root, cx);
    not_sent(&root, cx, 1);
    // With 即時投稿 too: it is kept in the stack.
    root.update(cx, |root, _| root.notice = None);
    browser(&root, cx).update(cx, |browser, _| browser.comments.post_now = true);
    // The band of the notice is gone from over the panel.
    redraw(&root, cx);
    pick(&root, cx, &hub, "b", (100., 170.));
    write(&root, cx, "二つ目");
    not_sent(&root, cx, 2);
    // Once it is answered, they go.
    root.update(cx, |root, _| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list[0].sessions[0].permission_requests.clear();
    });
    post_all(&root, cx);
    assert!(hub()["text"].as_str().unwrap().contains("> 二つ目"));
}

// 5: more than a message takes is not sent, and it is said what to do for it to be.
#[test]
fn comments_too_long_for_a_message_stay_and_go_once_there_are_fewer() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.element.get", "session.input"]);
    page_open(&root, cx, &hub);
    let long = "あ".repeat(3900);
    for i in 0..6 {
        pick(&root, cx, &hub, "a", (100., 40. + 40. * i as f32));
        let field = browser(&root, cx).read_with(cx, |browser, _| browser.comments.field.clone());
        field.update(cx, |field, cx| field.set_text(&long, cx));
        cx.simulate_keystrokes("enter");
        redraw(&root, cx);
    }
    post_all(&root, cx);
    assert_eq!((stack(&root, cx).len(), kept(&root, cx)), (6, 6));
    root.read_with(cx, |root, cx| {
        assert!(root.composer.read(cx).sending_inputs.is_empty());
        let said = root.notice.as_ref().unwrap();
        assert!(said.contains("20000 文字") && said.contains("減らす"), "{said}");
    });
    browser(&root, cx).update(cx, |browser, cx| {
        browser.delete_comment("c6", cx);
        browser.delete_comment("c5", cx);
    });
    redraw(&root, cx);
    post_all(&root, cx);
    let sent = hub();
    answer(&root, cx, &sent, true);
    assert!(stack(&root, cx).is_empty());
}

// What is picked in the message box goes with comments, and stays or goes after them, as with what is written there.
#[test]
fn what_is_picked_in_the_message_box_is_the_same_after_comments_as_after_a_message() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.element.get", "session.input"]);
    page_open(&root, cx, &hub);
    let mut after = Vec::new();
    for comments in [false, true] {
        let picked = root.update(cx, |root, _| {
            let picks = &mut root.detail_mut().unwrap().picks;
            (picks.ultracode, picks.fast) = (Some(true), Some(true));
            picks.clone()
        });
        let send = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            if comments {
                browser(root, cx).update(cx, |browser, cx| browser.post_all_comments(cx));
            } else {
                root.update(cx, |root, cx| root.send_input(cx));
            }
            redraw(root, cx);
            hub()
        };
        if comments {
            pick(&root, cx, &hub, "a", (100., 70.));
            write(&root, cx, "一つ目");
        } else {
            root.update(cx, |root, cx| {
                root.message_box(cx)
                    .update(cx, |input, cx| input.set_text("直して", cx));
            });
        }
        let picks = |root: &Entity<Root>, cx: &mut VisualTestContext| {
            root.read_with(cx, |root, _| root.detail_ref().unwrap().picks.clone())
        };
        // Refused, all of it stays.
        let sent = send(&root, cx);
        answer(&root, cx, &sent, false);
        assert!(picks(&root, cx) == picked);
        // Taken, what the working server could not switch is no more picked.
        let sent = send(&root, cx);
        tell(&root, cx, answered(&sent, json!({"ok": true, "unapplied": ["fast"]})));
        let left = picks(&root, cx);
        assert_eq!((left.ultracode, left.fast), (Some(true), None));
        let switched = ["model", "effort", "ultracode", "fast"].map(|key| sent[key].clone());
        after.push((switched, left));
    }
    assert!(after[0] == after[1]);
}

// The goal picked in the message box is of what is written there: comments go without it, and leave it as it was, taken,
// refused or lost on their way.
#[test]
fn the_goal_picked_in_the_message_box_is_not_of_comments() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({"features": ["goal"]}));
    let hub = hub(&root, cx, &["browser.open", "browser.element.get", "session.input"]);
    page_open(&root, cx, &hub);
    root.update(cx, |root, _| root.detail_mut().unwrap().picks.goal = Some(true));
    let goal = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        root.read_with(cx, |root, _| root.detail_ref().unwrap().picks.goal)
    };
    pick(&root, cx, &hub, "a", (100., 70.));
    write(&root, cx, "一つ目");
    for ok in [false, true] {
        post_all(&root, cx);
        let sent = hub();
        assert_eq!((&sent["type"], &sent["goal"]), (&json!("session.input"), &Value::Null));
        assert_eq!(goal(&root, cx), Some(true));
        answer(&root, cx, &sent, ok);
        assert_eq!(goal(&root, cx), Some(true), "{ok}");
    }
    pick(&root, cx, &hub, "b", (100., 170.));
    write(&root, cx, "二つ目");
    post_all(&root, cx);
    assert_eq!(hub()["goal"], Value::Null);
    root.update(cx, |root, cx| root.clear_inflight_inputs(cx));
    redraw(&root, cx);
    assert_eq!(goal(&root, cx), Some(true));
    // What is written in the box goes with it.
    root.update(cx, |root, cx| {
        root.message_box(cx)
            .update(cx, |input, cx| input.set_text("試験を通す", cx));
        root.send_input(cx);
    });
    redraw(&root, cx);
    assert_eq!(hub()["goal"], json!(true));
    assert_eq!(goal(&root, cx), None);
}

// 7
#[test]
fn the_marks_go_with_their_elements_and_a_comment_stays_without_its_own() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.element.get"]);
    let asked = page_open(&root, cx, &hub);
    pick(&root, cx, &hub, "a", (100., 70.));
    write(&root, cx, "一つ目");
    let body = bounds(cx, "browser-body");
    tell(&root, cx, marked(2, &asked, &[("c1", Some((100., 270.)))]));
    let first = bounds(cx, "browser-pin-c1");
    assert!((first.top() - body.top() - px(255.)).abs() < px(1.), "{first:?}");
    tell(&root, cx, marked(3, &asked, &[("c1", Some((100., 170.)))]));
    assert!((bounds(cx, "browser-pin-c1").top() - first.top() + px(100.)).abs() < px(1.));
    // Pressed, it is to be written again.
    click(&root, cx, "browser-pin-c1");
    bounds(cx, "browser-bubble");
    assert_eq!(written(&root, cx), "一つ目");
    cx.simulate_input("、直した");
    cx.simulate_keystrokes("enter");
    redraw(&root, cx);
    assert_eq!(stack(&root, cx), ["一つ目、直した"]);
    // The element is gone, and the comment is not.
    tell(&root, cx, marked(4, &asked, &[("c1", None)]));
    assert_eq!(cx.debug_bounds("browser-pin-c1"), None);
    assert_eq!(stack(&root, cx), ["一つ目、直した"]);
}

// 8
#[test]
fn comments_on_other_pages_are_in_the_same_stack_and_take_there() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(
        &root,
        cx,
        &[
            "browser.open",
            "browser.element.get",
            "browser.element.reveal",
            "browser.tab.select",
            "browser.navigate",
        ],
    );
    let asked = page_open(&root, cx, &hub);
    pick(&root, cx, &hub, "a", (100., 70.));
    write(&root, cx, "一つ目");
    let other = "http://localhost:3000/records";
    let tabs = |first: &str| json!([{"id": "t1", "url": first, "title": ""}, {"id": "t2", "url": other, "title": ""}]);
    tell(&root, cx, state(tabs(PAGE), "t2"));
    let mut second = frame(2, &asked);
    second["tab"] = "t2".into();
    tell(&root, cx, second.clone());
    click(&root, cx, "browser-comment");
    press(&root, cx, (100., 70.));
    let mut told = found(&hub(), "b", (100., 70.));
    told["element"]["url"] = other.into();
    tell(&root, cx, told);
    write(&root, cx, "二つ目");
    assert_eq!(stack(&root, cx), ["一つ目", "二つ目"]);

    click(&root, cx, "browser-comment-more");
    click(&root, cx, "browser-comment-stack");
    click(&root, cx, "browser-stack-c1");
    assert_eq!(
        hub(),
        json!({"type": "browser.tab.select", "view": "v1", "tab": "t1"}),
        "the tab that is on its page"
    );
    tell(&root, cx, state(tabs(PAGE), "t1"));
    let told = hub();
    assert_eq!(
        (&told["type"], &told["selector"]),
        (&json!("browser.element.reveal"), &json!(["#a"]))
    );
    tell(&root, cx, marked(3, &asked, &[("c1", Some((100., 170.)))]));
    bounds(cx, "browser-bubble");
    assert_eq!(written(&root, cx), "一つ目");
    cx.simulate_keystrokes("escape");
    redraw(&root, cx);

    // No tab is on its page any more: the one shown goes there.
    tell(&root, cx, state(tabs(other), "t1"));
    browser(&root, cx).update(cx, |browser, cx| browser.open_comment("c1", cx));
    let told = hub();
    assert_eq!(
        (&told["type"], &told["tab"], &told["url"]),
        (&json!("browser.navigate"), &json!("t1"), &json!(PAGE))
    );
}

/// The comment c1 was picked in the stack, and t1 goes to its page, which still loads: the comment is waited for.
fn waiting(root: &Entity<Root>, cx: &mut VisualTestContext, hub: &impl Fn() -> Value) {
    let other = json!([{"id": "t1", "url": "http://localhost:3000/records", "title": ""}]);
    tell(root, cx, state(other, "t1"));
    click(root, cx, "browser-comment-more");
    click(root, cx, "browser-comment-stack");
    click(root, cx, "browser-stack-c1");
    // Where it lay over the page, it is closed already.
    if browser(root, cx).read_with(cx, |browser, _| browser.comments.shown) {
        click(root, cx, "browser-stack-close");
    }
    let told = loop {
        let told = hub();
        if told["type"] == "browser.navigate" {
            break told;
        }
    };
    assert_eq!(told["url"], PAGE);
    page_loads(root, cx, true);
    assert_eq!(cx.debug_bounds("browser-bubble"), None, "it is waited for");
}

fn page_loads(root: &Entity<Root>, cx: &mut VisualTestContext, loading: bool) {
    let tabs = json!([{"id": "t1", "url": PAGE, "title": "", "loading": loading}]);
    tell(root, cx, state(tabs, "t1"));
}

/// The comment in the bubble.
fn in_bubble(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<String> {
    browser(root, cx).read_with(cx, |browser, _| {
        (browser.comments.bubble.as_ref()).map(|bubble| bubble.id.clone())
    })
}

// 8: a comment begun while another's page loads is not taken the place of by that other.
#[test]
fn a_comment_written_as_another_s_page_loads_stays_in_the_bubble() {
    // The page is there before the element pressed is known, or as the comment on it is written.
    for loaded_first in [false, true] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({}));
        let hub = hub(&root, cx, &["browser.open", "browser.element.get", "browser.navigate"]);
        page_open(&root, cx, &hub);
        pick(&root, cx, &hub, "a", (100., 70.));
        write(&root, cx, "一つ目");
        click(&root, cx, "browser-comment");
        assert!(!picking(&root, cx));
        waiting(&root, cx, &hub);

        if loaded_first {
            click(&root, cx, "browser-comment");
            press(&root, cx, (105., 175.));
            let asked = hub();
            page_loads(&root, cx, false);
            tell(&root, cx, found(&asked, "b", (100., 170.)));
            cx.simulate_input("書き");
        } else {
            pick(&root, cx, &hub, "b", (100., 170.));
            cx.simulate_input("書き");
            page_loads(&root, cx, false);
        }
        bounds(cx, "browser-bubble");
        assert_eq!(in_bubble(&root, cx).as_deref(), Some("c2"), "{loaded_first}");
        assert_eq!(written(&root, cx), "書き", "{loaded_first}");
        // What is typed on goes into it.
        write(&root, cx, "かけ");
        assert_eq!(stack(&root, cx), ["一つ目", "書きかけ"], "{loaded_first}");
    }
}

// 8: nor is one of the stack that is written again meanwhile.
#[test]
fn a_comment_opened_as_another_s_page_loads_stays_in_the_bubble() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.element.get", "browser.navigate"]);
    let asked = page_open(&root, cx, &hub);
    pick(&root, cx, &hub, "a", (100., 70.));
    write(&root, cx, "一つ目");
    pick(&root, cx, &hub, "b", (100., 170.));
    write(&root, cx, "二つ目");
    waiting(&root, cx, &hub);
    tell(&root, cx, marked(2, &asked, &[("c2", Some((100., 170.)))]));
    click(&root, cx, "browser-pin-c2");
    cx.simulate_input("を直す");
    page_loads(&root, cx, false);
    assert_eq!(in_bubble(&root, cx).as_deref(), Some("c2"));
    assert_eq!(written(&root, cx), "二つ目を直す");
    write(&root, cx, "");
    assert_eq!(stack(&root, cx), ["一つ目", "二つ目を直す"]);
}

// 8: however a bubble comes to be opened, what is written in the one before it is kept.
#[test]
fn what_is_written_is_kept_as_another_bubble_opens() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.element.get"]);
    page_open(&root, cx, &hub);
    pick(&root, cx, &hub, "a", (100., 70.));
    cx.simulate_input("書きかけ");
    let other = json!({"label": "button", "selector": ["#b"], "url": PAGE,
        "rect": {"x": 100, "y": 170, "width": 80, "height": 30}});
    let other = serde_json::from_value(other).expect("an element");
    browser(&root, cx).update(cx, |browser, cx| browser.element_picked(other, cx));
    redraw(&root, cx);
    assert_eq!(stack(&root, cx), ["書きかけ"]);
    assert_eq!(in_bubble(&root, cx).as_deref(), Some("c2"));
    assert_eq!(written(&root, cx), "");
}

// 9
#[test]
fn enter_while_an_ime_composes_adds_no_comment() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.element.get"]);
    page_open(&root, cx, &hub);
    pick(&root, cx, &hub, "a", (100., 70.));
    let field = browser(&root, cx).read_with(cx, |browser, _| browser.comments.field.clone());
    field.update_in(cx, |field, window, cx| {
        field.replace_and_mark_text_in_range(None, "なおして", None, window, cx);
    });
    cx.simulate_keystrokes("enter");
    redraw(&root, cx);
    assert!(stack(&root, cx).is_empty());
    // Nor does the button, and Esc is the IME's.
    click(&root, cx, "browser-bubble-add");
    assert!(stack(&root, cx).is_empty());
    cx.simulate_keystrokes("escape");
    redraw(&root, cx);
    bounds(cx, "browser-bubble");
    field.update_in(cx, |field, window, cx| {
        field.replace_text_in_range(None, "直して", window, cx);
    });
    cx.simulate_keystrokes("enter");
    redraw(&root, cx);
    assert_eq!(stack(&root, cx), ["直して"]);
}

/// Each session has a stack of its own, which stays as the panel closes and as another is opened; what was being
/// written goes into it.
#[test]
fn a_session_s_comments_stay_as_it_is_left_and_are_no_other_s() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.element.get"]);
    page_open(&root, cx, &hub);
    pick(&root, cx, &hub, "a", (100., 70.));
    write(&root, cx, "一つ目");
    pick(&root, cx, &hub, "b", (100., 170.));
    cx.simulate_input("書きかけ");
    root.update(cx, |root, cx| root.open_session("m1", "s2", cx));
    redraw(&root, cx);
    root.update(cx, |root, cx| root.toggle_browser(cx));
    redraw(&root, cx);
    assert!(stack(&root, cx).is_empty());
    root.update(cx, |root, cx| root.open_session("m1", "s1", cx));
    redraw(&root, cx);
    assert_eq!(stack(&root, cx), ["一つ目", "書きかけ"]);
}

/// The stack beside the page makes the panel wider by itself, and one is taken out of it.
#[test]
fn the_stack_is_beside_the_page_and_a_comment_is_taken_out_of_it() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.element.get"]);
    cx.simulate_resize(size(px(1800.), px(900.)));
    redraw(&root, cx);
    page_open(&root, cx, &hub);
    pick(&root, cx, &hub, "a", (100., 70.));
    write(&root, cx, "一つ目");
    let before = bounds(cx, "browser-body");
    click(&root, cx, "browser-comment-more");
    click(&root, cx, "browser-comment-stack");
    let (page, beside) = (bounds(cx, "browser-body"), bounds(cx, "browser-stack"));
    assert!(
        (page.size.width - before.size.width).abs() < px(2.),
        "the page is as wide"
    );
    assert_eq!(beside.size.width, px(264.));
    assert!(beside.left() >= page.right() - px(1.));
    click(&root, cx, "browser-stack-delete-c1");
    assert!(stack(&root, cx).is_empty());
    click(&root, cx, "browser-stack-close");
    assert_eq!(cx.debug_bounds("browser-stack"), None);
    assert_eq!(bounds(cx, "browser-body"), before);
}

/// In a narrow window the stack lies over the page, and the bubble is in the window whole.
#[test]
fn in_a_narrow_window_the_stack_lies_over_the_page() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.element.get"]);
    cx.simulate_resize(size(px(390.), px(800.)));
    redraw(&root, cx);
    root.update(cx, |root, cx| root.toggle_browser(cx));
    redraw(&root, cx);
    let asked = hub();
    let opened = json!({"type": "browser.opened", "requestId": asked["requestId"], "machine": "m1", "view": "v1"});
    tell(&root, cx, opened);
    tell(&root, cx, on_page());
    tell(&root, cx, frame(1, &asked));
    pick(&root, cx, &hub, "a", (300., 70.));
    let bubble = bounds(cx, "browser-bubble");
    assert!(bubble.left() >= px(8.) && bubble.right() <= px(382.), "{bubble:?}");
    write(&root, cx, "一つ目");
    let page = bounds(cx, "browser-body");
    click(&root, cx, "browser-comment-more");
    click(&root, cx, "browser-comment-stack");
    assert_eq!(bounds(cx, "browser-body"), page);
    assert_eq!(bounds(cx, "browser-stack").right(), page.right());
}

/// What a working server says for files to be attached.
fn takes_files() -> Value {
    json!({"features": ["files"]})
}

/// The files of the message box, by their name, with their bytes.
fn attached(root: &Entity<Root>, cx: &mut VisualTestContext) -> Vec<(String, Vec<u8>)> {
    root.read_with(cx, |root, _| {
        (root.detail_ref().unwrap().attachments.items().iter())
            .map(|file| (file.name.clone(), file.bytes.to_vec()))
            .collect()
    })
}

// 13
#[test]
fn the_camera_puts_the_page_s_image_in_the_message_box_and_sends_nothing() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, takes_files());
    let hub = hub(&root, cx, &["browser.open", "session.input", "browser.history"]);
    page_open(&root, cx, &hub);
    click(&root, cx, "browser-camera");
    click(&root, cx, "browser-camera");
    let files = attached(&root, cx);
    let names: Vec<&str> = files.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["localhost-3000.png", "localhost-3000-2.png"]);
    assert!(files[0].1.starts_with(b"\x89PNG"));
    // What comes next is this, and no message.
    click(&root, cx, "browser-reload");
    assert_eq!(hub()["type"], "browser.history");
}

// 14
#[test]
fn the_console_s_errors_are_counted_and_listed_and_go_in_the_message_box() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, takes_files());
    let hub = hub(&root, cx, &["browser.open", "browser.console.get", "session.input"]);
    page_open(&root, cx, &hub);
    let errors = |n: u32| state(json!([{"id": "t1", "url": PAGE, "title": "", "errors": n}]), "t1");
    let count = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        browser(root, cx).read_with(cx, |browser, _| browser.console_errors())
    };
    assert_eq!(count(&root, cx), 0);
    tell(&root, cx, errors(1));
    assert_eq!(count(&root, cx), 1);
    bounds(cx, "browser-console-count");
    click(&root, cx, "browser-console-button");
    let list = |asked: &Value, texts: &[&str]| {
        assert_eq!(asked["type"], "browser.console.get", "{asked}");
        let entries: Vec<Value> = (texts.iter().enumerate())
            .map(|(i, text)| json!({"level": "error", "text": text, "source": "items.tsx:24", "at": i}))
            .collect();
        json!({"type": "browser.console", "view": "v1", "requestId": asked["requestId"], "tab": "t1",
            "entries": entries})
    };
    let asked = hub();
    tell(&root, cx, list(&asked, &["一つ目"]));
    let shown = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        browser(root, cx).read_with(cx, |browser, _| {
            (browser.console.entries)
                .iter()
                .map(|entry| entry.text.clone())
                .collect::<Vec<_>>()
        })
    };
    assert_eq!(shown(&root, cx), ["一つ目"]);
    // Another error: it is read again, to the newest.
    tell(&root, cx, errors(2));
    assert_eq!(count(&root, cx), 2);
    let asked = hub();
    tell(&root, cx, list(&asked, &["一つ目", "二つ目"]));
    assert_eq!(shown(&root, cx), ["一つ目", "二つ目"]);
    click(&root, cx, "browser-console-attach");
    let files = attached(&root, cx);
    assert_eq!(files[0].0, "console.txt");
    let text = String::from_utf8(files[0].1.clone()).unwrap();
    assert!(
        text.contains("[error] 一つ目") && text.contains("[error] 二つ目"),
        "{text}"
    );
    assert_eq!(on_their_way(&root, cx), 0);
    click(&root, cx, "browser-console-close");
    assert_eq!(cx.debug_bounds("browser-console"), None);
}

/// Picking, what is written in the bubble, the marks and the Console draw the panel alone, as what comes of the page
/// does: neither the window's state, nor the conversation, nor the sidebar.
#[test]
fn what_is_done_with_a_comment_draws_the_panel_alone() {
    let mut app = TestAppContext::single();
    app.update(|cx| set_motion_reduced(cx, true));
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(
        &root,
        cx,
        &["browser.open", "browser.element.get", "browser.console.get"],
    );
    let asked = page_open(&root, cx, &hub);
    let page = browser(&root, cx);
    let others = root.read_with(cx, |root, _| [root.conversation_shown(), root.sidebar_view.entity_id()]);
    let others = [root.entity_id(), others[0], others[1]];
    // What `act` does draws the panel, and nothing beside it.
    let draws_it_alone = |what: &str, cx: &mut VisualTestContext, act: &dyn Fn(&mut VisualTestContext)| {
        redraw(&root, cx);
        let times = || (others.map(drawn::times), drawn::times(page.entity_id()));
        let before = times();
        act(cx);
        cx.run_until_parked();
        let after = times();
        assert_eq!(after.0, before.0, "{what}");
        assert!(after.1 > before.1, "{what} is drawn");
    };
    let told = |message: Value, cx: &mut VisualTestContext| {
        let event = ws::Event::Message(serde_json::from_value(message).unwrap());
        root.update(cx, |root, cx| root.ws_event(event, cx));
    };
    click(&root, cx, "browser-comment");
    let at = bounds(cx, "browser-body").origin + point(px(120.), px(80.));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    let over = found(&hub(), "a", (100., 70.));
    draws_it_alone("the element under the mouse", cx, &|cx| told(over.clone(), cx));
    bounds(cx, "browser-picked");
    cx.simulate_click(at, Modifiers::default());
    let pressed = found(&hub(), "a", (100., 70.));
    tell(&root, cx, pressed);
    let field = page.read_with(cx, |page, _| page.comments.field.clone());
    draws_it_alone("what is written", cx, &|cx| {
        field.update_in(cx, |field, window, cx| {
            field.replace_text_in_range(None, "直して", window, cx);
        });
    });
    let mark = marked(2, &asked, &[("c1", Some((100., 170.)))]);
    draws_it_alone("a frame with its mark", cx, &|cx| told(mark.clone(), cx));
    cx.simulate_keystrokes("enter");
    redraw(&root, cx);
    assert_eq!(stack(&root, cx), ["直して"]);

    click(&root, cx, "browser-console-button");
    let asked = hub();
    let read = json!({"type": "browser.console", "view": "v1", "requestId": asked["requestId"], "tab": "t1",
        "entries": [{"level": "error", "text": "一つ目", "at": 1}]});
    draws_it_alone("what the Console has", cx, &|cx| told(read.clone(), cx));
    bounds(cx, "browser-console-entry-0");
}

/// The boxes painted where `name` is: its ground and its border are each one of their own.
fn painted_at(cx: &mut VisualTestContext, name: &'static str) -> Vec<PaintedBox> {
    let at = bounds(cx, name);
    let near = |a: Pixels, b: Pixels| (a - b).abs() <= px(1.);
    let mut boxes = painted_boxes(cx);
    boxes.retain(|b| {
        near(b.bounds.left(), at.left())
            && near(b.bounds.right(), at.right())
            && near(b.bounds.top(), at.top())
            && near(b.bounds.bottom(), at.bottom())
    });
    boxes
}

/// `color` as it is painted.
fn painted(color: Rgba) -> u32 {
    let color = Rgba::from(Hsla::from(color));
    (theme::to_hex(color) << 8) | (color.a * 255.).round() as u32
}

// The menu of the comments, their bubble and the comments sent are drawn in the colors of the theme picked, as the
// panel's other menus are.
#[test]
fn the_comments_are_in_the_colors_of_the_theme_picked() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.element.get", "session.input"]);
    page_open(&root, cx, &hub);
    pick(&root, cx, &hub, "a", (100., 70.));
    write(&root, cx, "直して");
    post_all(&root, cx);
    let sent = hub();
    recorded(&root, cx, sent["text"].as_str().unwrap(), Value::Null);
    for theme in BuiltinTheme::ALL {
        cx.update(|_, cx| theme::draw_with(&theme.values(), cx));
        redraw(&root, cx);
        let name = painted_at(cx, "comment-sent-name-0");
        let ground = painted(alpha(FOREGROUND(), 0x0f));
        assert!(
            name.iter().any(|b| b.ground == ground),
            "{theme:?}: an element's name in the conversation: {name:?}"
        );

        click(&root, cx, "browser-comment-more");
        let at = bounds(cx, "browser-comment-stack").center();
        cx.simulate_mouse_move(at, None, Modifiers::default());
        redraw(&root, cx);
        let row = painted_at(cx, "browser-comment-stack");
        let lit = painted(SURFACE_HOVER());
        assert!(row.iter().any(|b| b.ground == lit), "{theme:?}: the menu: {row:?}");
        let other = painted_at(cx, "browser-comment-post-all");
        assert!(other.is_empty(), "{theme:?}: not pointed at: {other:?}");
        let mut row = stack::menu_row("row", "a", true);
        assert_eq!(
            row.text_style().color,
            Some(NEUTRAL_100().into()),
            "{theme:?}: the names"
        );
        browser(&root, cx).update(cx, |browser, cx| browser.toggle_menu(BarMenu::Comments, cx));
        redraw(&root, cx);

        pick(&root, cx, &hub, "a", (100., 70.));
        let bubble = painted_at(cx, "browser-bubble");
        let (ground, edge) = (painted(SURFACE()), painted(border()));
        assert!(
            bubble.iter().any(|b| b.ground == ground)
                && bubble.iter().any(|b| b.border == edge && b.sides == [true; 4]),
            "{theme:?}: the bubble: {bubble:?}"
        );
        // The bubble, then the picking.
        for _ in 0..2 {
            cx.simulate_keystrokes("escape");
            redraw(&root, cx);
        }
        assert!(!picking(&root, cx));
    }
}

// So are the errors of the Console: how many there are, and each of them.
#[test]
fn the_console_is_in_the_colors_of_the_theme_picked() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.console.get"]);
    page_open(&root, cx, &hub);
    tell(
        &root,
        cx,
        state(json!([{"id": "t1", "url": PAGE, "title": "", "errors": 1}]), "t1"),
    );
    click(&root, cx, "browser-console-button");
    let asked = hub();
    tell(
        &root,
        cx,
        json!({"type": "browser.console", "view": "v1", "requestId": asked["requestId"], "tab": "t1",
            "entries": [{"level": "error", "text": "一つ目", "at": 1}]}),
    );
    let entry = Entry {
        level: Level::Error,
        text: "一つ目".into(),
        source: None,
    };
    for theme in BuiltinTheme::ALL {
        cx.update(|_, cx| theme::draw_with(&theme.values(), cx));
        redraw(&root, cx);
        let count = painted_at(cx, "browser-console-count");
        let ground = painted(DESTRUCTIVE());
        assert!(
            count.iter().any(|b| b.ground == ground),
            "{theme:?}: how many: {count:?}"
        );
        let row = painted_at(cx, "browser-console-entry-0");
        // The line over it is painted as a box in its color, masked to that side: the row has no round corners.
        let (ground, line) = (painted(alpha(DESTRUCTIVE(), 0x0f)), painted(alpha(border(), 0x66)));
        assert!(
            row.iter().any(|b| b.ground == ground) && row.iter().any(|b| b.ground == line),
            "{theme:?}: an error: {row:?}"
        );
        let written = [
            console::error_count(1).text_style().color,
            console::render_entry(0, &entry).text_style().color,
        ];
        assert_eq!(
            written,
            [Some(BACKGROUND().into()), Some(DESTRUCTIVE().into())],
            "{theme:?}"
        );
    }
}
