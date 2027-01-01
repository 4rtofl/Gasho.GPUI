// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The controls of an open session the keys come to, besides those in its conversation and the buttons of its message
//! box: the cards of what is asked, what is over the box, its pages, and the image open over the whole window.

use gasho_gpui::media_controller::Outcome;
use gasho_gpui::turns::MAX_TICKS;
use gpui::{Entity, Image, ImageFormat, Modifiers, MouseButton, TestAppContext, VisualTestContext, point, px};
use serde_json::{Value, json};

use super::super::anim::set_motion_reduced;
use super::super::focus_ring::focus_visible;
use super::super::tests::bmp;
use super::super::{Detail, INPUT, PAGE_QUERY, Page, Popover, Root, Screen, SkillInfo};
use super::session_tests::{
    at, hub, press_and_let_go, redraw, rings, round_from_the_box, session, settle, tab, tab_to, tab_until,
};

/// The session s1 with what `state` says of it.
fn change(root: &Entity<Root>, cx: &mut VisualTestContext, state: Value) {
    let mut s1 = json!({"sessionId": "s1", "cwd": "/repo", "status": "idle", "managed": true});
    let Value::Object(state) = state else {
        panic!("expected an object of the session's state");
    };
    s1.as_object_mut().unwrap().extend(state);
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            panic!("expected connected screen");
        };
        live.machines.list = serde_json::from_value(json!([{
            "id": "m1", "name": "box", "connected": true, "canCancelInput": true, "sessions": [s1]
        }]))
        .unwrap();
        root.sync_forms(cx);
    });
    redraw(root, cx);
}

/// The conversation in pages, of `turns`.
fn in_pages(root: &Entity<Root>, cx: &mut VisualTestContext, turns: Value) {
    root.update(cx, |root, _| {
        root.detail_mut().unwrap().transcript_mut().turns = serde_json::from_value(turns).unwrap();
    });
    redraw(root, cx);
}

fn detail<T>(root: &Entity<Root>, cx: &mut VisualTestContext, read: impl FnOnce(&Detail) -> T) -> T {
    root.read_with(cx, |root, _| read(root.detail_ref().expect("the session is open")))
}

/// How many answers were sent.
fn answers(root: &Entity<Root>, cx: &mut VisualTestContext) -> usize {
    detail(root, cx, |detail| detail.answers.len())
}

fn message_box() -> String {
    format!("input {INPUT}")
}

/// Where Tab goes until it comes again to where it went first.
fn round(root: &Entity<Root>, cx: &mut VisualTestContext) -> Vec<String> {
    let mut gone: Vec<String> = Vec::new();
    for _ in 0..100 {
        tab(root, cx, false);
        let now = at(root, cx);
        if gone.first() == Some(&now) {
            return gone;
        }
        gone.push(now);
    }
    panic!("Tab did not come round: {gone:?}");
}

/// The controls around the conversation among where Tab went, but the button to the latest and the pill of the messages
/// sent: they show by how much of the conversation is in view, which Tab scrolls.
fn over(gone: &[String]) -> Vec<&str> {
    gone.iter()
        .filter_map(|at| at.strip_prefix("over:"))
        .filter(|id| !["to-latest", "sent-prompts"].contains(id))
        .collect()
}

fn bash(id: &str) -> Value {
    json!({"id": id, "toolName": "Bash", "input": "{\"command\":\"ls\"}", "summary": "ls", "always": "Bash(ls:*)"})
}

/// Three instructions and their replies, the first of which asks what the second answers.
fn entries() -> Value {
    let said = |uuid: &str, role: &str, text: &str| json!({"uuid": uuid, "role": role, "blocks": [{"type": "text", "text": text}]});
    json!([
        said("e0", "user", "直して"),
        said("a0", "assistant", "A と B のどちらにしますか？"),
        said("e1", "user", "A で"),
        said("a1", "assistant", "A にしました。"),
        said("e2", "user", "試験も"),
        said("a2", "assistant", "足しました。")
    ])
}

fn turns() -> Value {
    json!([
        {"index": 0, "uuid": "e0", "prompt": "直して", "title": {"text": "どちらにするか", "state": "ask", "by": "haiku"}},
        {"index": 2, "uuid": "e1", "prompt": "A で"},
        {"index": 4, "uuid": "e2", "prompt": "試験も"}
    ])
}

/// The place of the page shown, of the three.
fn page(root: &Entity<Root>, cx: &mut VisualTestContext) -> usize {
    detail(root, cx, |detail| detail.paging.current(3))
}

// gasho-web's permission card (`permission-card.tsx`): 「入力」 is a `<summary>` and the rest `<button>`s, which Tab goes
// through in order. Enter or Space gives the answer of the one it is at, once.
#[gpui::test]
fn tab_goes_through_a_permission_s_buttons_and_a_key_gives_the_answer_of_the_one_it_is_at(app: &mut TestAppContext) {
    for (button, key, decision) in [
        ("over:allow-p1", "enter", "allow"),
        ("over:always-p1", "space", "always"),
        ("over:deny-p1", "enter", "deny"),
    ] {
        let (root, cx) = session(app, true, entries(), json!([]));
        let next = hub(&root, cx, &["permission.answer"]);
        change(
            &root,
            cx,
            json!({"status": "waiting", "permissionRequests": [bash("p1")]}),
        );
        in_pages(&root, cx, turns());
        let gone = round(&root, cx);
        let card: Vec<&str> = over(&gone).into_iter().filter(|id| id.ends_with("-p1")).collect();
        assert_eq!(card, ["perm-input-p1", "allow-p1", "always-p1", "deny-p1"], "{gone:?}");

        tab_to(&root, cx, button);
        press_and_let_go(&root, cx, key);
        let wire = next();
        assert_eq!(wire["permissionId"], "p1");
        assert_eq!(wire["decision"], decision, "{key} on {button}");
        assert_eq!(answers(&root, cx), 1);
    }
}

// A key answers nothing while no button of the card has the focus: with the keys on the window, in the message box, or
// on 「入力」, which only unfolds what the tool is given.
#[gpui::test]
fn enter_and_space_answer_nothing_while_no_button_of_the_card_has_the_focus(app: &mut TestAppContext) {
    let (root, cx) = session(app, true, entries(), json!([bash("p1")]));
    let _next = hub(&root, cx, &["permission.answer"]);
    redraw(&root, cx);
    assert_eq!(at(&root, cx), message_box());
    for key in ["enter", "space"] {
        press_and_let_go(&root, cx, key);
        assert_eq!(answers(&root, cx), 0, "{key} in the message box");
    }
    tab_to(&root, cx, "over:perm-input-p1");
    press_and_let_go(&root, cx, "enter");
    assert!(detail(&root, cx, |detail| detail.toggled.contains("perm-input-p1")));
    assert_eq!(answers(&root, cx), 0);

    // On the pages, the window has the keys for the card over the message box, once the space written there is gone.
    root.update(cx, |root, cx| {
        root.message_box(cx).update(cx, |input, cx| input.set_text("", cx))
    });
    in_pages(&root, cx, turns());
    let window = root.read_with(cx, |root, _| root.focus.clone());
    cx.update(|w, cx| w.focus(&window, cx));
    redraw(&root, cx);
    assert_eq!(at(&root, cx), "the window's");
    for key in ["enter", "space"] {
        press_and_let_go(&root, cx, key);
        assert_eq!(answers(&root, cx), 0, "{key} on the window");
    }
}

// A card over the pages' message box leaves the keys to the window: Tab goes on from there to the card, not from the top
// of the page, and then to the box.
#[gpui::test]
fn tab_goes_on_from_the_window_s_keys_to_the_card_over_the_message_box(app: &mut TestAppContext) {
    let (root, cx) = session(app, true, entries(), json!([bash("p1")]));
    in_pages(&root, cx, turns());
    let window = root.read_with(cx, |root, _| root.focus.clone());
    cx.update(|w, cx| w.focus(&window, cx));
    redraw(&root, cx);
    let gone = round(&root, cx);
    assert!(gone[0].starts_with("over:"), "{gone:?}");
    let allow = gone.iter().position(|at| at == "over:allow-p1");
    let sidebar = gone.iter().position(|at| at.starts_with("sidebar:"));
    let field = gone.iter().position(|at| *at == message_box());
    assert!(allow.is_some() && allow < field && field < sidebar, "{gone:?}");
}

// The button an answer was given by gives up the focus as it can no longer be pressed, as a browser's `disabled` one
// does: Enter again does not answer the request that comes in its place.
#[gpui::test]
fn enter_again_does_not_answer_the_request_that_takes_the_answered_one_s_place(app: &mut TestAppContext) {
    let (root, cx) = session(app, true, entries(), json!([]));
    let next = hub(&root, cx, &["permission.answer"]);
    let asking = |requests: Value| json!({"status": "waiting", "permissionRequests": requests});
    change(&root, cx, asking(json!([bash("p1"), bash("p2")])));
    tab_to(&root, cx, "over:allow-p1");
    press_and_let_go(&root, cx, "enter");
    assert_eq!(next()["permissionId"], "p1");
    settle(&root, cx);
    assert_eq!(at(&root, cx), message_box(), "given up");
    let gone = round(&root, cx);
    let held: Vec<&str> = over(&gone).into_iter().filter(|id| id.ends_with("-p1")).collect();
    assert_eq!(held, ["perm-input-p1"], "none that cannot be pressed: {gone:?}");

    change(&root, cx, asking(json!([bash("p2")])));
    settle(&root, cx);
    press_and_let_go(&root, cx, "enter");
    assert!(!detail(&root, cx, |detail| detail.answers.contains_key("p2")));
}

// gasho-web's `disabled` while the working server is offline: Tab passes the card's buttons by.
#[gpui::test]
fn tab_passes_the_buttons_that_cannot_be_pressed(app: &mut TestAppContext) {
    let plan = json!({"id": "p2", "toolName": "ExitPlanMode", "input": "{}", "plan": "# 計画"});
    let (root, cx) = session(app, true, entries(), json!([bash("p1"), plan]));
    let gone = round(&root, cx);
    assert!(over(&gone).contains(&"allow-p1"), "{gone:?}");
    assert!(over(&gone).contains(&"plan-auto-p2"), "{gone:?}");
    root.update(cx, |root, _| {
        let Screen::Connected(live) = &mut root.screen else {
            panic!("expected connected screen");
        };
        live.machines.list[0].connected = false;
    });
    settle(&root, cx);
    let gone = round(&root, cx);
    assert_eq!(over(&gone), ["perm-input-p1"], "{gone:?}");
}

// The keys 1, 2 and 3 answer for the card over the pages' message box, not while the box has the focus: once back in it
// from the card's buttons, they write.
#[gpui::test]
fn back_in_the_message_box_from_the_card_the_digits_are_written(app: &mut TestAppContext) {
    let written = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        root.read_with(cx, |root, cx| root.message_box(cx).read(cx).text().to_owned())
    };
    let (root, cx) = session(app, true, entries(), json!([bash("p1")]));
    let _next = hub(&root, cx, &["permission.answer"]);
    tab_to(&root, cx, "over:allow-p1");
    tab_to(&root, cx, &message_box());
    cx.simulate_input("123");
    redraw(&root, cx);
    assert_eq!(written(&root, cx), "123");
    assert_eq!(answers(&root, cx), 0);

    // On the pages too.
    in_pages(&root, cx, turns());
    tab_to(&root, cx, "over:allow-p1");
    tab_to(&root, cx, &message_box());
    cx.simulate_input("123");
    redraw(&root, cx);
    assert_eq!(written(&root, cx), "123123");
    assert_eq!(answers(&root, cx), 0);
}

// gasho-web's plan card: its four buttons; the field of what to change takes the focus as it opens, and Tab goes on to
// 「送る」 once something is written and 「戻る」, which gives the focus back to the button that opened it.
#[gpui::test]
fn tab_goes_through_a_plan_s_buttons_and_through_the_field_of_what_to_change(app: &mut TestAppContext) {
    let plan = json!({"id": "p1", "toolName": "ExitPlanMode", "input": "{}", "plan": "# 計画"});
    let (root, cx) = session(app, true, entries(), json!([plan]));
    let next = hub(&root, cx, &["permission.answer"]);
    let gone = round(&root, cx);
    assert_eq!(
        over(&gone),
        ["plan-auto-p1", "plan-default-p1", "revise-p1", "plan-stop-p1"],
        "{gone:?}"
    );

    tab_to(&root, cx, "over:revise-p1");
    press_and_let_go(&root, cx, "enter");
    assert_eq!(at(&root, cx), "form:p1");
    tab(&root, cx, false);
    assert_eq!(at(&root, cx), "over:plan-back-p1", "nothing to send yet");
    tab(&root, cx, true);
    assert_eq!(at(&root, cx), "form:p1");
    cx.simulate_input("abc");
    redraw(&root, cx);
    tab(&root, cx, false);
    assert_eq!(at(&root, cx), "over:plan-send-p1");
    tab(&root, cx, false);
    assert_eq!(at(&root, cx), "over:plan-back-p1");
    press_and_let_go(&root, cx, "enter");
    settle(&root, cx);
    assert_eq!(at(&root, cx), "over:revise-p1", "back on the button that opened it");

    tab_to(&root, cx, "over:plan-default-p1");
    press_and_let_go(&root, cx, "enter");
    let wire = next();
    assert_eq!(wire["decision"], "allow");
    assert_eq!(wire["mode"], "default");
    assert_eq!(answers(&root, cx), 1);
}

// gasho-web's `ScreenCard`, of the trial feature senju: 「許可」 and 「今後も許可」, then 「断る」, which opens the field of
// why, with a 「断る」 that refuses and 「戻る」.
#[cfg(feature = "canary")]
#[gpui::test]
fn tab_goes_through_the_buttons_of_a_question_of_a_screen_tool(app: &mut TestAppContext) {
    let ask = json!({
        "id": "p1", "toolName": "mcp__gasho__screenshot", "input": "{}", "summary": "DELL-PC",
        "always": "このセッションのあいだ、画面を見る",
        "screen": {"device": "d1", "deviceName": "DELL-PC", "level": "view"}
    });
    for (button, decision) in [("over:screen-allow-p1", "allow"), ("over:screen-refuse-p1", "deny")] {
        let (root, cx) = session(app, true, entries(), json!([ask.clone()]));
        let next = hub(&root, cx, &["permission.answer"]);
        let gone = round(&root, cx);
        assert_eq!(
            over(&gone),
            ["screen-allow-p1", "screen-always-p1", "revise-p1"],
            "{gone:?}"
        );
        tab_to(&root, cx, "over:revise-p1");
        press_and_let_go(&root, cx, "enter");
        assert_eq!(at(&root, cx), "form:p1");
        if decision == "allow" {
            tab_to(&root, cx, "over:screen-back-p1");
            press_and_let_go(&root, cx, "enter");
            settle(&root, cx);
            assert_eq!(at(&root, cx), "over:revise-p1");
        }
        tab_to(&root, cx, button);
        press_and_let_go(&root, cx, "enter");
        assert_eq!(next()["decision"], decision);
        assert_eq!(answers(&root, cx), 1);
    }
}

// 4rtofl/Gasho.Epic#1847: the cards are over what covers the end of the conversation, which keeps what is pressed there
// from the element the window draws first.
#[gpui::test]
fn an_answer_pressed_with_the_pointer_after_typing_has_no_ring(app: &mut TestAppContext) {
    let asked = json!([{"id": "p1", "toolName": "AskUserQuestion", "input": "{}", "questions": [
        {"question": "どちら？", "options": [{"label": "A"}, {"label": "B"}]}
    ]}]);
    let (root, cx) = session(app, true, json!([]), asked);
    let message = root.read_with(cx, |root, cx| root.focus(INPUT, cx));
    cx.update(|window, cx| window.focus(&message, cx));
    redraw(&root, cx);
    cx.simulate_keystrokes("x");

    let answer = cx.debug_bounds("option-0-1").expect("the second answer");
    cx.simulate_click(answer.center(), Modifiers::none());
    redraw(&root, cx);
    assert_eq!(at(&root, cx), "question:option 0 1", "the press gave it the focus");
    assert_eq!(rings(&root, cx).0, 0, "pressed with the pointer");

    tab_to(&root, cx, "question:answer");
    assert!(rings(&root, cx).0 > 0, "Tab brought the focus there");
}

// gasho-web's `TerminalAnswerCard`: 「公式アプリで開く」 is a link, which Enter follows.
#[gpui::test]
fn enter_follows_the_link_to_the_official_app(app: &mut TestAppContext) {
    let (root, cx) = session(app, true, entries(), json!([]));
    change(
        &root,
        cx,
        json!({"status": "waiting", "bridgeSessionId": "br1", "permissionRequests": [
            {"id": "p1", "toolName": "Bash", "input": "{}", "unanswerable": "expired"}
        ]}),
    );
    tab_to(&root, cx, "over:open-official-app-p1");
    assert_eq!(cx.opened_url(), None);
    press_and_let_go(&root, cx, "enter");
    assert_eq!(cx.opened_url().as_deref(), Some("https://claude.ai/code/br1"));
}

// gasho-web's `WaitingInputs` and `HibernationNotice`: 「取り消す」 and 「もう一度再開」 are `<button>`s.
#[gpui::test]
fn tab_comes_to_what_takes_an_input_back_and_to_what_resumes_the_session(app: &mut TestAppContext) {
    let (root, cx) = session(app, true, entries(), json!([]));
    let next = hub(&root, cx, &["session.cancelInput", "session.wake"]);
    change(
        &root,
        cx,
        json!({"status": "busy", "queuedInputs": [
            {"id": "q1", "text": "あとで", "next": true}, {"id": "q2", "text": "それと", "next": true}
        ]}),
    );
    in_pages(&root, cx, turns());
    tab_to(&root, cx, "over:cancel-input-q2");
    press_and_let_go(&root, cx, "enter");
    let wire = next();
    assert_eq!(wire["type"], "session.cancelInput");
    assert_eq!(wire["inputId"], "q2");

    change(
        &root,
        cx,
        json!({"hibernation": "hibernated", "resumeError": "起動できません"}),
    );
    tab_to(&root, cx, "over:wake");
    press_and_let_go(&root, cx, "enter");
    assert_eq!(next()["type"], "session.wake");
}

/// One instruction and a reply longer than the window.
fn long() -> Value {
    let lines: Vec<String> = (0..200).map(|i| format!("{i} 行目")).collect();
    json!([
        {"uuid": "e0", "role": "user", "blocks": [{"type": "text", "text": "直して"}]},
        {"uuid": "a0", "role": "assistant", "blocks": [{"type": "text", "text": lines.join("\n\n")}]}
    ])
}

// gasho-web's 「最新の発言へ」 is a `<button>` over the message box, there only while the conversation is not at its end.
#[gpui::test]
fn enter_goes_to_the_latest_message_and_the_button_gives_up_the_focus_as_it_goes(app: &mut TestAppContext) {
    let (root, cx) = session(app, true, long(), json!([]));
    cx.update(|_, cx| set_motion_reduced(cx, true));
    root.update(cx, |root, _| {
        root.detail_mut().unwrap().scroll.set_offset(point(px(0.), px(0.)));
    });
    settle(&root, cx);
    assert!(!detail(&root, cx, Detail::near_end));
    tab(&root, cx, true);
    assert_eq!(at(&root, cx), "over:to-latest");
    press_and_let_go(&root, cx, "enter");
    settle(&root, cx);
    assert!(detail(&root, cx, Detail::near_end));
    assert_eq!(at(&root, cx), message_box());
    tab(&root, cx, true);
    assert_ne!(at(&root, cx), "over:to-latest", "gone from before the box");
}

// gasho-web's `PageControls`: ‹ ›, each tick and 「一覧」 are `<button>`s, › `disabled` on the latest page and ‹ on the
// first. Enter turns to the page, and the button that turned to the last there is gives up the focus.
#[gpui::test]
fn tab_goes_through_the_pages_controls_and_enter_turns_to_the_page(app: &mut TestAppContext) {
    let (root, cx) = session(app, true, entries(), json!([]));
    in_pages(&root, cx, turns());
    let gone = round_from_the_box(&root, cx, false);
    assert_eq!(
        over(&gone),
        ["page-prev", "tick-0", "tick-1", "tick-2", "turn-list-toggle"],
        "{gone:?}"
    );

    tab_to(&root, cx, "over:page-prev");
    press_and_let_go(&root, cx, "enter");
    settle(&root, cx);
    assert_eq!(page(&root, cx), 1);
    assert_eq!(at(&root, cx), "over:page-prev");
    press_and_let_go(&root, cx, "enter");
    settle(&root, cx);
    assert_eq!(page(&root, cx), 0);
    assert_eq!(at(&root, cx), message_box(), "‹ goes no further");

    tab_to(&root, cx, "over:page-next");
    press_and_let_go(&root, cx, "space");
    assert_eq!(page(&root, cx), 1);
    tab_to(&root, cx, "over:tick-0");
    press_and_let_go(&root, cx, "enter");
    assert_eq!(page(&root, cx), 0);
    assert_eq!(at(&root, cx), "over:tick-0");

    // 「最新に戻る」, over the page.
    tab_to(&root, cx, "over:page-latest");
    press_and_let_go(&root, cx, "enter");
    settle(&root, cx);
    assert_eq!(page(&root, cx), 2);
}

// gasho-web's `TurnList`: its field takes the focus as it opens, and its rows are `<button>`s after it, newest first.
#[gpui::test]
fn enter_opens_the_list_of_the_turns_and_the_row_tab_comes_to(app: &mut TestAppContext) {
    let (root, cx) = session(app, true, entries(), json!([]));
    in_pages(&root, cx, turns());
    tab_to(&root, cx, "over:turn-list-toggle");
    press_and_let_go(&root, cx, "enter");
    assert!(root.read_with(cx, |root, _| root.turn_list_open()));
    assert_eq!(at(&root, cx), format!("input {PAGE_QUERY}"));
    tab(&root, cx, false);
    assert_eq!(at(&root, cx), "over:turn-row-2");
    tab(&root, cx, false);
    assert_eq!(at(&root, cx), "over:turn-row-1");
    press_and_let_go(&root, cx, "enter");
    settle(&root, cx);
    assert_eq!(page(&root, cx), 1);
    assert!(!root.read_with(cx, |root, _| root.turn_list_open()));
}

// 「前の N 件」, before the ticks, opens the list.
#[gpui::test]
fn enter_on_the_turns_before_the_ticks_opens_the_list(app: &mut TestAppContext) {
    let (root, cx) = session(app, true, entries(), json!([]));
    let last = MAX_TICKS + 1;
    let many: Vec<Value> = (0..=last)
        .map(|i| json!({"index": if i == last { 4 } else { 0 }, "uuid": format!("t{i}"), "prompt": format!("{i}")}))
        .collect();
    in_pages(&root, cx, json!(many));
    tab_to(&root, cx, "over:page-prev");
    tab(&root, cx, false);
    assert_eq!(at(&root, cx), "over:ticks-more");
    press_and_let_go(&root, cx, "enter");
    assert!(root.read_with(cx, |root, _| root.turn_list_open()));
}

// gasho-web's links between a turn that asks and the one that answers it, on each one's page.
#[gpui::test]
fn enter_goes_between_a_question_and_its_answer(app: &mut TestAppContext) {
    let (root, cx) = session(app, true, entries(), json!([]));
    in_pages(&root, cx, turns());
    root.update(cx, |root, cx| root.go_page(1, cx));
    redraw(&root, cx);
    tab_to(&root, cx, "session:page-asked-1");
    press_and_let_go(&root, cx, "enter");
    settle(&root, cx);
    assert_eq!(page(&root, cx), 0);
    tab_to(&root, cx, "session:page-answer-0");
    press_and_let_go(&root, cx, "enter");
    settle(&root, cx);
    assert_eq!(page(&root, cx), 1);
    assert_eq!(at(&root, cx), message_box(), "the link went with its page");
}

// gasho-web's `UsedSkills`: each skill is a `<button>`, which opens what it does.
#[gpui::test]
fn enter_opens_what_a_skill_used_does(app: &mut TestAppContext) {
    let said = json!([
        {"uuid": "e0", "role": "user", "blocks": [{"type": "text", "text": "読んで"}]},
        {"uuid": "a0", "role": "assistant", "blocks": [
            {"type": "tool_use", "name": "Skill", "input": "{\"skill\":\"pdf\",\"args\":\"a.pdf\"}"}
        ]},
        {"uuid": "a1", "role": "assistant", "blocks": [{"type": "text", "text": "読みました。"}]}
    ]);
    let (root, cx) = session(app, true, said, json!([]));
    root.update(cx, |root, _| {
        root.detail_mut().unwrap().skills = Some(vec![SkillInfo {
            name: "pdf".into(),
            description: Some("PDF を読む".into()),
        }]);
    });
    in_pages(&root, cx, json!([{"index": 0, "uuid": "e0", "prompt": "読んで"}]));
    assert!(cx.debug_bounds("used-skill-details").is_none());
    tab_to(&root, cx, "session:used-skill-0-0");
    press_and_let_go(&root, cx, "enter");
    assert!(cx.debug_bounds("used-skill-details").is_some());
}

// 「もう一度」, on a page whose entries could not be read.
#[gpui::test]
fn enter_reads_again_the_page_that_could_not_be_read(app: &mut TestAppContext) {
    let (root, cx) = session(app, true, entries(), json!([]));
    let _next = hub(&root, cx, &["transcript.get"]);
    root.update(cx, |root, _| {
        let detail = root.detail_mut().unwrap();
        detail.transcript_mut().start = 6;
        detail.set_not_read(Page::Older, "切れました");
    });
    in_pages(
        &root,
        cx,
        json!([{"index": 0, "uuid": "x0", "prompt": "前"}, {"index": 6, "uuid": "e0", "prompt": "直して"}]),
    );
    root.update(cx, |root, cx| root.go_page(0, cx));
    redraw(&root, cx);
    tab_to(&root, cx, "session:page-retry-0");
    press_and_let_go(&root, cx, "enter");
    assert!(detail(&root, cx, |detail| detail.not_read(Page::Older).is_none()));
}

/// The image at `path`, read.
fn read_image(root: &Entity<Root>, cx: &mut VisualTestContext, path: &str) {
    root.update(cx, |root, cx| {
        let image = Image::from_bytes(ImageFormat::Bmp, bmp(40, 30))
            .to_image_data(cx.svg_renderer())
            .unwrap();
        let media = &mut root.detail_mut().unwrap().media;
        media.put(path, Outcome::Loaded(image));
    });
    redraw(root, cx);
}

// gasho-web's `Viewer` is a dialog: it takes the focus as it opens, to 「保存」, Tab goes round its controls alone, and as
// it closes the picture it was opened from has the focus again.
#[gpui::test]
fn tab_goes_round_the_open_image_s_controls_and_closed_the_picture_has_the_focus_again(app: &mut TestAppContext) {
    let files = json!([{"path": "/repo/a.bmp", "kind": "image"}, {"path": "/repo/b.bmp", "kind": "image"}]);
    let sent = json!([
        {"uuid": "e0", "role": "user", "blocks": [{"type": "text", "text": "見せて"}]},
        {"uuid": "a0", "role": "assistant", "blocks": [
            {"type": "tool_use", "id": "t1", "name": "SendUserFile", "input": "{}", "sent": {"files": files}}
        ]},
        {"uuid": "a1", "role": "assistant", "blocks": [{"type": "text", "text": "送りました。"}]}
    ]);
    let (root, cx) = session(app, true, sent, json!([]));
    read_image(&root, cx, "/repo/a.bmp");
    read_image(&root, cx, "/repo/b.bmp");
    let picture = tab_until(&root, cx, |at| at.starts_with("session:picture-"));
    press_and_let_go(&root, cx, "enter");
    settle(&root, cx);
    assert_eq!(at(&root, cx), "viewer:save", "the first of its controls");
    for control in ["viewer:close", "viewer:previous", "viewer:next", "viewer:save"] {
        tab(&root, cx, false);
        assert_eq!(at(&root, cx), control);
    }
    tab(&root, cx, true);
    assert_eq!(at(&root, cx), "viewer:next");

    let shown = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        detail(root, cx, |detail| detail.viewer.as_ref().map(|viewer| viewer.index))
    };
    assert_eq!(shown(&root, cx), Some(0));
    press_and_let_go(&root, cx, "enter");
    assert_eq!(shown(&root, cx), Some(1));
    assert_eq!(at(&root, cx), "viewer:next");
    tab(&root, cx, true);
    press_and_let_go(&root, cx, "space");
    assert_eq!(shown(&root, cx), Some(0), "previous");

    tab_to(&root, cx, "viewer:save");
    press_and_let_go(&root, cx, "enter");
    assert!(cx.did_prompt_for_new_path(), "where to save it is asked");
    assert_eq!(at(&root, cx), "viewer:save");

    tab_to(&root, cx, "viewer:close");
    press_and_let_go(&root, cx, "enter");
    settle(&root, cx);
    assert_eq!(shown(&root, cx), None);
    assert_eq!(at(&root, cx), picture);

    // By Esc too.
    press_and_let_go(&root, cx, "enter");
    settle(&root, cx);
    assert_eq!(at(&root, cx), "viewer:save");
    press_and_let_go(&root, cx, "escape");
    settle(&root, cx);
    assert_eq!(shown(&root, cx), None);
    assert_eq!(at(&root, cx), picture);
}

// gasho-web's `AttachmentDialog`, of an image the person sent.
#[gpui::test]
fn an_attached_image_opened_by_enter_gives_the_focus_back_as_it_closes(app: &mut TestAppContext) {
    const PATH: &str = "/home/me/gasho/attachments/s1/20261210T123456-1-shot.png";
    let sent = json!([{"uuid": "e0", "role": "user", "blocks": [{"type": "text", "text": format!("見て\n@{PATH}")}]}]);
    let (root, cx) = session(app, true, sent, json!([]));
    read_image(&root, cx, PATH);
    let chip = tab_until(&root, cx, |at| at.starts_with("session:attachment-"));
    press_and_let_go(&root, cx, "enter");
    settle(&root, cx);
    assert!(detail(&root, cx, |detail| detail.attached.is_some()));
    assert_eq!(at(&root, cx), "viewer:close");
    for _ in 0..4 {
        tab(&root, cx, false);
        let now = at(&root, cx);
        assert!(now.starts_with("viewer:"), "{now}");
    }
    tab_to(&root, cx, "viewer:close");
    press_and_let_go(&root, cx, "enter");
    settle(&root, cx);
    assert!(detail(&root, cx, |detail| detail.attached.is_none()));
    assert_eq!(at(&root, cx), chip);
}

// 4rtofl/Gasho.Epic#1847: an image open over the window occludes it. Closed by a press beside the image, it leaves the
// ring as it did before.
#[gpui::test]
fn a_button_of_the_open_image_pressed_with_the_pointer_has_no_ring(app: &mut TestAppContext) {
    let files = json!([{"path": "/repo/a.bmp", "kind": "image"}, {"path": "/repo/b.bmp", "kind": "image"}]);
    let sent = json!([
        {"uuid": "e0", "role": "user", "blocks": [{"type": "text", "text": "見せて"}]},
        {"uuid": "a0", "role": "assistant", "blocks": [
            {"type": "tool_use", "id": "t1", "name": "SendUserFile", "input": "{}", "sent": {"files": files}}
        ]}
    ]);
    let (root, cx) = session(app, true, sent, json!([]));
    read_image(&root, cx, "/repo/a.bmp");
    read_image(&root, cx, "/repo/b.bmp");
    let picture = tab_until(&root, cx, |at| at.starts_with("session:picture-"));
    press_and_let_go(&root, cx, "enter");
    settle(&root, cx);
    assert_eq!(at(&root, cx), "viewer:save");
    assert!(rings(&root, cx).0 > 0, "opened by a key");

    let next = cx.debug_bounds("viewer-next").expect("the button to the next image");
    cx.simulate_click(next.center(), Modifiers::none());
    redraw(&root, cx);
    assert_eq!(at(&root, cx), "viewer:next", "the press gave it the focus");
    assert_eq!(rings(&root, cx).0, 0, "pressed with the pointer");

    tab(&root, cx, false);
    assert_eq!(at(&root, cx), "viewer:save");
    assert!(rings(&root, cx).0 > 0, "Tab brought the focus there");

    let shown = cx.debug_bounds("viewer-picture").expect("the image is drawn");
    let beside = point(shown.right() + px(40.), shown.center().y);
    cx.simulate_click(beside, Modifiers::none());
    settle(&root, cx);
    assert!(detail(&root, cx, |detail| detail.viewer.is_none()));
    assert_eq!(at(&root, cx), picture);
    // A picture draws its own ring, which `rings` does not count.
    let ringed = cx.update(|window, cx| {
        let focus = window.focused(cx).expect("the picture has the focus");
        focus_visible(&focus, window, cx)
    });
    assert!(ringed, "closed by a press beside the image");
}

#[gpui::test]
fn a_button_of_the_open_attached_image_pressed_with_the_pointer_has_no_ring(app: &mut TestAppContext) {
    const PATH: &str = "/home/me/gasho/attachments/s1/20261210T123456-1-shot.png";
    let sent = json!([{"uuid": "e0", "role": "user", "blocks": [{"type": "text", "text": format!("見て\n@{PATH}")}]}]);
    let (root, cx) = session(app, true, sent, json!([]));
    read_image(&root, cx, PATH);
    tab_until(&root, cx, |at| at.starts_with("session:attachment-"));
    press_and_let_go(&root, cx, "enter");
    settle(&root, cx);
    assert_eq!(at(&root, cx), "viewer:close");
    assert!(rings(&root, cx).0 > 0, "opened by a key");

    let fit = cx
        .debug_bounds("attached-viewer-fit")
        .expect("the button of the whole image");
    cx.simulate_click(fit.center(), Modifiers::none());
    redraw(&root, cx);
    assert_eq!(at(&root, cx), "viewer:fit", "the press gave it the focus");
    assert_eq!(rings(&root, cx).0, 0, "pressed with the pointer");

    tab(&root, cx, false);
    assert_eq!(at(&root, cx), "viewer:close");
    assert!(rings(&root, cx).0 > 0, "Tab brought the focus there");
}

// gasho-web's `BackgroundTasks`: 「すべて止める」 and each task's 「止める」 are `<button>`s, `disabled` while one is stopped.
// They are over the message box while no turn of the conversation shows them.
#[gpui::test]
fn enter_stops_the_background_task_whose_button_tab_comes_to(app: &mut TestAppContext) {
    let (root, cx) = session(app, true, json!([]), json!([]));
    let next = hub(&root, cx, &["session.stopTask"]);
    change(
        &root,
        cx,
        json!({"background": [
            {"id": "b1", "kind": "shell", "title": "試験を見張る", "command": "npm test"},
            {"id": "b2", "kind": "shell", "title": "ビルド", "command": "npm run build"}
        ]}),
    );
    let gone = round_from_the_box(&root, cx, false);
    assert_eq!(over(&gone), ["stop-all", "stop-task-b1", "stop-task-b2"], "{gone:?}");
    tab_to(&root, cx, "over:stop-task-b2");
    press_and_let_go(&root, cx, "enter");
    assert_eq!(next()["taskId"], "b2");
    settle(&root, cx);
    let gone = round_from_the_box(&root, cx, false);
    assert!(over(&gone).is_empty(), "while it stops: {gone:?}");

    root.update(cx, |root, _| root.detail_mut().unwrap().stopping = None);
    redraw(&root, cx);
    tab_to(&root, cx, "over:stop-all");
    press_and_let_go(&root, cx, "enter");
    let wire = next();
    assert_eq!(wire["type"], "session.stopTask");
    assert_eq!(wire.get("taskId"), None, "all of them");
}

// As a browser brings the control the focus comes to into view, in the box the tasks scroll in.
#[gpui::test]
fn tab_brings_the_stop_button_of_a_background_task_out_of_view_into_it(app: &mut TestAppContext) {
    let (root, cx) = session(app, true, json!([]), json!([]));
    let tasks: Vec<Value> = (0..8)
        .map(|i| json!({"id": format!("b{i}"), "kind": "shell", "title": "試験を見張る", "command": "npm test"}))
        .collect();
    change(&root, cx, json!({"background": tasks}));
    let in_view = |root: &Entity<Root>, cx: &mut VisualTestContext, button: &'static str| {
        redraw(root, cx);
        let list = cx.debug_bounds("background-tasks").expect("the list");
        let button = cx.debug_bounds(button).expect("the button");
        button.top() >= list.top() && button.bottom() <= list.bottom()
    };
    assert!(!in_view(&root, cx, "stop-task-7"), "more than the box shows");
    tab_to(&root, cx, "over:stop-task-b7");
    assert!(in_view(&root, cx, "stop-task-7"));
    assert!(!in_view(&root, cx, "stop-task-0"));
    tab_to(&root, cx, "over:stop-task-b0");
    assert!(in_view(&root, cx, "stop-task-0"));
}

// gasho-web's `ScrollProgressNav`, a trigger of Radix's menu: Enter opens the list at its first message, whose keys it
// then takes, and Esc closes it with the focus on the pill. Pressed by the mouse, the list has the keys at once.
#[gpui::test]
fn enter_opens_the_list_of_the_messages_sent_and_the_pill_keeps_the_focus(app: &mut TestAppContext) {
    let (root, cx) = session(app, true, long(), json!([]));
    cx.update(|_, cx| set_motion_reduced(cx, true));
    root.update(cx, |root, _| root.detail_mut().unwrap().scroll_to_bottom());
    settle(&root, cx);
    let open = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        root.read_with(cx, |root, _| root.popover == Some(Popover::SentPrompts))
    };
    tab_to(&root, cx, "over:sent-prompts");
    press_and_let_go(&root, cx, "enter");
    assert!(open(&root, cx));
    assert_eq!(at(&root, cx), "over:sent-prompts");
    assert_eq!(detail(&root, cx, |detail| detail.sent_highlight), Some(0));
    press_and_let_go(&root, cx, "escape");
    assert!(!open(&root, cx));
    assert_eq!(at(&root, cx), "over:sent-prompts");

    let pill = cx.debug_bounds("sent-prompts-pill").expect("the pill is drawn");
    cx.simulate_mouse_down(pill.center(), MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(pill.center(), MouseButton::Left, Modifiers::none());
    redraw(&root, cx);
    assert!(open(&root, cx));
    assert_eq!(at(&root, cx), "the window's");
    press_and_let_go(&root, cx, "down");
    press_and_let_go(&root, cx, "enter");
    assert!(!open(&root, cx), "picked");
}
