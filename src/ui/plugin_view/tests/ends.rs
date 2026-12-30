// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The views at the end of the latest reply's card and of the conversation in a window (4rtofl/Gasho.GPUI#844), their
//! parts answered for by the test.

use super::super::super::FOLLOW;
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
        let mut transcript = live.detail.as_mut().unwrap().transcript_mut();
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
        let mut transcript = root.detail_mut().unwrap().transcript_mut();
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

/// 4rtofl/Gasho.GPUI#853 (12): while the working server is away, the conversation says so over the message box, under
/// the views at its ends, and they do not say it again: their trees stay, and nothing in them is pressed. Why their part
/// does not run on a working server that is there, they say.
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
        root.update(cx, |root, _| root.detail_mut().unwrap().scroll_to_bottom());
        redraw(&root, cx);
        let (end, note) = (
            cx.debug_bounds(shown).unwrap(),
            cx.debug_bounds("offline-note").unwrap(),
        );
        assert!(note.top() >= end.bottom(), "{place}: {note:?} under {end:?}");
        let message_box = cx.debug_bounds("message-box").expect("the message box").top();
        assert!(note.bottom() <= message_box, "{place}: {note:?} over {message_box:?}");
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

/// 4rtofl/Gasho.GPUI#853 (12): opened while the working server is away, before they were ever drawn, they leave it to
/// the conversation too, and have no room; back, it draws them. Why else their part cannot draw them, they say.
#[test]
fn the_views_at_the_ends_never_drawn_leave_it_to_the_conversation_to_say_it_is_offline() {
    for (place, shown) in [
        ("replyCardEnd", "reply-card-end"),
        ("conversationEnd", "conversation-end"),
    ] {
        let (written, mut app) = written();
        let (root, cx, sent) = window(&mut app);
        let stands = |connected: bool, daemon: Value, cx: &mut VisualTestContext| {
            written.clear();
            root.update(cx, |root, cx| {
                let mut plugin = ok(place);
                plugin["daemon"] = json!({"m1": daemon});
                let machines = &mut root.live_mut().unwrap().machines;
                machines.list[0].connected = connected;
                machines.plugins = serde_json::from_value(json!([plugin])).unwrap();
                root.plugin_views_changed(cx);
            });
            for _ in 0..3 {
                redraw(&root, cx);
            }
        };
        stands(false, json!({"state": "offline", "wasm": true}), cx);
        let open = root.update(cx, |root, _| root.live_mut().unwrap().plugin_views.open.len());
        assert_eq!(open, 1, "{place}: the view is open");
        assert!(cx.debug_bounds(shown).is_none(), "{place}");
        assert!(!written.says("つながっていないので"), "{place}");
        assert!(cx.debug_bounds("offline-note").is_some(), "{place}");

        stands(
            true,
            json!({"state": "failed", "error": "落ちました", "wasm": true}),
            cx,
        );
        assert!(cx.debug_bounds(shown).is_some(), "{place}");
        assert!(written.says("落ちました"), "{place}");
        assert!(cx.debug_bounds("offline-note").is_none(), "{place}");

        stands(false, json!({"state": "offline", "wasm": true}), cx);
        assert!(cx.debug_bounds(shown).is_none(), "{place}");
        stands(true, json!({"state": "running", "wasm": true}), cx);
        draws(&root, &next(&sent), lines(2), cx);
        redraw(&root, cx);
        assert!(cx.debug_bounds(shown).is_some(), "{place}");
        assert!(written.drew("続ける"), "{place}");
    }
}

/// The conversation of s1 is a page at a time, its latest reply `lines` lines long by now: of none, it has not come.
fn writes(root: &mut Root, lines: usize) {
    let mut transcript = root.detail_mut().unwrap().transcript_mut();
    let (entries, turns) = match lines {
        0 => (json!([]), json!([])),
        _ => (
            json!([
                said("u1", "user", "一つめ"),
                said("a1", "assistant", "一つめの答えです。"),
                said("u2", "user", "二つめ"),
                said("a2", "assistant", &vec!["読み返す行です。"; lines].join("\n\n")),
            ]),
            json!([{"index": 0, "uuid": "u1", "prompt": "一つめ"}, {"index": 2, "uuid": "u2", "prompt": "二つめ"}]),
        ),
    };
    transcript.entries = serde_json::from_value(entries).unwrap();
    transcript.turns = serde_json::from_value(turns).unwrap();
    transcript.revision += 1;
}

fn written_to(root: &Entity<Root>, lines: usize, cx: &mut VisualTestContext) {
    root.update(cx, |root, _| writes(root, lines));
    settles(root, cx);
}

/// A view is as high as what it shows a frame after it shows it, and the page follows it in the next.
fn settles(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..5 {
        redraw(root, cx);
    }
}

/// The window on the session s1, a page at a time ([`writes`]), with the plugin ok's view of `place`.
fn paged<'a>(
    app: &'a mut TestAppContext,
    place: &str,
    lines: usize,
) -> (
    Entity<Root>,
    &'a mut VisualTestContext,
    impl Fn() -> Option<Value> + use<>,
) {
    let (root, cx, sent) = window(app);
    root.update(cx, |root, _| {
        let live = root.live_mut().unwrap();
        live.machines.list[0].sessions[0].status = serde_json::from_value(json!("idle")).unwrap();
        writes(root, lines);
    });
    says(&root, json!({"type": "plugins", "plugins": [ok(place)]}), cx);
    settles(&root, cx);
    (root, cx, sent)
}

/// How far the page is scrolled, and how far it can be.
fn scrolled(root: &Entity<Root>, cx: &mut VisualTestContext) -> (Pixels, Pixels) {
    root.read_with(cx, |root, _| {
        let scroll = &root.detail_ref().unwrap().paging.scroll;
        (-scroll.offset().y, scroll.max_offset().y)
    })
}

#[track_caller]
fn at_its_end(root: &Entity<Root>, shown: &'static str, cx: &mut VisualTestContext) {
    let (at, most) = scrolled(root, cx);
    assert!((most - at).abs() <= px(1.), "{shown}: {at:?} of {most:?}");
    let end = cx.debug_bounds(shown).expect("the view is drawn").bottom();
    let over = cx.debug_bounds("composer-column").expect("the message box").top();
    assert!(end <= over, "{shown}: {end:?} over {over:?}");
}

/// The view asked for as `wire` shows `n` lines.
fn grows(root: &Entity<Root>, wire: &Value, n: usize, sent: &impl Fn() -> Option<Value>, cx: &mut VisualTestContext) {
    invalidate(root, &view_of(root, wire, cx), cx);
    draws(root, &next(sent), lines(n), cx);
    settles(root, cx);
}

const PLACES: [(&str, &str); 2] = [
    ("replyCardEnd", "reply-card-end"),
    ("conversationEnd", "conversation-end"),
];

/// 4rtofl/Gasho.GPUI#852 (18): the tree of a view comes before the conversation, or before its reply is long: the page
/// is read from its top.
#[test]
fn a_page_is_read_from_its_top_as_a_view_comes_before_it() {
    for (place, shown, before) in [
        ("conversationEnd", "conversation-end", 0),
        ("conversationEnd", "conversation-end", 1),
        ("replyCardEnd", "reply-card-end", 1),
    ] {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = paged(&mut app, place, before);
        let tree = json!({"type": "plugin.view.tree", "requestId": next(&sent)["requestId"], "revision": 1,
            "tree": lines(3)});
        // Nothing is drawn between the two.
        root.update(cx, |root, cx| {
            root.ws_event(hub_event(tree), cx);
            writes(root, 60);
            cx.notify();
        });
        settles(&root, cx);
        assert!(cx.debug_bounds(shown).is_some());
        let (at, most) = scrolled(&root, cx);
        assert!(
            at == px(0.) && most > px(FOLLOW),
            "{place}, {before}: {at:?} of {most:?}"
        );
    }
}

/// 4rtofl/Gasho.GPUI#852 (18): a reply being written, whose view is drawn again each time, is read from its top.
#[test]
fn a_page_stays_at_its_top_as_its_reply_is_written() {
    for (place, _) in PLACES {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = paged(&mut app, place, 1);
        let wire = next(&sent);
        draws(&root, &wire, lines(3), cx);
        settles(&root, cx);
        for n in 2..40 {
            written_to(&root, n, cx);
            grows(&root, &wire, 3, &sent, cx);
            let (at, most) = scrolled(&root, cx);
            assert_eq!(at, px(0.), "{place}: {n} lines, of {most:?}");
        }
        assert!(scrolled(&root, cx).1 > px(FOLLOW), "{place}");
    }
}

/// 4rtofl/Gasho.GPUI#852 (18): the end of the reply is just out of sight: a view that comes after it, and grows, leaves
/// the page at its top.
#[test]
fn a_page_whose_end_is_just_out_of_sight_stays_at_its_top() {
    for (place, shown) in PLACES {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = paged(&mut app, place, 1);
        let wire = next(&sent);
        let hidden = (2..60).find_map(|n| {
            written_to(&root, n, cx);
            Some(scrolled(&root, cx).1).filter(|hidden| *hidden > px(1.))
        });
        assert!(hidden.is_some_and(|hidden| hidden < px(FOLLOW)), "{place}: {hidden:?}");
        draws(&root, &wire, lines(2), cx);
        settles(&root, cx);
        assert!(cx.debug_bounds(shown).is_some());
        assert_eq!(scrolled(&root, cx).0, px(0.), "{place}");
        grows(&root, &wire, 8, &sent, cx);
        assert_eq!(scrolled(&root, cx).0, px(0.), "{place}");
    }
}

/// 4rtofl/Gasho.GPUI#852 (18): the whole of a short reply is in sight: as its view grows out of it, the page follows to
/// where its end is in sight, and no further.
#[test]
fn a_page_in_sight_follows_the_view_that_grows_out_of_it() {
    for (place, shown) in PLACES {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = paged(&mut app, place, 1);
        let wire = next(&sent);
        draws(&root, &wire, lines(2), cx);
        settles(&root, cx);
        assert_eq!(scrolled(&root, cx), (px(0.), px(0.)), "{place}");
        grows(&root, &wire, 40, &sent, cx);
        assert!(scrolled(&root, cx).1 > px(0.), "{place}");
        at_its_end(&root, shown, cx);
    }
}

/// 4rtofl/Gasho.GPUI#852 (18): the person scrolled to the end of the page: it stays in sight as the view comes and
/// grows, and not as the reply goes on. Scrolled a little back from there, the page stays where it is.
#[test]
fn the_end_of_a_page_the_person_is_at_stays_in_sight() {
    for (place, shown) in PLACES {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = paged(&mut app, place, 60);
        let wire = next(&sent);
        root.update(cx, |root, _| {
            root.detail_ref().unwrap().paging.scroll.scroll_to_bottom()
        });
        settles(&root, cx);
        let before = scrolled(&root, cx).1;
        assert!(before > px(FOLLOW), "{place}");
        draws(&root, &wire, lines(2), cx);
        settles(&root, cx);
        let came = scrolled(&root, cx).1;
        assert!(came > before, "{place}");
        at_its_end(&root, shown, cx);
        grows(&root, &wire, 8, &sent, cx);
        assert!(scrolled(&root, cx).1 > came, "{place}");
        at_its_end(&root, shown, cx);

        let (at, _) = scrolled(&root, cx);
        written_to(&root, 61, cx);
        grows(&root, &wire, 9, &sent, cx);
        let (stays, most) = scrolled(&root, cx);
        assert!(stays == at && most > at, "{place}: {stays:?} of {most:?}");
    }
}

/// 4rtofl/Gasho.GPUI#852 (18), with what says that the working server is offline over the message box
/// (4rtofl/Gasho.GPUI#924): the page has less room as it comes, and more as it goes, for which the views on it scroll
/// nothing, wherever the page is read.
#[test]
fn a_page_with_views_stays_where_it_is_read_as_its_server_goes_and_comes_back() {
    for (place, shown) in PLACES {
        for (drawn, back_from_end) in [(true, Some(0.)), (true, Some(60.)), (true, None), (false, Some(0.))] {
            let case = format!("{place}, drawn: {drawn}, {back_from_end:?}");
            let mut app = TestAppContext::single();
            let (root, cx, sent) = paged(&mut app, place, 60);
            let wire = next(&sent);
            if drawn {
                draws(&root, &wire, lines(3), cx);
                settles(&root, cx);
            }
            let most = scrolled(&root, cx).1;
            let to = back_from_end.map_or(px(0.), |back| most - px(back));
            root.update(cx, |root, _| {
                let scroll = &root.detail_ref().unwrap().paging.scroll;
                scroll.set_offset(point(px(0.), -to));
            });
            settles(&root, cx);
            let stands = |connected: bool, daemon: Value, cx: &mut VisualTestContext| {
                root.update(cx, |root, cx| {
                    let mut plugin = ok(place);
                    plugin["daemon"] = json!({"m1": daemon});
                    let machines = &mut root.live_mut().unwrap().machines;
                    machines.list[0].connected = connected;
                    machines.plugins = serde_json::from_value(json!([plugin])).unwrap();
                    root.plugin_views_changed(cx);
                    // As what gasho-hub says is taken: the page and what is under it are drawn together.
                    cx.notify();
                });
                settles(&root, cx);
            };
            stands(false, json!({"state": "offline", "wasm": true}), cx);
            assert!(cx.debug_bounds("offline-note").is_some(), "{case}");
            assert_eq!(cx.debug_bounds(shown).is_some(), drawn, "{case}");
            assert_eq!(scrolled(&root, cx).0, to, "{case}: offline");
            stands(true, json!({"state": "running", "wasm": true}), cx);
            assert!(cx.debug_bounds("offline-note").is_none(), "{case}");
            assert_eq!(scrolled(&root, cx).0, to, "{case}: back");
            if drawn {
                draws(&root, &next(&sent), lines(3), cx);
                settles(&root, cx);
                assert_eq!(scrolled(&root, cx).0, to, "{case}: drawn again");
            }
        }
    }
}
