// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The Reactions screen by the keys, as gasho-web's, whose rows, switch and buttons are `button`s: Tab goes through the
//! list, the heading of the conversation open and its posts, and Enter and Space press the one it is at.

use gpui::{Entity, TestAppContext, VisualTestContext};
use serde_json::json;

use super::super::dialogs::Dialog;
use super::super::sidebar::heading::tests::connect_to;
use super::super::tab_stops::session_tests::{at, press_and_let_go, round_from_the_box, settle, tab, tab_to};
use super::super::{INPUT, Root, Route};
use super::Pane;
use super::screen_tests::{HOUR, T, answer, live, run, turn, window};

/// The screen of [`window`], with the conversation of ci-fix open.
fn screen(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window(app, 1280., true, Route::Automations);
    cx.update(|window, _| window.activate_window());
    settle(&root, cx);
    (root, cx)
}

/// The conversation open, by its Reaction's id; none, and the records are.
fn open(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<String> {
    root.read_with(cx, |root, _| match &root.reactions.pane {
        Pane::Chat { id, .. } => Some(id.clone()),
        Pane::Runs => None,
        // The one opened last.
        Pane::Latest => Some("a1".into()),
    })
}

/// Whether the dialog that makes or changes a Reaction is open.
fn dialog(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    root.update(cx, |root, cx| {
        matches!(live(root).dialog(cx), Some(Dialog::Reaction(_)))
    })
}

/// The screen's own controls among those `gone` through.
fn of_the_screen(gone: &[String]) -> Vec<&str> {
    gone.iter().filter_map(|at| at.strip_prefix("automations:")).collect()
}

#[gpui::test]
fn tab_goes_through_the_list_and_the_heading_of_the_conversation(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    let gone = round_from_the_box(&root, cx, false);
    let expected = [
        "reaction-new",
        "reaction-runs",
        "reaction-row-m1/a2",
        "reaction-row-m1/a1",
        "reaction-switch",
        "reaction-run",
        "reaction-edit",
        "reaction-remove",
    ];
    assert_eq!(of_the_screen(&gone), expected, "{gone:?}");
    let mut back = round_from_the_box(&root, cx, true);
    back.reverse();
    assert_eq!(back, gone);
}

// gasho-web's button is `disabled` while no working server that keeps Reactions is connected: Tab passes it by.
#[gpui::test]
fn tab_passes_the_button_that_makes_one_by_while_no_working_server_is_connected(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    for connected in [false, true] {
        root.update(cx, |root, _| live(root).machines.list[0].connected = connected);
        settle(&root, cx);
        tab_to(&root, cx, "automations:reaction-runs");
        tab(&root, cx, true);
        let before = at(&root, cx);
        assert_eq!(before == "automations:reaction-new", connected, "{before}");
    }
}

#[gpui::test]
fn enter_opens_the_conversation_or_the_records_of_the_row_tab_comes_to(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    tab_to(&root, cx, "automations:reaction-row-m1/a2");
    assert_eq!(open(&root, cx).as_deref(), Some("a1"), "Tab opens nothing by itself");
    press_and_let_go(&root, cx, "enter");
    assert_eq!(open(&root, cx).as_deref(), Some("a2"));
    settle(&root, cx);
    assert_eq!(
        at(&root, cx),
        "automations:reaction-row-m1/a2",
        "the row keeps the keys"
    );
    // A draft: it is not switched, nor run.
    let gone = round_from_the_box(&root, cx, false);
    let heading = of_the_screen(&gone).split_off(4);
    assert_eq!(heading, ["reaction-edit", "reaction-remove"], "{gone:?}");

    tab_to(&root, cx, "automations:reaction-runs");
    press_and_let_go(&root, cx, "space");
    assert_eq!(open(&root, cx), None);
}

#[gpui::test]
fn enter_goes_back_to_the_list_of_a_narrow_window(app: &mut TestAppContext) {
    let (root, cx) = window(app, 600., true, Route::Automations);
    cx.update(|window, _| window.activate_window());
    settle(&root, cx);
    tab_to(&root, cx, "automations:reaction-row-m1/a2");
    press_and_let_go(&root, cx, "enter");
    assert_eq!(open(&root, cx).as_deref(), Some("a2"));
    settle(&root, cx);
    tab_to(&root, cx, "automations:reactions-back");
    press_and_let_go(&root, cx, "enter");
    assert!(root.read_with(cx, |root, _| root.reactions.pane == Pane::Latest));
}

#[gpui::test]
fn the_buttons_of_the_heading_are_pressed_by_the_keys(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    let sent = root.update(cx, |root, cx| {
        connect_to(root, vec!["automation.set", "automation.run", "automation.remove"], cx)
    });
    // With the focus in the message box, none of them is pressed.
    let message = root.read_with(cx, |root, cx| root.focus(INPUT, cx));
    cx.update(|window, cx| window.focus(&message, cx));
    for key in ["enter", "space"] {
        press_and_let_go(&root, cx, key);
        assert!(!dialog(&root, cx), "{key}");
        assert_eq!(open(&root, cx).as_deref(), Some("a1"), "{key}");
        assert!(
            root.read_with(cx, |root, _| root.reactions.confirm_remove.is_none()),
            "{key}"
        );
    }

    tab_to(&root, cx, "automations:reaction-switch");
    press_and_let_go(&root, cx, "enter");
    let wire = sent().expect("the switch");
    assert_eq!(
        (&wire["type"], &wire["id"], &wire["enabled"]),
        (&json!("automation.set"), &json!("a1"), &json!(false))
    );
    answer(&root, cx, &wire, json!({"ok": true}));
    tab_to(&root, cx, "automations:reaction-run");
    press_and_let_go(&root, cx, "space");
    let wire = sent().expect("今すぐ動かす");
    assert_eq!(
        (&wire["type"], &wire["id"]),
        (&json!("automation.run"), &json!("a1")),
        "nothing was sent before"
    );
    answer(&root, cx, &wire, json!({"ok": true}));

    // The button pressed goes, and Tab goes on from where it was, to those that took its place.
    let asked = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        root.read_with(cx, |root, _| root.reactions.confirm_remove.is_some())
    };
    tab_to(&root, cx, "automations:reaction-remove");
    press_and_let_go(&root, cx, "enter");
    settle(&root, cx);
    press_and_let_go(&root, cx, "enter");
    assert!(asked(&root, cx));
    assert!(
        !root.read_with(cx, |root, _| root.reactions.removing("m1/a1")),
        "Enter again removes nothing"
    );
    tab(&root, cx, false);
    assert_eq!(at(&root, cx), "automations:reaction-remove-yes");
    tab(&root, cx, false);
    assert_eq!(at(&root, cx), "automations:reaction-remove-no");
    press_and_let_go(&root, cx, "enter");
    assert!(!asked(&root, cx));
    settle(&root, cx);
    tab(&root, cx, false);
    assert_eq!(at(&root, cx), "automations:reaction-switch");
    tab_to(&root, cx, "automations:reaction-remove");
    press_and_let_go(&root, cx, "enter");
    settle(&root, cx);
    tab(&root, cx, false);
    press_and_let_go(&root, cx, "enter");
    let wire = sent().expect("削除する");
    assert_eq!(
        (&wire["type"], &wire["id"]),
        (&json!("automation.remove"), &json!("a1"))
    );
}

#[gpui::test]
fn enter_opens_the_dialog_that_makes_or_changes_one(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    for button in ["reaction-new", "reaction-edit"] {
        tab_to(&root, cx, &format!("automations:{button}"));
        press_and_let_go(&root, cx, "enter");
        assert!(dialog(&root, cx), "{button}");
        settle(&root, cx);
        press_and_let_go(&root, cx, "escape");
        assert!(!dialog(&root, cx), "{button}");
        settle(&root, cx);
        assert_eq!(at(&root, cx), format!("automations:{button}"), "it has the keys again");
    }

    // With none, the button in the middle makes one too.
    root.update(cx, |root, cx| {
        live(root).machines.list[0].automations = Some(Vec::new());
        root.reactions.pane = Pane::Latest;
        root.sync_reactions(cx);
    });
    settle(&root, cx);
    tab_to(&root, cx, "automations:reaction-start");
    press_and_let_go(&root, cx, "space");
    assert!(dialog(&root, cx));
}

#[gpui::test]
fn enter_asks_again_for_a_conversation_that_could_not_be_had(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    let sent = root.update(cx, |root, cx| {
        let sent = connect_to(root, vec!["automation.chat"], cx);
        live(root).machines.list[0].automations.as_mut().unwrap()[0].chat_session_id = None;
        root.sync_reactions(cx);
        sent
    });
    let wire = sent().expect("automation.chat");
    answer(&root, cx, &wire, json!({"ok": false, "error": "会話を作れません"}));
    settle(&root, cx);
    tab_to(&root, cx, "automations:reaction-chat-retry");
    press_and_let_go(&root, cx, "enter");
    assert_eq!(sent().expect("asked for again")["id"], json!("a1"));
}

// In the conversation, Tab goes on through the controls of the page shown: those of a post are its event's link, 「コピー」
// and 「セッションを開く」.
#[gpui::test]
fn tab_comes_to_the_controls_of_a_post_and_enter_presses_them(app: &mut TestAppContext) {
    let (root, cx) = screen(app);
    root.update(cx, |root, cx| {
        let live = live(root);
        live.detail
            .as_mut()
            .expect("the conversation is open")
            .transcript_mut()
            .turns = Some(vec![turn(0, T - HOUR), turn(4, T + HOUR)]);
        let mut post = run("p1", T, Some("CI を直しました。"));
        post.event.url = Some("https://github.com/o/r/pull/1".into());
        live.reaction_records.told("m1", post);
        let session = serde_json::from_value(json!({"sessionId": "r1", "cwd": "/repo", "status": "idle"})).unwrap();
        live.machines.list[0].sessions.push(session);
        root.go_page(1, cx);
    });
    settle(&root, cx);
    let gone = round_from_the_box(&root, cx, false);
    let of_the_post: Vec<&String> = gone.iter().filter(|at| at.starts_with("session:post-")).collect();
    assert_eq!(
        of_the_post,
        [
            "session:post-event-link-p1",
            "session:post-copy-p1",
            "session:post-session-p1"
        ],
        "{gone:?}"
    );
    let copied = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        root.read_with(cx, |root, _| {
            root.detail_ref().is_some_and(|detail| detail.copied.is_some())
        })
    };
    assert!(!copied(&root, cx));
    tab_to(&root, cx, "session:post-copy-p1");
    press_and_let_go(&root, cx, "enter");
    assert!(copied(&root, cx));
    assert_eq!(at(&root, cx), "session:post-copy-p1", "the button keeps the keys");
    tab_to(&root, cx, "session:post-session-p1");
    press_and_let_go(&root, cx, "enter");
    root.update(cx, |root, _| {
        let route = &live(root).route;
        assert!(
            matches!(route, Route::Session { session_id, .. } if session_id == "r1"),
            "{route:?}"
        );
    });
}
