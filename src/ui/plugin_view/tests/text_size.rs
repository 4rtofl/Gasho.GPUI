// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The texts of the views in the size set for the conversation's, 「会話の文字の大きさ」 (4rtofl/Gasho.GPUI#1042).

use gasho_gpui::local_time;
use gasho_gpui::plugin_tree::{TimeFormat, time_text};

use super::super::embed_tests::{embedding, message_input, next, on_session, page, said, with_terminal};
use super::super::opening_tests::dialog;
use super::super::part_tests::{column, part, showing, text};
use super::super::typing_tests::{button, field, of};
use super::pages::{self, go, kanban, render};
use super::*;

/// The standard size, and the largest, in px.
const STANDARD: u16 = 14;
const LARGEST: u16 = 20;

/// The size set for the conversation's text is `size` px from now on, as its buttons in the settings set it.
fn set(root: &Entity<Root>, size: u16, cx: &mut VisualTestContext) {
    root.update(cx, |root, cx| root.set_text_size(size, cx));
    cx.run_until_parked();
}

/// Each of `lines` was drawn, in the size it has at the standard one times `size` / 14 and in no other.
#[track_caller]
fn assert_drawn(written: &Written, lines: &[(&str, f32)], size: u16) {
    for &(line, standard) in lines {
        let (drawn, wanted) = (written.sizes(line), standard * f32::from(size) / f32::from(STANDARD));
        assert!(
            !drawn.is_empty() && drawn.iter().all(|drawn| (drawn - wanted).abs() < 0.01),
            "{line} is drawn in {drawn:?} px, not in {wanted} px"
        );
    }
}

fn markdown(key: &str, text: &str) -> Value {
    part(key, "markdown", json!({"text": text, "images": [], "links": []}))
}

fn styled(style: &str, text: &str) -> Value {
    let val = json!({"text": text, "style": style, "tone": "neutral", "maxLines": null, "selectable": false});
    part(style, "text", val)
}

/// The conversation of the session s2, which has `entries`, in the bubble.
fn conversation(
    root: &Entity<Root>,
    sent: &impl Fn() -> Option<Value>,
    entries: &[Value],
    cx: &mut VisualTestContext,
) -> Entity<PluginView> {
    let view = showing(root, sent, of(&[on_session("c", "transcript", "s2")]), cx);
    next(sent, "transcript.get");
    says(root, page("s2", entries, 0, entries.len()), cx);
    redraw(root, cx);
    view
}

/// (1): the steps of 4rtofl/Gasho.Epic#1926: 20 px is set, and a view opened.
#[test]
fn a_view_s_text_and_markdown_are_in_the_size_set() {
    let (written, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    set(&root, LARGEST, cx);
    let tree = of(&[text("t", "ふつうの文"), markdown("m", "段落の文"), column("all", 0..2)]);
    showing(&root, &sent, tree, cx);
    assert_drawn(&written, &[("ふつうの文", 14.), ("段落の文", 14.)], LARGEST);
}

/// (4), and all that is read in a view: each part is as it was at the standard size, and larger or smaller by the same
/// ratio as the conversation at another.
#[test]
fn all_that_is_read_in_a_view_goes_with_the_size_set() {
    const NOON: u64 = 1_766_923_200_000;
    let day = time_text(
        NOON,
        TimeFormat::Date,
        0.,
        local_time::offset_seconds((NOON / 1000) as i64),
    );
    let lines = [
        ("新しい行", 12.),
        ("ふつうの文", 14.),
        ("控えめな文", 14.),
        ("強い文", 14.),
        ("小さい文", 12.),
        ("見出しの文", 16.),
        ("等幅の文", 12.),
        ("段落の文", 14.),
        ("let a = 1;", 12.5),
        ("札の文", 11.),
        (day.as_str(), 12.),
        ("進みの文", 12.),
        ("待つ文", 14.),
        ("からの題", 14.),
        ("からの文", 12.),
        ("知らせの題", 14.),
        ("知らせの文", 14.),
        ("行の題", 14.),
        ("行の副題", 12.),
        ("列の名前", 12.),
        ("列の文", 14.),
        ("行き先", 14.),
        ("たたんだ題", 14.),
        ("節の題", 14.),
        ("板の列", 12.),
    ];
    for size in [STANDARD, LARGEST, 12] {
        let (written, mut app) = written();
        let (root, cx, sent) = window(&mut app);
        set(&root, size, cx);
        let nodes = [
            // First, for its lines to be in view.
            part(
                "diff",
                "diff",
                json!("--- a/a.rs\n+++ b/a.rs\n@@ -1 +1 @@\n-古い行\n+新しい行\n"),
            ),
            styled("normal", "ふつうの文"),
            styled("muted", "控えめな文"),
            styled("strong", "強い文"),
            styled("small", "小さい文"),
            styled("heading", "見出しの文"),
            styled("mono", "等幅の文"),
            markdown("markdown", "段落の文"),
            part("code", "code", json!({"text": "let a = 1;", "language": "text"})),
            part("badge", "badge", json!({"label": "札の文", "tone": "neutral"})),
            part("time", "time", json!({"at": NOON, "format": "date"})),
            part(
                "bar",
                "progress",
                json!({"label": "進みの文", "value": 0.5, "tone": "neutral"}),
            ),
            part("spin", "progress", json!({"label": "待つ文", "tone": "neutral"})),
            part(
                "empty",
                "empty",
                json!({"title": "からの題", "body": "からの文", "actions": []}),
            ),
            part(
                "callout",
                "callout",
                json!({"tone": "accent", "title": "知らせの題", "body": "知らせの文", "children": [], "actions": []}),
            ),
            part(
                "row",
                "row",
                json!({"title": "行の題", "subtitle": "行の副題", "wrap": false, "meta": [], "trailing": [],
                    "children": [], "selected": false}),
            ),
            text("cell", "列の文"),
            part(
                "table",
                "table",
                json!({"columns": [{"label": "列の名前", "numeric": false}], "rows": [[16]]}),
            ),
            part(
                "link",
                "link",
                json!({"label": "行き先", "press": {"tag": "action", "val": "go"}}),
            ),
            part(
                "disclosure",
                "disclosure",
                json!({"summary": "たたんだ題", "trailing": [], "open": false, "children": []}),
            ),
            part(
                "section",
                "section",
                json!({"title": "節の題", "trailing": [], "children": []}),
            ),
            part(
                "board",
                "board",
                json!({"columns": [{"id": "a", "title": "板の列", "trailing": [], "cards": []}]}),
            ),
            column("all", (0..16).chain(17..22)),
        ];
        showing(&root, &sent, of(&nodes), cx);
        assert_drawn(&written, &lines, size);
    }
}

/// (2): the conversation of a session in a view is as large as on the session's own screen, and so is the row of a
/// session.
#[test]
fn a_view_s_conversation_is_in_the_size_set() {
    let call = json!({"uuid": "t", "role": "assistant",
        "blocks": [{"type": "tool_use", "id": "t1", "name": "Bash", "input": "{}", "summary": "cargo"}]});
    let entries = [said("u", "user", "直して"), said("a", "assistant", "直しました"), call];
    let lines = [
        ("直して", 14.),
        ("直しました", 14.),
        ("Bash", 12.),
        ("確認を待っています。セッションの画面で答えてください。", 12.),
    ];
    for size in [STANDARD, LARGEST] {
        let (written, mut app) = written();
        let (root, cx, sent) = embedding(&mut app);
        set(&root, size, cx);
        conversation(&root, &sent, &entries, cx);
        assert_drawn(&written, &lines, size);
    }

    let (written, mut app) = written();
    let (root, cx, sent) = embedding(&mut app);
    set(&root, LARGEST, cx);
    written.clear();
    showing(&root, &sent, of(&[on_session("s", "session-item", "s2")]), cx);
    // The sidebar has its name too, in a size of its own.
    let sizes = written.sizes("ログインを直す");
    let row = sizes.iter().any(|size| (size - f32::from(LARGEST)).abs() < 0.01);
    assert!(row, "{sizes:?}");
}

/// (3): set while the views are open, the size is taken at once: in a page, in the bubble and in a dialog.
#[test]
fn the_views_open_take_the_size_as_it_is_set() {
    let (seen, mut app) = written();
    let (root, cx, sent) = pages::with(&mut app, json!([kanban()]));
    go(&root, pages::page("kanban", "board", &[]), cx);
    draws(&root, &render(&sent), tree("今日の札", &[]), cx);
    redraw(&root, cx);
    let lines = [("今日の札", 14.)];
    assert_drawn(&seen, &lines, STANDARD);
    seen.clear();
    set(&root, LARGEST, cx);
    assert_drawn(&seen, &lines, LARGEST);

    let (seen, mut app) = written();
    let (root, cx, sent) = window(&mut app);
    let nodes = [
        text("t", "窓の文"),
        dialog("窓の題", &[0], &[], json!({})),
        text("u", "後ろの文"),
        column("all", [2, 1]),
    ];
    showing(&root, &sent, of(&nodes), cx);
    let lines = [("窓の文", 14.), ("窓の題", 16.), ("後ろの文", 14.)];
    assert_drawn(&seen, &lines, STANDARD);
    seen.clear();
    set(&root, LARGEST, cx);
    assert_drawn(&seen, &lines, LARGEST);
}

/// How high the conversation of a view is, all of it, opened with the size `first` and with `then` set after.
fn conversation_height(first: u16, then: u16) -> f32 {
    let mut app = TestAppContext::single();
    let (root, cx, sent) = embedding(&mut app);
    set(&root, first, cx);
    // Higher than its place, by less than what is measured past what is in view.
    let entries: Vec<Value> = (0..10)
        .map(|i| {
            let role = if i % 2 == 0 { "user" } else { "assistant" };
            said(&format!("e{i}"), role, "短い発言")
        })
        .collect();
    let view = conversation(&root, &sent, &entries, cx);
    set(&root, then, cx);
    view.read_with(cx, |view, _| {
        let talk = view.kept.talk.borrow();
        talk.as_ref().expect("it shows a conversation").height_for_test()
    })
}

/// (3): the conversation is as high, once the size is set, as one opened in it: its rows out of view too.
#[test]
fn a_conversation_open_is_as_high_as_one_opened_in_the_size_set() {
    let (standard, largest) = (
        conversation_height(STANDARD, STANDARD),
        conversation_height(LARGEST, LARGEST),
    );
    assert!(largest > standard + 50., "{largest}, {standard}");
    for (first, then, opened) in [(STANDARD, LARGEST, largest), (LARGEST, STANDARD, standard)] {
        let height = conversation_height(first, then);
        assert!(
            (height - opened).abs() < 1.,
            "{first} px and then {then} px: {height}, not {opened}"
        );
    }
}

/// (3): the columns of a table are as wide, once the size is set, as in one opened in it.
#[test]
fn a_table_open_has_its_columns_as_wide_as_one_opened_in_the_size_set() {
    let second_column = |first: u16, then: u16| {
        let mut app = TestAppContext::single();
        let (root, cx, sent) = window(&mut app);
        set(&root, first, cx);
        let columns = json!([{"label": "", "numeric": false}, {"label": "", "numeric": false}]);
        let tree = of(&[
            text("t", "長めの名前の列"),
            button("押す", json!({})),
            part("table", "table", json!({"columns": columns, "rows": [[0, 1]]})),
        ]);
        let view = showing(&root, &sent, tree, cx);
        set(&root, then, cx);
        control(&view, "button", "押す", cx).left()
    };
    let (standard, largest) = (second_column(STANDARD, STANDARD), second_column(LARGEST, LARGEST));
    assert!(largest > standard + px(5.), "{largest:?}, {standard:?}");
    assert_eq!(second_column(STANDARD, LARGEST), largest);
}

/// (5): what is typed in and pressed keeps its size, and so does a terminal.
#[test]
fn what_is_typed_in_and_pressed_keeps_its_size() {
    let entry = json!({"tag": "item", "val": {"label": "消す", "press": {"tag": "action", "val": "remove"},
        "danger": false, "disabled": false}});
    let nodes = [
        field("名前の欄", json!({"value": "入力した文", "hint": "欄の説明"})),
        button("押すもの", json!({})),
        part(
            "menu",
            "menu",
            json!({"label": "ほかの操作", "style": "secondary", "disabled": false, "entries": [entry]}),
        ),
        text("t", "タブの中の文"),
        part(
            "tabs",
            "tabs",
            json!({"tabs": [{"id": "a", "label": "一つめの画面", "child": 3}], "selected": "a"}),
        ),
        part(
            "select",
            "select",
            json!({"name": "select", "label": "言葉の欄", "value": "ja", "disabled": false,
                "options": [{"value": "ja", "label": "日本語です"}]}),
        ),
        part(
            "checkbox",
            "checkbox",
            json!({"name": "checkbox", "label": "印を付ける", "checked": false, "switch": false, "disabled": false}),
        ),
        message_input("message", "s2"),
        column("all", [0, 1, 2, 4, 5, 6, 7]),
    ];
    let lines = [
        ("名前の欄", 12.),
        ("入力した文", 14.),
        ("欄の説明", 12.),
        ("押すもの", 14.),
        ("ほかの操作", 14.),
        ("一つめの画面", 12.),
        ("言葉の欄", 12.),
        ("日本語です", 14.),
        ("印を付ける", 14.),
        ("続けて頼む", 15.),
    ];
    for size in [STANDARD, LARGEST] {
        let (seen, mut app) = written();
        let (root, cx, sent) = embedding(&mut app);
        set(&root, size, cx);
        showing(&root, &sent, of(&nodes), cx);
        assert_drawn(&seen, &lines, STANDARD);

        let (seen, mut app) = written();
        let (root, cx, sent) = embedding(&mut app);
        set(&root, size, cx);
        with_terminal(&root, &sent, cx);
        let output = json!({"type": "terminal.output", "terminal": "t1", "data": "printed"});
        says(&root, output, cx);
        redraw(&root, cx);
        assert_drawn(&seen, &[("printed", 13.)], STANDARD);
    }
}
