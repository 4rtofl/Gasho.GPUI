use gasho_gpui::markdown::{Block, Inline, ListItem, inlines, parse};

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

fn code(lang: Option<&str>, code: &str) -> Block {
    Block::CodeBlock {
        lang: lang.map(Into::into),
        code: code.into(),
    }
}

fn item(number: Option<u64>, depth: usize, s: &str) -> ListItem {
    ListItem {
        number,
        depth,
        spans: vec![text(s)],
    }
}

#[test]
fn reads_headings_of_three_levels() {
    assert_eq!(
        parse("# One\n## Two\n### Three"),
        vec![heading(1, "One"), heading(2, "Two"), heading(3, "Three")]
    );
}

#[test]
fn draws_deeper_headings_as_the_third_level() {
    assert_eq!(
        parse("#### Four\n###### Six"),
        vec![heading(3, "Four"), heading(3, "Six")]
    );
}

#[test]
fn reads_a_hash_without_a_space_as_a_paragraph() {
    assert_eq!(parse("#H1"), vec![paragraph("#H1")]);
    assert_eq!(parse("#tag と #タグ"), vec![paragraph("#tag と #タグ")]);
}

#[test]
fn reads_an_empty_heading() {
    let empty = Block::Heading {
        level: 1,
        spans: vec![],
    };
    assert_eq!(parse("#"), vec![empty.clone()]);
    assert_eq!(parse("#   "), vec![empty]);
}

#[test]
fn keeps_a_fenced_code_block_with_its_language() {
    assert_eq!(
        parse("```rust\nfn main() {}\n\n    let x = 1;\n```"),
        vec![code(Some("rust"), "fn main() {}\n\n    let x = 1;")]
    );
}

#[test]
fn keeps_a_fenced_code_block_without_a_language() {
    assert_eq!(
        parse("```\nplain\n```\nafter"),
        vec![code(None, "plain"), paragraph("after")]
    );
    assert_eq!(parse("~~~\ntilde\n~~~"), vec![code(None, "tilde")]);
}

#[test]
fn closes_a_fence_never_closed_at_the_end() {
    assert_eq!(
        parse("before\n```sh\nls\n\npwd"),
        vec![paragraph("before"), code(Some("sh"), "ls\n\npwd")]
    );
    assert_eq!(parse("```"), vec![code(None, "")]);
}

#[test]
fn keeps_markdown_inside_a_fence_as_written() {
    let inside = "# not a heading\n- not a list\n**not bold** `not code`\n> not a quote\n1. not ordered";
    assert_eq!(parse(&format!("```md\n{inside}\n```")), vec![code(Some("md"), inside)]);
}

#[test]
fn closes_a_fence_only_with_its_own_mark() {
    assert_eq!(parse("````\n```\n````"), vec![code(None, "```")]);
    assert_eq!(parse("~~~\n```\n~~~"), vec![code(None, "```")]);
}

#[test]
fn reads_bullet_lists() {
    assert_eq!(
        parse("- one\n* two\n- **three**"),
        vec![Block::List {
            ordered: false,
            items: vec![
                item(None, 0, "one"),
                item(None, 0, "two"),
                ListItem {
                    number: None,
                    depth: 0,
                    spans: vec![Inline::Bold("three".into())],
                }
            ],
        }]
    );
}

#[test]
fn reads_a_dash_without_a_space_as_a_paragraph() {
    assert_eq!(parse("-a"), vec![paragraph("-a")]);
    assert_eq!(parse("1.a"), vec![paragraph("1.a")]);
    assert_eq!(parse("-"), vec![paragraph("-")]);
}

#[test]
fn reads_ordered_lists_with_their_numbers() {
    assert_eq!(
        parse("1. one\n2. two\n10. ten"),
        vec![Block::List {
            ordered: true,
            items: vec![
                item(Some(1), 0, "one"),
                item(Some(2), 0, "two"),
                item(Some(10), 0, "ten")
            ],
        }]
    );
}

#[test]
fn reads_nested_items_and_lines_going_on_with_an_item() {
    assert_eq!(
        parse("- one\n  - inner\n    more\n- two"),
        vec![Block::List {
            ordered: false,
            items: vec![item(None, 0, "one"), item(None, 1, "inner\nmore"), item(None, 0, "two")],
        }]
    );
}

#[test]
fn ends_a_list_where_the_other_kind_starts() {
    assert_eq!(
        parse("- a\n1. b"),
        vec![
            Block::List {
                ordered: false,
                items: vec![item(None, 0, "a")],
            },
            Block::List {
                ordered: true,
                items: vec![item(Some(1), 0, "b")],
            },
        ]
    );
}

#[test]
fn reads_quotes_as_blocks_of_their_own() {
    assert_eq!(
        parse("> first\n> second\n>\n> - item\n\nafter"),
        vec![
            Block::Quote(vec![
                paragraph("first\nsecond"),
                Block::List {
                    ordered: false,
                    items: vec![item(None, 0, "item")],
                }
            ]),
            paragraph("after"),
        ]
    );
}

#[test]
fn separates_paragraphs_at_blank_lines() {
    assert_eq!(
        parse("one\ntwo\n\n\n\nthree"),
        vec![paragraph("one\ntwo"), paragraph("three")]
    );
}

#[test]
fn reads_nothing_from_empty_or_blank_text() {
    for blank in ["", " ", "\n\n\n", "  \t \n \r\n"] {
        assert_eq!(parse(blank), vec![], "{blank:?}");
    }
}

#[test]
fn ends_a_paragraph_where_a_block_starts() {
    assert_eq!(
        parse("text\n# Title\nmore\n- item"),
        vec![
            paragraph("text"),
            heading(1, "Title"),
            paragraph("more"),
            Block::List {
                ordered: false,
                items: vec![item(None, 0, "item")],
            },
        ]
    );
}

#[test]
fn reads_inline_code_and_bold() {
    assert_eq!(
        inlines("run `cargo test` and **check** it"),
        vec![
            text("run "),
            Inline::Code("cargo test".into()),
            text(" and "),
            Inline::Bold("check".into()),
            text(" it"),
        ]
    );
}

#[test]
fn reads_code_between_double_backticks() {
    assert_eq!(inlines("``a`b``"), vec![Inline::Code("a`b".into())]);
    assert_eq!(inlines("`` `x` ``"), vec![Inline::Code("`x`".into())]);
}

#[test]
fn keeps_marks_never_closed_as_text() {
    assert_eq!(inlines("a `b"), vec![text("a `b")]);
    assert_eq!(inlines("a **b"), vec![text("a **b")]);
    assert_eq!(inlines("****"), vec![text("****")]);
    assert_eq!(inlines("``"), vec![text("``")]);
    assert_eq!(inlines("2 * 3 * 4"), vec![text("2 * 3 * 4")]);
    assert_eq!(inlines("** **"), vec![text("** **")]);
}

#[test]
fn reads_crlf_as_lf() {
    assert_eq!(
        parse("# Title\r\n\r\n- a\r\n- b\r\n```\r\ncode\r\n```\r\n"),
        vec![
            heading(1, "Title"),
            Block::List {
                ordered: false,
                items: vec![item(None, 0, "a"), item(None, 0, "b")],
            },
            code(None, "code"),
        ]
    );
}

#[test]
fn reads_japanese_and_emoji_without_breaking_characters() {
    assert_eq!(
        parse("## 見出し🎉\n**太字**と`コード`😀\n> 引用"),
        vec![
            heading(2, "見出し🎉"),
            Block::Paragraph(vec![
                Inline::Bold("太字".into()),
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
        parse(odd);
    }
}

#[test]
fn keeps_the_indent_of_lines_in_a_paragraph() {
    assert_eq!(
        parse("def f(x):\n    if x:\n        return 1  \n    return 0"),
        vec![paragraph("def f(x):\n    if x:\n        return 1\n    return 0")]
    );
}
