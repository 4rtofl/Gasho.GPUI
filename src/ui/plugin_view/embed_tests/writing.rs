// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! What is being written in a view's message box as the view closes (4rtofl/Gasho.GPUI#861 (20)): it is back in the box
//! of the next view that shows that conversation.

use gasho_gpui::plugin_views::ViewFor;

use super::unsent::box_of;
use super::*;

/// The keys go to the message box of `view`, and `text` is typed there.
fn writes(root: &Entity<Root>, view: &Entity<PluginView>, text: &str, cx: &mut VisualTestContext) {
    let at = control(view, "field", "i", cx);
    click(root, at, cx);
    cx.simulate_input(text);
    redraw(root, cx);
}

/// The bubble closes, by its button or by Esc.
fn closes(root: &Entity<Root>, by_esc: bool, cx: &mut VisualTestContext) {
    if by_esc {
        cx.simulate_keystrokes("escape");
    } else {
        root.update(cx, |root, cx| root.close_bubble(cx));
    }
    redraw(root, cx);
    assert!(!bubble_open(root, cx));
}

/// The bubble opens again on a view with the message box of the session `id`.
fn opens(
    root: &Entity<Root>,
    sent: &impl Fn() -> Option<Value>,
    id: &str,
    cx: &mut VisualTestContext,
) -> Entity<PluginView> {
    while sent().is_some() {}
    showing(root, sent, box_of(id), cx)
}

/// Whether the app would end over something written in the views.
fn unsent(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    root.update(cx, |root, cx| root.live_mut().unwrap().plugin_views.written(cx))
}

/// It is back once the same conversation is open again, and goes no more once it is sent.
#[test]
fn what_is_written_is_back_as_its_view_is_opened_again() {
    for by_esc in [false, true] {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = embedding(&mut app);
        let view = opens(&root, &sent, "s2", cx);
        assert!(!unsent(&root, cx));
        writes(&root, &view, "書きかけ", cx);
        closes(&root, by_esc, cx);
        assert!(unsent(&root, cx), "the app does not end over it");

        let view = opens(&root, &sent, "s1", cx);
        assert_eq!(typed(&view, cx), "", "of another session");
        closes(&root, false, cx);
        let view = opens(&root, &sent, "s2", cx);
        assert_eq!(typed(&view, cx), "書きかけ");
        writes(&root, &view, "を直す", cx);
        cx.simulate_keystrokes("enter");
        assert_eq!(next(&sent, "session.input")["text"], "書きかけを直す");
        closes(&root, by_esc, cx);
        assert!(!unsent(&root, cx), "sent");
        let view = opens(&root, &sent, "s2", cx);
        assert_eq!(typed(&view, cx), "");
    }
}

/// So is what was written to each of the conversations its part showed in turn.
#[gpui::test]
fn what_is_written_to_each_conversation_waits_for_it(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let view = opens(&root, &sent, "s2", cx);
    writes(&root, &view, "一", cx);
    goes_to(&root, &view, &sent, "s1", cx);
    assert_eq!(typed(&view, cx), "");
    writes(&root, &view, "二", cx);
    closes(&root, false, cx);

    let view = opens(&root, &sent, "s2", cx);
    assert_eq!(typed(&view, cx), "一");
    goes_to(&root, &view, &sent, "s1", cx);
    assert_eq!(typed(&view, cx), "二");
}

/// What was written to one session in two views is there once both are closed: neither takes the other's place.
#[gpui::test]
fn what_is_written_in_two_views_is_all_back(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let one = opens(&root, &sent, "s2", cx);
    let other = root.update(cx, |root, cx| {
        let (item, mut open) = {
            let view = one.read(cx);
            (view.item.clone(), view.open.clone())
        };
        open.view_for = ViewFor::Session {
            machine: "m1".into(),
            session_id: "s2".into(),
        };
        root.open_plugin_view(&item, open, cx).unwrap()
    });
    cx.run_until_parked();
    draws(&root, &next(&sent, "plugin.view.render"), box_of("s2"), cx);
    for (view, text) in [(&one, "一"), (&other, "二")] {
        let input = view.read_with(cx, |view, _| view.fields()[0].clone());
        input.update(cx, |input, cx| input.set_text(text, cx));
    }
    closes(&root, false, cx);
    root.update(cx, |root, cx| {
        let instance = other.read(cx).instance.clone();
        root.close_plugin_view(&instance, cx);
    });
    redraw(&root, cx);
    let view = opens(&root, &sent, "s2", cx);
    assert_eq!(typed(&view, cx), "一\n二");
}

/// It waits for the session under the id /clear gave it.
#[gpui::test]
fn what_is_written_waits_for_its_session_as_it_is_cleared(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let view = opens(&root, &sent, "s2", cx);
    writes(&root, &view, "書きかけ", cx);
    closes(&root, false, cx);
    clears(&root, cx);
    let view = opens(&root, &sent, "s9", cx);
    assert_eq!(typed(&view, cx), "書きかけ");
}

/// A message on its way as its view closes is not lost once it is refused: it is back in the next box of its session,
/// under the id /clear gave that too. One taken is not.
#[test]
fn a_message_refused_once_its_view_is_closed_is_back() {
    for (taken, cleared) in [(false, false), (false, true), (true, false)] {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = embedding(&mut app);
        let view = opens(&root, &sent, "s2", cx);
        let wire = sends(&root, &view, &sent, "進めて", cx);
        closes(&root, false, cx);
        if cleared {
            clears(&root, cx);
        }
        let result = if taken { json!({"ok": true}) } else { refused() };
        answers(&root, &wire, result, cx);
        assert_eq!(unsent(&root, cx), !taken);
        let view = opens(&root, &sent, if cleared { "s9" } else { "s2" }, cx);
        assert_eq!(typed(&view, cx), if taken { "" } else { "進めて" }, "{cleared}");
    }
}

/// What the person wrote since is there alone.
#[gpui::test]
fn a_message_refused_leaves_what_is_written_since(app: &mut TestAppContext) {
    let (root, cx, sent) = embedding(app);
    let view = opens(&root, &sent, "s2", cx);
    let wire = sends(&root, &view, &sent, "進めて", cx);
    writes(&root, &view, "別の文", cx);
    closes(&root, false, cx);
    answers(&root, &wire, refused(), cx);
    let view = opens(&root, &sent, "s2", cx);
    assert_eq!(typed(&view, cx), "別の文");
}

/// The box may be open again by then, in another view: the message is back there at once, unless something is written.
#[test]
fn a_message_refused_is_back_in_the_box_open_again() {
    for (written, back) in [("", "進めて"), ("別の文", "別の文")] {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = embedding(&mut app);
        let view = opens(&root, &sent, "s2", cx);
        let wire = sends(&root, &view, &sent, "進めて", cx);
        closes(&root, false, cx);
        let view = opens(&root, &sent, "s2", cx);
        writes(&root, &view, written, cx);
        answers(&root, &wire, refused(), cx);
        assert_eq!(typed(&view, cx), back);
        closes(&root, false, cx);
        let view = opens(&root, &sent, "s2", cx);
        assert_eq!(typed(&view, cx), back, "once");
    }
}
