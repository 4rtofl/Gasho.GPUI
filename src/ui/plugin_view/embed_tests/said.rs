// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The bubble over a view's message box (4rtofl/Gasho.GPUI#861 (18)): it says what became of what was sent as the one
//! over the session's own box does, one thing at a time, and goes as that one does.

use gasho_gpui::i18n;
use gasho_gpui::state::not_connected;

use super::super::super::MAX_INPUT;
use super::super::super::composer::bubble::{Source, UNSENT};
use super::unsent::{box_of, comes_back, drawn, kept, loses, presses, sends_unwritten, with_conversation};
use super::*;

const WARNED: &str = "気をつけて";

/// What the bubble says, and of what.
fn over_box(view: &Entity<PluginView>, cx: &mut VisualTestContext) -> Option<(Source, String)> {
    let said = view.read_with(cx, |view, _| {
        let talk = view.kept.talk.borrow();
        let said = talk.as_ref().and_then(|talk| talk.bubble())?;
        Some((said.source, said.text.to_string()))
    });
    assert_eq!(drawn(cx), said.is_some(), "{said:?}");
    said
}

fn is(source: Source, text: &str) -> Option<(Source, String)> {
    Some((source, text.to_owned()))
}

/// The session s2 is at `status` now.
fn turns(root: &Entity<Root>, status: &str, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| {
        let session = &mut root.live_mut().unwrap().machines.list[0].sessions[1];
        session.status = serde_json::from_value(json!(status)).unwrap();
        root.embeds_changed(cx);
    });
    redraw(root, cx);
}

/// The person said `text` in the conversation of s2.
fn delivers(root: &Entity<Root>, text: &str, cx: &mut VisualTestContext) {
    let entries = [said(text, "user", text)];
    says(
        root,
        json!({"type": "transcript.append", "machine": "m1", "sessionId": "s2", "entries": entries}),
        cx,
    );
    redraw(root, cx);
}

/// A message refused is told of over the box, which has it again; what the session waits with stays under it.
#[test]
fn a_message_not_sent_is_told_in_a_bubble_over_the_box() {
    let (written, mut app) = written();
    let (root, cx, sent) = embedding(&mut app);
    root.update(cx, |root, _| {
        root.live_mut().unwrap().machines.list[0].sessions[1].pending_inputs = 2;
    });
    let view = showing(&root, &sent, box_of("s2"), cx);
    assert_eq!(over_box(&view, cx), None);
    let wire = sends(&root, &view, &sent, "進めて", cx);
    answers(&root, &wire, refused(), cx);
    // It has come to rest.
    cx.executor().advance_clock(std::time::Duration::from_secs(1));
    view.update(cx, |_, cx| cx.notify());
    redraw(&root, cx);
    assert_eq!(over_box(&view, cx), is(Source::Failed, "受け取れません"));
    assert_eq!(typed(&view, cx), "進めて", "it is back in the box");
    assert!(written.drew("受け取れません"));
    assert!(written.drew("送信待ち 2 件。作業が終わったら順に送ります。"));

    let bubble = cx.debug_bounds("composer-bubble").expect("it is drawn");
    let field = control(&view, "field", "i", cx);
    let near = |a: Pixels, b: Pixels| (f32::from(a) - f32::from(b)).abs() < 0.5;
    assert!(near(bubble.left(), field.left() + px(12.)), "{bubble:?} {field:?}");
    assert!(near(bubble.bottom() + px(10.), field.top()), "{bubble:?} {field:?}");
    assert!(bubble.right() <= field.right() - px(11.5), "{bubble:?} {field:?}");
}

/// One thing is told of at a time: what was not sent before what may not have been, and that before a notice.
#[gpui::test]
fn what_was_not_sent_is_told_before_what_may_not_have_been_in_a_view(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let view = showing(&root, &sent, box_of("s2"), cx);
    let first = sends(&root, &view, &sent, "一", cx);
    sends(&root, &view, &sent, "二", cx);
    answers(&root, &first, json!({"ok": true, "warning": WARNED}), cx);
    assert_eq!(over_box(&view, cx), is(Source::Notice, WARNED));
    loses(&root, cx);
    assert_eq!(over_box(&view, cx), is(Source::Unsent, &i18n::text(UNSENT)));
    view.update(cx, |view, cx| view.interrupt(cx));
    redraw(&root, cx);
    assert_eq!(over_box(&view, cx), is(Source::Failed, &not_connected()));

    // Each is closed on its own.
    presses(&root, &view, "closesaid", cx);
    assert_eq!(over_box(&view, cx), is(Source::Unsent, &i18n::text(UNSENT)));
    assert_eq!(kept(&root, "s2", cx), ["二"]);
}

/// The button of the bubble closes it, whatever it tells of; what is in the box stays.
#[gpui::test]
fn the_bubble_over_a_view_s_box_is_closed_by_its_button(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let view = showing(&root, &sent, box_of("s2"), cx);
    let wire = sends(&root, &view, &sent, "進めて", cx);
    answers(&root, &wire, refused(), cx);
    presses(&root, &view, "closesaid", cx);
    assert_eq!((over_box(&view, cx), typed(&view, cx).as_str()), (None, "進めて"));

    let wire = sends_unwritten(&root, &view, &sent, "続けて", cx);
    answers(&root, &wire, json!({"ok": true, "warning": WARNED}), cx);
    assert_eq!(over_box(&view, cx), is(Source::Notice, WARNED));
    presses(&root, &view, "closesaid", cx);
    assert_eq!(over_box(&view, cx), None);
}

/// It goes as the person writes in the box, as that of the session's own box does.
#[gpui::test]
fn the_bubble_over_a_view_s_box_goes_as_the_message_is_rewritten(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let view = showing(&root, &sent, box_of("s2"), cx);
    let wire = sends(&root, &view, &sent, "進めて", cx);
    answers(&root, &wire, refused(), cx);
    assert!(over_box(&view, cx).is_some());
    cx.simulate_input("！");
    redraw(&root, cx);
    assert_eq!((over_box(&view, cx), typed(&view, cx).as_str()), (None, "進めて！"));

    cx.simulate_keystrokes("enter");
    next(&sent, "session.input");
    loses(&root, cx);
    assert_eq!(over_box(&view, cx), is(Source::Unsent, &i18n::text(UNSENT)));
    cx.simulate_input("ほかの頼み");
    redraw(&root, cx);
    assert_eq!(over_box(&view, cx), None);
    assert!(kept(&root, "s2", cx).is_empty());
}

/// It goes as what was sent after it is in the conversation. One sent before it says nothing of it.
#[test]
fn the_bubble_over_a_view_s_box_goes_as_the_next_message_is_delivered() {
    for before in [false, true] {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = embedding(&mut app);
        let view = showing(&root, &sent, with_conversation(), cx);
        next(&sent, "transcript.get");
        let first = said("a", "assistant", "直しました");
        says(&root, page("s2", std::slice::from_ref(&first), 0, 1), cx);
        redraw(&root, cx);
        if before {
            let wire = sends(&root, &view, &sent, "もう一つ", cx);
            answers(&root, &wire, json!({"ok": true}), cx);
        }
        sends(&root, &view, &sent, "進めて", cx);
        loses(&root, cx);
        comes_back(&root, &sent, with_conversation(), cx);
        next(&sent, "transcript.get");
        says(&root, page("s2", &[first], 0, 1), cx);
        redraw(&root, cx);
        if !before {
            sends_unwritten(&root, &view, &sent, "もう一つ", cx);
        }
        assert_eq!(over_box(&view, cx), is(Source::Unsent, &i18n::text(UNSENT)), "{before}");
        delivers(&root, "もう一つ", cx);
        let stays = before.then(|| (Source::Unsent, i18n::text(UNSENT).into()));
        assert_eq!(over_box(&view, cx), stays, "{before}");
        assert_eq!(kept(&root, "s2", cx).len(), usize::from(before));
    }
}

/// A notice goes as the message it came with is in the conversation, or the session's state changes. What was not sent
/// stays as that does.
#[gpui::test]
fn a_notice_over_a_view_s_box_goes_as_the_session_goes_on(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let view = showing(&root, &sent, with_conversation(), cx);
    next(&sent, "transcript.get");
    says(&root, page("s2", &[said("a", "assistant", "直しました")], 0, 1), cx);
    redraw(&root, cx);
    let warned = json!({"ok": true, "warning": WARNED});
    let wire = sends(&root, &view, &sent, "進めて", cx);
    answers(&root, &wire, warned.clone(), cx);
    assert_eq!(over_box(&view, cx), is(Source::Notice, WARNED));
    delivers(&root, "進めて", cx);
    assert_eq!(over_box(&view, cx), None);

    let wire = sends(&root, &view, &sent, "続けて", cx);
    answers(&root, &wire, warned, cx);
    turns(&root, "waiting", cx);
    assert_eq!(over_box(&view, cx), is(Source::Notice, WARNED), "nothing changed");
    turns(&root, "busy", cx);
    assert_eq!(over_box(&view, cx), None);

    let wire = sends(&root, &view, &sent, "だめ", cx);
    answers(&root, &wire, refused(), cx);
    turns(&root, "idle", cx);
    assert_eq!(over_box(&view, cx), is(Source::Failed, "受け取れません"));
}

/// One too long is not sent, and is told of in the words of the session's own box.
#[gpui::test]
fn a_message_too_long_is_told_in_the_bubble(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let view = showing(&root, &sent, box_of("s2"), cx);
    let long = "あ".repeat(MAX_INPUT + 1);
    view.update(cx, |view, cx| {
        let input = view.fields()[0].clone();
        input.update(cx, |input, cx| input.set_text(&long, cx));
        view.send_message(cx);
    });
    redraw(&root, cx);
    let says = "入力が長すぎます。20,000 文字までにしてください。";
    assert_eq!(over_box(&view, cx), is(Source::Failed, says));
    assert_eq!(typed(&view, cx), long);
}
