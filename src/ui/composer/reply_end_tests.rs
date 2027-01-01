// SPDX-FileCopyrightText: 2027 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Shown in pages, the conversation has the button of the way to the latest message for the end of the reply of the page
//! shown (4rtofl/Gasho.Epic#2141): when it comes and goes, where a press on it goes, and what is left as it was. Over the
//! conversation shown whole, it comes and goes as the wheel alone scrolls it (4rtofl/Gasho.Epic#2145).

use std::time::Duration;

use gpui::{Entity, Pixels, TestAppContext, VisualTestContext, point, px};
use serde_json::{Value, json};

use super::super::anim::set_motion_reduced;
use super::super::parts::drawn;
use super::super::{FOLLOW, Root};
use super::press_tests::{
    HREF, WIDTHS, bounds, bring, click, link, on_link, said, scrolled as list_scrolled, settle, wheel, window,
};

/// Longer than two windows.
fn long() -> String {
    "一つの段落。\n\n".repeat(80)
}

/// The session s1 a turn at a time, the turns answered with `replies`: the page of the latest shows.
fn paged<'a>(app: &'a mut TestAppContext, width: f32, replies: &[&str]) -> (Entity<Root>, &'a mut VisualTestContext) {
    let (root, cx) = window(app, width, json!({}));
    answer(&root, cx, replies);
    (root, cx)
}

/// The turns are answered with `replies` now.
fn answer(root: &Entity<Root>, cx: &mut VisualTestContext, replies: &[&str]) {
    let entries = (replies.iter().enumerate())
        .flat_map(|(i, reply)| {
            [
                said(&format!("u{i}"), "user", "調べて"),
                said(&format!("a{i}"), "assistant", reply),
            ]
        })
        .collect();
    let turns = (0..replies.len())
        .map(|i| json!({"index": 2 * i, "uuid": format!("u{i}"), "prompt": "調べて", "endTs": "2026-12-13T03:10:00Z"}))
        .collect();
    tell(root, cx, entries, turns);
}

/// The conversation holds `entries` now, of `turns`.
fn tell(root: &Entity<Root>, cx: &mut VisualTestContext, entries: Vec<Value>, turns: Vec<Value>) {
    root.update(cx, |root, _| {
        let mut transcript = root.detail_mut().expect("the session is open").transcript_mut();
        transcript.entries = serde_json::from_value(Value::Array(entries)).expect("entries");
        transcript.turns = serde_json::from_value(Value::Array(turns)).expect("turns");
        transcript.revision += 1;
    });
    settle(root, cx);
}

fn go_page(root: &Entity<Root>, cx: &mut VisualTestContext, page: usize) {
    root.update(cx, |root, cx| root.go_page(page, cx));
    settle(root, cx);
}

/// The page shown, of two.
fn page(root: &Entity<Root>, cx: &mut VisualTestContext) -> usize {
    root.read_with(cx, |root, _| {
        root.detail_ref().expect("the session is open").paging.current(2)
    })
}

/// How far down the page is scrolled, and how far it can be.
fn scrolled(root: &Entity<Root>, cx: &mut VisualTestContext) -> (Pixels, Pixels) {
    root.read_with(cx, |root, _| {
        let scroll = &root.detail_ref().expect("the session is open").paging.scroll;
        (-scroll.offset().y, scroll.max_offset().y)
    })
}

/// Whether the page is scrolled to its end.
fn at_end(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    let (at, end) = scrolled(root, cx);
    (end - at).abs() < px(1.)
}

fn shown(cx: &mut VisualTestContext) -> bool {
    cx.debug_bounds("to-latest").is_some()
}

/// How far under the message box's top the reply ends: less than 0 over it.
fn hidden(cx: &mut VisualTestContext) -> Pixels {
    bounds(cx, "reply-card").bottom() - bounds(cx, "message-box").top()
}

/// Scrolls the page until its reply ends `to` under the message box's top, with the wheel alone: nothing else has the
/// box drawn again.
#[track_caller]
fn hide(cx: &mut VisualTestContext, to: Pixels) {
    let over = bounds(cx, "conversation").origin + point(px(10.), px(100.));
    let by = to - hidden(cx);
    wheel(cx, over, by);
    cx.run_until_parked();
    let now = hidden(cx);
    assert!((now - to).abs() < px(1.), "{now:?} is hidden, not {to:?}");
}

// Gasho.Epic#2141: 出す境目（見えている高さの半分）と消す境目（残り 120px）を分ける.
#[test]
fn it_comes_with_half_of_what_is_seen_hidden_goes_near_the_end_and_stays_as_it_is_between() {
    for width in WIDTHS {
        let mut app = TestAppContext::single();
        let (_root, cx) = paged(&mut app, width, &[&long()]);
        assert!(shown(cx), "{width}: at the top of a long reply");
        let half = (bounds(cx, "message-box").top() - bounds(cx, "session-page").top()) / 2.;
        let near = px(FOLLOW);
        assert!(half > near + px(20.), "{width}: {half:?}");
        let steps = [
            (near - px(2.), false),
            // Between the two, gone.
            (near + px(2.), false),
            (near - px(2.), false),
            (half - px(2.), false),
            (half + px(2.), true),
            // Between the two, there.
            (half - px(2.), true),
            (half + px(2.), true),
            (near + px(2.), true),
            (near - px(2.), false),
            (near + px(2.), false),
        ];
        for (i, (to, there)) in steps.into_iter().enumerate() {
            hide(cx, to);
            assert_eq!(shown(cx), there, "{width}: {i}, {to:?} hidden of {half:?} twice");
        }
    }
}

#[test]
fn it_is_not_there_for_a_short_reply_and_does_not_stay_for_the_next_page() {
    for width in WIDTHS {
        let mut app = TestAppContext::single();
        let (root, cx) = paged(&mut app, width, &[&long(), "終わりました。"]);
        assert!(!shown(cx), "{width}: short");
        go_page(&root, cx, 0);
        assert!(shown(cx), "{width}: long");
        go_page(&root, cx, 1);
        assert!(!shown(cx), "{width}: short again");
    }
}

// Gasho.Epic#2141: 押すと、ページを移らずに、返答の最後が入力欄のすぐ上に見える.
#[test]
fn a_press_glides_to_the_end_of_the_reply_and_the_page_stays() {
    for width in WIDTHS {
        for reduced in [false, true] {
            let case = format!("{width}, reduced: {reduced}");
            let mut app = TestAppContext::single();
            let (root, cx) = paged(&mut app, width, &["はい。", &long()]);
            cx.update(|_, cx| set_motion_reduced(cx, reduced));
            settle(&root, cx);
            assert_eq!(scrolled(&root, cx).0, px(0.), "{case}");
            let button = bounds(cx, "to-latest").center();
            cx.simulate_mouse_move(button, None, Default::default());
            cx.simulate_click(button, Default::default());
            cx.executor().advance_clock(Duration::from_millis(100));
            root.update(cx, |root, cx| root.redraw_conversation(cx));
            cx.run_until_parked();
            let at = scrolled(&root, cx).0;
            assert!(at > px(0.), "{case}: on its way");
            assert_eq!(
                at_end(&root, cx),
                reduced,
                "{case}: at once only with less motion, {at:?}"
            );
            settle(&root, cx);
            assert!(at_end(&root, cx), "{case}: {:?}", scrolled(&root, cx));
            let over = -hidden(cx);
            assert!(px(0.) < over && over < px(40.), "{case}: ends {over:?} over the box");
            assert_eq!(page(&root, cx), 1, "{case}");
            assert!(!shown(cx), "{case}: at the end");
        }
    }
}

#[test]
fn the_reply_ends_over_the_box_and_what_comes_under_it_is_left_below() {
    for width in WIDTHS {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, width, json!({}));
        root.update(cx, |root, _| {
            root.detail_mut().expect("the session is open").skills =
                serde_json::from_value(json!([{"name": "pdf", "description": "PDF を読む"}])).expect("skills");
        });
        let entries = vec![
            said("u0", "user", "PDF にして"),
            json!({"uuid": "a0", "role": "assistant", "blocks": [
                {"type": "tool_use", "id": "t0", "name": "Skill", "input": "{\"skill\": \"pdf\"}"}
            ]}),
            json!({"uuid": "r0", "role": "user", "blocks": [{"type": "tool_result", "toolUseId": "t0", "text": "ok"}]}),
            said("a1", "assistant", &long()),
        ];
        let turns = vec![json!({"index": 0, "uuid": "u0", "prompt": "PDF にして", "endTs": "2026-12-13T03:10:00Z"})];
        tell(&root, cx, entries, turns);
        let button = bounds(cx, "to-latest").center();
        click(&root, cx, button);
        let over = -hidden(cx);
        assert!(px(0.) < over && over < px(40.), "{width}: ends {over:?} over the box");
        let (at, end) = scrolled(&root, cx);
        assert!(end - at > px(40.), "{width}: {at:?} of {end:?}");
        let skill = bounds(cx, "used-skill-0");
        assert!(skill.top() > bounds(cx, "reply-card").bottom(), "{width}: {skill:?}");
        assert!(!shown(cx), "{width}: the reply ends in sight");
    }
}

// Gasho.Epic#2141: 前のページで「最新に戻る」と重ならず、どちらも押せる.
#[test]
fn on_a_page_before_the_latest_it_is_clear_of_the_way_back_and_both_are_pressed() {
    for width in WIDTHS {
        let mut app = TestAppContext::single();
        let (root, cx) = paged(&mut app, width, &[&long(), "終わりました。"]);
        go_page(&root, cx, 0);
        let (down, back) = (bounds(cx, "to-latest"), bounds(cx, "page-latest"));
        assert!(down.bottom() < back.top(), "{width}: {down:?} {back:?}");
        assert!((down.center().x - back.center().x).abs() < px(1.), "{width}");

        click(&root, cx, down.center());
        assert_eq!(page(&root, cx), 0, "{width}: the page stays");
        assert!(!shown(cx), "{width}: at the end");
        let card = bounds(cx, "reply-card");
        assert_eq!(bounds(cx, "page-latest"), back, "{width}: the way back stays");
        assert!(card.bottom() < back.top(), "{width}: {card:?} {back:?}");

        let over = bounds(cx, "conversation").origin + point(px(10.), px(100.));
        wheel(cx, over, px(100_000.));
        settle(&root, cx);
        assert_eq!(bounds(cx, "to-latest"), down, "{width}: at the top again");
        click(&root, cx, back.center());
        assert_eq!(page(&root, cx), 1, "{width}: the latest page");
    }
}

// Gasho.Epic#732: ボタンの周りで会話は隠れず、これまでどおり押せる.
#[test]
fn around_it_the_page_goes_on_and_is_pressed_as_before() {
    for width in WIDTHS {
        let mut app = TestAppContext::single();
        let reply = format!("{}[{}]({HREF})\n\n{}", "一つの段落。\n\n".repeat(30), link(), long());
        let (root, cx) = paged(&mut app, width, &[&reply]);
        let button = bounds(cx, "to-latest");
        let room = bounds(cx, "session-page");
        assert_eq!(button.size, gpui::size(px(40.), px(40.)), "{width}");
        assert!(button.bottom() < bounds(cx, "message-box").top(), "{width}");

        // The link's first line goes across the page, under the button and beside it.
        let beside = bring(&root, cx, button.center().y, on_link);
        assert!(!button.contains(&beside), "{width}: {beside:?} in {button:?}");
        assert_eq!(bounds(cx, "to-latest"), button, "{width}: it is there");
        let before = scrolled(&root, cx);
        click(&root, cx, button.center());
        assert_eq!(cx.opened_url(), None, "{width}: under the button");
        assert!(scrolled(&root, cx).0 > before.0, "{width}: the button is pressed");
        assert_eq!(bounds(cx, "session-page"), room, "{width}: as high without it");

        let beside = bring(&root, cx, button.center().y, on_link);
        assert!(shown(cx), "{width}: it is there again");
        click(&root, cx, beside);
        assert_eq!(cx.opened_url().as_deref(), Some(HREF), "{width}: beside the button");
    }
}

// Gasho.Epic#2141: 返答の途中でも、同じ条件で出す。そのあと続きを追うかは、変えない.
#[test]
fn as_the_reply_grows_it_comes_and_the_page_stays_where_it_is_read() {
    for width in WIDTHS {
        let mut app = TestAppContext::single();
        let (root, cx) = paged(&mut app, width, &["はい。"]);
        assert!(!shown(cx), "{width}: short");
        answer(&root, cx, &[&long()]);
        assert!(shown(cx), "{width}: longer");
        assert_eq!(scrolled(&root, cx).0, px(0.), "{width}");

        let button = bounds(cx, "to-latest").center();
        click(&root, cx, button);
        assert!(at_end(&root, cx), "{width}: where it ends by then");
        let at = scrolled(&root, cx).0;
        answer(&root, cx, &[&long().repeat(2)]);
        assert_eq!(scrolled(&root, cx).0, at, "{width}: what comes is not followed");
        assert!(shown(cx), "{width}: longer again");
    }
}

// Gasho.Epic#2141: 会話を続けて並べる形のボタンは、出る条件（120px）も場所も変わらない.
#[test]
fn over_the_conversation_shown_whole_it_is_there_from_120px_off_its_end_as_before() {
    for width in WIDTHS {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, width, json!({}));
        let over = bounds(cx, "conversation").origin + point(px(10.), px(100.));
        wheel(cx, over, px(-100_000.));
        settle(&root, cx);
        assert!(!shown(cx), "{width}: at the end");
        let end = list_scrolled(&root, cx);
        for (off, there) in [(FOLLOW - 2., false), (FOLLOW + 2., true), (FOLLOW - 2., false)] {
            let by = end + px(off) - list_scrolled(&root, cx);
            wheel(cx, over, by);
            settle(&root, cx);
            assert_eq!(shown(cx), there, "{width}: {off}px off the end");
            if there {
                let (button, column) = (bounds(cx, "to-latest"), bounds(cx, "composer-column"));
                assert_eq!(column.top() - button.bottom(), px(12.), "{width}");
                assert!((column.center().x - button.center().x).abs() < px(1.), "{width}");
            }
        }
    }
}

/// Scrolls the conversation shown whole until it is `off` its end, with the wheel alone: nothing else has the box drawn
/// again.
#[track_caller]
fn wheel_to(root: &Entity<Root>, cx: &mut VisualTestContext, off: f32) {
    let max = root.read_with(cx, |root, _| {
        root.detail_ref().expect("the session is open").scroll.max_offset().y
    });
    let over = bounds(cx, "conversation").origin + point(px(10.), px(100.));
    let by = px(off) - max - list_scrolled(root, cx);
    wheel(cx, over, by);
    cx.run_until_parked();
    let now = list_scrolled(root, cx) + max;
    assert!((now - px(off)).abs() < px(1.), "{now:?} off the end, not {off}px");
}

// Gasho.Epic#2145: 続けて並べる形で、ホイールだけで上へ動かしても、120px の境目を越えたところで出る.
#[test]
fn over_the_conversation_shown_whole_the_wheel_alone_brings_it() {
    for width in WIDTHS {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, width, json!({}));
        wheel_to(&root, cx, 0.);
        settle(&root, cx);
        assert!(!shown(cx), "{width}: at the end");
        for (off, there) in [(FOLLOW - 2., false), (FOLLOW + 2., true), (3. * FOLLOW, true)] {
            wheel_to(&root, cx, off);
            assert_eq!(shown(cx), there, "{width}: {off}px off the end");
        }
    }
}

// Gasho.Epic#2145: ホイールだけで戻しても、120px の境目を越えたところで消え、一番下に残らない.
#[test]
fn over_the_conversation_shown_whole_the_wheel_alone_takes_it_away() {
    for width in WIDTHS {
        for near in [FOLLOW - 2., 0.] {
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, width, json!({}));
            wheel_to(&root, cx, 3. * FOLLOW);
            settle(&root, cx);
            for (off, there) in [(FOLLOW + 2., true), (near, false)] {
                wheel_to(&root, cx, off);
                assert_eq!(shown(cx), there, "{width}: {off}px off the end");
            }
        }
    }
}

// Gasho.Epic#2145: 会話をスクロールするあいだ、入力欄を描き直すのは、ボタンが出る・消えるときだけ.
#[test]
fn as_the_wheel_scrolls_the_conversation_shown_whole_the_box_is_drawn_again_only_for_it() {
    for width in WIDTHS {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, width, json!({}));
        wheel_to(&root, cx, 0.);
        settle(&root, cx);
        let (message_box, conversation) =
            root.read_with(cx, |root, _| (root.composer.entity_id(), root.conversation_shown()));
        for (off, again) in [
            (FOLLOW / 2., 0),
            (FOLLOW - 2., 0),
            (FOLLOW + 2., 1),
            (2. * FOLLOW, 0),
            (3. * FOLLOW, 0),
            (FOLLOW + 2., 0),
            (FOLLOW - 2., 1),
            (0., 0),
        ] {
            let before = (drawn::times(message_box), drawn::times(conversation));
            wheel_to(&root, cx, off);
            assert_eq!(
                drawn::times(message_box) - before.0,
                again,
                "{width}: {off}px off the end"
            );
            assert!(drawn::times(conversation) > before.1, "{width}: {off}px, scrolled");
        }
    }
}
