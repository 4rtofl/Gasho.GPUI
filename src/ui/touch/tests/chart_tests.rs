// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 完了の条件 9 of the figures of a reply (4rtofl/Gasho.GPUI#829): what a touch on one tells stays until something else
//! is touched, or the page is scrolled.

use std::sync::Arc;

use super::super::super::detail::layer_tests::Written;
use super::field_tests::{page_to, with_figure};
use super::list_tests::moved;
use super::*;

/// How a figure is left, and what does it.
type Way<'a> = (&'a str, &'a dyn Fn(&mut VisualTestContext));

/// Where nothing is, beside the page's text; the scrollbar is at its other side.
fn elsewhere(figure: Bounds<Pixels>) -> Point<Pixels> {
    point(px(3.), figure.top() - px(30.))
}

fn pointer(cx: &mut VisualTestContext) -> Point<Pixels> {
    cx.update(|window, _| window.mouse_position())
}

/// The figure of `block`, drawn in the middle of the window.
fn figure(root: &Entity<Root>, cx: &mut VisualTestContext, block: &Value) -> Bounds<Pixels> {
    let selector = format!("figure-{}", block["component"].as_str().expect("a component"));
    page_to(root, cx, &selector, 300.);
    laid(cx, &selector)
}

fn bar_chart() -> Value {
    json!({"component": "bar-chart", "title": "見本", "series": [{"key": "a", "label": "A"}],
        "data": [{"label": "1月", "a": 2500}, {"label": "2月", "a": 5731}, {"label": "3月", "a": 8300}]})
}

fn traffic_card() -> Value {
    let point = |label: &str, web: u32| json!({"label": label, "values": {"web": web}});
    json!({"component": "traffic-card", "title": "見本", "channels": [{"id": "web", "label": "Web"}],
        "ranges": [{"id": "d", "label": "日", "points": [point("1日", 2500), point("2日", 5731), point("3日", 8300)]}]})
}

fn earnings() -> Value {
    json!({"component": "earnings", "title": "見本", "periods": [{"id": "m", "label": "月", "trend": [2500, 5731, 8300],
        "sources": [{"id": "a", "label": "A", "amount": 30000}]}]})
}

#[test]
fn a_figure_keeps_the_pointer_where_it_was_touched_until_something_else_is() {
    let away = point(px(-1.), px(-1.));
    for block in [
        bar_chart(),
        traffic_card(),
        earnings(),
        json!({"component": "funnel-chart", "title": "見本",
            "stages": [{"label": "訪問", "value": 100}, {"label": "登録", "value": 40}]}),
        json!({"component": "interactive-area-chart", "title": "見本",
            "ranges": {"7日": [{"date": "2026-12-01", "value": 3}, {"date": "2026-12-02", "value": 5}]}}),
        json!({"component": "activity-heatmap", "title": "見本",
            "days": [{"date": "2026-11-12", "value": 1}, {"date": "2026-12-12", "value": 8}]}),
    ] {
        let mut app = TestAppContext::single();
        let (root, cx) = with_figure(&mut app, true, &block);
        let bounds = figure(&root, cx, &block);
        let at = bounds.center();
        assert!(at.y < laid(cx, "composer-column").top(), "{bounds:?} of {block}");
        tap(cx, at);
        settle(&root, cx);
        assert_eq!(pointer(cx), at, "{block}");
        tap(cx, elsewhere(bounds));
        settle(&root, cx);
        assert_eq!(pointer(cx), away, "something else touched: {block}");

        tap(cx, at);
        settle(&root, cx);
        assert_eq!(pointer(cx), at, "again: {block}");
        moved(cx, true, at, point(px(0.), px(-60.)));
        settle(&root, cx);
        assert_eq!(pointer(cx), away, "scrolled: {block}");
    }
}

// The rows of a table are lit under the pointer, and tell nothing more.
#[test]
fn a_table_of_a_reply_is_left_unlit_as_it_is_touched() {
    let block = json!({"component": "data-table", "title": "見本", "rows": [{"n": 1}, {"n": 2}],
        "columns": [{"key": "n", "label": "数", "type": "number"}]});
    let mut app = TestAppContext::single();
    let (root, cx) = with_figure(&mut app, true, &block);
    let at = figure(&root, cx, &block).center();
    tap(cx, at);
    settle(&root, cx);
    assert_eq!(pointer(cx), point(px(-1.), px(-1.)));
}

#[test]
fn what_a_touch_on_a_chart_tells_stays_until_something_else_is_touched() {
    const VALUE: &str = "5,731";

    for block in [bar_chart(), traffic_card(), earnings()] {
        let written = Arc::new(Written::default());
        let mut app = TestAppContext::build_with_text_system(gpui::TestDispatcher::new(0), None, written.clone());
        let (root, cx) = with_figure(&mut app, true, &block);
        let bounds = figure(&root, cx, &block);
        assert!(!written.says(VALUE), "before it is touched: {block}");
        // The value is the middle one of three; the part of the chart that takes the finger is somewhere down it.
        let mut told = (2..19).map(|i| point(bounds.center().x, bounds.top() + bounds.size.height * (i as f32 / 20.)));
        let at = told
            .find(|&at| {
                tap(cx, at);
                settle(&root, cx);
                written.says(VALUE)
            })
            .unwrap_or_else(|| panic!("a touch tells nothing: {block}"));

        // gpui lays out a line once while it goes on being drawn.
        written.clear();
        settle(&root, cx);
        tap(cx, at);
        settle(&root, cx);
        assert!(!written.says(VALUE), "it was told all along: {block}");

        // The page goes from under the pointer by all but the first; a touch on its scrollbar takes it far.
        let across = point(px(WIDTH - 3.), elsewhere(bounds).y);
        let ways: [Way; 4] = [
            ("touched beside it", &|cx| tap(cx, elsewhere(bounds))),
            ("touched on the scrollbar", &|cx| tap(cx, across)),
            ("scrolled over it", &|cx| moved(cx, true, at, point(px(0.), px(-300.)))),
            ("scrolled beside it", &|cx| {
                moved(cx, true, elsewhere(bounds), point(px(0.), px(300.)))
            }),
        ];
        for (how, go) in ways {
            go(cx);
            settle(&root, cx);
            let again = figure(&root, cx, &block);
            assert!(
                (again.top() - bounds.top()).abs() < px(1.),
                "{again:?}, {bounds:?}: {how}, {block}"
            );
            written.clear();
            tap(cx, at);
            settle(&root, cx);
            assert!(written.says(VALUE), "it had gone, and is told anew: {how}, {block}");
        }
    }
}

/// The window with the sidebar's stack of two Reactions, beside the page where it is `wide`, else in the drawer.
fn with_reactions(app: &mut TestAppContext, wide: bool) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window(app, true, 0);
    if wide {
        let whole = size(px(1194.), px(834.));
        cx.simulate_resize(whole);
        let window = cx.update(|window, _| window.window_handle());
        cx.simulate_window_visual_viewport_change(window, Bounds::new(Point::default(), whole));
    }
    let reaction =
        |id: &str| json!({"id": id, "name": id, "enabled": true, "trigger": {"type": "schedule", "at": "09:00"}});
    let machines = json!([{
        "id": "m1", "name": "box", "connected": true, "canAutomations": true, "canReactions": true,
        "sessions": [{"sessionId": "s1", "cwd": "/r1", "status": "idle", "managed": true}],
        "automations": [reaction("a0"), reaction("a1")]
    }]);
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = serde_json::from_value(machines).expect("a machine");
        live.machines.received = true;
        root.sync_reactions(cx);
        if !wide {
            root.open_drawer(cx);
        }
    });
    settle(&root, cx);
    (root, cx)
}

// The name of a Reaction in the sidebar's stack; in the drawer, which goes as one is touched, nothing is left lit.
#[test]
fn a_reaction_of_the_sidebar_keeps_the_pointer_where_it_was_touched_while_the_sidebar_stays() {
    for wide in [true, false] {
        let mut app = TestAppContext::single();
        let (root, cx) = with_reactions(&mut app, wide);
        // The first circle, 36px wide, 16px from the stack's left and 8px from its top.
        let at = laid(cx, "reactions-stack").origin + point(px(16. + 18.), px(8. + 18.));
        tap(cx, at);
        settle(&root, cx);
        let kept = if wide { at } else { point(px(-1.), px(-1.)) };
        assert_eq!(pointer(cx), kept, "wide: {wide}");
        root.read_with(cx, |root, _| assert!(root.reactions_open()));
    }
}
