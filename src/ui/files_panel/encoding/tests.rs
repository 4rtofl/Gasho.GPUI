// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The conditions 1 to 5 of 4rtofl/Gasho.GPUI#696, on a.txt open in the files' panel.

use std::time::Duration;

use gasho_gpui::reply_image::ReplyImage;
use gpui::{
    Context, Entity, Keystroke, Modifiers, MouseButton, MouseDownEvent, TestAppContext, VisualTestContext, point, px,
    size,
};
use serde_json::{Value, json};

use super::super::NewFile;
use super::{CHOICES, label, taken, unshown};
use crate::ui::parts::window_for_test;
use crate::ui::tab_stops::session_tests::{at, press_and_let_go, tab_to};
use crate::ui::test_hub::ws_hub;
use crate::ui::tests::{connect_for_test, hub_event, root_for_test};
use crate::ui::tooltip::said_over;
use crate::ui::{Root, Screen, SidePanel};

/// The working server m1 with the session `session`. `can`: its gasho-daemon reads a file in the encoding asked for.
fn machine(connected: bool, can: bool, session: Value) -> Value {
    let mut listed = json!({"cwd": "/repo", "managed": true, "status": "idle"});
    listed
        .as_object_mut()
        .unwrap()
        .extend(session.as_object().unwrap().clone());
    json!({"id": "m1", "name": "box", "connected": connected, "canReadFileEncodings": can, "sessions": [listed]})
}

fn list(root: &mut Root, machine: Value) {
    let Screen::Connected(live) = &mut root.screen else {
        unreachable!("the tests' window is connected")
    };
    live.machines.list = serde_json::from_value(json!([machine])).unwrap();
}

fn window<'a>(app: &'a mut TestAppContext, url: &str, can: bool) -> (Entity<Root>, &'a mut VisualTestContext) {
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        list(&mut root, machine(true, can, json!({"sessionId": "s1"})));
        root
    });
    cx.update(|window, _| window.activate_window());
    cx.simulate_resize(size(px(1400.), px(900.)));
    root.update(cx, |root, cx| {
        connect_for_test(root, url, cx);
        root.open_file("a.txt".into(), cx);
    });
    cx.run_until_parked();
    (root, cx)
}

/// gasho-daemon's answer to file.get, with `file` in it.
fn answer(root: &Entity<Root>, cx: &mut VisualTestContext, file: Value) {
    let mut told = json!({"path": "a.txt", "size": 9, "mtime": 0, "hash": "h1", "writable": false});
    told.as_object_mut().unwrap().extend(file.as_object().unwrap().clone());
    let event =
        hub_event(json!({"type": "file", "machine": "m1", "sessionId": "s1", "path": told["path"], "file": told}));
    root.update(cx, |root, cx| root.answered_for_test(event, cx));
    cx.run_until_parked();
}

/// gasho-hub tells of the working server.
fn told(root: &Entity<Root>, cx: &mut VisualTestContext, connected: bool, can: bool) {
    let machine = machine(connected, can, json!({"sessionId": "s1"}));
    let event = hub_event(json!({"type": "machine", "machine": machine}));
    root.update(cx, |root, cx| root.ws_event(event, cx));
    cx.run_until_parked();
}

fn drawn(cx: &mut VisualTestContext, selector: &'static str) -> bool {
    cx.debug_bounds(selector).is_some()
}

fn text(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<String> {
    root.read_with(cx, |root, cx| {
        root.dock
            .read(cx)
            .files
            .shown
            .as_ref()
            .map(|shown| shown.text.to_string())
    })
}

/// The name in the field.
fn named(root: &Entity<Root>, cx: &mut VisualTestContext) -> String {
    root.read_with(cx, |root, cx| {
        label(root.dock.read(cx).files.shown_encoding()).into_owned()
    })
}

fn click(root: &Entity<Root>, cx: &mut VisualTestContext, selector: &str) {
    let bounds = cx
        .debug_bounds(selector.to_owned().leak())
        .unwrap_or_else(|| panic!("{selector} is drawn"));
    cx.simulate_click(bounds.center(), Modifiers::none());
    root.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();
}

/// Picks the one called `name` in the field's list.
fn pick(root: &Entity<Root>, cx: &mut VisualTestContext, name: &str) {
    let at = (0..CHOICES.len()).position(|choice| label(choice) == name).unwrap();
    click(root, cx, "file-encoding-field");
    click(root, cx, &format!("file-encoding-option-{at}"));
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
    let (crlf, _) = said_over(cx, "panel-file-crlf").expect("what CRLF is");
    assert_eq!(crlf, "改行が CRLF のファイルです。", "nothing of a save");
}

#[test]
fn another_encoding_picked_reads_the_file_again_in_it() {
    let (url, next) = ws_hub(&["file.get"]);
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, &url, true);
    next();
    answer(&root, cx, json!({"text": "ﾆ・ﾜｸ・", "encoding": "Shift_JIS"}));
    // The one the field shows is picked already: it is not read again, and the next asked for is the one after it.
    pick(&root, cx, "Shift_JIS");
    pick(&root, cx, "EUC-JP");
    assert_eq!(next()["encoding"], "EUC-JP");
    assert_eq!(named(&root, cx), "EUC-JP", "while it is read");
    answer(&root, cx, json!({"text": "日本語", "encoding": "EUC-JP"}));
    assert_eq!(text(&root, cx).as_deref(), Some("日本語"));
    assert_eq!(named(&root, cx), "EUC-JP");
    // The answer to an image of a reply that is this file.
    answer(&root, cx, json!({"text": "ﾆ・ﾜｸ・", "encoding": "Shift_JIS"}));
    assert_eq!(text(&root, cx).as_deref(), Some("日本語"));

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
    assert!(drawn(cx, "file-view-only"), "while it is read");
    assert!(!drawn(cx, "edit-panel-file"));

    // Made UTF-8 meanwhile, it is edited again; or cannot be written, as any file.
    for writable in [true, false] {
        answer(
            &root,
            cx,
            json!({"text": "日本語", "encoding": "UTF-8", "writable": writable}),
        );
        assert!(drawn(cx, "edit-panel-file"));
        assert!(!drawn(cx, "file-view-only"));
    }
}

#[test]
fn an_encoding_is_picked_for_one_file_and_kept_as_clear_gives_its_session_a_new_id() {
    let (url, next) = ws_hub(&["file.get"]);
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, &url, true);
    next();
    answer(&root, cx, json!({"text": "ﾆ・ﾜｸ・", "encoding": "Shift_JIS"}));
    pick(&root, cx, "EUC-JP");
    next();
    answer(&root, cx, json!({"text": "日本語", "encoding": "EUC-JP"}));
    for (path, encoding) in [("b.txt", "auto"), ("a.txt", "EUC-JP")] {
        root.update(cx, |root, cx| root.open_file(path.into(), cx));
        let asked = next();
        assert_eq!((&asked["path"], &asked["encoding"]), (&json!(path), &json!(encoding)));
    }

    answer(&root, cx, json!({"text": "日本語", "encoding": "EUC-JP"}));
    root.update(cx, |root, cx| {
        list(
            root,
            machine(true, true, json!({"sessionId": "s2", "previousSessionIds": ["s1"]})),
        );
        root.follow_cleared(cx);
    });
    let asked = next();
    assert_eq!((&asked["sessionId"], &asked["path"]), (&json!("s2"), &json!("a.txt")));
    assert_eq!(asked["encoding"], "EUC-JP");
}

/// Read in the one picked for the file that was there, it could not be saved.
#[test]
fn a_file_made_anew_is_read_in_no_encoding_picked_before() {
    let (url, next) = ws_hub(&["file.get"]);
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, &url, true);
    next();
    answer(&root, cx, json!({"text": "ﾆ・ﾜｸ・", "encoding": "Shift_JIS"}));
    pick(&root, cx, "EUC-JP");
    next();
    root.update(cx, |root, cx| {
        root.open_folder(String::new(), cx);
        let folder = root.dock.read(cx).files.key(true).expect("the folder").clone();
        let path = "a.txt".to_owned();
        let new = NewFile { folder, path };
        root.dock
            .update(cx, |dock, _| dock.files.new_files.insert("make".into(), new));
        let made = json!({"ok": true, "written": {"hash": "h0", "size": 0, "mtime": 1}});
        root.panel_file_result("make", &serde_json::from_value(made).unwrap(), cx);
    });
    // Of the file that was there: let go, what was read before stays under the editor until the new one is read.
    answer(&root, cx, json!({"text": "日本語", "encoding": "EUC-JP"}));
    assert_eq!(text(&root, cx).as_deref(), Some("ﾆ・ﾜｸ・"));
    assert_eq!(next()["encoding"], "auto");
}

#[test]
fn a_utf_8_file_is_edited_and_has_no_encoding_in_its_line() {
    let (url, next) = ws_hub(&["file.get"]);
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, &url, true);
    next();
    for writable in [false, true] {
        answer(
            &root,
            cx,
            json!({"text": "日本語", "encoding": "UTF-8", "writable": writable}),
        );
        assert!(
            drawn(cx, "edit-panel-file"),
            "not pressed when it cannot be written, as before"
        );
        assert!(drawn(cx, "panel-file-text"));
        assert!(!drawn(cx, "file-encoding-field"));
        assert!(!drawn(cx, "file-view-only"));
    }
    click(&root, cx, "edit-panel-file");
    assert!(root.read_with(cx, |root, cx| root.dock.read(cx).files.draft().is_some()));

    // Written in another encoding meanwhile, it can no longer be saved: its line says so.
    answer(&root, cx, json!({"text": "日本語", "encoding": "Shift_JIS"}));
    assert!(drawn(cx, "file-view-only"));
    assert!(!drawn(cx, "file-encoding-field"), "while it is edited");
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
    assert!(drawn(cx, "file-unshown"), "it says to pick another");
    pick(&root, cx, "UTF-16LE");
    assert_eq!(next()["encoding"], "UTF-16LE");
    let said = root.read_with(cx, |root, cx| unshown(&root.dock.read(cx).files, true));
    assert_eq!(
        said.as_deref(),
        Some("読み込み中…"),
        "not that it is no text in UTF-16LE"
    );
    answer(&root, cx, json!({"text": "日本語", "encoding": "UTF-16LE"}));
    assert!(!drawn(cx, "file-unshown"));

    answer(&root, cx, json!({"tooLarge": true}));
    assert!(!drawn(cx, "file-encoding-field"), "one that is not read");
    assert!(!drawn(cx, "file-unshown"));
}

/// A text read in UTF-16 that is in another encoding has no line breaks: one line, which would hold the window up for
/// seconds as it is laid out.
#[test]
fn a_text_of_one_very_long_line_is_not_laid_out() {
    let (url, next) = ws_hub(&["file.get"]);
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, &url, true);
    next();
    answer(&root, cx, json!({"text": "亜".repeat(30_000), "encoding": "UTF-16LE"}));
    assert!(drawn(cx, "file-unshown"));
    assert!(!drawn(cx, "panel-file-text"));
    assert!(drawn(cx, "file-encoding-field"), "another can be picked");
    // Nor while its working server, back, is yet to say that it takes encodings.
    told(&root, cx, false, false);
    told(&root, cx, true, false);
    assert!(drawn(cx, "file-unshown"));
    assert!(drawn(cx, "file-encoding-field"));

    // The other is in UTF-16, by its byte order mark.
    let marked = format!("\u{feff}{}", "a".repeat(70_000));
    for (text, encoding) in [("亜\n".repeat(300), "Shift_JIS"), (marked, "UTF-16LE")] {
        answer(&root, cx, json!({"text": text, "encoding": encoding}));
        assert!(!drawn(cx, "file-unshown"), "{encoding}");
        assert!(drawn(cx, "panel-file-text"), "{encoding}");
    }
}

#[test]
fn the_keys_come_to_the_field_and_pick_another_encoding() {
    let (url, next) = ws_hub(&["file.get"]);
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, &url, true);
    next();
    answer(&root, cx, json!({"text": "ﾆ・ﾜｸ・", "encoding": "Shift_JIS"}));
    tab_to(&root, cx, "files:file-encoding");
    press_and_let_go(&root, cx, "enter");
    assert!(drawn(cx, "file-encoding-list"));
    press_and_let_go(&root, cx, "escape");
    assert!(!drawn(cx, "file-encoding-list"));
    for key in ["enter", "down", "enter"] {
        press_and_let_go(&root, cx, key);
    }
    assert_eq!(next()["encoding"], "EUC-JP");
    answer(&root, cx, json!({"text": "日本語", "encoding": "EUC-JP"}));
    assert_eq!(at(&root, cx), "files:file-encoding");
    for key in ["left", "right"] {
        let key = Keystroke::parse(key).unwrap();
        let taken = cx.update(|window, cx| window.dispatch_keystroke(key, cx));
        assert!(taken, "not the conversation's pages'");
    }
}

/// The wheel leaves the keys to the field it scrolls away.
#[test]
fn the_keys_bring_the_field_scrolled_away_back_into_view() {
    let (url, next) = ws_hub(&["file.get"]);
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, &url, true);
    next();
    answer(
        &root,
        cx,
        json!({"text": "日本語\n".repeat(500), "encoding": "Shift_JIS"}),
    );
    tab_to(&root, cx, "files:file-encoding");
    let scroll = root.read_with(cx, |root, cx| root.dock.read(cx).files.scroll.clone());
    let in_view = |cx: &mut VisualTestContext| {
        let field = cx.debug_bounds("file-encoding-field").expect("the field is drawn");
        scroll.bounds().contains(&field.center())
    };
    for (key, open) in [("enter", true), ("escape", false), ("down", false)] {
        if key != "escape" {
            scroll.set_offset(point(px(0.), -scroll.max_offset().y));
            root.update(cx, |_, cx| cx.notify());
            cx.run_until_parked();
            assert!(!in_view(cx));
        }
        press_and_let_go(&root, cx, key);
        assert!(in_view(cx), "{key}");
        assert_eq!(drawn(cx, "file-encoding-list"), open, "{key}");
    }
}

/// The keys pressed faster than the file is read.
#[test]
fn a_file_is_read_in_the_encoding_picked_last_while_it_was_read() {
    let (url, next) = ws_hub(&["file.get"]);
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, &url, true);
    next();
    answer(&root, cx, json!({"text": "ﾆ・ﾜｸ・", "encoding": "Shift_JIS"}));
    tab_to(&root, cx, "files:file-encoding");
    for name in ["EUC-JP", "UTF-16LE", "UTF-16BE"] {
        press_and_let_go(&root, cx, "down");
        assert_eq!(named(&root, cx), name);
    }
    assert_eq!(next()["encoding"], "EUC-JP");
    // Asked for in the last one alone, and only once the first is answered: gasho-daemon's answers come in any order.
    answer(&root, cx, json!({"text": "日本語", "encoding": "EUC-JP"}));
    assert_eq!(text(&root, cx).as_deref(), Some("ﾆ・ﾜｸ・"));
    assert_eq!(next()["encoding"], "UTF-16BE");
    answer(&root, cx, json!({"text": "\u{fffd}", "encoding": "UTF-16BE"}));
    assert_eq!(text(&root, cx).as_deref(), Some("\u{fffd}"));
    assert_eq!(named(&root, cx), "UTF-16BE");
    assert!(!root.read_with(cx, |root, cx| root.dock.read(cx).files.loading));
}

#[test]
fn a_list_left_open_does_not_open_again_by_itself() {
    let (url, next) = ws_hub(&["file.get"]);
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, &url, true);
    next();
    answer(&root, cx, json!({"text": "日本語", "encoding": "Shift_JIS"}));
    click(&root, cx, "file-encoding-field");
    assert!(drawn(cx, "file-encoding-list"));
    told(&root, cx, false, false);
    assert!(!drawn(cx, "file-encoding-list"));
    told(&root, cx, true, true);
    next();
    answer(&root, cx, json!({"text": "日本語", "encoding": "Shift_JIS"}));
    assert!(drawn(cx, "file-encoding-field"));
    assert!(!drawn(cx, "file-encoding-list"));

    // Nor in the field of a file gone back to by the keys, which shows at once as it was read.
    root.update(cx, |root, cx| root.open_file("b.txt".into(), cx));
    answer(
        &root,
        cx,
        json!({"path": "b.txt", "text": "日本語", "encoding": "EUC-JP"}),
    );
    click(&root, cx, "file-encoding-field");
    assert!(drawn(cx, "file-encoding-list"));
    root.update(cx, |root, cx| root.open_file("a.txt".into(), cx));
    cx.run_until_parked();
    assert!(drawn(cx, "file-encoding-field"));
    assert!(!drawn(cx, "file-encoding-list"));
}

/// Draws the panel once what moves in it is still, and picks the word `place` finds there.
fn pick_word(
    root: &Entity<Root>,
    cx: &mut VisualTestContext,
    place: impl FnOnce(&super::Files) -> Option<gpui::Point<gpui::Pixels>>,
) {
    cx.executor().advance_clock(Duration::from_secs(1));
    root.update(cx, |root, cx| root.dock.update(cx, |_, cx| cx.notify()));
    cx.run_until_parked();
    let position = root
        .read_with(cx, |root, cx| place(&root.dock.read(cx).files))
        .expect("its text is drawn");
    cx.simulate_event(MouseDownEvent {
        button: MouseButton::Left,
        position,
        modifiers: Modifiers::none(),
        click_count: 2,
        first_mouse: false,
    });
    cx.simulate_mouse_up(position, MouseButton::Left, Modifiers::none());
}

#[test]
fn what_is_picked_of_a_text_goes_as_it_is_read_in_another_encoding() {
    let (url, next) = ws_hub(&["file.get"]);
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, &url, true);
    next();
    root.update(cx, |root, cx| root.open_file("notes.md".into(), cx));
    next();
    answer(
        &root,
        cx,
        json!({"path": "notes.md", "text": "abc def", "encoding": "Shift_JIS"}),
    );
    let picked = |cx: &mut VisualTestContext| root.read_with(cx, |root, cx| root.dock.read(cx).files.picked_text());
    pick_word(&root, cx, |files| files.picks.place_in("abc def", 1));
    assert_eq!(picked(cx).as_deref(), Some("abc"));
    // By the keys: a press of the mouse outside the text lets go of it by itself.
    cx.update(|window, cx| {
        let field = root.read(cx).dock.read(cx).files.stops.get("file-encoding", cx);
        window.focus(&field, cx);
    });
    press_and_let_go(&root, cx, "down");
    assert_eq!(next()["encoding"], "EUC-JP");
    answer(
        &root,
        cx,
        json!({"path": "notes.md", "text": "ghi jkl", "encoding": "EUC-JP"}),
    );
    assert_eq!(picked(cx), None);

    // Of lines, not of Markdown.
    root.update(cx, |root, cx| root.open_file("a.txt".into(), cx));
    answer(&root, cx, json!({"text": "abc def", "encoding": "Shift_JIS"}));
    let picked =
        |cx: &mut VisualTestContext| root.read_with(cx, |root, cx| root.dock.read(cx).files.pick.ends.is_some());
    pick_word(&root, cx, |files| files.pick.place_in(0, 1));
    assert!(picked(cx));
    answer(&root, cx, json!({"text": "ghi jkl", "encoding": "EUC-JP"}));
    assert!(!picked(cx));
}

/// The field has the one the file is read in again, and another is picked instead.
#[test]
fn a_read_that_failed_leaves_the_encoding_picked_in_the_field() {
    let (url, next) = ws_hub(&["file.get"]);
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, &url, true);
    next();
    answer(&root, cx, json!({"text": "日本語", "encoding": "Shift_JIS"}));
    pick(&root, cx, "EUC-JP");
    next();
    let failed = json!({"type": "file", "machine": "m1", "sessionId": "s1", "path": "a.txt", "error": "読めません。"});
    root.update(cx, |root, cx| root.ws_event(hub_event(failed), cx));
    cx.run_until_parked();
    assert_eq!(text(&root, cx).as_deref(), Some("日本語"));
    assert_eq!(named(&root, cx), "EUC-JP");
    pick(&root, cx, "Shift_JIS");
    assert_eq!(next()["encoding"], "Shift_JIS");
}

/// In a narrow window, whose panel is in the conversation's place, the field pressed keeps the keys.
#[test]
fn the_list_opened_in_a_narrow_window_takes_the_keys() {
    let (url, next) = ws_hub(&["file.get"]);
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, &url, true);
    next();
    cx.simulate_resize(size(px(700.), px(900.)));
    answer(&root, cx, json!({"text": "ﾆ・ﾜｸ・", "encoding": "Shift_JIS"}));
    click(&root, cx, "file-encoding-field");
    assert!(drawn(cx, "file-encoding-list"));
    assert!(said_over(cx, "file-encoding-field").is_none(), "nothing over the list");
    press_and_let_go(&root, cx, "escape");
    assert!(!drawn(cx, "file-encoding-list"));
    assert!(root.read_with(cx, |root, _| matches!(root.panel, SidePanel::File { .. })));
    for key in ["enter", "down", "enter"] {
        press_and_let_go(&root, cx, key);
    }
    assert_eq!(next()["encoding"], "EUC-JP");
}

/// gasho-hub, started again, tells that a working server is back before what its gasho-daemon can do: a file asked for
/// in between was asked for in no encoding.
#[test]
fn a_file_read_before_its_working_server_says_it_takes_encodings_is_read_again_once_it_does() {
    for answered in [true, false] {
        let (url, next) = ws_hub(&["file.get"]);
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, &url, false);
        assert_eq!(next().get("encoding"), None);
        if answered {
            answer(&root, cx, json!({"binary": true}));
            told(&root, cx, true, true);
        } else {
            // Asked for again only once the first is answered: gasho-daemon's answers come in any order.
            told(&root, cx, true, true);
            answer(&root, cx, json!({"binary": true}));
        }
        assert!(
            root.read_with(cx, |root, cx| root.dock.read(cx).files.loading),
            "{answered}"
        );
        assert_eq!(next()["encoding"], "auto", "{answered}");
        answer(&root, cx, json!({"text": "日本語", "encoding": "Shift_JIS"}));
        assert_eq!(text(&root, cx).as_deref(), Some("日本語"));
        assert!(
            !root.read_with(cx, |root, cx| root.dock.read(cx).files.loading),
            "{answered}"
        );
    }
}

#[test]
fn only_the_file_asked_for_in_no_encoding_is_read_again() {
    let (url, next) = ws_hub(&["file.get"]);
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, &url, false);
    next();
    told(&root, cx, true, true);
    // Another opened before it is answered: that one is asked for in an encoding.
    root.update(cx, |root, cx| root.open_file("b.txt".into(), cx));
    assert_eq!(next()["encoding"], "auto");
    answer(
        &root,
        cx,
        json!({"path": "b.txt", "text": "日本語", "encoding": "Shift_JIS"}),
    );
    assert_eq!(text(&root, cx).as_deref(), Some("日本語"));
    assert!(!root.read_with(cx, |root, cx| root.dock.read(cx).files.loading));

    // An image is read in none.
    root.update(cx, |root, cx| root.open_file("a.png".into(), cx));
    answer(&root, cx, json!({"path": "a.png", "tooLarge": true}));
    told(&root, cx, true, false);
    told(&root, cx, true, true);
    assert!(!root.read_with(cx, |root, cx| root.dock.read(cx).files.loading));
}

/// The text shown stays where it was scrolled to: it is not asked for in no encoding meanwhile, which has none.
#[test]
fn a_text_shown_stays_until_its_working_server_says_again_that_it_takes_encodings() {
    let (url, next) = ws_hub(&["file.get"]);
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, &url, true);
    next();
    answer(&root, cx, json!({"text": "日本語", "encoding": "Shift_JIS"}));
    // The working server alone was away, or gasho-hub too, whose first message has all it knows.
    let back = machine(true, false, json!({"sessionId": "s1"}));
    for back in [
        json!({"type": "machine", "machine": back}),
        json!({"type": "snapshot", "machines": [back]}),
    ] {
        told(&root, cx, false, false);
        root.update(cx, |root, cx| root.ws_event(hub_event(back), cx));
        cx.run_until_parked();
        assert_eq!(text(&root, cx).as_deref(), Some("日本語"));
        told(&root, cx, true, true);
        assert_eq!(next()["encoding"], "auto");
        answer(&root, cx, json!({"text": "日本語", "encoding": "Shift_JIS"}));
    }

    root.update(cx, |root, _| {
        let mut back = machine(true, true, json!({}));
        back["sessions"] = json!([]);
        list(root, back);
        let Screen::Connected(live) = &root.screen else {
            unreachable!("the tests' window is connected")
        };
        assert!(taken(live), "before it lists the session");
    });
}

/// The file `path` is asked for anew, as an image of a reply.
fn asked_by_reply(root: &mut Root, path: &str, cx: &mut Context<Root>) {
    let abs = format!("/repo/{path}");
    let media = &mut root.detail_mut().unwrap().media;
    media.forget(&abs);
    let rel = Some(path.to_owned());
    let read = media.want(ReplyImage::Local { abs, rel }).unwrap();
    root.read_image(read, cx);
}

/// The answer comes to the panel too, when the same file is open in it.
#[test]
fn an_image_of_a_reply_is_asked_for_in_its_own_encoding() {
    let (url, next) = ws_hub(&["file.get"]);
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, &url, true);
    next();
    root.update(cx, |root, cx| {
        asked_by_reply(root, "a.svg", cx);
    });
    let asked = next();
    assert_eq!((&asked["path"], &asked["encoding"]), (&json!("a.svg"), &json!("auto")));
}

#[test]
fn a_working_server_that_takes_no_encoding_is_asked_for_none_and_offers_none() {
    let (url, next) = ws_hub(&["file.get"]);
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, &url, false);
    assert_eq!(next().get("encoding"), None);
    answer(&root, cx, json!({"binary": true}));
    assert!(!drawn(cx, "file-encoding-field"));
    assert!(!drawn(cx, "file-unshown"), "it says what it said before");
    answer(&root, cx, json!({"text": "日本語", "writable": true}));
    assert!(!drawn(cx, "file-encoding-field"));
    assert!(drawn(cx, "edit-panel-file"));
}

// Condition 3 of 4rtofl/Gasho.GPUI#1106.
#[test]
fn an_answer_in_the_encoding_picked_before_is_let_go_also_once_the_file_was_closed() {
    let (url, next) = ws_hub(&["file.get"]);
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, &url, true);
    assert_eq!(next()["encoding"], "auto");
    let euc_jp = (0..CHOICES.len()).position(|at| CHOICES[at] == "EUC-JP").unwrap();
    root.update(cx, |root, cx| {
        root.pick_file_encoding(euc_jp, cx);
        root.close_panel(cx);
        root.open_file("a.txt".into(), cx);
    });
    // It names no encoding, as it was told to be no text.
    answer(&root, cx, json!({"binary": true}));
    root.read_with(cx, |root, cx| {
        let files = &root.dock.read(cx).files;
        assert!(files.file.is_none() && files.loading, "it is still read");
    });
    assert_eq!(next()["encoding"], "EUC-JP");
    answer(&root, cx, json!({"text": "日本語", "encoding": "EUC-JP"}));
    assert_eq!(text(&root, cx).as_deref(), Some("日本語"));
    assert!(!root.read_with(cx, |root, cx| root.dock.read(cx).files.loading));
}

// The same: what an image of a reply asks for does not take the place of the encoding picked.
#[test]
fn a_file_read_in_an_encoding_picked_stays_in_it_as_an_image_of_a_reply_asks_for_it() {
    let (url, next) = ws_hub(&["file.get"]);
    let mut app = TestAppContext::single();
    let (root, cx) = window(&mut app, &url, true);
    next();
    answer(&root, cx, json!({"text": "ﾆ・ﾜｸ・", "encoding": "Shift_JIS"}));
    pick(&root, cx, "EUC-JP");
    assert_eq!(next()["encoding"], "EUC-JP");
    root.update(cx, |root, cx| asked_by_reply(root, "a.txt", cx));
    answer(&root, cx, json!({"text": "日本語", "encoding": "EUC-JP"}));
    assert_eq!(text(&root, cx).as_deref(), Some("日本語"));
    assert!(!root.read_with(cx, |root, cx| root.dock.read(cx).files.loading));
    // Once: the next asked for is another.
    root.update(cx, |root, cx| root.open_file("b.txt".into(), cx));
    assert_eq!(next()["path"], "b.txt");
    answer(&root, cx, json!({"path": "b.txt", "text": "b", "encoding": "UTF-8"}));

    // Asked for alone, it is asked for as before, and leaves the panel, open on it, as it is.
    root.update(cx, |root, cx| root.open_file("a.txt".into(), cx));
    assert_eq!(next()["encoding"], "EUC-JP");
    answer(&root, cx, json!({"text": "日本語", "encoding": "EUC-JP"}));
    root.update(cx, |root, cx| asked_by_reply(root, "a.txt", cx));
    assert_eq!(next()["encoding"], "auto");
    answer(&root, cx, json!({"text": "ﾆ・ﾜｸ・", "encoding": "Shift_JIS"}));
    assert_eq!(text(&root, cx).as_deref(), Some("日本語"));
}
