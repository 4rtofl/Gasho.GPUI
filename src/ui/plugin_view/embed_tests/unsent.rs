// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What was sent from a view's message box as the connection to gasho-hub was lost, which may have been sent or not
//! (4rtofl/Gasho.GPUI#861 (17)): it is kept with what the session's own box sent so, until it is put back, closed, or
//! shown by the conversation.

use gasho_gpui::attachment::{AttachmentQueue, IncomingFile};
use gasho_gpui::plugin_views::{ViewFor, ViewOpen};

use super::super::super::Sending;
use super::super::super::plugin_tree_view::Act;
use super::*;

pub(super) fn loses(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        root.ws_event(ws::Event::Reconnecting { error: String::new() }, cx);
    });
    redraw(root, cx);
}

/// The connection is back, and the part draws the view again: `shown`.
pub(super) fn comes_back(
    root: &Entity<Root>,
    sent: &impl Fn() -> Option<Value>,
    shown: Value,
    cx: &mut VisualTestContext,
) {
    while sent().is_some() {}
    root.update(cx, |root, cx| root.ws_event(ws::Event::Connected, cx));
    draws(root, &next(sent, "plugin.view.render"), shown, cx);
    redraw(root, cx);
}

/// What is kept of the session `id` that may not have been sent, the oldest first.
pub(super) fn kept(root: &Entity<Root>, id: &str, cx: &mut VisualTestContext) -> Vec<String> {
    root.read_with(cx, |root, cx| {
        let list = root.composer.read(cx).unsent.get(&("m1".to_owned(), id.to_owned()));
        (list.into_iter().flatten()).map(|unsent| unsent.text.clone()).collect()
    })
}

/// How many the view says may not have been sent, and whether the first can be put back in its box.
fn told(view: &Entity<PluginView>, cx: &mut VisualTestContext) -> Option<(usize, bool)> {
    view.read_with(cx, |view, _| {
        let talk = view.kept.talk.borrow();
        let unsent = talk.as_ref().and_then(|talk| talk.unsent)?;
        Some((unsent.count, unsent.can_put_back))
    })
}

pub(super) fn drawn(cx: &mut VisualTestContext) -> bool {
    cx.debug_bounds("plugin-view-bubble").is_some()
}

/// The button `what` of the bubble over the message box is pressed.
pub(super) fn presses(root: &Entity<Root>, view: &Entity<PluginView>, what: &str, cx: &mut VisualTestContext) {
    let at = control(view, what, "i", cx);
    click(root, at, cx);
    redraw(root, cx);
}

pub(super) fn box_of(id: &str) -> Value {
    of(&[message_input("i", id)])
}

/// `text` is sent from the message box without a key pressed in it, which would have what the bubble tells of forgotten:
/// what gasho-hub is sent.
pub(super) fn sends_unwritten(
    root: &Entity<Root>,
    view: &Entity<PluginView>,
    sent: &impl Fn() -> Option<Value>,
    text: &str,
    cx: &mut VisualTestContext,
) -> Value {
    let at = control(view, "field", "i", cx);
    click(root, at, cx);
    view.update(cx, |view, cx| {
        let input = view.fields()[0].clone();
        input.update(cx, |input, cx| input.set_text(text, cx));
        view.send_message(cx);
    });
    redraw(root, cx);
    let wire = next(sent, "session.input");
    assert_eq!(wire["text"], text);
    wire
}

/// The conversation of s2 over its message box.
pub(super) fn with_conversation() -> Value {
    of(&[
        on_session("c", "transcript", "s2"),
        message_input("i", "s2"),
        column("all", 0..2),
    ])
}

/// It is put back in the box after what is written there, which has the keys then, and is sent again.
#[test]
fn a_message_the_connection_was_lost_in_is_put_back_after_what_is_written() {
    let (written, mut app) = written();
    let (root, cx, sent) = embedding(&mut app);
    let view = showing(&root, &sent, box_of("s2"), cx);
    sends(&root, &view, &sent, "進めて", cx);
    cx.simulate_input("書きかけ");
    redraw(&root, cx);
    assert!(!drawn(cx), "its answer may come");
    loses(&root, cx);
    assert!(drawn(cx) && written.drew("入力欄に戻す"));
    assert_eq!(typed(&view, cx), "書きかけ", "not put back at once");
    comes_back(&root, &sent, box_of("s2"), cx);
    assert!(drawn(cx));

    presses(&root, &view, "putback", cx);
    assert_eq!(typed(&view, cx), "書きかけ\n進めて");
    assert!(!drawn(cx));
    assert!(kept(&root, "s2", cx).is_empty());
    cx.simulate_input("！");
    cx.simulate_keystrokes("enter");
    assert_eq!(next(&sent, "session.input")["text"], "書きかけ\n進めて！");
}

/// They go as the bubble is closed, however many there are, and are not put back.
#[gpui::test]
fn a_message_that_may_not_have_been_sent_goes_as_it_is_closed(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let view = showing(&root, &sent, box_of("s2"), cx);
    sends(&root, &view, &sent, "進めて", cx);
    sends(&root, &view, &sent, "続けて", cx);
    loses(&root, cx);
    assert_eq!(told(&view, cx), Some((2, true)));
    presses(&root, &view, "closesaid", cx);
    assert!(!drawn(cx));
    assert!(kept(&root, "s2", cx).is_empty());
    assert_eq!(typed(&view, cx), "");
}

/// It is told of by its session alone, once a view shows that one again: neither the view of another, nor one closed
/// since, loses it.
#[gpui::test]
fn a_message_that_may_not_have_been_sent_waits_for_its_session(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let view = showing(&root, &sent, box_of("s2"), cx);
    sends(&root, &view, &sent, "一", cx);
    goes_to(&root, &view, &sent, "s1", cx);
    loses(&root, cx);
    assert_eq!((told(&view, cx), drawn(cx)), (None, false));
    assert_eq!(kept(&root, "s2", cx), ["一"]);
    comes_back(&root, &sent, box_of("s1"), cx);
    goes_to(&root, &view, &sent, "s2", cx);
    assert_eq!((told(&view, cx), drawn(cx)), (Some((1, true)), true));

    sends_unwritten(&root, &view, &sent, "二", cx);
    cx.simulate_keystrokes("escape");
    redraw(&root, cx);
    assert!(!bubble_open(&root, cx));
    loses(&root, cx);
    assert_eq!(kept(&root, "s2", cx), ["一", "二"]);
}

/// It is one of those the session's own box says may not have been sent, in the order they were sent: what is put back
/// there is no longer told of in the view.
#[gpui::test]
fn a_message_that_may_not_have_been_sent_is_the_session_s(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let view = showing(&root, &sent, box_of("s1"), cx);
    sends(&root, &view, &sent, "view から", cx);
    root.update(cx, |root, cx| {
        let mut sending = Sending::for_test(("m1", "s1"), "r1", "画面から");
        sending.at += 1000.;
        root.composer.as_mut(cx).sending_inputs.push(sending);
    });
    loses(&root, cx);
    assert_eq!(kept(&root, "s1", cx), ["view から", "画面から"]);
    assert_eq!(told(&view, cx), Some((2, true)));

    root.update_in(cx, |root, window, cx| root.put_back_unsent(window, cx));
    redraw(&root, cx);
    redraw(&root, cx);
    let own = root.read_with(cx, |root, cx| root.message_box(cx).read(cx).text().to_owned());
    assert_eq!((own.as_str(), typed(&view, cx).as_str()), ("view から", ""));
    assert_eq!(told(&view, cx), Some((1, true)));
}

/// Of two views of one session, the one it is put back in is the one pressed.
#[gpui::test]
fn a_message_is_put_back_in_the_box_of_the_view_pressed(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let one = showing(&root, &sent, box_of("s2"), cx);
    let other = root.update(cx, |root, cx| {
        let (item, open) = {
            let view = one.read(cx);
            (view.item.clone(), view.open.clone())
        };
        let view_for = ViewFor::Session {
            machine: "m1".into(),
            session_id: "s2".into(),
        };
        root.open_plugin_view(&item, ViewOpen { view_for, ..open }, cx).unwrap()
    });
    cx.run_until_parked();
    assert!(one != other);
    draws(&root, &next(&sent, "plugin.view.render"), box_of("s2"), cx);
    sends(&root, &one, &sent, "進めて", cx);
    loses(&root, cx);
    assert_eq!([&one, &other].map(|view| told(view, cx)), [Some((1, true)); 2]);

    other.update(cx, |view, cx| {
        let tree = view.tree.clone().expect("it shows a tree");
        view.act(&tree, Act::PutBack, cx);
    });
    redraw(&root, cx);
    assert_eq!([&one, &other].map(|view| typed(view, cx)), ["", "進めて"]);
    assert_eq!([&one, &other].map(|view| told(view, cx)), [None; 2]);
}

/// It goes once the conversation shows it, read again in the view; another message does not take it away.
#[gpui::test]
fn a_message_the_conversation_shows_was_sent(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let view = showing(&root, &sent, with_conversation(), cx);
    next(&sent, "transcript.get");
    says(&root, page("s2", &[said("a", "assistant", "直しました")], 0, 1), cx);
    redraw(&root, cx);
    sends(&root, &view, &sent, "進めて", cx);
    loses(&root, cx);
    comes_back(&root, &sent, with_conversation(), cx);
    next(&sent, "transcript.get");
    let entries = [said("a", "assistant", "直しました"), said("u", "user", "続けて")];
    says(&root, page("s2", &entries, 0, 2), cx);
    redraw(&root, cx);
    assert_eq!((told(&view, cx), drawn(cx)), (Some((1, true)), true));

    says(
        &root,
        json!({"type": "transcript.append", "machine": "m1", "sessionId": "s2",
            "entries": [said("v", "user", "進めて")]}),
        cx,
    );
    redraw(&root, cx);
    assert_eq!((told(&view, cx), drawn(cx)), (None, false));
    assert!(kept(&root, "s2", cx).is_empty());
    assert_eq!(typed(&view, cx), "");
}

/// So does one the session's own screen shows, in a view that has no conversation.
#[gpui::test]
fn a_message_the_session_s_screen_shows_was_sent(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let view = showing(&root, &sent, box_of("s1"), cx);
    sends(&root, &view, &sent, "進めて", cx);
    loses(&root, cx);
    assert_eq!(told(&view, cx), Some((1, true)));
    says(
        &root,
        json!({"type": "transcript.append", "machine": "m1", "sessionId": "s1",
            "entries": [said("v", "user", "進めて")]}),
        cx,
    );
    redraw(&root, cx);
    redraw(&root, cx);
    assert!(kept(&root, "s1", cx).is_empty());
    assert_eq!((told(&view, cx), drawn(cx)), (None, false));
}

/// One of comments on a page (4rtofl/Gasho.GPUI#817), kept with them so: what becomes of it in a view is what becomes of
/// the comments, which may have been sent until then. They go from their stack as the conversation of the view shows it
/// and as it is put back in the view's box, and are to be sent again as it is closed there and as a later one is
/// delivered.
#[test]
fn what_becomes_in_a_view_of_a_message_of_comments_becomes_of_the_comments() {
    let of = ("m1".to_owned(), "s2".to_owned());
    for (what, left) in [
        ("shown", (0, 0)),
        ("putback", (0, 0)),
        ("closesaid", (1, 1)),
        ("later", (1, 1)),
    ] {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = embedding(&mut app);
        let view = showing(&root, &sent, with_conversation(), cx);
        next(&sent, "transcript.get");
        let first = said("a", "assistant", "直しました");
        says(&root, page("s2", std::slice::from_ref(&first), 0, 1), cx);
        redraw(&root, cx);
        let browser = root.read_with(cx, |root, cx| root.browser(cx));
        browser.update(cx, |browser, _| browser.comment_sent_for_test(&of, "r1"));
        root.update(cx, |root, cx| {
            root.composer
                .as_mut(cx)
                .sending_inputs
                .push(Sending::for_test(("m1", "s2"), "r1", "コメント"));
        });
        loses(&root, cx);
        comes_back(&root, &sent, with_conversation(), cx);
        next(&sent, "transcript.get");
        says(&root, page("s2", &[first], 0, 1), cx);
        redraw(&root, cx);
        let comments =
            |cx: &mut VisualTestContext| browser.read_with(cx, |browser, _| browser.comments_left_for_test(&of));
        assert_eq!(comments(cx), (1, 0), "{what}");
        assert_eq!(kept(&root, "s2", cx), ["コメント"], "{what}");

        let recorded = |text: &str, cx: &mut VisualTestContext| {
            says(
                &root,
                json!({"type": "transcript.append", "machine": "m1", "sessionId": "s2",
                    "entries": [said("v", "user", text)]}),
                cx,
            );
            redraw(&root, cx);
        };
        match what {
            "shown" => recorded("コメント", cx),
            "later" => {
                sends_unwritten(&root, &view, &sent, "次の指示", cx);
                recorded("次の指示", cx);
            }
            button => presses(&root, &view, button, cx),
        }
        assert!(kept(&root, "s2", cx).is_empty(), "{what}");
        assert_eq!(comments(cx), left, "{what}");
    }
}

/// It goes on with its session under the id /clear gave it, lost before that or after.
#[test]
fn a_message_that_may_not_have_been_sent_goes_on_as_its_session_is_cleared() {
    for lost_first in [true, false] {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = embedding(&mut app);
        let view = showing(&root, &sent, box_of("s2"), cx);
        sends(&root, &view, &sent, "進めて", cx);
        if lost_first {
            loses(&root, cx);
            clears(&root, cx);
        } else {
            clears(&root, cx);
            loses(&root, cx);
        }
        redraw(&root, cx);
        assert_eq!(kept(&root, "s9", cx), ["進めて"], "{lost_first}");
        assert!(kept(&root, "s2", cx).is_empty(), "{lost_first}");
        assert_eq!((told(&view, cx), drawn(cx)), (Some((1, true)), true), "{lost_first}");
        presses(&root, &view, "putback", cx);
        assert_eq!(typed(&view, cx), "進めて", "{lost_first}");
    }
}

/// The files of one the session's own box sent stay to put back there: a view's box takes none.
#[gpui::test]
fn the_files_of_a_message_put_back_in_a_view_stay_for_the_session_s_box(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let view = showing(&root, &sent, box_of("s1"), cx);
    root.update(cx, |root, cx| {
        let mut sending = Sending::for_test(("m1", "s1"), "r1", "見て");
        let file = IncomingFile {
            name: "a.txt".into(),
            mime: None,
            dedup: None,
            bytes: vec![0],
        };
        let mut files = AttachmentQueue::default();
        files.add_incoming(vec![file], vec![], false);
        sending.attachments = files;
        root.composer.as_mut(cx).sending_inputs.push(sending);
    });
    loses(&root, cx);
    presses(&root, &view, "putback", cx);
    assert_eq!(typed(&view, cx), "見て");
    assert_eq!(told(&view, cx), Some((1, false)));
    presses(&root, &view, "putback", cx);
    assert_eq!(typed(&view, cx), "見て", "there is no text left to put back");
    let files = root.read_with(cx, |root, cx| {
        root.composer.read(cx).unsent[&("m1".to_owned(), "s1".to_owned())][0]
            .attachments
            .names()
    });
    assert_eq!(files, ["a.txt"]);
}

/// This device is signed out as the message is on its way: it is kept for the session, as what its own box sent is.
#[gpui::test]
fn a_message_on_its_way_is_kept_as_this_device_is_signed_out(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let view = showing(&root, &sent, box_of("s2"), cx);
    sends(&root, &view, &sent, "進めて", cx);
    root.update(cx, |root, cx| root.keep_written(cx));
    assert_eq!(kept(&root, "s2", cx), ["進めて"]);
}
