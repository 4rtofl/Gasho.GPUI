use gasho_gpui::state::{SentFiles, TranscriptBlock, TranscriptEntry, TranscriptRole};
use gasho_gpui::transcript_group::{At, Call, Item, ShellOutput, group, shell_command, shell_output};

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
    }
}

fn text(t: &str) -> TranscriptBlock {
    TranscriptBlock::Text { text: t.into() }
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

#[test]
fn a_tool_call_alone_is_a_single_tool_with_its_result() {
    let entries = [
        user(vec![text("ls please")]),
        claude(vec![call("t1", "Bash")]),
        user(vec![result("t1", false)]),
        claude(vec![text("done")]),
    ];
    assert_eq!(
        group(&entries),
        [
            Item::Message {
                entry: 0,
                blocks: vec![0]
            },
            Item::SingleTool(Call {
                at: at(1, 0),
                result: Some(at(2, 0)),
                is_error: false,
            }),
            Item::Message {
                entry: 3,
                blocks: vec![0]
            },
        ]
    );
}

#[test]
fn tool_calls_in_a_row_with_their_results_between_are_one_run_that_counts_its_errors() {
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
    assert!(matches!(items[1], Item::Message { entry: 5, .. }));
}

#[test]
fn text_breaks_a_run() {
    let entries = [
        claude(vec![call("t1", "Read")]),
        claude(vec![text("now")]),
        claude(vec![call("t2", "Bash")]),
    ];
    let items = group(&entries);
    assert!(matches!(items[0], Item::SingleTool(_)));
    assert!(matches!(items[1], Item::Message { entry: 1, .. }));
    assert!(matches!(items[2], Item::SingleTool(_)));
}

#[test]
fn a_subagent_s_calls_are_not_run_together_with_the_session_s() {
    let mut side = claude(vec![call("t2", "Read")]);
    side.is_sidechain = true;
    let mut side2 = claude(vec![call("t3", "Read")]);
    side2.is_sidechain = true;
    let items = group(&[claude(vec![call("t1", "Task")]), side, side2]);
    assert!(matches!(items[0], Item::SingleTool(_)));
    assert!(matches!(items[1], Item::ToolRun { is_sidechain: true, .. }));
}

#[test]
fn files_claude_sent_are_shown_on_their_own_and_not_run_with_the_calls() {
    let send = TranscriptBlock::ToolUse {
        id: Some("t2".into()),
        name: "SendUserFile".into(),
        input: "{}".into(),
        summary: None,
        sent: Some(Box::new(SentFiles {
            files: vec![],
            caption: None,
            attach: false,
        })),
    };
    let entries = [
        claude(vec![call("t1", "Bash")]),
        claude(vec![send]),
        user(vec![result("t2", false)]),
        claude(vec![call("t3", "Bash")]),
    ];
    let items = group(&entries);
    assert_eq!(items.len(), 3, "{items:?}");
    assert!(matches!(items[0], Item::SingleTool(_)));
    assert_eq!(items[1], Item::SentFiles(at(1, 0)));
    assert!(matches!(items[2], Item::SingleTool(_)));
}

#[test]
fn the_error_of_sending_files_stays_under_them() {
    let send = TranscriptBlock::ToolUse {
        id: Some("t2".into()),
        name: "SendUserFile".into(),
        input: "{}".into(),
        summary: None,
        sent: Some(Box::new(SentFiles {
            files: vec![],
            caption: None,
            attach: false,
        })),
    };
    let entries = [claude(vec![send]), user(vec![result("t2", true)])];
    assert_eq!(
        group(&entries),
        [Item::SentFiles(at(0, 0)), Item::OrphanResult(at(1, 0))]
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
    assert_eq!(items[0], Item::OrphanResult(at(0, 0)));
    assert!(matches!(items[1], Item::SingleTool(Call { result: None, .. })));
    assert_eq!(items[2], Item::OrphanResult(at(2, 0)));
    assert!(matches!(items[3], Item::SingleTool(_)));
}

#[test]
fn a_compaction_takes_its_summary() {
    let mut mark = entry(TranscriptRole::System, vec![]);
    mark.compaction = Some("mark".into());
    let mut summary = user(vec![text("what happened")]);
    summary.compaction = Some("summary".into());
    let mut alone = entry(TranscriptRole::System, vec![]);
    alone.compaction = Some("mark".into());
    let items = group(&[mark, summary, claude(vec![text("go on")]), alone]);
    assert_eq!(
        items[0],
        Item::Compaction {
            entry: 0,
            summary: Some("what happened".into())
        }
    );
    assert!(matches!(items[1], Item::Message { entry: 2, .. }));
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
fn an_interruption_is_a_message_of_its_own() {
    let mut stop = user(vec![]);
    stop.interrupted = true;
    assert_eq!(
        group(&[stop]),
        [Item::Message {
            entry: 0,
            blocks: vec![]
        }]
    );
}
