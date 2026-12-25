// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The views at the end of the latest reply's card and of the conversation in a window (4rtofl/Gasho.GPUI#844), their
//! parts answered for by the test.

use super::pages::view_of;
use super::*;

/// The plugin ok, whose view of `place` its daemon part draws.
fn ok(place: &str) -> Value {
    json!({"id": "ok", "enabled": true, "daemon": on_m1(), "manifest": {"id": "ok", "name": "ok", "version": "1.0.0",
        "api": "1.21", "wasm": {"api": "2.0", "daemon": "daemon.wasm", "contributes": {place: [{"id": "v"}]}}}})
}

fn said(uuid: &str, role: &str, text: &str) -> Value {
    json!({"uuid": uuid, "role": role, "blocks": [{"type": "text", "text": text}]})
}

/// The window on the session s1, which rests after two replies, with the plugin ok's view of `place`.
fn rested<'a>(
    app: &'a mut TestAppContext,
    place: &str,
) -> (
    Entity<Root>,
    &'a mut VisualTestContext,
    impl Fn() -> Option<Value> + use<>,
) {
    let long = vec!["読み返す行です。"; 60].join("\n\n");
    let (root, cx, sent) = window(app);
    root.update(cx, |root, _| {
        let live = root.live_mut().unwrap();
        live.machines.list[0].sessions[0].status = serde_json::from_value(json!("idle")).unwrap();
        let transcript = &mut live.detail.as_mut().unwrap().transcript;
        transcript.entries = serde_json::from_value(json!([
            said("u1", "user", "一つめ"),
            said("a1", "assistant", &long),
            said("u2", "user", "二つめ"),
            said("a2", "assistant", "できました。続けますか。"),
        ]))
        .unwrap();
        transcript.revision += 1;
    });
    says(&root, json!({"type": "plugins", "plugins": [ok(place)]}), cx);
    redraw(&root, cx);
    root.update(cx, |root, _| root.detail_mut().unwrap().scroll_to_bottom());
    redraw(&root, cx);
    (root, cx, sent)
}

fn next(sent: &impl Fn() -> Option<Value>) -> Value {
    loop {
        let wire = sent().expect("a view is asked for");
        if wire["type"] == "plugin.view.render" {
            return wire;
        }
    }
}

fn lines(n: usize) -> Value {
    let more: Vec<Value> = (1..n).map(|i| button(&format!("{i} 番"), &format!("b{i}"))).collect();
    tree("続ける", &more)
}

/// 4rtofl/Gasho.GPUI#844 (6): the view is in the card of the latest reply alone; as another comes, one of its own is
/// in that one's card, and the one before is closed.
#[gpui::test]
fn the_view_of_a_reply_is_in_the_latest_card_alone(app: &mut TestAppContext) {
    let (root, cx, sent) = rested(app, "replyCardEnd");
    let first = next(&sent);
    assert_eq!(
        (
            &first["view"]["slot"],
            &first["view"]["sessionId"],
            first["view"].get("replyText")
        ),
        (&json!("reply-card-end"), &json!("s1"), None),
        "its part is not told the reply"
    );
    assert!(cx.debug_bounds("reply-card-end").is_none(), "nothing in it yet");
    draws(&root, &first, lines(2), cx);
    redraw(&root, cx);
    // The card drawn last is the latest.
    let (card, end) = (
        cx.debug_bounds("reply-card").expect("the latest card"),
        cx.debug_bounds("reply-card-end").expect("the view in it"),
    );
    assert!(
        card.contains(&end.center()) && end.bottom() <= card.bottom(),
        "{end:?} in {card:?}"
    );

    let entries = json!([
        said("u3", "user", "三つめ"),
        said("a3", "assistant", "三つめの答えです。")
    ]);
    let message = json!({"type": "transcript.append", "machine": "m1", "sessionId": "s1", "entries": entries});
    says(&root, message, cx);
    redraw(&root, cx);
    let second = next(&sent);
    assert_ne!(second["instance"], first["instance"]);
    assert!(
        cx.debug_bounds("reply-card-end").is_none(),
        "the one before is not in the new card"
    );
    draws(&root, &second, lines(2), cx);
    redraw(&root, cx);
    let end = cx.debug_bounds("reply-card-end").expect("the view of the new reply");
    assert!(cx.debug_bounds("reply-card").unwrap().contains(&end.center()));
    let open = root.update(cx, |root, _| {
        let views = &root.live_mut().unwrap().plugin_views;
        views.open.keys().cloned().collect::<Vec<_>>()
    });
    assert_eq!(open, [second["instance"].as_str().unwrap()], "the one before is closed");
}

/// 4rtofl/Gasho.GPUI#844 (6): a page at a time too: on the page of the latest reply, and on none before.
#[gpui::test]
fn the_view_of_a_reply_is_on_its_page(app: &mut TestAppContext) {
    let (root, cx, sent) = rested(app, "replyCardEnd");
    root.update(cx, |root, _| {
        let transcript = &mut root.detail_mut().unwrap().transcript;
        transcript.turns = serde_json::from_value(json!([
            {"index": 0, "uuid": "u1", "prompt": "一つめ"}, {"index": 2, "uuid": "u2", "prompt": "二つめ"}]))
        .unwrap();
    });
    redraw(&root, cx);
    draws(&root, &next(&sent), lines(2), cx);
    redraw(&root, cx);
    let end = cx.debug_bounds("reply-card-end").expect("the view on the latest page");
    assert!(cx.debug_bounds("reply-card").unwrap().contains(&end.center()));
    root.update(cx, |root, cx| root.go_page(0, cx));
    redraw(&root, cx);
    assert!(cx.debug_bounds("reply-card").is_some() && cx.debug_bounds("reply-card-end").is_none());
}

/// 4rtofl/Gasho.GPUI#844 (7): the view is at the end of the conversation, over the message box, and stays in sight as it
/// grows while the end is; once the person scrolled away, the conversation stays where it is.
#[gpui::test]
fn the_view_at_the_end_of_the_conversation_stays_in_sight(app: &mut TestAppContext) {
    let (root, cx, sent) = rested(app, "conversationEnd");
    let wire = next(&sent);
    assert_eq!(wire["view"]["slot"], "conversation-end");
    assert!(cx.debug_bounds("conversation-end").is_none(), "nothing in it yet");
    draws(&root, &wire, lines(2), cx);
    redraw(&root, cx);
    let instance = wire["instance"].as_str().unwrap().to_owned();
    let view = root.update(cx, |root, _| {
        root.live_mut().unwrap().plugin_views.get(&instance).unwrap().clone()
    });
    let end = |cx: &mut VisualTestContext| cx.debug_bounds("conversation-end").expect("the view is drawn");
    let over = |cx: &mut VisualTestContext| cx.debug_bounds("composer-column").expect("the message box").top();
    let before = end(cx);
    assert!(before.top() >= cx.debug_bounds("reply-card").unwrap().bottom());
    assert!(before.bottom() <= over(cx), "{before:?}");

    let grow = |n: usize, cx: &mut VisualTestContext| {
        invalidate(&root, &view, cx);
        draws(&root, &next(&sent), lines(n), cx);
        for _ in 0..3 {
            redraw(&root, cx);
        }
    };
    grow(8, cx);
    let grown = end(cx);
    assert!(grown.size.height > before.size.height + px(100.), "{grown:?}");
    assert!(grown.bottom() <= over(cx), "{grown:?}");

    let offset = |cx: &mut VisualTestContext| root.read_with(cx, |root, _| root.detail_ref().unwrap().scroll.offset());
    root.update(cx, |root, _| {
        root.detail_ref().unwrap().scroll.set_offset(point(px(0.), px(0.)))
    });
    redraw(&root, cx);
    grow(12, cx);
    assert_eq!(offset(cx), point(px(0.), px(0.)));
}

/// 4rtofl/Gasho.GPUI#844 (8): with a tree that has nothing in it, neither place has a frame or room.
#[gpui::test]
fn a_view_with_nothing_in_it_takes_no_room(app: &mut TestAppContext) {
    let (root, cx, sent) = rested(app, "replyCardEnd");
    let plain = cx.debug_bounds("reply-card").unwrap().size;
    let wire = next(&sent);
    let empty_column = json!({"nodes": [node(json!({"tag": "stack", "val": {"direction": "column", "gap": "small",
        "align": "stretch", "spread": false, "children": []}}))]});
    for empty in [json!({"nodes": []}), empty_column] {
        let wire = if empty["nodes"] == json!([]) {
            wire.clone()
        } else {
            let instance = wire["instance"].as_str().unwrap().to_owned();
            let view = root.update(cx, |root, _| {
                root.live_mut().unwrap().plugin_views.get(&instance).unwrap().clone()
            });
            invalidate(&root, &view, cx);
            next(&sent)
        };
        draws(&root, &wire, empty, cx);
        redraw(&root, cx);
        assert!(cx.debug_bounds("reply-card-end").is_none());
        assert_eq!(cx.debug_bounds("reply-card").unwrap().size, plain);
    }
}

/// 4rtofl/Gasho.GPUI#853 (12): while the working server is away, the conversation says so under the views at its ends,
/// and they do not say it again: their trees stay, and nothing in them is pressed. Why their part does not run on a
/// working server that is there, they say.
#[test]
fn the_views_at_the_ends_leave_it_to_the_conversation_to_say_it_is_offline() {
    let offline = "working server がオフラインです。つながると、続きから使えます。";
    let starting = "起動しています…";
    for (place, shown) in [
        ("replyCardEnd", "reply-card-end"),
        ("conversationEnd", "conversation-end"),
    ] {
        let (written, mut app) = written();
        let (root, cx, sent) = rested(&mut app, place);
        let wire = next(&sent);
        draws(&root, &wire, lines(2), cx);
        // It is as high as what it shows a frame after it shows it.
        let size = |cx: &mut VisualTestContext| {
            for _ in 0..3 {
                redraw(&root, cx);
            }
            cx.debug_bounds(shown).expect("the view is drawn").size
        };
        let before = size(cx);
        assert!(written.drew("続ける"), "{place}");
        let view = view_of(&root, &wire, cx);
        let stands = |connected: bool, state: &str, cx: &mut VisualTestContext| {
            written.clear();
            root.update(cx, |root, cx| {
                let mut plugin = ok(place);
                plugin["daemon"] = json!({"m1": {"state": state}});
                let machines = &mut root.live_mut().unwrap().machines;
                machines.list[0].connected = connected;
                machines.list[0].plugin_api = None;
                machines.plugins = serde_json::from_value(json!([plugin])).unwrap();
                root.plugin_views_changed(cx);
            });
            size(cx)
        };
        // The lines of its tree are the frame before's, laid out no more: it is as high as with them alone.
        assert_eq!(stands(false, "offline", cx), before, "{place}");
        assert!(view.read_with(cx, |view, _| view.away), "{place}");
        assert!(!written.drew(offline), "{place}");
        let (end, note) = (
            cx.debug_bounds(shown).unwrap(),
            cx.debug_bounds("offline-note").unwrap(),
        );
        assert!(note.top() >= end.bottom(), "{place}: {note:?} under {end:?}");
        let at = control(&view, "button", "b1", cx).center();
        cx.simulate_click(at, Modifiers::none());
        redraw(&root, cx);
        let told = std::iter::from_fn(&sent).any(|wire| wire["type"] == "plugin.view.event");
        assert!(!told, "{place}");

        assert!(stands(true, "old", cx).height > before.height, "{place}");
        assert!(written.drew(starting), "{place}");
        assert!(cx.debug_bounds("offline-note").is_none(), "{place}");
    }
}
