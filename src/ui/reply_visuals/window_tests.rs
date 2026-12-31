// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The figures of a reply as a window lays them out, on the last of two pages of a conversation.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use egpui::{DonutChart, DonutDatum, StatCard, TrafficCard, TrafficChannel, TrafficPoint, TrafficRange};
use gpui::{
    AnyElement, App, Bounds, Context, Entity, Hsla, Modifiers, Pixels, Quad, Render, ScrollDelta, ScrollEvent,
    TestAppContext, VisualTestContext, Window, div, point, prelude::*, px, size,
};
use serde_json::{Value, json};

use crate::ui::anim::set_motion_reduced;
use crate::ui::detail::layer_tests::Written;
use crate::ui::parts::window_for_test;
use crate::ui::tab_stops::session_tests::{at, redraw, session, tab};
use crate::ui::tests::root_for_test;
use crate::ui::theme::{BACKGROUND, set, set_egpui_theme};
use crate::ui::{INPUT, Root, Screen};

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
        let mut transcript = live.detail.as_mut().unwrap().transcript_mut();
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
        drop(transcript);
        root
    });
    cx.simulate_resize(size(px(width), px(900.)));
    cx.run_until_parked();
    (root, cx)
}

/// Where `selector` is now: drawn again first, as gpui keeps the bounds of a part it takes from its cache from an
/// earlier frame.
fn drawn(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    is_drawn(root, cx, selector).unwrap_or_else(|| panic!("{selector} is not drawn"))
}

/// As [`drawn`], of what may not be.
fn is_drawn(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &'static str) -> Option<Bounds<Pixels>> {
    root.update(cx, |root, cx| root.redraw_conversation(cx));
    cx.run_until_parked();
    cx.debug_bounds(selector)
}

/// Puts the pointer at `at`.
fn hover(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.run_until_parked();
}

/// The quads painted last, with their bounds in the window's pixels.
fn quads(cx: &mut VisualTestContext) -> Vec<(Bounds<Pixels>, Quad)> {
    let (scale, quads) = cx.update(|window, _| (window.scale_factor(), window.painted_quads()));
    let length = |scaled: gpui::ScaledPixels| px(scaled.0 / scale);
    quads
        .into_iter()
        .map(|quad| {
            let Bounds { origin, size: extent } = quad.bounds;
            let bounds = Bounds::new(
                point(length(origin.x), length(origin.y)),
                size(length(extent.width), length(extent.height)),
            );
            (bounds, quad)
        })
        .collect()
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

/// Draws an element in a window of its own.
struct Drawing(Box<dyn Fn() -> AnyElement>);

impl Render for Drawing {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(600.)).child((self.0)())
    }
}

/// The numbers `element` has written with the function given to it once nothing moves; then once nothing moves after
/// each of `keys` too, with the focus `focus` gives.
fn written(
    element: impl Fn(Rc<dyn Fn(f64) -> String>, &gpui::FocusHandle) -> AnyElement + 'static,
    keys: &[&str],
) -> Vec<f64> {
    let mut app = TestAppContext::single();
    app.update(set_egpui_theme);
    let focus = app.update(|cx: &mut App| cx.focus_handle());
    let numbers: Rc<RefCell<Vec<f64>>> = Rc::default();
    let (kept, handle) = (numbers.clone(), focus.clone());
    let (_, cx) = app.add_window_view(move |_, _| {
        Drawing(Box::new(move || {
            let numbers = kept.clone();
            let write = move |n: f64| {
                numbers.borrow_mut().push(n);
                n.to_string()
            };
            element(Rc::new(write), &handle)
        }))
    });
    let mut at_rest = Vec::new();
    let mut settle = |cx: &mut VisualTestContext| {
        for _ in 0..3 {
            // What it writes on the way to a number is an `f32`'s.
            numbers.borrow_mut().clear();
            cx.executor().advance_clock(Duration::from_secs(2));
            cx.update(|window, _| window.refresh());
            cx.run_until_parked();
        }
        at_rest.append(&mut numbers.borrow_mut());
    };
    // Off the figure: gpui takes a key pressed with the pointer over it as the pointer leaving.
    hover(cx, point(px(700.), px(700.)));
    settle(cx);
    cx.update(|window, cx| window.focus(&focus, cx));
    for key in keys {
        cx.simulate_keystrokes(key);
        settle(cx);
    }
    at_rest
}

/// Whether `want` is among `numbers`, and no other number `f32` rounds as it does (123,456,792 for 123,456,789).
fn exact(numbers: &[f64], want: f64) -> bool {
    let alike: Vec<_> = numbers.iter().filter(|&&n| n as f32 == want as f32).collect();
    !alike.is_empty() && alike.iter().all(|&&n| n == want)
}

// gasho-web counts in doubles, and stops at the number written.
#[test]
fn a_figure_writes_the_numbers_it_is_given_not_their_f32s() {
    let tile = |keys: &[&str]| {
        written(
            |write, focus| {
                StatCard::new("tile", "件数", 123_456_789.)
                    .trend(vec![100_000_001., 110_000_001.5])
                    .animated(false)
                    .focus_handle(focus)
                    .format(move |n| write(n))
                    .into_any_element()
            },
            keys,
        )
    };
    let numbers = tile(&[]);
    assert!(exact(&numbers, 123_456_789.), "{numbers:?}");
    // The points of its line as the keys choose them, from the last.
    let numbers = tile(&["left", "left"]);
    for point in [110_000_001.5, 100_000_001.] {
        assert!(exact(&numbers, point), "{point} in {numbers:?}");
    }

    let numbers = written(
        |write, _| {
            DonutChart::new("donut")
                .data(vec![DonutDatum::new("A", 123_456_780.), DonutDatum::new("B", 9.)])
                .animated(false)
                .format_value(move |n| write(n))
                .into_any_element()
        },
        &[],
    );
    assert!(exact(&numbers, 123_456_789.), "{numbers:?}");

    let numbers = written(
        |write, _| {
            let points = vec![
                TrafficPoint::new("1").value("a", 123_456_780.),
                TrafficPoint::new("2").value("a", 9.),
            ];
            TrafficCard::new("traffic")
                .channels(vec![TrafficChannel::new("a", "A")])
                .ranges(vec![TrafficRange::new("day", "日", points)])
                .animated(false)
                .format(move |n| write(n))
                .into_any_element()
        },
        &[],
    );
    assert!(exact(&numbers, 123_456_789.), "{numbers:?}");
}

// The same through a reply: what is drawn of the numbers its block has.
#[test]
fn a_reply_s_figures_say_the_numbers_of_their_block() {
    let usd = json!({"style": "currency", "currency": "USD"});
    let tile = |stat: Value| json!({"component": "stat-card", "stats": [stat]});
    let days = json!([{"label": "1", "values": {"a": 123_456_780}}, {"label": "2", "values": {"a": 9}}]);
    for (block, says) in [
        (tile(json!({"label": "件数", "value": 123_456_789})), "123,456,789"),
        (
            tile(json!({"label": "売上", "value": -1_234_567.89, "format": usd})),
            "-$1,234,567.89",
        ),
        (
            json!({"component": "donut-chart",
                "data": [{"label": "A", "value": 123_456_780}, {"label": "B", "value": 9}]}),
            "123,456,789",
        ),
        (
            json!({"component": "traffic-card", "channels": [{"id": "a", "label": "A"}],
                "ranges": [{"id": "day", "label": "日", "points": days}]}),
            "123,456,789",
        ),
    ] {
        let text = Arc::new(Written::default());
        let mut app = TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, text.clone());
        still_figure(&mut app, &block);
        assert!(text.drew(says), "{says} of {block}");
    }

    // A point of a tile's line, as the pointer is over it: the last, one `f32` with the first.
    let text = Arc::new(Written::default());
    let mut app = TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, text.clone());
    let block = tile(json!({"label": "件数", "value": 123_456_789, "trend": [100_000_001, 100_000_003]}));
    let (root, cx) = still_figure(&mut app, &block);
    let card = drawn(&root, cx, "figure-stat-rest");
    hover(cx, point(card.right() - px(10.), card.center().y));
    for _ in 0..3 {
        cx.executor().advance_clock(Duration::from_secs(1));
        drawn(&root, cx, "figure-stat-rest");
    }
    assert!(text.drew("100,000,003"));
}

/// How tall the tiles of a block with four of `stat` are, in a row of narrow ones.
fn narrow_tile_height(stat: Value) -> Pixels {
    let mut app = TestAppContext::single();
    let block = json!({"component": "stat-card", "stats": [stat, stat, stat, stat]});
    let (root, cx) = figure(&mut app, 1400., &block);
    // Its columns follow the width measured in the frame before.
    drawn(&root, cx, "figure-stat-rest");
    drawn(&root, cx, "figure-stat-rest").size.height
}

// gasho-web's value wraps at its space, and inside a number too long for the tile (the reply's `break-words`).
#[test]
fn a_number_too_wide_for_its_tile_breaks() {
    let one = narrow_tile_height(json!({"label": "件数", "value": 12}));
    let unit = json!({"label": "件数", "value": 12_345_678, "format": {"unit": " トークン"}});
    let line = narrow_tile_height(unit) - one;
    assert!(line > px(20.), "{line:?} more");
    near(
        narrow_tile_height(json!({"label": "件数", "value": 123_456_789_012_i64})) - one,
        line,
    );
}

// gasho-web's `Intl.Collator("ja")`: hiragana and katakana together, in the order of the syllabary. A table is a figure
// in Gasho Canary (`reply-data-table`).
#[cfg(feature = "canary")]
#[test]
fn a_table_sorts_its_words_in_the_order_of_the_syllabary() {
    let mut app = TestAppContext::single();
    let words = ["みかん", "アップル", "いちご", "オレンジ", "かき"];
    let (root, cx) = figure(
        &mut app,
        1400.,
        &json!({
            "component": "data-table", "defaultSort": {"key": "name", "dir": "asc"},
            "columns": [{"key": "name", "label": "名前", "type": "text"}],
            "rows": words.map(|word| json!({"name": word})),
        }),
    );
    let rows = [
        "data-table-row-n0",
        "data-table-row-n1",
        "data-table-row-n2",
        "data-table-row-n3",
        "data-table-row-n4",
    ];
    let mut order: Vec<_> = std::iter::zip(rows, words)
        .map(|(row, word)| (drawn(&root, cx, row).top(), word))
        .collect();
    order.sort_by(|a, b| a.0.partial_cmp(&b.0).expect("places"));
    assert_eq!(
        order.into_iter().map(|(_, word)| word).collect::<Vec<_>>(),
        ["アップル", "いちご", "オレンジ", "かき", "みかん"]
    );
}

// gasho-web's `ring-1 ring-white/[0.07]` around the table, and not around the cards of a narrow one.
#[cfg(feature = "canary")]
#[test]
fn a_table_has_a_ring_1px_out_from_it_under_its_search_and_its_cards_have_none() {
    // The ring, and the first and the last row, of a table of `count` rows in a window `width` wide.
    let ring = |width: f32, count: usize, last: &'static str| {
        let mut app = TestAppContext::single();
        let rows: Vec<_> = (1..=count).map(|i| json!({"name": format!("見本 {i}")})).collect();
        let (root, cx) = figure(
            &mut app,
            width,
            &json!({"component": "data-table",
                "columns": [{"key": "name", "label": "名前", "type": "text"}], "rows": rows}),
        );
        cx.simulate_resize(size(px(width), px(1600.)));
        let table = drawn(&root, cx, "figure-data-table");
        let rows = is_drawn(&root, cx, "data-table-row-n0").zip(is_drawn(&root, cx, last));
        let color = Hsla::from(crate::ui::theme::overlay(0x12));
        let mut rings: Vec<Bounds<Pixels>> = Vec::new();
        for (bounds, quad) in quads(cx) {
            // gpui paints a border in strips of the whole box.
            let line = quad.border_widths.top.0 > 0. && quad.border_color == color;
            let as_wide = (bounds.size.width - table.size.width - px(2.)).abs() <= px(0.5);
            if line && as_wide && table.contains(&bounds.center()) && !rings.contains(&bounds) {
                rings.push(bounds);
            }
        }
        (table, rows, rings)
    };
    // A short table is all of its figure; a long one has its search over it, out of the ring.
    for (count, last, searched) in [(3, "data-table-row-n2", false), (12, "data-table-row-n11", true)] {
        let (table, rows, rings) = ring(1400., count, last);
        let (first, last) = rows.expect("rows");
        let [ring] = rings[..] else {
            panic!("one ring around {count} rows, not {rings:?}");
        };
        near(ring.left(), first.left() - px(1.));
        near(ring.right(), first.right() + px(1.));
        near(ring.bottom(), last.bottom() + px(1.));
        near(first.top() - ring.top(), px(1. + 45.));
        near(first.left(), table.left());
        near(first.size.width, table.size.width);
        assert_eq!(ring.top() > table.top(), searched, "{ring:?} in {table:?}");
    }
    let (_, rows, rings) = ring(600., 3, "data-table-row-n2");
    assert!(rows.is_none(), "cards");
    assert_eq!(rings, []);
}

/// Goes by Tab from the message box of a conversation whose reply is `block` until it is back there, and calls `each`
/// at every place it comes to.
fn tab_round(block: &Value, mut each: impl FnMut(&Entity<Root>, &mut VisualTestContext)) {
    let mut app = TestAppContext::single();
    let reply = format!("```gasho-ui\n{block}\n```");
    let entries = json!([
        {"uuid": "u1", "role": "user", "blocks": [{"type": "text", "text": "調べて"}]},
        {"uuid": "a1", "role": "assistant", "blocks": [{"type": "text", "text": reply}]}
    ]);
    let (root, cx) = session(&mut app, true, entries, json!([]));
    cx.update(|_, cx| set_egpui_theme(cx));
    let message = root.read_with(cx, |root, cx| root.focus(INPUT, cx));
    cx.update(|window, cx| window.focus(&message, cx));
    redraw(&root, cx);
    let start = at(&root, cx);
    for _ in 0..100 {
        tab(&root, cx, false);
        if at(&root, cx) == start {
            return;
        }
        each(&root, cx);
    }
    panic!("Tab does not come back to the message box");
}

// gasho-web's `tabIndex={spark ? 0 : undefined}`.
#[test]
fn tab_stops_only_at_a_number_tile_with_a_line() {
    for (trend, stops) in [(json!([4, 9]), true), (json!([]), false)] {
        let block = json!({"component": "stat-card", "stats": [{"label": "件数", "value": 9, "trend": trend}]});
        let mut stopped = false;
        tab_round(&block, |root, cx| {
            stopped |= is_drawn(root, cx, "figure-stat-keyed").is_some();
        });
        assert_eq!(stopped, stops, "with {trend}");
    }
}

/// The color of the page's focus outline.
fn page_outline(cx: &mut VisualTestContext) -> Hsla {
    cx.update(|_, cx| cx.global::<egpui::Theme>().indicator_active)
}

/// The focus rings painted around the parts of a figure at `figure`.
fn rings_in(cx: &mut VisualTestContext, figure: Bounds<Pixels>) -> Vec<Bounds<Pixels>> {
    let page = page_outline(cx);
    // A part's own ring is a white seen through (`ring-white/30`, `/40`); the page's is the theme's.
    let is_ring = |color: Hsla| color == page || (color.l == 1. && (0.25..0.45).contains(&color.a));
    let around = figure.dilate(px(8.));
    let mut rings = Vec::new();
    for (bounds, quad) in quads(cx) {
        // gpui paints a border in strips of the whole box, and one without round corners as a ground of its color.
        let ring = if quad.border_widths.top.0 > 0. {
            is_ring(quad.border_color)
        } else {
            quad.background.as_solid() == Some(page)
        };
        let within = around.contains(&bounds.origin) && around.contains(&bounds.bottom_right());
        if ring && within && !rings.contains(&bounds) {
            rings.push(bounds);
        }
    }
    rings
}

/// The most focus rings seen at once around the parts of the figure of `block`, as Tab goes round the window.
fn focus_rings(block: &Value, selector: &'static str) -> usize {
    let mut most = 0;
    tab_round(block, |root, cx| {
        let figure = drawn(root, cx, selector);
        most = most.max(rings_in(cx, figure).len());
    });
    most
}

// gasho-web's `focus-visible:ring-2` in place of the outline, and `outline-none` alone on the area chart.
#[test]
fn a_figure_s_part_has_one_focus_ring_and_the_area_chart_none() {
    let bars = json!({"component": "bar-chart", "title": "週", "series": [{"key": "a", "label": "A"}],
        "data": [{"label": "月", "a": 1}, {"label": "火", "a": 2}]});
    assert_eq!(focus_rings(&bars, "figure-bar-chart"), 1);
    let area = json!({"component": "interactive-area-chart", "title": "推移", "ranges": {"7D": [
        {"date": "2026-12-01", "value": 1}, {"date": "2026-12-02", "value": 3}
    ]}});
    assert_eq!(focus_rings(&area, "figure-interactive-area-chart"), 0);
}

/// The number of focus rings at each stop in the figure of `block` that shows any, as Tab goes round a window tall enough
/// for all of it.
fn rings_by_stop(block: &Value, selector: &'static str) -> Vec<usize> {
    let mut stops = Vec::new();
    tab_round(block, |root, cx| {
        cx.simulate_resize(size(px(1400.), px(2000.)));
        redraw(root, cx);
        // A field's ring comes in over 150ms.
        cx.executor().advance_clock(Duration::from_millis(200));
        redraw(root, cx);
        let figure = drawn(root, cx, selector);
        stops.push(rings_in(cx, figure).len());
    });
    stops.retain(|rings| *rings > 0);
    stops
}

// gasho-web's `outline-none`: the plot's own ring is under its canvas.
#[test]
fn a_candlestick_chart_s_buttons_have_one_focus_ring_and_its_plot_none() {
    let bars: Vec<_> = (1..=30)
        .map(|day| json!({"time": format!("2026-11-{day:02}"), "open": 1, "high": 2, "low": 0.5, "close": 1.5}))
        .collect();
    let block = json!({"component": "candlestick-chart", "symbol": "XMPL", "bars": bars});
    // The two ranges, the button that resets the zoom, and the link; the plot between the last two shows none.
    assert_eq!(rings_by_stop(&block, "figure-candlestick-chart"), [1, 1, 1, 1]);
}

#[cfg(feature = "canary")]
#[test]
fn a_table_s_search_and_headings_have_one_focus_ring() {
    let rows: Vec<_> = (1..=30).map(|i| json!({"name": format!("見本 {i}"), "n": i})).collect();
    let block = json!({"component": "data-table", "rows": rows, "columns": [
        {"key": "name", "label": "名前", "type": "text"}, {"key": "n", "label": "数", "type": "number"}
    ]});
    // The search, the box of the rows (the line at its bottom), the two headings, and 「さらに表示」.
    assert_eq!(rings_by_stop(&block, "figure-data-table"), [1, 1, 1, 1, 1]);
}

// gasho-web's `<a>` has no `outline-none`: the browser's outline is all that tells where the focus is.
#[test]
fn the_link_under_a_candlestick_chart_has_one_focus_ring() {
    let block = json!({"component": "candlestick-chart", "symbol": "XMPL", "bars": [
        {"time": "2026-12-01", "open": 1, "high": 2, "low": 0.5, "close": 1.5},
        {"time": "2026-12-02", "open": 1.5, "high": 2, "low": 1, "close": 1.8}
    ]});
    let mut most = 0;
    tab_round(&block, |root, cx| {
        let figure = drawn(root, cx, "figure-candlestick-chart");
        // The link is the only stop in the line under the chart.
        let mut rings = rings_in(cx, figure);
        rings.retain(|ring| ring.top() > figure.bottom() - px(40.));
        most = most.max(rings.len());
    });
    assert_eq!(most, 1);
}

// gasho-web's box of the rows (`tabIndex={0}`) has no `outline-none` either. Its table cuts all of the outline but the
// bottom, over the line of 「さらに表示」.
#[cfg(feature = "canary")]
#[test]
fn the_box_of_a_long_table_s_rows_shows_the_focus_at_its_bottom() {
    let rows: Vec<_> = (1..=30).map(|i| json!({"name": format!("見本 {i}")})).collect();
    let block = json!({"component": "data-table",
        "columns": [{"key": "name", "label": "名前", "type": "text"}], "rows": rows});
    let mut most = 0;
    tab_round(&block, |root, cx| {
        // Tall enough for the table and what is under it.
        cx.simulate_resize(size(px(1400.), px(2000.)));
        let table = drawn(root, cx, "figure-data-table");
        let page = page_outline(cx);
        let lines = quads(cx).into_iter().filter(|(bounds, quad)| {
            let thin = (bounds.size.height - px(2.)).abs() <= px(0.5) && bounds.size.width > table.size.width * 0.9;
            thin && table.contains(&bounds.center()) && quad.background.as_solid() == Some(page)
        });
        most = most.max(lines.count());
    });
    assert_eq!(most, 1);
}

/// Two series of bars, the first with a name of `label`.
fn two_series(label: &str) -> Value {
    json!({"component": "bar-chart", "title": "週",
        "series": [{"key": "a", "label": label}, {"key": "b", "label": "B"}],
        "data": [{"label": "月", "a": 1, "b": 2}, {"label": "火", "a": 2, "b": 1}, {"label": "水", "a": 2, "b": 1}]})
}

// gasho-web's tooltip is at most as wide as its chart, its names wrapping in it.
#[test]
fn a_long_name_s_tooltip_stays_within_its_chart() {
    let mut app = TestAppContext::single();
    let name = "東京都と神奈川県と千葉県と埼玉県の、店と通信販売を合わせた、税を除いた売上の合計".repeat(3);
    let (root, cx) = figure(&mut app, 720., &two_series(&name));
    let plot = drawn(&root, cx, "bar-plot");
    for along in [0.1, 0.9] {
        hover(cx, point(plot.left() + plot.size.width * along, plot.center().y));
        cx.executor().advance_clock(Duration::from_secs(1));
        let tip = drawn(&root, cx, "chart-tooltip");
        assert!(
            tip.left() >= plot.left() - px(0.5) && tip.right() <= plot.right() + px(0.5),
            "{tip:?} in {plot:?}"
        );
    }
}

// gasho-web's chips are at most as wide as their figure, their names wrapping in them.
#[test]
fn a_long_name_wraps_in_the_legend_within_its_figure() {
    let name = "東京都と神奈川県と千葉県と埼玉県の、店と通信販売を合わせた、税を除いた売上の合計".repeat(3);
    let legend = |label: &str| {
        let mut app = TestAppContext::single();
        let (root, cx) = figure(&mut app, 720., &two_series(label));
        ["figure-bar-chart", "bar-legend-0", "bar-legend-1"].map(|part| drawn(&root, cx, part))
    };
    let [_, short, beside] = legend("A");
    assert_eq!(short.size.height, px(32.));
    near(beside.left(), short.right() + px(4.));
    assert_eq!(beside.top(), short.top());
    let [figure, long, below] = legend(&name);
    assert!(
        long.left() >= figure.left() - px(0.5) && long.right() <= figure.right() + px(0.5),
        "{long:?} in {figure:?}"
    );
    assert!(long.size.height > px(32.), "{long:?}");
    assert!(below.top() >= long.bottom(), "{below:?} under {long:?}");
}

/// Checks that `part` of the figure `block` draws is one line of text with a short name, and that a long one wraps
/// in it: its lines stay within the figure, which grows by them.
fn a_long_name_wraps_in(selector: &'static str, part: &'static str, block: impl Fn(&str) -> Value) {
    let drawn_with = |name: &str| {
        let mut app = TestAppContext::single();
        let (root, cx) = figure(&mut app, 720., &block(name));
        (drawn(&root, cx, selector), is_drawn(&root, cx, part))
    };
    let name = "東京都と神奈川県と千葉県と埼玉県の、店と通信販売を合わせた、税を除いた売上の合計";
    // Both are wider than the figure: a first one moves what is beside it to the next line, wrapped or not.
    let (figure, long) = drawn_with(&name.repeat(3));
    let (taller, _) = drawn_with(&name.repeat(9));
    assert!(
        taller.size.height >= figure.size.height + px(36.),
        "{taller:?}, and {figure:?} with a third of the name"
    );
    let long = long.expect("drawn");
    assert!(
        long.left() >= figure.left() - px(0.5) && long.right() <= figure.right() + px(0.5),
        "{long:?} in {figure:?}"
    );
    let (_, short) = drawn_with("A");
    assert_eq!(short.expect("drawn").size.height, px(18.));
}

#[test]
fn a_long_name_wraps_in_the_legend_of_a_traffic_card() {
    a_long_name_wraps_in("figure-traffic-card", "traffic-legend-0", |name| {
        let points = json!([{"label": "月", "values": {"a": 1, "b": 2}}, {"label": "火", "values": {"a": 2, "b": 1}}]);
        json!({"component": "traffic-card", "ranges": [{"id": "w", "label": "週", "points": points}],
            "channels": [{"id": "a", "label": name}, {"id": "b", "label": "B"}]})
    });
}

#[test]
fn a_long_name_wraps_in_the_biggest_drop_of_a_funnel() {
    a_long_name_wraps_in("figure-funnel-chart", "funnel-drop", |name| {
        json!({"component": "funnel-chart",
            "stages": [{"label": name, "value": 9}, {"label": "B", "value": 3}, {"label": "C", "value": 2}]})
    });
}

// gasho-web's `transition-[opacity,background-color] duration-150` of a chip.
#[test]
fn the_ground_of_a_legend_s_chip_changes_over_150ms() {
    let mut app = TestAppContext::single();
    let (root, cx) = figure(&mut app, 1400., &two_series("A"));
    let chip = drawn(&root, cx, "bar-legend-0");
    let ground = |cx: &mut VisualTestContext, after: u64| {
        cx.executor().advance_clock(Duration::from_millis(after));
        drawn(&root, cx, "bar-legend-0");
        let on_chip = |bounds: Bounds<Pixels>| (bounds.center().x - chip.center().x).abs() <= px(0.5);
        quads(cx)
            .iter()
            .filter(|(bounds, _)| on_chip(*bounds) && (bounds.size.height - chip.size.height).abs() <= px(0.5))
            .filter_map(|(_, quad)| quad.background.as_solid())
            .map(|color| color.a)
            .fold(0., f32::max)
    };
    let rest = ground(cx, 0);
    hover(cx, chip.center());
    let (start, half, end, after) = (ground(cx, 0), ground(cx, 75), ground(cx, 80), ground(cx, 200));
    assert_eq!(start, rest);
    assert!(rest < half && half < end, "{rest}, {half}, then {end}");
    assert_eq!(end, after);
}

// gasho-web's `title="拡大を戻す"`.
#[test]
fn the_button_that_resets_a_candlestick_chart_s_zoom_says_what_it_does() {
    let mut app = TestAppContext::single();
    let (root, cx) = figure(
        &mut app,
        1400.,
        &json!({"component": "candlestick-chart", "symbol": "XMPL", "bars": [
            {"time": "2026-12-01", "open": 1, "high": 2, "low": 0.5, "close": 1.5},
            {"time": "2026-12-02", "open": 1.5, "high": 2, "low": 1, "close": 1.8}
        ]}),
    );
    let button = drawn(&root, cx, "candlestick-reset").center();
    hover(cx, button);
    assert!(is_drawn(&root, cx, "tooltip").is_none(), "not as the pointer passes");
    cx.executor().advance_clock(Duration::from_secs(1));
    drawn(&root, cx, "tooltip");
}

// The dot on the line is cut out of the card it is on (`stroke="var(--background)"`).
#[test]
fn the_dot_on_an_earnings_line_has_an_edge_of_the_ground_s_color() {
    set(&[("background".to_owned(), "#102030".to_owned())].into());
    let mut app = TestAppContext::single();
    let (root, cx) = figure(&mut app, 1400., &earnings());
    let card = drawn(&root, cx, "figure-earnings");
    // The dot: 4.5px around, and an edge of 2px on its line.
    let dot = |cx: &mut VisualTestContext| {
        quads(cx).into_iter().find_map(|(bounds, quad)| {
            let round = (bounds.size.width - px(11.)).abs() <= px(0.6) && bounds.size.width == bounds.size.height;
            (round && card.contains(&bounds.center()) && quad.border_widths.top.0 > 0.).then_some(quad.border_color)
        })
    };
    let steps = (f32::from(card.size.height) / 12.) as usize;
    let edge = (0..steps).find_map(|step| {
        hover(cx, point(card.center().x, card.top() + px(12. * step as f32)));
        cx.executor().advance_clock(Duration::from_secs(1));
        drawn(&root, cx, "figure-earnings");
        dot(cx)
    });
    assert_eq!(edge, Some(BACKGROUND().into()));
}

fn earnings() -> Value {
    let period = |id: &str, a: u32, b: u32| {
        json!({"id": id, "label": id, "trend": [1, 2, 3],
            "sources": [{"id": "a", "label": "A", "amount": a}, {"id": "b", "label": "B", "amount": b}]})
    };
    json!({"component": "earnings", "title": "収益", "periods": [period("7D", 300, 100), period("30D", 100, 300)]})
}

/// As [`figure`] in a wide window, where the OS asks for less motion.
fn still_figure<'a>(app: &'a mut TestAppContext, block: &Value) -> (Entity<Root>, &'a mut VisualTestContext) {
    app.update(|cx| set_motion_reduced(cx, true));
    figure(app, 1400., block)
}

// gasho-web's `useReducedMotion`, of each figure: what still moved is at once where it goes.
#[test]
fn with_less_motion_another_period_of_earnings_shows_at_once() {
    let mut app = TestAppContext::single();
    let (root, cx) = still_figure(&mut app, &earnings());
    let first = drawn(&root, cx, "earnings-segment-0").size.width;
    let other = drawn(&root, cx, "pill-option-1").center();
    cx.simulate_click(other, Modifiers::none());
    let at_once = drawn(&root, cx, "earnings-segment-0").size.width;
    cx.executor().advance_clock(Duration::from_secs(2));
    let settled = drawn(&root, cx, "earnings-segment-0").size.width;
    assert!(settled < first, "{settled:?} of {first:?}");
    assert_eq!(at_once, settled);
}

#[test]
fn with_less_motion_the_ring_of_a_traffic_card_is_at_once_around_the_next_column() {
    let mut app = TestAppContext::single();
    let points = ["1", "2", "3", "4"].map(|day| json!({"label": day, "values": {"a": 10}}));
    let block = json!({"component": "traffic-card", "channels": [{"id": "a", "label": "A"}],
        "ranges": [{"id": "day", "label": "日", "points": points}]});
    let (root, cx) = still_figure(&mut app, &block);
    let plot = drawn(&root, cx, "traffic-plot");
    // The middle of the first column's place, then of the last one's.
    for along in [0.125, 0.875] {
        let at = point(plot.left() + plot.size.width * along, plot.center().y);
        hover(cx, at);
        let ring = drawn(&root, cx, "traffic-ring");
        assert!(ring.left() <= at.x && at.x <= ring.right(), "{ring:?} around {at:?}");
    }
}

#[cfg(feature = "canary")]
#[test]
fn with_less_motion_the_rows_of_a_table_are_at_once_in_their_new_order() {
    let mut app = TestAppContext::single();
    let block = json!({"component": "data-table",
        "columns": [{"key": "name", "label": "名前", "type": "text"}],
        "rows": [{"name": "い"}, {"name": "あ"}]});
    let (root, cx) = still_figure(&mut app, &block);
    let rows =
        |cx: &mut VisualTestContext| ["data-table-row-n0", "data-table-row-n1"].map(|row| drawn(&root, cx, row).origin);
    let [first, second] = rows(cx);
    // The column's heading, right above the rows (`h-11`).
    cx.simulate_click(first + point(px(24.), px(-22.)), Modifiers::none());
    assert_eq!(rows(cx), [second, first]);
}
