// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A session whose usage limit is near or reached (4rtofl/Gasho.Epic#1737, 4rtofl/Gasho.GPUI#898) in each app: Gasho
//! Canary's says what a worker's work went to another model for, and asks an orchestrator's person whether another
//! model goes on; Gasho's shows nothing of either.

use std::time::Duration;

#[cfg(feature = "canary")]
use gasho_gpui::{state::result_lost, ws};
#[cfg(feature = "canary")]
use gpui::{Bounds, Modifiers, Pixels, ScrollDelta, ScrollEvent, point};
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};

#[cfg(feature = "canary")]
use super::super::Route;
use super::super::anim::set_motion_reduced;
#[cfg(feature = "canary")]
use super::super::detail::PAGE_UNDER_COMPOSER;
use super::super::parts::window_for_test;
#[cfg(feature = "canary")]
use super::super::tab_stops::session_tests::{at as focused, tab, tab_until};
#[cfg(feature = "canary")]
use super::super::test_hub::ws_hub;
#[cfg(feature = "canary")]
use super::super::tests::{connect_for_test, hub_event};
use super::super::{Root, Screen, tests::root_for_test};

const CARD: &str = "handoff-card";
const NOTE: &str = "rerouted";

/// 96% of a week's limit of Claude Code's, which starts again in 2100.
fn week() -> Value {
    json!({
        "agent": "claude", "window": {"minutes": 10080}, "kind": "near", "percent": 96, "resetsAt": 4_102_444_800_000_i64
    })
}

fn astra() -> Value {
    json!({"agent": "codex", "model": "gpt-6.3-astra"})
}

#[cfg(feature = "canary")]
fn sol() -> Value {
    json!({"agent": "codex", "model": "gpt-6.2-sol"})
}

fn handoff(candidates: Value) -> Value {
    json!({"name": "設計の司令塔", "handoff": {"id": "h1", "limit": week(), "candidates": candidates}})
}

/// The machine m1, whose gasho-daemon says `limits` of what it has built in, with the session s1 of `session`'s fields.
pub(super) fn machine(session: &Value, limits: Value) -> Value {
    let mut s1 = json!({
        "sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle", "model": "Opus 5.5"
    });
    let fields = session.as_object().expect("an object").clone();
    s1.as_object_mut().expect("an object").extend(fields);
    json!({
        "id": "m1", "name": "box", "connected": true, "canLaunch": true, "daemonVersion": "1.400.0",
        "orchestrationDefaults": {"models": [], "roles": [], "limits": limits},
        "agents": {"codex": {"canLaunch": true, "status": "available", "models": [
            {"id": "gpt-6.3-astra", "name": "GPT-6.3 Astra", "efforts": []},
            {"id": "gpt-6.2-sol", "name": "GPT-6.2 Sol", "efforts": []}
        ]}},
        "sessions": [s1]
    })
}

/// A window on the session s1 of `session`'s fields, its conversation shown a turn at a time.
pub(super) fn window(
    app: &mut TestAppContext,
    session: Value,
    limits: Value,
) -> (Entity<Root>, &mut VisualTestContext) {
    let machine = machine(&session, limits);
    let said = |uuid: &str, role: &str, text: &str| json!({"uuid": uuid, "role": role, "blocks": [{"type": "text", "text": text}]});
    let entries = json!([
        said("e0", "user", "直して"),
        said("a0", "assistant", &"一つの段落。\n\n".repeat(60))
    ]);
    let (root, cx) = window_for_test(app, move |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = serde_json::from_value(json!([machine])).expect("a machine");
        live.follow_open_session();
        let mut transcript = live.detail.as_mut().expect("the session is open").transcript_mut();
        transcript.loaded = true;
        transcript.entries = serde_json::from_value(entries).expect("entries");
        transcript.total = 2;
        transcript.turns =
            serde_json::from_value(json!([{"index": 0, "uuid": "e0", "prompt": "直して"}])).expect("turns");
        drop(transcript);
        root
    });
    cx.update(|window, cx| {
        window.activate_window();
        set_motion_reduced(cx, true);
    });
    cx.simulate_resize(size(px(1400.), px(900.)));
    settle(&root, cx);
    (root, cx)
}

pub(super) fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.executor().advance_clock(Duration::from_millis(500));
        root.update(cx, |root, cx| {
            root.redraw_conversation(cx);
            cx.notify();
        });
        cx.run_until_parked();
    }
}

pub(super) fn drawn(cx: &mut VisualTestContext, selector: &'static str) -> bool {
    cx.debug_bounds(selector).is_some()
}

/// The shares at which gasho-daemon says a limit is near.
fn shares() -> Value {
    json!({"worker": 90, "commander": 95})
}

// 完了の条件 6.
#[cfg(not(feature = "canary"))]
#[test]
fn gasho_shows_nothing_of_a_limit() {
    let mut session = handoff(json!([astra()]));
    session["rerouted"] = json!([{"from": astra(), "limit": week()}]);
    let mut app = TestAppContext::single();
    let (_, cx) = window(&mut app, session, shares());
    assert!(drawn(cx, "composer-column"));
    assert!(!drawn(cx, CARD));
    assert!(!drawn(cx, NOTE));
}

#[cfg(feature = "canary")]
pub(super) mod canary {
    use super::*;

    const ASTRA: &str = "handoff-to-codex//gpt-6.3-astra";
    const SOL: &str = "handoff-to-codex//gpt-6.2-sol";

    pub(in crate::ui::composer) fn at(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
        cx.debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector} is drawn"))
    }

    pub(in crate::ui::composer) fn press(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &'static str) {
        let place = at(cx, selector).center();
        cx.simulate_click(place, Modifiers::none());
        settle(root, cx);
    }

    /// The window of an orchestrator that can be handed over to `candidates`, on a hub that tells what it is sent.
    fn asked(
        app: &mut TestAppContext,
        candidates: Value,
    ) -> (Entity<Root>, &mut VisualTestContext, impl Fn() -> Value + use<>) {
        let (url, next) = ws_hub(&["session.handoff"]);
        let (root, cx) = window(app, handoff(candidates), shares());
        root.update(cx, |root, cx| {
            root.path = Ok(crate::ui::home::tile_sort_tests::config_file());
            connect_for_test(root, &url, cx);
        });
        settle(&root, cx);
        (root, cx, next)
    }

    pub(in crate::ui::composer) fn answer(
        root: &Entity<Root>,
        cx: &mut VisualTestContext,
        sent: &Value,
        result: Value,
    ) {
        let event = json!({
            "type": "command.result", "requestId": sent["requestId"], "machine": "m1", "result": result
        });
        root.update(cx, |root, cx| root.ws_event(hub_event(event), cx));
        settle(root, cx);
    }

    fn route(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<String> {
        root.read_with(cx, |root, _| {
            let Screen::Connected(live) = &root.screen else {
                unreachable!()
            };
            match &live.route {
                Route::Session { session_id, .. } => Some(session_id.clone()),
                _ => None,
            }
        })
    }

    // 完了の条件 6: nothing is there where nothing is told, nor a card that could not be answered: a gasho-hub that does
    // not take the answer leaves out the limits of what is built in.
    #[test]
    fn nothing_is_shown_where_nothing_is_told_or_no_answer_is_taken() {
        for (session, limits) in [
            (json!({}), shares()),
            (json!({"rerouted": []}), shares()),
            (handoff(json!([astra()])), Value::Null),
        ] {
            let mut app = TestAppContext::single();
            let (_, cx) = window(&mut app, session, limits);
            assert!(drawn(cx, "composer-column"));
            assert!(!drawn(cx, CARD));
            assert!(!drawn(cx, NOTE));
        }
    }

    // 完了の条件 2.
    #[test]
    fn a_worker_says_each_model_its_work_went_on_from() {
        let mut app = TestAppContext::single();
        let limit = json!({"agent": "codex", "window": {"minutes": 10080}, "kind": "reached"});
        let rerouted = json!([{"from": astra(), "limit": limit}, {"from": sol(), "limit": week()}]);
        let (root, cx) = window(&mut app, json!({"rerouted": rerouted}), shares());
        let note = at(cx, NOTE);
        assert!(note.contains(&at(cx, "rerouted-0").center()));
        assert!(at(cx, "rerouted-0").bottom() <= at(cx, "rerouted-1").top());
        assert!(!drawn(cx, "rerouted-2"));
        assert!(note.bottom() <= at(cx, "pages-room").top(), "over the conversation");
        let said = root.read_with(cx, |root, _| {
            let Screen::Connected(live) = &root.screen else {
                unreachable!()
            };
            let (machine, session) = live.open_session().expect("s1 is open");
            super::super::super::rerouted::said(machine, session)
        });
        assert_eq!(
            said,
            [
                (
                    "GPT-6.3 Astra から GPT-6.2 Sol に替えました".to_owned(),
                    "Codex の週の上限に達したため".to_owned()
                ),
                (
                    "GPT-6.2 Sol から Opus 5.5 に替えました".to_owned(),
                    "Claude Code の週の上限を 96% 使っていたため".to_owned()
                ),
            ]
        );
    }

    // However often its work went on elsewhere, the conversation and the message box stay in the window, and what does
    // not fit is scrolled to.
    #[test]
    fn a_long_history_of_models_scrolls_and_leaves_the_conversation_its_room() {
        for (width, height) in [(1400., 700.), (400., 700.), (1400., 480.)] {
            let case = format!("{width} × {height}");
            let mut app = TestAppContext::single();
            let rerouted: Vec<Value> = (0..60).map(|_| json!({"from": astra(), "limit": week()})).collect();
            let (root, cx) = window(&mut app, json!({"rerouted": rerouted}), shares());
            cx.simulate_resize(size(px(width), px(height)));
            settle(&root, cx);
            let note = at(cx, NOTE);
            assert!(note.size.height <= px(140.), "{case}: {note:?}");
            assert!(at(cx, "pages-room").size.height >= px(40.), "{case}");
            assert!(at(cx, "message-box").bottom() <= px(height), "{case}");
            assert!(note.contains(&at(cx, "rerouted-0").center()), "{case}");
            assert!(!note.contains(&at(cx, "rerouted-59").center()), "{case}");
            cx.simulate_event(ScrollEvent {
                position: note.center(),
                delta: ScrollDelta::Pixels(point(px(0.), px(-10_000.))),
                ..Default::default()
            });
            settle(&root, cx);
            assert!(note.contains(&at(cx, "rerouted-59").center()), "{case}");
        }
    }

    // 完了の条件 3.
    #[test]
    fn an_orchestrator_near_its_limit_has_one_card_with_the_first_model_picked() {
        let mut app = TestAppContext::single();
        let (_, cx, _next) = asked(&mut app, json!([astra(), sol()]));
        let card = at(cx, CARD);
        for shown in [
            "handoff-happened",
            "handoff-about",
            ASTRA,
            SOL,
            "handoff-keep",
            "handoff-go",
        ] {
            assert!(card.contains(&at(cx, shown).center()), "{shown}");
        }
        assert!(drawn(cx, "handoff-picked-codex//gpt-6.3-astra"));
        assert!(!drawn(cx, "handoff-picked-codex//gpt-6.2-sol"));
    }

    // As what the agent asks is (4rtofl/Gasho.Epic#1751): the box stays under it to write in.
    #[test]
    fn the_card_is_at_the_top_of_the_message_box_in_its_frame() {
        let mut app = TestAppContext::single();
        let (root, cx, next) = asked(&mut app, json!([astra(), sol()]));
        let (frame, panel, field) = (at(cx, "asking-box"), at(cx, "asking-panel"), at(cx, "message-box"));
        assert_eq!(
            (panel.left(), panel.right(), panel.top()),
            (frame.left(), frame.right(), frame.top())
        );
        assert_eq!(
            (field.left(), field.right(), field.bottom()),
            (frame.left(), frame.right(), frame.bottom())
        );
        assert_eq!(field.top(), panel.bottom(), "{panel:?} {field:?}");
        let card = at(cx, CARD);
        assert!(
            panel.contains(&card.origin) && panel.contains(&card.bottom_right()),
            "{card:?} in {panel:?}"
        );
        // The conversation goes on under its corners, as under those of the box alone.
        let room = at(cx, "pages-room").bottom() - frame.top();
        assert!(room > px(0.) && room <= px(PAGE_UNDER_COMPOSER), "{room:?}");

        press(&root, cx, "handoff-keep");
        let sent = next();
        answer(&root, cx, &sent, json!({"ok": true}));
        assert!(!drawn(cx, "asking-box"));
        assert_eq!(
            at(cx, "message-box").bottom(),
            field.bottom(),
            "the box stays where it is"
        );
    }

    // What the agent asks meanwhile stays next to the box, and the card is over it. Where the window is too low for
    // both, they scroll as one, and the keys bring what they come to into view.
    #[test]
    fn what_the_agent_asks_meanwhile_is_under_the_card_in_the_same_frame() {
        let mut session = handoff(json!([astra(), sol()]));
        session["status"] = json!("waiting");
        session["permissionRequests"] =
            json!([{"id": "p1", "toolName": "Bash", "input": "{\"command\":\"ls\"}", "summary": "ls"}]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, session, shares());
        let (panel, card, request) = (at(cx, "asking-panel"), at(cx, CARD), at(cx, "permission-card"));
        assert!(card.bottom() <= request.top(), "{card:?} {request:?}");
        for part in [card, request] {
            assert!(
                panel.contains(&part.origin) && panel.contains(&part.bottom_right()),
                "{part:?} in {panel:?}"
            );
        }

        cx.simulate_resize(size(px(720.), px(480.)));
        settle(&root, cx);
        let field = at(cx, "message-box");
        assert!(field.bottom() <= px(480.), "{field:?}");
        let in_view = |cx: &mut VisualTestContext, selector| {
            settle(&root, cx);
            let (panel, part) = (at(cx, "asking-panel"), at(cx, selector));
            assert!(
                part.top() >= panel.top() - px(1.) && part.bottom() <= panel.bottom() + px(1.),
                "{selector}: {part:?} in {panel:?}"
            );
        };
        tab_until(&root, cx, |at| at == "over:allow-p1");
        in_view(cx, "allow-0");
        let mut back = 0;
        while focused(&root, cx) != "over:handoff-to-h1" {
            tab(&root, cx, true);
            back += 1;
            assert!(back < 10, "Shift+Tab came to {}", focused(&root, cx));
        }
        in_view(cx, ASTRA);
    }

    // 完了の条件 4.
    #[test]
    fn the_model_picked_goes_on_in_a_session_of_its_own_which_opens() {
        let mut app = TestAppContext::single();
        let (root, cx, next) = asked(&mut app, json!([astra(), sol()]));
        press(&root, cx, SOL);
        assert!(drawn(cx, "handoff-picked-codex//gpt-6.2-sol"));
        press(&root, cx, "handoff-go");
        let sent = next();
        assert_eq!(
            (&sent["machine"], &sent["sessionId"], &sent["handoff"], &sent["to"]),
            (&json!("m1"), &json!("s1"), &json!("h1"), &sol())
        );
        // Not started: why is said, and the card stays, to be pressed again.
        answer(
            &root,
            cx,
            &sent,
            json!({"ok": false, "error": "起動できませんでした。"}),
        );
        assert!(drawn(cx, "handoff-error"));
        assert!(drawn(cx, "handoff-picked-codex//gpt-6.2-sol"));
        assert_eq!(route(&root, cx).as_deref(), Some("s1"));

        press(&root, cx, "handoff-go");
        let again = next();
        assert_eq!(again["to"], sol());
        assert!(!drawn(cx, "handoff-error"));
        answer(&root, cx, &again, json!({"ok": true, "sessionId": "s9"}));
        assert_eq!(route(&root, cx).as_deref(), Some("s9"));
    }

    /// What is told at the top of the screen.
    pub(in crate::ui::composer) fn told(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<String> {
        let told = root.read_with(cx, |root, _| root.notice.as_ref().map(ToString::to_string));
        assert_eq!(drawn(cx, "notice-text"), told.is_some());
        told
    }

    pub(in crate::ui::composer) fn open(root: &Entity<Root>, cx: &mut VisualTestContext, session_id: &str) {
        root.update(cx, |root, cx| root.open_session("m1", session_id, cx));
        settle(root, cx);
    }

    const LEFT_WAITING: &str = "前のセッションは、確認を待ったまま残っています。";

    #[test]
    fn what_is_told_of_a_handoff_that_went_well_is_over_the_session_that_opens() {
        let mut app = TestAppContext::single();
        let (root, cx, next) = asked(&mut app, json!([astra()]));
        press(&root, cx, "handoff-go");
        let sent = next();
        answer(
            &root,
            cx,
            &sent,
            json!({"ok": true, "sessionId": "s9", "warning": LEFT_WAITING}),
        );
        assert_eq!(route(&root, cx).as_deref(), Some("s9"));
        assert_eq!(told(&root, cx).as_deref(), Some(LEFT_WAITING));
    }

    // Another session is open by the time it is answered: that one stays, and what there is to tell says whose it is.
    #[test]
    fn answered_with_another_session_open_it_says_whose_it_is_and_opens_nothing() {
        let why = "前のセッションを止められなかったので、引き継いでいません。";
        for (result, says) in [
            (json!({"ok": false, "error": why}), Some(why)),
            (
                json!({"ok": true, "sessionId": "s9", "warning": LEFT_WAITING}),
                Some(LEFT_WAITING),
            ),
            (json!({"ok": true, "sessionId": "s9"}), None),
        ] {
            let mut app = TestAppContext::single();
            let (root, cx, next) = asked(&mut app, json!([astra()]));
            press(&root, cx, "handoff-go");
            let sent = next();
            open(&root, cx, "s2");
            answer(&root, cx, &sent, result);
            assert_eq!(route(&root, cx).as_deref(), Some("s2"));
            let says = says.map(|says| format!("「設計の司令塔」の引き継ぎ：{says}"));
            assert_eq!(told(&root, cx), says);
        }
    }

    // Back before it is answered, it is as if the session had stayed open: nothing more is sent, and the card says how
    // it went.
    #[test]
    fn back_in_the_session_before_it_is_answered_the_card_still_waits() {
        let mut app = TestAppContext::single();
        let (root, cx, next) = asked(&mut app, json!([astra(), sol()]));
        press(&root, cx, SOL);
        press(&root, cx, "handoff-go");
        let sent = next();
        open(&root, cx, "s2");
        assert!(!drawn(cx, CARD));
        open(&root, cx, "s1");
        press(&root, cx, "handoff-keep");
        answer(
            &root,
            cx,
            &sent,
            json!({"ok": false, "error": "起動できませんでした。"}),
        );
        assert!(drawn(cx, "handoff-error"));
        assert!(drawn(cx, "handoff-picked-codex//gpt-6.2-sol"));
        assert_eq!(told(&root, cx), None);
        press(&root, cx, "handoff-go");
        assert_eq!(next()["to"], sol(), "nothing was sent between the two");
    }

    #[test]
    fn the_connection_lost_with_another_session_open_says_whose_handoff_is_not_known() {
        let mut app = TestAppContext::single();
        let (root, cx, next) = asked(&mut app, json!([astra()]));
        press(&root, cx, "handoff-go");
        next();
        open(&root, cx, "s2");
        root.update(cx, |root, cx| {
            root.ws_event(ws::Event::Reconnecting { error: "lost".into() }, cx);
        });
        settle(&root, cx);
        assert_eq!(route(&root, cx).as_deref(), Some("s2"));
        let says = format!("「設計の司令塔」の引き継ぎ：{}", result_lost());
        assert_eq!(told(&root, cx), Some(says));
    }

    // While it is answered nothing else is sent, and one whose answer is lost can be sent again.
    #[test]
    fn it_is_answered_once_and_again_after_the_connection_was_lost_in_it() {
        let mut app = TestAppContext::single();
        let (root, cx, next) = asked(&mut app, json!([astra(), sol()]));
        press(&root, cx, "handoff-go");
        assert_eq!(next()["to"], astra());
        press(&root, cx, "handoff-go");
        press(&root, cx, "handoff-keep");
        press(&root, cx, SOL);
        assert!(drawn(cx, "handoff-picked-codex//gpt-6.3-astra"), "as it was sent");
        root.update(cx, |root, _| root.detail_mut().unwrap().connection_lost());
        settle(&root, cx);
        assert!(drawn(cx, "handoff-error"));
        press(&root, cx, SOL);
        press(&root, cx, "handoff-go");
        assert_eq!(next()["to"], sol(), "nothing was sent between the two");
    }

    // 完了の条件 5.
    #[test]
    fn kept_as_it_is_it_says_so_with_no_model_and_the_card_goes() {
        let mut app = TestAppContext::single();
        let (root, cx, next) = asked(&mut app, json!([astra()]));
        press(&root, cx, "handoff-keep");
        let sent = next();
        assert_eq!(sent["handoff"], json!("h1"));
        assert_eq!(sent.get("to"), None);
        answer(&root, cx, &sent, json!({"ok": true}));
        assert!(!drawn(cx, CARD));
        assert_eq!(route(&root, cx).as_deref(), Some("s1"));

        // Another one is asked as the first was.
        let mut later = handoff(json!([astra()]));
        later["handoff"]["id"] = json!("h2");
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!()
            };
            live.machines.list = serde_json::from_value(json!([machine(&later, shares())])).unwrap();
        });
        settle(&root, cx);
        assert!(drawn(cx, CARD));
    }

    // With no model to hand over to there is nothing to pick: the card only closes.
    #[test]
    fn with_no_model_to_go_on_it_can_only_be_closed() {
        let mut app = TestAppContext::single();
        let (root, cx, next) = asked(&mut app, json!([]));
        assert!(drawn(cx, "handoff-about"));
        assert!(!drawn(cx, "handoff-go"));
        press(&root, cx, "handoff-keep");
        let sent = next();
        assert_eq!(sent.get("to"), None);
        answer(&root, cx, &sent, json!({"ok": true}));
        assert!(!drawn(cx, CARD));
    }

    // Tab goes from the models, whose arrows pick one, to the two buttons.
    #[test]
    fn the_keys_pick_a_model_and_hand_over() {
        let mut app = TestAppContext::single();
        let (root, cx, next) = asked(&mut app, json!([astra(), sol()]));
        tab_until(&root, cx, |at| at == "over:handoff-to-h1");
        cx.simulate_keystrokes("down");
        settle(&root, cx);
        assert!(drawn(cx, "handoff-picked-codex//gpt-6.2-sol"));
        tab_until(&root, cx, |at| at == "over:handoff-go-h1");
        cx.simulate_keystrokes("enter");
        assert_eq!(next()["to"], sol());
    }

    // In a narrow window, and with more models than there is room for, the card leaves the conversation its room: the
    // models scroll, and the buttons stay in it.
    #[test]
    fn the_card_stays_in_a_small_window_with_many_models() {
        let many: Vec<Value> = (0..20)
            .map(|i| json!({"agent": "codex", "model": format!("model-{i}")}))
            .collect();
        for (width, height) in [(1400., 900.), (480., 800.)] {
            let mut app = TestAppContext::single();
            let (root, cx, _next) = asked(&mut app, json!(many));
            cx.simulate_resize(size(px(width), px(height)));
            settle(&root, cx);
            let card = at(cx, CARD);
            assert!(card.size.height <= px(height / 2.), "{card:?}");
            assert!(card.left() >= px(0.) && card.right() <= px(width), "{card:?}");
            for shown in ["handoff-happened", "handoff-about", "handoff-keep", "handoff-go"] {
                let part = at(cx, shown);
                assert!(card.contains(&part.origin), "{shown}: {part:?} in {card:?}");
                assert!(card.contains(&part.bottom_right()), "{shown}: {part:?} in {card:?}");
            }
            assert!(at(cx, "pages-room").size.height > px(100.), "{width}");
        }
    }

    // In a low window the models give way first: the conversation keeps some lines, and in the lowest a window goes
    // (`window_min_size`) the box to write in stays in it.
    #[test]
    fn in_a_low_window_the_models_leave_room_for_the_conversation_and_the_box() {
        let mut app = TestAppContext::single();
        let (root, cx, _next) = asked(
            &mut app,
            json!([astra(), sol(), {"agent": "codex", "model": "gpt-6-luna"}]),
        );
        cx.simulate_resize(size(px(1280.), px(620.)));
        settle(&root, cx);
        let (room, frame) = (at(cx, "pages-room"), at(cx, "asking-box"));
        assert!(frame.top() - room.top() > px(40.), "{room:?} {frame:?}");

        cx.simulate_resize(size(px(720.), px(480.)));
        settle(&root, cx);
        let (panel, field) = (at(cx, "asking-panel"), at(cx, "message-box"));
        assert!(panel.bottom() <= field.top(), "{panel:?} {field:?}");
        assert!(field.bottom() <= px(480.), "{field:?}");
    }
}
