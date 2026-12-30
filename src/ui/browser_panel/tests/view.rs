// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The panel as a view of its own ([`Browser`]): what is drawn again as the page changes, whose the keys are, and what
//! stays of it as the connection or the registration ends.

use std::time::Duration;

use gasho_gpui::config::Device;
use gasho_gpui::hub::Me;
use gasho_gpui::session::Connected;
use gpui::ClipboardItem;

use super::super::super::anim::set_motion_reduced;
use super::super::super::parts::drawn;
use super::*;

/// The events of the connection to gasho-hub, and what they leave to draw.
fn event(root: &Entity<Root>, cx: &mut VisualTestContext, event: ws::Event) {
    root.update(cx, |root, cx| root.ws_event(event, cx));
    redraw(root, cx);
}

fn message(message: Value) -> ws::Event {
    ws::Event::Message(serde_json::from_value(message).expect("a message of gasho-hub's"))
}

fn snapshot() -> Value {
    json!({"type": "snapshot", "machines": [machine(json!({}))]})
}

/// The image of the page, if one is drawn.
fn image(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<gpui::ImageId> {
    browser(root, cx).read_with(cx, |browser, _| Some(browser.open()?.frame.as_ref()?.image.id))
}

/// `view` told that it opened, as `asked`.
fn opened(asked: &Value, view: &str) -> Value {
    json!({"type": "browser.opened", "requestId": asked["requestId"], "machine": "m1", "view": view})
}

/// What comes of the page draws the panel alone, wide and in the conversation's place: neither the window's state, nor
/// the conversation, nor the sidebar.
#[test]
fn what_comes_of_the_page_draws_the_panel_alone() {
    for width in [1400., 700.] {
        let mut app = TestAppContext::single();
        app.update(|cx| set_motion_reduced(cx, true));
        let (root, cx) = window(&mut app, json!({}));
        cx.simulate_resize(size(px(width), px(900.)));
        redraw(&root, cx);
        let hub = hub(&root, cx, &["browser.open", "browser.frame.ack"]);
        root.update(cx, |root, cx| root.toggle_browser(cx));
        redraw(&root, cx);
        let asked = hub();
        tell(&root, cx, opened(&asked, "v1"));
        tell(&root, cx, on_page());
        tell(&root, cx, frame(1, &asked));
        assert_eq!(hub()["seq"], 1);

        let page = browser(&root, cx).entity_id();
        let others = root.read_with(cx, |root, _| [root.conversation_shown(), root.sidebar_view.entity_id()]);
        let times = |cx: &mut VisualTestContext| {
            cx.run_until_parked();
            (
                [root.entity_id(), others[0], others[1]].map(drawn::times),
                drawn::times(page),
            )
        };
        let titled = state(
            json!([{"id": "t1", "url": "http://localhost:3000/list", "title": "別の題"}]),
            "t1",
        );
        let focus = json!({"type": "browser.focus", "view": "v1", "tab": "t1", "editable": true,
            "rect": {"x": 40, "y": 60, "width": 1, "height": 20}});
        for (what, told) in [
            ("a frame", frame(2, &asked)),
            ("the frame after", frame(3, &asked)),
            ("its title", titled),
            ("its cursor", focus),
        ] {
            let before = times(cx);
            root.update(cx, |root, cx| root.ws_event(message(told), cx));
            let after = times(cx);
            assert_eq!(after.0, before.0, "{what}, {width} wide");
            assert!(after.1 > before.1, "{what} is drawn, {width} wide");
        }
        assert_eq!((hub()["seq"].clone(), hub()["seq"].clone()), (json!(2), json!(3)));
    }
}

/// The app's keys, which are actions of the window's, are the page's while it has the keys: the window does nothing.
#[test]
fn no_action_of_the_window_s_takes_a_key_of_the_page_s() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(
        &root,
        cx,
        &["browser.open", "browser.input", "browser.history", "browser.close"],
    );
    let asked = open(&root, cx, &hub);
    tell(&root, cx, on_page());
    tell(&root, cx, frame(1, &asked));
    focus_page(&root, cx);
    let window_is = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        root.read_with(cx, |root, cx| {
            let Screen::Connected(live) = &root.screen else {
                unreachable!("the tests' window is connected")
            };
            (
                live.route.clone(),
                root.sidebar.collapsed,
                root.palette_open(cx),
                live.launcher_at(LaunchPlacement::Modal).is_some(),
                root.browser_shown(),
            )
        })
    };
    let before = window_is(&root, cx);
    for (keys, name) in [
        ("ctrl-b", "b"),
        ("ctrl-k", "k"),
        ("ctrl-s", "s"),
        ("ctrl-n", "n"),
        ("ctrl-,", ","),
        ("ctrl-1", "1"),
        ("ctrl-2", "2"),
        ("ctrl-tab", "Tab"),
        ("ctrl-shift-tab", "Tab"),
        ("tab", "Tab"),
        ("escape", "Escape"),
    ] {
        cx.simulate_keystrokes(keys);
        redraw(&root, cx);
        assert_eq!(pressed(&hub)["input"]["key"], name, "{keys}");
        assert_eq!(window_is(&root, cx), before, "{keys}");
    }

    // Alt and an arrow go through the page's history, not the app's.
    cx.simulate_keystrokes("alt-left");
    redraw(&root, cx);
    let told = loop {
        let told = hub();
        if told["input"]["action"] != "up" {
            break told;
        }
    };
    assert_eq!(
        (&told["type"], &told["action"]),
        (&json!("browser.history"), &json!("back"))
    );
    assert_eq!(window_is(&root, cx), before);

    // A paste goes as text, once: the next that comes is the next key.
    cx.write_to_clipboard(ClipboardItem::new_string("貼る文".into()));
    cx.simulate_keystrokes("ctrl-v");
    cx.simulate_keystrokes("a");
    let told: Vec<Value> = std::iter::repeat_with(&hub)
        .map(|told| told["input"].clone())
        .filter(|input| input["action"] != "up")
        .take(2)
        .collect();
    assert_eq!(told[0], json!({"type": "text", "text": "貼る文"}));
    assert_eq!((&told[1]["type"], &told[1]["key"]), (&json!("key"), &json!("a")));

    // Under the palette the page has none of them.
    root.update_in(cx, |root, window, cx| root.toggle_palette(window, cx));
    redraw(&root, cx);
    focus_page(&root, cx);
    assert!(!root.update_in(cx, |root, window, cx| root.page_focused(window, cx)));
    cx.simulate_keystrokes("b");
    root.update(cx, |root, cx| root.close_panel(cx));
    redraw(&root, cx);
    loop {
        let told = hub();
        if told["type"] == "browser.close" {
            break;
        }
        assert_eq!(told["input"]["action"], "up", "{told}");
    }
}

/// The connection lost and back: the browser is opened anew by itself, as wide as it was, with nothing of the view
/// before.
#[test]
fn the_browser_opens_again_once_the_connection_is_back() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.close"]);
    let asked = open(&root, cx, &hub);
    tell(&root, cx, on_page());
    tell(&root, cx, frame(1, &asked));
    click(&root, cx, "browser-full");
    let wide = bounds(cx, "browser-panel");
    let before = image(&root, cx).expect("the page is drawn");

    event(&root, cx, ws::Event::Reconnecting { error: "lost".into() });
    assert_eq!(said(&root, cx), i18n::text("browser-reconnecting"));
    assert_eq!(image(&root, cx), None);
    assert!(!cx.update(|window, _| window.has_image_frame_atlas_entry(before, 0)));

    event(&root, cx, ws::Event::Connected);
    event(&root, cx, message(snapshot()));
    let again = hub();
    assert_eq!(
        (&again["type"], &again["sessionId"]),
        (&json!("browser.open"), &json!("s1")),
        "the view went with the connection, and is not closed"
    );
    assert_ne!(again["requestId"], asked["requestId"]);
    tell(&root, cx, opened(&again, "v2"));
    // One of the view before.
    tell(&root, cx, frame(2, &asked));
    assert_eq!(image(&root, cx), None);
    assert_eq!(bounds(cx, "browser-panel"), wide);
}

/// Signed out, and registered again with a server that has a session of the same name: nothing of the page before is
/// there, nor comes back.
#[test]
fn nothing_of_the_page_stays_once_the_registration_ended() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let of_before = hub(&root, cx, &["browser.open"]);
    // Left open beside s1, it is to come back with it.
    open(&root, cx, &of_before);
    root.update(cx, |root, cx| root.open_session("m1", "s2", cx));
    redraw(&root, cx);
    let asked = open(&root, cx, &of_before);
    tell(&root, cx, on_page());
    tell(&root, cx, frame(1, &asked));
    click(&root, cx, "browser-full");
    click(&root, cx, "browser-address");
    cx.simulate_input("secret.example");
    redraw(&root, cx);
    let before = image(&root, cx).expect("the page is drawn");

    event(&root, cx, ws::Event::Unauthorized);
    assert!(root.read_with(cx, |root, _| matches!(root.screen, Screen::Pair)));
    let page = browser(&root, cx);
    page.read_with(cx, |browser, cx| {
        assert!(matches!(browser.view, View::Waiting));
        assert_eq!((&browser.of, &browser.area), (&None, &None));
        assert!(browser.left_open.is_empty() && !browser.full && !browser.editing);
        assert_eq!(browser.address.read(cx).text(), "");
    });
    assert!(!cx.update(|window, _| window.has_image_frame_atlas_entry(before, 0)));

    let connected = Connected {
        server: "http://127.0.0.1:9".into(),
        me: Me {
            id: "dev2".into(),
            name: "desk".into(),
        },
        device: Device {
            device_id: "dev2".into(),
            token: "tok".into(),
            name: "test".into(),
        },
    };
    root.update(cx, |root, cx| {
        root.register_for_test(connected, cx);
        root.restoring = false;
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("it is registered")
        };
        live.ws = None;
        live.machines.list = vec![serde_json::from_value(machine(json!({}))).unwrap()].into();
        live.machines.received = true;
    });
    for session in ["s1", "s2"] {
        root.update(cx, |root, cx| root.open_session("m1", session, cx));
        redraw(&root, cx);
        assert!(!root.read_with(cx, |root, _| root.browser_shown()), "{session}");
    }
    let hub = hub(&root, cx, &["browser.open"]);
    root.update(cx, |root, cx| root.toggle_browser(cx));
    redraw(&root, cx);
    assert_eq!(hub()["sessionId"], "s2");
    // What was on its way for the view before.
    tell(&root, cx, opened(&asked, "v1"));
    tell(&root, cx, frame(2, &asked));
    assert_eq!(image(&root, cx), None);
    assert_eq!(said(&root, cx), i18n::text("browser-starting"));
}

/// The header as an island has the button too, and is not over the page of a panel made as wide as it goes.
#[test]
fn the_header_as_an_island_opens_the_browser_and_is_not_over_its_page() {
    const ISLAND: &str = "dynamic-island";
    let rest = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        for _ in 0..4 {
            cx.executor().advance_clock(Duration::from_secs(1));
            redraw(root, cx);
        }
    };
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open"]);
    root.update(cx, |root, cx| root.set_island_header(true, cx));
    cx.simulate_resize(size(px(1800.), px(900.)));
    rest(&root, cx);
    let at = bounds(cx, ISLAND).center();
    cx.simulate_mouse_move(at, None, Modifiers::default());
    rest(&root, cx);
    let asked = open(&root, cx, &hub);
    tell(&root, cx, on_page());
    tell(&root, cx, frame(1, &asked));
    rest(&root, cx);
    assert!(cx.debug_bounds(ISLAND).is_some());
    click(&root, cx, "browser-full");
    rest(&root, cx);
    assert_eq!(cx.debug_bounds(ISLAND), None);
    click(&root, cx, "browser-beside");
    rest(&root, cx);
    assert!(cx.debug_bounds(ISLAND).is_some());
}
