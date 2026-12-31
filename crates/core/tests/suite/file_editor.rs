// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui_core::file_editor::{Answered, Conflict, Draft, FileEditorController, Leaving, SaveMode, Saved};
use gasho_gpui_core::file_router::FileKey;
use gasho_gpui_core::state::{ClientToHub, CommandResult, FileContent, result_lost};
use serde_json::{Value, json};

const NOW: f64 = 1_000.;

fn key(session_id: &str, path: &str) -> FileKey {
    FileKey {
        machine: "m1".into(),
        session_id: session_id.into(),
        path: path.into(),
    }
}

fn notes() -> FileKey {
    key("s1", "notes.md")
}

/// notes.md as it was read, with `with` over it.
fn read(with: Value) -> FileContent {
    let mut file = json!({"path": "notes.md", "size": 1, "mtime": 0, "writable": true, "text": "before", "hash": "h1"});
    file.as_object_mut().unwrap().extend(with.as_object().unwrap().clone());
    serde_json::from_value(file).unwrap()
}

fn result(result: Value) -> CommandResult {
    serde_json::from_value(result).unwrap()
}

fn written(hash: &str) -> CommandResult {
    result(json!({"ok": true, "written": {"hash": hash, "size": 5, "mtime": 7}}))
}

fn conflict() -> CommandResult {
    result(json!({"ok": false, "conflict": true, "error": "changed"}))
}

/// notes.md being edited, `text` typed in it.
fn editing(text: &str) -> FileEditorController {
    let mut editor = FileEditorController::default();
    editor.edit(notes(), &read(json!({})));
    editor.typed(&notes(), text);
    editor
}

/// The same, its save sent as `r1`.
fn saving(text: &str) -> FileEditorController {
    let mut editor = editing(text);
    assert!(editor.save(&notes(), SaveMode::IfUnchanged, "r1").is_some());
    editor
}

fn draft(editor: &FileEditorController) -> &Draft {
    editor.draft(&notes()).expect("the draft")
}

/// The text and the version it is to be written over, of what is sent to save notes.md.
fn sent(message: Option<ClientToHub>) -> (String, Option<String>) {
    match message {
        Some(ClientToHub::FileWrite {
            machine,
            session_id,
            path,
            content,
            base_hash,
            create: None,
            ..
        }) if (&*machine, &*session_id, &*path) == ("m1", "s1", "notes.md") => (content, base_hash),
        other => panic!("not a save of notes.md: {other:?}"),
    }
}

// What is not saved.

#[test]
fn a_draft_is_unsaved_only_while_its_text_differs_from_the_file_s() {
    let mut editor = editing("before");
    assert!(!draft(&editor).unsaved());
    editor.typed(&notes(), "after");
    assert!(draft(&editor).unsaved());
    editor.typed(&notes(), "before");
    assert!(!draft(&editor).unsaved());
}

#[test]
fn only_a_text_that_can_be_written_is_edited() {
    for file in [json!({"writable": false}), json!({"text": null})] {
        let mut editor = FileEditorController::default();
        editor.edit(notes(), &read(file.clone()));
        assert!(editor.draft(&notes()).is_none(), "{file}");
    }
}

// A save writes UTF-8.
#[test]
fn a_text_read_in_another_encoding_is_only_looked_at() {
    for (encoding, edited) in [("UTF-8", true), ("Shift_JIS", false), ("UTF-16LE", false)] {
        let mut editor = FileEditorController::default();
        editor.edit(notes(), &read(json!({"encoding": encoding})));
        assert_eq!(editor.draft(&notes()).is_some(), edited, "{encoding}");
    }
}

#[test]
fn a_file_being_edited_is_not_opened_over_what_was_typed() {
    let mut editor = editing("after");
    editor.edit(notes(), &read(json!({"text": "read again", "hash": "h2"})));
    assert_eq!(draft(&editor).text(), "after");
    assert_eq!(
        sent(editor.save(&notes(), SaveMode::IfUnchanged, "r1")).1.as_deref(),
        Some("h1")
    );
}

#[test]
fn leaving_a_file_keeps_what_was_typed_and_ends_a_draft_with_nothing_typed() {
    let mut editor = editing("after");
    editor.left(&notes());
    assert_eq!(draft(&editor).text(), "after");
    editor.typed(&notes(), "before");
    editor.left(&notes());
    assert!(editor.draft(&notes()).is_none());
}

#[test]
fn a_file_just_made_is_edited_empty_over_the_version_made() {
    let mut editor = FileEditorController::default();
    editor.created(notes(), Some("h0".into()));
    assert_eq!((draft(&editor).text(), draft(&editor).unsaved()), ("", false));
    editor.typed(&notes(), "first");
    assert_eq!(
        sent(editor.save(&notes(), SaveMode::IfUnchanged, "r1")),
        ("first".into(), Some("h0".into()))
    );
}

#[test]
fn a_file_is_saved_with_its_own_bom_and_line_breaks() {
    let mut editor = FileEditorController::default();
    editor.edit(notes(), &read(json!({"text": "\u{feff}a\r\nb\r\n"})));
    assert_eq!(draft(&editor).text(), "a\nb\n");
    assert!(draft(&editor).crlf());
    editor.typed(&notes(), "a\nc\n");
    assert_eq!(
        sent(editor.save(&notes(), SaveMode::IfUnchanged, "r1")).0,
        "\u{feff}a\r\nc\r\n"
    );
}

// What is typed while it is saved.

#[test]
fn a_save_takes_the_next_one_from_the_version_written() {
    let mut editor = saving("after");
    assert_eq!(
        editor.answered("r1", &written("h2"), NOW, Some(&notes())),
        Some(Answered::Saved(Saved {
            key: notes(),
            text: "after".into(),
            stamp: written("h2").written,
        }))
    );
    assert!(!draft(&editor).unsaved() && !draft(&editor).saving());
    assert_eq!(draft(&editor).saved_at(), Some(NOW));

    editor.typed(&notes(), "later");
    assert_eq!(draft(&editor).saved_at(), None, "typed since");
    assert_eq!(
        sent(editor.save(&notes(), SaveMode::IfUnchanged, "r2")),
        ("later".into(), Some("h2".into()))
    );
}

#[test]
fn what_is_typed_while_the_file_is_saved_stays_and_is_not_saved_yet() {
    let mut editor = saving("after");
    editor.typed(&notes(), "after, and more");
    let Some(Answered::Saved(saved)) = editor.answered("r1", &written("h2"), NOW, Some(&notes())) else {
        panic!("saved");
    };
    assert_eq!(saved.text, "after", "what was sent");
    assert_eq!(draft(&editor).text(), "after, and more");
    assert!(draft(&editor).unsaved());
    assert_eq!(editor.leaving(), Leaving::Ask);
}

#[test]
fn a_text_put_back_while_it_was_saved_differs_from_the_file_written() {
    let mut editor = saving("after");
    editor.typed(&notes(), "before");
    assert!(!draft(&editor).unsaved());
    assert!(editor.answered("r1", &written("h2"), NOW, Some(&notes())).is_some());
    assert!(draft(&editor).unsaved());
}

#[test]
fn a_file_is_saved_once_at_a_time_and_only_with_something_to_save() {
    let mut editor = editing("before");
    assert_eq!(editor.save(&notes(), SaveMode::IfUnchanged, "r0"), None);
    editor.typed(&notes(), "after");
    assert!(editor.save(&notes(), SaveMode::IfUnchanged, "r1").is_some());
    assert!(draft(&editor).saving());
    editor.typed(&notes(), "later");
    assert_eq!(editor.save(&notes(), SaveMode::IfUnchanged, "r2"), None);
    assert_eq!(editor.save(&notes(), SaveMode::Overwrite, "r3"), None);
    assert_eq!(editor.save(&key("s1", "other.md"), SaveMode::Overwrite, "r4"), None);
}

#[test]
fn a_draft_is_not_ended_while_it_is_saved() {
    let mut editor = saving("after");
    assert_eq!(editor.discarding(&notes()), None);
    assert!(!editor.discard(&notes()));
    editor.typed(&notes(), "before");
    editor.left(&notes());
    assert_eq!(draft(&editor).text(), "before");
}

#[test]
fn a_file_left_while_it_was_saved_ends_once_saved_unless_more_was_typed() {
    for (typed, kept) in [("after", false), ("after, and more", true)] {
        let mut editor = saving("after");
        editor.typed(&notes(), typed);
        editor.left(&notes());
        let other = key("s1", "other.md");
        assert!(editor.answered("r1", &written("h2"), NOW, Some(&other)).is_some());
        assert_eq!(editor.draft(&notes()).is_some(), kept, "{typed}");
    }
}

#[test]
fn answers_go_by_their_request_in_any_order() {
    let mut editor = saving("after");
    let other = key("s1", "other.md");
    editor.edit(other.clone(), &read(json!({"path": "other.md"})));
    editor.typed(&other, "other");
    assert!(editor.save(&other, SaveMode::IfUnchanged, "r2").is_some());

    assert_eq!(
        editor.answered("r9", &written("h9"), NOW, None),
        None,
        "of another command"
    );
    assert!(editor.answered("r2", &conflict(), NOW, Some(&notes())).is_some());
    assert!(draft(&editor).saving());
    assert!(editor.answered("r1", &written("h2"), NOW, Some(&notes())).is_some());
    assert!(!draft(&editor).unsaved());
    assert_eq!(editor.draft(&other).unwrap().conflict(None), Some(Conflict::Refused));
    assert_eq!(editor.answered("r1", &conflict(), NOW, None), None, "answered already");
}

#[test]
fn a_save_without_the_version_written_leaves_none_to_compare_with() {
    let mut editor = saving("after");
    let Some(Answered::Saved(saved)) = editor.answered("r1", &result(json!({"ok": true})), NOW, Some(&notes())) else {
        panic!("saved");
    };
    assert_eq!(saved.stamp, None);
    assert_eq!(draft(&editor).conflict(Some(&read(json!({"hash": "h2"})))), None);
}

// A save that did not go through.

#[test]
fn a_save_refused_keeps_what_was_typed_and_says_why() {
    for (error, says) in [
        (json!("書けません"), "書けません"),
        (json!(null), "保存できませんでした。"),
    ] {
        let mut editor = saving("after");
        assert_eq!(
            editor.answered("r1", &result(json!({"ok": false, "error": error})), NOW, Some(&notes())),
            Some(Answered::NotSaved(notes()))
        );
        assert_eq!(draft(&editor).error(), Some(says));
        assert!(draft(&editor).unsaved() && !draft(&editor).saving());
        assert_eq!(
            sent(editor.save(&notes(), SaveMode::IfUnchanged, "r2")),
            ("after".into(), Some("h1".into()))
        );
        assert_eq!(draft(&editor).error(), None, "saved again");
    }
}

#[test]
fn a_save_that_could_not_be_sent_says_why_and_can_be_sent_again() {
    let mut editor = saving("after");
    editor.unsent("r1", "切れています");
    assert_eq!(draft(&editor).error(), Some("切れています"));
    assert!(editor.save(&notes(), SaveMode::IfUnchanged, "r2").is_some());
}

// Whether it was written is not known: its answer, late, is not taken for that of the save after it.
#[test]
fn a_lost_connection_ends_the_saves_and_keeps_what_was_typed() {
    let mut editor = saving("after");
    let other = key("s1", "other.md");
    editor.edit(other.clone(), &read(json!({"path": "other.md"})));
    editor.connection_lost();
    assert_eq!(draft(&editor).error(), Some(&*result_lost()));
    assert_eq!(editor.draft(&other).unwrap().error(), None, "it was not being saved");
    assert_eq!(draft(&editor).text(), "after");

    assert_eq!(
        sent(editor.save(&notes(), SaveMode::IfUnchanged, "r2")).1.as_deref(),
        Some("h1")
    );
    assert_eq!(editor.answered("r1", &written("h2"), NOW, Some(&notes())), None);
    assert!(draft(&editor).saving());
}

// The file changed since it was opened.

#[test]
fn a_file_changed_since_is_told_before_it_is_saved() {
    let editor = editing("after");
    assert_eq!(draft(&editor).conflict(Some(&read(json!({})))), None);
    assert_eq!(draft(&editor).conflict(Some(&read(json!({"hash": null})))), None);
    assert_eq!(draft(&editor).conflict(None), None, "not read yet");
    assert_eq!(
        draft(&editor).conflict(Some(&read(json!({"hash": "h2"})))),
        Some(Conflict::Changed)
    );
}

#[test]
fn a_save_refused_for_a_change_is_written_over_it_only_when_asked() {
    let mut editor = saving("after");
    assert!(editor.answered("r1", &conflict(), NOW, Some(&notes())).is_some());
    assert_eq!(draft(&editor).conflict(Some(&read(json!({})))), Some(Conflict::Refused));
    assert_eq!(draft(&editor).error(), None, "the conflict says it");
    assert_eq!(draft(&editor).text(), "after");

    // Saved as before, it is still compared with the version it was opened on.
    assert_eq!(
        sent(editor.save(&notes(), SaveMode::IfUnchanged, "r2")).1.as_deref(),
        Some("h1")
    );
    assert!(editor.answered("r2", &conflict(), NOW, Some(&notes())).is_some());

    assert_eq!(
        sent(editor.save(&notes(), SaveMode::Overwrite, "r3")),
        ("after".into(), None)
    );
    assert_eq!(
        draft(&editor).conflict(None),
        Some(Conflict::Refused),
        "until it is written"
    );
    assert!(editor.answered("r3", &written("h3"), NOW, Some(&notes())).is_some());
    assert_eq!(draft(&editor).conflict(Some(&read(json!({"hash": "h3"})))), None);
}

// Put back to the text it was opened on, it is still another than the one written since.
#[test]
fn a_changed_file_is_written_over_with_nothing_typed() {
    let mut editor = editing("before");
    assert_eq!(
        sent(editor.save(&notes(), SaveMode::Overwrite, "r1")),
        ("before".into(), None)
    );
}

// Leaving the editor, and the window.

#[test]
fn ending_a_draft_asks_first_only_with_something_typed() {
    let mut editor = editing("before");
    assert_eq!(editor.discarding(&notes()), Some(Leaving::Now));
    editor.typed(&notes(), "after");
    assert_eq!(editor.discarding(&notes()), Some(Leaving::Ask));
    assert!(editor.discard(&notes()));
    assert!(editor.draft(&notes()).is_none());
    assert_eq!(editor.discarding(&notes()), None);
}

// The person may have saved by the keys while the question was there.
#[test]
fn a_draft_saved_after_the_question_was_asked_is_not_ended_by_its_answer() {
    let mut editor = editing("after");
    assert_eq!(editor.discarding(&notes()), Some(Leaving::Ask));
    assert!(editor.save(&notes(), SaveMode::IfUnchanged, "r1").is_some());
    assert!(!editor.discard(&notes()));
    assert_eq!(draft(&editor).text(), "after");
}

#[test]
fn the_window_asks_before_it_closes_while_any_file_is_not_saved() {
    let mut editor = FileEditorController::default();
    assert_eq!(editor.leaving(), Leaving::Now);
    editor.edit(notes(), &read(json!({})));
    assert_eq!(editor.leaving(), Leaving::Now, "nothing typed");

    editor.typed(&notes(), "after");
    // Another file is open now.
    editor.left(&notes());
    assert_eq!(editor.leaving(), Leaving::Ask);
    assert!(editor.save(&notes(), SaveMode::IfUnchanged, "r1").is_some());
    assert_eq!(editor.leaving(), Leaving::Ask, "not written yet");
    assert!(editor.answered("r1", &written("h2"), NOW, None).is_some());
    assert_eq!(editor.leaving(), Leaving::Now);
}

// The session's other lives.

#[test]
fn a_cleared_session_takes_its_drafts_to_its_new_id_with_the_save_on_its_way() {
    let mut editor = saving("after");
    let elsewhere = [
        key("s3", "notes.md"),
        FileKey {
            machine: "m2".into(),
            ..notes()
        },
    ];
    // What was there is of a session that ended, and gives way.
    let moved = key("s2", "notes.md");
    for key in elsewhere.iter().chain([&moved]) {
        editor.edit(key.clone(), &read(json!({})));
        editor.typed(key, "another");
    }
    editor.move_session("m1", "s1", "s2");

    assert!(editor.draft(&notes()).is_none());
    assert_eq!(editor.draft(&moved).unwrap().text(), "after");
    assert!(editor.draft(&moved).unwrap().saving());
    for key in &elsewhere {
        assert_eq!(editor.draft(key).unwrap().text(), "another", "{key:?}");
    }

    let Some(Answered::Saved(saved)) = editor.answered("r1", &written("h2"), NOW, Some(&moved)) else {
        panic!("saved");
    };
    assert_eq!(saved.key, moved);
    assert!(!editor.draft(&moved).unwrap().unsaved());
}

#[test]
fn what_is_forgotten_is_neither_asked_about_nor_brought_back_by_a_late_answer() {
    let mut editor = saving("after");
    editor.forget();
    assert_eq!(editor.leaving(), Leaving::Now);
    assert_eq!(editor.answered("r1", &written("h2"), NOW, Some(&notes())), None);
    assert!(editor.draft(&notes()).is_none());
}
