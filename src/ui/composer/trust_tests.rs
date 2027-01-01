// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! An orchestrator whose subtasks wait for the person to trust their folders (4rtofl/Gasho.Epic#2185,
//! 4rtofl/Gasho.GPUI#1221) in each app: Gasho Canary's asks in a card of each; Gasho's shows nothing of it.

use gpui::TestAppContext;
use serde_json::{Value, json};

use super::handoff_tests::{drawn, window};

fn request(id: &str, name: &str, at: u64) -> Value {
    json!({
        "id": id, "name": name, "folder": format!("/home/me/repo/{name}"), "at": at,
        "warnings": ["This folder belongs to the repository /home/me/repo", "⚠ It pre-approves 2 tool permissions"]
    })
}

fn asking(requests: Value) -> Value {
    json!({"name": "設計の司令塔", "trustRequests": requests})
}

#[cfg(not(feature = "canary"))]
#[test]
fn gasho_shows_no_card_of_a_folder() {
    let mut app = TestAppContext::single();
    let (_, cx) = window(&mut app, asking(json!([request("t1", "website", 1)])), Value::Null);
    assert!(drawn(cx, "composer-column"));
    assert!(!drawn(cx, "trust-card-t1"));
    assert!(!drawn(cx, "asking-box"));
}

#[cfg(feature = "canary")]
mod canary {
    use gasho_gpui::state::result_lost;
    use gasho_gpui::ws;
    use gpui::{Entity, ScrollDelta, ScrollEvent, VisualTestContext, point, px, size};

    use super::super::super::tab_stops::session_tests::tab_until;
    use super::super::super::test_hub::ws_hub;
    use super::super::super::tests::connect_for_test;
    use super::super::super::{INPUT, Root, Screen};
    use super::super::handoff_tests::canary::{answer, at, open, press, told};
    use super::super::handoff_tests::{machine, settle};
    use super::*;

    const CARD: &str = "trust-card-t1";
    const GO: &str = "trust-go-t1";
    const REFUSE: &str = "trust-refuse-t1";
    const OTHER: &str = "trust-card-t2";

    /// The window of an orchestrator that asks `requests`, on a hub that tells what it is sent of them, and of
    /// the message box.
    fn asked(
        app: &mut TestAppContext,
        requests: Value,
    ) -> (Entity<Root>, &mut VisualTestContext, impl Fn() -> Value + use<>) {
        let (url, next) = ws_hub(&["session.trustFolder", "session.input"]);
        let (root, cx) = window(app, asking(requests), Value::Null);
        root.update(cx, |root, cx| {
            root.path = Ok(crate::ui::home::tile_sort_tests::config_file());
            connect_for_test(root, &url, cx);
        });
        // High enough for the buttons of two cards to be in view.
        cx.simulate_resize(size(px(1400.), px(1400.)));
        settle(&root, cx);
        (root, cx, next)
    }

    fn two() -> Value {
        json!([request("t1", "website", 1), request("t2", "tools", 2)])
    }

    /// The session asks `requests` now, its working server `connected` or not.
    fn now_asks(root: &Entity<Root>, cx: &mut VisualTestContext, requests: Value, connected: bool) {
        let mut machine = machine(&asking(requests), Value::Null);
        machine["connected"] = json!(connected);
        root.update(cx, |root, _| {
            let Screen::Connected(live) = &mut root.screen else {
                unreachable!("the tests' window is connected")
            };
            live.machines.list = serde_json::from_value(json!([machine])).expect("a machine");
        });
        settle(root, cx);
    }

    /// Which request is answered, and how.
    fn of(sent: &Value) -> (&str, bool) {
        assert_eq!((&sent["machine"], &sent["sessionId"]), (&json!("m1"), &json!("s1")));
        let trust = sent["trust"].as_bool().expect("an answer");
        (sent["trustRequest"].as_str().expect("an id"), trust)
    }

    // 完了の条件 1.
    #[test]
    fn the_card_has_the_folder_the_subtask_the_warnings_what_trusting_does_and_two_buttons() {
        let mut app = TestAppContext::single();
        let (_, cx, _next) = asked(&mut app, json!([request("t1", "website", 1)]));
        let (panel, card) = (at(cx, "asking-panel"), at(cx, CARD));
        assert!(
            panel.contains(&card.origin) && panel.contains(&card.bottom_right()),
            "{card:?} in {panel:?}"
        );
        let mut over = card.top();
        for shown in [
            "trust-asks-t1",
            "trust-folder-t1",
            "trust-warning-t1-0",
            "trust-warning-t1-1",
            "trust-about-t1",
            REFUSE,
        ] {
            let part = at(cx, shown);
            assert!(
                card.contains(&part.origin) && card.contains(&part.bottom_right()),
                "{shown}"
            );
            assert!(part.top() >= over, "{shown} is under the one before");
            over = part.bottom();
        }
        assert!(card.contains(&at(cx, GO).center()));
        assert!(!drawn(cx, "trust-changed-t1") && !drawn(cx, "trust-error-t1"));
    }

    // 完了の条件 1: nothing Claude Code points out is cut, and the buttons come after all of it.
    #[test]
    fn long_warnings_are_shown_whole_and_the_buttons_are_scrolled_to_under_them() {
        let mut long = request("t1", "website", 1);
        long["folder"] = json!("/home/me/".to_owned() + &"deep/".repeat(60));
        long["warnings"] = json!(["Allows Bash(rm -rf build). ".repeat(120), "one\ntwo\nthree"]);
        for (width, height) in [(1400., 900.), (480., 800.)] {
            let mut app = TestAppContext::single();
            let (root, cx, _next) = asked(&mut app, json!([long]));
            cx.simulate_resize(size(px(width), px(height)));
            settle(&root, cx);
            assert!(at(cx, "trust-folder-t1").size.height > px(30.), "{width}: in lines");
            assert!(at(cx, "trust-warning-t1-0").size.height > px(100.), "{width}: in lines");
            assert!(
                at(cx, "trust-warning-t1-1").size.height > px(40.),
                "{width}: its own lines"
            );

            let panel = at(cx, "asking-panel");
            assert!(
                at(cx, "pages-room").size.height > px(40.),
                "{width}: the conversation stays"
            );
            assert!(at(cx, "message-box").bottom() <= px(height), "{width}");
            assert!(!panel.contains(&at(cx, GO).center()), "{width}: after all of it");
            cx.simulate_event(ScrollEvent {
                position: panel.center(),
                delta: ScrollDelta::Pixels(point(px(0.), px(-10_000.))),
                ..Default::default()
            });
            settle(&root, cx);
            for button in [REFUSE, GO] {
                assert!(panel.contains(&at(cx, button).center()), "{width}: {button}");
            }
        }
    }

    // 完了の条件 2・4: it waits until gasho-daemon says that the subtask has started, though it is asked no more.
    #[test]
    fn trusted_it_is_sent_once_and_the_card_waits_until_the_subtask_has_started() {
        let mut app = TestAppContext::single();
        let (root, cx, next) = asked(&mut app, two());
        press(&root, cx, GO);
        let sent = next();
        assert_eq!(of(&sent), ("t1", true));
        press(&root, cx, GO);
        press(&root, cx, REFUSE);
        now_asks(&root, cx, json!([request("t2", "tools", 2)]), true);
        assert!(drawn(cx, CARD), "starting");
        assert!(drawn(cx, "trust-refusing-t2"));
        assert!(!drawn(cx, "trust-refusing-t1"), "it can be refused no more");
        press(&root, cx, GO);

        press(&root, cx, "trust-refuse-t2");
        let other = next();
        assert_eq!(of(&other), ("t2", false), "nothing was sent between the two");
        answer(&root, cx, &other, json!({"ok": true}));
        now_asks(&root, cx, json!([]), true);
        assert!(drawn(cx, CARD) && !drawn(cx, OTHER));

        answer(&root, cx, &sent, json!({"ok": true, "sessionId": "s9"}));
        assert!(!drawn(cx, CARD) && !drawn(cx, "asking-box"));
        assert_eq!(told(&root, cx), None);
        root.read_with(cx, |root, _| {
            let session = root.detail_ref().map(|detail| detail.transcript().session_id.clone());
            assert_eq!(session.as_deref(), Some("s1"), "the orchestrator stays open");
        });
    }

    // 完了の条件 3・4.
    #[test]
    fn not_trusted_it_is_sent_once_and_only_its_card_goes() {
        let mut app = TestAppContext::single();
        let (root, cx, next) = asked(&mut app, two());
        press(&root, cx, "trust-refuse-t2");
        let sent = next();
        assert_eq!(of(&sent), ("t2", false));
        press(&root, cx, "trust-refuse-t2");
        press(&root, cx, "trust-go-t2");
        answer(&root, cx, &sent, json!({"ok": true}));
        assert!(!drawn(cx, OTHER), "gone at once");
        assert!(drawn(cx, CARD));
        press(&root, cx, GO);
        assert_eq!(of(&next()), ("t1", true), "nothing was sent between the two");
    }

    // 完了の条件 5.
    #[test]
    fn taken_back_or_answered_on_another_screen_its_card_goes() {
        let mut app = TestAppContext::single();
        let (root, cx, _next) = asked(&mut app, two());
        assert!(at(cx, CARD).bottom() <= at(cx, OTHER).top(), "the oldest first");
        now_asks(&root, cx, json!([request("t2", "tools", 2)]), true);
        assert!(!drawn(cx, CARD) && drawn(cx, OTHER));
        now_asks(&root, cx, json!([]), true);
        assert!(!drawn(cx, OTHER) && !drawn(cx, "asking-box"));
        assert!(drawn(cx, "message-box"));
    }

    // 完了の条件 6.
    #[test]
    fn a_gasho_daemon_that_asks_nothing_leaves_the_message_box_as_it_was() {
        for session in [json!({}), json!({"trustRequests": null}), asking(json!([]))] {
            let mut app = TestAppContext::single();
            let (_, cx) = window(&mut app, session, Value::Null);
            assert!(drawn(cx, "message-box"));
            assert!(!drawn(cx, CARD) && !drawn(cx, "asking-box"));
        }
    }

    // Enter in the message box sends what is written there, and the keys come to 「信頼しない」 before the other.
    #[test]
    fn neither_enter_nor_the_first_button_the_keys_come_to_trusts_the_folder() {
        let mut app = TestAppContext::single();
        let (root, cx, next) = asked(&mut app, json!([request("t1", "website", 1)]));
        cx.update(|window, cx| {
            window.focus(&root.read(cx).focus(INPUT, cx), cx);
            // The tests' root is not told of what is typed, as `Root::new`'s is.
            root.update(cx, |root, cx| {
                let input = root.message_box(cx);
                cx.subscribe_in(&input, window, |root, _, event, window, cx| {
                    root.input_event(INPUT, event, window, cx)
                })
                .detach();
            });
        });
        cx.simulate_keystrokes("enter");
        cx.simulate_input("続けて");
        cx.simulate_keystrokes("enter");
        settle(&root, cx);
        assert_eq!(next()["text"], json!("続けて"), "nothing was sent before");
        assert!(drawn(cx, GO));
        let came = tab_until(&root, cx, |at| at.starts_with("over:trust-"));
        assert_eq!(came, "over:trust-refuse-t1");
        cx.simulate_keystrokes("enter");
        assert_eq!(of(&next()), ("t1", false), "nothing was sent between the two");
    }

    #[test]
    fn what_could_not_start_is_told_with_its_name_once_its_card_is_gone() {
        let why = "起動できませんでした。";
        for left in [false, true] {
            let mut app = TestAppContext::single();
            let (root, cx, next) = asked(&mut app, json!([request("t1", "website", 1)]));
            press(&root, cx, GO);
            let sent = next();
            now_asks(&root, cx, json!([]), true);
            if left {
                open(&root, cx, "s2");
            }
            answer(&root, cx, &sent, json!({"ok": false, "error": why}));
            assert!(!drawn(cx, CARD));
            assert_eq!(
                told(&root, cx),
                Some(format!("「website」のフォルダーの信頼：{why}")),
                "left: {left}"
            );
        }
    }

    // Claude Code points out something else by then: nothing was trusted, and it is asked again in the same place.
    #[test]
    fn asked_again_with_other_warnings_the_new_card_says_so_and_is_answered_by_its_own_id() {
        let mut app = TestAppContext::single();
        let (root, cx, next) = asked(&mut app, json!([request("t1", "website", 1)]));
        press(&root, cx, GO);
        let sent = next();
        let mut anew = request("t3", "website", 1);
        anew["warnings"] = json!(["⚠ This folder runs 1 hook"]);
        now_asks(&root, cx, json!([anew]), true);
        answer(
            &root,
            cx,
            &sent,
            json!({"ok": false, "error": "注意書きが変わりました。"}),
        );
        assert!(!drawn(cx, CARD) && drawn(cx, "trust-card-t3"));
        assert!(drawn(cx, "trust-changed-t3"));
        assert_eq!(told(&root, cx), None, "the card says it");
        press(&root, cx, "trust-go-t3");
        assert_eq!(of(&next()), ("t3", true));
    }

    // Whether it was taken is not known: the card says so, and it can be answered again while it is asked.
    #[test]
    fn the_connection_lost_before_the_answer_came_it_says_so_and_can_be_answered_again() {
        let mut app = TestAppContext::single();
        let (root, cx, next) = asked(&mut app, json!([request("t1", "website", 1)]));
        press(&root, cx, GO);
        next();
        root.update(cx, |root, cx| {
            root.ws_event(ws::Event::Reconnecting { error: "lost".into() }, cx);
        });
        settle(&root, cx);
        assert!(drawn(cx, "trust-error-t1"));
        press(&root, cx, REFUSE);
        assert_eq!(of(&next()), ("t1", false));

        // Lost again with another session open, it says whose it is.
        open(&root, cx, "s2");
        root.update(cx, |root, cx| {
            root.ws_event(ws::Event::Reconnecting { error: "lost".into() }, cx);
        });
        settle(&root, cx);
        let says = format!("「website」のフォルダーの信頼：{}", result_lost());
        assert_eq!(told(&root, cx), Some(says));
    }

    // Its working server is offline: nothing can be answered until it is back.
    #[test]
    fn with_its_working_server_offline_nothing_is_sent() {
        let mut app = TestAppContext::single();
        let (root, cx, next) = asked(&mut app, json!([request("t1", "website", 1)]));
        now_asks(&root, cx, json!([request("t1", "website", 1)]), false);
        press(&root, cx, GO);
        now_asks(&root, cx, json!([request("t1", "website", 1)]), true);
        press(&root, cx, REFUSE);
        assert_eq!(of(&next()), ("t1", false), "nothing was sent before");
    }
}
