// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! 完了の条件 2 and 11 of a session's screen, as full as it gets (4rtofl/Gasho.GPUI#829): the buttons under the message,
//! what the message box holds over the keyboard, why an answer was not taken, and the names over the conversation; and
//! 10, that they stay as they were elsewhere.

use gasho_gpui::attachment::IncomingFile;

use super::super::super::{Answer, CLONE_AS, CLONE_REPO, MAX_INPUT};
use super::*;

/// The width of the text of the line, and of two at least, of `text-xs`.
const TWO_LINES: Pixels = px(28.);

/// The window of [`window`], `changes` made to s1, which switches all a session can.
fn window_with(app: &mut TestAppContext, touch: bool, changes: Value) -> (Entity<Root>, &mut VisualTestContext) {
    window_of(app, touch, &["plan", "goal", "orchestration"], changes)
}

/// [`window_with`], on a working server that switches `tools` besides Claude Code's own.
fn window_of<'a>(
    app: &'a mut TestAppContext,
    touch: bool,
    tools: &[&str],
    changes: Value,
) -> (Entity<Root>, &'a mut VisualTestContext) {
    let (root, cx) = window(app, touch, 0);
    let own = ["model", "effort", "ultracode", "fast", "files", "background", "shell"];
    let features = [&own[..], tools].concat();
    let mut session = json!({
        "sessionId": "s1", "managed": true, "cwd": "/r1", "status": "idle", "model": "既定（Opus 5.5）",
        "effort": "medium", "worktree": {"path": "/r1", "repo": "/r1", "branch": "s1"},
    });
    let all = session.as_object_mut().expect("a session");
    all.extend(changes.as_object().expect("what to change").clone());
    let machine = json!([{
        "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.60.0",
        "features": features,
        "models": [{"id": "default", "name": "既定（Opus 5.5）"}, {"id": "opus", "name": "Opus 5.5"}],
        "sessions": [session],
    }]);
    root.update(cx, |root, cx| {
        let Screen::Connected(live) = &mut root.screen else {
            unreachable!("the tests' window is connected")
        };
        live.machines.list = serde_json::from_value(machine).expect("a machine");
        root.sync_forms(cx);
    });
    settle(&root, cx);
    (root, cx)
}

/// `n` tasks in the background.
fn tasks(n: usize) -> Value {
    let task = |i: usize| json!({"id": format!("b{i}"), "kind": "shell", "title": format!("試験 {i} を流す")});
    json!((0..n).map(task).collect::<Vec<_>>())
}

fn write(root: &Entity<Root>, cx: &mut VisualTestContext, text: &str) {
    let field = input(root, cx);
    field.update(cx, |field, cx| field.set_text_at(text, text.len(), cx));
    settle(root, cx);
}

/// The buttons under the message, the first first.
const BUTTONS: [&str; 7] = [
    "shell-mark",
    "plus-menu-button",
    "attach-files",
    "pick-model",
    "pick-effort",
    "pick-tools",
    "toggle-background",
];

/// Where each of them that is drawn is.
fn buttons(cx: &mut VisualTestContext) -> Vec<(&'static str, Bounds<Pixels>)> {
    let drawn = BUTTONS.map(|name| cx.debug_bounds(name).map(|bounds| (name, bounds)));
    drawn.into_iter().flatten().collect()
}

// 完了の条件 11: of the buttons, whichever are lit.
#[test]
fn the_buttons_under_the_message_stay_clear_of_the_one_that_sends() {
    let long = "a".repeat(MAX_INPUT - 10);
    let full = |background: usize| {
        json!({"effort": "xhigh", "ultracode": true, "fast": true, "plan": true, "orchestration": true,
            "background": tasks(background)})
    };
    let rows = [
        ("the default model", json!({"ultracode": true}), "", 3),
        ("all lit", full(0), "", 3),
        ("work in the background", full(2), "", 4),
        ("much of it", full(12), "", 4),
        ("a long text", full(12), long.as_str(), 4),
        ("a shell command", full(12), "!ls", 5),
    ];
    for (what, changes, text, least) in rows {
        let mut app = TestAppContext::single();
        let (root, cx) = window_with(&mut app, true, changes);
        write(&root, cx, text);
        let (buttons, send) = (buttons(cx), laid(cx, "send"));
        assert!(buttons.len() >= least, "{what}: {buttons:?}");
        for pair in buttons.windows(2) {
            assert!(pair[0].1.right() <= pair[1].1.left(), "{what}: {pair:?}");
        }
        let (name, last) = buttons.last().expect("a button");
        assert!(last.right() <= send.left(), "{what}: {name} at {last:?}, over {send:?}");
        assert!(send.right() <= px(WIDTH), "{what}: {send:?}");
        for (name, bounds) in &buttons {
            assert!(bounds.size.width >= px(24.), "{what}: {name} at {bounds:?}");
        }
    }
}

// 完了の条件 10, of 11.
#[test]
fn the_buttons_under_the_message_are_as_wide_as_before_on_a_device_not_used_by_touch() {
    let mut app = TestAppContext::single();
    // Among the tools of every agent they are cut on any device (4rtofl/Gasho.GPUI#1154).
    let (_, cx) = window_of(&mut app, false, &[], json!({"ultracode": true}));
    let narrow = laid(cx, "pick-model").size.width;
    cx.simulate_resize(size(px(600.), px(HEIGHT)));
    cx.run_until_parked();
    assert_eq!(laid(cx, "pick-model").size.width, narrow, "it is not cut for room");
}

/// `files` pictures in the message box, and `lines` lines written.
fn fill(root: &Entity<Root>, cx: &mut VisualTestContext, files: usize, lines: usize) {
    let photo = |i: usize| IncomingFile {
        name: format!("写真 {i} の長い名前の画像.jpeg"),
        mime: Some("image/jpeg".into()),
        dedup: None,
        bytes: vec![0; 2_000_000],
    };
    root.update(cx, |root, _| {
        let detail = root.detail_mut().expect("the session is open");
        let added = detail
            .attachments
            .add_incoming((0..files).map(photo).collect(), Vec::new(), false);
        assert_eq!(added.added_ids.len(), files);
    });
    let text: Vec<String> = (1..=lines).map(|i| format!("{i} 行め")).collect();
    write(root, cx, &text.join("\n"));
}

// 完了の条件 2: whatever the message box holds.
#[test]
fn what_the_message_box_holds_is_kept_over_the_keyboard() {
    let waiting = |n: usize| {
        let one = |i: usize| json!({"id": format!("q{i}"), "text": format!("{i} 番目の指示"), "next": true});
        json!((0..n).map(one).collect::<Vec<_>>())
    };
    let busy = |queued: usize, background: usize| json!({"status": "busy", "queuedInputs": waiting(queued), "background": tasks(background)});
    let boxes = [
        ("3 photos", json!({}), 3, 10),
        ("5 photos", json!({}), 5, 30),
        ("what waits", busy(5, 0), 0, 30),
        ("what waits and photos", busy(5, 0), 5, 30),
        ("work in the background", busy(0, 5), 0, 30),
        ("all of it", busy(5, 5), 5, 30),
    ];
    for (what, changes, files, lines) in boxes {
        let mut app = TestAppContext::single();
        let (root, cx) = window_with(&mut app, true, changes);
        root.update(cx, |root, _| {
            let mut transcript = root.detail_mut().expect("open").transcript_mut();
            transcript.loaded = true;
            transcript.turns =
                serde_json::from_value(json!([{"index": 0, "uuid": "e0", "prompt": "最初"}])).expect("a turn");
        });
        let at = laid(cx, "message-input").center();
        tap(cx, at);
        fill(&root, cx, files, lines);
        see(&root, cx, KEYBOARD);
        settle(&root, cx);
        let [send, held, text] = ["send", "message-box", "message-input"].map(|selector| laid(cx, selector));
        assert!(send.bottom() <= px(KEYBOARD), "{what}: it is sent from {send:?}");
        assert!(held.bottom() <= px(KEYBOARD), "{what}: {held:?}");
        assert!(held.top() >= laid(cx, "top-bar").bottom(), "{what}: {held:?}");
        assert!(text.size.height >= px(40.), "{what}: a line is seen in {text:?}");
        assert!(text.bottom() <= send.top(), "{what}: {text:?}, over {send:?}");
    }
}

// 完了の条件 11: the instruction being read, said over the conversation, is not said over the files in a message box as
// high as the conversation.
#[test]
fn the_instruction_being_read_is_not_said_over_a_message_box_as_high_as_the_conversation() {
    let lines: Vec<String> = (0..200).map(|i| format!("{i} 行目")).collect();
    let entries = vec![
        json!({"uuid": "e0", "role": "user", "blocks": [{"type": "text", "text": "直して"}]}),
        json!({"uuid": "a0", "role": "assistant", "blocks": [{"type": "text", "text": lines.join("\n\n")}]}),
    ];
    let mut app = TestAppContext::single();
    let (root, cx) = window_saying(&mut app, true, entries);
    root.update(cx, |root, _| {
        root.detail_mut().expect("the session is open").scroll_to_bottom()
    });
    let opens = |cx: &mut VisualTestContext| {
        settle(&root, cx);
        let pill = laid(cx, "sent-prompts-pill").center();
        tap(cx, pill);
        settle(&root, cx);
        let open = root.read_with(cx, |root, _| root.popover == Some(Popover::SentPrompts));
        root.update(cx, |root, _| root.popover = None);
        open
    };
    see(&root, cx, KEYBOARD);
    assert!(opens(cx), "it is there to touch");
    fill(&root, cx, 5, 30);
    assert!(!opens(cx), "the files are under it");
    see(&root, cx, HEIGHT - FOOT);
    assert!(opens(cx), "it comes back with the room");
}

// 完了の条件 2 and 10: with room for it, and elsewhere, the message is as high as it was.
#[test]
fn a_long_message_is_as_high_as_before_where_there_is_room() {
    for (touch, foot, files) in [(true, HEIGHT - FOOT, 3), (true, KEYBOARD, 0), (false, KEYBOARD, 3)] {
        let mut app = TestAppContext::single();
        let (root, cx) = window_with(&mut app, touch, json!({}));
        fill(&root, cx, files, 30);
        see(&root, cx, foot);
        settle(&root, cx);
        assert_eq!(
            laid(cx, "message-input").size.height,
            px(224.),
            "{touch} {foot} {files}"
        );
    }
}

/// What gasho-daemon says of an answer it could not give.
const REFUSED: &str =
    "ターミナルに確認の画面が見当たらないため、答えられませんでした。ターミナルか公式アプリで答えてください。";

/// Where the card of `request` says why its answer was not taken, by `selector`, and the card.
fn refused_in(touch: bool, request: Value, revising: bool, selector: &str) -> (Bounds<Pixels>, Bounds<Pixels>) {
    let mut app = TestAppContext::single();
    let (root, cx) = window_asking(&mut app, touch, request);
    if revising {
        root.update_in(cx, |root, window, cx| root.open_revise("p1", window, cx));
    }
    root.update(cx, |root, cx| {
        let detail = root.detail_mut().expect("the session is open");
        detail.answers.insert("p1".into(), Answer::Failed(REFUSED.into()));
        cx.notify();
    });
    settle(&root, cx);
    (laid(cx, selector), laid(cx, "composer-column"))
}

// 完了の条件 11.
#[test]
fn why_an_answer_was_not_taken_is_read_to_its_end() {
    let plan = json!({"id": "p1", "toolName": "ExitPlanMode", "input": "{}", "plan": "1. 直す"});
    let cards = [
        (
            json!({"id": "p1", "toolName": "Bash", "input": "{}"}),
            false,
            "answer-error-0",
        ),
        (plan.clone(), false, "answer-error-0"),
        (plan, true, "answer-error-0"),
        (questions(), false, "questions-answered"),
    ];
    for (request, revising, selector) in cards {
        let (said, card) = refused_in(true, request.clone(), revising, selector);
        assert!(
            said.left() >= card.left() && said.right() <= card.right(),
            "{request}: {said:?} in {card:?}"
        );
        assert!(
            said.size.height > TWO_LINES,
            "{request}: it goes on to another line, {said:?}"
        );
    }
    // 完了の条件 10.
    let (said, _) = refused_in(false, questions(), false, "questions-answered");
    assert!(said.size.height < TWO_LINES, "{said:?}");
}

// 完了の条件 11.
#[test]
fn why_a_file_was_not_attached_is_read_to_its_end() {
    for touch in [true, false] {
        let mut app = TestAppContext::single();
        let (root, cx) = window_with(&mut app, touch, json!({}));
        root.update(cx, |root, cx| {
            let said = "とても長い名前の写真.heic は 10 MB を超えています。添付できるファイルは 5 個までです。";
            let detail = root.detail_mut().expect("the session is open");
            detail.attach_error = Some(said.into());
            cx.notify();
        });
        settle(&root, cx);
        let said = laid(cx, "bubble-text");
        assert!(said.right() <= px(WIDTH), "{said:?}");
        assert!(said.size.height > TWO_LINES, "{touch}: {said:?}");
    }
}

/// The names over the conversation, longer than the window is wide.
fn with_long_names(app: &mut TestAppContext) -> (Entity<Root>, &mut VisualTestContext) {
    let branch = "feat/829-touch-a-branch-whose-name-is-longer-than-the-window-is";
    let url = "https://github.com/o/r";
    let changes = json!({
        "gitBranch": branch,
        "github": {"owner": "an-organization-with-a-long-name", "name": "a-repository-with-a-long-name-too", "url": url},
    });
    let (root, cx) = window_with(app, true, changes);
    root.update(cx, |root, cx| {
        if !root.header_open() {
            root.toggle_header(cx);
        }
    });
    settle(&root, cx);
    (root, cx)
}

// 完了の条件 11.
#[test]
fn the_long_names_over_the_conversation_are_cut_and_what_is_beside_them_stays() {
    let mut app = TestAppContext::single();
    let (_, cx) = with_long_names(&mut app);
    for selector in ["meta-branch-graph", "meta-files"] {
        assert_seen(cx, selector, HEIGHT - FOOT);
    }
    let [branch, files] = ["meta-branch-graph", "meta-files"].map(|selector| laid(cx, selector));
    assert!(branch.right() <= files.left(), "{branch:?}, over {files:?}");
    assert_eq!(files.size, size(px(28.), px(28.)));
}

// 完了の条件 2: with all the form asks for, in the dialog that starts a session.
#[test]
fn what_to_clone_is_typed_over_the_keyboard_in_the_dialog_that_starts_a_session() {
    for index in [CLONE_REPO, CLONE_AS] {
        let mut app = TestAppContext::single();
        let (root, cx) = window(&mut app, true, 0);
        let account = |id: &str| json!({"id": id, "status": "available", "email": format!("{id}@example.com"), "default": id == "a"});
        let machine = json!([{
            "id": "m1", "name": "box", "connected": true, "daemonVersion": "1.60.0", "canLaunch": true,
            "folders": ["/r1"], "canPickAccount": true, "accounts": {"claude": {"accounts": [account("a"), account("b")]}},
            "agents": {
                "claude": {"status": "available", "canLaunch": true},
                "codex": {"status": "available", "canLaunch": true}
            },
            "sessions": [{"sessionId": "s1", "managed": true, "cwd": "/r1", "status": "idle"}],
        }]);
        cx.update(|window, cx| {
            root.update(cx, |root, cx| {
                let Screen::Connected(live) = &mut root.screen else {
                    unreachable!("the tests' window is connected")
                };
                live.machines.list = serde_json::from_value(machine).expect("a machine");
                let launcher = Launcher {
                    folder: ("m1".into(), Some("/r1".into())),
                    tool: Some(Tool::Clone),
                    ..Launcher::new("m1", LaunchPlacement::Modal)
                };
                live.open_launcher(launcher, "", cx);
                let field = root.field(index, cx).clone();
                field.update(cx, |field, _| field.set_touched(true));
                window.focus(&field.focus_handle(cx), cx);
            })
        });
        settle(&root, cx);
        assert!(cx.debug_bounds("launch-machine-label").is_some(), "the dialog is open");
        see(&root, cx, KEYBOARD);
        field_tests::assert_typed_in_view(cx);
    }
}
