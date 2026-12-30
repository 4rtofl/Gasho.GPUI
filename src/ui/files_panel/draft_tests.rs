// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The files being edited in the panel, from the button to what gasho-hub is sent and what is shown of its answer
//! (4rtofl/Gasho.Epic#2030).

use gasho_gpui::state::result_lost;
use gasho_gpui::{i18n, ws};
use gpui::{Context, Entity, EntityInputHandler, Focusable, Modifiers, TestAppContext, VisualTestContext, px, size};
use serde_json::{Value, json};

use super::super::input::TextInput;
use super::super::parts::window_for_test;
use super::super::test_hub::ws_hub;
use super::super::tests::{connect_for_test, hub_event, root_for_test};
use super::super::{Root, Screen, SidePanel};
use super::FileKey;

const NOTES: &str = "notes.md";
const OTHER: &str = "other.md";

fn key(session_id: &str, path: &str) -> FileKey {
    FileKey {
        machine: "m1".into(),
        session_id: session_id.into(),
        path: path.into(),
    }
}

/// What the panel has of a file being edited.
#[derive(Debug, PartialEq)]
struct Editing {
    text: String,
    unsaved: bool,
    saving: bool,
    /// The last save was refused, as the file changed since it was opened.
    refused: bool,
    error: Option<String>,
    /// It says when it was saved.
    saved: bool,
}

/// `text` typed and not saved, with nothing to say of it.
fn typed(text: &str) -> Editing {
    Editing {
        text: text.into(),
        unsaved: true,
        saving: false,
        refused: false,
        error: None,
        saved: false,
    }
}

fn saved(text: &str) -> Editing {
    Editing {
        unsaved: false,
        saved: true,
        ..typed(text)
    }
}

fn editing_in(root: &Entity<Root>, cx: &mut VisualTestContext, session_id: &str, path: &str) -> Option<Editing> {
    cx.run_until_parked();
    root.read_with(cx, |root, cx| {
        let files = &root.dock.read(cx).files;
        let key = key(session_id, path);
        let draft = files.drafts.get(&key)?;
        Some(Editing {
            text: draft.input.read(cx).text().to_owned(),
            unsaved: draft.state.unsaved(),
            saving: draft.state.saving(),
            refused: draft.state.conflict(None).is_some(),
            error: draft.state.error().map(str::to_owned),
            saved: draft.state.saved_at().is_some(),
        })
    })
}

fn editing(root: &Entity<Root>, cx: &mut VisualTestContext, path: &str) -> Option<Editing> {
    editing_in(root, cx, "s1", path)
}

/// gasho-hub tells `message`.
fn told(root: &Entity<Root>, cx: &mut VisualTestContext, message: Value) {
    root.update(cx, |root, cx| root.ws_event(hub_event(message), cx));
    cx.run_until_parked();
}

/// The working server m1 with `sessions`.
fn lists(root: &Entity<Root>, cx: &mut VisualTestContext, connected: bool, sessions: Value) {
    let machine = json!({"id": "m1", "name": "box", "connected": connected, "sessions": sessions});
    told(root, cx, json!({"type": "machine", "machine": machine}));
}

fn session(id: &str, before: &[&str]) -> Value {
    json!({"sessionId": id, "cwd": "/repo", "managed": true, "status": "idle", "previousSessionIds": before})
}

/// A window on the session s1 of m1, connected to a hub, and what it sends of the files.
fn window(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext, impl Fn() -> Value + use<>) {
    let (url, next) = ws_hub(&["file.get", "file.write"]);
    let (root, cx) = window_for_test(app, |cx| {
        let mut root = root_for_test("m1", "s1", cx);
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        let machine = json!({"id": "m1", "name": "box", "connected": true, "sessions": [session("s1", &[])]});
        live.machines.list = serde_json::from_value(json!([machine])).expect("a working server");
        root
    });
    cx.update(|window, cx| {
        super::super::anim::set_motion_reduced(cx, true);
        window.activate_window();
    });
    cx.simulate_resize(size(px(1400.), px(900.)));
    root.update(cx, |root, cx| connect_for_test(root, &url, cx));
    cx.run_until_parked();
    (root, cx, next)
}

/// gasho-daemon's answer to `file.get`, `with` over a file of one line.
fn reads(root: &Entity<Root>, cx: &mut VisualTestContext, session_id: &str, path: &str, with: Value) {
    let mut file = json!({"path": path, "size": 6, "mtime": 0, "writable": true, "text": "before", "hash": "h1"});
    file.as_object_mut().unwrap().extend(with.as_object().unwrap().clone());
    let message = json!({"type": "file", "machine": "m1", "sessionId": session_id, "path": path, "file": file});
    root.update(cx, |root, cx| root.answered_for_test(hub_event(message), cx));
    cx.run_until_parked();
}

/// Opens the file at `path`, read as `with` says, once it is asked for.
fn opens(root: &Entity<Root>, cx: &mut VisualTestContext, next: &impl Fn() -> Value, path: &str, with: Value) {
    root.update(cx, |root, cx| root.open_file(path.into(), cx));
    let asked = next();
    assert_eq!((&asked["type"], &asked["path"]), (&json!("file.get"), &json!(path)));
    let session_id = asked["sessionId"].as_str().expect("its session").to_owned();
    reads(root, cx, &session_id, path, with);
}

fn click(cx: &mut VisualTestContext, button: &'static str) {
    cx.run_until_parked();
    let at = cx
        .debug_bounds(button)
        .unwrap_or_else(|| panic!("{button} is not drawn"));
    cx.simulate_click(at.center(), Modifiers::none());
    cx.run_until_parked();
}

fn editor(root: &Entity<Root>, cx: &mut VisualTestContext) -> Entity<TextInput> {
    root.read_with(cx, |root, cx| root.panel_file_input(cx).expect("the editor").clone())
}

fn types(root: &Entity<Root>, cx: &mut VisualTestContext, text: &str) {
    editor(root, cx).update(cx, |input, cx| input.set_text(text, cx));
    cx.run_until_parked();
}

/// notes.md open in the editor, with `text` typed in it.
fn notes<'a>(
    app: &'a mut TestAppContext,
    text: &str,
) -> (Entity<Root>, &'a mut VisualTestContext, impl Fn() -> Value + use<>) {
    let (root, cx, next) = window(app);
    opens(&root, cx, &next, NOTES, json!({}));
    click(cx, "edit-panel-file");
    types(&root, cx, text);
    (root, cx, next)
}

/// Ctrl+S.
fn save(root: &Entity<Root>, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| root.save_panel_file(cx));
    cx.run_until_parked();
}

/// The id, the text and the version written over of the save sent.
fn sent(next: &impl Fn() -> Value) -> (String, String, Option<String>) {
    let sent = next();
    assert_eq!(sent["type"], "file.write", "{sent}");
    let text = |field: &str| sent[field].as_str().map(str::to_owned);
    (
        text("requestId").expect("its id"),
        text("content").expect("its text"),
        text("baseHash"),
    )
}

/// Nothing was sent since the last [`sent`]: what is asked for now comes next.
fn nothing_sent(root: &Entity<Root>, cx: &mut VisualTestContext, next: &impl Fn() -> Value) {
    let nothing_read = |root: &mut Root, cx: &mut Context<Root>| {
        root.file_reads.connection_lost();
        root.dock.update(cx, |dock, _| dock.files.loading = false);
    };
    root.update(cx, |root, cx| {
        nothing_read(root, cx);
        root.reload_panel(cx);
    });
    assert_eq!(next()["type"], "file.get");
    root.update(cx, nothing_read);
}

fn answers(root: &Entity<Root>, cx: &mut VisualTestContext, request_id: &str, result: Value) {
    let message = json!({"type": "command.result", "requestId": request_id, "machine": "m1", "result": result});
    told(root, cx, message);
}

fn written(hash: &str) -> Value {
    json!({"ok": true, "written": {"hash": hash, "size": 5, "mtime": 7}})
}

fn unsaved_files(root: &Entity<Root>, cx: &mut VisualTestContext) -> bool {
    root.read_with(cx, |root, cx| root.unsaved_files(cx))
}

fn drawn(cx: &mut VisualTestContext, part: &'static str) -> bool {
    cx.run_until_parked();
    cx.debug_bounds(part).is_some()
}

// Saving.

#[test]
fn a_save_is_sent_over_the_version_read_and_the_next_over_the_one_written() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = window(&mut app);
    opens(&root, cx, &next, NOTES, json!({"text": "\u{feff}a\r\nb\r\n"}));
    click(cx, "edit-panel-file");
    assert!(!drawn(cx, "file-unsaved"));
    types(&root, cx, "a\nc\n");
    assert!(drawn(cx, "file-unsaved"));

    click(cx, "save-panel-file");
    let (request, text, base) = sent(&next);
    assert_eq!((&*text, base.as_deref()), ("\u{feff}a\r\nc\r\n", Some("h1")));
    let saving = Editing {
        saving: true,
        ..typed("a\nc\n")
    };
    assert_eq!(editing(&root, cx, NOTES), Some(saving));
    // One at a time: neither the button nor the keys send it again, and the editor is not closed.
    click(cx, "save-panel-file");
    save(&root, cx);
    click(cx, "cancel-panel-edit");
    nothing_sent(&root, cx, &next);
    assert!(!cx.has_pending_prompt());

    answers(&root, cx, &request, written("h2"));
    assert_eq!(editing(&root, cx, NOTES), Some(saved("a\nc\n")));
    assert!(!drawn(cx, "file-unsaved") && !unsaved_files(&root, cx));

    types(&root, cx, "d");
    assert_eq!(editing(&root, cx, NOTES), Some(typed("d")));
    save(&root, cx);
    let (_, text, base) = sent(&next);
    assert_eq!((&*text, base.as_deref()), ("\u{feff}d", Some("h2")));
}

#[test]
fn a_save_is_sent_only_with_something_to_save_and_where_it_can_be_written() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = notes(&mut app, "before");
    save(&root, cx);
    nothing_sent(&root, cx, &next);

    types(&root, cx, "after");
    let field = editor(&root, cx);
    cx.update(|window, cx| {
        field.update(cx, |field, cx| {
            field.replace_and_mark_text_in_range(None, "へんかん", None, window, cx)
        })
    });
    save(&root, cx);
    nothing_sent(&root, cx, &next);
    cx.update(|window, cx| field.update(cx, |field, cx| field.unmark_text(window, cx)));
    types(&root, cx, "after");

    reads(&root, cx, "s1", NOTES, json!({"writable": false}));
    save(&root, cx);
    nothing_sent(&root, cx, &next);
    reads(&root, cx, "s1", NOTES, json!({}));

    // Nothing is asked of a working server that is offline.
    lists(&root, cx, false, json!([session("s1", &[])]));
    save(&root, cx);
    assert_eq!(editing(&root, cx, NOTES), Some(typed("after")));
    lists(&root, cx, true, json!([session("s1", &[])]));
    nothing_sent_since_offline(&root, cx, &next);

    save(&root, cx);
    assert_eq!(sent(&next).1, "after");
}

/// As [`nothing_sent`], where the working server just back may have had the file read again.
fn nothing_sent_since_offline(root: &Entity<Root>, cx: &mut VisualTestContext, next: &impl Fn() -> Value) {
    let reading = root.read_with(cx, |root, cx| root.dock.read(cx).files.loading);
    if reading {
        assert_eq!(next()["type"], "file.get");
    }
    nothing_sent(root, cx, next);
}

// What the field tells of its text comes after the keys that changed it are done with.
#[test]
fn the_last_letter_typed_is_saved() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = notes(&mut app, "after");
    let field = editor(&root, cx);
    root.update(cx, |root, cx| {
        field.update(cx, |field, cx| field.set_text("after!", cx));
        root.save_panel_file(cx);
    });
    let (request, text, _) = sent(&next);
    assert_eq!(text, "after!");
    answers(&root, cx, &request, written("h2"));
    assert_eq!(editing(&root, cx, NOTES), Some(saved("after!")));
}

#[test]
fn what_is_typed_while_it_is_saved_stays_unsaved() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = notes(&mut app, "after");
    save(&root, cx);
    let (request, ..) = sent(&next);
    types(&root, cx, "after, and more");
    answers(&root, cx, &request, written("h2"));
    assert_eq!(editing(&root, cx, NOTES), Some(typed("after, and more")));
    assert!(drawn(cx, "file-unsaved") && unsaved_files(&root, cx));
}

#[test]
fn a_save_that_failed_says_why_and_is_sent_again_over_the_same_version() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = notes(&mut app, "after");
    for (error, why) in [
        (json!("書けません"), "書けません".to_owned()),
        (Value::Null, i18n::text("files-not-saved").into_owned()),
    ] {
        save(&root, cx);
        let (request, text, base) = sent(&next);
        assert_eq!((&*text, base.as_deref()), ("after", Some("h1")));
        answers(&root, cx, &request, json!({"ok": false, "error": error}));
        let failed = Editing {
            error: Some(why),
            ..typed("after")
        };
        assert_eq!(editing(&root, cx, NOTES), Some(failed));
    }
}

#[test]
fn a_save_that_cannot_be_sent_says_why_and_is_not_waited_for() {
    let mut app = TestAppContext::single();
    let (root, cx, _next) = notes(&mut app, "after");
    root.update(cx, |root, _| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.ws = None;
    });
    save(&root, cx);
    let draft = editing(&root, cx, NOTES).expect("the draft");
    assert!(draft.error.is_some() && draft.unsaved && !draft.saving, "{draft:?}");
}

// gasho-daemon before the one that says what it wrote.
#[test]
fn a_file_saved_with_no_version_told_is_read_again() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = notes(&mut app, "after");
    save(&root, cx);
    let (request, ..) = sent(&next);
    answers(&root, cx, &request, json!({"ok": true}));
    assert_eq!(next()["type"], "file.get");
    assert_eq!(editing(&root, cx, NOTES), Some(saved("after")));
    reads(&root, cx, "s1", NOTES, json!({"text": "after", "hash": "h2"}));
    assert!(!drawn(cx, "overwrite-panel-file"), "no version to compare with");
}

#[test]
fn a_connection_lost_while_a_file_is_saved_says_so_and_its_late_answer_is_not_taken() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = notes(&mut app, "after");
    save(&root, cx);
    let (request, ..) = sent(&next);
    let lost = ws::Event::Reconnecting { error: "lost".into() };
    root.update(cx, |root, cx| root.ws_event(lost, cx));
    let lost = Editing {
        error: Some(result_lost().into()),
        ..typed("after")
    };
    assert_eq!(editing(&root, cx, NOTES).as_ref(), Some(&lost));
    answers(&root, cx, &request, written("h2"));
    assert_eq!(editing(&root, cx, NOTES), Some(lost));
}

// A 401 to the connection opened again comes as the same event as a 4401.
#[test]
fn a_file_being_saved_as_the_registration_ends_is_saved_again_once_registered_with_its_server() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = notes(&mut app, "after");
    save(&root, cx);
    sent(&next);
    let device = root.read_with(cx, |root, _| root.connection.connected_for_test().clone());
    root.update(cx, |root, cx| root.ws_event(ws::Event::Unauthorized, cx));
    let lost = Editing {
        error: Some(result_lost().into()),
        ..typed("after")
    };
    assert_eq!(editing(&root, cx, NOTES).as_ref(), Some(&lost));

    let (url, next) = ws_hub(&["file.get", "file.write"]);
    root.update(cx, |root, cx| {
        root.register_for_test(device, cx);
        connect_for_test(root, &url, cx);
        root.restoring = false;
    });
    lists(&root, cx, true, json!([session("s1", &[])]));
    root.update(cx, |root, cx| root.open_session("m1", "s1", cx));
    opens(&root, cx, &next, NOTES, json!({}));
    assert_eq!(editing(&root, cx, NOTES), Some(lost));
    click(cx, "save-panel-file");
    let (request, text, base) = sent(&next);
    assert_eq!((&*text, base.as_deref()), ("after", Some("h1")));
    answers(&root, cx, &request, written("h2"));
    assert_eq!(editing(&root, cx, NOTES), Some(saved("after")));
}

// The file changed since it was opened.

#[test]
fn a_save_refused_for_a_change_is_written_over_it_only_when_asked() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = notes(&mut app, "after");
    assert!(!drawn(cx, "overwrite-panel-file"));
    save(&root, cx);
    let (request, ..) = sent(&next);
    let changed = json!({"ok": false, "conflict": true, "error": "changed"});
    answers(&root, cx, &request, changed.clone());
    let refused = Editing {
        refused: true,
        ..typed("after")
    };
    assert_eq!(
        editing(&root, cx, NOTES).as_ref(),
        Some(&refused),
        "the conflict says it"
    );

    save(&root, cx);
    let (request, _, base) = sent(&next);
    assert_eq!(base.as_deref(), Some("h1"), "saved as before, it is refused again");
    // Neither is pressed while it is saved.
    click(cx, "overwrite-panel-file");
    click(cx, "reload-conflicting-file");
    nothing_sent(&root, cx, &next);
    assert!(!cx.has_pending_prompt());
    answers(&root, cx, &request, changed);
    assert_eq!(editing(&root, cx, NOTES), Some(refused));

    click(cx, "overwrite-panel-file");
    let (request, text, base) = sent(&next);
    assert_eq!((&*text, base), ("after", None));
    answers(&root, cx, &request, written("h3"));
    assert_eq!(editing(&root, cx, NOTES), Some(saved("after")));
    assert!(!drawn(cx, "overwrite-panel-file"));
}

#[test]
fn a_file_read_changed_since_it_was_opened_is_told_before_it_is_saved() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = notes(&mut app, "before");
    reads(&root, cx, "s1", NOTES, json!({"text": "theirs", "hash": "h2"}));
    assert!(drawn(cx, "overwrite-panel-file"));
    assert_eq!(editing(&root, cx, NOTES).expect("the draft").text, "before");
    // Written over the change also with nothing typed.
    click(cx, "overwrite-panel-file");
    let (request, text, base) = sent(&next);
    assert_eq!((&*text, base), ("before", None));
    answers(&root, cx, &request, written("h3"));
    assert!(!drawn(cx, "overwrite-panel-file"));
}

#[test]
fn a_changed_file_is_read_again_once_what_is_typed_is_given_up() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = notes(&mut app, "after");
    reads(&root, cx, "s1", NOTES, json!({"text": "theirs", "hash": "h2"}));
    click(cx, "reload-conflicting-file");
    let (question, _) = cx.pending_prompt().expect("it asks");
    assert_eq!(question, i18n::text("files-discard-and-reload-question"));
    cx.simulate_prompt_answer("OK");
    cx.run_until_parked();
    assert_eq!(next()["type"], "file.get");
    assert_eq!(editing(&root, cx, NOTES), None);
}

// Leaving the editor, the file and the window.

#[test]
fn the_editor_closes_at_once_with_nothing_typed_and_asks_with_something() {
    let mut app = TestAppContext::single();
    let (root, cx, _next) = notes(&mut app, "before");
    click(cx, "cancel-panel-edit");
    assert!(!cx.has_pending_prompt());
    assert_eq!(editing(&root, cx, NOTES), None);

    click(cx, "edit-panel-file");
    types(&root, cx, "after");
    click(cx, "cancel-panel-edit");
    assert_eq!(
        cx.pending_prompt().expect("it asks").0,
        i18n::text("files-discard-question")
    );
    cx.simulate_prompt_answer(&i18n::text("common-cancel"));
    assert_eq!(editing(&root, cx, NOTES), Some(typed("after")));
    click(cx, "cancel-panel-edit");
    cx.simulate_prompt_answer("OK");
    assert_eq!(editing(&root, cx, NOTES), None);
}

// The person may save by the keys, or go to another file, while the question is there.
#[test]
fn the_answer_to_the_question_ends_no_draft_saved_or_left_since() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = notes(&mut app, "after");
    click(cx, "cancel-panel-edit");
    save(&root, cx);
    let (request, ..) = sent(&next);
    cx.simulate_prompt_answer("OK");
    let saving = Editing {
        saving: true,
        ..typed("after")
    };
    assert_eq!(editing(&root, cx, NOTES), Some(saving));
    answers(&root, cx, &request, written("h2"));

    types(&root, cx, "later");
    click(cx, "cancel-panel-edit");
    root.update(cx, |root, cx| root.open_file(OTHER.into(), cx));
    cx.simulate_prompt_answer("OK");
    assert_eq!(editing(&root, cx, NOTES), Some(typed("later")));
}

#[test]
fn a_file_left_keeps_what_is_typed_and_ends_with_nothing_typed() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = notes(&mut app, "after");
    opens(&root, cx, &next, OTHER, json!({}));
    click(cx, "edit-panel-file");
    assert!(unsaved_files(&root, cx), "notes.md is not saved");
    root.update(cx, |root, cx| root.open_folder(String::new(), cx));
    assert_eq!(editing(&root, cx, OTHER), None);
    assert_eq!(editing(&root, cx, NOTES), Some(typed("after")));

    let entry = |name: &str| json!({"name": name, "kind": "file", "size": 1});
    let dir = json!({"path": "", "entries": [entry(NOTES), entry(OTHER)], "truncated": false});
    let message = json!({"type": "dir", "machine": "m1", "sessionId": "s1", "path": "", "dir": dir});
    told(&root, cx, message);
    assert!(drawn(cx, "file-unsaved/notes.md") && !drawn(cx, "file-unsaved/other.md"));

    opens(&root, cx, &next, NOTES, json!({}));
    assert_eq!(
        editor(&root, cx).read_with(cx, |input, _| input.text().to_owned()),
        "after"
    );
}

#[test]
fn a_file_left_while_it_is_saved_ends_once_it_is_unless_more_was_typed() {
    for (last, left) in [("after", None), ("after, and more", Some(typed("after, and more")))] {
        let mut app = TestAppContext::single();
        let (root, cx, next) = notes(&mut app, "after");
        save(&root, cx);
        let (request, ..) = sent(&next);
        types(&root, cx, last);
        opens(&root, cx, &next, OTHER, json!({}));
        assert!(editing(&root, cx, NOTES).is_some_and(|draft| draft.saving));
        answers(&root, cx, &request, written("h2"));
        assert_eq!(editing(&root, cx, NOTES), left);
        assert_eq!(unsaved_files(&root, cx), left.is_some());
        root.read_with(cx, |root, cx| {
            let shown = root.dock.read(cx).files.shown.as_ref().expect("other.md");
            assert_eq!(shown.text, "before", "the file open is another");
        });
    }
}

// As in [`the_last_letter_typed_is_saved`]: else it is lost without a question.
#[test]
fn the_last_letter_typed_is_asked_about() {
    let mut app = TestAppContext::single();
    let (root, cx, _next) = notes(&mut app, "before");
    let field = editor(&root, cx);
    root.update(cx, |root, cx| {
        assert!(!root.unsaved_files(cx));
        field.update(cx, |field, cx| field.set_text("before!", cx));
        assert!(root.unsaved_files(cx));
    });
}

#[test]
fn leaving_the_window_asks_only_while_a_file_is_not_saved() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = notes(&mut app, "before");
    let leave = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| {
            root.update(cx, |root, cx| {
                root.leave_unsaved(window, cx, |root, _, cx| root.open_folder("left".into(), cx))
            })
        });
        cx.run_until_parked();
    };
    let left = |cx: &mut VisualTestContext| {
        root.read_with(
            cx,
            |root, _| matches!(&root.panel, SidePanel::Folder { path } if path == "left"),
        )
    };
    types(&root, cx, "after");
    leave(cx);
    assert_eq!(cx.pending_prompt().expect("it asks").0, i18n::text("files-leave-title"));
    cx.simulate_prompt_answer(&i18n::text("common-cancel"));
    cx.run_until_parked();
    assert!(!left(cx));

    save(&root, cx);
    let (request, ..) = sent(&next);
    leave(cx);
    assert!(cx.has_pending_prompt(), "not written yet");
    cx.simulate_prompt_answer(&i18n::text("common-cancel"));
    answers(&root, cx, &request, written("h2"));
    leave(cx);
    assert!(!cx.has_pending_prompt() && left(cx));
}

#[test]
#[ignore = "run with --nocapture for timings"]
fn profile_typing_in_a_large_file() {
    for kib in [4, 128, 512, 1024] {
        let mut app = TestAppContext::single();
        let (root, cx, next) = window(&mut app);
        let line = "let text = lines.join(sep); // 本文\n";
        opens(
            &root,
            cx,
            &next,
            NOTES,
            json!({"text": line.repeat(kib * 1024 / line.len())}),
        );
        click(cx, "edit-panel-file");
        let field = editor(&root, cx);
        cx.update(|window, cx| window.focus(&field.focus_handle(cx), cx));
        cx.run_until_parked();
        let mut times: Vec<u128> = (0..60)
            .map(|_| {
                let start = std::time::Instant::now();
                cx.simulate_input("a");
                cx.run_until_parked();
                start.elapsed().as_micros()
            })
            .collect();
        times.sort_unstable();
        assert!(editing(&root, cx, NOTES).is_some_and(|draft| draft.unsaved));
        eprintln!(
            "{kib} KiB, a letter typed: median {} µs, 95% {} µs",
            times[30], times[57]
        );
    }
}

// After /clear, under the session's new ID (gasho-web's `moveFileDrafts`).

/// notes.md of s1 being saved as `/clear` gives the session the ID s2, `elsewhere` with the session s3 open by then.
fn cleared_while_saving(
    app: &mut TestAppContext,
    elsewhere: bool,
) -> (Entity<Root>, &mut VisualTestContext, impl Fn() -> Value + use<>, String) {
    let (root, cx, next) = notes(app, "after");
    save(&root, cx);
    let (request, ..) = sent(&next);
    if elsewhere {
        lists(&root, cx, true, json!([session("s1", &[]), session("s3", &[])]));
        root.update(cx, |root, cx| root.open_session("m1", "s3", cx));
    }
    lists(&root, cx, true, json!([session("s2", &["s1"]), session("s3", &[])]));
    if !elsewhere {
        let asked = next();
        assert_eq!(
            (&asked["type"], &asked["sessionId"]),
            (&json!("file.get"), &json!("s2"))
        );
    }
    assert_eq!(editing(&root, cx, NOTES), None);
    let saving = Editing {
        saving: true,
        ..typed("after")
    };
    assert_eq!(editing_in(&root, cx, "s2", NOTES), Some(saving));
    (root, cx, next, request)
}

#[test]
fn a_file_saved_as_its_session_is_cleared_is_no_longer_unsaved() {
    let mut app = TestAppContext::single();
    let (root, cx, next, request) = cleared_while_saving(&mut app, false);
    // Read as it was before the save.
    reads(&root, cx, "s2", NOTES, json!({}));
    assert!(drawn(cx, "file-unsaved"));
    save(&root, cx);
    nothing_sent(&root, cx, &next);

    answers(&root, cx, &request, written("h2"));
    assert_eq!(editing_in(&root, cx, "s2", NOTES), Some(saved("after")));
    assert!(!drawn(cx, "file-unsaved") && !unsaved_files(&root, cx));
    assert!(!drawn(cx, "overwrite-panel-file"), "it changed by the save alone");

    types(&root, cx, "later");
    save(&root, cx);
    let (_, text, base) = sent(&next);
    assert_eq!((&*text, base.as_deref()), ("later", Some("h2")));
}

#[test]
fn a_file_saved_as_its_session_is_cleared_with_another_open_is_no_longer_edited() {
    let mut app = TestAppContext::single();
    let (root, cx, _next, request) = cleared_while_saving(&mut app, true);
    assert!(unsaved_files(&root, cx));
    answers(&root, cx, &request, written("h2"));
    assert_eq!(editing_in(&root, cx, "s2", NOTES), None);
    assert!(!unsaved_files(&root, cx));
}

#[test]
fn a_save_not_done_as_its_session_is_cleared_says_why_under_its_new_id() {
    let mut app = TestAppContext::single();
    let (root, cx, _next, request) = cleared_while_saving(&mut app, false);
    answers(&root, cx, &request, json!({"ok": false, "conflict": true}));
    let refused = Editing {
        refused: true,
        ..typed("after")
    };
    assert_eq!(editing_in(&root, cx, "s2", NOTES), Some(refused));

    let mut app = TestAppContext::single();
    let (root, cx, _next, _) = cleared_while_saving(&mut app, false);
    let lost = ws::Event::Reconnecting { error: "lost".into() };
    root.update(cx, |root, cx| root.ws_event(lost, cx));
    let lost = Editing {
        error: Some(result_lost().into()),
        ..typed("after")
    };
    assert_eq!(editing_in(&root, cx, "s2", NOTES), Some(lost));
}

// Of many files, as which of the two stayed once went by the order of a `HashMap`.
#[test]
fn a_cleared_session_s_files_take_the_place_of_those_edited_under_its_new_id() {
    let mut app = TestAppContext::single();
    let (root, cx, next) = window(&mut app);
    lists(&root, cx, true, json!([session("s1", &[]), session("s2", &[])]));
    let paths: Vec<String> = (0..12).map(|i| format!("{i}.md")).collect();
    for (session_id, text) in [("s2", "gives way"), ("s1", "moved")] {
        root.update(cx, |root, cx| root.open_session("m1", session_id, cx));
        for path in &paths {
            opens(&root, cx, &next, path, json!({}));
            click(cx, "edit-panel-file");
            types(&root, cx, text);
        }
    }
    for path in &paths {
        assert_eq!(editing_in(&root, cx, "s2", path), Some(typed("gives way")));
    }

    lists(&root, cx, true, json!([session("s2", &["s1"])]));
    for path in &paths {
        assert_eq!(editing(&root, cx, path), None);
        assert_eq!(editing_in(&root, cx, "s2", path), Some(typed("moved")), "{path}");
    }
    assert_eq!(
        editor(&root, cx).read_with(cx, |input, _| input.text().to_owned()),
        "moved"
    );
}
