// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// The cards and the panel in a window, as gasho-hub hears them and tells them. The numbers are those of
// 4rtofl/Gasho.GPUI#914's completion conditions.

use gpui::{
    Bounds, Entity, EntityInputHandler, KeyUpEvent, Keystroke, Modifiers, Pixels, ScrollDelta, ScrollEvent,
    TestAppContext, VisualTestContext, point, px, size,
};
use serde_json::{Value, json};

use super::super::parts::window_for_test;
use super::super::tab_stops::session_tests::{at, hub as connected, press_and_let_go, redraw as redraw_once, tab_to};
use super::super::tests::root_for_test;
use super::super::theme::{self, builtin::BuiltinTheme};
use super::super::ws;
use super::cards::Card;
use super::*;

const PIXEL: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";
const TICKET: &str = "k3v9x0q27mwd";
const PAGE: &str = "html-page-k3v9x0q27mwd";
const EVERY: &[&str] = &[
    "html.open",
    "html.close",
    "html.show",
    "html.layout",
    "html.page.select",
    "html.reload",
    "html.theme",
    "html.source.get",
];

fn made(ticket: &str) -> Value {
    json!({"ticket": ticket, "path": "mock/", "pages": [{"id": "p1", "title": "一覧"}]})
}

/// A question, and the reply `text` to it with its HTML.
fn reply(text: &str) -> Value {
    json!([
        {"uuid": "u1", "role": "user", "blocks": [{"type": "text", "text": "画面を見せて"}]},
        {"uuid": "a1", "role": "assistant", "blocks": [{"type": "text", "text": text, "html": [made(TICKET)]}]}
    ])
}

fn with_card() -> Value {
    reply(&format!("作りました。\n\n[html:{TICKET}]\n\n見てください。"))
}

/// A window on the session s1, whose conversation is `entries`; its working server says it draws HTML, or not. It is not
/// seen, for nothing to be asked for, until there is a [`hub`] to hear it.
fn window(app: &mut TestAppContext, entries: Value, draws: bool) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window_for_test(app, move |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = vec![serde_json::from_value(machine(draws, true)).unwrap()].into();
        live.machines.received = true;
        let transcript = &mut live.detail.as_mut().unwrap().transcript;
        transcript.loaded = true;
        transcript.entries = serde_json::from_value(entries).unwrap();
        transcript.revision += 1;
        root.html.window_hidden = true;
        root
    });
    cx.update(|window, _| window.activate_window());
    cx.simulate_resize(size(px(1400.), px(900.)));
    redraw(&root, cx);
    (root, cx)
}

/// The next message of `kinds` the window sends to gasho-hub, from when it is seen.
fn hub(root: &Entity<Root>, cx: &mut VisualTestContext, kinds: &'static [&'static str]) -> impl Fn() -> Value + use<> {
    let next = connected(root, cx, kinds);
    root.update(cx, |root, cx| root.html_window_changed(true, 1., cx));
    next
}

/// The window high enough for all of a tall page's card to be seen.
fn high(root: &Entity<Root>, cx: &mut VisualTestContext) {
    cx.simulate_resize(size(px(1400.), px(1400.)));
    redraw(root, cx);
}

fn machine(draws: bool, connected: bool) -> Value {
    json!({"id": "m1", "name": "studio", "connected": connected, "daemonVersion": "1.99.0", "canHtml": draws,
    "sessions": [
        {"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle", "startedAt": 1},
        {"sessionId": "s2", "cwd": "/repo", "managed": true, "status": "idle", "startedAt": 2}
    ]})
}

fn redraw(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..3 {
        root.update(cx, |root, cx| root.html_changed(cx));
        redraw_once(root, cx);
    }
}

fn tell(root: &Entity<Root>, cx: &mut VisualTestContext, message: Value) {
    let event = ws::Event::Message(serde_json::from_value(message).unwrap());
    root.update(cx, |root, cx| {
        root.ws_event(event, cx);
        cx.notify();
    });
    redraw(root, cx);
}

fn drawn(cx: &mut VisualTestContext, name: &'static str) -> bool {
    cx.debug_bounds(name).is_some()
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

fn state(pages: Value, page: &str) -> Value {
    json!({"type": "html.state", "view": "v1", "path": "mock/", "pages": pages, "page": page})
}

fn one_page(height: f32) -> Value {
    state(json!([{"id": "p1", "title": "一覧", "height": height}]), "p1")
}

/// What is seen of `page`, from `top`, in the layout `asked` told.
fn frame(seq: u64, page: &str, asked: &Value, height: f32) -> Value {
    json!({"type": "html.frame", "view": "v1", "page": page, "layout": asked["layout"], "seq": seq,
        "mime": "image/png", "width": 1, "height": 1, "top": 0, "cssWidth": asked["width"], "cssHeight": height,
        "data": PIXEL})
}

/// The view v1 opened, as it was asked.
fn open(root: &Entity<Root>, cx: &mut VisualTestContext, hub: &impl Fn() -> Value) -> Value {
    redraw(root, cx);
    let asked = hub();
    assert_eq!(asked["type"], "html.open", "{asked}");
    let opened = json!({"type": "html.opened", "requestId": asked["requestId"], "machine": "m1", "view": "v1"});
    tell(root, cx, opened);
    asked
}

fn card<R>(root: &Entity<Root>, cx: &mut VisualTestContext, read: impl FnOnce(&Card) -> R) -> R {
    root.read_with(cx, |root, _| {
        let cards = root.detail_ref().unwrap().html.borrow();
        let key = Key {
            entry: 1,
            ticket: TICKET.into(),
        };
        read(cards.get(&key).expect("the card"))
    })
}

fn has_frame(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    card(root, cx, |card| card.opened().is_some_and(|open| open.frame.is_some()))
}

/// Whether the keys are the page's.
fn in_page(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| root.read(cx).html_page_focused(window))
}

/// The next of `hub`'s that is a button, or a key, going down.
fn pressed(hub: &impl Fn() -> Value) -> Value {
    loop {
        let told = hub();
        assert_ne!(told["input"]["type"], "wheel", "{told}");
        if told["input"]["action"] == "down" {
            return told;
        }
    }
}

fn wheel(root: &Entity<Root>, cx: &mut VisualTestContext, name: &'static str, by: f32) {
    let position = bounds(cx, name).center();
    wheel_at(root, cx, position, by);
}

fn wheel_at(root: &Entity<Root>, cx: &mut VisualTestContext, position: gpui::Point<Pixels>, by: f32) {
    cx.simulate_mouse_move(position, None, Modifiers::default());
    cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.), px(by))),
        ..Default::default()
    });
    redraw(root, cx);
}

// 1: what is pressed and written there goes to the page, from the page's own top left.
#[test]
fn a_ticket_in_a_reply_is_its_page_and_what_is_done_there_goes_to_it() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, with_card(), true);
    let hub = hub(&root, cx, &["html.open", "html.input", "html.frame.ack"]);
    let asked = open(&root, cx, &hub);
    let place = bounds(cx, PAGE);
    assert_eq!(
        (&asked["ticket"], &asked["place"], &asked["theme"], &asked["height"]),
        (&json!(TICKET), &json!("card"), &json!("dark"), &json!(400))
    );
    assert_eq!(asked["width"], json!(f32::from(place.size.width).floor() as u32));
    tell(&root, cx, one_page(300.));
    assert_eq!(bounds(cx, PAGE).size.height, px(300.), "as high as the page");
    tell(&root, cx, frame(1, "p1", &asked, 300.));
    assert!(has_frame(&root, cx));
    let taken = hub();
    assert_eq!((&taken["type"], &taken["seq"]), (&json!("html.frame.ack"), &json!(1)));

    let place = bounds(cx, PAGE);
    cx.simulate_click(place.origin + point(px(40.), px(60.)), Modifiers::default());
    redraw(&root, cx);
    let told = pressed(&hub);
    let of = |name: &str| told["input"][name].as_f64().unwrap() as f32;
    assert!((of("x") - 40.).abs() < 1. && (of("y") - 60.).abs() < 1., "{told}");
    assert_eq!((&told["view"], &told["page"]), (&json!("v1"), &json!("p1")));
    assert!(in_page(&root, cx));
    cx.simulate_keystrokes("a");
    let told = pressed(&hub);
    assert_eq!(
        (&told["input"]["type"], &told["input"]["key"]),
        (&json!("key"), &json!("a"))
    );
    // What an IME makes goes as text.
    let input = root.read_with(cx, |root, _| root.html.input.clone());
    cx.update(|window, cx| input.update(cx, |input, cx| input.replace_text_in_range(None, "備品", window, cx)));
    cx.run_until_parked();
    let told = loop {
        let told = hub();
        if told["input"]["type"] == "text" {
            break told;
        }
    };
    assert_eq!(told["input"]["text"], "備品");
}

// 1: a page begins as light or as dark as the app is.
#[test]
fn a_page_begins_in_the_app_s_own_theme() {
    for (theme, asks) in [(BuiltinTheme::Light, "light"), (BuiltinTheme::Gasho, "dark")] {
        let mut app = TestAppContext::single();
        app.update(|cx| theme::draw_with(&theme.values(), cx));
        let (root, cx) = window(&mut app, with_card(), true);
        let hub = hub(&root, cx, &["html.open"]);
        assert_eq!(open(&root, cx, &hub)["theme"], json!(asks), "{theme:?}");
    }
}

// 16: the way to the rest of the page casts no deeper shadow on Light's pale page than what else is laid over a page.
#[test]
fn the_way_to_the_rest_casts_a_fainter_shadow_in_light() {
    let mut app = TestAppContext::single();
    let mut cast = |theme: BuiltinTheme| {
        app.update(|cx| theme::draw_with(&theme.values(), cx));
        // The ring is drawn after the shadow, or before it: the shadow alone is blurred.
        let blurred = card::pill_shadow().into_iter().find(|layer| layer.blur_radius > px(0.));
        blurred.expect("it casts a shadow").color
    };
    let deep = gpui::hsla(0., 0., 0., 0.4);
    assert_eq!(cast(BuiltinTheme::Gasho), deep);
    assert_eq!(cast(BuiltinTheme::Light), deep.opacity(0.4));
}

// 2: the page goes on as it was: neither the view nor the page is opened again.
#[test]
fn the_pages_are_tabs_and_the_one_picked_shows() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, with_card(), true);
    let hub = hub(
        &root,
        cx,
        &["html.open", "html.close", "html.page.select", "html.reload"],
    );
    let asked = open(&root, cx, &hub);
    assert!(drawn(cx, "html-title") && !drawn(cx, "html-tabs"));
    let pages = json!([{"id": "p1", "title": "一覧", "height": 300}, {"id": "p2", "title": "申請", "height": 200}]);
    tell(&root, cx, state(pages.clone(), "p1"));
    assert!(drawn(cx, "html-tabs") && !drawn(cx, "html-title"));
    tell(&root, cx, frame(1, "p1", &asked, 300.));
    for (tab, page, other) in [("html-tab-p2", "p2", "p1"), ("html-tab-p1", "p1", "p2")] {
        click(&root, cx, tab);
        let told = hub();
        assert_eq!(
            (&told["type"], &told["page"]),
            (&json!("html.page.select"), &json!(page))
        );
        assert_eq!(
            card(&root, cx, |card| card.page_id().map(str::to_owned)).as_deref(),
            Some(other)
        );
        tell(&root, cx, state(pages.clone(), page));
        let (tab, on) = (bounds(cx, tab), bounds(cx, "html-tab-on"));
        assert!(
            tab.left() <= on.left() && on.right() <= tab.right(),
            "{on:?} is under {tab:?}"
        );
        assert!(!has_frame(&root, cx), "the other page's frame is of it no more");
    }
    assert_eq!(bounds(cx, PAGE).size.height, px(300.));
}

// 3
#[test]
fn a_tall_page_shows_its_start_until_the_rest_is_asked_for() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, with_card(), true);
    let hub = hub(&root, cx, &["html.open"]);
    open(&root, cx, &hub);
    tell(&root, cx, one_page(470.));
    assert_eq!(bounds(cx, PAGE).size.height, px(470.));
    assert!(
        !drawn(cx, "html-rest") && !drawn(cx, "html-fold"),
        "a little more is all shown"
    );
    tell(&root, cx, one_page(900.));
    assert_eq!(bounds(cx, PAGE).size.height, px(400.));
    assert!(!drawn(cx, "html-fold"));
    click(&root, cx, "html-rest");
    assert!(!in_page(&root, cx), "the press is not the page's");
    assert_eq!(bounds(cx, PAGE).size.height, px(900.));
    assert!(!drawn(cx, "html-rest"));
    let fold = bounds(cx, "html-fold").center();
    if !cx.debug_bounds("conversation").unwrap().contains(&fold) {
        wheel(&root, cx, "conversation", -2000.);
    }
    click(&root, cx, "html-fold");
    assert_eq!(bounds(cx, PAGE).size.height, px(400.));
}

// The way back to the latest page of the conversation lies over the page of an earlier one, and is pressed there.
#[test]
fn the_way_back_to_the_latest_page_stays_over_a_page() {
    let mut app = TestAppContext::single();
    let mut entries = with_card();
    let next = json!({"uuid": "u2", "role": "user", "blocks": [{"type": "text", "text": "次"}]});
    entries.as_array_mut().unwrap().push(next);
    let (root, cx) = window(&mut app, entries, true);
    high(&root, cx);
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.detail.as_mut().unwrap().transcript.turns = serde_json::from_value(json!([
            {"index": 0, "uuid": "u1", "prompt": "画面を見せて"},
            {"index": 2, "uuid": "u2", "prompt": "次"}
        ]))
        .unwrap();
        root.go_page(0, cx);
    });
    let hub = hub(&root, cx, &["html.open", "html.input"]);
    let asked = open(&root, cx, &hub);
    tell(&root, cx, one_page(900.));
    tell(&root, cx, frame(1, "p1", &asked, 900.));
    click(&root, cx, "html-rest");
    let (page, latest) = (bounds(cx, PAGE), bounds(cx, "page-latest"));
    assert!(page.contains(&latest.center()), "{latest:?} is over {page:?}");
    assert_eq!(bounds(cx, "html-latest-over"), latest);
    click(&root, cx, "page-latest");
    assert!(!in_page(&root, cx), "the press is not the page's");
    root.read_with(cx, |root, _| {
        assert_eq!(root.detail_ref().unwrap().paging.current(2), 1);
    });
}

// 4
#[test]
fn the_wheel_over_a_page_in_the_conversation_is_the_conversation_s() {
    let mut app = TestAppContext::single();
    let long = "長い返答です。\n\n".repeat(40);
    let text = format!("{long}[html:{TICKET}]\n\n{long}");
    let (root, cx) = window(&mut app, reply(&text), true);
    let hub = hub(&root, cx, &["html.open", "html.input"]);
    find(&root, cx);
    let asked = open(&root, cx, &hub);
    tell(&root, cx, one_page(300.));
    tell(&root, cx, frame(1, "p1", &asked, 300.));
    let before = bounds(cx, PAGE).top();
    wheel(&root, cx, PAGE, 60.);
    assert_eq!(bounds(cx, PAGE).top(), before + px(60.));
    // The next the page is told of a press is that press: `pressed` finds no turn of the wheel before it.
    click(&root, cx, PAGE);
    pressed(&hub);
}

/// Scrolls the conversation until the card is in the middle of it.
fn find(root: &Entity<Root>, cx: &mut VisualTestContext) {
    for _ in 0..4 {
        let (conversation, page) = (bounds(cx, "conversation"), bounds(cx, PAGE));
        let by = conversation.center().y - page.center().y - px(60.);
        if by.abs() < px(80.) {
            return;
        }
        wheel_at(root, cx, conversation.center(), f32::from(by));
    }
}

// 5: the page itself goes there and back: what is written in it stays.
#[test]
fn the_page_goes_to_the_panel_and_back_in_the_same_view() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, with_card(), true);
    high(&root, cx);
    let hub = hub(&root, cx, &["html.open", "html.close", "html.layout", "html.reload"]);
    let asked = open(&root, cx, &hub);
    tell(&root, cx, one_page(900.));
    tell(&root, cx, frame(1, "p1", &asked, 900.));
    click(&root, cx, "html-side");
    assert!(drawn(cx, "html-panel"));
    let there = hub();
    assert_eq!(
        (&there["type"], &there["place"], &there["layout"]),
        (&json!("html.layout"), &json!("panel"), &json!(2))
    );
    let area = bounds(cx, "html-panel-page");
    assert_eq!(there["height"], json!(f32::from(area.size.height).floor() as u32));
    assert!(there.get("range").is_none(), "{there}");
    assert!(drawn(cx, "html-beside") && !drawn(cx, PAGE) && !drawn(cx, "html-side"));
    assert!(!has_frame(&root, cx), "what is drawn in the card is not of the panel");
    tell(&root, cx, frame(2, "p1", &asked, 900.));
    assert!(!has_frame(&root, cx), "nor is one sent before the page was moved");
    tell(&root, cx, frame(3, "p1", &there, 800.));
    assert!(has_frame(&root, cx) && in_page(&root, cx));

    click(&root, cx, "html-back");
    let back = hub();
    assert_eq!(
        (&back["type"], &back["place"], &back["layout"]),
        (&json!("html.layout"), &json!("card"), &json!(3))
    );
    assert!(back.get("range").is_some(), "{back}");
    assert!(!drawn(cx, "html-panel") && !drawn(cx, "html-beside"));
    assert_eq!(bounds(cx, PAGE).size.height, px(400.));
}

// 5: in the panel, the wheel is the page's, and so are the keys.
#[test]
fn the_page_in_the_panel_scrolls_by_itself() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, with_card(), true);
    high(&root, cx);
    let hub = hub(
        &root,
        cx,
        &["html.open", "html.layout", "html.input", "html.reload", "html.theme"],
    );
    open(&root, cx, &hub);
    tell(
        &root,
        cx,
        state(
            json!([{"id": "p1", "title": "一覧", "height": 900, "themed": true}]),
            "p1",
        ),
    );
    click(&root, cx, "html-side");
    assert!(drawn(cx, "html-panel"));
    let there = hub();
    tell(
        &root,
        cx,
        frame(1, "p1", &there, there["height"].as_f64().unwrap() as f32),
    );
    wheel(&root, cx, "html-panel-page", -50.);
    // It waits for the frame the mouse's move went with.
    cx.executor().advance_clock(Duration::from_millis(100));
    cx.run_until_parked();
    let told = loop {
        let told = hub();
        if told["input"]["type"] == "wheel" {
            break told;
        }
    };
    assert_eq!(told["input"]["dy"].as_f64().map(f64::abs), Some(50.), "{told}");
    click(&root, cx, "html-reload");
    let told = loop {
        let told = hub();
        if told["type"] != "html.input" {
            break told;
        }
    };
    assert_eq!((&told["type"], &told["page"]), (&json!("html.reload"), &json!("p1")));
    click(&root, cx, "html-panel-theme");
    let told = loop {
        let told = hub();
        if told["type"] != "html.input" {
            break told;
        }
    };
    assert_eq!((&told["type"], &told["theme"]), (&json!("html.theme"), &json!("light")));
    // Wide, and beside the conversation again; closed, its page is in the card.
    click(&root, cx, "html-panel-full");
    assert!(bounds(cx, "html-panel").size.width > px(900.));
    click(&root, cx, "html-panel-beside");
    click(&root, cx, "html-panel-close");
    assert!(!drawn(cx, "html-panel") && drawn(cx, PAGE));
}

// 5, 6, 8: the panel takes only the page and its bar from the card: what the page was kept from and its source stay.
#[test]
fn what_is_told_of_a_page_stays_in_its_card_while_the_page_is_in_the_panel() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, with_card(), true);
    high(&root, cx);
    let hub = hub(&root, cx, &["html.open", "html.source.get"]);
    open(&root, cx, &hub);
    tell(&root, cx, one_page(900.));
    click(&root, cx, "html-side");
    assert!(drawn(cx, "html-panel") && drawn(cx, "html-beside") && drawn(cx, "html-under"));
    assert!(!drawn(cx, "html-blocked"), "kept from nothing");
    tell(
        &root,
        cx,
        json!({"type": "html.blocked", "view": "v1", "page": "p1", "count": 1, "targets": [{"url": "https://a.example/"}]}),
    );
    click(&root, cx, "html-blocked");
    assert!(drawn(cx, "html-blocked-target"));
    let (tile, under) = (bounds(cx, "html-tile"), bounds(cx, "html-under"));
    assert!(bounds(cx, "html-beside").bottom() <= bounds(cx, "html-blocked").top());
    assert!(bounds(cx, "html-blocked-list").bottom() <= tile.bottom() && tile.bottom() <= under.top());
    click(&root, cx, "html-show-source");
    let asked = hub();
    tell(
        &root,
        cx,
        json!({"type": "html.source", "view": "v1", "requestId": asked["requestId"], "page": "p1", "offset": 0,
            "text": "<h1>一覧</h1>"}),
    );
    assert!(drawn(cx, "html-source-text"));
    click(&root, cx, "html-copy");
    let copied = cx.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()));
    assert_eq!(copied.as_deref(), Some("<h1>一覧</h1>"));
}

// The list of a `<select>` that comes once the keys have gone to another card's page is given up, not opened beside
// that one's.
#[test]
fn only_the_page_with_the_keys_has_the_list_of_a_select_open() {
    let mut app = TestAppContext::single();
    let tickets = ["aaaaaaaaaaa0", "aaaaaaaaaaa1"];
    let text: String = tickets.iter().map(|ticket| format!("[html:{ticket}]\n\n")).collect();
    let html: Vec<Value> = tickets.iter().map(|ticket| made(ticket)).collect();
    let entries =
        json!([{"uuid": "a1", "role": "assistant", "blocks": [{"type": "text", "text": text, "html": html}]}]);
    let (root, cx) = window(&mut app, entries, true);
    high(&root, cx);
    let hub = hub(&root, cx, &["html.open", "html.select.choose"]);
    redraw(&root, cx);
    for _ in tickets {
        let asked = hub();
        assert_eq!(asked["type"], "html.open", "{asked}");
        // Each view is named as its ticket.
        let opened =
            json!({"type": "html.opened", "requestId": asked["requestId"], "machine": "m1", "view": asked["ticket"]});
        tell(&root, cx, opened);
    }
    for ticket in tickets {
        let mut told = one_page(200.);
        told["view"] = json!(ticket);
        tell(&root, cx, told);
    }
    let select = |ticket: &str, id: &str| {
        json!({"type": "html.select", "view": ticket, "page": "p1", "id": id, "list": {
            "rect": {"x": 0, "y": 0, "width": 100, "height": 30}, "options": [{"label": "延滞"}]}})
    };
    let lists = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        root.read_with(cx, |root, _| {
            let cards = root.detail_ref().unwrap().html.borrow();
            tickets.map(|ticket| {
                let key = Key {
                    entry: 0,
                    ticket: ticket.into(),
                };
                cards.get(&key).expect("the card").has_select()
            })
        })
    };
    click(&root, cx, "html-page-aaaaaaaaaaa1");
    tell(&root, cx, select(tickets[0], "late"));
    let told = hub();
    assert_eq!(
        (&told["type"], &told["view"], &told["id"]),
        (&json!("html.select.choose"), &json!(tickets[0]), &json!("late"))
    );
    assert!(told.get("selected").is_none(), "{told}");
    assert_eq!(lists(&root, cx), [false, false]);
    tell(&root, cx, select(tickets[1], "now"));
    assert_eq!(lists(&root, cx), [false, true]);
}

// 5: in a narrow window, the panel takes the conversation's place.
#[test]
fn the_panel_takes_the_place_of_the_conversation_in_a_narrow_window() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, with_card(), true);
    let hub = hub(&root, cx, &["html.open"]);
    cx.simulate_resize(size(px(500.), px(800.)));
    open(&root, cx, &hub);
    click(&root, cx, "html-side");
    assert!(drawn(cx, "html-panel") && !drawn(cx, "html-panel-full"));
    assert_eq!(bounds(cx, "html-panel").size.width, px(500.));
    click(&root, cx, "html-back-to-session");
    assert!(!drawn(cx, "html-panel") && drawn(cx, PAGE));
}

// 6, 7
#[test]
fn what_a_page_was_kept_from_is_counted_and_listed_and_opens_nothing() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, with_card(), true);
    let hub = hub(&root, cx, &["html.open"]);
    open(&root, cx, &hub);
    tell(&root, cx, one_page(200.));
    let blocked = |page: &str, count: u32, targets: Value| json!({"type": "html.blocked", "view": "v1", "page": page, "count": count, "targets": targets});
    assert!(!drawn(cx, "html-blocked"));
    tell(&root, cx, blocked("p1", 0, json!([])));
    assert!(!drawn(cx, "html-blocked"), "kept from nothing");
    tell(&root, cx, blocked("p2", 1, json!([{"url": "https://a.example/"}])));
    assert!(!drawn(cx, "html-blocked"), "another page was");
    let url = "https://cdn.example.com/[x](https://b.example)";
    tell(&root, cx, blocked("p1", 3, json!([{"url": url}])));
    assert!(drawn(cx, "html-blocked") && !drawn(cx, "html-blocked-list"));
    let says = card(&root, cx, |card| card.blocked().and_then(|blocked| blocked.says()));
    assert_eq!(says.as_deref(), Some("外への通信を 3 件止めました"));
    click(&root, cx, "html-blocked");
    assert!(drawn(cx, "html-blocked-list"));
    click(&root, cx, "html-blocked-target");
    assert_eq!(cx.opened_url(), None);
    click(&root, cx, "html-blocked");
    assert!(!drawn(cx, "html-blocked-list"));
}

// 8: the source comes in parts, and is copied whole.
#[test]
fn the_source_is_shown_and_copied_as_it_is_written() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, with_card(), true);
    let hub = hub(&root, cx, &["html.open", "html.source.get"]);
    open(&root, cx, &hub);
    tell(&root, cx, one_page(200.));
    let copied = |cx: &mut VisualTestContext| cx.update(|_, cx| cx.read_from_clipboard().and_then(|item| item.text()));
    click(&root, cx, "html-show-source");
    assert!(drawn(cx, "html-source") && !drawn(cx, "html-source-text"));
    let part = |asked: &Value, text: &str, next: Option<u64>| {
        json!({"type": "html.source", "view": "v1", "requestId": asked["requestId"], "page": "p1",
            "offset": asked["offset"], "text": text, "next": next})
    };
    let first = hub();
    assert_eq!((&first["page"], &first["offset"]), (&json!("p1"), &json!(0)));
    tell(&root, cx, part(&first, "<h1>一覧</h1>\n", Some(15)));
    click(&root, cx, "html-copy");
    assert_ne!(
        copied(cx).as_deref(),
        Some("<h1>一覧</h1>\n"),
        "not before it is all there"
    );
    let second = hub();
    assert_eq!(second["offset"], json!(15));
    tell(&root, cx, part(&second, "\t<p>&amp;</p>", None));
    assert!(drawn(cx, "html-source-text"));
    assert_eq!(copied(cx).as_deref(), Some("<h1>一覧</h1>\n\t<p>&amp;</p>"));
    let shown = card(&root, cx, |card| card.source().unwrap().rows.len());
    assert_eq!(shown, 2);
    click(&root, cx, "html-show-source");
    assert!(!drawn(cx, "html-source"));
}

// 9
#[test]
fn why_a_page_did_not_open_is_said_and_it_is_opened_again() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, with_card(), true);
    let hub = hub(&root, cx, &["html.open"]);
    redraw(&root, cx);
    let refuse = |asked: &Value, reason: &str| {
        json!({"type": "html.opened", "requestId": asked["requestId"], "machine": "m1",
            "error": "元のファイルがありません。", "reason": reason})
    };
    let asked = hub();
    tell(&root, cx, refuse(&asked, "failed"));
    assert!(drawn(cx, "html-trouble") && drawn(cx, "html-again") && !drawn(cx, "html-tile"));
    click(&root, cx, "html-again");
    assert!(!drawn(cx, "html-trouble"));
    // One whose working server went is opened as that is back, with no button.
    let asked = hub();
    tell(&root, cx, json!({"type": "machine", "machine": machine(true, false)}));
    tell(&root, cx, refuse(&asked, "offline"));
    assert!(drawn(cx, "html-trouble") && !drawn(cx, "html-again"));
    tell(&root, cx, json!({"type": "machine", "machine": machine(true, true)}));
    assert!(!drawn(cx, "html-trouble"));
    open(&root, cx, &hub);
}

// 9: a view put away while it was not used says nothing, and is opened again as it is seen.
#[test]
fn a_view_put_away_is_opened_again_with_nothing_said() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, with_card(), true);
    let hub = hub(&root, cx, &["html.open"]);
    open(&root, cx, &hub);
    tell(&root, cx, one_page(250.));
    tell(
        &root,
        cx,
        json!({"type": "html.closed", "view": "v1", "reason": "idle", "error": "しまいました。"}),
    );
    assert!(!drawn(cx, "html-trouble"));
    assert_eq!(bounds(cx, PAGE).size.height, px(250.), "as high as it was");
    let asked = hub();
    assert_eq!((&asked["type"], &asked["page"]), (&json!("html.open"), &json!("p1")));
}

// 10
#[test]
fn a_card_out_of_sight_is_sent_no_frames_and_keeps_no_image() {
    let mut app = TestAppContext::single();
    let long = "長い返答です。\n\n".repeat(80);
    let (root, cx) = window(&mut app, reply(&format!("{long}[html:{TICKET}]\n\n{long}")), true);
    let hub = hub(&root, cx, &["html.open", "html.show"]);
    find(&root, cx);
    let asked = open(&root, cx, &hub);
    tell(&root, cx, one_page(300.));
    tell(&root, cx, frame(1, "p1", &asked, 300.));
    assert!(has_frame(&root, cx));
    let conversation = bounds(cx, "conversation").center();
    wheel_at(&root, cx, conversation, 1000.);
    let told = loop {
        let told = hub();
        if told["shown"] == json!(false) {
            break told;
        }
    };
    assert_eq!((&told["type"], &told["view"]), (&json!("html.show"), &json!("v1")));
    assert!(told.get("range").is_none(), "{told}");
    assert!(!has_frame(&root, cx));
    tell(&root, cx, frame(2, "p1", &asked, 300.));
    assert!(!has_frame(&root, cx), "one on its way then is not drawn");
    wheel_at(&root, cx, conversation, -1000.);
    let told = hub();
    assert_eq!(
        (&told["shown"], &told["range"]["top"]),
        (&json!(true), &json!(0.0)),
        "{told}"
    );
    tell(&root, cx, frame(3, "p1", &asked, 300.));
    assert!(has_frame(&root, cx));
}

// 10: the window hidden, too.
#[test]
fn a_window_that_is_not_seen_is_sent_no_frames() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, with_card(), true);
    let hub = hub(&root, cx, &["html.open", "html.show"]);
    open(&root, cx, &hub);
    for seen in [false, true] {
        root.update(cx, |root, cx| root.html_window_changed(seen, 1., cx));
        let told = hub();
        assert_eq!((&told["type"], &told["shown"]), (&json!("html.show"), &json!(seen)));
    }
}

// 11
#[test]
fn a_ticket_anywhere_else_is_as_it_is_written() {
    for entries in [
        json!([{"uuid": "u1", "role": "user", "blocks": [
            {"type": "text", "text": format!("[html:{TICKET}]"), "html": [made(TICKET)]}]}]),
        reply(&format!("```\n[html:{TICKET}]\n```")),
        reply(&format!("> [html:{TICKET}]")),
        reply(&format!("これは [html:{TICKET}] です。")),
        reply("[html:000000000000]"),
    ] {
        let mut app = TestAppContext::single();
        let (_, cx) = window(&mut app, entries.clone(), true);
        assert!(drawn(cx, "conversation") && !drawn(cx, "html-card"), "{entries}");
    }
}

// 12
#[test]
fn an_older_gasho_daemon_leaves_the_ticket_as_it_is_written() {
    let mut app = TestAppContext::single();
    let (_, cx) = window(&mut app, with_card(), false);
    assert!(drawn(cx, "conversation") && !drawn(cx, "html-card"));
}

// 13: into the page and out of it, to its tabs, to the rest of it, and to the panel, by the keys alone.
#[test]
fn a_card_is_used_by_the_keyboard_alone() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, with_card(), true);
    let hub = hub(&root, cx, &["html.open", "html.input", "html.page.select"]);
    let asked = open(&root, cx, &hub);
    let pages = json!([{"id": "p1", "title": "一覧", "height": 900}, {"id": "p2", "title": "申請", "height": 200}]);
    tell(&root, cx, state(pages, "p1"));
    tell(&root, cx, frame(1, "p1", &asked, 900.));
    let stop = |part: &str| format!("session:html-1-{TICKET}-{part}");

    tab_to(&root, cx, &stop("tab-p2"));
    press_and_let_go(&root, cx, "enter");
    assert_eq!(hub()["page"], json!("p2"));
    tab_to(&root, cx, &stop("page"));
    press_and_let_go(&root, cx, "enter");
    assert!(in_page(&root, cx));
    // Tab is the page's there: the way out is Esc, which the page has as well.
    cx.simulate_keystrokes("tab");
    assert_eq!(pressed(&hub)["input"]["key"], json!("Tab"));
    assert!(in_page(&root, cx));
    cx.simulate_keystrokes("escape");
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse("escape").unwrap(),
    });
    redraw(&root, cx);
    assert_eq!(pressed(&hub)["input"]["key"], json!("Escape"));
    assert!(!in_page(&root, cx));
    assert_eq!(at(&root, cx), stop("page"));
    tab_to(&root, cx, &stop("rest"));
    press_and_let_go(&root, cx, "enter");
    assert_eq!(bounds(cx, PAGE).size.height, px(900.));
    // The keys stay where the one pressed was.
    assert_eq!(at(&root, cx), stop("rest"));
    press_and_let_go(&root, cx, "enter");
    assert_eq!(bounds(cx, PAGE).size.height, px(400.));
    assert_eq!(at(&root, cx), stop("rest"));

    tab_to(&root, cx, &stop("side"));
    press_and_let_go(&root, cx, "enter");
    redraw(&root, cx);
    assert!(
        drawn(cx, "html-panel") && in_page(&root, cx),
        "the panel's page has the keys"
    );
    cx.simulate_keystrokes("escape");
    redraw(&root, cx);
    assert!(drawn(cx, "html-panel") && !in_page(&root, cx));
    cx.simulate_keystrokes("escape");
    redraw(&root, cx);
    assert!(!drawn(cx, "html-panel") && drawn(cx, PAGE));
}

// 15: cards add up in a long conversation, and the views gasho-hub keeps do not.
#[test]
fn each_card_has_a_view_of_its_own_and_another_session_closes_them_all() {
    let mut app = TestAppContext::single();
    let tickets: Vec<String> = (0..5).map(|n| format!("aaaaaaaaaaa{n}")).collect();
    let text: String = tickets.iter().map(|ticket| format!("[html:{ticket}]\n\n")).collect();
    let html: Vec<Value> = tickets.iter().map(|ticket| made(ticket)).collect();
    let entries =
        json!([{"uuid": "a1", "role": "assistant", "blocks": [{"type": "text", "text": text, "html": html}]}]);
    let (root, cx) = window(&mut app, entries, true);
    let hub = hub(&root, cx, EVERY);
    redraw(&root, cx);
    let asked = hub();
    assert_eq!(asked["type"], "html.open");
    let opened = json!({"type": "html.opened", "requestId": asked["requestId"], "machine": "m1", "view": "v1"});
    tell(&root, cx, opened);
    let open = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        root.read_with(cx, |root, _| root.detail_ref().unwrap().html.borrow().asked())
    };
    let (views, of) = open(&root, cx);
    assert_eq!(of, 5, "each ticket is a card");
    assert!((1..=5).contains(&views), "{views} are opened, those seen alone");
    root.update(cx, |root, cx| root.open_session("m1", "s2", cx));
    redraw(&root, cx);
    let closed = loop {
        let told = hub();
        if told["type"] == "html.close" {
            break told;
        }
    };
    assert_eq!(closed["view"], "v1");
}

// What is read under a card stays where it is as the card is measured.
#[test]
fn what_is_read_under_a_card_stays_as_the_card_grows() {
    let mut app = TestAppContext::single();
    let long = "長い返答です。\n\n".repeat(80);
    let (root, cx) = window(&mut app, reply(&format!("[html:{TICKET}]\n\n{long}")), true);
    let hub = hub(&root, cx, &["html.open"]);
    find(&root, cx);
    open(&root, cx, &hub);
    let conversation = bounds(cx, "conversation").center();
    let under = bounds(cx, "html-under").bottom() - bounds(cx, "conversation").top();
    wheel_at(&root, cx, conversation, -f32::from(under) - 100.);
    let before = bounds(cx, "html-under").top();
    tell(&root, cx, one_page(390.));
    assert_eq!(bounds(cx, PAGE).size.height, px(390.));
    assert!((bounds(cx, "html-under").top() - before).abs() < px(1.));
}

// While the agent makes it, the card that is to be.
#[test]
fn html_being_made_is_said_with_its_name() {
    let mut app = TestAppContext::single();
    let entries = json!([
        {"uuid": "u1", "role": "user", "blocks": [{"type": "text", "text": "作って"}]},
        {"uuid": "a1", "role": "assistant", "blocks": [
            {"type": "tool_use", "id": "t1", "name": "mcp__gasho__html_show", "input": "{\"path\": \"guide.html\"}"}]}
    ]);
    let (root, cx) = window(&mut app, entries, true);
    let mut busy = machine(true, true);
    busy["sessions"][0]["status"] = json!("busy");
    tell(&root, cx, json!({"type": "machine", "machine": busy}));
    assert!(drawn(cx, "html-making"));
    tell(&root, cx, json!({"type": "machine", "machine": machine(true, true)}));
    assert!(!drawn(cx, "html-making"));
}
