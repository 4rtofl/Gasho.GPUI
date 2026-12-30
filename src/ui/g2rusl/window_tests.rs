// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The cards of G2RUSL in the window (4rtofl/Gasho.GPUI#785): each test names the condition of the issue it is for
//! (完了の条件). The texts are gasho-daemon's own (`tests/fixtures/g2rusl`). Those of 4rtofl/Gasho.GPUI#787 are in
//! `window_tests/sound.rs`, and those of 4rtofl/Gasho.GPUI#788 in `window_tests/scene.rs`.

use std::rc::Rc;
use std::time::Duration;

use g2rusl::RefusedSend;
use gasho_gpui::config;
use gasho_gpui::state::CommandResult;
use gpui::{
    Bounds, Entity, Modifiers, MouseButton, MouseDownEvent, Pixels, Point, TestAppContext, TouchEvent, TouchId,
    TouchPhase, VisualTestContext, point, px, size,
};
use serde_json::{Value, json};

use super::card::{self, Card};
use super::says::Unsent;
use crate::ui::anim::set_motion_reduced;
use crate::ui::parts::drawn;
use crate::ui::tab_stops::session_tests::{self as keys, at, hub, press_and_let_go, redraw, tab_until};
use crate::ui::tests::hub_event;
use crate::ui::{Root, Route, Screen, SidePanel};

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

// 完了の条件 2: of several drawings in a card, each is pressed with the mouse, and one alone at a time.
#[test]
fn what_is_pressed_in_each_of_two_drawings_sets_its_value() {
    // The same values in both: which drawing it was is told by nothing else.
    const TWO: &str = r#"state pick = "左"
<Card title="二つの絵">
  <Canvas width={400} height={100} label="前の絵">
    <Rect x={40} y={20} w={100} h={60} bind={pick} value="左" />
    <Rect x={260} y={20} w={100} h={60} bind={pick} value="右" />
  </Canvas>
  <Canvas width={400} height={100} label="後の絵">
    <Rect x={40} y={20} w={100} h={60} bind={pick} value="左" />
    <Rect x={260} y={20} w={100} h={60} bind={pick} value="右" />
  </Canvas>
  <Text>{`${pick}を選んだ`}</Text>
</Card>"#;
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, TWO);
    let [first, second] = [
        ["g2-press-pick-0", "g2-press-pick-1"],
        ["g2-press-pick-0-again-1", "g2-press-pick-1-again-1"],
    ];
    for [left, right] in [first, second, first] {
        click(&root, cx, right);
        assert!(words().contains("右を選んだ"), "{right}");
        click(&root, cx, left);
        assert!(words().contains("左を選んだ"), "{left}");
    }
    // Pressed on one, and let go on another.
    let drag = |cx: &mut VisualTestContext, from: &'static str, to: &'static str| {
        let (from, to) = (shown(cx, from).center(), shown(cx, to).center());
        cx.simulate_mouse_move(from, None, Modifiers::none());
        cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
        settle(&root, cx);
    };
    for (from, to) in [
        (first[1], second[1]),
        (second[1], first[1]),
        // What was pressed and not let go there is pressed no more.
        (first[1], "g2-title"),
        ("g2-title", first[1]),
        (second[1], "g2-title"),
        ("g2-title", second[1]),
    ] {
        drag(cx, from, to);
        assert!(words().contains("左を選んだ"), "from {from} to {to}");
    }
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
    assert_eq!(the_card().error(), Some(Unsent::Said("忙しい".into())));
}

// 完了の条件 3: with no answer, the message may have come there: it can be sent again, once the conversation was looked at.
#[test]
fn a_message_that_may_have_been_sent_is_said_to_be_so() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, CHOOSE);
    click(&root, cx, "g2-plan-0");
    let next = hub(&root, cx, &["session.input"]);
    settle(&root, cx);
    let send = |cx: &mut VisualTestContext| {
        click(&root, cx, "g2-send");
        next();
        assert!(the_card().is_sent());
    };
    let said = |cx: &mut VisualTestContext, when: &str| {
        settle(&root, cx);
        assert!(!the_card().is_sent(), "{when}: it can be sent again");
        assert_eq!(the_card().error(), Some(Unsent::Maybe), "{when}");
        assert!(is_shown(cx, "g2-error"));
    };

    send(cx);
    root.update(cx, |root, cx| root.resends_lost(cx));
    said(cx, "the connection lost");
    // As gasho-hub says it of its working server.
    for error in [
        "working server から応答がありません。",
        "working server との接続が切れました。",
    ] {
        send(cx);
        answer(&root, cx, json!({"ok": false, "error": error}));
        said(cx, error);
    }
    send(cx);
    cx.executor().advance_clock(Duration::from_secs(161));
    said(cx, "no answer");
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

/// How often the card says 「送りました」.
fn sent_marks(cx: &mut VisualTestContext) -> usize {
    let parts = the_card().drawn_parts(cx);
    parts.iter().filter(|(selector, _)| selector == "g2-sent").count()
}

/// A card that sends the model its session runs.
const MODEL: &str = r#"live now = session()
<Card title="続ける">
  <Send text={`${now.model} のまま続けてください。`}>続ける</Send>
</Card>"#;

// 完了の条件 3 と 10: a card sent from says so whatever changes meanwhile, and goes on where the message was not sent.
#[test]
fn what_was_sent_stays_as_it_was_while_the_session_goes_on() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, MODEL);
    let next = hub(&root, cx, &["session.input"]);
    let runs = |cx: &mut VisualTestContext, model: &str| {
        reads_github(&root, cx, model);
        later(&root, cx, 5);
    };
    let says = |model: &str| the_card().tree_json().contains(&format!("{model} のまま"));
    runs(cx, "opus");
    assert!(says("opus"));
    click(&root, cx, "g2-send");
    assert_eq!(next()["text"], "opus のまま続けてください。");
    assert_eq!(sent_marks(cx), 1);
    runs(cx, "sonnet");
    assert_eq!(sent_marks(cx), 1, "what it would send has changed");
    assert!(says("opus"), "it shows what was sent");

    // Not sent, it is of now again.
    answer(&root, cx, json!({"ok": false, "error": "忙しい"}));
    later(&root, cx, 5);
    assert_eq!(sent_marks(cx), 0);
    assert!(says("sonnet"));
    runs(cx, "haiku");
    click(&root, cx, "g2-send");
    assert_eq!(next()["text"], "haiku のまま続けてください。");
    runs(cx, "opus");
    assert_eq!(sent_marks(cx), 1);
    answer(&root, cx, json!({"ok": true}));
    runs(cx, "sonnet");
    assert_eq!(sent_marks(cx), 1);
    assert!(says("haiku"));
}

// 完了の条件 3 と 10: the button is there while the CI has failed, and the CI goes on once it was asked to be mended.
#[test]
fn what_was_sent_from_a_button_that_would_go_is_still_said() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, LIVE);
    reads_github(&root, cx, "opus");
    let next = hub(&root, cx, &["github.refs", "session.input"]);
    let failed = json!({"state": "failure", "done": 9, "total": 14});
    let passed = json!({"state": "success", "done": 14, "total": 14});
    later(&root, cx, 61);
    let asked = next();
    github_says(&root, cx, &asked, failed);
    later(&root, cx, 61);
    let on_its_way = next();
    assert_eq!(on_its_way["type"], "github.refs");
    let before = words();
    pull(&root, cx, 0.97);
    assert_eq!(next()["text"], "GPUI#636 の落ちた CI を読んで、直してください。");
    assert_eq!(sent_marks(cx), 1);

    github_says(&root, cx, &on_its_way, passed.clone());
    assert_eq!(sent_marks(cx), 1);
    assert_eq!(words(), before, "it shows what it was sent from");
    let last = the_card().asked_at();
    later(&root, cx, 61);
    later(&root, cx, 61);
    assert_eq!(the_card().asked_at(), last, "read no more");

    // Not sent, it is read at once; and why it was not is said, though its button goes.
    answer(&root, cx, json!({"ok": false, "error": "忙しい"}));
    assert_eq!(sent_marks(cx), 0);
    assert!(is_shown(cx, "g2-error"));
    later(&root, cx, 3);
    let asked = next();
    assert_eq!(asked["type"], "github.refs");
    github_says(&root, cx, &asked, passed);
    assert!(!is_shown(cx, "g2-pull"), "{}", words());
    assert!(is_shown(cx, "g2-error"));
    assert_eq!(sent_marks(cx), 0);
}

// 完了の条件 3: of two buttons, the one that was pressed says it, though both send the same words.
#[test]
fn the_button_that_was_pressed_says_that_it_was_sent() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, TWO_SENDS);
    let next = hub(&root, cx, &["session.input"]);
    settle(&root, cx);
    click(&root, cx, "g2-send-again-1");
    assert_eq!(next()["text"], "案 A です。");
    assert_eq!(sent_marks(cx), 1);
    assert!(
        is_shown(cx, "g2-send") && !is_shown(cx, "g2-send-again-1"),
        "the other is a button still"
    );
}

const TWO_SENDS: &str = r#"state plan = "A"
<Card title="二つのボタン">
  <Choice bind={plan} label="案"><Option value="A" /><Option value="B" /></Choice>
  <Send text={`案 ${plan} です。`}>進める</Send>
  <Send text={`案 ${plan} です。`} style="secondary">伝える</Send>
</Card>"#;

// 完了の条件 3 と 10: started again, the app has no values of now, nor knows which of two buttons it was.
#[test]
fn a_card_sent_from_says_so_once_the_app_starts_again_whatever_it_shows() {
    for source in [MODEL, LIVE, STARTS, CHOOSE, TWO_SENDS] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, source);
        reads_github(&root, cx, "opus");
        card::forget();
        card::remember(&[format!("m1/s1/a1/{}", g2rusl::ticket(source))]);
        settle(&root, cx);
        assert!(the_card().is_sent(), "{source}");
        assert_eq!(sent_marks(cx), 1, "{source}");
        later(&root, cx, 61);
        assert_eq!(sent_marks(cx), 1, "{source}");
        assert_eq!(the_card().asked_at(), None, "nothing is read for it: {source}");
        assert!(!is_shown(cx, "g2-send-text"), "what was sent is not known: {source}");
    }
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

/// A conversation of two turns shown by pages, on the page of the card of `source`, the first.
fn paged<'a>(app: &'a mut TestAppContext, source: &str) -> (Entity<Root>, &'a mut VisualTestContext) {
    let (root, cx) = entries(app, two_turns(reply("a1", source)));
    root.update(cx, |root, _| {
        let mut transcript = root.detail_mut().expect("open").transcript_mut();
        transcript.turns = serde_json::from_value(listed_turns()).expect("turns");
    });
    page(&root, cx, 0);
    (root, cx)
}

fn said(uuid: &str, role: &str, text: &str) -> Value {
    json!({"uuid": uuid, "role": role, "blocks": [{"type": "text", "text": text}]})
}

/// A conversation of two turns, the first answered with `first`…
fn two_turns(first: Value) -> Value {
    json!([
        asked(),
        first,
        said("u2", "user", "続けて"),
        said("a2", "assistant", "終わりました。")
    ])
}

/// …and its turns, as gasho-daemon lists them.
fn listed_turns() -> Value {
    json!([
        {"index": 0, "uuid": "u1", "prompt": "見せて", "endTs": "2026-12-13T03:10:00Z"},
        {"index": 2, "uuid": "u2", "prompt": "続けて", "endTs": "2026-12-13T03:40:00Z"}
    ])
}

/// A window on a conversation of two turns, whose session handed work to the subtasks c1 and c2.
fn with_subtasks(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = entries(app, two_turns(said("a1", "assistant", "分けます。")));
    root.update(cx, |root, _| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        let subtask = |id: &str| {
            json!({
                "sessionId": id, "agent": "claude", "cwd": "/repo", "managed": true, "status": "idle",
                "launchedBy": {"sessionId": "s1", "cwd": "/repo"}, "subtask": {"firstSessionId": id}
            })
        };
        live.machines.list = serde_json::from_value(json!([{
            "id": "m1", "name": "box", "connected": true, "sessions": [
                {"sessionId": "s1", "agent": "claude", "cwd": "/repo", "managed": true, "status": "idle"},
                subtask("c1"),
                subtask("c2")
            ]
        }]))
        .expect("a machine");
        let mut transcript = live.detail.as_mut().expect("open").transcript_mut();
        transcript.turns = serde_json::from_value(listed_turns()).expect("turns");
    });
    (root, cx)
}

/// Opens the subtask `session` in the panel beside the conversation open, and has gasho-hub answer with its `entries`.
fn open_beside(root: &Entity<Root>, cx: &mut VisualTestContext, session: &str, entries: &Value) {
    let session_id = session.to_owned();
    root.update(cx, |root, cx| root.open_panel(SidePanel::Subtask { session_id }, cx));
    settle(root, cx);
    let page = json!({
        "type": "transcript.page", "machine": "m1", "sessionId": session, "start": 0, "total": 4,
        "entries": entries, "turns": listed_turns()
    });
    root.update(cx, |root, cx| root.ws_event(hub_event(page), cx));
    settle(root, cx);
}

/// Shows the page `at`: the card is on the first alone.
fn page(root: &Entity<Root>, cx: &mut VisualTestContext, at: usize) {
    root.update(cx, |root, cx| root.go_page(at, cx));
    settle(root, cx);
    assert!(is_shown(cx, "session-page"));
    assert_eq!(is_shown(cx, "g2-card"), at == 0, "the page {at}");
}

// 完了の条件 5: a mouse let go where the window does not hear of it lets the handle go, wherever the mouse is by then.
#[test]
fn what_is_let_go_unheard_goes_back_and_starts_nothing() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, STARTS);
    let _hub = hub(&root, cx, &["session.input"]);
    settle(&root, cx);
    let (from, way) = handle(cx);
    let to = |part: f32| point(from.x + way * part, from.y);
    for part in [0.3, 0.97] {
        cx.simulate_mouse_move(from, None, Modifiers::none());
        cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(to(part), MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(to(0.98), None, Modifiers::none());
        settle(&root, cx);
        assert!(!the_card().is_sent(), "pulled to {part}");
        for _ in 0..60 {
            frame(cx, 16);
        }
    }
    pull(&root, cx, 0.97);
    assert!(the_card().is_sent(), "it is pulled again");
}

// 完了の条件 5: what is held as the page is turned is let go, and starts nothing as the page is shown again.
#[test]
fn what_is_held_as_the_page_is_turned_is_let_go() {
    // Both can be moved with a finger, and what one was held by does not move the other.
    const BOTH: &str = r#"state many = 1
<Card title="始める">
  <Slider bind={many} label="台数" min={1} max={5} step={1} />
  <Send text={`${many} 台で始めてください。`} starts>始める</Send>
</Card>"#;
    let mut app = TestAppContext::single();
    let (root, cx) = paged(&mut app, BOTH);
    // The pages turn at once: the card is where it was.
    cx.update(|_, cx| set_motion_reduced(cx, true));
    let _hub = hub(&root, cx, &["session.input"]);
    page(&root, cx, 0);
    let (from, way) = handle(cx);
    let to = |part: f32| point(from.x + way * part, from.y);

    cx.simulate_mouse_move(from, None, Modifiers::none());
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(to(0.3), MouseButton::Left, Modifiers::none());
    page(&root, cx, 1);
    cx.simulate_mouse_up(to(0.3), MouseButton::Left, Modifiers::none());
    page(&root, cx, 0);
    for button in [None, Some(MouseButton::Left)] {
        cx.simulate_mouse_move(to(0.98), button, Modifiers::none());
        settle(&root, cx);
        assert!(!the_card().is_sent(), "the mouse, {button:?}");
    }
    cx.simulate_mouse_up(to(0.98), MouseButton::Left, Modifiers::none());
    settle(&root, cx);
    assert!(!the_card().is_sent(), "the mouse let go of something else");

    let touch = |cx: &mut VisualTestContext, phase: TouchPhase, position: Point<Pixels>| {
        cx.simulate_event(TouchEvent {
            id: TouchId(1),
            phase,
            position,
            predicted_position: None,
            force: None,
        });
    };
    let slider = shown(cx, "g2-slider-many");
    // At its first value, which is at its left end.
    let thumb = point(slider.left() + px(2.), slider.center().y);
    for (held, moved, by) in [(from, thumb, slider.size.width), (thumb, from, way * 0.5)] {
        touch(cx, TouchPhase::Started, held);
        touch(cx, TouchPhase::Moved, held + point(px(20.), px(0.)));
        page(&root, cx, 1);
        touch(cx, TouchPhase::Ended, held + point(px(20.), px(0.)));
        page(&root, cx, 0);
        let before = the_card().state_json()["many"].clone();
        finger(&root, cx, moved, point(by, px(0.)), TouchPhase::Ended);
        assert!(
            !the_card().is_sent(),
            "a finger put down at {held:?} and then at {moved:?}"
        );
        if moved == from {
            assert_eq!(the_card().state_json()["many"], before, "the slider is not held");
        } else {
            assert_eq!(the_card().state_json()["many"], json!(5), "the slider alone moved");
            // Back at its left end, where the next finger takes it.
            finger(
                &root,
                cx,
                point(slider.right() - px(2.), thumb.y),
                point(-by, px(0.)),
                TouchPhase::Ended,
            );
            assert_eq!(the_card().state_json()["many"], json!(1));
        }
    }
    finger(&root, cx, from, point(way * 0.97, px(0.)), TouchPhase::Ended);
    assert!(the_card().is_sent(), "the handle is taken again");
}

/// A card whose handle and one of whose sliders go while 「隠す」 is picked.
const HIDES: &str = r#"state show = "出す"
state many = 1
state size = 1
<Card title="消える部品">
  <Segment bind={show} label="表示"><Option value="出す" /><Option value="隠す" /></Segment>
  <Slider bind={size} label="大きさ" min={1} max={5} step={1} />
  <Text>{`大きさは ${size}`}</Text>
  <If test={show == "出す"}>
    <Slider bind={many} label="台数" min={1} max={5} step={1} />
    <Send text={`${many} 台で始めてください。`} starts>始める</Send>
  </If>
</Card>"#;

/// Sets `name` of the card, as something other than the mouse and the finger does.
fn set(root: &Entity<Root>, cx: &mut VisualTestContext, name: &str, value: &str) {
    cx.update(|_, cx| the_card().change(cx, |state| state.set(name, value)));
    settle(root, cx);
}

// 完了の条件 5: what went while it was held is held by nothing as it comes back.
#[test]
fn what_goes_while_it_is_held_comes_back_let_go() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, HIDES);
    let _hub = hub(&root, cx, &["session.input"]);
    settle(&root, cx);
    let (handle, way) = handle(cx);
    let [size, many] = ["g2-slider-size", "g2-slider-many"].map(|slider| {
        let slider = shown(cx, slider);
        (point(slider.left() + px(2.), slider.center().y), slider.size.width)
    });
    let value = |name: &str| the_card().state_json()[name].clone();
    let touch = |cx: &mut VisualTestContext, phase: TouchPhase, position: Point<Pixels>| {
        cx.simulate_event(TouchEvent {
            id: TouchId(1),
            phase,
            position,
            predicted_position: None,
            force: None,
        });
    };
    for held in [handle, many.0] {
        let near = held + point(px(20.), px(0.));
        touch(cx, TouchPhase::Started, held);
        touch(cx, TouchPhase::Moved, near);
        set(&root, cx, "show", "隠す");
        assert!(!is_shown(cx, "g2-pull"));
        touch(cx, TouchPhase::Ended, near);
        set(&root, cx, "show", "出す");
        let before = value("many");
        finger(&root, cx, size.0, point(size.1, px(0.)), TouchPhase::Ended);
        assert!(!the_card().is_sent(), "a finger on the slider, held at {held:?} before");
        assert_eq!(value("size"), json!(5), "the slider alone moves");
        assert_eq!(value("many"), before, "the other does not");
        let right = size.0 + point(size.1 - px(4.), px(0.));
        finger(&root, cx, right, point(-size.1, px(0.)), TouchPhase::Ended);
        assert_eq!(value("size"), json!(1));
    }

    // The mouse, let go meanwhile, and pressed on something else after.
    cx.simulate_mouse_move(handle, None, Modifiers::none());
    cx.simulate_mouse_down(handle, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(handle + point(way * 0.3, px(0.)), MouseButton::Left, Modifiers::none());
    set(&root, cx, "show", "隠す");
    cx.simulate_mouse_up(handle, MouseButton::Left, Modifiers::none());
    set(&root, cx, "show", "出す");
    let end = handle + point(way * 0.98, px(0.));
    cx.simulate_mouse_down(size.0, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
    settle(&root, cx);
    assert!(!the_card().is_sent(), "the mouse held something else");

    // Let go, it takes its time to its start.
    for _ in 0..60 {
        frame(cx, 16);
    }
    finger(&root, cx, handle, point(way * 0.97, px(0.)), TouchPhase::Ended);
    assert!(the_card().is_sent(), "it is taken again");
}

// 完了の条件 3 と 5: what is let go sends what it was taken for, or nothing.
#[test]
fn a_button_that_came_in_the_place_of_the_one_pressed_sends_nothing() {
    const PLACES: &str = r#"state show = "出す"
<Card title="入れ替わるボタン">
  <Segment bind={show} label="表示"><Option value="出す" /><Option value="隠す" /></Segment>
  <If test={show == "出す"}><Send text="案 A です。">A を送る</Send></If>
  <Send text="案 B です。" style="secondary">B を送る</Send>
</Card>"#;
    const WORDS: &str = r#"state show = "出す"
<Card title="文が変わるボタン">
  <Segment bind={show} label="表示"><Option value="出す" /><Option value="隠す" /></Segment>
  <Send text={show == "出す" ? "案 A です。" : "案 B です。"}>送る</Send>
</Card>"#;
    for source in [PLACES, WORDS] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, source);
        let next = hub(&root, cx, &["session.input"]);
        settle(&root, cx);
        let at = shown(cx, "g2-send").center();
        cx.simulate_mouse_move(at, None, Modifiers::none());
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        set(&root, cx, "show", "隠す");
        let at = shown(cx, "g2-send").center();
        cx.simulate_mouse_move(at, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
        settle(&root, cx);
        assert!(!the_card().is_sent(), "{source}");
        click(&root, cx, "g2-send");
        assert_eq!(next()["text"], "案 B です。", "pressed anew: {source}");
    }

    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, &WORDS.replace("}>送る", "} starts>送る"));
    let next = hub(&root, cx, &["session.input"]);
    settle(&root, cx);
    let (from, way) = handle(cx);
    let end = from + point(way * 0.97, px(0.));
    cx.simulate_mouse_move(from, None, Modifiers::none());
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
    set(&root, cx, "show", "隠す");
    cx.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
    settle(&root, cx);
    assert!(!the_card().is_sent(), "it goes back as its words change");
    for _ in 0..60 {
        frame(cx, 16);
    }
    pull(&root, cx, 0.97);
    assert_eq!(next()["text"], "案 B です。");
}

// 完了の条件 5 と 6: the keys stay with the handle of what could not be sent, which is back at its start.
#[test]
fn the_handle_keeps_the_keys_where_its_message_was_not_sent() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, STARTS);
    tab_until(&root, cx, |at| at.ends_with("g2-send"));
    press_and_let_go(&root, cx, "enter");
    assert!(!the_card().is_sent(), "not connected");
    let next = hub(&root, cx, &["session.input"]);
    for again in [true, false] {
        settle(&root, cx);
        assert!(at(&root, cx).ends_with("g2-send"), "{}", at(&root, cx));
        press_and_let_go(&root, cx, "enter");
        assert_eq!(next()["text"], "3 台で始めてください。");
        assert!(the_card().is_sent());
        if again {
            answer(&root, cx, json!({"ok": false, "error": "忙しい"}));
            assert!(!the_card().is_sent());
        }
    }
    answer(&root, cx, json!({"ok": false, "error": "忙しい"}));
    for _ in 0..60 {
        frame(cx, 16);
    }
    pull(&root, cx, 0.5);
    assert!(!the_card().is_sent(), "it is let go before its end");
    pull(&root, cx, 0.97);
    assert_eq!(next()["text"], "3 台で始めてください。", "it was at its start");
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

// 完了の条件 2 と 6: of numbers larger than f32 counts one by one, as yen and bytes are.
#[test]
fn a_wide_range_is_gone_through_and_fits_the_card() {
    const WIDE: &str = r#"state yen = 30000000
state bytes = -20000000000
<Card title="大きい数">
  <Slider bind={yen} label="予算" min={0} max={100000000} unit="円" />
  <Step bind={bytes} label="差" min={-30000000000} max={0} unit="バイト" />
  <Text>{`予算は ${yen}、差は ${bytes}`}</Text>
</Card>"#;
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, WIDE);
    let yen = || the_card().state_json()["yen"].as_f64();
    let slider = shown(cx, "g2-slider-yen");
    tab_until(&root, cx, |at| at.ends_with("g2-yen"));
    cx.simulate_keystrokes("right");
    settle(&root, cx);
    let after = yen().expect("it moved");
    assert!(after > 3e7 && after < 3.1e7, "a little further: {after}");
    cx.simulate_keystrokes("end");
    settle(&root, cx);
    assert_eq!(yen(), Some(1e8));
    // Pressed at 3 tenths of its way.
    let at = point(slider.left() + slider.size.width * 0.3, slider.center().y);
    cx.simulate_click(at, Modifiers::none());
    settle(&root, cx);
    let pressed = yen().expect("set");
    assert!((pressed - 3e7).abs() < 1e6, "{pressed}");
    assert_eq!(pressed, pressed.round(), "a whole step");

    click(&root, cx, "g2-bytes-next");
    assert_eq!(the_card().state_json()["bytes"].as_f64(), Some(-19_999_999_999.));
    assert!(words().contains("差は -19,999,999,999"), "{}", words());

    for width in [320., 500., 1400.] {
        wide(&root, cx, width);
        let card = shown(cx, "g2-card");
        for part in ["g2-slider-yen", "g2-at-yen", "g2-bytes-next"] {
            let part = shown(cx, part);
            assert!(
                part.left() >= card.left() && part.right() <= card.right(),
                "{width}: {part:?} in {card:?}"
            );
        }
        let (slider, at) = (shown(cx, "g2-slider-yen"), shown(cx, "g2-at-yen"));
        assert!(!slider.intersects(&at), "{width}: {slider:?} over {at:?}");
    }
}

// 完了の条件 3: what the list offers no more is sent no more.
#[test]
fn what_is_gone_from_a_checklist_is_not_sent() {
    const FEWER: &str = r#"data all = ["a", "b", "c"]
state most = 3
state picks = []
let some = all.filter((x, i) => i < most)
<Card title="選ぶ">
  <Step bind={most} label="数" min={1} max={3} />
  <Checklist bind={picks} label="直すもの"><Each of={some} as="x"><Option value={x} /></Each></Checklist>
  <Send text={`${join(picks)} を直してください。`} when={count(picks) > 0}>送る</Send>
</Card>"#;
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, FEWER);
    let next = hub(&root, cx, &["session.input"]);
    settle(&root, cx);
    click(&root, cx, "g2-picks-0");
    click(&root, cx, "g2-picks-2");
    assert!(the_card().tree_json().contains("a、c を直してください。"));
    click(&root, cx, "g2-most-back");
    assert!(!is_shown(cx, "g2-picks-2"));
    click(&root, cx, "g2-send");
    assert_eq!(next()["text"], "a を直してください。");
}

// 完了の条件 3 と 5: a card is an agent's: it has no shell, no command of the agent's and no file read.
#[test]
fn what_would_do_more_than_say_it_is_not_sent_and_the_card_says_why() {
    // Words go, with a path and an address in them.
    const WORDS: &str = "/home/a/b で ls を実行し、a@example.com に知らせてください";
    const REFUSED: [(&str, RefusedSend); 4] = [
        ("!ls", RefusedSend::Shell),
        ("　 !ls", RefusedSend::Shell),
        ("/compact 要点だけ", RefusedSend::Command),
        ("まず @src/main.rs を見て", RefusedSend::File),
    ];
    for (starts, (text, why)) in ["", " starts"]
        .into_iter()
        .flat_map(|starts| REFUSED.map(|text| (starts, text)))
    {
        let source = format!(
            "state what = \"\"\n<Card title=\"頼む\">\n  <Field bind={{what}} label=\"すること\" />\n  <Send text={{what}}{starts}>頼む</Send>\n</Card>"
        );
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &source);
        // One for each text: it goes once nothing came for a few seconds.
        let next = hub(&root, cx, &["session.input"]);
        settle(&root, cx);
        let send = |cx: &mut VisualTestContext| match starts {
            "" => click(&root, cx, "g2-send"),
            _ => pull(&root, cx, 0.97),
        };
        the_card().set_for_test("what", text);
        settle(&root, cx);
        send(cx);
        assert!(!the_card().is_sent(), "{text}{starts}");
        assert!(root.read_with(cx, |root, _| root.resends.is_empty()), "{text}{starts}");
        assert!(is_shown(cx, "g2-error"), "{text}{starts}");
        assert_eq!(the_card().error(), Some(Unsent::Refused(why)), "{text}{starts}");

        the_card().set_for_test("what", WORDS);
        settle(&root, cx);
        send(cx);
        assert_eq!(next()["text"], WORDS, "{text}{starts}");
    }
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
            drawn::times(root.transcript_view.entity_id()),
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

    drop(root);

    // Scrolled out of sight, and seen again.
    let mut app = TestAppContext::single();
    let (root, cx) = among_much(&mut app, SUN);
    let stands = |cx: &mut VisualTestContext, how: &str| {
        assert!(!the_card().is_seen(), "{how}");
        let hidden = clock("day");
        frame(cx, 50);
        frame(cx, 50);
        assert_eq!(clock("day"), hidden, "{how}");
    };
    let goes = |cx: &mut VisualTestContext, how: &str| {
        frame(cx, 50);
        assert!(the_card().is_seen(), "{how}");
        let before = clock("day");
        frame(cx, 50);
        assert!(clock("day") > before, "{how}");
    };
    bring(&root, cx, "g2-title", px(400.));
    goes(cx, "scrolled to");
    root.read_with(cx, |root, _| {
        let scroll = &root.detail_ref().expect("open").scroll;
        scroll.set_offset(point(px(0.), px(0.)));
    });
    settle(&root, cx);
    stands(cx, "scrolled away");
    bring(&root, cx, "g2-title", px(400.));
    goes(cx, "scrolled back to");
    drop(root);

    // On a page that is not shown, and shown again.
    let mut app = TestAppContext::single();
    let (root, cx) = paged(&mut app, SUN);
    goes(cx, "on the page shown");
    page(&root, cx, 1);
    stands(cx, "on another page");
    page(&root, cx, 0);
    goes(cx, "on the page shown again");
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

/// The working server of the tests' window, whose session runs `model`, reads GitHub.
fn reads_github(root: &Entity<Root>, cx: &mut VisualTestContext, model: &str) {
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = serde_json::from_value(json!([{"id": "m1", "name": "box", "connected": true,
            "canReadGitHubRefs": true,
            "sessions": [{"sessionId": "s1", "cwd": "/repo", "status": "idle", "managed": true, "model": model}]}]))
        .expect("a machine");
        cx.notify();
    });
}

/// GitHub's answer to `asked`: the pull request of [`LIVE`], whose CI is `checks`.
fn github_says(root: &Entity<Root>, cx: &mut VisualTestContext, asked: &Value, checks: Value) {
    let result: CommandResult = serde_json::from_value(json!({"ok": true, "githubRefs": [{
        "owner": "4rtofl", "repo": "Gasho.GPUI", "number": 636, "item": {
            "kind": "pr", "title": "app の part を動かす", "state": "open", "draft": true,
            "createdAt": "2026-12-20T00:00:00Z", "checks": checks
        }
    }]}))
    .expect("a result");
    let id = asked["requestId"].as_str().expect("an id").to_owned();
    root.update(cx, |root, cx| super::answered(root, &id, &result, cx));
    settle(root, cx);
}

/// `seconds` later.
fn later(root: &Entity<Root>, cx: &mut VisualTestContext, seconds: u64) {
    cx.executor().advance_clock(Duration::from_secs(seconds));
    settle(root, cx);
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
    reads_github(&root, cx, "opus");
    let next = hub(&root, cx, &["github.refs"]);
    // The first read had no answer to come; the next is a minute later.
    for (checks, says) in [
        (json!({"state": "pending", "done": 3, "total": 14}), "CI 3 / 14"),
        (json!({"state": "failure", "done": 9, "total": 14}), "CI が落ちました"),
    ] {
        later(&root, cx, 61);
        let asked = next();
        assert_eq!(
            asked["refs"],
            json!([{"owner": "4rtofl", "repo": "Gasho.GPUI", "number": 636}])
        );
        github_says(&root, cx, &asked, checks);
        assert!(words().contains(says), "{}", words());
        assert!(!is_shown(cx, "g2-live"));
    }
    // GitHub could not be read: what was read stays, and the card says so.
    later(&root, cx, 61);
    let id = next()["requestId"].as_str().expect("an id").to_owned();
    let failed: CommandResult =
        serde_json::from_value(json!({"ok": false, "error": "x", "githubError": "rate-limit"})).expect("a result");
    root.update(cx, |root, cx| super::answered(root, &id, &failed, cx));
    settle(&root, cx);
    assert!(is_shown(cx, "g2-live"));
    assert!(words().contains("CI が落ちました"));
}

// 完了の条件 10: read while it is seen, and no more: not on a page that was turned, nor behind another screen.
#[test]
fn a_pull_request_is_not_read_while_the_card_is_not_seen() {
    let mut app = TestAppContext::single();
    let (root, cx) = paged(&mut app, LIVE);
    // Whether it was asked for in the next minutes.
    let asks = |cx: &mut VisualTestContext| {
        let before = the_card().asked_at();
        for _ in 0..3 {
            cx.executor().advance_clock(Duration::from_secs(61));
            settle(&root, cx);
        }
        the_card().asked_at() != before
    };
    assert!(asks(cx), "seen");
    page(&root, cx, 1);
    assert!(!asks(cx), "on another page");
    page(&root, cx, 0);
    assert!(asks(cx), "seen again");
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.route = Route::Plugins;
        cx.notify();
    });
    settle(&root, cx);
    assert!(!is_shown(cx, "g2-card"));
    assert!(!asks(cx), "behind another screen");
}

// What a drawing has out of its frame is not drawn over what is around it.
#[test]
fn a_drawing_is_cut_at_its_frame() {
    // Its shapes go over the title and the slider.
    const OUT: &str = r##"state many = 3
<Card title="はみ出す">
  <Canvas width={400} height={100} label="枠の外まで">
    <Rect x={-300} y={-300} w={1000} h={1000} fill="#123456" />
  </Canvas>
  <Slider bind={many} label="数" min={1} max={5} step={1} />
  <Text>{`数は ${many}`}</Text>
</Card>"##;
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, OUT);
    assert!(is_shown(cx, "g2-card"), "it is read");
    for width in [500., 1400.] {
        wide(&root, cx, width);
        frame(cx, 16);
        let frame = shown(cx, "g2-picture").dilate(px(1.));
        let (scale, quads) = cx.update(|window, _| (window.scale_factor(), window.painted_quads()));
        let own = gpui::Hsla::from(gpui::rgb(0x123456));
        let painted: Vec<_> = (quads.into_iter())
            .filter(|quad| quad.background.as_solid() == Some(own))
            .map(|quad| {
                quad.bounds
                    .intersect(&quad.content_mask.bounds)
                    .map(|at| px(at.0 / scale))
            })
            .collect();
        assert!(!painted.is_empty(), "{width}: it is drawn");
        for part in painted {
            assert!(
                part.left() >= frame.left()
                    && part.right() <= frame.right()
                    && part.top() >= frame.top()
                    && part.bottom() <= frame.bottom(),
                "{width}: {part:?} in {frame:?}"
            );
        }
    }
}

// 完了の条件 11: a letter is drawn as large a picture as it is; one larger than its drawing is seen no more of.
#[test]
fn the_words_of_a_drawing_are_drawn_no_larger_than_it_is() {
    const LARGE: &str = r#"<Card title="大きい字">
  <Canvas width={400} height={100} label="枠より大きい字">
    <Label x={200} y={50} size={100000} align="center">大</Label>
    <Group x={200} y={50} scale={100000}><Tag x={0} y={0}>札</Tag></Group>
    <Label x={20} y={20} size={12}>小</Label>
  </Canvas>
</Card>"#;
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, LARGE);
    for width in [500., 1400.] {
        wide(&root, cx, width);
        super::picture::written();
        frame(cx, 16);
        redraw(&root, cx);
        let high = shown(cx, "g2-picture").size.height;
        let written = super::picture::written();
        // What is laid out is at whole pixels.
        let near = |size: Pixels| written.iter().any(|written| (*written - size).abs() < px(1.));
        assert!(
            written.iter().all(|size| *size < high + px(1.)),
            "{width}: {written:?} in {high:?}"
        );
        assert!(near(high), "{width}: as high as it is: {written:?} in {high:?}");
        assert!(
            near(high * 0.12),
            "{width}: the small one as it was: {written:?} in {high:?}"
        );
    }
    // A drawing may itself be five times as high as it is wide.
    const HIGH: &str = r#"<Card title="高い絵">
  <Canvas width={400} height={2000} label="とても高い絵">
    <Label x={200} y={1000} size={100000} align="center">大</Label>
  </Canvas>
</Card>"#;
    let mut app = TestAppContext::single();
    let (_, cx) = window(&mut app, HIGH);
    assert!(is_shown(cx, "g2-card"));
    let written = super::picture::written();
    assert!(
        !written.is_empty() && written.iter().all(|size| *size <= px(512.)),
        "{written:?}"
    );
}

// 完了の条件 9 と 11: what is far out of its frame is not drawn, however large it is, and what is seen stays dashed.
#[test]
fn a_drawing_far_larger_than_its_frame_is_drawn_no_further() {
    let canvas = |shapes: &str| {
        format!(r#"<Card title="大きい絵"><Canvas width={{400}} height={{200}} label="絵">{shapes}</Canvas></Card>"#)
    };
    const PLOT: &str = r#"<Card title="待ち時間" source="見本">
  <Plot label="待ち" min={0} max={60}><Series points={range(0, 21).map(i => ({ x: i, y: pow(2, i) }))} dash /></Plot>
</Card>"#;
    const CURVE: &str = r#"<Path d="M0 0 C1e18 0 0 1e18 0 0 C1e12 5 5 1e12 100 100" fill="ink" stroke="c1" />"#;
    for (source, dashed) in [
        (PLOT.to_owned(), true),
        (
            canvas("<Line x1={-1000000} y1={90} x2={1000000} y2={110} dash={[4, 4]} />"),
            true,
        ),
        (canvas("<Line x1={0} y1={90} x2={400} y2={110} dash={[0.01]} />"), false),
        (canvas(&CURVE.repeat(100)), false),
        (
            canvas(
                r#"<Group scale={10000000}><Group scale={10000000}>
<Circle x={0} y={0} r={10000000} stroke="c1" dash={[4, 4]} />
<Rect x={0} y={0} w={10000000} h={10000000} radius={3} rotate={10} fill="c2" />
<Tag x={0} y={0}>札</Tag>
</Group></Group>"#,
            ),
            false,
        ),
    ] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &source);
        super::picture::traced();
        frame(cx, 16);
        redraw(&root, cx);
        assert!(is_shown(cx, "g2-card"), "{source}");
        let traced = super::picture::traced();
        let most = traced.iter().max().copied().unwrap_or(0);
        assert!(!traced.is_empty() && most < 2500, "{most}: {source}");
        // Of the few frames drawn, each.
        assert!(traced.iter().sum::<usize>() < 400_000, "{source}");
        if dashed {
            assert!(most > 15, "its dashes are seen: {traced:?}");
        }
    }
}

// 完了の条件 8 と 9: the values of a card without a clock are not gone through in each frame.
#[test]
fn a_card_without_a_clock_is_not_calculated_as_frames_go_by() {
    for (source, ticks) in [(CHOOSE, false), (SUN, true)] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, source);
        let before = the_card().ticked();
        for _ in 0..5 {
            frame(cx, 16);
            redraw(&root, cx);
        }
        assert_eq!(the_card().ticked() > before, ticks, "{source}");
    }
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
        let mut transcript = root.detail_mut().expect("open").transcript_mut();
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

mod screens;
