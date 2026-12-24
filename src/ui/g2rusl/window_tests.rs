// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The cards of G2RUSL in the window (4rtofl/Gasho.GPUI#785): each test names the condition of the issue it is for
//! (完了の条件). The texts are gasho-daemon's own (`tests/fixtures/g2rusl`). Those of 4rtofl/Gasho.GPUI#787 are in
//! `window_tests/sound.rs`, and those of 4rtofl/Gasho.GPUI#788 in `window_tests/scene.rs`.

use std::rc::Rc;
use std::time::Duration;

use gasho_gpui::config;
use gasho_gpui::state::CommandResult;
use gpui::{
    Bounds, Entity, Modifiers, MouseButton, MouseDownEvent, Pixels, Point, TestAppContext, TouchEvent, TouchId,
    TouchPhase, VisualTestContext, point, px, size,
};
use serde_json::{Value, json};

use super::card::{self, Card};
use crate::ui::anim::set_motion_reduced;
use crate::ui::parts::drawn;
use crate::ui::tab_stops::session_tests::{self as keys, at, hub, press_and_let_go, redraw, tab_until};
use crate::ui::{Root, Screen};

mod scene;
mod sound;

const BEATS: &str = include_str!("../../../tests/fixtures/g2rusl/beats.g2");
const CHECKLIST: &str = include_str!("../../../tests/fixtures/g2rusl/checklist.g2");
const CHOOSE: &str = include_str!("../../../tests/fixtures/g2rusl/choose.g2");
const ESTIMATE: &str = include_str!("../../../tests/fixtures/g2rusl/estimate.g2");
const GEAR: &str = include_str!("../../../tests/fixtures/g2rusl/gear.g2");
const HELIX: &str = include_str!("../../../tests/fixtures/g2rusl/helix.g2");
const LIVE: &str = include_str!("../../../tests/fixtures/g2rusl/live.g2");
const PARTS: &str = include_str!("../../../tests/fixtures/g2rusl/parts.g2");
const PEOPLE: &str = include_str!("../../../tests/fixtures/g2rusl/people.g2");
const RECONNECT: &str = include_str!("../../../tests/fixtures/g2rusl/reconnect.g2");
const RETRY: &str = include_str!("../../../tests/fixtures/g2rusl/retry.g2");
const SEQ: &str = include_str!("../../../tests/fixtures/g2rusl/seq.g2");
const SUN: &str = include_str!("../../../tests/fixtures/g2rusl/sun.g2");

/// A card whose button is pulled, not pressed.
const STARTS: &str = r#"state many = 3
<Card title="始める">
  <Step bind={many} label="台数" min={1} max={5} />
  <Send text={`${many} 台で始めてください。`} starts>始める</Send>
</Card>"#;

/// A card with one of each control, low enough for all to be seen.
const CONTROLS: &str = r#"state many = 3
state name = ""
state tone = "all"
state look = "line"
state plan = "A"
state on = true
state page = 2
<Card title="操作">
  <Slider bind={many} label="数" min={1} max={5} step={1} />
  <Field bind={name} label="名前" />
  <Select bind={tone} label="絞る"><Option value="all" label="すべて" /><Option value="done" label="済み" /></Select>
  <Segment bind={look} label="形"><Option value="line" label="線" /><Option value="bar" label="棒" /></Segment>
  <Choice bind={plan} label="案"><Option value="A" /><Option value="B" /></Choice>
  <Checkbox bind={on} label="出す" switch />
  <Step bind={page} label="ページ" min={1} max={5} />
  <Disclosure summary="ほか">中身</Disclosure>
  <Link href="https://example.com/">外の頁</Link>
  <Send text={`${many}、${name}、${tone}、${look}、${plan}、${page}、${on ? "出す" : ""}`}>送る</Send>
  <Reset>戻す</Reset>
</Card>"#;

/// A reply with the card of `source` between two lines, as gasho-daemon sends it.
fn reply(uuid: &str, source: &str) -> Value {
    let ticket = g2rusl::ticket(source);
    json!({"uuid": uuid, "role": "assistant", "blocks": [{
        "type": "text",
        "text": format!("前の文です。\n\n[g2:{ticket}]\n\n後の文です。"),
        "cards": [{"ticket": ticket, "source": source, "words": "描いた姿の文"}]
    }]})
}

/// A window on the session s1, whose conversation ends with the card of `source`.
fn window<'a>(app: &'a mut TestAppContext, source: &str) -> (Entity<Root>, &'a mut VisualTestContext) {
    entries(app, json!([asked(), reply("a1", source)]))
}

fn asked() -> Value {
    json!({"uuid": "u1", "role": "user", "blocks": [{"type": "text", "text": "見せて"}]})
}

fn entries(app: &mut TestAppContext, entries: Value) -> (Entity<Root>, &mut VisualTestContext) {
    card::forget();
    let (root, cx) = keys::session(app, true, entries, json!([]));
    // A card is laid out by the width it had before: the first time, by none.
    settle(&root, cx);
    (root, cx)
}

fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..3 {
        redraw(root, cx);
    }
}

fn wide(root: &Entity<Root>, cx: &mut VisualTestContext, width: f32) {
    cx.simulate_resize(size(px(width), px(900.)));
    settle(root, cx);
}

fn shown(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is not drawn"))
}

fn is_shown(cx: &mut VisualTestContext, selector: &'static str) -> bool {
    cx.debug_bounds(selector).is_some()
}

fn click(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &'static str) {
    let at = shown(cx, selector).center();
    cx.simulate_click(at, Modifiers::none());
    settle(root, cx);
}

/// The one card drawn.
fn the_card() -> Rc<Card> {
    let mut cards = card::all();
    assert_eq!(cards.len(), 1, "one card");
    cards.remove(0)
}

/// What the card shows now, in words.
fn words() -> String {
    the_card().words()
}

/// The next frame, `ms` after the last.
fn frame(cx: &mut VisualTestContext, ms: u64) {
    cx.executor().advance_clock(Duration::from_millis(ms));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
}

fn clock(name: &str) -> f64 {
    the_card().clock(name)
}

/// The answer to the last message sent from the card.
fn answer(root: &Entity<Root>, cx: &mut VisualTestContext, result: Value) {
    let result: CommandResult = serde_json::from_value(result).expect("a result");
    root.update(cx, |root, cx| {
        let sent: Vec<String> = root.resends.keys().cloned().collect();
        assert_eq!(sent.len(), 1, "one message is on its way");
        root.resend_result(&sent[0], &result, cx);
    });
    settle(root, cx);
}

// 完了の条件 1
#[test]
fn a_card_is_drawn_in_place_of_its_ticket_and_the_words_around_it_stay() {
    let mut app = TestAppContext::single();
    let (_, cx) = window(&mut app, ESTIMATE);
    let card = shown(cx, "g2-card");
    assert!(is_shown(cx, "g2-slider-prs") && is_shown(cx, "g2-value-0"));
    let body = shown(cx, "reply-card-body");
    // A line of words, and the room between, over it and under it.
    assert!(card.top() - body.top() >= px(30.), "{card:?} in {body:?}");
    assert!(body.bottom() - card.bottom() >= px(30.), "{card:?} in {body:?}");
    assert!(card.left() >= body.left() && card.right() <= body.right());
}

// 完了の条件 1: every kind of part is drawn, and none makes the window fail, on every ground.
#[test]
fn every_part_and_every_kind_of_drawing_is_drawn() {
    for source in [
        BEATS, CHECKLIST, CHOOSE, GEAR, HELIX, PARTS, PEOPLE, RECONNECT, RETRY, SEQ, SUN,
    ] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, source);
        assert!(is_shown(cx, "g2-card"), "{source}");
        for width in [500., 1400.] {
            wide(&root, cx, width);
            frame(cx, 16);
            assert!(is_shown(cx, "g2-card"), "{width}: {source}");
        }
        assert_eq!(the_card().trouble(), None, "{source}");
    }
}

// 完了の条件 2
#[test]
fn a_slider_and_an_option_change_the_card_at_once_and_ask_gasho_daemon_nothing() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, ESTIMATE);
    assert!(words().contains("今：17 時間 30 分"), "{}", words());
    let asked = root.read_with(cx, |root, _| root.next_request);
    let slider = shown(cx, "g2-slider-prs");
    // At its right end: 100.
    cx.simulate_click(point(slider.right() - px(1.), slider.center().y), Modifiers::none());
    settle(&root, cx);
    assert!(words().contains("1 日の PR の実行：100 回"), "{}", words());
    assert!(!words().contains("今：17 時間 30 分"), "{}", words());
    assert_eq!(root.read_with(cx, |root, _| root.next_request), asked, "nothing asked");
}

#[test]
fn an_option_changes_the_plot_and_what_is_pressed_in_a_drawing_the_value() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, PEOPLE);
    click(&root, cx, "g2-look-0");
    assert!(the_card().tree_json().contains("\"kind\":\"line\""));
    drop(root);

    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, SUN);
    // Still, so that the planet stays where it is pressed.
    click(&root, cx, "g2-moving");
    assert!(words().contains("1 周：365 日"), "{}", words());
    click(&root, cx, "g2-press-pick-4");
    assert!(words().contains("1 周：4,333 日"), "{}", words());
}

// 完了の条件 3 と 4
#[test]
fn what_is_picked_is_sent_as_the_card_says_it_and_the_card_is_done_with() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, CHOOSE);
    let next = hub(&root, cx, &["session.input"]);
    settle(&root, cx);

    // 4: while `when` is not met, a press sends nothing.
    click(&root, cx, "g2-send");
    assert!(!the_card().is_sent());
    assert!(!is_shown(cx, "g2-send-text"));

    click(&root, cx, "g2-plan-1");
    assert!(is_shown(cx, "g2-send-text"), "the words are shown before they are sent");
    click(&root, cx, "g2-send");
    let sent = next();
    assert_eq!(
        (&sent["machine"], &sent["sessionId"], &sent["text"]),
        (&json!("m1"), &json!("s1"), &json!("案 B で進めてください。"))
    );
    assert!(the_card().is_sent());
    assert!(is_shown(cx, "g2-sent"), "「送りました」");
    // Nothing of it can be worked any more.
    click(&root, cx, "g2-plan-0");
    assert!(
        words().contains("B 見出しをそろえてから出す：1〜2 日。WIT の部品を足す（今の選択）"),
        "{}",
        words()
    );
    assert!(!is_shown(cx, "g2-send"));
    click(&root, cx, "g2-sent");
    assert_eq!(root.read_with(cx, |root, _| root.resends.len()), 1, "sent once");
    answer(&root, cx, json!({"ok": true}));
    assert!(the_card().is_sent());
}

// 完了の条件 3: refused, the card can be sent from again, and says why.
#[test]
fn a_message_that_was_not_sent_gives_the_card_back() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, CHOOSE);
    click(&root, cx, "g2-plan-0");
    click(&root, cx, "g2-send");
    assert!(!the_card().is_sent(), "not connected");
    assert!(is_shown(cx, "g2-error"));

    let next = hub(&root, cx, &["session.input"]);
    settle(&root, cx);
    click(&root, cx, "g2-send");
    assert_eq!(next()["text"], "案 A で進めてください。");
    assert!(the_card().is_sent());
    assert!(!is_shown(cx, "g2-error"));
    answer(&root, cx, json!({"ok": false, "error": "忙しい"}));
    assert!(!the_card().is_sent());
    assert!(is_shown(cx, "g2-error"));
}

// 完了の条件 3: the values go with the app, but not that it was sent, so that work is not started twice.
#[test]
fn a_card_sent_from_stays_sent_once_the_app_starts_again() {
    let path = crate::ui::test_hub::temp_dir("g2rusl-sent").join("gpui-canary.json");
    std::fs::write(&path, r#"{"server": "http://127.0.0.1:7742"}"#).expect("the settings");
    {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, CHOOSE);
        root.update(cx, |root, _| root.path = Ok(path.clone()));
        let next = hub(&root, cx, &["session.input"]);
        settle(&root, cx);
        click(&root, cx, "g2-plan-0");
        click(&root, cx, "g2-send");
        next();
        assert!(
            config::load(&path).unwrap().unwrap().sent_cards.is_empty(),
            "not known yet"
        );
        answer(&root, cx, json!({"ok": true}));
    }
    let saved = config::load(&path).unwrap().unwrap().sent_cards;
    assert_eq!(saved.len(), 1);

    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, CHOOSE);
    assert!(!the_card().is_sent(), "of the app as it was");
    card::forget();
    card::remember(&saved);
    settle(&root, cx);
    assert!(the_card().is_sent());
    assert!(is_shown(cx, "g2-sent"));
    assert!(!words().contains("今の選択"), "the values are the first ones");
}

/// The mouse held on the handle of what is pulled, and moved by `part` of its way.
fn pull(root: &Entity<Root>, cx: &mut VisualTestContext, part: f32) {
    let track = shown(cx, "g2-pull");
    let from = point(track.left() + px(6. + 22.), track.center().y);
    let way = track.size.width - px(56.);
    cx.simulate_mouse_move(from, None, Modifiers::none());
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    for step in 1..=4 {
        let to = point(from.x + way * part * (step as f32 / 4.), from.y);
        cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    }
    let to = point(from.x + way * part, from.y);
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    settle(root, cx);
    // Let go, it takes its time to its end.
    for _ in 0..60 {
        frame(cx, 16);
    }
}

// 完了の条件 5
#[test]
fn what_starts_work_is_pulled_to_its_end_or_sent_with_enter() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, STARTS);
    let next = hub(&root, cx, &["session.input"]);
    settle(&root, cx);
    pull(&root, cx, 0.7);
    assert!(!the_card().is_sent(), "let go before its end, it goes back");
    pull(&root, cx, 0.97);
    assert_eq!(next()["text"], "3 台で始めてください。");
    assert!(the_card().is_sent());
    drop(root);

    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, STARTS);
    let next = hub(&root, cx, &["session.input"]);
    settle(&root, cx);
    tab_until(&root, cx, |at| at.ends_with("g2-send"));
    press_and_let_go(&root, cx, "enter");
    assert_eq!(next()["text"], "3 台で始めてください。");
}

/// A finger put down at `from`, moved by `by`, and lifted, or taken by the system (`Cancelled`), as `end` says.
fn finger(root: &Entity<Root>, cx: &mut VisualTestContext, from: Point<Pixels>, by: Point<Pixels>, end: TouchPhase) {
    let touch = |cx: &mut VisualTestContext, phase: TouchPhase, part: f32| {
        cx.simulate_event(TouchEvent {
            id: TouchId(1),
            phase,
            position: point(from.x + by.x * part, from.y + by.y * part),
            predicted_position: None,
            force: None,
        });
    };
    touch(cx, TouchPhase::Started, 0.);
    for step in 1..=4 {
        touch(cx, TouchPhase::Moved, step as f32 / 4.);
    }
    touch(cx, end, 1.);
    settle(root, cx);
    for _ in 0..60 {
        frame(cx, 16);
    }
}

/// The middle of the handle of what is pulled, at its start, and how far it goes.
fn handle(cx: &mut VisualTestContext) -> (Point<Pixels>, Pixels) {
    let track = shown(cx, "g2-pull");
    (
        point(track.left() + px(6. + 22.), track.center().y),
        track.size.width - px(56.),
    )
}

/// The card of `source` in a conversation that goes on far over it and under it, shown whole.
fn among_much<'a>(app: &'a mut TestAppContext, source: &str) -> (Entity<Root>, &'a mut VisualTestContext) {
    let much = |uuid: &str| {
        let text = "一つの段落。\n\n".repeat(60);
        json!({"uuid": uuid, "role": "assistant", "blocks": [{"type": "text", "text": text}]})
    };
    entries(app, json!([asked(), much("a0"), reply("a1", source), much("a2")]))
}

/// How far down the conversation is.
fn offset(root: &Entity<Root>, cx: &mut VisualTestContext) -> Pixels {
    root.read_with(cx, |root, _| root.detail_ref().expect("open").scroll.offset().y)
}

/// Scrolls the conversation until the middle of `selector` is `y` down the window.
#[track_caller]
fn bring(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &'static str, y: Pixels) {
    let by = y - shown(cx, selector).center().y;
    root.read_with(cx, |root, _| {
        let scroll = &root.detail_ref().expect("open").scroll;
        scroll.set_offset(point(px(0.), scroll.offset().y + by));
    });
    settle(root, cx);
    let at = shown(cx, selector).center().y;
    assert!((at - y).abs() < px(1.), "{selector} is {at:?} down, not {y:?}");
}

// 完了の条件 5: where the app is worked by touch, as on the page of the iPhone.
#[test]
fn what_starts_work_is_pulled_to_its_end_with_a_finger() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, STARTS);
    let next = hub(&root, cx, &["session.input"]);
    settle(&root, cx);
    let (from, way) = handle(cx);
    finger(&root, cx, from, point(way * 0.7, px(0.)), TouchPhase::Ended);
    assert!(!the_card().is_sent(), "lifted before its end, it goes back");
    finger(&root, cx, from, point(way * 0.97, px(0.)), TouchPhase::Cancelled);
    assert!(!the_card().is_sent(), "taken by the system, it goes back");
    finger(&root, cx, from, point(way * 0.97, px(0.)), TouchPhase::Ended);
    assert_eq!(next()["text"], "3 台で始めてください。");
    assert!(the_card().is_sent());
}

// 完了の条件 5・9: the handle alone takes the finger, and the rest of the card scrolls the conversation.
#[test]
fn a_finger_beside_the_handle_scrolls_the_conversation() {
    let mut app = TestAppContext::single();
    let (root, cx) = among_much(&mut app, STARTS);
    bring(&root, cx, "g2-pull", px(400.));
    let before = offset(&root, cx);
    let (from, _) = handle(cx);
    let up = point(px(0.), px(-60.));
    finger(&root, cx, from, up, TouchPhase::Ended);
    assert_eq!(offset(&root, cx), before, "held by the handle");
    let groove = shown(cx, "g2-pull").center();
    finger(&root, cx, groove, up, TouchPhase::Ended);
    assert!(offset(&root, cx) < before, "scrolled from the groove");
    assert!(!the_card().is_sent());
}

// The end of a conversation shown whole goes on under the message box: a finger there is not the card's.
#[test]
fn a_finger_on_the_message_box_does_not_pull_the_handle_hidden_under_it() {
    let mut app = TestAppContext::single();
    let (root, cx) = among_much(&mut app, STARTS);
    let over = shown(cx, "message-box");
    bring(&root, cx, "g2-pull", over.center().y);
    let (from, way) = handle(cx);
    assert!(over.contains(&from), "{from:?} in {over:?}");
    let _hub = hub(&root, cx, &["session.input"]);
    settle(&root, cx);
    finger(&root, cx, from, point(way * 0.97, px(0.)), TouchPhase::Ended);
    assert!(!the_card().is_sent());
}

// 完了の条件 2: as with the mouse, by the slider's value and by a tap; elsewhere on it the conversation scrolls.
#[test]
fn a_slider_is_moved_with_a_finger() {
    let mut app = TestAppContext::single();
    let (root, cx) = among_much(&mut app, CONTROLS);
    bring(&root, cx, "g2-slider-many", px(400.));
    let many = || the_card().state_json()["many"].clone();
    let before = offset(&root, cx);
    let slider = shown(cx, "g2-slider-many");
    let (middle, half) = (slider.center(), slider.size.width / 2.);
    assert_eq!(many(), json!(null), "as it was at first: 3, in the middle");
    finger(&root, cx, middle, point(half, px(-30.)), TouchPhase::Ended);
    assert_eq!(many(), json!(5));
    let end = point(slider.right(), middle.y);
    finger(&root, cx, end, point(-half * 2., px(0.)), TouchPhase::Cancelled);
    assert_eq!(many(), json!(5), "taken by the system, it is as it was");
    assert_eq!(offset(&root, cx), before, "held by the slider");

    let start = point(slider.left() + px(1.), middle.y);
    finger(&root, cx, start, Point::default(), TouchPhase::Ended);
    assert_eq!(many(), json!(1), "tapped");
    finger(&root, cx, middle, point(px(0.), px(-60.)), TouchPhase::Ended);
    assert_eq!(many(), json!(1), "away from its value");
    assert!(offset(&root, cx) < before, "it scrolls");
}

/// The mouse pressed on `selector` with `clicks` clicks, moved to the end of the reply, and what is picked of the text
/// then.
fn picked_from(
    root: &Entity<Root>,
    cx: &mut VisualTestContext,
    selector: &'static str,
    clicks: usize,
) -> Option<String> {
    let from = shown(cx, selector).center();
    let picks = root.read_with(cx, |root, _| root.detail_ref().expect("open").text_picks.clone());
    let last = "後の文です。";
    let to = picks.place_in(last, last.len()).expect("the last line is drawn");
    cx.simulate_mouse_move(from, None, Modifiers::none());
    cx.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position: from,
        modifiers: Modifiers::none(),
        click_count: clicks,
        first_mouse: false,
    });
    let pressed = picks.text();
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    let picked = picks.text().or(pressed);
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    picked
}

// 完了の条件 2: a control moved or pressed twice picks nothing of the text near it, and lets go of what was picked.
#[test]
fn a_drag_from_a_control_picks_no_text() {
    let controls = [
        "g2-slider-many",
        "g2-name",
        "g2-tone",
        "g2-look-1",
        "g2-plan-0",
        "g2-on",
        "g2-page-next",
        "g2-open-0",
        "g2-link",
        "g2-send",
        "g2-reset",
        "g2-show-words",
        "g2-copy",
    ];
    for (source, controls) in [
        (CONTROLS, &controls[..]),
        (STARTS, &["g2-pull"]),
        (SUN, &["g2-moving", "g2-press-pick-4"]),
        (BEATS, &["g2-playing"]),
    ] {
        for control in controls {
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, source);
            wide(&root, cx, 1400.);
            cx.simulate_resize(size(px(1400.), px(2000.)));
            settle(&root, cx);
            assert!(
                picked_from(&root, cx, "g2-title", 1).is_some(),
                "the text of a card is picked"
            );
            for clicks in [1, 2] {
                assert_eq!(picked_from(&root, cx, control, clicks), None, "{control}, {clicks}");
                settle(&root, cx);
            }
        }
    }
}

// 完了の条件 6: what is picked, moved and sent with the keys alone.
#[test]
fn a_card_is_worked_with_the_keys_alone() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, ESTIMATE);
    tab_until(&root, cx, |at| at.ends_with("g2-prs"));
    cx.simulate_keystrokes("right");
    settle(&root, cx);
    assert!(words().contains("1 日の PR の実行：35 回"), "{}", words());
    cx.simulate_keystrokes("end");
    settle(&root, cx);
    assert!(words().contains("1 日の PR の実行：100 回"), "{}", words());
    tab_until(&root, cx, |at| at.ends_with("g2-reset"));
    press_and_let_go(&root, cx, "space");
    assert!(words().contains("1 日の PR の実行：30 回（仮）"), "{}", words());
    drop(root);

    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, CHOOSE);
    let next = hub(&root, cx, &["session.input"]);
    settle(&root, cx);
    tab_until(&root, cx, |at| at.ends_with("g2-plan-0"));
    press_and_let_go(&root, cx, "space");
    assert!(words().contains("案 A で進めて") || the_card().tree_json().contains("案 A で進めて"));
    cx.simulate_keystrokes("down");
    settle(&root, cx);
    assert!(the_card().tree_json().contains("案 B で進めて"));
    assert!(at(&root, cx).ends_with("g2-plan-1"), "the focus goes with it");
    tab_until(&root, cx, |at| at.ends_with("g2-send"));
    press_and_let_go(&root, cx, "enter");
    assert_eq!(next()["text"], "案 B で進めてください。");
}

// 完了の条件 6: what is checked, stepped, written and opened.
#[test]
fn the_other_controls_are_worked_with_the_keys_too() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, PARTS);
    let json = || the_card().state_json();
    for (stop, key, after) in [
        ("g2-name", "x", ("name", json!("x"))),
        ("g2-on", "space", ("on", json!(false))),
        ("g2-quiet", "space", ("quiet", json!(true))),
        ("g2-picked-1", "enter", ("picked", json!(["relay", "login"]))),
        ("g2-page-next", "enter", ("page", json!(3))),
        ("g2-page-back", "space", ("page", json!(2))),
    ] {
        tab_until(&root, cx, |at| at.ends_with(stop));
        press_and_let_go(&root, cx, key);
        assert_eq!(json()[after.0], after.1, "{stop}");
    }
    assert!(is_shown(cx, "g2-rows"), "open at first");
    tab_until(&root, cx, |at| at.ends_with("g2-open-0"));
    press_and_let_go(&root, cx, "enter");
    assert!(!is_shown(cx, "g2-rows"));
}

// 完了の条件 7
#[test]
fn a_picture_is_beside_the_rest_where_there_is_room_and_nothing_goes_out_of_a_narrow_card() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, SUN);
    let (picture, rest) = (shown(cx, "g2-picture"), shown(cx, "g2-rest"));
    assert!(picture.right() < rest.left(), "{picture:?} beside {rest:?}");
    assert!((picture.size.width / rest.size.width - 1.22).abs() < 0.02);
    assert!(
        (picture.center().y - rest.center().y).abs() < px(1.),
        "in the middle of each other"
    );

    for source in [SUN, PARTS, ESTIMATE, CHOOSE, STARTS] {
        for width in [500., 320.] {
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, source);
            wide(&root, cx, width);
            let card = shown(cx, "g2-card");
            assert!(card.left() >= px(0.) && card.right() <= px(width), "{width}: {card:?}");
            let inside = card.dilate(px(0.5));
            for (selector, part) in the_card().drawn_parts(cx) {
                assert!(
                    part.left() >= inside.left() && part.right() <= inside.right(),
                    "{width}: {selector} at {part:?} in {card:?}"
                );
            }
        }
    }
    wide(&root, cx, 480.);
    let (picture, rest) = (shown(cx, "g2-picture"), shown(cx, "g2-rest"));
    assert!(picture.bottom() <= rest.top(), "{picture:?} over {rest:?}");
}

#[test]
fn the_units_of_small_values_are_12px_and_inside_a_narrow_card() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, SUN);
    for width in [1400., 320.] {
        wide(&root, cx, width);
        let card = shown(cx, "g2-card").dilate(px(0.5));
        for (figures, unit) in [("g2-figures-0", "g2-unit-0"), ("g2-figures-2", "g2-unit-2")] {
            let (figures, unit) = (shown(cx, figures), shown(cx, unit));
            // As high as a line of 12px.
            assert!((unit.size.height - px(12. * 1.15)).abs() < px(1.), "{width}: {unit:?}");
            assert!(unit.left() >= figures.left() && unit.right() <= figures.right() + px(0.5));
            assert!(
                figures.left() >= card.left() && figures.right() <= card.right(),
                "{width}: {figures:?} in {card:?}"
            );
        }
    }
}

// 完了の条件 7: beside many controls, the picture is where it is seen as the conversation is scrolled.
#[test]
fn the_picture_of_a_high_card_stays_in_sight() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, RECONNECT);
    cx.simulate_resize(size(px(1400.), px(700.)));
    settle(&root, cx);
    let scroll = root.read_with(cx, |root, _| root.detail_ref().expect("open").scroll.clone());
    let to = |cx: &mut VisualTestContext, y: Pixels| {
        scroll.set_offset(point(px(0.), y));
        settle(&root, cx);
        (shown(cx, "g2-picture"), shown(cx, "g2-rest"))
    };
    let (picture, rest) = to(cx, px(0.));
    let view = scroll.bounds();
    assert!(rest.size.height > view.size.height, "{rest:?} in {view:?}");
    assert!(
        (picture.top() - rest.top()).abs() < px(1.),
        "{picture:?} beside {rest:?}"
    );

    // Its top 100 over what is seen.
    let away = view.top() - rest.top() - px(100.);
    let (picture, rest) = to(cx, away);
    assert!(
        (rest.top() - view.top() + px(100.)).abs() < px(1.),
        "{rest:?} in {view:?}"
    );
    assert!(
        (picture.top() - view.top() - px(20.)).abs() < px(1.),
        "{picture:?} in {view:?}"
    );
    let (picture, rest) = to(cx, px(-9999.));
    assert!(
        picture.bottom() <= rest.bottom() + px(0.5),
        "{picture:?} beside {rest:?}"
    );
}

/// How often the conversation and its layer were drawn.
fn drawn_times(root: &Entity<Root>, cx: &mut VisualTestContext) -> (usize, usize) {
    root.read_with(cx, |root, _| {
        (
            drawn::times(root.parts.conversation.entity_id()),
            drawn::times(root.parts.over_conversation.entity_id()),
        )
    })
}

// 完了の条件 8
#[test]
fn a_clock_goes_on_only_while_the_card_is_seen_in_the_window_at_the_front() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, SUN);
    frame(cx, 50);
    let start = clock("day");
    frame(cx, 50);
    let moved = clock("day") - start;
    // 30 days a second.
    assert!((moved - 1.5).abs() < 0.01, "{moved}");

    cx.deactivate_window();
    frame(cx, 50);
    let behind = clock("day");
    frame(cx, 5000);
    assert_eq!(clock("day"), behind, "behind");
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    frame(cx, 50);
    let ahead = clock("day") - behind;
    assert!(ahead > 0. && ahead <= 3.01, "goes on from where it was: {ahead}");

    // Out of sight, under the window.
    let card = the_card();
    root.update(cx, |root, _| {
        root.detail_ref()
            .expect("open")
            .paging
            .scroll
            .set_offset(point(px(0.), px(0.)));
    });
    cx.simulate_resize(size(px(1400.), px(120.)));
    settle(&root, cx);
    if !card.is_seen() {
        let hidden = clock("day");
        frame(cx, 50);
        frame(cx, 50);
        assert_eq!(clock("day"), hidden, "out of sight");
    }
}

// 完了の条件 8
#[test]
fn a_clock_stands_still_where_the_os_asks_for_less_motion() {
    let mut app = TestAppContext::single();
    app.update(|cx| set_motion_reduced(cx, true));
    let (_, cx) = window(&mut app, SUN);
    for _ in 0..3 {
        frame(cx, 50);
    }
    assert_eq!(clock("day"), 0.);
}

// 完了の条件 9: the frames of a drawing are drawn over the conversation, which is not drawn again for each.
#[test]
fn the_frames_of_a_drawing_do_not_draw_the_conversation_again() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, SUN);
    // The bars of the sliders come to their colors first.
    for _ in 0..30 {
        frame(cx, 16);
    }
    let (conversation, layer) = drawn_times(&root, cx);
    let before = clock("day");
    for _ in 0..20 {
        frame(cx, 16);
    }
    let after = drawn_times(&root, cx);
    assert!(clock("day") > before);
    assert_eq!(after.0, conversation, "the conversation");
    assert!(after.1 >= layer + 20, "its layer: {layer} to {}", after.1);
}

// 完了の条件 10
#[test]
fn a_pull_request_is_read_while_it_is_seen_and_what_it_says_changes_the_card() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, LIVE);
    assert!(
        is_shown(cx, "g2-live"),
        "this gasho-daemon cannot read GitHub, and the card says so"
    );
    root.update(cx, |root, _| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = serde_json::from_value(json!([{"id": "m1", "name": "box", "connected": true,
            "canReadGitHubRefs": true,
            "sessions": [{"sessionId": "s1", "cwd": "/repo", "status": "idle", "managed": true}]}]))
        .expect("a machine");
    });
    let next = hub(&root, cx, &["github.refs"]);
    let result = |checks: Value| -> CommandResult {
        serde_json::from_value(json!({"ok": true, "githubRefs": [{
            "owner": "4rtofl", "repo": "Gasho.GPUI", "number": 636, "item": {
                "kind": "pr", "title": "app の part を動かす", "state": "open", "draft": true,
                "createdAt": "2026-12-20T00:00:00Z", "checks": checks
            }
        }]}))
        .expect("a result")
    };
    // The first read had no answer to come; the next is a minute later.
    for (checks, says) in [
        (json!({"state": "pending", "done": 3, "total": 14}), "CI 3 / 14"),
        (json!({"state": "failure", "done": 9, "total": 14}), "CI が落ちました"),
    ] {
        cx.executor().advance_clock(Duration::from_secs(61));
        settle(&root, cx);
        let asked = next();
        assert_eq!(
            asked["refs"],
            json!([{"owner": "4rtofl", "repo": "Gasho.GPUI", "number": 636}])
        );
        let id = asked["requestId"].as_str().expect("an id").to_owned();
        root.update(cx, |root, cx| super::answered(root, &id, &result(checks), cx));
        settle(&root, cx);
        assert!(words().contains(says), "{}", words());
        assert!(!is_shown(cx, "g2-live"));
    }
    // GitHub could not be read: what was read stays, and the card says so.
    cx.executor().advance_clock(Duration::from_secs(61));
    settle(&root, cx);
    let id = next()["requestId"].as_str().expect("an id").to_owned();
    let failed: CommandResult =
        serde_json::from_value(json!({"ok": false, "error": "x", "githubError": "rate-limit"})).expect("a result");
    root.update(cx, |root, cx| super::answered(root, &id, &failed, cx));
    settle(&root, cx);
    assert!(is_shown(cx, "g2-live"));
    assert!(words().contains("CI が落ちました"));
}

// 完了の条件 10: the session's own state and steps.
#[test]
fn the_session_s_state_is_read_while_the_card_is_seen() {
    const SESSION: &str = r#"live now = session()
<Card title="いま">
  <Text>{now.state}</Text>
  <Value label="工程" value={`${now.stepsDone} / ${now.stepsTotal}`} />
  <Text>{now.step}</Text>
</Card>"#;
    let mut app = TestAppContext::single();
    let steps = r#"{"steps":[{"title":"調べる","status":"completed"},{"title":"直す","status":"in_progress"}]}"#;
    let (_, cx) = entries(
        &mut app,
        json!([
            asked(),
            {"uuid": "t1", "role": "assistant", "blocks": [
                {"type": "tool_use", "id": "t", "name": "mcp__gasho__set_steps", "input": steps}
            ]},
            reply("a1", SESSION)
        ]),
    );
    cx.run_until_parked();
    assert!(words().contains("1 / 2") && words().contains("直す"), "{}", words());
    assert!(words().contains("idle"), "{}", words());
}

// 完了の条件 11
#[test]
fn a_ticket_with_no_text_stays_a_line_and_a_text_not_read_is_shown_in_words() {
    let mut app = TestAppContext::single();
    let (_, cx) = entries(
        &mut app,
        json!([asked(), {"uuid": "a1", "role": "assistant", "blocks": [{"type": "text", "text": "[g2:abc123]"}]}]),
    );
    assert!(!is_shown(cx, "g2-card") && !is_shown(cx, "g2-words-only"));
    assert!(is_shown(cx, "reply-card-body"));

    for source in ["<Card title=\"x\"><Later /></Card>", "", "<Card"] {
        let mut app = TestAppContext::single();
        let (_, cx) = window(&mut app, source);
        assert!(is_shown(cx, "g2-words-only"), "{source:?}");
        assert!(!is_shown(cx, "g2-card"));
    }
}

// 完了の条件 11: a text that cannot go on with a value keeps what it showed, and says so.
#[test]
fn a_card_that_stops_keeps_what_it_showed() {
    // Past the characters a text may have, once pressed.
    const STOPS: &str = r#"state many = 1
let long = range(0, many).map(i => "0123456789")
<Card title="止まる">
  <Text>{join(long)}</Text>
  <Segment bind={many} label="数">
    <Option value={1} label="少し" />
    <Option value={2} label="もう少し" />
  </Segment>
</Card>"#;
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, STOPS);
    let before = words();
    the_card().stop_next();
    click(&root, cx, "g2-many-1");
    assert_eq!(words(), before);
    assert!(is_shown(cx, "g2-trouble"));
    click(&root, cx, "g2-many-1");
    assert_ne!(words(), before, "goes on once it can");
    assert!(!is_shown(cx, "g2-trouble"));
}

// 完了の条件 12
#[test]
fn the_words_of_the_values_now_are_shown_and_the_text_is_copied() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, ESTIMATE);
    tab_until(&root, cx, |at| at.ends_with("g2-prs"));
    cx.simulate_keystrokes("right");
    settle(&root, cx);
    assert!(!is_shown(cx, "g2-shown-words"));
    click(&root, cx, "g2-show-words");
    assert!(is_shown(cx, "g2-shown-words"));
    let shown = the_card().words();
    assert!(
        shown.contains("1 日の PR の実行：35 回") && shown.contains("出どころ：見本の数"),
        "{shown}"
    );
    click(&root, cx, "g2-show-words");
    assert!(!is_shown(cx, "g2-shown-words"));
    click(&root, cx, "g2-copy");
    assert_eq!(
        cx.read_from_clipboard().and_then(|item| item.text()).as_deref(),
        Some(ESTIMATE)
    );
}

// 完了の条件 13
#[test]
fn a_link_opens_an_https_address_alone() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, PARTS);
    // The card is higher than the window: the focus brings the link into it.
    tab_until(&root, cx, |at| at.ends_with("g2-link"));
    settle(&root, cx);
    let (link, over) = (shown(cx, "g2-link"), shown(cx, "composer-column"));
    assert!(
        link.bottom() <= over.top(),
        "{link:?} is over the message box, {over:?}"
    );
    click(&root, cx, "g2-link");
    assert_eq!(
        cx.opened_url().as_deref(),
        Some("https://github.com/4rtofl/Gasho.Epic/issues/1460")
    );
    for url in [
        "http://example.com",
        "javascript:alert(1)",
        "file:///etc/passwd",
        "HTTPS:evil",
        "",
    ] {
        assert!(!super::parts::opens(url), "{url}");
    }
    assert!(super::parts::opens("https://example.com/a"));
}

// The values are kept by the entry's `uuid`, not by where it is: an older page read before it moves it.
#[test]
fn a_value_stays_with_its_reply_as_older_ones_are_read() {
    let mut app = TestAppContext::single();
    let (root, cx) = entries(&mut app, json!([asked(), reply("a1", CHOOSE)]));
    click(&root, cx, "g2-plan-2");
    root.update(cx, |root, _| {
        let transcript = &mut root.detail_mut().expect("open").transcript;
        let older = serde_json::from_value::<Vec<gasho_gpui::state::TranscriptEntry>>(json!([
            {"uuid": "u0", "role": "user", "blocks": [{"type": "text", "text": "前"}]},
            reply("a0", CHOOSE)
        ]))
        .expect("the entries");
        transcript.entries.splice(0..0, older);
        transcript.revision += 1;
    });
    settle(&root, cx);
    let picked: Vec<(String, bool)> = card::all()
        .iter()
        .map(|card| (card.key.uuid.clone(), card.words().contains("今の選択")))
        .collect();
    assert!(picked.contains(&("a1".into(), true)), "{picked:?}");
    assert!(!picked.contains(&("a0".into(), true)), "{picked:?}");
}

#[test]
fn many_cards_keep_their_values_and_only_the_latest_their_trees() {
    card::forget();
    let source: std::sync::Arc<str> = CHOOSE.into();
    let key = |n: usize| card::Key {
        machine: "m1".into(),
        session: "s1".into(),
        uuid: format!("a{n}"),
        ticket: g2rusl::ticket(CHOOSE),
    };
    let first = card::card(&key(0), &source).expect("a card");
    first.set_for_test("plan", "B");
    drop(first);
    for n in 1..100 {
        assert!(card::card(&key(n), &source).is_some());
    }
    assert!(card::all().len() <= card::KEPT, "{}", card::all().len());
    assert!(!card::all().iter().any(|card| card.key == key(0)));
    let again = card::card(&key(0), &source).expect("a card");
    assert!(
        again.words().contains("（今の選択）"),
        "its value is back: {}",
        again.words()
    );
}
