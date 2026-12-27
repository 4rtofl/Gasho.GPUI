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

/// What is under a Markdown cell of this source, and the source as it is drawn.
fn markdown(source: &str, attachments: Value) -> (String, Vec<Output>) {
    let cell = json!({"cell_type": "markdown", "metadata": {}, "source": source, "attachments": attachments});
    let cell = notebook(&json!({"nbformat": 4, "cells": [cell]}).to_string())
        .cells
        .remove(0);
    (cell.source, cell.outputs)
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
        asked: [None; 2],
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
        // Google Colab's may say its name alone.
        (json!({"kernelspec": {"name": "python3"}}), "python"),
        (
            json!({"language_info": {"name": ""}, "kernelspec": {"language": "julia"}}),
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

// R's kernel writes the Markdown of `c(a = 0, b = 1)` as `a\n:   0b\n:   1`, which reads as `0b`.
#[test]
fn a_result_of_r_is_its_text_before_its_markdown() {
    let data = json!({"text/markdown": "a\n:   0b\n:   1", "text/plain": "a b \n0 1 "});
    for (language, shown) in [
        ("R", text(Tone::Plain, "a b \n0 1 ")),
        ("python", Output::Markdown("a\n:   0b\n:   1".into())),
    ] {
        let cell =
            json!({"cell_type": "code", "source": "", "outputs": [{"output_type": "execute_result", "data": data}]});
        let read = notebook(&json!({"metadata": {"language_info": {"name": language}}, "cells": [cell]}).to_string());
        assert_eq!(read.cells[0].outputs, [shown], "{language}");
    }
}

// Condition 2: the pictures of Markdown, attached to its cell or, as Google Colab keeps them, written in it.
#[test]
fn the_pictures_of_markdown_are_under_it_in_its_order() {
    let [first, second, third] = [1, 2, 3].map(|n| png(n * 100, 100));
    let shown = |data: &str, width| picture("image/png", data, Some((width, 100.)));
    let source = format!(
        "![](attachment:b.png) a ![c](data:image/png;base64,{second}) <img src=\"data:image/png;base64,{third}\"/> \
         ![](attachment:%E5%9B%B3.png)"
    );
    let attached =
        json!({"b.png": {"image/png": first}, "図.png": {"image/png": first}, "a.png": {"image/png": third}});
    let (drawn, under) = markdown(&source, attached);
    assert_eq!(drawn, source.replace(&second, "").replace(&third, ""));
    assert_eq!(
        under,
        [
            shown(&first, 100.),
            shown(&second, 200.),
            shown(&third, 300.),
            shown(&first, 100.),
            // Attached, and nowhere in the text.
            shown(&third, 300.),
        ]
    );
    // In lines, as `base64` writes it: a browser reads that too.
    let (start, end) = third.split_at(20);
    let in_lines = format!("a <img src=\"data:image/png;base64,\n{start}\n{end}\n\"/>");
    let without = "a <img src=\"data:image/png;base64,\"/>".to_owned();
    assert_eq!(markdown(&in_lines, json!({})), (without, vec![shown(&third, 300.)]));
    // One in a text on them is no picture.
    for said in [
        "`data:image/png;base64,` and what it is",
        "![](data:image/png;base64,iVBOR)",
    ] {
        assert_eq!(markdown(said, json!({})), (said.to_owned(), Vec::new()));
    }
}

#[test]
fn a_cell_of_html_alone_is_said_not_to_be_shown() {
    let why = "このセルは HTML なので、ここでは表示できません。";
    for html in [
        "<div>\n売上\n</div>",
        "<img src=\"a.png\">\n",
        "<embed src=\"a.svg\">",
        "<input type=\"button\" value=\"売上\">",
        "<style>b {}</style>\n<div>売上</div>",
        "<!-- 1 -->次へ >",
        // Marks of an empty list in Markdown, and texts in HTML.
        "<div>-</div>",
        "<table>\n<tr><td>1.</td></tr>\n</table>",
        // Of these, line breaks, spaces, a link or a table are left, and nothing is in them.
        "<a href=\"b\"><img src=\"a.png\"/></a>\n<a href=\"d\"><img src=\"c.png\"/></a>",
        "<img src=\"a.png\"> &nbsp; <img src=\"b.png\">",
        "[<img src=\"a.png\">](b)",
        "| <img src=\"a.png\"> | <img src=\"b.png\"> |\n|---|---|",
        "<img src=\"a.png\">&#8203;",
        // A title, with a line under it.
        "<h1 align=\"center\">売上</h1>\n\n---",
        "***\n\n<div>1</div>\n\n***",
    ] {
        assert_eq!(
            markdown(html, json!({})),
            (String::new(), vec![said(why), text(Tone::Plain, html)])
        );
    }
    // Markdown is drawn without the HTML in it, and nothing is lost of what has nothing to show.
    for source in [
        "<b>売上</b>",
        "# 売上\n\n<div>1</div>",
        "<!-- 売上 -->",
        "<!-- 売上 -> <b>1</b> -->",
        "<style>\nh1 > b { color: red }\n</style>",
        "<br>&nbsp;\n<br>",
        "<br>\n\n---\n<!-- 売上 -->",
        "<div>&emsp;&#160;</div>",
        "<div>\n    &nbsp; &#xA0;\n</div>",
        "[//]: # (<img src=\"a.png\">)",
        "",
    ] {
        assert_eq!(markdown(source, json!({})), (source.to_owned(), Vec::new()));
    }
}

// A picture pasted in JupyterLab, and made smaller or titled by hand.
#[test]
fn the_pictures_of_html_alone_are_drawn_and_the_rest_of_it_is_said_not_to_be() {
    let figure = png(100, 100);
    let drawn = || picture("image/png", &figure, Some((100., 100.)));
    let cell = |html: &str| markdown(html, json!({"a.png": {"image/png": figure}}));
    let alone = "<div align=\"center\"><img src=\"attachment:a.png\" width=\"50\"></div>";
    assert_eq!(cell(alone), (alone.to_owned(), vec![drawn()]));
    let why = "このセルは HTML なので、ここでは画像だけを表示します。";
    for html in [
        "<div><img src=\"attachment:a.png\"><br>図 1</div>",
        "<img src=\"attachment:a.png\"> <img src=\"https://a.example/b.png\">",
    ] {
        let shown = vec![said(why), text(Tone::Plain, html), drawn()];
        assert_eq!(cell(html), (String::new(), shown));
    }
    let html = |data: &str| format!("<div><img src=\"data:image/png;base64,{data}\"><br>図 1</div>");
    assert_eq!(
        result(json!({"text/markdown": html(&figure)})),
        [
            said("この結果は HTML なので、ここでは画像だけを表示します。"),
            text(Tone::Plain, &html("")),
            drawn(),
        ]
    );
    assert_eq!(
        markdown("a", json!({"a.tiff": {"image/tiff": "SUkq"}})),
        (
            "a".to_owned(),
            vec![said("この添付（image/tiff）は、ここでは表示できません。")]
        )
    );
}

#[test]
fn a_picture_is_as_large_as_the_notebook_says() {
    let figure = png(800, 600);
    let output = json!([{
        "output_type": "display_data",
        "metadata": {"image/png": {"width": 400, "height": 300}},
        "data": {"image/png": figure},
    }]);
    let Output::Picture(shown) = &under(output)[0] else {
        panic!("a picture");
    };
    assert_eq!(shown.size, Some((400., 300.)));
    // One side alone: the other goes with it.
    for (asked, size) in [
        (json!({"width": 400}), (400., 300.)),
        (json!({"height": 60}), (80., 60.)),
        (json!({"width": 0, "height": 60}), (80., 60.)),
    ] {
        let output =
            json!([{"output_type": "display_data", "metadata": {"image/png": asked}, "data": {"image/png": figure}}]);
        let [Output::Picture(shown)] = &under(output)[..] else {
            panic!("a picture");
        };
        assert_eq!(shown.size, Some(size), "{asked}");
        // As of a JPEG, whose size is known once it is decoded.
        assert_eq!(shown.sized((1600., 1200.)), Some(size), "{asked}");
    }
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
    // Markdown that is HTML alone is one too, whose source says what is in it.
    let object = "<IPython.core.display.Markdown object>";
    assert_eq!(
        result(json!({"text/markdown": "<div>売上</div>", "text/plain": object})),
        [said(html), text(Tone::Plain, "<div>売上</div>")]
    );
    assert_eq!(
        result(json!({"text/markdown": "<div>売上</div>", "text/plain": "売上"})),
        [text(Tone::Plain, "売上")]
    );
    // Nor does what Python writes for what has no text of its own.
    let object = "<pandas.io.formats.style.Styler at 0x7f0a>";
    assert_eq!(
        result(json!({"text/html": "<table></table>", "text/plain": object})),
        [said(html), text(Tone::Plain, object)]
    );
    assert_eq!(
        result(json!({"text/plain": object})),
        [text(Tone::Plain, object)],
        "there is no more of it"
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
        // Pictures, of terminals that draw them.
        ("a\u{1b}Pq#0~~\u{1b}\\b\u{1b}_Gf=100;AAAA\u{1b}\\c", "abc"),
        ("a\u{7}\u{7f}b", "ab"),
        ("cut\u{1b}[3", "cut"),
        ("cut\u{1b}", "cut"),
        // One that is cut short by the next.
        ("a\u{1b}[\u{1b}[31mb", "ab"),
        ("a\u{1b}]0;title\u{1b}[31mb", "ab"),
        ("a\u{1b}\u{1b}[31mb", "ab"),
        ("a\u{1b}(\u{1b}[31mb", "ab"),
        // The sets of characters, and the size of a line.
        ("a\u{1b}%Gb\u{1b}*Bc\u{1b}#8d\u{1b} Fe", "abcde"),
        // A bar that goes on writes its line again.
        ("  0%|\r 50%|\r100%|\ndone\r\n", "100%|\ndone\n"),
        ("a\tb\n\tc", "a       b\n        c"),
        // A character of CJK is as wide as 5/3 of the others.
        ("名前\t値\nabcd\t1", "名前     値\nabcd    1"),
        ("名前\r\tb", "        b"),
        ("名前\u{8}\tb", "名      b"),
        // As in a terminal, what is written over stays where nothing is, but for what is erased.
        ("downloading\rdone\n", "doneloading\n"),
        ("downloading\r\u{1b}[Kdone\n", "done\n"),
        // The turning bar of pip.
        ("  -\u{8} \u{8}\\\u{8} \u{8}|\u{8} \u{8}done\n", "  done\n"),
        ("ab\u{1b}[2Dc\u{1b}[1Gd", "db"),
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
    // What asks a terminal how to tell of its keys.
    assert_eq!(style("\u{1b}[>4;1m"), Style::default());
    // With colons, as newer programs ask for them.
    assert_eq!(style("\u{1b}[38:5:208m"), text(Color::Indexed(208)));
    assert_eq!(style("\u{1b}[38:2::1:2:3m"), text(Color::Rgb(1, 2, 3)));
    let underline = Style {
        underline: true,
        ..Style::default()
    };
    assert_eq!(style("\u{1b}[4:3m"), underline);
    assert_eq!(style("\u{1b}[4m\u{1b}[4:0m"), Style::default());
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

    // Each counts as one, with what is said over it.
    let html = json!({"output_type": "display_data", "data": {"text/html": "a", "text/plain": "<a>"}});
    let shown = under(vec![html; MAX_OUTPUTS + 3].into());
    assert_eq!(shown.len(), 2 * MAX_OUTPUTS + 1);
    assert_eq!(
        shown.last(),
        Some(&said("多いので、残りの 3 個の結果は表示していません。"))
    );

    let cell = json!({"cell_type": "code", "source": "a".repeat(MAX_TEXT / 4), "outputs": []});
    let read = notebook(&json!({"cells": vec![cell; 6]}).to_string());
    assert_eq!((read.cells.len(), read.left_out), (4, 2));
    assert_eq!(read.text(), None, "nor is it shown as a text");

    // One cell with too much is left out alone.
    let cell = |source: &str| json!({"cell_type": "code", "source": source, "outputs": []});
    let large = "a".repeat(MAX_TEXT);
    // To read a table of so many cells as Markdown takes minutes.
    let table = format!("|a|\n|-|\n{}", "|<NA>|\n".repeat(400_000));
    let table = json!({"cell_type": "markdown", "source": table});
    let read = notebook(&json!({"cells": [cell("a"), cell(&large), table, cell("b")]}).to_string());
    assert_eq!(read.left_out, 0);
    let shown: Vec<_> = read
        .cells
        .iter()
        .map(|cell| (cell.source.as_str(), cell.outputs.as_slice()))
        .collect();
    let why = [said("大きいので、このセルは表示していません。")];
    assert_eq!(shown, [("a", &[][..]), ("", &why[..]), ("", &why[..]), ("b", &[][..])]);
    // A picture in Markdown is not laid out with it.
    let figure = png(640, 480) + &"A".repeat(2 * MAX_TEXT);
    let pasted = json!({"cell_type": "markdown", "source": format!("![](data:image/png;base64,{figure})")});
    let read = notebook(&json!({"cells": [pasted, cell("a")]}).to_string());
    assert_eq!((read.cells.len(), read.left_out), (2, 0));
    assert_eq!(
        read.cells[0].outputs,
        [picture("image/png", &figure, Some((640., 480.)))]
    );
    // Nor is one left out because there is too much code.
    let figure = png(640, 480) + &"A".repeat(MAX_BYTES / PART_OF_ALL);
    let output = json!({"output_type": "display_data", "data": {"image/png": figure}});
    let mut cells = vec![json!({"cell_type": "code", "source": "plot()", "outputs": [output]})];
    cells.extend(vec![cell(&"a".repeat(MAX_TEXT / PART_OF_ALL)); PART_OF_ALL + 1]);
    let read = notebook(&json!({"cells": cells}).to_string());
    assert_eq!(read.left_out, 2);
    assert_eq!(
        read.cells[0].outputs,
        [picture("image/png", &figure, Some((640., 480.)))]
    );
}

/// What is read is sent on as a JSON, of which the app takes a part only (`reader.rs`).
#[test]
fn a_cell_is_no_longer_in_the_answer_than_it_is_taken_to_be() {
    let colors = "\u{1b}[1;3;4;38;2;255;255;255;48;2;255;255;255ma\u{1b}[0mb";
    let line = format!("{}{}\"\\\n", "\t".repeat(300), colors.repeat(400));
    let written = line.repeat(30);
    let outputs = json!([
        {"output_type": "stream", "name": "stdout", "text": written},
        {"output_type": "display_data", "data": {"text/markdown": "\"\t\u{1}\n".repeat(10_000)}},
        {"output_type": "display_data", "data": {"image/png": "A".repeat(10_000)}},
    ]);
    let cell = json!({"cell_type": "code", "source": "\"\t\n".repeat(10_000), "outputs": outputs});
    let read = notebook(&json!({"cells": [cell]}).to_string());
    let sent = serde_json::to_string(&read.cells[0]).unwrap().len();
    // What names the parts of it.
    assert!(sent < read.cells[0].bytes() + 1_000, "{sent}");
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
        // Not that of a half of a character, which is read.
        (
            "{\n \"cells\": [\n  {\"cell_type\": \"raw\", \"source\": \"\\ud83d\",\n  }\n ]\n}\n",
            "JSON の文法が間違っています（4 行目）。",
        ),
        (
            r#"{"cells": [{"cell_type": "raw", "source": "\ud83d"}, 1]}"#,
            "Jupyter Notebook の形になっていません。",
        ),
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
    for large in [format!("{{{}", " ".repeat(MAX_TEXT)), " ".repeat(MAX_TEXT + 1)] {
        assert_eq!(
            read(large.into()),
            Contents::Refused("JSON の文法が間違っています（1 行目）。テキストで表示できるのは、1MB までです。".into())
        );
    }
    assert_eq!(read(Vec::new()), Contents::Text(String::new()));
    assert_eq!(read(b"PK\x03\x04\x00".to_vec()), Contents::Unknown);
    // Past where a text is looked through for one, a NUL is what is no JSON, as a computer that lost its power leaves.
    let cut_off = format!("{{\"cells\": [], \"a\": \"{}\"}}\n\0\0", "a".repeat(8000));
    let Contents::OnlyText { why, .. } = read(cut_off.into()) else {
        panic!("it is a text");
    };
    assert!(why.starts_with("JSON の文法が間違っています（2 行目）。"), "{why}");
}

// What Jupyter reads too.
#[test]
fn a_notebook_that_was_merged_or_cut_is_read() {
    // A key left twice by a merge: the last of them is the one.
    let read = notebook(
        r##"{"cells": [{"cell_type": "markdown", "source": "a", "source": "b"}], "cells": [{"cell_type": "markdown", "source": "# a", "source": "# b"}]}"##,
    );
    assert_eq!(
        read.cells.iter().map(|cell| cell.source.as_str()).collect::<Vec<_>>(),
        ["# b"]
    );
    // Half of an emoji, as a program that cut the text there wrote it.
    for (written, shown) in [
        (r"\ud83d\ude00", "😀"),
        (r"a\ud83d", "a\u{fffd}"),
        (r"\ude00\ud83dn", "\u{fffd}\u{fffd}n"),
        (r"\\ud83d\ud83d", "\\ud83d\u{fffd}"),
    ] {
        let read = notebook(&format!(
            r##"{{"cells": [{{"cell_type": "markdown", "source": "{written}"}}]}}"##
        ));
        assert_eq!(read.cells[0].source, shown, "{written}");
    }
    // With a BOM, as Windows writes one.
    let read = notebook("\u{feff}{\"cells\": []}");
    assert_eq!(read.text(), Some("{\"cells\": []}"));
}

#[test]
fn a_notebook_is_told_by_its_extension() {
    for name in ["a.ipynb", "A.IPYNB"] {
        assert_eq!(Format::of(name).map(|format| format.id), Some("notebook"), "{name}");
    }
    assert_eq!(Format::of("a.ipynb.txt").map(|format| format.id), Some("text"));
}
