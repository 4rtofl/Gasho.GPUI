// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// The panel in a window, as gasho-hub hears it and tells it. The numbers are those of 4rtofl/Gasho.GPUI#816's
// completion conditions.

use gpui::{
    Bounds, Entity, EntityInputHandler, Hsla, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Pixels, PlatformInput, Point, TestAppContext, VisualTestContext, WindowVisibility, point, px, size,
};
use serde_json::{Value, json};

use super::super::dialogs::Dialog;
use super::super::parts::{painted_boxes, window_for_test};
use super::super::tab_stops::session_tests::hub;
use super::super::test_hub::temp_dir;
use super::super::tests::root_for_test;
use super::super::theme::{self, NEUTRAL_100, SURFACE_HOVER, builtin::BuiltinTheme};
use super::super::touch::set_for_test;
use super::super::{INPUT, LaunchPlacement, Link, Screen, SidePanel, sidebar, traffic_lights, window_controls, ws};
use super::look::{self, Body};
use super::*;

mod view;

/// A pixel, as a PNG.
const PIXEL: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";

/// The working server box, which `more` says more of, with the sessions s1 and s2.
fn machine(more: Value) -> Value {
    let mut m1 = json!({
        "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.99.0", "canBrowser": true,
        "sessions": [
            {"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle", "startedAt": 1},
            {"sessionId": "s2", "cwd": "/repo", "managed": true, "status": "idle", "startedAt": 2}
        ]
    });
    (m1.as_object_mut().unwrap()).extend(more.as_object().unwrap().clone());
    m1
}

/// A window on the session s1 of [`machine`], with s2 beside it.
fn window(app: &mut TestAppContext, more: Value) -> (Entity<Root>, &mut VisualTestContext) {
    let m1 = machine(more);
    let (root, cx) = window_for_test(app, move |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = vec![serde_json::from_value(m1).unwrap()].into();
        live.machines.received = true;
        root
    });
    cx.update(|window, _| window.activate_window());
    cx.simulate_resize(size(px(1400.), px(900.)));
    redraw(&root, cx);
    (root, cx)
}

fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..3 {
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }
}

fn browser(root: &Entity<Root>, cx: &mut VisualTestContext) -> Entity<Browser> {
    root.read_with(cx, |root, cx| root.browser(cx))
}

/// The page takes the keys.
fn focus_page(root: &Entity<Root>, cx: &mut VisualTestContext) {
    let focus = browser(root, cx).read_with(cx, |browser, _| browser.focus.clone());
    cx.update(|window, cx| window.focus(&focus, cx));
    redraw(root, cx);
}

fn tell(root: &Entity<Root>, cx: &mut VisualTestContext, message: Value) {
    let event = ws::Event::Message(serde_json::from_value(message).unwrap());
    root.update(cx, |root, cx| root.ws_event(event, cx));
    redraw(root, cx);
}

fn bounds(cx: &mut VisualTestContext, name: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(name).unwrap_or_else(|| panic!("{name} is drawn"))
}

fn click(root: &Entity<Root>, cx: &mut VisualTestContext, name: &'static str) {
    let at = bounds(cx, name).center();
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_click(at, Modifiers::default());
    redraw(root, cx);
}

/// The panel opened, and the view v1 on the browser with it; what was asked to open it.
fn open(root: &Entity<Root>, cx: &mut VisualTestContext, hub: &impl Fn() -> Value) -> Value {
    click(root, cx, "header-browser");
    let asked = hub();
    assert_eq!(asked["type"], "browser.open", "{asked}");
    let opened = json!({"type": "browser.opened", "requestId": asked["requestId"], "machine": "m1", "view": "v1"});
    tell(root, cx, opened);
    asked
}

fn state(tabs: Value, tab: &str) -> Value {
    json!({"type": "browser.state", "view": "v1", "status": "ready", "tabs": tabs, "tab": tab})
}

/// The tab t1 on a page.
fn on_page() -> Value {
    state(
        json!([{"id": "t1", "url": "http://localhost:3000/list?key=secret#top", "title": "一覧"}]),
        "t1",
    )
}

/// The page of t1 as large as `asked` has it.
fn frame(seq: u64, asked: &Value) -> Value {
    json!({"type": "browser.frame", "view": "v1", "tab": "t1", "seq": seq, "mime": "image/png", "width": 1, "height": 1,
        "cssWidth": asked["width"], "cssHeight": asked["height"], "data": PIXEL})
}

/// Why the data could not be cleared, as the dialog says it.
fn data_error(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<SharedString> {
    root.read_with(cx, |root, cx| match &root.overlay.read(cx).dialog {
        Some(Dialog::BrowserData(d)) => d.error.clone(),
        _ => panic!("the dialog is open"),
    })
}

/// What the panel says in the page's place.
fn said(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
    root.read_with(cx, |root, cx| {
        match look::body(root.browser(cx).read(cx), &Around::of(root)) {
            Body::Page => "page".into(),
            Body::NewTab => "new tab".into(),
            Body::Said(text) => text.to_string(),
            Body::Trouble(trouble) => trouble.title.to_string(),
        }
    })
}

fn near(told: &Value, x: f32, y: f32) {
    let of = |name: &str| told["input"][name].as_f64().unwrap() as f32;
    assert!(
        (of("x") - x).abs() < 0.6 && (of("y") - y).abs() < 0.6,
        "{told} is not at {x}, {y}"
    );
}

/// The next of `hub`'s that is a button going down.
fn pressed(hub: &impl Fn() -> Value) -> Value {
    loop {
        let told = hub();
        if told["input"]["action"] == "down" {
            return told;
        }
    }
}

// 1, 4: the address typed goes to no page; Enter opens it, and the tab's name follows.
#[test]
fn an_address_typed_opens_the_page_and_no_key_of_it_goes_to_the_page() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.input", "browser.navigate"]);
    open(&root, cx, &hub);
    tell(&root, cx, on_page());
    click(&root, cx, "browser-address");
    assert!(browser(&root, cx).read_with(cx, |browser, _| browser.editing));
    cx.simulate_input("5173");
    cx.simulate_keystrokes("enter");
    redraw(&root, cx);
    let told = hub();
    assert_eq!(
        (&told["type"], &told["tab"], &told["url"]),
        (
            &json!("browser.navigate"),
            &json!("t1"),
            &json!("http://localhost:5173/")
        ),
        "nothing typed went to the page"
    );
    tell(
        &root,
        cx,
        state(
            json!([{"id": "t1", "url": "http://localhost:5173/", "title": "備品"}]),
            "t1",
        ),
    );
    browser(&root, cx).read_with(cx, |browser, _| {
        let tab = browser.open().unwrap().tab().unwrap();
        assert_eq!(
            (tab.url.as_str(), tab.title.as_str()),
            ("http://localhost:5173/", "備品")
        );
        assert!(!browser.editing);
    });
    assert_eq!(said(&root, cx), "page");
}

// 4: with the keys in the page, the app's shortcuts are the page's; with them out of it, the app's.
#[test]
fn the_keys_pressed_in_the_page_are_the_page_s_alone() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.input"]);
    let asked = open(&root, cx, &hub);
    tell(&root, cx, on_page());
    tell(&root, cx, frame(1, &asked));
    click(&root, cx, "browser-body");
    pressed(&hub);
    let launches = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        root.read_with(
            cx,
            |root, cx| matches!(&root.screen, Screen::Connected(live) if live.launcher_at(LaunchPlacement::Modal, cx)),
        )
    };
    cx.simulate_keystrokes("ctrl-n");
    let told = pressed(&hub);
    assert_eq!(
        (&told["input"]["type"], &told["input"]["key"]),
        (&json!("key"), &json!("n"))
    );
    assert_eq!(told["input"]["modifiers"], json!(["ctrl"]));
    assert!(!launches(&root, cx));
    // Esc is the page's too: the panel stays.
    cx.simulate_keystrokes("escape");
    assert_eq!(pressed(&hub)["input"]["key"], "Escape");
    assert!(root.read_with(cx, |root, _| root.browser_shown()));

    cx.update(|window, cx| {
        let message = root.read(cx).focus(INPUT, cx);
        window.focus(&message, cx);
    });
    redraw(&root, cx);
    cx.simulate_keystrokes("ctrl-n");
    assert!(launches(&root, cx));
}

// 2: whatever the panel's width and the screen's scale.
#[test]
fn a_press_in_the_page_is_told_where_it_is_in_the_page() {
    for (width, scale) in [(1400., 1.), (1400., 2.), (1100., 1.5)] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({}));
        cx.simulate_scale_factor_change(scale);
        cx.simulate_resize(size(px(width), px(900.)));
        redraw(&root, cx);
        let hub = hub(&root, cx, &["browser.open", "browser.input"]);
        let asked = open(&root, cx, &hub);
        let body = bounds(cx, "browser-body");
        assert_eq!(asked["width"], f32::from(body.size.width).floor() as u32);
        assert_eq!(asked["height"], f32::from(body.size.height).floor() as u32);
        assert_eq!(asked["scale"].as_f64(), Some(f64::from(scale)));
        tell(&root, cx, on_page());
        tell(&root, cx, frame(1, &asked));
        let at = body.origin + point(px(120.), px(80.));
        cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
        let told = pressed(&hub);
        near(&told, 120., 80.);
        assert_eq!(told["input"]["button"], "left");
        // Let go of out of the page, it is let go of in it.
        cx.simulate_mouse_up(point(px(10.), px(10.)), MouseButton::Left, Modifiers::default());
        assert_eq!(hub()["input"]["action"], "up");
    }
}

// 3
#[test]
fn what_an_ime_commits_goes_into_the_page_once() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.input"]);
    let asked = open(&root, cx, &hub);
    tell(&root, cx, on_page());
    tell(&root, cx, frame(1, &asked));
    let focus = json!({"type": "browser.focus", "view": "v1", "tab": "t1", "editable": true,
        "rect": {"x": 40, "y": 60, "width": 1, "height": 20}});
    tell(&root, cx, focus);
    let page = browser(&root, cx);
    page.update_in(cx, |page, window, cx| {
        page.replace_and_mark_text_in_range(None, "にほん", None, window, cx);
        assert_eq!(page.marked_text_range(window, cx), Some(0..3));
        page.replace_text_in_range(None, "日本", window, cx);
        assert_eq!(page.marked_text_range(window, cx), None);
        page.replace_and_mark_text_in_range(None, "ご", None, window, cx);
        // Taken back.
        page.replace_and_mark_text_in_range(None, "", None, window, cx);
    });
    let told: Vec<Value> = (0..4).map(|_| hub()["input"].clone()).collect();
    assert_eq!(
        told,
        [
            json!({"type": "compose", "text": "にほん", "selectionStart": 3, "selectionEnd": 3}),
            json!({"type": "text", "text": "日本"}),
            json!({"type": "compose", "text": "ご", "selectionStart": 1, "selectionEnd": 1}),
            json!({"type": "compose", "text": "", "selectionStart": 0, "selectionEnd": 0}),
        ]
    );
    // The IME's window opens by the page's cursor.
    let body = bounds(cx, "browser-body");
    page.update_in(cx, |page, window, cx| {
        let caret = page.caret.unwrap();
        assert_eq!(page.bounds_for_range(0..0, caret, window, cx), Some(caret));
        let off: Point<Pixels> = caret.origin - body.origin;
        assert!(
            (off.x - px(40.)).abs() < px(1.) && (off.y - px(60.)).abs() < px(1.),
            "{off:?}"
        );
    });
}

// 3: a key's own character goes as the key, and not as text again.
#[test]
fn a_character_typed_in_the_page_goes_as_its_key_alone() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.input", "browser.close"]);
    let asked = open(&root, cx, &hub);
    tell(&root, cx, on_page());
    tell(&root, cx, frame(1, &asked));
    focus_page(&root, cx);
    cx.simulate_keystrokes("a");
    let told = hub();
    assert_eq!(
        (&told["input"]["type"], &told["input"]["text"]),
        (&json!("key"), &json!("a"))
    );
    root.update(cx, |root, cx| root.close_panel(cx));
    // What is held is let go of as the panel closes, and nothing is typed besides.
    let mut rest = Vec::new();
    loop {
        let told = hub();
        if told["type"] == "browser.close" {
            break;
        }
        rest.push(told["input"]["action"].clone());
    }
    assert!(rest.iter().all(|action| action == "up"), "{rest:?}");
}

// 5
#[test]
fn the_browser_stops_as_the_session_is_left_and_comes_back_with_it() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.show", "browser.close"]);
    open(&root, cx, &hub);
    tell(&root, cx, on_page());
    cx.simulate_visibility_change(WindowVisibility::Hidden);
    redraw(&root, cx);
    let told = hub();
    assert_eq!((&told["type"], &told["shown"]), (&json!("browser.show"), &json!(false)));
    cx.simulate_visibility_change(WindowVisibility::Visible);
    redraw(&root, cx);
    assert_eq!(hub()["shown"], true);

    root.update(cx, |root, cx| root.open_session("m1", "s2", cx));
    redraw(&root, cx);
    assert_eq!(hub(), json!({"type": "browser.close", "view": "v1"}));
    assert!(!root.read_with(cx, |root, _| root.browser_shown()), "s2 had none open");
    root.update(cx, |root, cx| root.open_session("m1", "s1", cx));
    redraw(&root, cx);
    let again = hub();
    assert_eq!(
        (&again["type"], &again["sessionId"]),
        (&json!("browser.open"), &json!("s1"))
    );
    let opened = json!({"type": "browser.opened", "requestId": again["requestId"], "machine": "m1", "view": "v2"});
    tell(&root, cx, opened);

    // Closed by the person, it does not come back.
    click(&root, cx, "browser-close");
    assert_eq!(hub(), json!({"type": "browser.close", "view": "v2"}));
    root.update(cx, |root, cx| root.open_session("m1", "s2", cx));
    root.update(cx, |root, cx| root.open_session("m1", "s1", cx));
    redraw(&root, cx);
    assert!(!root.read_with(cx, |root, _| root.browser_shown()));
}

// 5: the panel closed before the view was there closes it once it is.
#[test]
fn a_view_that_opens_after_its_panel_closed_is_closed() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.close"]);
    click(&root, cx, "header-browser");
    let asked = hub();
    click(&root, cx, "header-browser");
    let opened = json!({"type": "browser.opened", "requestId": asked["requestId"], "machine": "m1", "view": "v9"});
    tell(&root, cx, opened);
    assert_eq!(hub(), json!({"type": "browser.close", "view": "v9"}));
}

// 6, and each image drawn no more leaves the atlas.
#[test]
fn a_frame_that_comes_late_takes_no_newer_one_s_place() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.frame.ack"]);
    let asked = open(&root, cx, &hub);
    tell(&root, cx, on_page());
    let drawn = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        browser(root, cx).read_with(cx, |browser, _| {
            let frame = browser.open().unwrap().frame.as_ref().unwrap();
            (frame.seq, frame.image.id)
        })
    };
    tell(&root, cx, frame(5, &asked));
    assert_eq!(hub()["seq"], 5);
    let (seq, first) = drawn(&root, cx);
    assert_eq!(seq, 5);
    assert!(cx.update(|window, _| window.has_image_frame_atlas_entry(first, 0)));
    tell(&root, cx, frame(4, &asked));
    assert_eq!(hub()["seq"], 4, "one passed over is told so too");
    assert_eq!(drawn(&root, cx), (5, first));
    tell(&root, cx, frame(6, &asked));
    assert_eq!(hub()["seq"], 6);
    assert_eq!(drawn(&root, cx).0, 6);
    assert!(!cx.update(|window, _| window.has_image_frame_atlas_entry(first, 0)));
}

// 7
#[test]
fn why_there_is_no_browser_is_said() {
    let said_of = |machine: Value, online: bool| {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, machine);
        root.update(cx, |root, cx| {
            if let Screen::Connected(live) = &mut root.screen {
                live.link = if online { Link::Online } else { Link::Reconnecting };
            }
            root.toggle_browser(cx);
        });
        redraw(&root, cx);
        assert!(cx.debug_bounds("browser-said").is_some());
        said(&root, cx)
    };
    assert_eq!(said_of(json!({"connected": false}), true), "box はオフラインです。");
    assert!(said_of(json!({"canBrowser": false}), true).contains("gasho-daemon を更新してください"));
    assert!(said_of(json!({}), false).contains("つなぎ直しています"));
}

// 7: Chromium is fetched only once asked for.
#[test]
fn chromium_is_not_fetched_until_the_button_is_pressed() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.install", "browser.show"]);
    open(&root, cx, &hub);
    let status = |status: &str| json!({"type": "browser.state", "view": "v1", "status": status, "tabs": []});
    tell(&root, cx, status("missing"));
    assert_eq!(said(&root, cx), "Chromium がありません");
    // What comes next is this, and no installing.
    cx.simulate_visibility_change(WindowVisibility::Hidden);
    assert_eq!(hub()["type"], "browser.show");
    cx.simulate_visibility_change(WindowVisibility::Visible);
    assert_eq!(hub()["type"], "browser.show");
    redraw(&root, cx);
    click(&root, cx, "browser-install");
    assert_eq!(hub(), json!({"type": "browser.install", "view": "v1"}));
    tell(&root, cx, status("installing"));
    assert_eq!(said(&root, cx), "Chromium を取ってきています");
}

// 7
#[test]
fn a_page_that_cannot_be_reached_says_so_and_is_read_again() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.history"]);
    open(&root, cx, &hub);
    let refused = state(
        json!([{"id": "t1", "url": "http://localhost:3000/", "title": "",
            "error": {"kind": "refused", "text": "つながりません。"}}]),
        "t1",
    );
    tell(&root, cx, refused);
    assert_eq!(said(&root, cx), "localhost:3000 につながりません");
    click(&root, cx, "browser-again");
    let told = hub();
    assert_eq!((&told["tab"], &told["action"]), (&json!("t1"), &json!("reload")));

    tell(
        &root,
        cx,
        json!({"type": "browser.closed", "view": "v1", "error": "止まりました。"}),
    );
    assert_eq!(said(&root, cx), "ブラウザーを開けませんでした");
    click(&root, cx, "browser-again");
    assert_eq!(hub()["type"], "browser.open");
}

// 11
#[test]
fn a_new_tab_offers_the_ports_and_the_pages_opened_of_late() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.ports.get", "browser.navigate"]);
    open(&root, cx, &hub);
    tell(&root, cx, on_page());
    browser(&root, cx).read_with(cx, |browser, _| {
        assert_eq!(
            browser.recent_pages(),
            [("一覧".to_owned(), "http://localhost:3000/list".to_owned())]
        );
    });
    tell(
        &root,
        cx,
        state(
            json!([{"id": "t1", "url": "http://localhost:3000/list", "title": "一覧"}, {"id": "t2", "url": "", "title": ""}]),
            "t2",
        ),
    );
    assert_eq!(said(&root, cx), "new tab");
    let asked = hub();
    assert_eq!(asked["type"], "browser.ports.get");
    let ports = json!({"type": "browser.ports", "view": "v1", "requestId": asked["requestId"],
        "ports": [{"port": 5173, "process": "node"}]});
    tell(&root, cx, ports);
    click(&root, cx, "browser-port-5173");
    let told = hub();
    assert_eq!(
        (&told["tab"], &told["url"]),
        (&json!("t2"), &json!("http://localhost:5173/"))
    );
    click(&root, cx, "browser-recent-0");
    assert_eq!(hub()["url"], "http://localhost:3000/list");
}

/// The page of t1 calls itself `title`.
fn titled(root: &mut Root, title: &str, cx: &mut Context<Root>) {
    let told = state(
        json!([{"id": "t1", "url": "http://localhost:3000/", "title": title}]),
        "t1",
    );
    root.ws_event(ws::Event::Message(serde_json::from_value(told).unwrap()), cx);
}

// 11: a page may change its title as often as it likes. The window's thread writes no file for it, those that come one
// after another are kept at once, and the last is kept though the app is closed right after it.
#[test]
fn the_pages_opened_of_late_are_kept_off_the_window_s_thread_and_as_the_app_quits() {
    let dir = temp_dir("browser-recent");
    let config = dir.join("gpui.json");
    let kept = recent::path(&config);
    let titles = || -> Vec<String> { recent::load(&kept).into_iter().map(|page| page.title).collect() };
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open"]);
    root.update(cx, |root, cx| {
        root.path = Ok(config.clone());
        root.read_recent_pages(cx);
    });
    open(&root, cx, &hub);
    root.update(cx, |root, cx| {
        for title in ["1", "2", "3"] {
            titled(root, title, cx);
            assert!(!kept.exists(), "written on the window's thread");
        }
    });
    cx.executor().advance_clock(Duration::from_secs(5));
    cx.run_until_parked();
    assert_eq!(titles(), ["3"]);

    // As it goes on, it is kept as it goes on, and not only once it ends.
    for n in 0..40 {
        root.update(cx, |root, cx| titled(root, &format!("n{n}"), cx));
        cx.executor().advance_clock(Duration::from_millis(250));
        cx.run_until_parked();
    }
    assert_ne!(titles(), ["3"]);

    root.update(cx, |root, cx| titled(root, "last", cx));
    cx.quit();
    assert_eq!(titles(), ["last"]);
    std::fs::remove_dir_all(&dir).unwrap();
}

// 12
#[test]
fn a_page_as_wide_as_a_phone_is_pressed_where_it_is() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.resize", "browser.input"]);
    open(&root, cx, &hub);
    tell(&root, cx, on_page());
    click(&root, cx, "browser-more");
    click(&root, cx, "browser-width-tablet");
    let asked = hub();
    assert_eq!(
        (&asked["type"], &asked["width"]),
        (&json!("browser.resize"), &json!(768))
    );
    tell(&root, cx, frame(1, &asked));
    // The page is shrunk into the panel, 12px from its edges.
    let body = bounds(cx, "browser-body");
    let k = (f32::from(body.size.width) - 24.) / 768.;
    assert!(k < 1.);
    let at = body.origin + point(px(12. + 300. * k), px(12. + 200. * k));
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    near(&pressed(&hub), 300., 200.);
}

// 13
#[test]
fn the_data_kept_is_cleared_only_once_the_dialog_is_answered() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.data.clear", "browser.resize"]);
    open(&root, cx, &hub);
    tell(&root, cx, on_page());
    let asks = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        root.read_with(cx, |root, cx| {
            matches!(root.overlay.read(cx).dialog, Some(Dialog::BrowserData(_)))
        })
    };
    click(&root, cx, "browser-more");
    click(&root, cx, "browser-clear-data");
    assert!(asks(&root, cx));
    // What comes next is this, and no clearing.
    browser(&root, cx).update(cx, |browser, cx| browser.pick_width(PageWidth::Phone, cx));
    assert_eq!(hub()["type"], "browser.resize");
    root.update(cx, |root, cx| root.clear_browser_data(cx));
    let asked = hub();
    assert_eq!(
        (&asked["type"], &asked["view"]),
        (&json!("browser.data.clear"), &json!("v1"))
    );
    tell(
        &root,
        cx,
        json!({"type": "browser.data.cleared", "view": "v1", "requestId": asked["requestId"], "error": "消せません。"}),
    );
    assert!(asks(&root, cx), "it says why");
    root.update(cx, |root, cx| root.clear_browser_data(cx));
    let asked = hub();
    tell(
        &root,
        cx,
        json!({"type": "browser.data.cleared", "view": "v1", "requestId": asked["requestId"]}),
    );
    assert!(!asks(&root, cx));
}

/// The view `view` opened anew as the session's page came on the screen, with a page in it.
fn opens_as(root: &Entity<Root>, cx: &mut VisualTestContext, hub: &impl Fn() -> Value, session: &str, view: &str) {
    let asked = hub();
    assert_eq!(
        (&asked["type"], &asked["sessionId"]),
        (&json!("browser.open"), &json!(session))
    );
    tell(
        root,
        cx,
        json!({"type": "browser.opened", "requestId": asked["requestId"], "machine": "m1", "view": view}),
    );
    let mut on_page = on_page();
    on_page["view"] = json!(view);
    tell(root, cx, on_page);
}

/// Asks to clear the data of s1, of which the browser is open, and goes to s2, as a notification does: the dialog stays.
fn asks_of_s1_and_goes_to_s2(root: &Entity<Root>, cx: &mut VisualTestContext, hub: &impl Fn() -> Value) {
    open(root, cx, hub);
    tell(root, cx, on_page());
    click(root, cx, "browser-more");
    click(root, cx, "browser-clear-data");
    root.update(cx, |root, cx| root.open_session("m1", "s2", cx));
    redraw(root, cx);
    assert!(root.read_with(cx, |root, cx| matches!(
        root.overlay.read(cx).dialog,
        Some(Dialog::BrowserData(_))
    )));
}

// 13: what is cleared is of the session the dialog names, and of no other whose browser is open by then.
#[test]
fn the_data_of_another_session_than_the_dialog_s_is_not_cleared() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.data.clear", "browser.resize"]);
    asks_of_s1_and_goes_to_s2(&root, cx, &hub);
    // No browser is open beside s2, then its own is.
    root.update(cx, |root, cx| root.clear_browser_data(cx));
    assert_eq!(data_error(&root, cx), Some(i18n::text("browser-data-not-open").into()));
    root.update(cx, |root, cx| root.toggle_browser(cx));
    redraw(&root, cx);
    opens_as(&root, cx, &hub, "s2", "v2");
    root.update(cx, |root, cx| root.clear_browser_data(cx));
    redraw(&root, cx);
    assert_eq!(data_error(&root, cx), Some(i18n::text("browser-data-not-open").into()));
    // What comes next is this, and no clearing.
    browser(&root, cx).update(cx, |browser, cx| browser.pick_width(PageWidth::Phone, cx));
    let told = hub();
    assert_eq!((&told["type"], &told["view"]), (&json!("browser.resize"), &json!("v2")));
}

// 13
#[test]
fn the_data_is_cleared_of_the_dialog_s_session_once_it_is_back() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.data.clear"]);
    asks_of_s1_and_goes_to_s2(&root, cx, &hub);
    root.update(cx, |root, cx| root.toggle_browser(cx));
    redraw(&root, cx);
    opens_as(&root, cx, &hub, "s2", "v2");
    root.update(cx, |root, cx| root.open_session("m1", "s1", cx));
    redraw(&root, cx);
    opens_as(&root, cx, &hub, "s1", "v3");
    root.update(cx, |root, cx| root.clear_browser_data(cx));
    let asked = hub();
    assert_eq!(
        (&asked["type"], &asked["view"]),
        (&json!("browser.data.clear"), &json!("v3"))
    );
    tell(
        &root,
        cx,
        json!({"type": "browser.data.cleared", "view": "v3", "requestId": asked["requestId"]}),
    );
    assert!(root.read_with(cx, |root, cx| root.overlay.read(cx).dialog.is_none()));
}

// 14: what is cut is copied, and goes from the tab it was asked of alone: another may be shown by the time it comes.
#[test]
fn the_text_cut_goes_from_no_other_tab() {
    for (shown, goes) in [("t1", true), ("t2", false)] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({}));
        let hub = hub(
            &root,
            cx,
            &[
                "browser.open",
                "browser.selection.get",
                "browser.input",
                "browser.resize",
            ],
        );
        let asked = open(&root, cx, &hub);
        let tabs = json!([
            {"id": "t1", "url": "http://localhost:3000/", "title": "1"},
            {"id": "t2", "url": "http://localhost:3001/", "title": "2"}
        ]);
        tell(&root, cx, state(tabs.clone(), "t1"));
        tell(&root, cx, frame(1, &asked));
        focus_page(&root, cx);
        cx.simulate_keystrokes("ctrl-x");
        let asked = hub();
        assert_eq!(
            (&asked["type"], &asked["tab"]),
            (&json!("browser.selection.get"), &json!("t1"))
        );
        tell(&root, cx, state(tabs, shown));
        tell(
            &root,
            cx,
            json!({"type": "browser.focus", "view": "v1", "tab": shown, "editable": true,
                "rect": {"x": 40, "y": 60, "width": 1, "height": 20}}),
        );
        tell(
            &root,
            cx,
            json!({"type": "browser.selection", "view": "v1", "requestId": asked["requestId"], "tab": "t1",
                "text": "備品の一覧", "truncated": false}),
        );
        let copied = cx.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()));
        assert_eq!(copied.as_deref(), Some("備品の一覧"));
        browser(&root, cx).update(cx, |browser, cx| browser.pick_width(PageWidth::Phone, cx));
        let told = hub();
        if goes {
            assert_eq!(
                (&told["tab"], &told["input"]["key"]),
                (&json!("t1"), &json!("Backspace"))
            );
        } else {
            assert_eq!(told["type"], "browser.resize", "{told}");
        }
    }
}

// 14
#[test]
fn the_text_selected_in_the_page_is_copied() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.selection.get"]);
    let asked = open(&root, cx, &hub);
    tell(&root, cx, on_page());
    tell(&root, cx, frame(1, &asked));
    click(&root, cx, "browser-body");
    cx.simulate_keystrokes("ctrl-c");
    let asked = hub();
    assert_eq!(
        (&asked["type"], &asked["tab"]),
        (&json!("browser.selection.get"), &json!("t1"))
    );
    tell(
        &root,
        cx,
        json!({"type": "browser.selection", "view": "v1", "requestId": asked["requestId"], "tab": "t1",
            "text": "備品の一覧", "truncated": false}),
    );
    let copied = cx.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()));
    assert_eq!(copied.as_deref(), Some("備品の一覧"));
}

// 2: the list of a `<select>`, which no frame has, is the app's: what is done in it goes to no page.
#[test]
fn the_list_of_a_select_is_drawn_by_the_app_and_told_as_it_is_picked() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.input", "browser.select.choose"]);
    let asked = open(&root, cx, &hub);
    tell(&root, cx, on_page());
    tell(&root, cx, frame(1, &asked));
    let body = bounds(cx, "browser-body");
    cx.simulate_click(body.origin + point(px(60.), px(50.)), Modifiers::default());
    assert_eq!(pressed(&hub)["input"]["type"], "mouse");
    assert_eq!(hub()["input"]["action"], "up");
    let list = |id: &str, more: Value| {
        let mut list = json!({"rect": {"x": 40, "y": 40, "width": 120, "height": 24}, "selected": [0], "options": [
            {"label": "赤"}, {"label": "青", "disabled": true}, {"label": "緑", "group": "ほか"}]});
        list.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        json!({"type": "browser.select", "view": "v1", "tab": "t1", "id": id, "list": list})
    };
    tell(&root, cx, list("s1", json!({})));
    assert!(
        bounds(cx, "browser-select").top() >= body.top() + px(64.),
        "under the select"
    );
    // One that cannot be picked is not.
    click(&root, cx, "browser-option-1");
    click(&root, cx, "browser-option-2");
    assert_eq!(
        hub(),
        json!({"type": "browser.select.choose", "view": "v1", "tab": "t1", "id": "s1", "selected": [2]})
    );
    assert_eq!(cx.debug_bounds("browser-select"), None);

    // By the keys, past the one that cannot be picked; any number of them, told at once.
    tell(&root, cx, list("s2", json!({"multiple": true})));
    cx.simulate_keystrokes("down space enter");
    let told = hub();
    assert_eq!((&told["id"], &told["selected"]), (&json!("s2"), &json!([0, 2])));

    // Given up, by Esc and by a press out of it, which is no press in the page.
    tell(&root, cx, list("s3", json!({})));
    cx.simulate_keystrokes("escape");
    let given_up = |id: &str| json!({"type": "browser.select.choose", "view": "v1", "tab": "t1", "id": id});
    assert_eq!(hub(), given_up("s3"));
    tell(&root, cx, list("s4", json!({})));
    cx.simulate_click(body.bottom_right() - point(px(20.), px(20.)), Modifiers::default());
    assert_eq!(hub(), given_up("s4"));

    // What was picked could not be: the person is told why.
    tell(
        &root,
        cx,
        json!({"type": "browser.refused", "message": "browser.select.choose", "view": "v1", "error": "もう選べません"}),
    );
    let notice = root.read_with(cx, |root, _| root.notice.clone());
    assert_eq!(notice.as_deref(), Some("もう選べません"));

    // Closed by the page, nothing is told; and one not open is passed over.
    tell(&root, cx, list("s5", json!({})));
    tell(
        &root,
        cx,
        json!({"type": "browser.select", "view": "v1", "tab": "t1", "id": "s4"}),
    );
    assert!(browser(&root, cx).read_with(cx, |browser, _| browser.select_open()));
    tell(
        &root,
        cx,
        json!({"type": "browser.select", "view": "v1", "tab": "t1", "id": "s5"}),
    );
    assert!(!browser(&root, cx).read_with(cx, |browser, _| browser.select_open()));
}

// 2: a shorter list takes the place of the one drawn as its last row is pointed at and pressed, before the window is drawn
// again. The row's number is of no option of the new list.
#[test]
fn a_row_of_the_list_before_is_no_option_of_the_one_in_its_place() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.select.choose"]);
    let asked = open(&root, cx, &hub);
    tell(&root, cx, on_page());
    tell(&root, cx, frame(1, &asked));
    focus_page(&root, cx);
    let list = |id: &str, options: Value| {
        json!({"type": "browser.select", "view": "v1", "tab": "t1", "id": id, "list":
            {"rect": {"x": 40, "y": 40, "width": 120, "height": 24}, "selected": [0], "options": options}})
    };
    let options = json!([{"label": "赤"}, {"label": "青"}, {"label": "緑"}, {"label": "白"}]);
    // Shorter, and as long: there the number is of an option, but not of the one pointed at.
    for (id, after) in [
        ("s2", json!([{"label": "大"}, {"label": "小"}])),
        ("s4", options.clone()),
    ] {
        tell(&root, cx, list("s1", options.clone()));
        let last = bounds(cx, "browser-option-3").center();
        cx.update(|window, cx| {
            let event = ws::Event::Message(serde_json::from_value(list(id, after)).unwrap());
            root.update(cx, |root, cx| root.ws_event(event, cx));
            let moved = MouseMoveEvent {
                position: last,
                pressed_button: None,
                modifiers: Modifiers::default(),
            };
            window.dispatch_event(PlatformInput::MouseMove(moved), cx);
            let down = MouseDownEvent {
                button: MouseButton::Left,
                position: last,
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            };
            window.dispatch_event(PlatformInput::MouseDown(down), cx);
            let up = MouseUpEvent {
                button: MouseButton::Left,
                position: last,
                modifiers: Modifiers::default(),
                click_count: 1,
            };
            window.dispatch_event(PlatformInput::MouseUp(up), cx);
        });
        cx.simulate_keystrokes("up enter");
        let told = hub();
        assert_eq!((&told["id"], &told["selected"]), (&json!(id), &json!([0])), "{told}");
    }
}

// 2: the keys are not the page's as its list is drawn: they went elsewhere while it was open, or before it came. It is
// given up.
#[test]
fn the_list_of_a_select_is_given_up_as_the_page_has_not_the_keys() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open", "browser.select.choose"]);
    let asked = open(&root, cx, &hub);
    tell(&root, cx, on_page());
    tell(&root, cx, frame(1, &asked));
    let list = |id: &str| {
        json!({"type": "browser.select", "view": "v1", "tab": "t1", "id": id, "list":
            {"rect": {"x": 40, "y": 40, "width": 120, "height": 24}, "selected": [0], "options": [{"label": "赤"}]}})
    };
    let given_up = |id: &str| json!({"type": "browser.select.choose", "view": "v1", "tab": "t1", "id": id});
    focus_page(&root, cx);
    tell(&root, cx, list("s1"));
    assert!(cx.debug_bounds("browser-select").is_some());

    cx.update(|window, cx| root.update(cx, |root, cx| window.focus(&root.focus(INPUT, cx), cx)));
    redraw(&root, cx);
    assert_eq!(hub(), given_up("s1"));
    assert_eq!(cx.debug_bounds("browser-select"), None);

    tell(&root, cx, list("s2"));
    assert_eq!(hub(), given_up("s2"));
    assert_eq!(cx.debug_bounds("browser-select"), None);
}

/// The panel over the conversation, as wide as it goes: what the conversation has over itself is not over the page.
#[test]
fn nothing_of_the_conversation_lies_over_the_panel_made_as_wide_as_it_goes() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open"]);
    let asked = open(&root, cx, &hub);
    tell(&root, cx, on_page());
    tell(&root, cx, frame(1, &asked));
    let beside = bounds(cx, "browser-panel");
    assert!(cx.debug_bounds("sent-prompts-pill").is_some());
    click(&root, cx, "browser-full");
    assert!(bounds(cx, "browser-panel").left() < beside.left() - px(300.));
    assert_eq!(cx.debug_bounds("sent-prompts-pill"), None);
    click(&root, cx, "browser-beside");
    assert_eq!(bounds(cx, "browser-panel"), beside);
    assert!(cx.debug_bounds("sent-prompts-pill").is_some());
}

/// The panel takes the conversation's place in a narrow window, with the way back in its own bar.
#[test]
fn in_a_narrow_window_the_browser_takes_the_conversation_s_place() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    cx.simulate_resize(size(px(390.), px(800.)));
    redraw(&root, cx);
    root.update(cx, |root, cx| root.toggle_browser(cx));
    redraw(&root, cx);
    let panel = bounds(cx, "browser-panel");
    assert_eq!((panel.origin.y, panel.size.width), (px(0.), px(390.)));
    assert_eq!(cx.debug_bounds("browser-full"), None);
    click(&root, cx, "browser-back-to-session");
    assert!(!root.read_with(cx, |root, _| root.browser_shown()));
}

// On Windows the window's buttons are at its top right: beside the conversation the panel begins under them, its × at its
// own right as elsewhere, and in a narrow window its bar ends where they begin.
#[test]
fn on_windows_the_panel_s_bar_ends_where_the_window_s_buttons_begin_only_beside_them() {
    for controls in [true, false] {
        window_controls::show_for_test(controls);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({}));
        let hub = hub(&root, cx, &["browser.open"]);
        open(&root, cx, &hub);
        let tabs: Vec<_> = (1..=8)
            .map(|i| json!({"id": format!("t{i}"), "url": "http://localhost:3000/", "title": "The list of the things"}))
            .collect();
        tell(&root, cx, state(json!(tabs), "t1"));
        for full in [false, true] {
            let (panel, close) = (bounds(cx, "browser-panel"), bounds(cx, "browser-close"));
            assert_eq!(panel.right() - close.right(), px(8.), "{controls} {full}");
            assert!(
                bounds(cx, "browser-tab-add").right() < close.left(),
                "{controls} {full}"
            );
            if controls {
                let buttons = bounds(cx, "window-controls");
                assert!(panel.top() >= buttons.bottom(), "{full}: under the window's buttons");
            }
            if !full {
                click(&root, cx, "browser-full");
            }
        }

        cx.simulate_resize(size(px(700.), px(800.)));
        redraw(&root, cx);
        let (bar, add) = (bounds(cx, "browser-tabs"), bounds(cx, "browser-tab-add"));
        assert_eq!((bar.origin.y, bar.right()), (px(0.), px(700.)));
        assert_eq!(cx.debug_bounds("browser-drag").is_some(), controls);
        let end = if controls {
            bounds(cx, "window-controls").left()
        } else {
            bar.right()
        };
        assert!(add.right() <= end - px(8.), "{controls}: {add:?}");
    }
}

// On macOS the window's three buttons are at its top left: the panel alone in a narrow window begins its bar past them,
// at the middle of it, and moves the window by it.
#[test]
fn on_macos_the_bar_of_the_panel_alone_begins_past_the_window_s_three_buttons() {
    for lights in [true, false] {
        traffic_lights::show_for_test(lights);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({}));
        cx.simulate_resize(size(px(700.), px(800.)));
        redraw(&root, cx);
        root.update(cx, |root, cx| root.toggle_browser(cx));
        redraw(&root, cx);
        let row = |cx: &mut VisualTestContext| {
            cx.update(|window, cx| traffic_lights::lay(root.read(cx), window).map(traffic_lights::Place::row))
        };
        let (bar, back) = (bounds(cx, "browser-tabs"), bounds(cx, "browser-back-to-session"));
        assert_eq!(bar.origin, point(px(0.), px(0.)));
        let room = if lights { traffic_lights::ROOM } else { 8. };
        assert_eq!(back.left(), px(room));
        assert_eq!(cx.debug_bounds("browser-drag").is_some(), lights);
        assert_eq!(row(cx), lights.then(|| f32::from(bar.size.height)));

        // In full screen macOS hides them.
        cx.update(|window, _| window.toggle_fullscreen());
        redraw(&root, cx);
        assert_eq!(bounds(cx, "browser-back-to-session").left(), px(8.));
        assert!(cx.debug_bounds("browser-drag").is_none());
        cx.update(|window, _| window.toggle_fullscreen());
        redraw(&root, cx);

        click(&root, cx, "browser-back-to-session");
        assert!(!root.read_with(cx, |root, _| root.browser_shown()));
        assert_eq!(row(cx), lights.then_some(sidebar::TOP_BAR));
    }
}

/// Not for an iPhone (4rtofl/Gasho.Epic#1554): on a device used by touch, however wide its window, no button opens the
/// browser, and nothing else does.
#[test]
fn a_device_used_by_touch_has_no_way_to_the_browser() {
    for touch in [true, false] {
        set_for_test(touch);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, json!({}));
        // A narrow window's header, which has the button, starts closed.
        root.update(cx, |root, _| root.header.small = true);
        for (width, height) in [(1400., 900.), (402., 874.)] {
            cx.simulate_resize(size(px(width), px(height)));
            redraw(&root, cx);
            bounds(cx, "session-header");
            assert_eq!(cx.debug_bounds("header-browser").is_some(), !touch, "{width}");
            root.update(cx, |root, cx| root.open_panel(SidePanel::Browser, cx));
            redraw(&root, cx);
            assert_eq!(root.read_with(cx, |root, _| root.browser_shown()), !touch, "{width}");
            assert_eq!(cx.debug_bounds("browser-panel").is_some(), !touch, "{width}");
            root.update(cx, |root, cx| root.close_panel(cx));
        }
        // Nor does it come back with its session.
        cx.simulate_resize(size(px(1400.), px(900.)));
        redraw(&root, cx);
        root.update(cx, |root, cx| {
            let of = ("m1".into(), "s1".into());
            root.browser(cx).update(cx, |browser, _| browser.left_open.insert(of));
            root.browser_comes_back(cx);
        });
        assert_eq!(root.read_with(cx, |root, _| root.browser_shown()), !touch);
    }
}

// What opens outside the app is a page of the web alone, whatever address the tab came to have.
#[test]
fn only_a_page_of_the_web_is_opened_in_the_browser_of_the_device() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open"]);
    open(&root, cx, &hub);
    tell(&root, cx, on_page());
    click(&root, cx, "browser-more");
    for url in [
        "file:///etc/passwd",
        "ms-settings:privacy",
        "javascript:alert(1)",
        "data:text/html,a",
        "about:blank",
        "no address",
    ] {
        tell(&root, cx, state(json!([{"id": "t1", "url": url, "title": ""}]), "t1"));
        click(&root, cx, "browser-open-outside");
        assert_eq!(cx.opened_url(), None, "{url}");
        assert!(
            browser(&root, cx).read_with(cx, |browser, _| browser.menu),
            "{url} is not to be pressed"
        );
    }
    for url in ["http://localhost:3000/list?key=1#top", "https://example.com/"] {
        tell(&root, cx, state(json!([{"id": "t1", "url": url, "title": ""}]), "t1"));
        if !browser(&root, cx).read_with(cx, |browser, _| browser.menu) {
            click(&root, cx, "browser-more");
        }
        click(&root, cx, "browser-open-outside");
        assert_eq!(cx.opened_url().as_deref(), Some(url));
    }
}

// The menus of the panel are drawn in the colors of the theme picked: their names, and the row under the pointer or the
// keys, whose ground is told from the menu's in each of them.
#[test]
fn the_menus_of_the_panel_are_in_the_colors_of_the_theme_picked() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, json!({}));
    let hub = hub(&root, cx, &["browser.open"]);
    let asked = open(&root, cx, &hub);
    tell(&root, cx, on_page());
    tell(&root, cx, frame(1, &asked));
    let ground = |cx: &mut VisualTestContext, row: &'static str| {
        let row = bounds(cx, row);
        let near = |a: Pixels, b: Pixels| (a - b).abs() <= px(1.);
        let boxes = painted_boxes(cx);
        let drawn = boxes.iter().find(|b| {
            near(b.bounds.left(), row.left())
                && near(b.bounds.right(), row.right())
                && near(b.bounds.top(), row.top())
                && near(b.bounds.bottom(), row.bottom())
        });
        drawn.map_or(0, |b| b.ground)
    };
    let list = json!({"type": "browser.select", "view": "v1", "tab": "t1", "id": "s1", "list":
        {"rect": {"x": 40, "y": 40, "width": 120, "height": 24}, "selected": [0],
         "options": [{"label": "赤"}, {"label": "青"}]}});
    for theme in BuiltinTheme::ALL {
        cx.update(|_, cx| theme::draw_with(&theme.values(), cx));
        // As it is painted.
        let lit = gpui::Rgba::from(Hsla::from(SURFACE_HOVER()));
        let lit = (theme::to_hex(lit) << 8) | (lit.a * 255.).round() as u32;

        click(&root, cx, "browser-more");
        let at = bounds(cx, "browser-width-tablet").center();
        cx.simulate_mouse_move(at, None, Modifiers::default());
        redraw(&root, cx);
        assert_eq!(ground(cx, "browser-width-tablet"), lit, "{theme:?}: the menu");
        assert_eq!(ground(cx, "browser-width-phone"), 0, "{theme:?}: not pointed at");
        click(&root, cx, "browser-width-panel");

        // The × of a tab is on the theme's own overlay: white over a dark ground, and dark over a light one.
        let at = bounds(cx, "browser-tab-close-t1").center();
        cx.simulate_mouse_move(at, None, Modifiers::default());
        redraw(&root, cx);
        cx.executor().advance_clock(Duration::from_millis(800));
        redraw(&root, cx);
        let over = theme::to_hex(theme::overlay(0xff));
        let under = ground(cx, "browser-tab-close-t1");
        assert_eq!(under >> 8, over, "{theme:?}: the × of a tab");
        assert!(under & 0xff > 0, "{theme:?}: it is seen");

        focus_page(&root, cx);
        tell(&root, cx, list.clone());
        assert_eq!(ground(cx, "browser-option-0"), lit, "{theme:?}: the list of a select");
        tell(
            &root,
            cx,
            json!({"type": "browser.select", "view": "v1", "tab": "t1", "id": "s1"}),
        );

        let mut row = look::menu_row("row".into(), "globe", "a".into(), true);
        assert_eq!(
            row.text_style().color,
            Some(NEUTRAL_100().into()),
            "{theme:?}: the names"
        );
    }
}
