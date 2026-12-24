// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The views at the end of the latest reply's card and of the conversation in a window (4rtofl/Gasho.GPUI#844), their
//! parts answered for by the test.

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
fn rested(
    app: &mut TestAppContext,
    place: &str,
) -> (Entity<Root>, &mut VisualTestContext, impl Fn() -> Option<Value> + use<>) {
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

/// 4rtofl/Gasho.GPUI#844 (6): the view is in the card of the latest reply alone, with that reply; as another comes, one
/// of its own is in that one's card, and the one before is closed.
#[gpui::test]
fn the_view_of_a_reply_is_in_the_latest_card_alone(app: &mut TestAppContext) {
    let (root, cx, sent) = rested(app, "replyCardEnd");
    let first = next(&sent);
    assert_eq!(
        (
            &first["view"]["slot"],
            &first["view"]["sessionId"],
            &first["view"]["replyText"]
        ),
        (
            &json!("reply-card-end"),
            &json!("s1"),
            &json!("できました。続けますか。")
        )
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
    let (mut closed, second) = (
        Vec::new(),
        loop {
            let wire = sent().expect("another view is asked for");
            if wire["type"] == "plugin.view.render" && wire["instance"] != first["instance"] {
                break wire;
            }
        },
    );
    assert_eq!(second["view"]["replyText"], "三つめの答えです。");
    assert!(
        cx.debug_bounds("reply-card-end").is_none(),
        "the one before is not in the new card"
    );
    draws(&root, &second, lines(2), cx);
    redraw(&root, cx);
    let end = cx.debug_bounds("reply-card-end").expect("the view of the new reply");
    assert!(cx.debug_bounds("reply-card").unwrap().contains(&end.center()));
    root.update(cx, |root, _| {
        closed.extend(root.live_mut().unwrap().plugin_views.open.keys().cloned());
    });
    assert_eq!(
        closed,
        [second["instance"].as_str().unwrap()],
        "the one before is closed"
    );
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
