// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui_core::state::{SentFiles, TranscriptBlock, TranscriptEntry, TranscriptRole};
use gasho_gpui_core::transcript_group::{
    At, Call, CallState, Item, Part, ShellOutput, group, shell_command, shell_output,
};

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

fn text(t: &str) -> TranscriptBlock {
    TranscriptBlock::Text {
        text: t.into(),
        cards: Vec::new(),
    }
}

fn call(id: &str, name: &str) -> TranscriptBlock {
    TranscriptBlock::ToolUse {
        id: Some(id.into()),
        name: name.into(),
        input: "{}".into(),
        summary: Some(format!("{name} {id}")),
        sent: None,
    }
}

fn result(id: &str, is_error: bool) -> TranscriptBlock {
    TranscriptBlock::ToolResult {
        tool_use_id: Some(id.into()),
        content: "out".into(),
        is_error,
    }
}

fn user(blocks: Vec<TranscriptBlock>) -> TranscriptEntry {
    entry(TranscriptRole::User, blocks)
}

fn claude(blocks: Vec<TranscriptBlock>) -> TranscriptEntry {
    entry(TranscriptRole::Assistant, blocks)
}

fn at(entry: usize, block: usize) -> At {
    At { entry, block }
}

fn entry_of(entry: usize, parts: Vec<Part>) -> Item {
    Item::Entry { entry, parts }
}

fn sending(id: &str) -> TranscriptBlock {
    TranscriptBlock::ToolUse {
        id: Some(id.into()),
        name: "SendUserFile".into(),
        input: "{}".into(),
        summary: None,
        sent: Some(Box::new(SentFiles {
            files: vec![],
            caption: None,
            attach: false,
        })),
    }
}

#[test]
fn a_tool_call_alone_is_its_entry_with_its_result() {
    let entries = [
        user(vec![text("ls please")]),
        claude(vec![call("t1", "Bash")]),
        user(vec![result("t1", false)]),
        claude(vec![text("done")]),
    ];
    assert_eq!(
        group(&entries),
        [
            entry_of(0, vec![Part::Said(0)]),
            entry_of(
                1,
                vec![Part::Call(Call {
                    at: at(1, 0),
                    result: Some(at(2, 0)),
                    is_error: false,
                    awaited: false,
                })]
            ),
            entry_of(3, vec![Part::Said(0)]),
        ]
    );
}

#[test]
fn entries_of_nothing_but_calls_in_a_row_with_their_results_between_are_one_run_that_counts_its_errors() {
    let entries = [
        claude(vec![call("t1", "Read")]),
        user(vec![result("t1", false)]),
        claude(vec![call("t2", "Bash"), call("t3", "Edit")]),
        user(vec![result("t2", true)]),
        user(vec![result("t3", true)]),
        claude(vec![text("fixed")]),
    ];
    let items = group(&entries);
    assert_eq!(items.len(), 2);
    let Item::ToolRun {
        calls,
        error_count,
        is_sidechain,
    } = &items[0]
    else {
        panic!("{items:?}")
    };
    assert_eq!(calls.len(), 3);
    assert_eq!(*error_count, 2);
    assert!(!is_sidechain);
    assert_eq!(calls.last().unwrap().at, at(2, 1));
    assert_eq!(calls[1].result, Some(at(3, 0)));
    assert_eq!(items[1], entry_of(5, vec![Part::Said(0)]));
}

#[test]
fn two_calls_of_one_entry_are_a_run() {
    let items = group(&[claude(vec![call("t1", "Read"), call("t2", "Read")])]);
    assert!(matches!(&items[..], [Item::ToolRun { calls, .. }] if calls.len() == 2));
}

#[test]
fn an_entry_of_text_and_calls_is_one_row_that_breaks_the_run() {
    let entries = [
        claude(vec![call("t1", "Read")]),
        claude(vec![text("now"), call("t2", "Bash")]),
        claude(vec![call("t3", "Bash")]),
    ];
    let items = group(&entries);
    assert_eq!(items.len(), 3, "{items:?}");
    assert!(matches!(&items[0], Item::Entry { entry: 0, parts } if matches!(parts[..], [Part::Call(_)])));
    assert!(
        matches!(&items[1], Item::Entry { entry: 1, parts } if matches!(parts[..], [Part::Said(0), Part::Call(_)]))
    );
    assert!(matches!(&items[2], Item::Entry { entry: 2, parts } if matches!(parts[..], [Part::Call(_)])));
}

#[test]
fn a_subagent_s_calls_are_not_run_together_with_the_session_s() {
    let mut side = claude(vec![call("t2", "Read")]);
    side.is_sidechain = true;
    let mut side2 = claude(vec![call("t3", "Read")]);
    side2.is_sidechain = true;
    let items = group(&[claude(vec![call("t1", "Task")]), side, side2]);
    assert!(matches!(items[0], Item::Entry { entry: 0, .. }));
    assert!(matches!(items[1], Item::ToolRun { is_sidechain: true, .. }));
}

#[test]
fn files_claude_sent_are_their_entry_s_and_not_run_with_the_calls() {
    let entries = [
        claude(vec![call("t1", "Bash")]),
        claude(vec![sending("t2")]),
        user(vec![result("t2", false)]),
        claude(vec![call("t3", "Bash")]),
    ];
    let items = group(&entries);
    assert_eq!(items.len(), 3, "{items:?}");
    assert!(matches!(items[0], Item::Entry { entry: 0, .. }));
    assert_eq!(items[1], entry_of(1, vec![Part::Sent { block: 0, error: None }]));
    assert!(matches!(items[2], Item::Entry { entry: 3, .. }));
}

#[test]
fn the_error_of_sending_files_goes_with_them() {
    let entries = [claude(vec![sending("t2")]), user(vec![result("t2", true)])];
    assert_eq!(
        group(&entries),
        [entry_of(
            0,
            vec![Part::Sent {
                block: 0,
                error: Some(at(1, 0))
            }]
        )]
    );
}

#[test]
fn a_result_whose_call_is_not_loaded_is_shown_on_its_own() {
    let orphan = TranscriptBlock::ToolResult {
        tool_use_id: None,
        content: "x".into(),
        is_error: true,
    };
    let entries = [
        user(vec![result("older", false)]),
        claude(vec![call("t1", "Bash")]),
        user(vec![orphan]),
        claude(vec![call("t2", "Bash")]),
    ];
    let items = group(&entries);
    assert_eq!(items[0], entry_of(0, vec![Part::Result(0)]));
    assert!(
        matches!(&items[1], Item::Entry { entry: 1, parts } if matches!(parts[..], [Part::Call(Call { result: None, .. })]))
    );
    assert_eq!(items[2], entry_of(2, vec![Part::Result(0)]));
    assert!(matches!(items[3], Item::Entry { entry: 3, .. }));
}

#[test]
fn an_entry_that_cannot_be_read_says_so_in_its_place_and_breaks_the_run() {
    let mut unreadable = entry(TranscriptRole::System, vec![]);
    unreadable.unreadable = true;
    let entries = [
        claude(vec![call("t1", "Read")]),
        unreadable,
        claude(vec![call("t2", "Read")]),
        entry(TranscriptRole::Assistant, vec![]),
    ];
    let items = group(&entries);
    assert_eq!(items.len(), 3, "{items:?}");
    assert_eq!(items[1], entry_of(1, vec![]));
    // An entry of nothing shows nothing.
    assert!(matches!(items[2], Item::Entry { entry: 2, .. }));
}

#[test]
fn a_call_runs_until_someone_writes_after_it() {
    let mut note = entry(TranscriptRole::System, vec![text("background work ended")]);
    note.ts = None;
    let mut side = user(vec![text("subagent prompt")]);
    side.is_sidechain = true;
    let entries = [
        claude(vec![call("t1", "Bash")]),
        claude(vec![text("meanwhile"), call("t2", "Bash")]),
        note,
        side,
    ];
    let items = group(&entries);
    let call_of = |item: &Item| match item {
        Item::Entry { parts, .. } => parts.iter().find_map(|p| match p {
            Part::Call(c) => Some(*c),
            _ => None,
        }),
        _ => None,
    };
    let first = call_of(&items[0]).unwrap();
    let second = call_of(&items[1]).unwrap();
    // Claude wrote after the first: it stopped without its result. Claude Code's notes and a subagent's words do not end the second.
    assert_eq!(first.state(true), CallState::Stopped);
    assert_eq!(second.state(true), CallState::Running);
    assert_eq!(second.state(false), CallState::Stopped);
    let done = group(&[claude(vec![call("t1", "Bash")]), user(vec![result("t1", false)])]);
    assert_eq!(call_of(&done[0]).unwrap().state(true), CallState::Success);
    let failed = group(&[claude(vec![call("t1", "Bash")]), user(vec![result("t1", true)])]);
    assert_eq!(call_of(&failed[0]).unwrap().state(false), CallState::Error);
}

#[test]
fn a_compaction_takes_its_summary() {
    let mut mark = entry(TranscriptRole::System, vec![text("Conversation compacted")]);
    mark.compaction = Some("mark".into());
    let mut summary = user(vec![text("what happened")]);
    summary.compaction = Some("summary".into());
    let mut alone = entry(TranscriptRole::System, vec![text("Conversation compacted")]);
    alone.compaction = Some("mark".into());
    let items = group(&[mark, summary, claude(vec![text("go on")]), alone]);
    assert_eq!(
        items[0],
        Item::Compaction {
            entry: 0,
            summary: Some("what happened".into())
        }
    );
    assert_eq!(items[1], entry_of(2, vec![Part::Said(0)]));
    assert_eq!(
        items[2],
        Item::Compaction {
            entry: 3,
            summary: None
        }
    );
}

#[test]
fn a_shell_command_takes_its_output() {
    let entries = [
        user(vec![text("<bash-input>ls</bash-input>")]),
        user(vec![text(
            "<bash-stdout>a\nb</bash-stdout><bash-stderr>oops</bash-stderr>",
        )]),
    ];
    assert_eq!(
        group(&entries),
        [Item::Shell {
            entry: 0,
            command: Some("ls".into()),
            output: Some(ShellOutput {
                stdout: "a\nb".into(),
                stderr: "oops".into()
            }),
        }]
    );
    assert_eq!(shell_command("hello"), None);
    assert_eq!(shell_output("<bash-stdout>cut sh").unwrap().stdout, "cut sh");
}

#[test]
fn an_interruption_is_an_entry_of_its_own() {
    let mut stop = user(vec![text("[Request interrupted by user]")]);
    stop.interrupted = true;
    assert_eq!(group(&[stop]), [entry_of(0, vec![Part::Said(0)])]);
}
