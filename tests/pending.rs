// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui::pending::{PendingRef, match_recorded, recorded, recorded_with_files, saved_name};
use gasho_gpui::state::{TranscriptBlock, TranscriptEntry, TranscriptRole};

fn entry(role: TranscriptRole, blocks: Vec<TranscriptBlock>) -> TranscriptEntry {
    TranscriptEntry {
        uuid: String::new(),
        ts: None,
        role,
        blocks: blocks.into(),
        interrupted: false,
        is_sidechain: false,
        compaction: None,
        queued: false,
        stop_blocked: false,
        unreadable: false,
    }
}

fn text(role: TranscriptRole, text: &str) -> TranscriptEntry {
    entry(role, vec![TranscriptBlock::Text { text: text.into() }])
}

fn tool_result() -> TranscriptEntry {
    entry(
        TranscriptRole::User,
        vec![TranscriptBlock::ToolResult {
            tool_use_id: Some("t".into()),
            content: "ok".into(),
            is_error: false,
        }],
    )
}

#[test]
fn a_message_is_shown_once_a_user_entry_after_it_holds_its_first_characters() {
    let entries = vec![
        text(TranscriptRole::User, "テストを 回して"),
        text(TranscriptRole::Assistant, "はい"),
    ];
    assert!(recorded("テストを回して", 0, &entries, 0));
    // Recorded before it was sent: an earlier message of the same words.
    assert!(!recorded("テストを回して", 1, &entries, 0));
    // The index counts from the start of the whole conversation.
    assert!(recorded("テストを回して", 10, &entries, 10));
}

#[test]
fn the_results_of_tools_are_not_the_message() {
    let entries = vec![tool_result()];
    assert!(!recorded("続けて", 0, &entries, 0));
    let entries = vec![tool_result(), text(TranscriptRole::User, "続けて")];
    assert!(recorded("続けて", 0, &entries, 0));
}

#[test]
fn shell_commands_slash_commands_and_subagents() {
    let shell = vec![text(TranscriptRole::User, "<bash-input>ls -la</bash-input>")];
    assert!(recorded("!ls -la", 0, &shell, 0));
    let command = vec![text(TranscriptRole::System, "/compact で要約しました")];
    assert!(recorded("/compact", 0, &command, 0));
    assert!(!recorded("compact", 0, &command, 0));
    let mut sidechain = text(TranscriptRole::User, "調べて");
    sidechain.is_sidechain = true;
    assert!(!recorded("調べて", 0, &[sidechain], 0));
}

#[test]
fn attachment_messages_clear_once_transcript_records_them() {
    // Text + attachments matches by the text head, even when queued while working.
    let with_text = vec![text(
        TranscriptRole::User,
        "この画像を見て\n\n@/home/me/.gasho/attachments/s1/123-1-shot.png",
    )];
    assert!(recorded_with_files("この画像を見て", true, 0, &with_text, 0));
    assert!(!recorded_with_files("この画像を見て", true, 1, &with_text, 0));

    // Attachments-only message matches by `/gasho/attachments/` in a user entry.
    let files_only = vec![text(
        TranscriptRole::User,
        "@/home/me/.local/share/gasho/attachments/s1/123-1-report.pdf",
    )];
    assert!(recorded_with_files("", true, 0, &files_only, 0));
    assert!(!recorded_with_files("", false, 0, &files_only, 0));
    assert!(!recorded_with_files("", true, 1, &files_only, 0));

    // Sidechain or assistant entries mentioning `/gasho/attachments/` do not clear the pending bubble.
    let assistant = vec![text(TranscriptRole::Assistant, "Saved to /tmp/gasho/attachments/x.txt")];
    assert!(!recorded_with_files("", true, 0, &assistant, 0));
}

#[test]
fn match_recorded_tracks_multiple_attachment_messages_one_to_one() {
    let f_a = vec!["first shot.png".to_owned()];
    let f_b = vec!["second report.pdf".to_owned()];
    let pending = vec![
        PendingRef {
            text: "",
            files: &f_a,
            after: 0,
        },
        PendingRef {
            text: "",
            files: &f_b,
            after: 0,
        },
    ];

    let after_a = vec![text(
        TranscriptRole::User,
        "@/home/me/.gasho/attachments/s1/100-1-first_shot.png",
    )];
    assert_eq!(match_recorded(&pending, &after_a, 0), vec![true, false]);

    let after_both = vec![
        text(
            TranscriptRole::User,
            "@/home/me/.gasho/attachments/s1/100-1-first_shot.png",
        ),
        text(
            TranscriptRole::User,
            "@/home/me/.gasho/attachments/s1/101-1-second_report.pdf",
        ),
    ];
    assert_eq!(match_recorded(&pending, &after_both, 0), vec![true, true]);
}

#[test]
fn match_recorded_checks_attachment_names_with_same_text_and_does_not_reuse_entries() {
    let f_a = vec!["a.png".to_owned()];
    let f_b = vec!["b.png".to_owned()];
    let with_text = vec![
        PendingRef {
            text: "見て",
            files: &f_a,
            after: 0,
        },
        PendingRef {
            text: "見て",
            files: &f_b,
            after: 0,
        },
    ];
    let entries = vec![text(
        TranscriptRole::User,
        "見て\n\n@/home/me/.gasho/attachments/s1/100-1-a.png",
    )];
    assert_eq!(match_recorded(&with_text, &entries, 0), vec![true, false]);

    // Two identical attachment-only sends require two distinct recorded entries.
    let dup = vec![
        PendingRef {
            text: "",
            files: &f_a,
            after: 0,
        },
        PendingRef {
            text: "",
            files: &f_a,
            after: 0,
        },
    ];
    let one_entry = vec![text(
        TranscriptRole::User,
        "@/home/me/.gasho/attachments/s1/100-1-a.png",
    )];
    assert_eq!(match_recorded(&dup, &one_entry, 0), vec![true, false]);
    let two_entries = vec![
        text(TranscriptRole::User, "@/home/me/.gasho/attachments/s1/100-1-a.png"),
        text(TranscriptRole::User, "@/home/me/.gasho/attachments/s1/101-1-a.png"),
    ];
    assert_eq!(match_recorded(&dup, &two_entries, 0), vec![true, true]);
}

#[test]
fn saved_name_matches_daemon_sanitization() {
    assert_eq!(saved_name("dir/my photo (1).png"), "my_photo_1_.png");
    assert_eq!(saved_name("日本語.pdf"), "日本語.pdf");
    assert_eq!(saved_name("..."), "file");
}
