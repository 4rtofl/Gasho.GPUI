// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui_core::pending::{
    PendingRef, SentAs, match_recorded, not_recorded_yet, recorded, recorded_with_files, saved_name,
};
use gasho_gpui_core::state::{TranscriptBlock, TranscriptEntry, TranscriptRole};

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
    entry(
        role,
        vec![TranscriptBlock::Text {
            text: text.into(),
            cards: Vec::new(),
        }],
    )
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

fn at(role: TranscriptRole, said: &str, ts: Option<&str>) -> TranscriptEntry {
    TranscriptEntry {
        ts: ts.map(Into::into),
        ..text(role, said)
    }
}

/// 2026-12-22T00:00:00Z.
const SENT: f64 = 1_797_897_600_000.;

fn sent<'a>(text: &'a str, files: &'a [String], after: u64) -> SentAs<'a> {
    SentAs {
        text,
        files,
        after,
        at: SENT,
    }
}

// gasho-web's `isAsSent`: the whole text, and not its first characters alone.
#[test]
fn a_message_whose_result_was_lost_is_shown_by_an_entry_of_its_whole_text_only() {
    let shown = |sent_text: &str, role, said: &str| {
        not_recorded_yet(&[sent(sent_text, &[], 0)], &[at(role, said, None)], 0) == [None]
    };
    assert!(shown(
        "テストを回して\n直して",
        TranscriptRole::User,
        "テストを回して 直して"
    ));
    assert!(!shown("はい", TranscriptRole::User, "はい、お願いします"));
    let head = "一二三四五六七八九十一二三四五六七八九十一二三四五";
    assert!(!shown(&format!("{head}甲"), TranscriptRole::User, &format!("{head}乙")));
    assert!(!shown("はい", TranscriptRole::Assistant, "はい"));

    assert!(shown("!ls -a", TranscriptRole::User, "<bash-input>ls -a</bash-input>"));
    assert!(!shown("!ls -a", TranscriptRole::User, "ls -a"));
    assert!(shown("/compact 短く", TranscriptRole::System, "/compact 短く"));
    assert!(!shown("/compact 短く", TranscriptRole::System, "/compact 短くして"));
    assert!(!shown("compact", TranscriptRole::System, "compact"));

    let mut beside = at(TranscriptRole::User, "はい", None);
    beside.is_sidechain = true;
    assert_eq!(not_recorded_yet(&[sent("はい", &[], 0)], &[beside], 0), [Some(0)]);
}

// gasho-web's `recordedAsSent`: the working server's clock tells, where the entry has its time.
#[test]
fn an_entry_of_before_a_message_was_sent_is_not_the_message() {
    let entries = |ts| [at(TranscriptRole::User, "続けて", ts)];
    let left = |ts| not_recorded_yet(&[sent("続けて", &[], 0)], &entries(ts), 0);
    assert_eq!(left(Some("2026-12-21T23:59:59.999Z")), [Some(0)]);
    assert_eq!(left(Some("2026-12-22T00:00:00.000Z")), [None]);
    assert_eq!(left(None), [None]);
}

#[test]
fn an_entry_with_other_files_is_not_the_message() {
    const DIR: &str = "/home/me/.local/share/gasho/attachments/s1";
    let files = ["図 1.png".to_owned(), "b.txt".to_owned()];
    let left = |sent_text: &str, files: &[String], said: String| {
        not_recorded_yet(
            &[sent(sent_text, files, 0)],
            &[at(TranscriptRole::User, &said, None)],
            0,
        )
    };
    let said = |text: &str, names: [&str; 2]| format!("{text}\n@{DIR}/{}\n@{DIR}/{}", names[0], names[1]);
    assert_eq!(
        left("見て", &files, said("見て", ["17-1-図_1.png", "17-2-b.txt"])),
        [None],
        "as gasho-daemon saves them"
    );
    assert_eq!(left("", &files, said("", ["17-1-図_1.png", "17-2-b.txt"])), [None]);
    assert_eq!(
        left("見て", &files, said("見て", ["17-1-図_1.png", "17-2-c.txt"])),
        [Some(0)]
    );
    assert_eq!(
        left("見て", &files, said("見て", ["17-1-b.txt", "17-2-図_1.png"])),
        [Some(0)]
    );
    assert_eq!(left("見て", &files, "見て".into()), [Some(0)]);
    assert_eq!(
        left("見て", &[], said("見て", ["17-1-図_1.png", "17-2-b.txt"])),
        [Some(0)]
    );
}

// gasho-web's `notRecordedYet`: each entry is of one message, also once the message it was of is no longer kept.
#[test]
fn an_entry_shows_one_of_the_messages_of_the_same_words() {
    let entries = [
        at(TranscriptRole::User, "続けて", None),
        at(TranscriptRole::Assistant, "はい", None),
    ];
    let list = [sent("続けて", &[], 40), sent("続けて", &[], 40)];
    let left = not_recorded_yet(&list, &entries, 40);
    assert_eq!(left, [None, Some(41)]);
    assert_eq!(
        not_recorded_yet(&[sent("続けて", &[], left[1].unwrap())], &entries, 40),
        [Some(41)],
        "read again"
    );
    // One sent after the entries read keeps its place, and those read again from further on have the rest.
    assert_eq!(not_recorded_yet(&[sent("続けて", &[], 45)], &entries, 40), [Some(45)]);
    assert_eq!(not_recorded_yet(&[sent("続けて", &[], 5)], &entries, 40), [None]);
}
