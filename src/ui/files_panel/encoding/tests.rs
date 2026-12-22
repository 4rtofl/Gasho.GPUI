// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The conditions 1 to 5 of 4rtofl/Gasho.GPUI#696, on a.csv open in the files' panel.

use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};

use super::CHOICES;
use crate::ui::parts::window_for_test;
use crate::ui::test_hub::ws_hub;
use crate::ui::tests::{connect_for_test, hub_event, root_for_test};
use crate::ui::{Root, Screen};

/// `can`: the working server's gasho-daemon reads a file in the encoding asked for.
fn window<'a>(app: &'a mut TestAppContext, url: &str, can: bool) -> (Entity<Root>, &'a mut VisualTestContext) {
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = serde_json::from_value(json!([{
            "id": "m1", "name": "box", "connected": true, "canReadFileEncodings": can,
            "sessions": [{"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"}]
        }]))
        .unwrap();
        root
    });
    cx.simulate_resize(size(px(1400.), px(900.)));
    root.update(cx, |root, cx| {
        connect_for_test(root, url, cx);
        root.open_file("a.csv".into(), cx);
    });
    cx.run_until_parked();
    (root, cx)
}

/// gasho-daemon's answer to file.get, with `file` in it.
fn answer(root: &Entity<Root>, cx: &mut VisualTestContext, file: Value) {
    let mut told = json!({"path": "a.csv", "size": 9, "mtime": 0, "hash": "h1", "writable": false});
    told.as_object_mut().unwrap().extend(file.as_object().unwrap().clone());
    let event = hub_event(json!({"type": "file", "machine": "m1", "sessionId": "s1", "path": "a.csv", "file": told}));
    root.update(cx, |root, cx| root.ws_event(event, cx));
    cx.run_until_parked();
}

fn drawn(cx: &mut VisualTestContext, selector: &'static str) -> bool {
    cx.debug_bounds(selector).is_some()
}

fn text(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<String> {
    root.read_with(cx, |root, _| {
        root.files.shown.as_ref().map(|shown| shown.text.to_string())
    })
}

/// The name in the field.
fn named(root: &Entity<Root>, cx: &mut VisualTestContext) -> &'static str {
    root.read_with(cx, |root, _| CHOICES[root.files.shown_encoding()].1)
}

/// Picks `label` in the field's list.
fn pick(root: &Entity<Root>, cx: &mut VisualTestContext, label: &str) {
    let at = CHOICES.iter().position(|(_, l)| *l == label).unwrap();
    for selector in ["file-encoding-field".to_owned(), format!("file-encoding-option-{at}")] {
        let bounds = cx
            .debug_bounds(selector.clone().leak())
            .unwrap_or_else(|| panic!("{selector} is drawn"));
        cx.simulate_click(bounds.center(), Modifiers::none());
        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
    }
}

#[test]
fn a_shift_jis_file_shows_its_text_and_its_encoding_and_is_not_edited() {
    let (url, next) = ws_hub(&["file.get"]);
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, &url, true);
    assert_eq!(next()["encoding"], "auto");
    answer(&root, cx, json!({"text": "日本語\r\n", "encoding": "Shift_JIS"}));
    assert_eq!(text(&root, cx).as_deref(), Some("日本語\n"));
    assert!(drawn(cx, "file-encoding-field"));
    assert_eq!(named(&root, cx), "Shift_JIS");
    assert!(drawn(cx, "file-view-only"));
    assert!(!drawn(cx, "edit-panel-file"));
}

#[test]
fn another_encoding_picked_reads_the_file_again_in_it() {
    let (url, next) = ws_hub(&["file.get"]);
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, &url, true);
    next();
    answer(&root, cx, json!({"text": "ﾆ・ﾜｸ・", "encoding": "Shift_JIS"}));
    pick(&root, cx, "EUC-JP");
    assert_eq!(next()["encoding"], "EUC-JP");
    assert_eq!(named(&root, cx), "EUC-JP", "while it is read");
    answer(&root, cx, json!({"text": "日本語", "encoding": "EUC-JP"}));
    assert_eq!(text(&root, cx).as_deref(), Some("日本語"));
    assert_eq!(named(&root, cx), "EUC-JP");

    // Read again, it is read in the one picked.
    root.update(cx, |root, cx| root.reload_panel(cx));
    assert_eq!(next()["encoding"], "EUC-JP");
    answer(&root, cx, json!({"text": "日本語", "encoding": "EUC-JP"}));

    // As UTF-8, which it is not: still not edited, and another can be picked.
    pick(&root, cx, "UTF-8");
    assert_eq!(next()["encoding"], "UTF-8");
    answer(&root, cx, json!({"text": "\u{fffd}\u{fffd}", "encoding": "UTF-8"}));
    assert_eq!(named(&root, cx), "UTF-8");
    assert!(drawn(cx, "file-view-only"));
    assert!(!drawn(cx, "edit-panel-file"));

    pick(&root, cx, "自動");
    assert_eq!(next()["encoding"], "auto");
}

#[test]
fn a_utf_8_file_is_edited_and_has_no_encoding_in_its_line() {
    let (url, next) = ws_hub(&["file.get"]);
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, &url, true);
    next();
    for writable in [true, false] {
        answer(
            &root,
            cx,
            json!({"text": "日本語", "encoding": "UTF-8", "writable": writable}),
        );
        assert!(
            drawn(cx, "edit-panel-file"),
            "not pressed when it cannot be written, as before"
        );
        assert!(!drawn(cx, "file-encoding-field"));
        assert!(!drawn(cx, "file-view-only"));
    }
}

/// gasho-daemon does not tell UTF-16 without a byte order mark from a binary file.
#[test]
fn what_is_not_told_to_be_a_text_can_be_read_in_an_encoding_picked() {
    let (url, next) = ws_hub(&["file.get"]);
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, &url, true);
    next();
    answer(&root, cx, json!({"binary": true, "writable": true}));
    assert_eq!(named(&root, cx), "自動");
    assert!(!drawn(cx, "file-view-only"));
    pick(&root, cx, "UTF-16LE");
    assert_eq!(next()["encoding"], "UTF-16LE");

    answer(&root, cx, json!({"tooLarge": true}));
    assert!(!drawn(cx, "file-encoding-field"), "one that is not read");
}

/// gasho-hub, started again, tells that a working server is back before what its gasho-daemon can do.
#[test]
fn a_file_read_before_its_working_server_says_it_takes_encodings_is_read_again_once_it_does() {
    let (url, next) = ws_hub(&["file.get"]);
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, &url, true);
    next();
    answer(&root, cx, json!({"text": "日本語", "encoding": "Shift_JIS"}));
    let told = |cx: &mut VisualTestContext, connected: bool, can: bool| {
        let event = hub_event(json!({"type": "machine", "machine": {
            "id": "m1", "name": "box", "connected": connected, "canReadFileEncodings": can,
            "sessions": [{"sessionId": "s1", "cwd": "/repo", "managed": true, "status": "idle"}]
        }}));
        root.update(cx, |root, cx| root.ws_event(event, cx));
        cx.run_until_parked();
    };
    told(cx, false, false);
    told(cx, true, false);
    assert_eq!(next().get("encoding"), None);
    told(cx, true, true);
    assert_eq!(next()["encoding"], "auto");
    // The answer to the first, then to the second.
    answer(&root, cx, json!({"binary": true}));
    answer(&root, cx, json!({"text": "日本語", "encoding": "Shift_JIS"}));
    assert_eq!(text(&root, cx).as_deref(), Some("日本語"));
}

#[test]
fn a_working_server_that_takes_no_encoding_is_asked_for_none_and_offers_none() {
    let (url, next) = ws_hub(&["file.get"]);
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, &url, false);
    assert_eq!(next().get("encoding"), None);
    answer(&root, cx, json!({"binary": true}));
    assert!(!drawn(cx, "file-encoding-field"));
    answer(&root, cx, json!({"text": "日本語", "writable": true}));
    assert!(!drawn(cx, "file-encoding-field"));
    assert!(drawn(cx, "edit-panel-file"));
}
