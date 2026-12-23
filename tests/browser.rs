// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// What the IntegratedBrowser's panel is drawn from and sends (src/browser.rs), as Gasho.Hub's docs/browser.md has it:
// the numbers are those of 4rtofl/Gasho.GPUI#816's completion conditions.

// Gasho Canary's alone (docs/canary.md).
#![cfg(feature = "canary")]

use gasho_gpui::browser::input::{Button, Key, KeyAction, Modifier, MouseAction, Pace};
use gasho_gpui::browser::{
    Frames, History, Input, PageErrorKind, PageSize, PageSpace, PageWidth, Rect, Request, Status, address, recent,
};
use gasho_gpui::state::{ClientToHub, HubToClient, MachineInfo};
use serde_json::{Value, json};

fn wire(request: Request) -> Value {
    serde_json::to_value(ClientToHub::Browser(request)).unwrap()
}

fn input(input: Input) -> Value {
    serde_json::to_value(input).unwrap()
}

fn read(message: Value) -> HubToClient {
    let message: HubToClient = serde_json::from_value(message).unwrap();
    assert!(message.is_browser(), "{message:?}");
    message
}

fn mouse(action: MouseAction, x: f32) -> Input {
    Input::Mouse {
        action,
        x,
        y: 1.,
        button: None,
        clicks: None,
        modifiers: vec![],
    }
}

fn wheel(dy: f32, modifiers: Vec<Modifier>) -> Input {
    Input::Wheel {
        x: dy,
        y: 2.,
        dx: 1.,
        dy,
        modifiers,
    }
}

#[test]
fn what_is_asked_is_written_as_the_document_has_it() {
    let view = || "v1".to_owned();
    assert_eq!(
        wire(Request::Open {
            request_id: "r1".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
            width: 560,
            height: 800,
            scale: 2.,
        }),
        json!({"type": "browser.open", "requestId": "r1", "machine": "m1", "sessionId": "s1", "width": 560,
            "height": 800, "scale": 2.0})
    );
    assert_eq!(
        wire(Request::TabAdd {
            view: view(),
            url: None
        }),
        json!({"type": "browser.tab.add", "view": "v1"})
    );
    assert_eq!(
        wire(Request::History {
            view: view(),
            tab: "t1".into(),
            action: History::Reload,
        }),
        json!({"type": "browser.history", "view": "v1", "tab": "t1", "action": "reload"})
    );
    assert_eq!(
        wire(Request::PortsGet {
            view: view(),
            request_id: "r2".into(),
        }),
        json!({"type": "browser.ports.get", "view": "v1", "requestId": "r2"})
    );
    assert_eq!(
        wire(Request::Input {
            view: view(),
            tab: "t1".into(),
            input: Input::Text { text: "あ".into() },
        }),
        json!({"type": "browser.input", "view": "v1", "tab": "t1", "input": {"type": "text", "text": "あ"}})
    );
}

#[test]
fn what_is_done_in_the_page_is_written_as_the_document_has_it() {
    assert_eq!(
        input(Input::Mouse {
            action: MouseAction::Down,
            x: 1.5,
            y: 2.,
            button: Some(Button::Left),
            clicks: Some(2),
            modifiers: vec![Modifier::Shift],
        }),
        json!({"type": "mouse", "action": "down", "x": 1.5, "y": 2.0, "button": "left", "clicks": 2,
            "modifiers": ["shift"]})
    );
    assert_eq!(
        input(Input::Key {
            action: KeyAction::Down,
            key: Key::new("a", Some("a"), &[]),
            repeat: false,
            modifiers: vec![],
        }),
        json!({"type": "key", "action": "down", "key": "a", "code": "KeyA", "text": "a"})
    );
    assert_eq!(
        input(Input::Compose {
            text: "にほ".into(),
            selection_start: 2,
            selection_end: 2,
        }),
        json!({"type": "compose", "text": "にほ", "selectionStart": 2, "selectionEnd": 2})
    );
}

#[test]
fn what_is_told_of_a_view_is_read() {
    let HubToClient::BrowserState(state) = read(json!({
        "type": "browser.state", "view": "v1", "status": "ready", "tab": "t2",
        "tabs": [{"id": "t1", "url": "", "title": "", "errors": 0},
            {"id": "t2", "url": "http://localhost:3000/", "title": "", "errors": 1, "canBack": true,
                "error": {"kind": "refused", "text": "つながりません。"}}]
    })) else {
        panic!("a state");
    };
    assert_eq!(state.status, Status::Ready);
    let shown = state.shown().unwrap();
    assert!(shown.can_back && !shown.can_forward && !shown.loading);
    assert_eq!(shown.error.as_ref().unwrap().kind, PageErrorKind::Refused);

    let HubToClient::BrowserFrame(frame) = read(json!({
        "type": "browser.frame", "view": "v1", "tab": "t2", "seq": 7, "mime": "image/jpeg", "width": 1120,
        "height": 1600, "cssWidth": 560, "cssHeight": 800, "data": "c2VjcmV0"
    })) else {
        panic!("a frame");
    };
    assert_eq!((frame.seq, frame.css_width, frame.css_height), (7, 560., 800.));
    assert!(
        !format!("{frame:?}").contains("c2VjcmV0"),
        "what the page shows is in no log"
    );

    let HubToClient::BrowserPorts(ports) = read(json!({
        "type": "browser.ports", "view": "v1", "requestId": "r1", "ports": [{"port": 5173, "process": "vite"}, {"port": 80}]
    })) else {
        panic!("the ports");
    };
    assert_eq!(ports.ports[0].process.as_deref(), Some("vite"));
    for other in [
        json!({"type": "browser.opened", "requestId": "r1", "machine": "m1", "view": "v1"}),
        json!({"type": "browser.closed", "view": "v1", "error": "切れました。"}),
        json!({"type": "browser.refused", "message": "browser.input", "error": "違います。"}),
        json!({"type": "browser.focus", "view": "v1", "tab": "t1", "editable": false}),
        json!({"type": "browser.selection", "view": "v1", "requestId": "r1", "tab": "t1", "text": "a"}),
        json!({"type": "browser.data.cleared", "view": "v1", "requestId": "r1"}),
        json!({"type": "browser.select", "view": "v1", "tab": "t1", "id": "s1"}),
    ] {
        read(other);
    }
    // One this app does not know is passed over.
    let cursor: HubToClient = serde_json::from_value(json!({"type": "browser.cursor", "view": "v1"})).unwrap();
    assert_eq!(cursor, HubToClient::Unrecognized);
}

#[test]
fn a_working_server_says_whether_it_opens_a_browser() {
    let machine = |more: Value| {
        let mut machine = json!({"id": "m1", "name": "box", "connected": true});
        machine
            .as_object_mut()
            .unwrap()
            .extend(more.as_object().unwrap().clone());
        serde_json::from_value::<MachineInfo>(machine).unwrap().can_browser
    };
    assert!(machine(json!({"canBrowser": true})));
    assert!(!machine(json!({})));
}

// 1.
#[test]
fn an_address_typed_short_is_made_whole() {
    for (typed, address) in [
        ("5173", "http://localhost:5173/"),
        (":5173/items?a=1", "http://localhost:5173/items?a=1"),
        ("localhost:3000", "http://localhost:3000/"),
        ("app.localhost:3000/a", "http://app.localhost:3000/a"),
        ("127.0.0.1:8080", "http://127.0.0.1:8080/"),
        ("[::1]:8080", "http://[::1]:8080/"),
        ("devbox:3000", "http://devbox:3000/"),
        ("example.com", "https://example.com/"),
        (" example.com:8443/a ", "https://example.com:8443/a"),
        ("http://example.com/#top", "http://example.com/#top"),
        (
            "localhost:3000/?to=http://a.example",
            "http://localhost:3000/?to=http://a.example",
        ),
    ] {
        assert_eq!(address::read(typed).as_deref(), Ok(address), "{typed}");
    }
    for refused in [
        "",
        "0",
        "99999",
        "a b",
        "javascript:alert(1)",
        "file:///etc/passwd",
        "about:blank",
        "data:text/html,a",
    ] {
        assert!(address::read(refused).is_err(), "{refused}");
    }
    assert!(address::read(&format!("example.com/{}", "a".repeat(8192))).is_err());
}

#[test]
fn an_address_shows_its_host_apart_from_the_rest() {
    let parts = |address| {
        let (host, rest) = address::parts(address);
        format!("{host} {rest}")
    };
    assert_eq!(parts("http://localhost:3000/"), "localhost:3000 ");
    assert_eq!(parts("https://example.com/items/3?a=1#b"), "example.com /items/3?a=1#b");
    // Not whom it signs in as, which would read as the host.
    assert_eq!(parts("https://example.com@evil.example/"), "evil.example ");
}

// 2 and 12.
#[test]
fn a_press_is_where_it_is_in_the_page_whatever_the_panel_s_width_and_the_screen_s_scale() {
    // As near as f32 has it.
    let near = |found: (f32, f32), at: (f32, f32)| {
        assert!(
            (found.0 - at.0).abs() < 0.001 && (found.1 - at.1).abs() < 0.001,
            "{found:?} is not at {at:?}"
        );
    };
    // As large as the panel: a CSS px is one of the window's, however many pixels the image has.
    let same = PageSpace::fit((800., 85.), (560., 700.), (560., 700.)).unwrap();
    near(same.to_page((900., 185.)), (100., 100.));
    // The panel has narrowed since the page was laid out.
    let shrunk = PageSpace::fit((800., 85.), (280., 700.), (560., 700.)).unwrap();
    assert_eq!(shrunk.size, (280., 350.));
    near(shrunk.to_page((900., 185.)), (200., 200.));
    // A page 768 wide in a panel of 384.
    let tablet = PageSpace::fit((800., 85.), (384., 600.), (768., 1200.)).unwrap();
    near(tablet.to_page((992., 385.)), (384., 600.));
    near(tablet.to_window((384., 600.)), (992., 385.));
    assert_eq!(
        tablet.rect_to_window(Rect {
            x: 10.,
            y: 20.,
            width: 100.,
            height: 40.,
        }),
        Rect {
            x: 805.,
            y: 95.,
            width: 50.,
            height: 20.,
        }
    );
    // Narrower than its place, it is in the middle of it.
    let phone = PageSpace::fit((0., 0.), (600., 800.), (390., 800.)).unwrap();
    assert_eq!(phone.origin, (105., 0.));
    assert!(phone.holds((105., 0.)) && !phone.holds((104., 0.)) && !phone.holds((495., 0.)));
}

#[test]
fn the_page_is_asked_for_as_large_and_as_fine_as_it_is_drawn() {
    let of = |area, page, scale| {
        let size = PageSize::of(area, page, scale);
        (size.width, size.height, size.scale)
    };
    assert_eq!(of((560.7, 700.2), PageWidth::Panel, 2.), (560, 700, 2.));
    assert_eq!(of((40., 9000.), PageWidth::Panel, 1.25), (100, 4096, 1.25));
    // 408 less the margins is half of 768.
    assert_eq!(of((408., 624.), PageWidth::Tablet, 3.), (768, 1200, 1.5));
    assert_eq!(of((600., 624.), PageWidth::Phone, 1.), (390, 600, 1.));
}

// 6.
#[test]
fn a_frame_that_comes_late_is_not_drawn_over_a_newer_one() {
    let mut frames = Frames::default();
    assert!(frames.take(2, "t1", Some("t1")));
    assert!(!frames.take(1, "t1", Some("t1")), "an older one");
    assert!(!frames.take(2, "t1", Some("t1")));
    assert!(!frames.take(3, "t1", Some("t2")), "of a tab left");
    assert!(frames.take(4, "t2", Some("t2")));
    assert!(!frames.take(5, "t2", None));
}

#[test]
fn the_mouse_and_the_wheel_go_once_a_frame_in_their_order() {
    let mut pace = Pace::default();
    let first = mouse(MouseAction::Move, 1.);
    assert!(pace.push(first.clone()) == vec![first], "the first at once");
    assert!(pace.running());
    assert!(pace.push(mouse(MouseAction::Move, 2.)).is_empty());
    assert!(pace.push(wheel(3., vec![])).is_empty());
    assert!(pace.push(wheel(4., vec![])).is_empty());
    assert!(pace.push(mouse(MouseAction::Move, 5.)).is_empty());
    let Input::Wheel { x, y, modifiers, .. } = wheel(4., vec![]) else {
        unreachable!()
    };
    let turned = Input::Wheel {
        x,
        y,
        dx: 2.,
        dy: 7.,
        modifiers,
    };
    assert!(pace.tick() == vec![mouse(MouseAction::Move, 5.), turned]);
    // What is no move does not wait, and does not overtake those that do.
    assert!(pace.push(mouse(MouseAction::Move, 6.)).is_empty());
    let down = mouse(MouseAction::Down, 6.);
    assert!(pace.push(down.clone()) == vec![mouse(MouseAction::Move, 6.), down]);
    assert!(pace.tick().is_empty() && !pace.running());
    let next = wheel(1., vec![Modifier::Ctrl]);
    assert!(pace.push(next.clone()) == vec![next]);
}

// 4.
#[test]
fn a_key_is_named_as_the_dom_names_it() {
    let key = |name, typed, modifiers: &[Modifier]| {
        let Key { key, code, text } = Key::new(name, typed, modifiers);
        (key, code, text.unwrap_or_default())
    };
    let is = |key: &str, code: &str, text: &str| (key.to_owned(), code.to_owned(), text.to_owned());
    assert_eq!(key("a", Some("a"), &[]), is("a", "KeyA", "a"));
    assert_eq!(key("a", Some("A"), &[Modifier::Shift]), is("A", "KeyA", "A"));
    assert_eq!(key("!", Some("!"), &[]), is("!", "Digit1", "!"));
    assert_eq!(key("enter", None, &[]), is("Enter", "Enter", "\r"));
    assert_eq!(key("space", Some(" "), &[]), is(" ", "Space", " "));
    assert_eq!(key("left", None, &[]), is("ArrowLeft", "ArrowLeft", ""));
    assert_eq!(key("f5", None, &[]), is("F5", "F5", ""));
    assert_eq!(key("f", Some("f"), &[]), is("f", "KeyF", "f"));
    // They type nothing with these held.
    assert_eq!(key("a", Some("a"), &[Modifier::Ctrl]), is("a", "KeyA", ""));
    assert_eq!(key("a", Some("\u{1}"), &[Modifier::Ctrl]), is("a", "KeyA", ""));
    assert_eq!(key("a", Some("a"), &[Modifier::Alt]), is("a", "KeyA", ""));
    // A Mac's Option gives a character of its own.
    assert_eq!(key("a", Some("å"), &[Modifier::Alt]), is("å", "KeyA", "å"));
    assert_eq!(key("é", Some("é"), &[]), is("é", "Unidentified", "é"));
}

// 11.
#[test]
fn a_recent_page_keeps_nothing_after_its_path() {
    let mut list = vec![];
    assert!(recent::remember(
        &mut list,
        "m1",
        "https://me:pass@example.com/a?token=1#b",
        "A"
    ));
    assert_eq!(list[0].url, "https://example.com/a");
    assert!(!recent::remember(&mut list, "m1", "https://example.com/a?token=2", "A"));
    assert!(recent::remember(&mut list, "m1", "http://localhost:3000/", ""));
    assert!(recent::remember(&mut list, "m2", "https://example.com/a", "A"));
    assert!(recent::remember(&mut list, "m1", "https://example.com/a", "B"));
    let of = |list: &[recent::Recent], machine: &str| -> Vec<String> {
        (list.iter().filter(|r| r.machine == machine))
            .map(|r| format!("{} {}", r.url, r.title))
            .collect()
    };
    assert_eq!(of(&list, "m1"), ["https://example.com/a B", "http://localhost:3000/ "]);
    assert!(!recent::remember(&mut list, "m1", "", ""));
    assert!(!recent::remember(&mut list, "m1", "data:text/plain,a", ""));
    for n in 0..20 {
        recent::remember(&mut list, "m1", &format!("http://localhost:3000/{n}"), "");
    }
    assert_eq!(of(&list, "m1").len(), 10);
    assert_eq!(of(&list, "m1")[0], "http://localhost:3000/19 ");
    assert_eq!(of(&list, "m2").len(), 1);
}

#[test]
fn the_recent_pages_are_kept_beside_the_settings() {
    let dir = std::env::temp_dir().join(format!("gasho-gpui-recent-{}", std::process::id()));
    let path = recent::path(&dir.join("gpui-canary.json"));
    assert_eq!(path, dir.join("gpui-canary-browser.json"));
    assert!(recent::load(&path).is_empty());
    let mut list = vec![];
    recent::remember(&mut list, "m1", "http://localhost:3000/", "A");
    recent::save(&path, &list).unwrap();
    assert_eq!(recent::load(&path), list);
    std::fs::remove_dir_all(&dir).unwrap();
}
