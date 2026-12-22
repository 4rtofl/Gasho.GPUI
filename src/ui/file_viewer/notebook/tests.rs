// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The conditions of 4rtofl/Gasho.GPUI#741 on what a notebook is read into; `file_viewer/tests.rs` tries them on the
//! window.

use gasho_gpui::attachment::base64_encode;
use serde_json::json;

use super::super::ansi::{Color, Mark, Style};
use super::super::formats::Format;
use super::*;

fn notebook(text: &str) -> Notebook {
    match read(text.into()) {
        Contents::Notebook(notebook) => notebook,
        other => panic!("{text}: {other:?}"),
    }
}

/// What is under a code cell that put `outputs` out.
fn under(outputs: Value) -> Vec<Output> {
    let cell = json!({"cell_type": "code", "metadata": {}, "source": "", "outputs": outputs});
    let mut notebook = notebook(&json!({"nbformat": 4, "cells": [cell]}).to_string());
    notebook.cells.remove(0).outputs
}

/// What is under a code cell whose result is `data`.
fn result(data: Value) -> Vec<Output> {
    under(json!([{"output_type": "execute_result", "execution_count": 1, "metadata": {}, "data": data}]))
}

fn text(tone: Tone, text: &str) -> Output {
    Output::Text {
        tone,
        written: Written {
            text: text.into(),
            marks: Vec::new(),
        },
    }
}

fn said(why: &str) -> Output {
    Output::Said(why.into())
}

/// The start of a PNG of this size, as far as the size is read from it.
fn png(width: u32, height: u32) -> String {
    let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    bytes.extend(width.to_be_bytes());
    bytes.extend(height.to_be_bytes());
    bytes.extend([8, 6, 0, 0, 0]);
    base64_encode(&bytes)
}

fn picture(mime: &str, data: &str, size: Option<(f32, f32)>) -> Output {
    Output::Picture(Picture {
        mime: mime.into(),
        data: data.into(),
        size,
    })
}

// Conditions 1 and 2.
#[test]
fn the_cells_are_read_in_their_order_each_as_what_it_is() {
    let figure = png(640, 480);
    let written = json!({
        "nbformat": 4,
        "nbformat_minor": 5,
        "metadata": {"kernelspec": {"language": "python"}, "language_info": {"name": "python", "version": "3.13"}},
        "cells": [
            {"cell_type": "markdown", "id": "a", "metadata": {}, "source": ["# 売上\n", "\n", "![図](attachment:a.png)"],
             "attachments": {"a.png": {"image/png": figure}}},
            {"cell_type": "code", "metadata": {}, "execution_count": 3, "source": ["print(1)\n", "plot()"], "outputs": [
                {"output_type": "stream", "name": "stdout", "text": ["1\n"]},
                {"output_type": "display_data", "metadata": {}, "data": {"image/png": figure, "text/plain": "<Figure>"}}
            ]},
            {"cell_type": "code", "metadata": {}, "execution_count": null, "source": "", "outputs": []},
            {"cell_type": "raw", "metadata": {}, "source": "そのまま"}
        ]
    })
    .to_string();
    let read = notebook(&written);
    assert_eq!(read.language, "python");
    assert_eq!(read.text(), Some(written.as_str()));
    assert_eq!(read.left_out, 0);
    let figure = picture("image/png", &figure, Some((640., 480.)));
    let cell = |kind, source: &str, outputs| Cell {
        kind,
        source: source.into(),
        outputs,
    };
    assert_eq!(
        read.cells,
        [
            cell(
                CellKind::Markdown,
                "# 売上\n\n![図](attachment:a.png)",
                vec![figure.clone()]
            ),
            cell(
                CellKind::Code { number: Some(3) },
                "print(1)\nplot()",
                vec![text(Tone::Plain, "1\n"), figure]
            ),
            cell(CellKind::Code { number: None }, "", Vec::new()),
            cell(CellKind::Raw, "", vec![text(Tone::Plain, "そのまま")]),
        ]
    );
}

#[test]
fn the_language_is_the_kernels_when_the_notebook_does_not_say_it() {
    for (metadata, language) in [
        (
            json!({"kernelspec": {"language": "julia", "name": "julia-1.11"}}),
            "julia",
        ),
        (json!({}), "text"),
    ] {
        let read = notebook(&json!({"metadata": metadata, "cells": []}).to_string());
        assert_eq!(read.language, language);
    }
}

// Condition 1: of the forms a result has, the one that shows the most of it.
#[test]
fn a_result_is_its_picture_or_else_its_markdown_or_else_its_text() {
    let table = "   a\n0  1";
    for (data, shown) in [
        (json!({"text/plain": ["   a\n", "0  1"]}), text(Tone::Plain, table)),
        (json!({"text/latex": "$x$", "text/plain": "x"}), text(Tone::Plain, "x")),
        (
            json!({"text/markdown": "**a**", "text/plain": "<Markdown>"}),
            Output::Markdown("**a**".into()),
        ),
        // Base64 is often cut into lines.
        (
            json!({"image/jpeg": "/9j/\n4AAQ\n", "text/plain": "<Image>"}),
            picture("image/jpeg", "/9j/4AAQ", None),
        ),
        (
            json!({"image/svg+xml": ["<svg>\n", "</svg>"], "text/plain": "<Digraph>"}),
            picture("image/svg+xml", "<svg>\n</svg>", None),
        ),
    ] {
        assert_eq!(result(data.clone()), [shown], "{data}");
    }
    assert!(result(json!({})).is_empty());
}

#[test]
fn a_picture_is_as_large_as_the_notebook_says() {
    let figure = png(800, 600);
    let output = json!([{
        "output_type": "display_data",
        "metadata": {"image/png": {"width": 400, "height": 300}},
        "data": {"image/png": figure},
    }]);
    assert_eq!(under(output), [picture("image/png", &figure, Some((400., 300.)))]);
    // No PNG: it is said once it is to be drawn.
    assert_eq!(
        result(json!({"image/png": "eA=="})),
        [picture("image/png", "eA==", None)]
    );
}

// Condition 4.
#[test]
fn html_is_said_not_to_be_shown_unless_there_is_its_text() {
    let html = "この結果は HTML なので、ここでは表示できません。";
    assert_eq!(result(json!({"text/html": "<b>1</b>"})), [said(html)]);
    assert_eq!(
        result(json!({"text/html": "<table></table>", "text/plain": "   a\n0  1"})),
        [text(Tone::Plain, "   a\n0  1")]
    );
    // What IPython writes for HTML made by hand says nothing of what is in it.
    let object = "<IPython.core.display.HTML object>";
    assert_eq!(
        result(json!({"text/html": "<b>1</b>", "text/plain": object})),
        [said(html), text(Tone::Plain, object)]
    );
    // The JSON a chart is drawn from is no text.
    assert_eq!(
        result(json!({"application/vnd.plotly.v1+json": {"data": [{"y": [1, 2]}]}})),
        [said(
            "この結果（application/vnd.plotly.v1+json）は、ここでは表示できません。"
        )]
    );
}

// Condition 3.
#[test]
fn an_error_is_its_traceback_whose_control_characters_are_its_colors() {
    let traceback = json!([{
        "output_type": "error",
        "ename": "ZeroDivisionError",
        "evalue": "division by zero",
        "traceback": ["\u{1b}[0;31m---\u{1b}[0m", "\u{1b}[1;32m      1\u{1b}[0m a", "ZeroDivisionError: division by zero"],
    }]);
    let [Output::Text { tone, written }] = &under(traceback)[..] else {
        panic!("one text");
    };
    assert_eq!(*tone, Tone::Error);
    assert_eq!(written.text, "---\n      1 a\nZeroDivisionError: division by zero");
    let mark = |start, end, color, bold| Mark {
        start,
        end,
        style: Style {
            text: Some(Color::Indexed(color)),
            bold,
            ..Style::default()
        },
    };
    assert_eq!(written.marks, [mark(0, 3, 1, false), mark(4, 11, 2, true)]);

    let named = json!([{"output_type": "error", "ename": "KeyError", "evalue": "'a'", "traceback": []}]);
    assert_eq!(under(named), [text(Tone::Error, "KeyError: 'a'")]);
}

#[test]
fn control_characters_are_never_a_text() {
    for (raw, text) in [
        ("\u{1b}[38;5;28mdef\u{1b}[39m", "def"),
        ("\u{1b}[?25l\u{1b}[2K\u{1b}[1Aa\u{1b}(B", "a"),
        ("\u{1b}]8;;https://example.test\u{1b}\\link\u{1b}]8;;\u{7}", "link"),
        ("a\u{8}\u{7}\u{7f}b", "ab"),
        ("cut\u{1b}[3", "cut"),
        ("cut\u{1b}", "cut"),
        // A bar that goes on writes its line again.
        ("  0%|\r 50%|\r100%|\ndone\r\n", "100%|\ndone\n"),
        ("a\tb\n\tc", "a       b\n        c"),
    ] {
        assert_eq!(ansi::read(raw).text, text, "{raw:?}");
    }
}

#[test]
fn the_colors_of_a_text_are_the_16_the_256_and_any() {
    let style = |raw: &str| {
        let written = ansi::read(&format!("{raw}x"));
        written.marks.first().map(|mark| mark.style).unwrap_or_default()
    };
    let text = |color| Style {
        text: Some(color),
        ..Style::default()
    };
    assert_eq!(style("\u{1b}[96m"), text(Color::Indexed(14)));
    assert_eq!(style("\u{1b}[38;5;208m"), text(Color::Indexed(208)));
    assert_eq!(style("\u{1b}[38;2;1;2;3m"), text(Color::Rgb(1, 2, 3)));
    assert_eq!(
        style("\u{1b}[1;4;43m"),
        Style {
            ground: Some(Color::Indexed(3)),
            bold: true,
            underline: true,
            ..Style::default()
        }
    );
    assert_eq!(style("\u{1b}[1;31;44m\u{1b}[22;39;49m"), Style::default());
    assert_eq!(style("\u{1b}[31m\u{1b}[m"), Style::default());
}

#[test]
fn what_a_cell_writes_in_turns_is_one_text_and_its_warnings_another() {
    let stream = |name: &str, text: &str| json!({"output_type": "stream", "name": name, "text": text});
    let outputs = json!([
        stream("stdout", " 0%"),
        stream("stdout", "\r100%\n"),
        stream("stderr", "careful\n"),
        stream("stdout", "done\n"),
    ]);
    assert_eq!(
        under(outputs),
        [
            text(Tone::Plain, "100%\n"),
            text(Tone::Warning, "careful\n"),
            text(Tone::Plain, "done\n")
        ]
    );
}

#[test]
fn what_is_too_long_to_be_drawn_is_left_out_and_said_so() {
    let long = "1\n".repeat(MAX_LINES + 2);
    let shown = under(json!([{"output_type": "stream", "name": "stdout", "text": long}]));
    assert_eq!(
        shown,
        [
            text(Tone::Plain, &"1\n".repeat(MAX_LINES)),
            said("長いので、残りの 2 行は表示していません。")
        ]
    );
    let line = ansi::read(&"あ".repeat(1_000_000)).text;
    assert!(line.chars().count() < 10_000 && line.ends_with('…'));

    let many = vec![json!({"output_type": "display_data", "data": {"text/plain": "1"}}); MAX_OUTPUTS + 3];
    let shown = under(many.into());
    assert_eq!(shown.len(), MAX_OUTPUTS + 1);
    assert_eq!(
        shown.last(),
        Some(&said("多いので、残りの 3 個の結果は表示していません。"))
    );

    let cell = json!({"cell_type": "code", "source": "a".repeat(MAX_TEXT / 4), "outputs": []});
    let read = notebook(&json!({"cells": vec![cell; 6]}).to_string());
    assert_eq!((read.cells.len(), read.left_out), (4, 2));
    assert_eq!(read.text(), None, "nor is it shown as a text");
}

// Condition 6.
#[test]
fn what_is_no_notebook_is_its_text_and_why() {
    for (text, why) in [
        (
            "{\n \"cells\": [\n  {\"cell_type\": \"code\",\n  }\n ]\n}\n",
            "JSON の文法が間違っています（4 行目）。",
        ),
        // Cut short: its last line with something on it.
        ("{\n \"cells\": [\n", "JSON の文法が間違っています（2 行目）。"),
        ("[1, 2]", "Jupyter Notebook の形になっていません。"),
        ("{\"a\": 1}", "Jupyter Notebook の形になっていません。"),
        (
            "{\"cells\": [{\"source\": \"\"}]}",
            "Jupyter Notebook の形になっていません。",
        ),
        (
            "{\"nbformat\": 3, \"worksheets\": [{\"cells\": []}]}",
            "古い形式（nbformat 3 以前）の Jupyter Notebook なので、セルに分けて表示できません。",
        ),
    ] {
        assert_eq!(
            read(text.into()),
            Contents::OnlyText {
                text: text.into(),
                why: format!("{why}テキストで表示しています。"),
            },
            "{text}"
        );
    }
    let large = format!("{{{}", " ".repeat(MAX_TEXT));
    assert_eq!(
        read(large.into()),
        Contents::Refused("JSON の文法が間違っています（1 行目）。テキストで表示できるのは、1MB までです。".into())
    );
    assert_eq!(read(Vec::new()), Contents::Text(String::new()));
    assert_eq!(read(b"PK\x03\x04\x00".to_vec()), Contents::Unknown);
}

#[test]
fn a_notebook_is_told_by_its_extension() {
    for name in ["a.ipynb", "A.IPYNB"] {
        assert_eq!(Format::of(name).map(|format| format.id), Some("notebook"), "{name}");
    }
    assert_eq!(Format::of("a.ipynb.txt").map(|format| format.id), Some("text"));
}
