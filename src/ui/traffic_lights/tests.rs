// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The window drawn as on macOS, on Linux (4rtofl/Gasho.Epic#1976): where room is kept for the three buttons that macOS
//! draws, and where the window is dragged by.

use gpui::{
    Bounds, Entity, Modifiers, MouseButton, MouseDownEvent, Pixels, Point, TestAppContext, VisualTestContext, point,
    px, size,
};
use serde_json::json;

use super::super::parts::{drawn, window_for_test};
use super::super::tests::root_for_test;
use super::super::window_controls::{self, told};
use super::super::{Root, Route, Screen, session_tabs, sidebar};
use super::*;

/// A window `width` wide on s1 of m1, whose worktree /repo runs three sessions, drawn as on macOS or not.
fn window(app: &mut TestAppContext, lights: bool, width: f32) -> (Entity<Root>, &mut VisualTestContext) {
    window_controls::show_for_test(false);
    show_for_test(lights);
    let sessions: Vec<serde_json::Value> = (1..=3)
        .map(|i| {
            json!({
                "sessionId": format!("s{i}"), "cwd": "/repo", "managed": true, "status": "idle", "startedAt": i
            })
        })
        .collect();
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!()
        };
        live.machines.list = vec![
            serde_json::from_value(json!({"id": "m1", "name": "box", "connected": true, "sessions": sessions}))
                .unwrap(),
        ]
        .into();
        root
    });
    cx.simulate_resize(size(px(width), px(800.)));
    redraw(&root, cx);
    (root, cx)
}

fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
}

/// What moves is where it goes.
fn settle(root: &Entity<Root>, cx: &mut VisualTestContext) {
    cx.executor().advance_clock(std::time::Duration::from_millis(800));
    redraw(root, cx);
}

fn laid(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is drawn"))
}

fn go(root: &Entity<Root>, cx: &mut VisualTestContext, route: Route) {
    root.update(cx, |root, _| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!()
        };
        live.route = route;
    });
    redraw(root, cx);
}

fn fold(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| root.toggle_sidebar(cx));
    settle(root, cx);
}

fn full_screen(root: &Entity<Root>, cx: &mut VisualTestContext) {
    cx.update(|window, _| window.toggle_fullscreen());
    cx.run_until_parked();
    redraw(root, cx);
}

/// Where the three buttons lie, in a row `row` high: macOS draws them, 12 across each and 8 apart, from 8.
fn buttons(row: f32) -> Bounds<Pixels> {
    let at = position(row);
    Bounds::new(
        point(at.x + px(1.), at.y + px(2.)),
        size(px(WIDTH), px(BUTTON.height - 4.)),
    )
}

/// Presses `at` and moves the mouse held: whether the window began to move.
fn dragged(cx: &mut VisualTestContext, at: Point<Pixels>) -> bool {
    let before = told::moves();
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.run_until_parked();
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(at + point(px(6.), px(3.)), Some(MouseButton::Left), Modifiers::none());
    cx.simulate_mouse_move(at + point(px(12.), px(3.)), Some(MouseButton::Left), Modifiers::none());
    cx.simulate_mouse_up(at + point(px(12.), px(3.)), MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    let moves = told::moves() - before;
    assert!(moves <= 1, "one press moves the window once");
    moves == 1
}

/// Presses `at` twice: whether macOS was told of a double click on the titlebar.
fn double_clicked(cx: &mut VisualTestContext, at: Point<Pixels>) -> bool {
    let (before, moves) = (told::double_clicks(), told::moves());
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.run_until_parked();
    for click_count in [1, 2] {
        cx.simulate_event(MouseDownEvent {
            position: at,
            button: MouseButton::Left,
            modifiers: Modifiers::none(),
            click_count,
            first_mouse: false,
        });
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    }
    cx.run_until_parked();
    assert_eq!(told::moves(), moves, "pressed and let go, the window stays");
    told::double_clicks() - before == 1
}

// 1: the window of macOS hides the system's titlebar and says where its buttons are; the others are as before.
#[test]
fn only_the_window_of_macos_hides_its_titlebar_for_the_three_buttons() {
    let mac = titlebar_for("Gasho".into(), false, true);
    assert!(mac.appears_transparent);
    assert_eq!(mac.traffic_light_position, Some(position(ROW)));
    assert_eq!(mac.title.as_deref(), Some("Gasho"));

    let windows = titlebar_for("Gasho".into(), true, false);
    assert!(windows.appears_transparent);
    assert_eq!(windows.traffic_light_position, None);

    let linux = titlebar_for("Gasho".into(), false, false);
    assert!(!linux.appears_transparent);
    assert_eq!(linux.traffic_light_position, None);
    assert_eq!(linux.title.as_deref(), Some("Gasho"));
}

#[test]
fn macos_always_has_the_three_buttons_row_and_elsewhere_only_with_the_variable_at_1() {
    use std::ffi::OsStr;

    assert!(decide(true, None));
    assert!(!decide(false, None));
    assert!(!decide(false, Some(OsStr::new("0"))));
    assert!(decide(false, Some(OsStr::new("1"))));
}

// 3: in the middle of the row, from its height and the buttons': at whole pixels, which a screen at 100% draws sharp.
#[test]
fn the_three_buttons_are_at_the_middle_of_the_row_they_are_on() {
    assert_eq!(ROW, session_tabs::ROW, "as high as the row of the tabs, with its line");
    for row in [ROW, sidebar::TOP_BAR] {
        let at = position(row);
        let middle = f32::from(at.y) + BUTTON.height / 2.;
        assert!((middle - row / 2.).abs() <= 0.5, "{row}: {at:?}");
        assert_eq!(at.y, at.y.round(), "{row}");
        assert_eq!(f32::from(at.x) + (BUTTON.width - DISC) / 2., LEFT, "{row}");
        assert_eq!(buttons(row).right(), px(LEFT + WIDTH));
        assert!(buttons(row).right() <= px(ROOM));
    }
}

// 2: at the usual width, the sidebar begins with a row 37 high, and its logo's row, as high as before, under that.
#[test]
fn on_macos_the_sidebar_begins_with_a_row_for_the_three_buttons_over_its_logo() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, false, 1400.);
    assert!(cx.debug_bounds("traffic-lights-row").is_none());
    assert_eq!(put(), None, "the buttons are not moved");
    let ids = ["sidebar-logo", "sidebar-fixed", "tab-bar", "tabs-history", "tab-s1"];
    let before = ids.map(|id| laid(cx, id));

    show_for_test(true);
    redraw(&root, cx);
    let width = root.read_with(cx, |root, _| root.sidebar.shown_width());
    let row = laid(cx, "traffic-lights-row");
    assert_eq!(row.origin, point(px(0.), px(0.)));
    assert_eq!(row.size, size(px(width - 1.), px(37.)), "inside the sidebar's line");
    let header = laid(cx, "sidebar-drag");
    assert_eq!(header.top(), row.bottom());
    assert_eq!(
        header.size,
        size(px(width - 1.), px(56.)),
        "the logo's row, as high as it was"
    );
    let [logo, fixed, bar, history, tab] = ids.map(|id| laid(cx, id));
    assert_eq!(logo.origin, before[0].origin + point(px(0.), px(ROW)));
    assert_eq!(fixed.top(), before[1].top() + px(ROW), "what is under the logo");
    assert_eq!([bar, history, tab], [before[2], before[3], before[4]], "the page");
    assert!(cx.debug_bounds("traffic-lights-band").is_none());
    assert_eq!(put(), Some(position(ROW)));
    assert!(row.contains(&buttons(ROW).origin) && row.contains(&buttons(ROW).bottom_right()));
}

// 4 and 5: folded, the row is the window's top left corner: the tabs begin past the buttons, and the sidebar, with its
// line, under them.
#[test]
fn on_macos_the_tabs_of_a_folded_sidebar_begin_past_the_three_buttons_and_the_sidebar_under_them() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, true, 1400.);
    fold(&root, cx);
    let row = laid(cx, "traffic-lights-row");
    assert_eq!(row.origin, point(px(0.), px(0.)));
    assert_eq!(row.size, size(px(sidebar::COLLAPSED), px(ROW)));
    let (bar, history) = (laid(cx, "tab-bar"), laid(cx, "tabs-history"));
    assert_eq!(bar.origin, point(px(sidebar::COLLAPSED), px(0.)));
    assert_eq!(bar.size.height, px(session_tabs::ROW));
    assert!(history.left() >= px(ROOM), "{history:?}");
    assert!(history.left() > buttons(ROW).right());
    assert!(!history.intersects(&buttons(ROW)));

    let beside = laid(cx, "sidebar-beside");
    assert_eq!(beside.top(), row.bottom(), "the sidebar, and its line at its right");
    assert_eq!(beside.bottom(), px(800.));
    assert_eq!(beside.left(), px(0.));
    assert!(laid(cx, "sidebar-logo").top() >= row.bottom());
    assert!(cx.debug_bounds("traffic-lights-band").is_none(), "the tabs are the row");
    assert_eq!(put(), Some(position(ROW)));

    // The tabs are a view of their own, drawn after the page: they keep the room in the frames that draw them alone.
    let drawn = drawn::times(root.entity_id());
    root.update(cx, |root, cx| root.tabs_show(cx));
    cx.run_until_parked();
    assert_eq!(drawn::times(root.entity_id()), drawn);
    assert_eq!(laid(cx, "tab-bar"), bar);
    assert_eq!(laid(cx, "tabs-history"), history);
}

// 6: folded, a screen with no row of tabs is under a row of its own.
#[test]
fn on_macos_a_screen_with_no_tabs_beside_a_folded_sidebar_is_under_the_three_buttons_row() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, true, 1400.);
    go(&root, cx, Route::Home);
    assert!(
        cx.debug_bounds("traffic-lights-band").is_none(),
        "not beside the sidebar unfolded"
    );
    let unfolded = laid(cx, "home-content");
    assert_eq!(unfolded.top(), px(0.));

    fold(&root, cx);
    let band = laid(cx, "traffic-lights-band");
    assert_eq!(band.origin, point(px(sidebar::COLLAPSED), px(0.)));
    assert_eq!(band.size, size(px(1400. - sidebar::COLLAPSED), px(ROW)));
    let content = laid(cx, "home-content");
    assert_eq!(content.top(), band.bottom());
    assert!(!content.intersects(&buttons(ROW)));
    for id in ["home-header", "home-launch"] {
        assert!(!laid(cx, id).intersects(&buttons(ROW)), "{id}");
    }
    assert_eq!(laid(cx, "sidebar-beside").top(), px(ROW));
}

// 7: in a narrow window, the top bar keeps the buttons' room at its left, and they are at its middle.
#[test]
fn on_macos_a_narrow_window_s_top_bar_begins_with_the_three_buttons() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, false, 700.);
    let ids = ["top-bar", "tab-bar"];
    let before = ids.map(|id| laid(cx, id));
    let opener = laid(cx, "sidebar-open");
    assert_eq!(opener.left(), px(12.), "`px-3`");

    show_for_test(true);
    redraw(&root, cx);
    assert_eq!(ids.map(|id| laid(cx, id)), before);
    let moved = laid(cx, "sidebar-open");
    assert_eq!(moved.left(), px(ROOM));
    assert_eq!(moved.size, opener.size);
    assert!(moved.left() > buttons(sidebar::TOP_BAR).right());
    assert_eq!(put(), Some(position(sidebar::TOP_BAR)));
    assert!(laid(cx, "top-bar").contains(&buttons(sidebar::TOP_BAR).bottom_right()));
    assert!(cx.debug_bounds("traffic-lights-band").is_none());

    // What is told over the bar begins past them too.
    root.update(cx, |root, _| root.notice = Some("送れませんでした".into()));
    redraw(&root, cx);
    assert!(laid(cx, "notice-text").left() >= px(ROOM));
}

// The sidebar drawn over a narrow window's page begins with a row as high as the top bar, where the buttons stay.
#[test]
fn on_macos_the_drawer_of_a_narrow_window_begins_with_a_row_as_high_as_the_top_bar() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, true, 700.);
    root.update(cx, |root, cx| root.open_drawer(cx));
    settle(&root, cx);
    let row = laid(cx, "traffic-lights-row");
    assert_eq!(row.origin, point(px(0.), px(0.)));
    assert_eq!(row.size.height, px(sidebar::TOP_BAR));
    assert_eq!(laid(cx, "sidebar-drag").top(), row.bottom());
    assert!(laid(cx, "sidebar-logo").top() >= row.bottom());
    assert_eq!(put(), Some(position(sidebar::TOP_BAR)), "where they were");
}

// With no sidebar, before the connection, the window is dragged by its top.
#[test]
fn on_macos_a_screen_with_no_sidebar_is_dragged_by_the_window_s_top() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, true, 1100.);
    assert!(
        cx.debug_bounds("window-drag-top").is_none(),
        "the sidebar's row drags it"
    );
    root.update(cx, |root, _| root.screen = Screen::Retry);
    redraw(&root, cx);
    let drag = laid(cx, "window-drag-top");
    assert_eq!(drag.origin, point(px(0.), px(0.)));
    assert_eq!(drag.size, size(px(1100.), px(ROW)));
    assert!(dragged(cx, point(px(400.), px(12.))));
    assert_eq!(put(), Some(position(ROW)));
}

/// What is laid out of `ids`, those not drawn too.
fn all_laid<const N: usize>(cx: &mut VisualTestContext, ids: [&'static str; N]) -> [Option<Bounds<Pixels>>; N] {
    ids.map(|id| cx.debug_bounds(id))
}

/// The rows and the places kept for the buttons.
const ADDED: [&str; 5] = [
    "traffic-lights-row",
    "traffic-lights-band",
    "sidebar-drag",
    "top-bar-drag",
    "window-drag-top",
];

// 8: in full screen macOS hides the buttons: no row is added and no room kept, and no place drags the window.
#[test]
fn on_macos_a_window_in_full_screen_is_laid_out_as_without_the_three_buttons() {
    const IDS: [&str; 9] = [
        "sidebar-logo",
        "sidebar-fixed",
        "tab-bar",
        "tabs-history",
        "tab-s1",
        "home-content",
        "top-bar",
        "sidebar-open",
        "notice-text",
    ];
    // Unfolded and folded, on a session and on the home; then narrow, and its drawer.
    for (width, folded, home, drawer) in [
        (1400., false, false, false),
        (1400., true, false, false),
        (1400., true, true, false),
        (700., false, false, false),
        (700., false, false, true),
    ] {
        let lay = |lights: bool| {
            let mut app = TestAppContext::single();
            let (root, cx) = window(&mut app, lights, width);
            if folded {
                fold(&root, cx);
            }
            if home {
                go(&root, cx, Route::Home);
            }
            if drawer {
                root.update(cx, |root, cx| root.open_drawer(cx));
                settle(&root, cx);
            }
            root.update(cx, |root, _| root.notice = Some("送れませんでした".into()));
            redraw(&root, cx);
            if lights {
                assert!(
                    all_laid(cx, ADDED).iter().any(Option::is_some),
                    "{width} {folded} {home}"
                );
                full_screen(&root, cx);
                assert_eq!(all_laid(cx, ADDED), [None; 5], "{width} {folded} {home} {drawer}");
                for x in [20., 100., 300., 600.] {
                    assert!(!dragged(cx, point(px(x), px(6.))), "{x} at {width}");
                }
            }
            all_laid(cx, IDS)
        };
        assert_eq!(lay(true), lay(false), "{width} {folded} {home} {drawer}");
    }

    // Back from it, the row is there again.
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, true, 1400.);
    full_screen(&root, cx);
    assert!(cx.debug_bounds("traffic-lights-row").is_none());
    full_screen(&root, cx);
    assert_eq!(laid(cx, "traffic-lights-row").size.height, px(ROW));

    // No sidebar: nothing drags the window either.
    root.update(cx, |root, _| root.screen = Screen::Retry);
    redraw(&root, cx);
    laid(cx, "window-drag-top");
    full_screen(&root, cx);
    assert!(cx.debug_bounds("window-drag-top").is_none());
}

// 9: pressed and moved, what is empty at the window's top moves the window; a tab or a button does not.
#[test]
fn on_macos_the_window_moves_by_the_rows_at_its_top_where_nothing_is_pressed() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, true, 1400.);
    for id in ["traffic-lights-row", "sidebar-drag"] {
        let at = laid(cx, id).center();
        assert!(dragged(cx, at), "{id}");
    }
    let (tabs, launch) = (laid(cx, "tabs"), laid(cx, "tabs-launch"));
    let empty = point((launch.right() + tabs.right()) / 2., tabs.center().y);
    assert!(dragged(cx, empty), "right of the tabs");
    for id in ["tab-s1", "tab-s2", "tabs-header"] {
        let at = laid(cx, id).center();
        assert!(!dragged(cx, at), "{id}");
    }
    // Those that a press let go would open or close something: the window does not move by what is under the pointer.
    for id in ["tabs-history", "tab-close-s2", "tabs-launch"] {
        let at = laid(cx, id).center();
        assert!(!told::at(cx, at), "{id}");
    }
    // Under the rows nothing moves it.
    assert!(!dragged(cx, point(px(700.), px(400.))));
    let under = laid(cx, "sidebar-drag").bottom() + px(30.);
    assert!(!told::at(cx, point(px(40.), under)));

    // A tab dragged is put in order, as before.
    let held = Some(MouseButton::Left);
    let (s1, s3) = (laid(cx, "tab-s1"), laid(cx, "tab-s3"));
    let to = point(launch.right() + px(60.), s1.center().y);
    let moves = told::moves();
    cx.simulate_mouse_down(s1.center(), MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(s1.center() + point(px(10.), px(0.)), held, Modifiers::none());
    cx.simulate_mouse_move(to, held, Modifiers::none());
    cx.simulate_mouse_move(to, held, Modifiers::none());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    settle(&root, cx);
    assert_eq!(laid(cx, "tab-s1").left(), s3.left(), "the last");
    assert_eq!(told::moves(), moves, "over what is empty too");

    // The top of a screen with no row of tabs, as on Windows. What the tabs pressed and put in order could not send, with
    // no gasho-hub, is told over the page: without it, the page is at the window's top.
    root.update(cx, |root, _| root.notice = None);
    go(&root, cx, Route::Home);
    assert_eq!(laid(cx, "home-content").top(), px(0.));
    let left = px(root.read_with(cx, |root, _| root.sidebar.shown_width()));
    assert!(dragged(cx, point(left + px(8.), px(8.))), "the home's top");
    let launch = laid(cx, "home-launch").center();
    assert!(!dragged(cx, launch));

    // Folded: the corner's row, and the row over the home.
    fold(&root, cx);
    for id in ["traffic-lights-row", "traffic-lights-band"] {
        let at = laid(cx, id).center();
        assert!(dragged(cx, at), "{id}, folded");
    }
}

#[test]
fn on_macos_a_narrow_window_moves_by_its_top_bar_where_nothing_is_pressed() {
    let mut app = TestAppContext::single();
    let (_root, cx) = window(&mut app, true, 700.);
    let (bar, header) = (laid(cx, "top-bar"), laid(cx, "top-bar-header"));
    assert!(dragged(cx, point(header.left() - px(20.), bar.center().y)));
    // Where the buttons are: macOS has the press on one of them, and this what is between them.
    assert!(dragged(cx, point(px(4.), bar.center().y)));
    for id in ["sidebar-open", "top-bar-header"] {
        let at = laid(cx, id).center();
        assert!(!dragged(cx, at), "{id}");
    }
    let tab = laid(cx, "tab-s1").center();
    assert!(!dragged(cx, tab), "the tabs' row is under the bar");
}

// 10: a double click there is the titlebar's, which macOS answers as it is set to.
#[test]
fn on_macos_a_double_click_where_the_window_moves_is_told_as_the_titlebar_s() {
    let mut app = TestAppContext::single();
    let (_root, cx) = window(&mut app, true, 1400.);
    for id in ["traffic-lights-row", "sidebar-drag"] {
        let at = laid(cx, id).center();
        assert!(double_clicked(cx, at), "{id}");
    }
    let (tabs, launch) = (laid(cx, "tabs"), laid(cx, "tabs-launch"));
    assert!(double_clicked(
        cx,
        point((launch.right() + tabs.right()) / 2., tabs.center().y)
    ));
    for id in ["tab-s2", "tabs-history", "tabs-header"] {
        let at = laid(cx, id).center();
        assert!(!double_clicked(cx, at), "{id}");
    }
    assert!(!double_clicked(cx, point(px(700.), px(400.))));

    let mut app = TestAppContext::single();
    let (_root, cx) = window(&mut app, true, 700.);
    let (bar, header) = (laid(cx, "top-bar"), laid(cx, "top-bar-header"));
    assert!(double_clicked(cx, point(header.left() - px(20.), bar.center().y)));
    assert!(!double_clicked(cx, header.center()));
}

// 11: elsewhere nothing is added, nothing moves the window, and the buttons of Windows are where they were.
#[test]
fn without_macos_no_row_is_added_and_nothing_moves_the_window() {
    for width in [1400., 700.] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, false, width);
        assert_eq!(all_laid(cx, ADDED), [None; 5], "{width}");
        for x in [20., 100., 300., 600.] {
            assert!(!dragged(cx, point(px(x), px(6.))), "{x} at {width}");
            assert!(!double_clicked(cx, point(px(x), px(6.))), "{x} at {width}");
            assert!(!told::at(cx, point(px(x), px(6.))), "{x} at {width}");
        }
        if width > sidebar::NARROW {
            fold(&root, cx);
            go(&root, cx, Route::Home);
            assert_eq!(all_laid(cx, ADDED), [None; 5], "folded");
            assert_eq!(laid(cx, "home-content").top(), px(0.));
        }
        assert_eq!(put(), None, "{width}");
    }
}

#[test]
fn as_on_windows_the_window_is_laid_out_and_dragged_as_before() {
    for width in [1400., 700.] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, false, width);
        window_controls::show_for_test(true);
        redraw(&root, cx);
        assert_eq!(
            all_laid(cx, ["traffic-lights-row", "traffic-lights-band"]),
            [None; 2],
            "{width}"
        );
        // Windows moves the window itself, by the places it is told.
        let drag = if width > sidebar::NARROW {
            assert_eq!(laid(cx, "sidebar-drag").origin, point(px(0.), px(0.)));
            laid(cx, "sidebar-drag").center()
        } else {
            let (bar, header) = (laid(cx, "top-bar-drag"), laid(cx, "top-bar-header"));
            assert_eq!(laid(cx, "sidebar-open").left(), px(12.));
            point(header.left() - px(20.), bar.center().y)
        };
        assert!(told::at(cx, drag), "{width}");
        assert!(!dragged(cx, drag), "{width}");
        assert!(!double_clicked(cx, drag), "{width}");
        assert_eq!(put(), None, "{width}");
        window_controls::show_for_test(false);
    }
}

#[test]
fn a_test_draws_no_row_for_the_three_buttons_until_it_asks_for_it() {
    assert!(!shown());
    show_for_test(true);
    assert!(shown());
    show_for_test(false);
    assert!(!shown());
}
