// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

use gasho_gpui_core::markdown::{
    Alignment, Block, Html, Inline, List, ListItem, Table, image_label, opens, parse, safe_href,
};

fn claude(text: &str) -> Vec<Block> {
    parse(text, Html::Skip)
}

fn text(s: &str) -> Inline {
    Inline::Text(s.into())
}

fn paragraph(s: &str) -> Block {
    Block::Paragraph(vec![text(s)])
}

fn heading(level: u8, s: &str) -> Block {
    Block::Heading {
        level,
        spans: vec![text(s)],
    }
}

fn code(lang: &str, code: &str) -> Block {
    Block::CodeBlock {
        lang: lang.into(),
        code: code.into(),
        open: None,
    }
}

fn item(blocks: Vec<Block>) -> ListItem {
    ListItem {
        checked: None,
        mark: None,
        blocks,
    }
}

fn list(ordered: bool, start: u32, loose: bool, items: Vec<ListItem>) -> Block {
    Block::List(List {
        ordered,
        start,
        loose,
        items,
    })
}

/// The one paragraph's spans of `text`.
fn spans(text: &str) -> Vec<Inline> {
    match claude(text).as_slice() {
        [Block::Paragraph(spans)] => spans.clone(),
        other => panic!("not one paragraph: {other:?}"),
    }
}

fn link(label: Vec<Inline>, url: &str) -> Inline {
    Inline::Link { label, url: url.into() }
}

#[test]
fn reads_six_levels_of_headings_without_their_closing_hashes() {
    assert_eq!(
        claude("# 一\n## 二 ##\n### 三\n#### 四\n##### 五\n###### 六 #"),
        (1..=6)
            .zip(["一", "二", "三", "四", "五", "六"])
            .map(|(level, s)| heading(level, s))
            .collect::<Vec<_>>()
    );
    assert_eq!(claude("####### 七"), vec![paragraph("####### 七")]);
    assert_eq!(claude("#tag と #タグ"), vec![paragraph("#tag と #タグ")]);
    assert_eq!(
        claude("#"),
        vec![Block::Heading {
            level: 1,
            spans: vec![]
        }]
    );
}

#[test]
fn reads_a_line_under_text_as_its_heading_and_a_rule_after_a_blank_line() {
    assert_eq!(claude("a\n---"), vec![heading(2, "a")]);
    assert_eq!(claude("a\n==="), vec![heading(1, "a")]);
    for rule in ["---", "***", "___", "- - -", " *  *  * ", "_____"] {
        assert_eq!(
            claude(&format!("前\n\n{rule}\n\n後")),
            vec![paragraph("前"), Block::Rule, paragraph("後")],
            "{rule}"
        );
    }
    assert_eq!(
        claude("前\n***\n後"),
        vec![paragraph("前"), Block::Rule, paragraph("後")]
    );
}

#[test]
fn keeps_a_fenced_code_block_with_the_first_word_of_its_language() {
    assert_eq!(
        claude("```rust title=\"a.rs\"\nfn main() {}\n\n    let x = 1;\n```"),
        vec![code("rust", "fn main() {}\n\n    let x = 1;")]
    );
    assert_eq!(claude("```c++\nx\n```"), vec![code("c++", "x")]);
    assert_eq!(
        claude("```\nplain\n```\nafter"),
        vec![code("text", "plain"), paragraph("after")]
    );
    assert_eq!(claude("~~~\ntilde\n~~~"), vec![code("text", "tilde")]);
    assert_eq!(claude("    indented\n    code"), vec![code("text", "indented\ncode")]);
}

#[test]
fn closes_a_fence_never_closed_at_the_end_and_only_with_its_own_mark() {
    assert_eq!(
        claude("before\n```sh\nls\n\npwd"),
        vec![paragraph("before"), code("sh", "ls\n\npwd")]
    );
    assert_eq!(claude("```"), vec![code("text", "")]);
    assert_eq!(claude("````\n```\n````"), vec![code("text", "```")]);
    assert_eq!(claude("~~~\n```\n~~~"), vec![code("text", "```")]);
}

/// 4rtofl/Gasho.Epic#1779: markdown-rs 1.0.0 panics on these.
#[test]
fn reads_a_list_of_the_other_kind_after_an_item_whose_fence_is_never_closed() {
    let unclosed = |ordered| list(ordered, 1, false, vec![item(vec![code("text", "")])]);
    let after = |ordered| list(ordered, 1, false, vec![item(vec![paragraph("a")])]);
    for (source, ordered) in [
        ("- ```\n1. a", false),
        ("- ~~~\n1. a", false),
        ("1. ```\n- a", true),
        ("1. ~~~\n- a", true),
    ] {
        for html in [Html::Skip, Html::Text] {
            assert_eq!(parse(source, html), [unclosed(ordered), after(!ordered)], "{source:?}");
        }
    }
}

/// 4rtofl/Gasho.Epic#1779: markdown-rs still panics on this one with the fix Cargo.toml has it with.
#[test]
fn leaves_a_text_the_parser_panics_on_as_it_is_written() {
    let source = "- [\n  -|\n><";
    for html in [Html::Skip, Html::Text] {
        assert_eq!(parse(source, html), [paragraph(source)]);
    }
}

#[test]
fn keeps_markdown_and_html_inside_a_fence_as_written() {
    let inside = "# not a heading\n- not a list\n**not bold** `not code`\n> not a quote\n<b>not html</b>";
    assert_eq!(claude(&format!("```md\n{inside}\n```")), vec![code("md", inside)]);
}

#[test]
fn reads_lists_of_each_mark_counting_from_their_first_number() {
    let one = |s: &str| item(vec![paragraph(s)]);
    assert_eq!(
        claude("- a\n* b\n+ c"),
        vec![
            list(false, 1, false, vec![one("a")]),
            list(false, 1, false, vec![one("b")]),
            list(false, 1, false, vec![one("c")]),
        ]
    );
    assert_eq!(
        claude("1. a\n1. b\n1. c"),
        vec![list(true, 1, false, vec![one("a"), one("b"), one("c")])]
    );
    assert_eq!(
        claude("3) a\n4) b"),
        vec![list(true, 3, false, vec![one("a"), one("b")])]
    );
    assert_eq!(claude("-a\n\n1.a"), vec![paragraph("-a"), paragraph("1.a")]);
}

#[test]
fn reads_blocks_inside_an_item_in_it() {
    assert_eq!(
        claude("1. one\n\n   more of one\n\n   ```sh\n   ls\n   ```\n   - inner\n2. two"),
        vec![list(
            true,
            1,
            true,
            vec![
                item(vec![
                    paragraph("one"),
                    paragraph("more of one"),
                    code("sh", "ls"),
                    list(false, 1, false, vec![item(vec![paragraph("inner")])]),
                ]),
                item(vec![paragraph("two")]),
            ],
        )]
    );
}

#[test]
fn reads_task_items_with_their_boxes() {
    let task = |checked, mark, s: &str| ListItem {
        checked: Some(checked),
        mark: Some(mark),
        blocks: vec![paragraph(s)],
    };
    let Block::List(tasks) = &claude("- [x] 済んだ\n- [ ] まだ\n- [X]そのまま")[0] else {
        panic!("a list")
    };
    assert_eq!(
        tasks.items,
        vec![
            task(true, 2, "済んだ"),
            task(false, 18, "まだ"),
            item(vec![paragraph("[X]そのまま")])
        ]
    );
    assert!(tasks.has_tasks());
    assert_eq!(claude("[x] 文"), vec![paragraph("[x] 文")]);
}

#[test]
fn reads_quotes_with_the_lines_going_on_without_a_mark() {
    assert_eq!(
        claude("> first\nsecond\n>\n> - item\n\nafter"),
        vec![
            Block::Quote(vec![
                Block::Paragraph(vec![text("first"), Inline::Break, text("second")]),
                list(false, 1, false, vec![item(vec![paragraph("item")])]),
            ]),
            paragraph("after"),
        ]
    );
}

#[test]
fn breaks_a_line_at_each_newline_and_collapses_spaces_as_the_screen_does() {
    assert_eq!(
        spans("1 行目\n2 行目  \n   3  行目\t\n4"),
        vec![
            text("1 行目"),
            Inline::Break,
            text("2 行目"),
            Inline::Break,
            text("3 行目"),
            Inline::Break,
            text("4"),
        ]
    );
    assert_eq!(
        claude("one\ntwo\n\n\n\nthree"),
        vec![
            Block::Paragraph(vec![text("one"), Inline::Break, text("two")]),
            paragraph("three")
        ]
    );
    assert_eq!(spans("a\r\nb"), vec![text("a"), Inline::Break, text("b")]);
}

#[test]
fn reads_nothing_from_empty_or_blank_text() {
    for blank in ["", " ", "\n\n\n", "  \t \n \r\n"] {
        assert_eq!(claude(blank), vec![], "{blank:?}");
    }
}

#[test]
fn reads_the_same_text_the_same_way_whatever_else_is_in_its_paragraph() {
    assert_eq!(
        spans("run `cargo test` and **check** it"),
        vec![
            text("run "),
            Inline::Code("cargo test".into()),
            text(" and "),
            Inline::Strong(vec![text("check")]),
            text(" it"),
        ]
    );
    assert_eq!(
        spans("run `cargo test` and **check** it, ~~not~~ [this](https://example.com)")[..4],
        spans("run `cargo test` and **check** it")[..4]
    );
}

#[test]
fn resolves_escapes_and_character_references() {
    assert_eq!(
        spans("関数は \\*args と \\_\\_init\\_\\_"),
        vec![text("関数は *args と __init__")]
    );
    assert_eq!(spans("A &amp; B &lt;c&gt; &#x41;"), vec![text("A & B <c> A")]);
    assert_eq!(
        spans("`\\*` と `&amp;`"),
        vec![Inline::Code("\\*".into()), text(" と "), Inline::Code("&amp;".into())]
    );
}

#[test]
fn reads_code_between_double_backticks_and_marks_never_closed_as_text() {
    assert_eq!(spans("``a`b``"), vec![Inline::Code("a`b".into())]);
    assert_eq!(spans("`` `x` ``"), vec![Inline::Code("`x`".into())]);
    for open in ["a `b", "a **b", "``", "2 * 3 * 4", "~~閉じない _印"] {
        assert_eq!(spans(open), vec![text(open)], "{open}");
    }
    assert_eq!(claude("****"), vec![Block::Rule]);
    assert_eq!(claude("** **"), vec![Block::Rule]);
}

#[test]
fn reads_strikethrough_and_emphasis_with_nested_marks() {
    assert_eq!(
        spans("~~旧 *文*~~、**太字**、_斜体_、__強調__"),
        vec![
            Inline::Strike(vec![text("旧 "), Inline::Emphasis(vec![text("文")])]),
            text("、"),
            Inline::Strong(vec![text("太字")]),
            text("、"),
            Inline::Emphasis(vec![text("斜体")]),
            text("、"),
            Inline::Strong(vec![text("強調")]),
        ]
    );
}

#[test]
fn reads_links_autolinks_references_and_images() {
    assert_eq!(
        spans("[*日本語*](https://example.com/a_(b) \"題\") と https://example.org/q, www.example.net"),
        vec![
            link(
                vec![Inline::Emphasis(vec![text("日本語")])],
                "https://example.com/a_(b)"
            ),
            text(" と "),
            link(vec![text("https://example.org/q")], "https://example.org/q"),
            text(", "),
            link(vec![text("www.example.net")], "http://www.example.net"),
        ]
    );
    assert_eq!(
        spans("<https://example.com> と dev@example.net"),
        vec![
            link(vec![text("https://example.com")], "https://example.com"),
            text(" と "),
            link(vec![text("dev@example.net")], "mailto:dev@example.net"),
        ]
    );
    assert_eq!(
        claude("[参照][r] と ![図][r]\n\n[r]: https://example.com/r"),
        vec![Block::Paragraph(vec![
            link(vec![text("参照")], "https://example.com/r"),
            text(" と "),
            Inline::Image {
                alt: "図".into(),
                url: "https://example.com/r".into()
            },
        ])]
    );
    assert_eq!(
        spans("`https://example.com *コード*`"),
        vec![Inline::Code("https://example.com *コード*".into())]
    );
}

#[test]
fn reads_tables_right_under_a_paragraph_fitting_their_rows_to_the_head() {
    assert_eq!(
        claude(
            "前の文\n名前 | 状態 | 文字 | 無\n:--- | :---: | ---: | ---\n**甲** | *済* | `\\|`\n丙 | 保留 | x | y | 余分\n\n次"
        ),
        vec![
            paragraph("前の文"),
            Block::Table(Table {
                aligns: vec![
                    Some(Alignment::Left),
                    Some(Alignment::Center),
                    Some(Alignment::Right),
                    None
                ],
                head: vec![
                    vec![text("名前")],
                    vec![text("状態")],
                    vec![text("文字")],
                    vec![text("無")]
                ],
                rows: vec![
                    vec![
                        vec![Inline::Strong(vec![text("甲")])],
                        vec![Inline::Emphasis(vec![text("済")])],
                        vec![Inline::Code("|".into())],
                        vec![],
                    ],
                    vec![vec![text("丙")], vec![text("保留")], vec![text("x")], vec![text("y")]],
                ],
            }),
            paragraph("次"),
        ]
    );
    assert_eq!(
        claude("a | b\n| --- |"),
        vec![Block::Paragraph(vec![text("a | b"), Inline::Break, text("| --- |")])]
    );
}

#[test]
fn leaves_html_out_of_claude_s_text_and_shows_the_user_s_as_typed() {
    let typed = "前 <img src=\"https://evil.test/x.png\" onerror=\"alert(1)\"> <b>太字</b> 後\n\n<div>\n  箱\n</div>";
    assert_eq!(claude(typed), vec![paragraph("前 太字 後")]);
    assert_eq!(
        parse(typed, Html::Text),
        vec![
            paragraph("前 <img src=\"https://evil.test/x.png\" onerror=\"alert(1)\"> <b>太字</b> 後"),
            Block::Html("<div> 箱 </div>".into()),
        ]
    );
}

#[test]
fn numbers_footnotes_by_their_first_reference_and_lists_them_at_the_end() {
    assert_eq!(spans("注[^1]"), vec![text("注[^1]")]);
    let note = |n: &str, label: &str| link(vec![text(n)], &format!("#user-content-fn-{label}"));
    let back = |label: &str| link(vec![text("↩")], &format!("#user-content-fnref-{label}"));
    assert_eq!(
        claude("後[^b]と前[^a]、また[^b]\n\n[^a]: 前の注\n[^b]: 後の注\n[^c]: 使わない"),
        vec![
            Block::Paragraph(vec![
                text("後"),
                note("1", "b"),
                text("と前"),
                note("2", "a"),
                text("、また"),
                note("1", "b"),
            ]),
            list(
                true,
                1,
                true,
                vec![
                    item(vec![Block::Paragraph(vec![
                        text("後の注 "),
                        back("b"),
                        text(" "),
                        link(vec![text("↩2")], "#user-content-fnref-b-2"),
                    ])]),
                    item(vec![Block::Paragraph(vec![text("前の注 "), back("a")])]),
                ]
            ),
        ]
    );
}

#[test]
fn reads_japanese_and_emoji_without_breaking_characters() {
    assert_eq!(
        claude("## 見出し🎉\n**太字**と`コード`😀\n> 引用"),
        vec![
            heading(2, "見出し🎉"),
            Block::Paragraph(vec![
                Inline::Strong(vec![text("太字")]),
                text("と"),
                Inline::Code("コード".into()),
                text("😀")
            ]),
            Block::Quote(vec![paragraph("引用")]),
        ]
    );
    for odd in [
        "`日本",
        "**絵文字🎉",
        "1.日本",
        "#日本",
        "-🎉",
        "> ",
        "````🎉",
        "１. 全角数字",
    ] {
        claude(odd);
    }
}

#[test]
fn opens_only_web_and_mail_links_without_credentials_as_the_browser_writes_them() {
    assert_eq!(
        safe_href("https://github.com/4rtofl/Gasho").as_deref(),
        Some("https://github.com/4rtofl/Gasho")
    );
    assert_eq!(
        safe_href("  HTTPS://Example.COM:443/a b").as_deref(),
        Some("https://example.com/a%20b")
    );
    assert_eq!(safe_href("http://example.com").as_deref(), Some("http://example.com/"));
    assert_eq!(
        safe_href("mailto:dev@example.net").as_deref(),
        Some("mailto:dev@example.net")
    );
    for unsafe_href in [
        "javascript:alert(1)",
        "JaVaScRiPt:alert(1)",
        "data:text/html,x",
        "file:///etc/passwd",
        "https://github.com@example.com",
        "https://user:pass@example.com",
        "https://exa\tmple.com",
        "",
        "   ",
    ] {
        assert_eq!(safe_href(unsafe_href), None, "{unsafe_href:?}");
    }
    for relative in ["/docs", "#節", "./x", "?q=1"] {
        assert_eq!(safe_href(relative).as_deref(), Some(relative));
        assert!(!opens(relative), "{relative}");
    }
    assert!(opens("https://example.com/"));
}

#[test]
fn names_an_image_by_its_description_or_else_its_address() {
    assert_eq!(image_label("図", "https://example.test/a.png"), "画像：図");
    assert_eq!(
        image_label("", "https://example.test/a.png"),
        "画像：https://example.test/a.png"
    );
    assert_eq!(image_label("", "javascript:x"), "画像：");
}

// A diagram is drawn once its text is all there (4rtofl/Gasho.GPUI#740): a block of another language is as it was.
#[test]
fn a_mermaid_block_is_open_until_the_fence_that_closes_it() {
    fn open(blocks: &[Block]) -> Option<bool> {
        blocks
            .iter()
            .find_map(|block| match block {
                Block::CodeBlock { open, .. } => Some(*open),
                Block::Quote(blocks) => Some(open(blocks)),
                Block::List(list) => list.items.iter().map(|item| open(&item.blocks)).next(),
                _ => None,
            })
            .expect("a block of code")
    }
    for text in [
        "```mermaid",
        "```mermaid\nflowchart TD\n  A --> B",
        "```mermaid\nflowchart TD\n",
        "図です。\n\n```mermaid\nflowchart TD\n\n",
        "```mermaid\nflowchart TD\n``",
        "````mermaid\nflowchart TD\n```",
        "~~~mermaid\nflowchart TD\n```",
        "> ```mermaid\n> flowchart TD",
        "- 図\n\n  ```mermaid\n  flowchart TD",
    ] {
        assert_eq!(open(&claude(text)), Some(true), "{text:?}");
    }
    for text in [
        "```mermaid\nflowchart TD\n```",
        "図です。\n\n```mermaid\nflowchart TD\n```\n\n続きです。",
        "図です。\n\n~~~~Mermaid\nflowchart TD\n~~~~~ ",
        "> ```mermaid\n> flowchart TD\n> ```",
        "- 図\n\n  ```mermaid\n  flowchart TD\n  ```\n- 次",
        "```sh\nls",
    ] {
        assert_eq!(open(&claude(text)), None, "{text:?}");
    }
}

/// How many quotes and lists of `blocks` hold one another.
fn deep(blocks: &[Block]) -> usize {
    let of = |block: &Block| match block {
        Block::Quote(blocks) => 1 + deep(blocks),
        Block::List(list) => 1 + list.items.iter().map(|item| deep(&item.blocks)).max().unwrap_or(0),
        _ => 0,
    };
    blocks.iter().map(of).max().unwrap_or(0)
}

/// 4rtofl/Gasho.GPUI#840: Gasho reads a text as it did, however many marks a line of it starts with and however deep they
/// go.
#[cfg(not(feature = "canary"))]
#[test]
fn gasho_bounds_neither_the_marks_nor_how_deep_they_go() {
    // As deep as it goes, it is read on the stack.
    let read = std::thread::Builder::new().stack_size(64 << 20).spawn(|| {
        for (mark, times) in [("> ", 101), ("- ", 40)] {
            let read = claude(&format!("# 見出し\n\n{}底\n", mark.repeat(times)));
            assert_eq!(read[0], heading(1, "見出し"), "{mark:?}");
            assert_eq!(deep(&read), times, "{mark:?}");
        }
    });
    read.unwrap().join().unwrap();
}

/// 4rtofl/Gasho.GPUI#840: quotes and lists in one another by the dozen are read 32 deep, and what is deeper is there,
/// one after another.
#[cfg(feature = "canary")]
#[test]
fn quotes_and_lists_are_read_as_deep_as_they_are_drawn() {
    fn innermost(blocks: &[Block]) -> &[Block] {
        match blocks {
            [Block::Quote(blocks)] => innermost(blocks),
            [Block::List(list)] if list.items.len() == 1 => innermost(&list.items[0].blocks),
            blocks => blocks,
        }
    }
    for (mark, times) in [("> ", 100), ("- ", 100), ("> - ", 50)] {
        let read = claude(&format!("{}底\n", mark.repeat(times)));
        assert_eq!(deep(&read), 32, "{mark:?}");
        assert_eq!(innermost(&read), [paragraph("底")], "{mark:?}");
    }
    let few = claude(&format!("{}底\n", "> ".repeat(32)));
    assert_eq!((deep(&few), innermost(&few)), (32, &[paragraph("底")][..]));
    let emphasized = claude(&format!("{}底{}", "*a ".repeat(200), " b*".repeat(200)));
    assert_eq!(emphasized.len(), 1);
}

/// 4rtofl/Gasho.GPUI#840: a line that starts with marks by the hundred, which would take long to read, is left as it is
/// written.
#[cfg(feature = "canary")]
#[test]
fn a_line_of_very_many_marks_is_left_as_it_is_written() {
    for mark in ["> ", ">", "- ", "* ", "+ ", "1. ", "12) ", "[^a]: ", "> - 1. "] {
        let source = format!("# 見出し\n\n  {}底\n", mark.repeat(200));
        assert_eq!(claude(&source), [paragraph(&source)], "{mark:?}");
    }
    // Those of other lines, and what is no mark, are not counted.
    for source in ["- 項目\n".repeat(200), "-".repeat(200), "**太字** ".repeat(200)] {
        assert_ne!(claude(&source), [paragraph(&source)], "{source:.20}");
    }
}

/// 4rtofl/Gasho.GPUI#851: the name of a footnote may have brackets and backslashes in it that are escaped; with a space
/// or a bracket that is not, it is none.
#[cfg(feature = "canary")]
#[test]
fn a_footnote_with_escapes_in_its_name_is_a_mark() {
    let source = |mark: &str| format!("# 見出し\n\n{}底\n", mark.repeat(101));
    for mark in [r"[^a\]b]: ", r"[^\]]:", r"[^a\[b]: ", r"[^\\\]c]: "] {
        let source = source(mark);
        assert_eq!(claude(&source), [paragraph(&source)], "{mark:?}");
    }
    for mark in ["[^a b]: ", "[^a[b]: ", "[^a]b]: "] {
        assert_eq!(claude(&source(mark))[0], heading(1, "見出し"), "{mark:?}");
    }
}

/// 4rtofl/Gasho.GPUI#840: the lines of a code block are not counted: they hold no marks.
#[test]
fn a_line_of_very_many_marks_in_a_code_block_is_code() {
    let marks = ">".repeat(101);
    for (opens, closes) in [
        ("```", "```"),
        ("```diff", "```"),
        ("~~~ a`b", "~~~"),
        ("```", "   ````` \t"),
        ("````\n```", "````"),
    ] {
        for before in ["# 見出し\n\n", "# 見出し\n", "# 見出し\n\n~~~\n<\n~~~\n本文\n"] {
            let source = format!("{before}{opens}\n{marks}\n{closes}\n\n**本文**\n");
            for source in [source.replace('\n', "\r\n"), source] {
                let read = claude(&source);
                assert_eq!(read[0], heading(1, "見出し"), "{source:?}");
                assert_eq!(
                    read.last(),
                    Some(&Block::Paragraph(vec![Inline::Strong(vec![text("本文")])])),
                    "{source:?}"
                );
                let has = |block: &Block| matches!(block, Block::CodeBlock { code, .. } if code.ends_with(&marks));
                assert!(read.iter().any(has), "{source:?}");
            }
        }
    }
}

/// 4rtofl/Gasho.GPUI#840: a line that only seems to be in a code block, or may not be, is counted.
#[cfg(feature = "canary")]
#[test]
fn a_line_of_very_many_marks_that_may_be_out_of_a_code_block_is_counted() {
    let marks = ">".repeat(101);
    for (before, after) in [
        // After one that ended.
        ("```\na\n```\n", "```\nb\n```\n"),
        // A fence in a list, in a quote, or indented, which the next one does not open or close as it seems to.
        ("- ```\n```\n", "```\n"),
        ("> ~~~\n```\n", "```\n"),
        ("  ~~~\n```\n  ~~~\n", "```\n"),
        // In a comment, or another block of HTML.
        ("<!--\n```\n-->\n", "```\n"),
        ("- <pre>\n```\n", "```\n"),
        // One that seems to close, and does not.
        ("```\n    ```\n```\n", "```\n"),
        ("```\n\t```\n```\n", "```\n"),
        // One that seems to open, and does not.
        ("``` a`b\n", "```\n"),
        ("|a|\n|-|\n```\n", "```\n"),
        ("a\n:-\nb\n```\n", "```\n"),
        ("``\n", "``\n"),
        // One that is not closed, or not yet.
        ("```\n", ""),
        ("```\n", "``` a\n"),
        ("````\n", "```\n"),
        ("~~~\n", "```\n"),
        ("\u{feff}```\n```\n", "```\n"),
    ] {
        let source = format!("# 見出し\n\n{before}{marks}\n{after}");
        let source = match before.strip_prefix('\u{feff}') {
            Some(before) => format!("\u{feff}{before}{marks}\n{after}"),
            None => source,
        };
        for source in [source.replace('\n', "\r\n"), source.replace('\n', "\r"), source] {
            assert_eq!(claude(&source), [paragraph(&source)], "{source:?}");
        }
    }
}

/// An image's address as it is read, however it is written.
#[cfg(feature = "canary")]
#[test]
fn an_image_is_known_by_its_address_as_it_is_read() {
    let read = claude("> - ![図](https://example.test/a.png?x=1&amp;y=2)\n");
    let shows = |url: &str| gasho_gpui_core::markdown::shows_image(&read, url);
    assert!(shows("https://example.test/a.png?x=1&y=2"));
    assert!(!shows("https://example.test/a.png"));
}

/// 4rtofl/Gasho.GPUI#851 (4): where the boxes of the tasks are in the text: those in others, in a quote and after a row
/// of a table that starts with a mark too.
#[cfg(feature = "canary")]
#[test]
fn the_boxes_of_tasks_are_known_by_their_place_in_the_text() {
    use gasho_gpui_core::markdown::{task_marks, with_task};
    let source = "- [x] 一\n  - [ ] 二\n\n> 1. [X] 三\n\n|列|b|\n|---|---|\n*強* | c\n\n+   [ ] 四\n- [ ]\n";
    let read = claude(source);
    let marks = task_marks(&read);
    let boxes: Vec<_> = marks
        .iter()
        .map(|&at| (&source[at..at + 3], &source[at + 4..at + 7]))
        .collect();
    assert_eq!(boxes, [("[x]", "一"), ("[ ]", "二"), ("[X]", "三"), ("[ ]", "四")]);
    let checked = with_task(&read, marks[1], true);
    let mut written = source.to_owned();
    written.replace_range(marks[1]..marks[1] + 3, "[x]");
    assert_eq!(checked, claude(&written));
}

/// 4rtofl/Gasho.GPUI#851 (4): images and links with others in their place, by their URLs however they are written.
#[cfg(feature = "canary")]
#[test]
fn images_and_links_have_others_in_their_place() {
    use gasho_gpui_core::markdown::{in_place, same_url};
    assert_eq!(same_url("https://Example.test"), same_url("https://example.test/"));
    assert_ne!(same_url("https://example.test/a"), same_url("https://example.test/b"));
    assert_eq!(same_url("no url"), "no url");
    let read = claude("- **[a](https://a.test/)** と ![b](https://b.test/)\n\n|[c](https://c.test/)|\n|---|\n|x|\n");
    let link = |url: &str| (url == "https://a.test/" || url == "https://c.test/").then(|| "x:link".to_owned());
    let image = |url: &str| (url == "https://b.test/").then(|| "x:image".to_owned());
    let placed = in_place(&read, &image, &link);
    let wanted = claude("- **[a](https://1.test/)** と ![b](https://2.test/)\n\n|[c](https://1.test/)|\n|---|\n|x|\n");
    let all = |url: &str| match url {
        "https://1.test/" => Some("x:link".to_owned()),
        "https://2.test/" => Some("x:image".to_owned()),
        _ => None,
    };
    assert_eq!(placed, in_place(&wanted, &all, &all));
    assert_eq!(in_place(&read, &|_| None, &|_| None), read);
}
