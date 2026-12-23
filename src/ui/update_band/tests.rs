// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The band in a window: what it says, and that nothing is downloaded before its button is pressed, nor twice.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use gasho_gpui::self_update::feed::Archive;
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};

use super::super::accounts::unified::Provider;
use super::super::dialogs::{AccountAdd, Dialog, account_add::Added};
use super::super::parts::window_for_test;
use super::super::tab_stops::session_tests::{redraw, tab_to};
use super::super::tests::root_for_test;
use super::super::{API_KEY, API_MODEL, API_NAME, API_TOKENS, API_URL, Answer, Pressed};
use super::*;

const NEW: &str = "999.0.0";

/// A server that answers 404 to everything, and what it was asked for.
fn no_releases() -> (Feed, Arc<Mutex<Vec<String>>>) {
    releases(None)
}

/// A server that answers `archive` to everything, else 404, and what it was asked for.
fn releases(archive: Option<Vec<u8>>) -> (Feed, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let feed = Feed::at(&format!("http://{}", listener.local_addr().unwrap()));
    let asked = Arc::new(Mutex::new(Vec::new()));
    let seen = asked.clone();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut lines = BufReader::new(&stream).lines().map_while(Result::ok);
            let first = lines.next().unwrap_or_default();
            lines.take_while(|line| !line.is_empty()).for_each(drop);
            seen.lock().unwrap().push(first);
            let status = if archive.is_some() { 200 } else { 404 };
            let body = archive.as_deref().unwrap_or_default();
            let head = format!(
                "HTTP/1.1 {status} X\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                body.len()
            );
            stream
                .write_all(head.as_bytes())
                .and_then(|()| stream.write_all(body))
                .ok();
        }
    });
    (feed, asked)
}

/// The app in a folder of its own.
fn place(name: &str) -> Place {
    let dir: PathBuf = std::env::temp_dir().join(format!("gasho-update-band-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("gasho-gpui"), "as it was").unwrap();
    Place::of(&dir.join("gasho-gpui"))
}

fn offer(how: Option<How>) -> Offer {
    Offer {
        version: Version::parse(NEW).unwrap(),
        how: how.unwrap_or(How::Replace(Archive {
            file: "a.zip".into(),
            sha256: "a".repeat(64),
            size: 1,
        })),
    }
}

fn window(app: &mut TestAppContext, updates: Updates) -> (Entity<Root>, &mut VisualTestContext) {
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        root.updates = updates;
        root
    });
    cx.update(|window, _| window.activate_window());
    cx.simulate_resize(size(px(1200.), px(900.)));
    redraw(&root, cx);
    (root, cx)
}

fn click(root: &Entity<Root>, cx: &mut VisualTestContext, id: &'static str) {
    let there = cx.debug_bounds(id).unwrap_or_else(|| panic!("{id} is drawn"));
    cx.simulate_click(there.center(), Modifiers::none());
    redraw(root, cx);
}

fn state(root: &Entity<Root>, cx: &VisualTestContext) -> &'static str {
    root.read_with(cx, |root, _| root.update_state())
}

#[test]
fn the_band_tells_of_a_newer_version_and_nothing_is_downloaded_until_its_button_is_pressed() {
    let (feed, asked) = no_releases();
    let place = place("pressed");
    let mut app = TestAppContext::single();
    app.executor().allow_parking();
    let (root, cx) = window(&mut app, Updates::new(Some(feed), Some(place.clone()), None));
    assert!(cx.debug_bounds("update").is_none());

    root.update(cx, |root, cx| root.update_found(offer(None), cx));
    redraw(&root, cx);
    assert!(cx.debug_bounds("update-text").is_some());
    assert_eq!(state(&root, cx), "offered");
    assert!(asked.lock().unwrap().is_empty());
    assert!(!place.work().exists());

    // Pressed twice before it is drawn again: one update, whose failure is told, with this version as it was.
    root.update_in(cx, |root, window, cx| {
        root.start_update(window, cx);
        root.start_update(window, cx);
        assert_eq!(root.update_state(), "working");
    });
    redraw(&root, cx);
    assert_eq!(state(&root, cx), "failed");
    assert_eq!(*asked.lock().unwrap(), [format!("GET /{NEW}/a.zip HTTP/1.1")]);
    assert_eq!(std::fs::read(&place.target).unwrap(), b"as it was");

    // The same button tries again.
    click(&root, cx, "update-start");
    assert_eq!(asked.lock().unwrap().len(), 2);
    assert_eq!(state(&root, cx), "failed");
}

#[test]
fn a_version_whose_band_was_closed_is_not_told_of_again_but_the_next_is() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, Updates::default());
    root.update(cx, |root, cx| root.update_found(offer(None), cx));
    redraw(&root, cx);
    click(&root, cx, "update-close");
    assert_eq!(state(&root, cx), "quiet");
    assert!(cx.debug_bounds("update").is_none());
    root.update(cx, |root, cx| root.update_found(offer(None), cx));
    assert_eq!(state(&root, cx), "quiet");
    let next = Offer {
        version: Version::parse("999.0.1").unwrap(),
        ..offer(None)
    };
    root.update(cx, |root, cx| root.update_found(next, cx));
    assert_eq!(state(&root, cx), "offered");
}

#[test]
fn an_app_that_cannot_replace_itself_has_the_release_to_open_and_says_how() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, Updates::default());
    root.update(cx, |root, cx| {
        root.update_found(offer(Some(How::ByHand(ByHand::Elsewhere))), cx);
    });
    redraw(&root, cx);
    assert!(cx.debug_bounds("update-start").is_none());
    click(&root, cx, "update-release");
    let version = Version::parse(NEW).unwrap();
    assert_eq!(cx.opened_url(), Some(feed::page(version)));
    assert!(by_hand_text(version, ByHand::Elsewhere).contains("入れたときと同じ方法"));
    assert!(by_hand_text(version, ByHand::Translocated).contains("アプリケーションフォルダに移して"));
}

#[test]
fn the_version_before_says_that_it_is_there_again() {
    let back = |was_put| Back {
        version: NEW.into(),
        was_put,
    };
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, Updates::new(None, None, Some(back(true))));
    assert_eq!(state(&root, cx), "back");
    assert!(cx.debug_bounds("update-release").is_some());
    // The version that did not start is not offered at once.
    root.update(cx, |root, cx| root.update_found(offer(None), cx));
    assert_eq!(state(&root, cx), "back");
    assert!(back_text(&back(true)).contains("起動しなかった"));
    assert!(back_text(&back(false)).contains("置き換えられなかった"));
}

#[test]
fn the_band_s_buttons_are_come_to_by_tab_and_pressed_by_enter() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, Updates::default());
    root.update(cx, |root, cx| root.update_found(offer(None), cx));
    redraw(&root, cx);
    tab_to(&root, cx, "updates:update-close");
    cx.simulate_keystrokes("enter");
    assert_eq!(state(&root, cx), "quiet");
}

/// A new version that says which app it is, and does nothing else.
fn new_version() -> Vec<u8> {
    let script = format!(
        "#!/bin/sh\necho '{{\"app\":\"{}\",\"version\":\"{NEW}\"}}'\n",
        edition::APP_ID
    );
    let gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    let mut tar = tar::Builder::new(gz);
    let mut header = tar::Header::new_gnu();
    header.set_size(script.len() as u64);
    header.set_mode(0o755);
    tar.append_data(&mut header, "gasho-gpui", script.as_bytes()).unwrap();
    tar.into_inner().unwrap().finish().unwrap()
}

// What is written is asked about once the new version is ready: the app is as it was until the person says to go on.
#[test]
fn an_update_waits_for_the_person_while_something_is_written() {
    use sha2::{Digest, Sha256};

    let archive = new_version();
    let how = How::Replace(Archive {
        file: "a.tar.gz".into(),
        sha256: Sha256::digest(&archive).iter().map(|b| format!("{b:02x}")).collect(),
        size: archive.len() as u64,
    });
    let (feed, _) = releases(Some(archive));
    let place = place("written");
    let mut app = TestAppContext::single();
    app.executor().allow_parking();
    let (root, cx) = window(&mut app, Updates::new(Some(feed), Some(place.clone()), None));
    root.update(cx, |root, cx| {
        root.inputs[INPUT].update(cx, |input, cx| input.set_text("書きかけ", cx));
        root.update_found(offer(Some(how)), cx);
    });
    redraw(&root, cx);
    click(&root, cx, "update-start");
    assert_eq!(state(&root, cx), "waiting");
    assert!(cx.debug_bounds("update-leave").is_some());
    assert_eq!(std::fs::read(&place.target).unwrap(), b"as it was");
    // Given up: what was downloaded goes, and the text stays.
    click(&root, cx, "update-close");
    assert_eq!(state(&root, cx), "quiet");
    assert_eq!(std::fs::read_dir(place.work()).unwrap().count(), 2, "the two locks");
    assert!(root.read_with(cx, |root, cx| root.something_written(cx)));
}

#[test]
fn what_is_written_and_not_sent_is_seen() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, Updates::default());
    assert!(!root.read_with(cx, |root, cx| root.something_written(cx)));
    root.update(cx, |root, cx| {
        root.inputs[INPUT].update(cx, |input, cx| input.set_text("書きかけ", cx));
    });
    assert!(root.read_with(cx, |root, cx| root.something_written(cx)));
}

fn written(root: &Entity<Root>, cx: &VisualTestContext) -> bool {
    root.read_with(cx, |root, cx| root.something_written(cx))
}

/// The open session asks `request`, whose card has one field to write in.
fn ask(root: &Entity<Root>, cx: &mut VisualTestContext, request: &Value) {
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            panic!("expected connected screen");
        };
        live.machines.list = serde_json::from_value(json!([{
            "id": "m1", "name": "box", "connected": true,
            "sessions": [{
                "sessionId": "s1", "cwd": "/repo", "managed": true, "status": "waiting",
                "permissionRequests": [request]
            }]
        }]))
        .unwrap();
        root.sync_forms(cx);
    });
    redraw(root, cx);
}

/// What is written in the card of `request` is asked about until it is taken; nothing is while its field is empty.
fn the_card_s_field_is_seen(request: &Value) {
    let id = request["id"].as_str().unwrap();
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, Updates::default());
    ask(&root, cx, request);
    assert!(!written(&root, cx), "nothing is written yet");

    let field = root.read_with(cx, |root, _| {
        root.form(id).expect("the card has a form").fields[0].clone()
    });
    let mut write = |text: &str| {
        field.update(cx, |field, cx| field.set_text(text, cx));
        redraw(&root, cx);
        written(&root, cx)
    };
    assert!(write("書きかけ"));
    assert!(!write(" \n"), "only spaces");
    assert!(write("書きかけ"));

    // Sent, it may still not be taken; once it is, nothing is lost.
    let mut answer = |answer: Answer| {
        root.update(cx, |root, _| {
            root.detail_mut().unwrap().answers.insert(id.to_owned(), answer);
        });
        written(&root, cx)
    };
    let request_id = || "r1".to_owned();
    assert!(answer(Answer::Sending {
        request_id: request_id(),
        pressed: Pressed::Deny
    }));
    assert!(answer(Answer::Failed("送れませんでした".into())));
    assert!(!answer(Answer::Sent {
        request_id: request_id()
    }));
}

#[test]
fn an_answer_written_to_a_question_is_seen() {
    the_card_s_field_is_seen(&json!({
        "id": "p1", "toolName": "AskUserQuestion", "input": "{}",
        "questions": [{"question": "どちら？", "options": [{"label": "A"}, {"label": "B"}]}]
    }));
}

#[test]
fn what_to_change_in_a_plan_is_seen() {
    the_card_s_field_is_seen(&json!({"id": "p1", "toolName": "ExitPlanMode", "input": "{}", "plan": "# 計画"}));
}

#[cfg(feature = "canary")]
#[test]
fn why_a_screen_tool_is_refused_is_seen() {
    the_card_s_field_is_seen(&json!({
        "id": "p1", "toolName": "mcp__gasho__screenshot", "input": "{}", "summary": "DELL-PC",
        "screen": {"device": "d1", "deviceName": "DELL-PC", "level": "view"}
    }));
}

/// A plugin's view with a note, which holds `note`, and a search box.
#[cfg(feature = "canary")]
fn view(note: &str) -> Value {
    json!({"nodes": [
        {"key": "note", "part": {"tag": "field", "val": {
            "name": "note", "label": "メモ", "kind": "multiline", "value": note
        }}},
        {"key": "find", "part": {"tag": "field", "val": {
            "name": "find", "label": "探す", "kind": "search", "value": ""
        }}},
        {"part": {"tag": "form", "val": {"action": "save", "submitLabel": "保存", "children": [0, 1]}}}
    ]})
}

#[cfg(feature = "canary")]
#[test]
fn what_is_written_in_a_plugin_s_view_is_seen_but_not_what_it_came_with() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, Updates::default());
    let show = |cx: &mut VisualTestContext, note: &str| {
        root.update(cx, |root, cx| root.show_view_for_test(view(note), cx));
        redraw(&root, cx);
    };
    let write = |cx: &mut VisualTestContext, key: &str, text: &str| {
        let field = root.read_with(cx, |root, _| root.view_input_for_test(key));
        field.update(cx, |field, cx| field.set_text(text, cx));
        redraw(&root, cx);
    };
    show(cx, "前のメモ");
    assert!(!written(&root, cx), "as it came");

    write(cx, "note", "前のメモに足す");
    assert!(written(&root, cx));
    // The plugin has it now.
    show(cx, "前のメモに足す");
    assert!(!written(&root, cx), "kept by the plugin");
    write(cx, "note", "");
    assert!(!written(&root, cx), "empty");
    write(cx, "note", "前のメモ");
    assert!(!written(&root, cx), "as it came again");

    write(cx, "find", "探す言葉");
    assert!(!written(&root, cx), "a search is no text to keep");
}

// The plugin draws its view again with another value: the field, which nobody wrote in, still shows the first one.
#[cfg(feature = "canary")]
#[test]
fn a_field_of_a_plugin_s_view_nobody_wrote_in_is_not_seen_when_its_value_changes() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, Updates::default());
    for note in ["前のメモ", "ほかで直したメモ"] {
        root.update(cx, |root, cx| root.show_view_for_test(view(note), cx));
        redraw(&root, cx);
        assert!(!written(&root, cx), "{note}");
    }
}

#[test]
fn what_is_written_in_the_form_of_an_api_connection_is_seen_while_it_is_open() {
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, Updates::default());
    let write = |cx: &mut VisualTestContext, field: usize, text: &str| {
        root.update(cx, |root, cx| root.set_value(field, text, cx));
        redraw(&root, cx);
    };
    let form = |cx: &mut VisualTestContext, change: fn(&mut AccountAdd)| {
        root.update(cx, |root, _| {
            match root.live_mut().and_then(|live| live.dialog.as_mut()) {
                Some(Dialog::AccountAdd(d)) => change(d),
                _ => panic!("the form is open"),
            }
        });
    };
    let open = |cx: &mut VisualTestContext| {
        root.update_in(cx, |root, window, cx| {
            let live = root.live_mut().expect("connected");
            live.machines.list =
                serde_json::from_value(json!([{"id": "m1", "name": "box", "connected": true, "sessions": []}]))
                    .unwrap();
            root.open_account_add("m1", Provider::Api, window, cx);
        });
        redraw(&root, cx);
    };

    // Left in a field while no form is open, it is nothing being written.
    write(cx, API_NAME, "社内");
    assert!(!written(&root, cx), "no form is open");
    open(cx);
    assert!(!written(&root, cx), "it opens empty");
    for (field, text) in [
        (API_NAME, "社内"),
        (API_URL, "https://api.example.com"),
        (API_MODEL, "qwen3"),
        (API_TOKENS, "200000"),
        (API_KEY, "k-1"),
    ] {
        write(cx, field, text);
        assert!(written(&root, cx), "{text}");
        write(cx, field, " ");
        assert!(!written(&root, cx), "{text} taken away");
    }

    // Added: what the fields still hold is the working server's.
    write(cx, API_NAME, "社内");
    assert!(written(&root, cx));
    form(cx, |d| {
        d.added = Some(Added {
            name: "社内".into(),
            detail: "API".into(),
        });
    });
    assert!(!written(&root, cx), "added");
    // Given up: the form is closed with the name in it.
    form(cx, |d| d.added = None);
    assert!(written(&root, cx));
    root.update(cx, |root, cx| root.close_modal(cx));
    assert!(!written(&root, cx), "closed");
}
