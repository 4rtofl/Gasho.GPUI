// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// What is seen of an agent that operates the browser, and its tab taken over, as gasho-hub tells it and hears it. The
// numbers are those of 4rtofl/Gasho.GPUI#818's completion conditions.

use std::time::Duration;

use gpui::{Entity, EntityInputHandler, Modifiers, MouseButton, TestAppContext, VisualTestContext, point, px, size};
use serde_json::{Value, json};

use super::super::anim::set_motion_reduced;
use super::super::parts::drawn::times;
use super::super::tab_stops::session_tests::hub;
use super::super::touch::set_for_test;
use super::super::{Screen, ws};
use super::tests::{bounds, browser, click, frame, open, redraw, state, tell, window};
use super::*;

const PAGE: &str = "http://localhost:3000/list";

/// Two tabs, `shown` the one looked at; `agent`, what gasho-daemon says of the agent.
fn tabs(shown: &str, agent: Value) -> Value {
    let tab = |id: &str| json!({"id": id, "url": PAGE, "title": id, "canBack": true});
    let mut state = state(json!([tab("t1"), tab("t2")]), shown);
    if !agent.is_null() {
        state["agent"] = agent;
    }
    state
}

fn acting() -> Value {
    json!({"tab": "t1", "state": "acting"})
}

fn held() -> Value {
    json!({"tab": "t1", "state": "held"})
}

/// The agent presses 「借りる」 at `x`, `y` of the page of t1, in `in_ms`.
fn presses((x, y): (f32, f32), in_ms: u32) -> Value {
    json!({"type": "browser.cursor", "view": "v1", "tab": "t1", "action": "click", "inMs": in_ms, "x": x, "y": y,
        "name": "借りる"})
}

/// The page of t1 open with an agent at work in it, drawn once; the size it has then.
fn at_work(root: &Entity<Root>, cx: &mut VisualTestContext, hub: &impl Fn() -> Value) -> Value {
    open(root, cx, hub);
    tell(root, cx, tabs("t1", acting()));
    let fits = fits(root, cx);
    tell(root, cx, frame(1, &fits));
    fits
}

/// The size a page has in the room there is for it now: the line over it takes some.
fn fits(root: &Entity<Root>, cx: &mut VisualTestContext) -> Value {
    let size = browser(root, cx).read_with(cx, |browser, _| browser.size().unwrap());
    json!({"width": size.width, "height": size.height})
}

fn wait(root: &Entity<Root>, cx: &mut VisualTestContext, ms: u64) {
    cx.executor().advance_clock(Duration::from_millis(ms));
    redraw(root, cx);
}

fn drawn(cx: &mut VisualTestContext, name: &'static str) -> bool {
    cx.debug_bounds(name).is_some()
}

/// Whether the cursor points at `x`, `y` of the page's place in the window.
fn points_at(cx: &mut VisualTestContext, (x, y): (f32, f32)) -> bool {
    let off = bounds(cx, "browser-cursor").origin - bounds(cx, "browser-body").origin;
    (f32::from(off.x) - x).abs() < 1. && (f32::from(off.y) - y).abs() < 1.
}

// 1: over the element pressed, however wide the panel is, however fine the screen, and with the page drawn smaller.
#[test]
fn the_cursor_is_over_the_element_the_agent_presses() {
    for (width, scale) in [(1400., 1.), (1400., 2.), (1100., 1.5)] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({}));
        cx.simulate_scale_factor_change(scale);
        cx.simulate_resize(size(px(width), px(900.)));
        redraw(&root, cx);
        let hub = hub(&root, cx, &["browser.open"]);
        let asked = at_work(&root, cx, &hub);
        assert!(!drawn(cx, "browser-cursor"), "it is nowhere yet");
        tell(&root, cx, presses((40., 60.), 0));
        assert!(points_at(cx, (40., 60.)));
        tell(&root, cx, presses((240., 160.), 400));
        assert!(!points_at(cx, (240., 160.)), "it goes there");
        wait(&root, cx, 400);
        assert!(points_at(cx, (240., 160.)));
        bounds(cx, "browser-cursor-says");

        // The same place of a page twice as large in the same room.
        let mut large = frame(2, &asked);
        for side in ["cssWidth", "cssHeight"] {
            large[side] = (asked[&side[3..].to_lowercase()].as_f64().unwrap() * 2.).into();
        }
        tell(&root, cx, large);
        assert!(points_at(cx, (120., 80.)));
        // Over the whole conversation, the panel being wider.
        tell(&root, cx, frame(3, &asked));
        click(&root, cx, "browser-full");
        let (place, off) = browser(&root, cx).read_with(cx, |browser, _| {
            let area = browser.area.unwrap().0;
            let at = browser.space().unwrap().to_window((240., 160.));
            (at, (f32::from(area.left()), f32::from(area.top())))
        });
        assert!(points_at(cx, (place.0 - off.0, place.1 - off.1)));
    }
}

// 1: what is waited for once it is there asks for no frames.
#[test]
fn the_cursor_at_rest_draws_nothing_again() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open"]);
    at_work(&root, cx, &hub);
    // What moves as the panel opens is done.
    for _ in 0..5 {
        wait(&root, cx, 1000);
    }
    // How many ask for the next frame, once drawn: the band's turning mark goes on asking.
    let asking = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| window.simulate_next_frame(cx));
        redraw(&root, cx);
        cx.update(|window, cx| window.simulate_next_frame(cx))
    };
    let of_the_band = asking(cx);
    tell(&root, cx, presses((40., 60.), 0));
    tell(&root, cx, presses((240., 160.), 400));
    assert!(asking(cx) > of_the_band, "it moves");
    for ms in [400, 700, 400, 300, 400, 400, 1000] {
        wait(&root, cx, ms);
    }
    assert_eq!(asking(cx), of_the_band);
}

// What the agent does draws the panel alone, and as its cursor goes on its way too: neither the window's state, nor the
// conversation, nor the tabs, nor the sidebar. Whose the tab is, as it is taken over and given back, does no more.
#[test]
fn what_the_agent_does_draws_the_panel_alone() {
    for width in [1400., 700.] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({}));
        cx.simulate_resize(size(px(width), px(900.)));
        redraw(&root, cx);
        let sent = hub(&root, cx, &["browser.open"]);
        root.update(cx, |root, cx| root.toggle_browser(cx));
        redraw(&root, cx);
        let asked = sent();
        tell(
            &root,
            cx,
            json!({"type": "browser.opened", "requestId": asked["requestId"], "machine": "m1", "view": "v1"}),
        );
        tell(&root, cx, tabs("t1", acting()));
        let page = fits(&root, cx);
        tell(&root, cx, frame(1, &page));
        tell(&root, cx, presses((40., 60.), 0));
        // What moves as the panel opens, and the cursor's words, are done.
        for _ in 0..5 {
            wait(&root, cx, 1000);
        }
        // So are the frames asked for meanwhile: gpui keeps those of every view until the next one, which would draw them
        // here.
        for _ in 0..3 {
            cx.update(|window, cx| window.simulate_next_frame(cx));
            cx.run_until_parked();
        }

        let panel = browser(&root, cx).entity_id();
        let others = root.read_with(cx, |root, _| {
            [
                root.conversation_shown(),
                root.tabs_view.entity_id(),
                root.sidebar_view.entity_id(),
            ]
        });
        let count = |cx: &mut VisualTestContext| {
            cx.run_until_parked();
            ((times(root.entity_id()), others.map(times)), times(panel))
        };
        let message = |told: Value| ws::Event::Message(serde_json::from_value(told).expect("a message of gasho-hub's"));

        let before = count(cx);
        root.update(cx, |root, cx| root.ws_event(message(presses((240., 160.), 400)), cx));
        let mut last = count(cx);
        assert_eq!(last.0, before.0, "it sets off, {width} wide");
        assert!(last.1 > before.1, "it sets off, {width} wide");
        // On its way, frame after frame; there, as it presses; and as its words go and it comes to rest.
        for (frame, ms) in [100, 100, 100, 150, 700, 400, 400, 400].into_iter().enumerate() {
            cx.executor().advance_clock(Duration::from_millis(ms));
            cx.update(|window, cx| window.simulate_next_frame(cx));
            let now = count(cx);
            assert_eq!(now.0, before.0, "frame {frame}, {width} wide");
            last = now;
        }
        assert!(last.1 > before.1 + 4, "it is drawn on its way, {width} wide");
        for told in [held(), acting()] {
            root.update(cx, |root, cx| root.ws_event(message(tabs("t1", told)), cx));
            let now = count(cx);
            assert_eq!(now.0, before.0, "{width} wide");
            assert!(now.1 > last.1);
            last = now;
        }
    }
}

// 2: once the agent is done, or its tab taken over, neither the cursor nor the marks are there.
#[test]
fn the_cursor_and_the_marks_go_as_the_agent_ends_or_is_taken_over() {
    let marks = ["browser-cursor", "browser-edge", "browser-tab-agent-t1"];
    for (after, band) in [(Value::Null, false), (held(), true)] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({}));
        let hub = hub(&root, cx, &["browser.open"]);
        at_work(&root, cx, &hub);
        tell(&root, cx, presses((40., 60.), 0));
        for name in marks {
            assert!(drawn(cx, name), "{name}");
        }
        assert!(drawn(cx, "browser-agent"));
        tell(&root, cx, tabs("t1", after.clone()));
        for name in marks {
            assert!(!drawn(cx, name), "{name}, {after}");
        }
        assert_eq!(drawn(cx, "browser-agent"), band);
        // At work again, it is where it is told next, and not where it was.
        tell(&root, cx, tabs("t1", acting()));
        assert!(drawn(cx, "browser-edge") && !drawn(cx, "browser-cursor"));
    }
}

// 3
#[test]
fn from_another_tab_only_the_tab_operated_has_a_mark() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.tab.select", "browser.tab.close"]);
    let asked = at_work(&root, cx, &hub);
    tell(&root, cx, presses((40., 60.), 0));
    click(&root, cx, "browser-tab-t2");
    assert_eq!(hub()["tab"], "t2", "the other tab is the person's");
    tell(&root, cx, tabs("t2", acting()));
    let mut other = frame(2, &asked);
    other["tab"] = "t2".into();
    tell(&root, cx, other);
    // It goes on meanwhile.
    tell(&root, cx, presses((240., 160.), 0));
    for name in [
        "browser-cursor",
        "browser-edge",
        "browser-agent",
        "browser-tab-agent-t2",
    ] {
        assert!(!drawn(cx, name), "{name}");
    }
    assert!(drawn(cx, "browser-tab-agent-t1"));
    // Its tab is not closed under it; the other is.
    click(&root, cx, "browser-tab-close-t1");
    click(&root, cx, "browser-tab-close-t2");
    assert_eq!(hub()["tab"], "t2");
    // Back, the cursor is where it went.
    tell(&root, cx, tabs("t1", acting()));
    tell(&root, cx, frame(3, &asked));
    assert!(points_at(cx, (240., 160.)));
}

// 4: nothing the person does goes to the page until it is taken over, and nothing after it is given back.
#[test]
fn the_page_is_the_person_s_only_between_taking_over_and_giving_back() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(
        &root,
        cx,
        &[
            "browser.open",
            "browser.input",
            "browser.control",
            "browser.history",
            "browser.navigate",
        ],
    );
    let asked = open(&root, cx, &hub);
    tell(&root, cx, tabs("t1", Value::Null));
    tell(&root, cx, frame(1, &asked));
    let at = bounds(cx, "browser-body").origin + point(px(120.), px(80.));
    // The agent begins with a button and a key down, and a word being composed.
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    assert_eq!(hub()["input"]["action"], "down");
    let page = browser(&root, cx);
    page.update_in(cx, |page, window, cx| {
        page.replace_and_mark_text_in_range(None, "に", None, window, cx);
    });
    assert_eq!(hub()["input"]["type"], "compose");
    tell(&root, cx, tabs("t1", acting()));
    page.update_in(cx, |page, window, cx| {
        assert_eq!(
            page.marked_text_range(window, cx),
            None,
            "what was composed is let go of"
        );
        assert!(!page.accepts_text_input(window, cx));
        page.replace_and_mark_text_in_range(None, "ほ", None, window, cx);
        page.replace_text_in_range(None, "ほ", window, cx);
    });
    let does = |cx: &mut VisualTestContext| {
        cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
        cx.simulate_mouse_move(at + point(px(9.), px(9.)), None, Modifiers::default());
        cx.simulate_click(at, Modifiers::default());
        cx.simulate_keystrokes("a");
        redraw(&root, cx);
    };
    does(cx);
    for name in ["browser-back", "browser-reload", "browser-address"] {
        click(&root, cx, name);
    }
    assert!(!page.read_with(cx, |browser, _| browser.editing));

    // Its first word is that the person takes over, and it shows at once.
    click(&root, cx, "browser-take");
    assert_eq!(hub(), json!({"type": "browser.control", "view": "v1", "to": "user"}));
    assert!(!drawn(cx, "browser-edge") && drawn(cx, "browser-give"));
    tell(&root, cx, tabs("t1", held()));
    let fits = fits(&root, cx);
    tell(&root, cx, frame(2, &fits));
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    let pressed = loop {
        let told = hub();
        if told["input"]["action"] == "down" {
            break told;
        }
    };
    assert!((pressed["input"]["x"].as_f64().unwrap() - 120.).abs() < 0.6);

    click(&root, cx, "browser-give");
    let given = loop {
        let told = hub();
        if told["type"] == "browser.control" {
            break told;
        }
        assert_eq!(told["input"]["type"], "mouse", "{told}");
    };
    assert_eq!(given["to"], "agent");
    assert!(drawn(cx, "browser-edge") && drawn(cx, "browser-take"));
    does(cx);
    // gasho-daemon has the last word on who has it.
    tell(&root, cx, tabs("t1", held()));
    click(&root, cx, "browser-give");
    assert_eq!(hub()["type"], "browser.control", "nothing went to the page before it");
}

/// The connection is lost and back, and the view opened again finds the tab taken over; what is sent from then.
fn again(root: &Entity<Root>, cx: &mut VisualTestContext) -> impl Fn() -> Value + use<> {
    let sent = hub(root, cx, &["browser.open", "browser.control"]);
    root.update(cx, |root, cx| {
        root.browser_disconnected(cx);
        root.reload_browser(cx);
    });
    redraw(root, cx);
    let asked = sent();
    assert_eq!(asked["type"], "browser.open");
    let opened = json!({"type": "browser.opened", "requestId": asked["requestId"], "machine": "m1", "view": "v2"});
    tell(root, cx, opened);
    let mut state = tabs("t1", held());
    state["view"] = "v2".into();
    tell(root, cx, state);
    sent
}

// 4: refused, the tab is whose gasho-daemon last told, even when it told so after the button was pressed; and one that
// was not taken over is not asked for as the connection is back.
#[test]
fn the_tab_is_as_last_told_when_taking_it_over_or_giving_it_back_is_refused() {
    let refused = || {
        json!({"type": "browser.refused", "machine": "m1", "view": "v1", "message": "browser.control",
            "error": "代われませんでした"})
    };
    // What is told between the press and the refusal, and whose the tab is then.
    for (told, button) in [
        (None, "browser-take"),
        (Some(acting()), "browser-take"),
        (Some(held()), "browser-give"),
    ] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({}));
        let sent = hub(&root, cx, &["browser.open", "browser.control"]);
        at_work(&root, cx, &sent);
        click(&root, cx, "browser-take");
        assert_eq!(sent()["to"], "user");
        if let Some(agent) = told {
            tell(&root, cx, tabs("t1", agent));
        }
        tell(&root, cx, refused());
        assert!(drawn(cx, button));
        assert_eq!(drawn(cx, "browser-edge"), button == "browser-take");
        let sent = again(&root, cx);
        click(&root, cx, "browser-give");
        assert_eq!(sent()["to"], "agent", "nothing was asked before");
    }
    for (told, button) in [
        (None, "browser-give"),
        (Some(held()), "browser-give"),
        (Some(acting()), "browser-take"),
    ] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({}));
        let sent = hub(&root, cx, &["browser.open", "browser.control"]);
        at_work(&root, cx, &sent);
        click(&root, cx, "browser-take");
        assert_eq!(sent()["to"], "user");
        tell(&root, cx, tabs("t1", held()));
        click(&root, cx, "browser-give");
        assert_eq!(sent()["to"], "agent");
        if let Some(agent) = told {
            tell(&root, cx, tabs("t1", agent));
        }
        tell(&root, cx, refused());
        assert!(drawn(cx, button));
        let sent = again(&root, cx);
        if button == "browser-give" {
            assert_eq!(sent()["to"], "user", "it is still the person's");
        }
        click(&root, cx, "browser-give");
        assert_eq!(sent()["to"], "agent");
    }
}

// 4: a view that opens again within the time says that the person still has the tab.
#[test]
fn the_tab_taken_over_stays_so_as_the_connection_is_back() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let sent = hub(&root, cx, &["browser.open", "browser.control"]);
    at_work(&root, cx, &sent);
    click(&root, cx, "browser-take");
    assert_eq!(sent()["to"], "user");
    tell(&root, cx, tabs("t1", held()));

    let sent = again(&root, cx);
    assert_eq!(sent(), json!({"type": "browser.control", "view": "v2", "to": "user"}));
    // Given back, it is the agent's at the next: the first word of this view is the button's.
    click(&root, cx, "browser-give");
    assert_eq!(sent()["to"], "agent");
    let sent = again(&root, cx);
    click(&root, cx, "browser-give");
    assert_eq!(sent()["to"], "agent");
}

// 4: of who was signed in, no tab taken over is remembered.
#[test]
fn no_tab_stays_taken_over_once_the_registration_ended() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let sent = hub(&root, cx, &["browser.open", "browser.control"]);
    at_work(&root, cx, &sent);
    click(&root, cx, "browser-take");
    assert_eq!(sent()["to"], "user");
    let taken = |cx: &mut VisualTestContext| browser(&root, cx).read_with(cx, |browser, _| browser.taken.len());
    assert_eq!(taken(cx), 1);
    root.update(cx, |root, cx| root.ws_event(ws::Event::Unauthorized, cx));
    redraw(&root, cx);
    assert_eq!(taken(cx), 0);
}

// What the person may do while the agent has the tab: comments are put on its elements, and the text is copied.
#[test]
fn comments_are_written_while_the_agent_is_at_work() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.input", "browser.element.get"]);
    at_work(&root, cx, &hub);
    click(&root, cx, "browser-comment");
    let at = bounds(cx, "browser-body").origin + point(px(120.), px(80.));
    cx.simulate_click(at, Modifiers::default());
    assert_eq!(hub()["type"], "browser.element.get");
    assert!(drawn(cx, "browser-agent"));
}

// The panel closed, an agent at work puts its mark on the button that opens it, and opens nothing.
#[test]
fn an_agent_at_work_with_the_panel_closed_marks_the_button_that_opens_it() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    assert!(!drawn(cx, "header-browser-agent"));
    let machine = |browser: Value| {
        json!({"type": "machine", "machine": {
            "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.99.0", "canBrowser": true,
            "sessions": [{"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "busy", "startedAt": 1,
                "browser": browser}]
        }})
    };
    tell(&root, cx, machine(json!({"tabs": 1, "agent": "acting"})));
    assert!(drawn(cx, "header-browser-agent"));
    assert!(!root.read_with(cx, |root, _| root.browser_shown()));
    tell(&root, cx, machine(json!({"tabs": 1})));
    assert!(!drawn(cx, "header-browser-agent"));
    tell(&root, cx, machine(json!({"tabs": 1, "agent": "acting"})));
    let hub = hub(&root, cx, &["browser.open"]);
    open(&root, cx, &hub);
    assert!(!drawn(cx, "header-browser-agent"), "it is seen in the panel");
}

// The same with the session's header hidden, as a narrow window has it: the button is by the one that shows the header.
#[test]
fn with_the_header_hidden_the_button_is_there_only_while_the_agent_is_at_work() {
    for (width, close) in [(1400., "browser-close"), (390., "browser-back-to-session")] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({}));
        cx.simulate_resize(size(px(width), px(900.)));
        redraw(&root, cx);
        if width > 1000. {
            root.update(cx, |root, cx| root.toggle_header(cx));
            redraw(&root, cx);
        }
        assert!(!drawn(cx, "header-browser"));
        let machine = |browser: Value| {
            json!({"type": "machine", "machine": {
                "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.99.0", "canBrowser": true,
                "sessions": [{"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "busy", "startedAt": 1,
                    "browser": browser}]
            }})
        };
        tell(&root, cx, machine(json!({"tabs": 1, "agent": "acting"})));
        assert!(drawn(cx, "header-browser-agent"));
        click(&root, cx, "header-browser");
        assert!(root.read_with(cx, |root, _| root.browser_shown()));
        click(&root, cx, close);
        assert!(drawn(cx, "header-browser-agent"));
        tell(&root, cx, machine(json!({"tabs": 1, "agent": "held"})));
        assert!(!drawn(cx, "header-browser"));
    }
}

// The browser is not for an iPhone (4rtofl/Gasho.Epic#1554): the agent at work in it has no mark there, with the header
// shown or hidden, for there is nothing for the mark to open.
#[test]
fn a_device_used_by_touch_has_no_mark_of_the_agent_at_work() {
    for touch in [true, false] {
        set_for_test(touch);
        for (width, height) in [(1400., 900.), (402., 874.)] {
            let mut app = TestAppContext::single();
            let working = json!({"sessions": [
                {"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "busy", "startedAt": 1,
                    "browser": {"tabs": 1, "agent": "acting"}}
            ]});
            let (root, cx) = window(&mut app, working);
            cx.simulate_resize(size(px(width), px(height)));
            for shown in [true, false] {
                root.update(cx, |root, _| {
                    root.header.roomy = shown;
                    root.header.small = shown;
                });
                redraw(&root, cx);
                assert_eq!(drawn(cx, "session-header"), shown, "{width}");
                assert_eq!(drawn(cx, "header-browser"), !touch, "{width} {shown}");
                assert_eq!(drawn(cx, "header-browser-agent"), !touch, "{width} {shown}");
            }
        }
    }
}

// 8
#[test]
fn with_less_motion_the_cursor_is_at_the_next_place_at_once() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    cx.update(|_, cx| set_motion_reduced(cx, true));
    let hub = hub(&root, cx, &["browser.open"]);
    at_work(&root, cx, &hub);
    tell(&root, cx, presses((40., 60.), 0));
    tell(&root, cx, presses((240., 160.), 1000));
    assert!(points_at(cx, (240., 160.)));
}

/// The machine m1, whose session s1 waits for the answers to `requests`.
fn waiting(requests: Value) -> Value {
    json!({"sessions": [
        {"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "waiting", "startedAt": 1,
            "permissionRequests": requests}
    ]})
}

fn asks() -> Value {
    json!([{"id": "p1", "toolName": "Gasho のブラウザーの道具", "input": "",
        "summary": "https://docs.example.com をブラウザーで開いて操作する",
        "always": "このセッションのあいだ、https://docs.example.com をブラウザーで開いて操作する",
        "browser": {"site": "https://docs.example.com"}}])
}

// 5: allowed this once, allowed for the session, or refused, with words for the agent or without.
#[test]
fn the_card_of_a_site_sends_the_answer_given() {
    for (press, decision) in [
        ("site-allow-0", "allow"),
        ("site-always-0", "always"),
        ("site-deny-0", "deny"),
    ] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, waiting(asks()));
        let hub = hub(&root, cx, &["permission.answer"]);
        root.update(cx, |root, cx| root.sync_forms(cx));
        redraw(&root, cx);
        assert!(drawn(cx, "site-card") && !drawn(cx, "permission-card"));
        click(&root, cx, press);
        if decision == "deny" {
            cx.simulate_input("社内のページを見て");
            click(&root, cx, "site-refuse-0");
        }
        let told = hub();
        assert_eq!(
            (&told["permissionId"], &told["decision"]),
            (&json!("p1"), &json!(decision))
        );
        let words = (decision == "deny").then_some("社内のページを見て");
        assert_eq!(told["message"].as_str(), words);
    }
}

// The card is of the conversation, not of the browser: it is answered on an iPhone too, where there is no browser.
#[test]
fn the_card_of_a_site_is_answered_on_a_device_used_by_touch() {
    set_for_test(true);
    for (press, decision) in [
        ("site-allow-0", "allow"),
        ("site-always-0", "always"),
        ("site-deny-0", "deny"),
    ] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, waiting(asks()));
        cx.simulate_resize(size(px(402.), px(874.)));
        let hub = hub(&root, cx, &["permission.answer"]);
        root.update(cx, |root, cx| root.sync_forms(cx));
        redraw(&root, cx);
        let card = bounds(cx, "site-card");
        for name in ["site-ask", "site-allow-0", "site-always-0", "site-deny-0"] {
            let within = bounds(cx, name);
            assert!(
                card.contains(&within.origin) && card.contains(&within.bottom_right()),
                "{name}"
            );
        }
        click(&root, cx, press);
        if decision == "deny" {
            click(&root, cx, "site-refuse-0");
        }
        let told = hub();
        assert_eq!(
            (&told["permissionId"], &told["decision"]),
            (&json!("p1"), &json!(decision))
        );
        assert!(!root.read_with(cx, |root, _| root.browser_shown()));
    }
}

// 5: however long the site's name is, its end is seen, and the buttons with it.
#[test]
fn a_site_with_a_long_name_keeps_to_the_card() {
    let mut app = TestAppContext::single();
    let mut requests = asks();
    let long = format!("https://{}.example.com", ["accounts-bank-com"; 9].join("."));
    requests[0]["browser"]["site"] = long.into();
    let (root, cx) = window(&mut app, waiting(requests));
    root.update(cx, |root, cx| root.sync_forms(cx));
    redraw(&root, cx);
    let (card, asks) = (bounds(cx, "site-card"), bounds(cx, "site-ask"));
    assert!(
        asks.right() <= card.right() && asks.size.height < px(30.),
        "{asks:?} in {card:?}"
    );
}

// 6
#[test]
fn the_card_goes_as_another_device_answers() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, waiting(asks()));
    root.update(cx, |root, cx| root.sync_forms(cx));
    redraw(&root, cx);
    assert!(drawn(cx, "site-card"));
    let mut machine = json!({"id": "m1", "name": "box", "connected": true, "daemonVersion": "1.99.0"});
    machine["sessions"] = waiting(json!([]))["sessions"].clone();
    tell(&root, cx, json!({"type": "machine", "machine": machine}));
    assert!(!drawn(cx, "site-card"));
}

// The card over the message box is to be answered first: no comment is sent past it.
#[test]
fn comments_wait_while_a_site_is_asked_about() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, waiting(asks()));
    root.update(cx, |root, _| {
        root.detail_mut().unwrap().transcript_mut().turns = Some(Vec::new());
        assert!(root.comments_sendable("一つ目").is_err());
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list[0].sessions[0].permission_requests.clear();
        assert!(root.comments_sendable("一つ目").is_ok());
    });
}
