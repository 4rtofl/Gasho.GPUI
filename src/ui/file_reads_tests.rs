// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The files and the folders read for the panel and for the images of the replies, from what asks for them to what
//! gasho-hub is sent and what is shown of its answers (4rtofl/Gasho.Epic#2030).

use gasho_gpui::media_controller::{Media, Outcome};
use gasho_gpui::state::ClientToHub;
use gasho_gpui::{attachment::base64_encode, i18n, ws};
use gpui::{Entity, Focusable, Task, TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};

use super::parts::window_for_test;
use super::test_hub::ws_hub;
use super::tests::{bmp, connect_for_test, hub_event, root_for_test};
use super::{Root, Screen, SidePanel};

const KINDS: &[&str] = &["file.get", "dir.get", "file.write", "machine.get"];
const NOTES: &str = "docs/notes.md";
const SHOT: &str = "docs/a.png";
/// [`SHOT`], as the conversation keeps it.
const SHOT_KEY: &str = "/repo/docs/a.png";

/// What the panel has of the folder or the file open.
#[derive(Debug, PartialEq)]
struct Panel {
    /// The text of the file, or the names in the folder.
    shows: Option<String>,
    loading: bool,
    error: Option<String>,
}

fn reading(shows: Option<&str>) -> Panel {
    Panel {
        shows: shows.map(str::to_owned),
        loading: true,
        error: None,
    }
}

fn read(shows: &str) -> Panel {
    Panel {
        shows: Some(shows.into()),
        loading: false,
        error: None,
    }
}

fn panel(root: &Entity<Root>, cx: &mut VisualTestContext) -> Panel {
    cx.run_until_parked();
    root.read_with(cx, |root, cx| {
        let files = &root.dock.read(cx).files;
        let names = |dir: &gasho_gpui::state::DirListing| {
            let names: Vec<_> = dir.entries.iter().map(|entry| entry.name.as_str()).collect();
            names.join(" ")
        };
        let text = |file: &gasho_gpui::state::FileContent| match &file.image {
            Some(_) => "a picture".to_owned(),
            None => file.text.clone().unwrap_or_default(),
        };
        Panel {
            shows: (files.file.as_ref().map(text)).or_else(|| files.dir.as_ref().map(names)),
            loading: files.loading,
            error: files.error.clone(),
        }
    })
}

/// What the conversation has of the image [`SHOT`] of a reply.
#[derive(Debug, PartialEq)]
enum Shot {
    Loading,
    Drawn,
    /// It is its link.
    Unread,
}

fn shot(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<Shot> {
    cx.run_until_parked();
    root.read_with(cx, |root, _| {
        let entry = root.detail_ref().expect("the session is open").media.get(SHOT_KEY)?;
        Some(match entry {
            Media::Reading(_) => Shot::Loading,
            Media::Done(Outcome::Loaded(_)) => Shot::Drawn,
            Media::Done(Outcome::Failed | Outcome::Unsupported(_)) => Shot::Unread,
        })
    })
}

fn session(id: &str, before: &[&str]) -> Value {
    json!({"sessionId": id, "cwd": "/repo", "managed": true, "status": "idle", "previousSessionIds": before})
}

fn machine(connected: bool, sessions: Value) -> Value {
    json!({"id": "m1", "name": "box", "connected": connected, "sessions": sessions})
}

/// A window on the session s1 of m1, which has s3 too, connected to a hub, and what it sends of the files.
pub(super) fn window(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext, impl Fn() -> Value + use<>) {
    let (url, next) = ws_hub(KINDS);
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        let machine = machine(true, json!([session("s1", &[]), session("s3", &[])]));
        live.machines.list = serde_json::from_value(json!([machine])).expect("a working server");
        live.follow_open_session();
        root
    });
    cx.update(|window, cx| {
        super::anim::set_motion_reduced(cx, true);
        window.activate_window();
    });
    cx.simulate_resize(size(px(1400.), px(900.)));
    root.update(cx, |root, cx| connect_for_test(root, &url, cx));
    cx.run_until_parked();
    (root, cx, next)
}

/// gasho-hub tells `message`.
pub(super) fn told(root: &Entity<Root>, cx: &mut VisualTestContext, message: Value) {
    root.update(cx, |root, cx| root.ws_event(hub_event(message), cx));
    cx.run_until_parked();
}

fn lists(root: &Entity<Root>, cx: &mut VisualTestContext, connected: bool, sessions: Value) {
    told(
        root,
        cx,
        json!({"type": "machine", "machine": machine(connected, sessions)}),
    );
}

/// What gasho-hub tells as the working server goes away, or is back.
pub(super) fn working_server_told(connected: bool) -> Value {
    let sessions = json!([session("s1", &[]), session("s3", &[])]);
    json!({"type": "machine", "machine": machine(connected, sessions)})
}

/// The working server goes away, or is back.
pub(super) fn working_server(root: &Entity<Root>, cx: &mut VisualTestContext, connected: bool) {
    told(root, cx, working_server_told(connected));
}

/// gasho-hub's answer to the file.get of `path` in `session_id`: `file` over what every file has.
pub(super) fn file_in(root: &Entity<Root>, cx: &mut VisualTestContext, session_id: &str, path: &str, file: Value) {
    told(root, cx, file_answer(session_id, path, file));
}

pub(super) fn file_answer(session_id: &str, path: &str, file: Value) -> Value {
    let mut whole = json!({"path": path, "size": 6, "mtime": 0, "writable": true, "hash": "h1"});
    let fields = whole.as_object_mut().expect("a file");
    fields.extend(file.as_object().expect("what is in it").clone());
    json!({"type": "file", "machine": "m1", "sessionId": session_id, "path": path, "file": whole})
}

fn file(root: &Entity<Root>, cx: &mut VisualTestContext, path: &str, text: &str) {
    file_in(root, cx, "s1", path, json!({"text": text}));
}

pub(super) fn picture() -> Value {
    json!({"image": {"mime": "image/bmp", "data": base64_encode(&bmp(40, 30))}})
}

fn folder(root: &Entity<Root>, cx: &mut VisualTestContext, path: &str, names: &[&str]) {
    let entries: Vec<_> = (names.iter())
        .map(|name| json!({"name": name, "kind": "file", "size": 1}))
        .collect();
    let dir = json!({"path": path, "entries": entries, "truncated": false});
    let answer = json!({"type": "dir", "machine": "m1", "sessionId": "s1", "path": path, "dir": dir});
    told(root, cx, answer);
}

/// gasho-hub could not have what `kind` asked for: the working server is away.
fn refused(root: &Entity<Root>, cx: &mut VisualTestContext, kind: &str, path: &str) {
    let answer = json!({"type": kind, "machine": "m1", "sessionId": "s1", "path": path, "error": "offline"});
    told(root, cx, answer);
}

fn open_file(root: &Entity<Root>, cx: &mut VisualTestContext, path: &str) {
    root.update(cx, |root, cx| root.open_file(path.into(), cx));
    cx.run_until_parked();
}

fn open_folder(root: &Entity<Root>, cx: &mut VisualTestContext, path: &str) {
    root.update(cx, |root, cx| root.open_folder(path.into(), cx));
    cx.run_until_parked();
}

/// 「再読み込み」 of the panel.
fn read_again(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| root.reload_panel(cx));
    cx.run_until_parked();
}

/// The image [`SHOT`] of a reply is drawn, which asks for it.
fn draw_shot(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| root.read_reply_image("./docs/a.png", cx));
    cx.run_until_parked();
}

/// What is asked for next: the type, the session and the path.
pub(super) fn asked(next: &impl Fn() -> Value) -> (String, String, String) {
    let sent = next();
    let field = |name: &str| {
        sent[name]
            .as_str()
            .unwrap_or_else(|| panic!("no {name}: {sent}"))
            .to_owned()
    };
    (field("type"), field("sessionId"), field("path"))
}

pub(super) fn get(kind: &str, session_id: &str, path: &str) -> (String, String, String) {
    (kind.into(), session_id.into(), path.into())
}

/// Nothing is asked for that was not told of: what is sent now comes next.
fn nothing_asked(root: &Entity<Root>, cx: &mut VisualTestContext, next: &impl Fn() -> Value) {
    cx.run_until_parked();
    root.read_with(cx, |root, _| {
        let Screen::Connected(live) = &root.screen else {
            unreachable!("the tests' window is connected")
        };
        let machine = "mark".to_owned();
        live.send(&ClientToHub::MachineGet { machine }).expect("connected");
    });
    let sent = next();
    assert_eq!(sent["type"], "machine.get", "{sent}");
}

/// The write sent next is done.
fn written(root: &Entity<Root>, cx: &mut VisualTestContext, next: &impl Fn() -> Value, hash: &str) {
    let sent = next();
    assert_eq!(sent["type"], "file.write", "{sent}");
    let result = json!({"ok": true, "written": {"hash": hash, "size": 5, "mtime": 7}});
    let answer = json!({
        "type": "command.result", "requestId": sent["requestId"], "machine": "m1", "result": result
    });
    told(root, cx, answer);
}

#[test]
fn a_file_being_read_is_not_asked_for_again() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = window(&mut app);
    open_file(&root, cx, NOTES);
    assert_eq!(asked(&next), get("file.get", "s1", NOTES));
    read_again(&root, cx);
    read_again(&root, cx);
    nothing_asked(&root, cx, &next);
    assert_eq!(panel(&root, cx), reading(None));

    file(&root, cx, NOTES, "one");
    assert_eq!(panel(&root, cx), read("one"));
    read_again(&root, cx);
    assert_eq!(asked(&next), get("file.get", "s1", NOTES));
    assert_eq!(panel(&root, cx), reading(Some("one")));
    refused(&root, cx, "file", NOTES);
    let failed = Panel {
        error: Some("offline".into()),
        ..read("one")
    };
    assert_eq!(panel(&root, cx), failed, "what was read stays, with the error");
}

// Condition 1: the same path in another session.
#[test]
fn a_file_of_another_session_is_not_taken_for_the_one_at_the_same_path() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = window(&mut app);
    open_file(&root, cx, NOTES);
    draw_shot(&root, cx);
    assert_eq!(asked(&next), get("file.get", "s1", NOTES));
    assert_eq!(asked(&next), get("file.get", "s1", SHOT));

    root.update(cx, |root, cx| root.open_session("m1", "s3", cx));
    open_file(&root, cx, NOTES);
    draw_shot(&root, cx);
    assert_eq!(asked(&next), get("file.get", "s3", NOTES), "asked for of its own");
    assert_eq!(asked(&next), get("file.get", "s3", SHOT));
    file(&root, cx, NOTES, "of s1");
    file_in(&root, cx, "s1", SHOT, picture());
    assert_eq!(panel(&root, cx), reading(None));
    assert_eq!(shot(&root, cx), Some(Shot::Loading));

    file_in(&root, cx, "s3", SHOT, picture());
    assert_eq!(shot(&root, cx), Some(Shot::Drawn));
    assert_eq!(panel(&root, cx), reading(None), "another file");
    file_in(&root, cx, "s3", NOTES, json!({"text": "of s3"}));
    assert_eq!(panel(&root, cx), read("of s3"));
    nothing_asked(&root, cx, &next);
}

// Condition 1: closed and opened again.
#[test]
fn a_file_closed_and_opened_again_while_it_is_read_is_asked_for_once() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = window(&mut app);
    open_file(&root, cx, NOTES);
    assert_eq!(asked(&next), get("file.get", "s1", NOTES));
    root.update(cx, |root, cx| root.close_panel(cx));
    open_file(&root, cx, NOTES);
    nothing_asked(&root, cx, &next);
    assert_eq!(panel(&root, cx), reading(None));
    file(&root, cx, NOTES, "one");
    assert_eq!(panel(&root, cx), read("one"));

    // Left for another, whose answer comes first.
    read_again(&root, cx);
    assert_eq!(asked(&next), get("file.get", "s1", NOTES));
    open_file(&root, cx, "docs/other.md");
    assert_eq!(asked(&next), get("file.get", "s1", "docs/other.md"));
    file(&root, cx, NOTES, "two");
    assert_eq!(panel(&root, cx), reading(None));
    file(&root, cx, "docs/other.md", "other");
    assert_eq!(panel(&root, cx), read("other"));
    nothing_asked(&root, cx, &next);
}

// Condition 1: asked for at the same time.
#[test]
fn an_image_of_a_reply_open_in_the_panel_too_is_asked_for_once() {
    for panel_first in [true, false] {
        let mut app = TestAppContext::single();
        let (root, cx, next) = window(&mut app);
        if panel_first {
            open_file(&root, cx, SHOT);
            draw_shot(&root, cx);
        } else {
            draw_shot(&root, cx);
            open_file(&root, cx, SHOT);
        }
        assert_eq!(asked(&next), get("file.get", "s1", SHOT));
        // For the images the arrows go to.
        assert_eq!(asked(&next), get("dir.get", "s1", "docs"));
        nothing_asked(&root, cx, &next);
        assert_eq!(panel(&root, cx), reading(None));
        assert_eq!(shot(&root, cx), Some(Shot::Loading));

        file_in(&root, cx, "s1", SHOT, picture());
        assert_eq!(panel(&root, cx), read("a picture"), "{panel_first}");
        assert_eq!(shot(&root, cx), Some(Shot::Drawn), "{panel_first}");
    }
}

// Condition 2.
#[test]
fn an_image_of_a_reply_is_drawn_with_the_panel_closed() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = window(&mut app);
    root.update(cx, |root, cx| {
        let detail = root.detail_mut().expect("the session is open");
        detail.transcript_mut().loaded = true;
        let reply = json!({
            "uuid": "r", "role": "assistant", "blocks": [{"type": "text", "text": "![図](./docs/a.png)"}]
        });
        detail.transcript_mut().entries = vec![serde_json::from_value(reply).expect("an entry")];
        detail.transcript_mut().revision += 1;
        root.redraw_conversation(cx);
        cx.notify();
    });
    cx.run_until_parked();
    assert!(root.read_with(cx, |root, _| root.panel == SidePanel::None));
    assert_eq!(asked(&next), get("file.get", "s1", SHOT));
    assert!(cx.debug_bounds("reply-image:./docs/a.png").is_none());

    file_in(&root, cx, "s1", SHOT, picture());
    root.update(cx, |root, cx| {
        root.redraw_conversation(cx);
        cx.notify();
    });
    cx.run_until_parked();
    let drawn = cx.debug_bounds("reply-image:./docs/a.png").expect("a picture");
    assert_eq!(drawn.size, size(px(40.), px(30.)));
    nothing_asked(&root, cx, &next);
}

#[test]
fn an_image_of_a_reply_that_is_not_there_is_its_link() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = window(&mut app);
    draw_shot(&root, cx);
    assert_eq!(asked(&next), get("file.get", "s1", SHOT));
    refused(&root, cx, "file", SHOT);
    assert_eq!(shot(&root, cx), Some(Shot::Unread));
    draw_shot(&root, cx);
    nothing_asked(&root, cx, &next);
}

#[test]
fn an_image_open_asks_for_the_others_of_its_folder() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = window(&mut app);
    let others = |root: &Entity<Root>, cx: &mut VisualTestContext| {
        root.read_with(cx, |root, cx| root.panel_image_has_others(cx))
    };
    open_file(&root, cx, SHOT);
    assert_eq!(asked(&next), get("file.get", "s1", SHOT));
    assert_eq!(asked(&next), get("dir.get", "s1", "docs"));
    refused(&root, cx, "dir", "docs");
    file_in(&root, cx, "s1", SHOT, picture());
    assert_eq!(panel(&root, cx), read("a picture"), "without the arrows");
    assert!(!others(&root, cx));

    read_again(&root, cx);
    assert_eq!(asked(&next), get("file.get", "s1", SHOT));
    assert_eq!(asked(&next), get("dir.get", "s1", "docs"));
    folder(&root, cx, "docs", &["a.png", "b.png"]);
    assert!(others(&root, cx));
    assert_eq!(panel(&root, cx), reading(Some("a picture")));
    file_in(&root, cx, "s1", SHOT, picture());

    // The listing for the arrows is the one of the folder opened meanwhile.
    read_again(&root, cx);
    assert_eq!(asked(&next), get("file.get", "s1", SHOT));
    assert_eq!(asked(&next), get("dir.get", "s1", "docs"));
    open_folder(&root, cx, "docs");
    folder(&root, cx, "docs", &["a.png", "b.png"]);
    assert_eq!(panel(&root, cx), read("a.png b.png"));
}

// Condition 1: read again just as it was saved. gasho-daemon reads and writes in tasks of their own.
#[test]
fn what_was_read_before_a_save_is_let_go_and_the_file_is_read_again() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = window(&mut app);
    open_file(&root, cx, NOTES);
    asked(&next);
    file(&root, cx, NOTES, "before");
    root.update(cx, |root, cx| {
        root.edit_panel_file(cx);
        let input = root.panel_file_input(cx).expect("the editor").clone();
        input.update(cx, |input, cx| input.set_text("after", cx));
    });
    read_again(&root, cx);
    assert_eq!(asked(&next), get("file.get", "s1", NOTES));
    root.update(cx, |root, cx| root.save_panel_file(cx));
    written(&root, cx, &next, "h2");
    assert_eq!(panel(&root, cx), reading(Some("after")));

    file(&root, cx, NOTES, "before");
    assert_eq!(panel(&root, cx), reading(Some("after")));
    assert_eq!(asked(&next), get("file.get", "s1", NOTES));
    file_in(&root, cx, "s1", NOTES, json!({"text": "after", "hash": "h2"}));
    assert_eq!(panel(&root, cx), read("after"));
    cx.run_until_parked();
    assert!(
        cx.debug_bounds("overwrite-panel-file").is_none(),
        "no change but its own"
    );
    nothing_asked(&root, cx, &next);
}

#[test]
fn a_listing_read_before_a_file_was_made_is_let_go() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = window(&mut app);
    open_folder(&root, cx, "docs");
    assert_eq!(asked(&next), get("dir.get", "s1", "docs"));
    cx.update(|window, cx| {
        root.update(cx, |root, cx| {
            root.start_panel_creation(window, cx);
            let input = root.panel_file_input(cx).expect("the form").clone();
            assert!(input.focus_handle(cx).is_focused(window));
            input.update(cx, |input, cx| input.set_text("new.md", cx));
        });
    });
    cx.simulate_keystrokes("enter");
    written(&root, cx, &next, "h0");
    assert_eq!(asked(&next), get("file.get", "s1", "docs/new.md"));

    open_folder(&root, cx, "docs");
    folder(&root, cx, "docs", &["notes.md"]);
    assert_eq!(panel(&root, cx), reading(None), "without the file made");
    assert_eq!(asked(&next), get("dir.get", "s1", "docs"));
    folder(&root, cx, "docs", &["new.md", "notes.md"]);
    assert_eq!(panel(&root, cx), read("new.md notes.md"));
    nothing_asked(&root, cx, &next);
}

#[test]
fn a_working_server_that_goes_away_leaves_no_error_in_the_panel() {
    for (kind, path) in [("file", NOTES), ("dir", "docs")] {
        let mut app = TestAppContext::single();
        let (root, cx, next) = window(&mut app);
        match kind {
            "file" => open_file(&root, cx, path),
            _ => open_folder(&root, cx, path),
        }
        asked(&next);
        working_server(&root, cx, false);
        let away = Panel {
            loading: false,
            ..reading(None)
        };
        assert_eq!(panel(&root, cx), away);
        refused(&root, cx, kind, path);
        assert_eq!(panel(&root, cx), away, "it says that the working server is offline");
        working_server(&root, cx, true);
        assert_eq!(asked(&next).2, path);
        assert_eq!(panel(&root, cx), reading(None));
    }
}

#[test]
fn a_file_asked_for_as_its_working_server_is_back_is_not_answered_by_the_error_from_before() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = window(&mut app);
    open_file(&root, cx, NOTES);
    asked(&next);
    working_server(&root, cx, false);
    working_server(&root, cx, true);
    refused(&root, cx, "file", NOTES);
    assert_eq!(panel(&root, cx), reading(None));
    assert_eq!(asked(&next), get("file.get", "s1", NOTES));
    file(&root, cx, NOTES, "one");
    assert_eq!(panel(&root, cx), read("one"));
}

#[test]
fn an_image_of_a_reply_is_read_again_as_its_working_server_is_back() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = window(&mut app);
    draw_shot(&root, cx);
    assert_eq!(asked(&next), get("file.get", "s1", SHOT));
    working_server(&root, cx, false);
    refused(&root, cx, "file", SHOT);
    assert_eq!(shot(&root, cx), Some(Shot::Unread));
    working_server(&root, cx, true);
    assert_eq!(shot(&root, cx), None, "asked for as it is drawn");
    draw_shot(&root, cx);
    assert_eq!(asked(&next), get("file.get", "s1", SHOT));
    file_in(&root, cx, "s1", SHOT, picture());
    assert_eq!(shot(&root, cx), Some(Shot::Drawn));
}

#[test]
fn what_was_read_as_the_connection_was_lost_is_asked_for_again_over_the_next() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = window(&mut app);
    open_file(&root, cx, NOTES);
    draw_shot(&root, cx);
    asked(&next);
    asked(&next);
    let lost = ws::Event::Reconnecting { error: "lost".into() };
    root.update(cx, |root, cx| root.ws_event(lost, cx));
    let unconnected = Panel {
        loading: false,
        error: Some(i18n::text("common-not-connected").into()),
        ..reading(None)
    };
    assert_eq!(panel(&root, cx), unconnected);
    assert_eq!(shot(&root, cx), Some(Shot::Loading));
    read_again(&root, cx);
    assert_eq!(panel(&root, cx), unconnected);

    let (url, next) = ws_hub(KINDS);
    root.update(cx, |root, cx| connect_for_test(root, &url, cx));
    assert_eq!(shot(&root, cx), None);
    draw_shot(&root, cx);
    assert_eq!(asked(&next), get("file.get", "s1", SHOT));
    let machine = machine(true, json!([session("s1", &[])]));
    told(&root, cx, json!({"type": "snapshot", "machines": [machine]}));
    assert_eq!(asked(&next), get("file.get", "s1", NOTES));
    file_in(&root, cx, "s1", SHOT, picture());
    file(&root, cx, NOTES, "one");
    assert_eq!(shot(&root, cx), Some(Shot::Drawn));
    assert_eq!(panel(&root, cx), read("one"));
}

fn connection(root: &mut Root) -> &mut super::Live {
    let Screen::Connected(live) = &mut root.screen else {
        unreachable!("the tests' window is connected")
    };
    live
}

/// Nothing can be sent until the connection taken away is put back.
fn cut_off(root: &Entity<Root>, cx: &mut VisualTestContext) -> Option<(ws::Client, Task<()>)> {
    root.update(cx, |root, _| connection(root).ws.take())
}

#[test]
fn what_cannot_be_sent_says_so_and_is_asked_for_afresh() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = window(&mut app);
    let ws = cut_off(&root, cx);
    open_file(&root, cx, NOTES);
    draw_shot(&root, cx);
    let said = panel(&root, cx);
    assert!(said.error.is_some() && !said.loading, "{said:?}");
    assert_eq!(shot(&root, cx), Some(Shot::Unread));

    root.update(cx, |root, _| connection(root).ws = ws);
    read_again(&root, cx);
    assert_eq!(asked(&next), get("file.get", "s1", NOTES));
    assert_eq!(panel(&root, cx), reading(None));
}

#[test]
fn what_cannot_be_asked_for_again_says_so_to_all_who_wait() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = window(&mut app);
    open_file(&root, cx, SHOT);
    draw_shot(&root, cx);
    asked(&next);
    asked(&next);
    // Asked for again as the working server is back, both wait for the answer from before to come first.
    working_server(&root, cx, false);
    working_server(&root, cx, true);
    draw_shot(&root, cx);
    assert_eq!(shot(&root, cx), Some(Shot::Loading));
    let ws = cut_off(&root, cx);
    refused(&root, cx, "file", SHOT);
    let said = panel(&root, cx);
    assert!(said.error.is_some() && !said.loading, "{said:?}");
    assert_eq!(shot(&root, cx), Some(Shot::Unread));

    root.update(cx, |root, _| connection(root).ws = ws);
    read_again(&root, cx);
    assert_eq!(asked(&next), get("file.get", "s1", SHOT));
}

#[test]
fn an_answer_from_before_clear_is_not_shown_under_the_new_id() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = window(&mut app);
    open_file(&root, cx, NOTES);
    assert_eq!(asked(&next), get("file.get", "s1", NOTES));
    lists(&root, cx, true, json!([session("s2", &["s1"])]));
    assert_eq!(asked(&next), get("file.get", "s2", NOTES));
    file(&root, cx, NOTES, "of s1");
    assert_eq!(panel(&root, cx), reading(None));
    file_in(&root, cx, "s2", NOTES, json!({"text": "of s2"}));
    assert_eq!(panel(&root, cx), read("of s2"));
    nothing_asked(&root, cx, &next);
}
