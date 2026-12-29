// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

// What the HTML in a reply is drawn from and asked by (crates/core/src/html.rs), as Gasho.Hub's docs/reply-html.md has
// it: the numbers are those of 4rtofl/Gasho.GPUI#914's completion conditions.

// Gasho Canary's alone (docs/canary.md).
#![cfg(feature = "canary")]

use gasho_gpui_core::browser::{Input, Rect};
use gasho_gpui_core::html::{
    CAP, Kept, Layout, MAX_VIEWS, Part, Place, Range, Reason, Request, Theme, is_enough, is_show_tool, parts, range,
    shown_height, shown_path, source, to_close,
};
use gasho_gpui_core::markdown::{Block, Html, Inline, parse};
use gasho_gpui_core::state::{ClientToHub, HubToClient, MachineInfo, ReplyPage, TranscriptBlock};
use serde_json::{Value, json};

const TICKET: &str = "k3v9x0q27mwd";

fn wire(request: Request) -> Value {
    serde_json::to_value(ClientToHub::Html(request)).unwrap()
}

fn read(message: Value) -> HubToClient {
    let message: HubToClient = serde_json::from_value(message).unwrap();
    assert!(message.is_html() && !message.is_browser(), "{message:?}");
    message
}

fn layout() -> Layout {
    Layout::new(Place::Card, (700.4, CAP), 2.)
}

// 1
#[test]
fn what_is_asked_is_written_as_the_document_has_it() {
    let view = || "v1".to_owned();
    let page = || "p1".to_owned();
    let seen = Range { top: 0., height: 400. };
    assert_eq!(
        wire(Request::Open {
            request_id: "r1".into(),
            machine: "m1".into(),
            session_id: "s1".into(),
            ticket: TICKET.into(),
            page: None,
            theme: Theme::Dark,
            layout: Layout {
                range: Some(seen),
                ..layout()
            },
        }),
        json!({"type": "html.open", "requestId": "r1", "machine": "m1", "sessionId": "s1", "ticket": TICKET,
            "theme": "dark", "layout": 1, "place": "card", "width": 700, "height": 400, "scale": 2.0,
            "range": {"top": 0.0, "height": 400.0}})
    );
    assert_eq!(
        wire(Request::Layout {
            view: view(),
            layout: Layout {
                layout: 2,
                place: Place::Panel,
                ..layout()
            },
        }),
        json!({"type": "html.layout", "view": "v1", "layout": 2, "place": "panel", "width": 700, "height": 400,
            "scale": 2.0})
    );
    assert_eq!(
        wire(Request::Show {
            view: view(),
            shown: false,
            range: None,
        }),
        json!({"type": "html.show", "view": "v1", "shown": false})
    );
    assert_eq!(
        wire(Request::Input {
            view: view(),
            page: page(),
            input: Input::Text { text: "あ".into() },
        }),
        json!({"type": "html.input", "view": "v1", "page": "p1", "input": {"type": "text", "text": "あ"}})
    );
    assert_eq!(
        wire(Request::SelectChoose {
            view: view(),
            page: page(),
            id: "l1".into(),
            selected: None,
        }),
        json!({"type": "html.select.choose", "view": "v1", "page": "p1", "id": "l1"})
    );
    assert_eq!(
        wire(Request::SourceGet {
            view: view(),
            request_id: "r2".into(),
            page: page(),
            offset: 0,
        }),
        json!({"type": "html.source.get", "view": "v1", "requestId": "r2", "page": "p1", "offset": 0})
    );
    for (request, written) in [
        (
            Request::Close { view: view() },
            json!({"type": "html.close", "view": "v1"}),
        ),
        (
            Request::PageSelect {
                view: view(),
                page: page(),
            },
            json!({"type": "html.page.select", "view": "v1", "page": "p1"}),
        ),
        (
            Request::Reload {
                view: view(),
                page: page(),
            },
            json!({"type": "html.reload", "view": "v1", "page": "p1"}),
        ),
        (
            Request::Theme {
                view: view(),
                theme: Theme::Dark.other(),
            },
            json!({"type": "html.theme", "view": "v1", "theme": "light"}),
        ),
        (
            Request::FrameAck { view: view(), seq: 7 },
            json!({"type": "html.frame.ack", "view": "v1", "seq": 7}),
        ),
        (
            Request::SelectionGet {
                view: view(),
                request_id: "r3".into(),
                page: page(),
            },
            json!({"type": "html.selection.get", "view": "v1", "requestId": "r3", "page": "p1"}),
        ),
    ] {
        assert_eq!(wire(request), written);
    }
}

// 1: gasho-hub refuses a view smaller or finer than it takes.
#[test]
fn a_view_is_asked_for_no_smaller_nor_larger_than_gasho_hub_takes() {
    let small = Layout::new(Place::Card, (12., CAP), 0.5);
    assert_eq!((small.width, small.height, small.scale), (100, 400, 1.));
    let large = Layout::new(Place::Panel, (5000., 9000.), 8.);
    assert_eq!((large.width, large.height, large.scale), (4096, 4096, 4.));
}

// 2, 6, 9
#[test]
fn what_gasho_hub_tells_is_read() {
    let HubToClient::HtmlOpened(opened) = read(json!({"type": "html.opened", "requestId": "r1", "machine": "m1",
        "error": "この working server はオフラインです。", "reason": "offline"}))
    else {
        panic!()
    };
    assert_eq!((opened.view, opened.reason), (None, Some(Reason::Offline)));
    let HubToClient::HtmlState(state) = read(json!({"type": "html.state", "view": "v1", "status": "ready",
    "path": "guide/", "page": "p2", "pages": [
        {"id": "p1", "title": "計算", "file": "views/01.html", "height": 1200.5, "cut": true, "themed": true},
        {"id": "p2", "title": "クイズ", "loading": true, "error": {"kind": "crashed", "text": "落ちました。"}}
    ]})) else {
        panic!()
    };
    assert_eq!((state.page.as_str(), state.path.as_str()), ("p2", "guide/"));
    assert_eq!(
        (state.pages[0].height, state.pages[0].cut, state.pages[0].themed),
        (Some(1200.5), true, true)
    );
    assert_eq!(state.pages[1].height, None);
    assert_eq!(state.pages[1].error.as_ref().unwrap().text, "落ちました。");
    let HubToClient::HtmlFrame(frame) = read(json!({"type": "html.frame", "view": "v1", "page": "p1", "layout": 3,
        "seq": 9, "mime": "image/png", "width": 1400, "height": 1200, "top": 1200, "cssWidth": 700, "cssHeight": 600,
        "data": "AA=="}))
    else {
        panic!()
    };
    assert_eq!(
        (frame.layout, frame.top, frame.css_width, frame.css_height),
        (3, 1200., 700., 600.)
    );
    assert!(!format!("{frame:?}").contains("AA=="), "no log keeps what a page shows");
    let blocked = |count: u32| {
        let told = read(
            json!({"type": "html.blocked", "view": "v1", "page": "p1", "count": count, "targets": [
            {"kind": "connect", "url": "https://example.com/?key=secret"}, {"kind": "new", "url": "b"}]}),
        );
        let HubToClient::HtmlBlocked(blocked) = told else {
            panic!()
        };
        assert!(!format!("{blocked:?}").contains("secret"));
        assert_eq!(blocked.targets[0].url, "https://example.com/?key=secret");
        blocked.says()
    };
    assert_eq!(blocked(0), None);
    assert_eq!(blocked(2).unwrap(), "外への通信を 2 件止めました");
    assert_eq!(blocked(10_000).unwrap(), "外への通信を 10,000 件以上止めました");
    let HubToClient::HtmlReveal(reveal) = read(json!({"type": "html.reveal", "view": "v1", "page": "p1",
        "rect": {"x": 0, "y": 900, "width": 10, "height": 20}}))
    else {
        panic!()
    };
    assert_eq!(
        reveal.rect,
        Rect {
            x: 0.,
            y: 900.,
            width: 10.,
            height: 20.
        }
    );
    for (reason, as_read) in [
        ("idle", Reason::Idle),
        ("noTicket", Reason::Other),
        ("later", Reason::Other),
    ] {
        let told = read(json!({"type": "html.closed", "view": "v1", "reason": reason, "error": "終わりました。"}));
        assert!(matches!(told, HubToClient::HtmlClosed(closed) if closed.reason == as_read));
    }
    for other in [
        json!({"type": "html.focus", "view": "v1", "page": "p1", "editable": false}),
        json!({"type": "html.selection", "view": "v1", "requestId": "r", "page": "p1", "text": "x"}),
        json!({"type": "html.select", "view": "v1", "page": "p1", "id": "l1"}),
        json!({"type": "html.source", "view": "v1", "requestId": "r", "page": "p1", "offset": 0, "size": 1, "text": "x"}),
        json!({"type": "html.refused", "message": "html.reload", "error": "このページはありません。"}),
    ] {
        read(other);
    }
}

// 12: neither an older gasho-daemon nor an older gasho-hub tells of it.
#[test]
fn an_older_gasho_daemon_has_no_html() {
    let machine = |more: Value| -> MachineInfo {
        serde_json::from_value(json!({"id": "m1", "name": "box", "connected": true, "canHtml": more})).unwrap()
    };
    assert!(machine(json!(true)).can_html);
    assert!(!machine(json!(null)).can_html);
    let older: MachineInfo = serde_json::from_value(json!({"id": "m1", "name": "box", "connected": true})).unwrap();
    assert!(!older.can_html && !older.can_launch_html);
    let text = |more: Value| -> TranscriptBlock {
        let mut block = json!({"type": "text", "text": "x"});
        (block.as_object_mut().unwrap()).extend(more.as_object().unwrap().clone());
        serde_json::from_value(block).unwrap()
    };
    let html = |block: TranscriptBlock| match block {
        TranscriptBlock::Text { html, .. } => html,
        _ => panic!(),
    };
    assert!(html(text(json!({}))).is_empty());
    let given = html(text(json!({"html": [
        {"ticket": TICKET, "path": "docs/loan.html", "pages": [{"id": "p1", "title": "計算"}]}]})));
    assert_eq!(
        (given[0].ticket.as_str(), given[0].path.as_str()),
        (TICKET, "docs/loan.html")
    );
    assert_eq!(
        given[0].pages,
        [ReplyPage {
            id: "p1".into(),
            title: "計算".into()
        }]
    );
}

/// The parts of the paragraphs of `text` that have cards, whose tickets are [`TICKET`] alone, once.
fn cut(text: &str) -> Vec<Part> {
    let mut left = Some(0);
    let mut card = |ticket: &str| left.take_if(|_| ticket == TICKET);
    (parse(text, Html::Skip).iter())
        .filter_map(|block| match block {
            Block::Paragraph(spans) => parts(spans, &mut card),
            _ => None,
        })
        .flatten()
        .collect()
}

// 1, 11
#[test]
fn a_line_that_is_a_ticket_given_with_the_text_is_a_card() {
    let said = |text: &str| Part::Text(vec![Inline::Text(text.into())]);
    let line = format!("[html:{TICKET}]");
    assert_eq!(cut(&line), [Part::Card(0)]);
    assert_eq!(cut(&format!("前\n\n  {line}  \n\n後")), [Part::Card(0)]);
    assert_eq!(
        cut(&format!("前\n{line}\n後")),
        [said("前"), Part::Card(0), said("後")],
        "between the lines of a paragraph"
    );
    // The second of the same ticket is as it is written.
    assert_eq!(cut(&format!("{line}\n{line}")), [Part::Card(0), said(&line)]);
}

// 11
#[test]
fn what_only_looks_like_a_ticket_is_text() {
    for text in [
        format!("```\n[html:{TICKET}]\n```"),
        format!("~~~\n[html:{TICKET}]\n~~~"),
        format!("    [html:{TICKET}]"),
        format!("> [html:{TICKET}]"),
        format!("- [html:{TICKET}]"),
        format!("`[html:{TICKET}]`"),
        format!("**[html:{TICKET}]**"),
        format!("これ [html:{TICKET}]"),
        format!("[html:{TICKET}] です"),
        format!("[html:{}]", TICKET.to_uppercase()),
        format!("[html:{}]", &TICKET[1..]),
        // Of no HTML the text came with.
        "[html:aaaaaaaaaaaa]".to_owned(),
    ] {
        assert_eq!(cut(&text), [], "{text}");
    }
}

// 3
#[test]
fn a_page_much_taller_than_a_card_is_cut_until_it_is_opened() {
    assert_eq!(shown_height(200., false), 200.);
    assert_eq!(shown_height(480., false), 480., "a little taller, it is all there");
    assert_eq!(shown_height(481., false), 400.);
    assert_eq!(shown_height(481., true), 481.);
    assert_eq!(shown_height(20_000., true), 20_000.);
}

// 10
#[test]
fn what_is_asked_for_is_what_is_seen_and_half_as_much_around_it() {
    let seen = |top, bottom, height| range((top, bottom), height).map(|range| (range.top, range.height));
    assert_eq!(seen(1200., 1800., 3000.), Some((900., 1200.)));
    assert_eq!(seen(0., 400., 400.), Some((0., 400.)), "no more than the card shows");
    assert_eq!(seen(-300., 200., 3000.), Some((0., 300.)));
    assert_eq!(seen(-300., 0., 3000.), None, "under the window");
    assert_eq!(seen(3000., 3400., 3000.), None, "over it");
    let told = range((1200., 1800.), 3000.).unwrap();
    assert!(is_enough(told, (1200., 1800.), 3000.));
    assert!(is_enough(told, (1300., 1900.), 3000.), "a little further");
    assert!(!is_enough(told, (1500., 2100.), 3000.));
    let whole = range((0., 400.), 400.).unwrap();
    assert!(is_enough(whole, (0., 400.), 400.));
    assert!(!is_enough(whole, (0., 600.), 3000.), "it was opened");
}

// 15
#[test]
fn the_views_unseen_the_longest_and_unused_are_closed_first() {
    let kept = |held, used, seen_at| Kept { held, used, seen_at };
    assert_eq!(
        to_close(&[kept(false, false, 1); 3]),
        Vec::<usize>::new(),
        "there is room"
    );
    let mut views = vec![kept(true, false, 9); MAX_VIEWS - 3];
    views.extend([kept(false, true, 1), kept(false, false, 5), kept(false, false, 3)]);
    assert_eq!(to_close(&views), [MAX_VIEWS - 1]);
    views.push(kept(true, false, 9));
    assert_eq!(to_close(&views), [MAX_VIEWS - 1, MAX_VIEWS - 2]);
    assert_eq!(to_close(&[kept(true, false, 9); MAX_VIEWS + 1]), Vec::<usize>::new());
}

// 8
#[test]
fn the_source_is_shown_as_its_characters_in_their_order() {
    let long = "あ".repeat(450);
    let text = format!("<p>\r\n\n{long}\n</p>");
    let rows: Vec<&str> = source::rows(&text).into_iter().map(|row| &text[row]).collect();
    assert_eq!(rows[..2], ["<p>", ""]);
    assert_eq!(
        rows[2..5].iter().map(|row| row.chars().count()).collect::<Vec<_>>(),
        [200, 200, 50]
    );
    assert_eq!(rows[5..], ["</p>"]);
    assert_eq!(source::shown("a\u{202e}b\tc"), "a[U+202E]b    c");
}

#[test]
fn the_call_that_puts_html_in_a_reply_is_known_by_its_name() {
    for name in ["mcp__gasho__html_show", "gasho/html_show", "html_show"] {
        assert!(is_show_tool(name), "{name}");
    }
    for name in ["mcp__gasho__xhtml_show", "mcp__gasho__html_shown", "Bash"] {
        assert!(!is_show_tool(name), "{name}");
    }
    assert_eq!(shown_path(r#"{"path":"guide.html"}"#).as_deref(), Some("guide.html"));
    assert_eq!(shown_path(r#"{"path":"gui"#), None, "not all of it is there yet");
}
