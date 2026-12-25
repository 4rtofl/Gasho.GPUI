// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The figures of a reply as a window lays them out, on the last of two pages of a conversation.

use std::time::Duration;

use gpui::{
    Bounds, Entity, Modifiers, Pixels, ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext, point, px, size,
};
use serde_json::{Value, json};

use crate::ui::parts::window_for_test;
use crate::ui::tests::root_for_test;
use crate::ui::{Root, Screen};

/// A conversation of two pages, in a window `width` wide: the last holds `block`, and is longer than the window.
fn figure<'a>(app: &'a mut TestAppContext, width: f32, block: &Value) -> (Entity<Root>, &'a mut VisualTestContext) {
    let mut reply = format!("```gasho-ui\n{block}\n```\n");
    for i in 0..40 {
        reply.push_str(&format!("\n段落 {i}\n"));
    }
    let (root, cx) = window_for_test(app, move |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let Screen::Connected(live) = &mut root.screen else {
            panic!("expected connected screen");
        };
        live.machines.list = serde_json::from_value(json!([{
            "id": "m1", "name": "box", "connected": true,
            "sessions": [{"sessionId": "s1", "cwd": "/repo", "status": "idle", "managed": true}]
        }]))
        .unwrap();
        let transcript = &mut live.detail.as_mut().unwrap().transcript;
        transcript.loaded = true;
        transcript.entries = serde_json::from_value(json!([
            {"uuid": "e0", "role": "user", "blocks": []},
            {"uuid": "e1", "role": "user", "blocks": []},
            {"uuid": "e2", "role": "assistant", "blocks": [{"type": "text", "text": reply}]}
        ]))
        .unwrap();
        transcript.turns = serde_json::from_value(json!([
            {"index": 0, "uuid": "e0", "prompt": "最初"},
            {"index": 1, "uuid": "e1", "prompt": "最新"}
        ]))
        .unwrap();
        root
    });
    cx.simulate_resize(size(px(width), px(900.)));
    cx.run_until_parked();
    (root, cx)
}

/// Where `selector` is now: drawn again first, as gpui keeps the bounds of a part it takes from its cache from an
/// earlier frame.
fn drawn(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    root.update(cx, |root, cx| root.parts.conversation.update(cx, |_, cx| cx.notify()));
    cx.run_until_parked();
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is not drawn"))
}

/// Laid out to the window's pixels, half of one here.
fn near(got: Pixels, want: Pixels) {
    assert!((got - want).abs() <= px(0.5), "{got:?}, not {want:?}");
}

fn scroll(root: &Entity<Root>, cx: &mut VisualTestContext, delta: ScrollDelta) {
    let position = drawn(root, cx, ROOM).center();
    cx.simulate_event(ScrollEvent {
        position,
        delta,
        ..Default::default()
    });
    cx.run_until_parked();
}

fn pixels(x: f32, y: f32) -> ScrollDelta {
    ScrollDelta::Pixels(point(px(x), px(y)))
}

/// The room of a heatmap's weeks, and the weeks that scroll in it: egpui's.
const ROOM: &str = "activity-heatmap-room";
const WEEKS: &str = "activity-heatmap-weeks";

/// 53 weeks, wider than a figure in the widest window.
fn year() -> Value {
    json!({"component": "activity-heatmap", "title": "1 年", "days": [
        {"date": "2025-12-21", "value": 1}, {"date": "2026-12-19", "value": 8}
    ]})
}

// gasho-web's `el.scrollLeft = el.scrollWidth`, as it is first laid out and as its width changes.
#[test]
fn a_year_s_heatmap_starts_at_its_latest_week_and_again_as_its_width_changes() {
    let mut app = TestAppContext::single();
    let (root, cx) = figure(&mut app, 1400., &year());
    let at_the_latest = |cx: &mut VisualTestContext| {
        let (room, weeks) = (drawn(&root, cx, ROOM), drawn(&root, cx, WEEKS));
        assert!(
            weeks.size.width > room.size.width + px(1.),
            "{weeks:?} do not fit in {room:?}"
        );
        near(weeks.right(), room.right());
        room
    };
    let wide = at_the_latest(cx);

    // Where the person scrolled it to stays as it is drawn again; the names of the weekdays, before the room, stay put.
    scroll(&root, cx, pixels(20., 0.));
    assert_eq!(drawn(&root, cx, ROOM), wide);
    near(drawn(&root, cx, WEEKS).right() - wide.right(), px(20.));

    cx.simulate_resize(size(px(720.), px(900.)));
    cx.run_until_parked();
    assert!(at_the_latest(cx).size.width < wide.size.width, "a narrower room");
}

// gasho-web's `scrollIntoView` of the day the arrow keys choose.
#[test]
fn the_arrow_keys_bring_the_day_they_choose_into_view() {
    let mut app = TestAppContext::single();
    let (root, cx) = figure(&mut app, 1400., &year());
    let (room, weeks) = (drawn(&root, cx, ROOM), drawn(&root, cx, WEEKS));
    // The Sunday of the latest week: below the names of the months, in the last column of 11px cells.
    let sunday = point(weeks.right() - px(6.5), weeks.top() + px(18. + 5.5));
    cx.simulate_click(sunday, Modifiers::none());
    for _ in 0..53 {
        cx.simulate_keystrokes("left");
    }
    // 1px on each side of the weeks is the frame's around the day.
    near(drawn(&root, cx, WEEKS).left() + px(1.), room.left());
}

#[test]
fn weeks_that_fit_do_not_scroll() {
    let mut app = TestAppContext::single();
    let days = json!([{"date": "2026-12-01", "value": 1}, {"date": "2026-12-19", "value": 8}]);
    let block = json!({"component": "activity-heatmap", "title": "12 月", "days": days});
    let (root, cx) = figure(&mut app, 1400., &block);
    let weeks = drawn(&root, cx, WEEKS);
    assert!(weeks.right() <= drawn(&root, cx, ROOM).right());
    scroll(&root, cx, pixels(-30., 0.));
    assert_eq!(drawn(&root, cx, WEEKS), weeks);
}

// gasho-web's `overflow-x-auto overflow-y-hidden overscroll-x-contain`: up and down is the conversation's, across is
// the heatmap's, and flips no page.
#[test]
fn a_heatmap_scrolls_only_sideways_and_takes_the_trackpad_s_swipes() {
    let mut app = TestAppContext::single();
    let (root, cx) = figure(&mut app, 1400., &year());
    let down =
        |cx: &mut VisualTestContext| root.read_with(cx, |root, _| root.detail_ref().unwrap().paging.scroll.offset().y);
    let left = drawn(&root, cx, WEEKS).left();
    for (delta, to) in [
        (pixels(0., -60.), -60.),
        (pixels(0., 30.), -30.),
        (ScrollDelta::Lines(point(0., 3.)), 0.),
    ] {
        scroll(&root, cx, delta);
        assert_eq!(drawn(&root, cx, WEEKS).left(), left, "{delta:?}");
        assert_eq!(down(cx), px(to), "{delta:?}");
        cx.executor().advance_clock(Duration::from_secs(1));
    }

    let page = |cx: &mut VisualTestContext| root.read_with(cx, |root, _| root.detail_ref().unwrap().paging.current(2));
    assert_eq!(page(cx), 1);
    // To the weeks before, the way that flips to the page before, then back: each far enough for a page to flip (60px).
    for (across, to) in [(22., left + px(66.)), (-22., left)] {
        for _ in 0..3 {
            scroll(&root, cx, pixels(across, 0.));
        }
        near(drawn(&root, cx, WEEKS).left(), to);
        assert_eq!((page(cx), down(cx)), (1, px(0.)), "the page stays");
        cx.executor().advance_clock(Duration::from_secs(1));
    }
}

/// How tall the number tile of `stat` is.
fn tile_height(stat: Value) -> Pixels {
    let mut app = TestAppContext::single();
    let (root, cx) = figure(&mut app, 1400., &json!({"component": "stat-card", "stats": [stat]}));
    drawn(&root, cx, "figure-stat-rest").size.height
}

// gasho-web's `{sub && …}` and `spark = trend.length > 1`.
#[test]
fn a_number_tile_has_no_room_for_a_line_it_does_not_have() {
    let bare = tile_height(json!({"label": "件数", "value": 9}));
    // `mt-1.5`, and a line of 12px text.
    let period = tile_height(json!({"label": "件数", "value": 9, "period": "今週"}));
    near(period - bare, px(6. + 18.));

    assert_eq!(tile_height(json!({"label": "件数", "value": 9, "trend": []})), bare);
    assert_eq!(tile_height(json!({"label": "件数", "value": 9, "trend": [5]})), bare);
    let line = tile_height(json!({"label": "件数", "value": 9, "trend": [4, 9]}));
    // `pt-3` and the line's 52px, in place of `pb-4`.
    near(line - bare, px(12. + 52. - 16.));
}

// gasho-web's `rounded-[20px] ring-1 ring-[var(--cc-border)]`.
#[test]
fn a_candlestick_chart_has_a_ring_1px_out_from_its_card() {
    let mut app = TestAppContext::single();
    let (root, cx) = figure(
        &mut app,
        1400.,
        &json!({"component": "candlestick-chart", "symbol": "XMPL", "bars": [
            {"time": "2026-12-01", "open": 1, "high": 2, "low": 0.5, "close": 1.5},
            {"time": "2026-12-02", "open": 1.5, "high": 2, "low": 1, "close": 1.8}
        ]}),
    );
    let card = drawn(&root, cx, "figure-candlestick-chart");
    let ring = drawn(&root, cx, "candlestick-ring");
    assert_eq!(ring, card.dilate(px(1.)));
}
