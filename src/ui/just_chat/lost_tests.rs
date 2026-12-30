// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A text sent from a chat on a connection lost before its answer came: as gasho-web's `MessageInput`, the box says so
//! under it, and nothing is put back in it (4rtofl/Gasho.Epic#1561).
//!
//! None is a `#[gpui::test]`: a snapshot has the app icon's badge connect to D-Bus on a thread of its own, which that one
//! takes for a test that is not deterministic.

use gpui::{Entity, TestAppContext, VisualTestContext, px, size};

use super::super::parts::window_for_test;
use super::super::sidebar::heading::tests::connect;
use super::super::tab_stops::session_tests::settle;
use super::super::tests::{hub_event, root_for_test};
use super::*;

const SAID: &str = "接続が切れ、最後の指示が届いたか分かりません。";

/// What gasho-hub sends on each connection: a working server with the chats' sessions s1 and s2.
fn snapshot() -> ws::Event {
    let sessions = ["s1", "s2"].map(|id| {
        json!({
            "sessionId": id, "cwd": format!("/chats/{id}"), "managed": true, "status": "idle", "agent": "claude",
            "profile": "chat"
        })
    });
    hub_event(json!({
        "type": "snapshot",
        "machines": [{
            "id": "m1", "name": "box", "connected": true, "profiles": ["chat"],
            "agents": {"claude": {"status": "available", "canLaunch": true}}, "sessions": sessions
        }],
        "plugins": [{
            "id": "just-chat", "enabled": true, "manifest": {"api": "1.30"}, "daemon": {"m1": {"state": "running"}}
        }]
    }))
}

/// A window `width` wide on the first of the chats c1 and c2, whose sessions are s1 and s2. With it, what waits for the
/// next text sent.
fn window(
    app: &mut TestAppContext,
    width: f32,
) -> (Entity<Root>, &mut VisualTestContext, impl Fn() -> Option<Value> + use<>) {
    let (root, cx) = window_for_test(app, |cx| root_for_test("", "", cx));
    let sent = root.update(cx, |root, cx| {
        let sent = connect(root, "session.input", cx);
        let live = root.chat_live().unwrap();
        live.route = Route::JustChat;
        live.detail = None;
        let chats = ["1", "2"].map(|n| {
            serde_json::from_value(json!({
                "id": format!("c{n}"), "agent": "claude", "createdAt": 1_796_700_000_000_f64,
                "cwd": format!("/chats/s{n}"), "sessionId": format!("s{n}")
            }))
            .unwrap()
        });
        root.just_chat
            .as_mut(cx)
            .page
            .lists
            .insert("m1".into(), Ok(chats.into()));
        root.just_chat.as_mut(cx).page.select(Page::Chat(Key::new("m1", "c1")));
        root.ws_event(snapshot(), cx);
        sent
    });
    cx.simulate_resize(size(px(width), px(900.)));
    read(&root, cx, "s1");
    (root, cx, sent)
}

/// The conversation open, that of `session`, is read: nothing but what is sent waits for an answer.
fn read(root: &Entity<Root>, cx: &mut VisualTestContext, session: &str) {
    root.update(cx, |root, cx| {
        assert_eq!(root.detail_ref().unwrap().transcript().session_id, session);
        let page = json!({
            "type": "transcript.page", "machine": "m1", "sessionId": session, "start": 0, "total": 0, "entries": []
        });
        root.ws_event(hub_event(page), cx);
        assert!(root.detail_ref().unwrap().awaited().is_none());
    });
    settle(root, cx);
}

fn open(root: &Entity<Root>, cx: &mut VisualTestContext, chat: &str, session: &str) {
    root.update(cx, |root, cx| root.chat_select(Key::new("m1", chat), cx));
    read(root, cx, session);
}

fn send(root: &Entity<Root>, cx: &mut VisualTestContext, text: &str) {
    root.update(cx, |root, cx| {
        root.set_value(INPUT, text, cx);
        root.send_input(cx);
    });
    settle(root, cx);
}

fn lose_the_connection(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        root.ws_event(ws::Event::Reconnecting { error: "lost".into() }, cx);
    });
    settle(root, cx);
}

fn connect_again(root: &Entity<Root>, cx: &mut VisualTestContext, session: &str) {
    root.update(cx, |root, cx| {
        root.ws_event(ws::Event::Connected, cx);
        root.ws_event(snapshot(), cx);
    });
    read(root, cx, session);
}

/// What the bubble over the box of the chat open says of a text that may not have been sent.
fn said(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<&'static str> {
    let said = root.read_with(cx, |root, _| {
        let detail = root.detail_ref().expect("a conversation is open");
        assert_eq!(detail.error, None);
        detail.sent_unknown.then_some(SAID)
    });
    assert_eq!(cx.debug_bounds("bubble-unsent").is_some(), said.is_some(), "{said:?}");
    said
}

#[test]
fn a_chat_says_over_its_box_that_a_text_may_not_have_been_sent_and_puts_nothing_back() {
    for width in [1400., 600.] {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = window(&mut app, width);
        assert_eq!(said(&root, cx), None, "{width}: nothing was sent");
        send(&root, cx, "書いた文");
        assert_eq!(sent().expect("session.input")["text"], "書いた文");
        assert_eq!(said(&root, cx), None, "{width}: its answer is awaited");

        lose_the_connection(&root, cx);
        assert_eq!(said(&root, cx), Some(SAID), "{width}");
        connect_again(&root, cx, "s1");
        assert_eq!(said(&root, cx), Some(SAID), "{width}: connected again");
        let line = cx.debug_bounds("composer-bubble").expect("drawn");
        let message_box = cx.debug_bounds("message-box").expect("drawn");
        assert!(
            line.bottom() <= message_box.top() && line.right() <= px(width),
            "{width}"
        );

        // No 「入力欄に戻す」, and nothing is kept for it.
        assert!(cx.debug_bounds("bubble-put-back").is_none(), "{width}");
        root.read_with(cx, |root, cx| {
            assert_eq!(root.value(INPUT, cx), "", "{width}");
            assert!(
                root.composer.read(cx).unsent.is_empty() && root.pending_inputs.is_empty(),
                "{width}"
            );
        });
    }
}

#[test]
fn what_a_chat_says_of_a_text_that_may_not_have_been_sent_goes_as_the_next_is_sent() {
    let mut app = TestAppContext::single();
    let (root, cx, sent) = window(&mut app, 1400.);
    send(&root, cx, "書いた文");
    sent().expect("session.input");
    lose_the_connection(&root, cx);
    connect_again(&root, cx, "s1");
    assert_eq!(said(&root, cx), Some(SAID));

    send(&root, cx, "次の文");
    assert_eq!(sent().expect("session.input")["text"], "次の文");
    assert_eq!(said(&root, cx), None);
}

// gasho-web's Just Chat makes its box anew for each chat opened (`<ChatView key=…>`), and what it said goes with it.
#[test]
fn what_a_chat_says_of_a_text_that_may_not_have_been_sent_shows_in_no_other_chat_nor_on_the_way_back() {
    let mut app = TestAppContext::single();
    let (root, cx, sent) = window(&mut app, 1400.);
    send(&root, cx, "書いた文");
    sent().expect("session.input");
    lose_the_connection(&root, cx);
    connect_again(&root, cx, "s1");
    assert_eq!(said(&root, cx), Some(SAID));
    open(&root, cx, "c2", "s2");
    assert_eq!(said(&root, cx), None, "that was sent from the other");
    open(&root, cx, "c1", "s1");
    assert_eq!(said(&root, cx), None, "back");

    // Lost once the other is open.
    send(&root, cx, "もう 1 つの文");
    sent().expect("session.input");
    open(&root, cx, "c2", "s2");
    lose_the_connection(&root, cx);
    assert_eq!(said(&root, cx), None);
    connect_again(&root, cx, "s2");
    assert_eq!(said(&root, cx), None);
    open(&root, cx, "c1", "s1");
    assert_eq!(said(&root, cx), None);
    root.read_with(cx, |root, cx| {
        assert!(root.composer.read(cx).unsent.is_empty(), "nothing is kept")
    });
}
