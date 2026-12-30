// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! How the message box shows the Markdown typed in it, as gasho-web's `lib/markdown-editor.ts` (`previewLooks`) does:
//! the marks (`**`, "`", "# ", "> ", a link's "](url)") are hidden, and shown again on what the cursor is in or next
//! to; a list's mark is drawn as a bullet. Only how the text looks changes: what is sent is the Markdown as typed.
//! Tables, images and raw HTML stay as typed.

use std::ops::Range;

use ::markdown::{ParseOptions, mdast::Node};

/// How a part of the text looks. Offsets are UTF-8 bytes of the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Look {
    /// Not drawn.
    Hide(Range<usize>),
    /// A list's mark, drawn as "•".
    Bullet(Range<usize>),
    /// Drawn in a style.
    Mark(Range<usize>, Style),
    /// The line starting at the offset is drawn so.
    Line(usize, LineStyle),
}

/// gasho-web's `cm-md-*` classes of a part of a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Style {
    Strong,
    Emphasis,
    Strikethrough,
    Code,
    Link,
}

/// gasho-web's classes of a whole line (`cm-md-h1`…, `cm-md-quote`, `cm-md-codeblock` and its `-first`, `-last`,
/// `cm-md-fence`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct LineStyle {
    /// 1 to 6 for a heading's line, else 0.
    pub heading: u8,
    pub quote: bool,
    pub code_block: bool,
    pub code_first: bool,
    pub code_last: bool,
    /// A fence whose marks are hidden: a little room above or below the code.
    pub fence: bool,
}

impl LineStyle {
    fn merge(&mut self, other: LineStyle) {
        self.heading = self.heading.max(other.heading);
        self.quote |= other.quote;
        self.code_block |= other.code_block;
        self.code_first |= other.code_first;
        self.code_last |= other.code_last;
        self.fence |= other.fence;
    }
}

/// Parses `text` as gasho-web's editor does (GFM). `None` where markdown-rs panics on it, and where MDX's syntax fails,
/// which GFM has none of. The panic is caught as gasho-gpui-core's `markdown` catches it, for the same reason.
pub fn parse(text: &str) -> Option<Node> {
    std::panic::catch_unwind(|| ::markdown::to_mdast(text, &ParseOptions::gfm()))
        .ok()?
        .ok()
}

/// How `text` looks while the selection (its ranges) is in it: the marks of what a range touches are shown. Without
/// a selection (the box is not being typed in), every mark is hidden.
pub fn looks(tree: &Node, text: &str, selection: Option<&[Range<usize>]>) -> Vec<Look> {
    let mut walk = Walk {
        text,
        selection,
        quotes: 0,
        looks: Vec::new(),
    };
    walk.node(tree);
    walk.looks
}

/// The styles of each line, merged, by the offset it starts at: a line in a quote may be a code block's too.
pub fn line_styles(looks: &[Look]) -> Vec<(usize, LineStyle)> {
    let mut lines: Vec<(usize, LineStyle)> = looks
        .iter()
        .filter_map(|look| match look {
            Look::Line(at, style) => Some((*at, *style)),
            _ => None,
        })
        .collect();
    lines.sort_by_key(|(at, _)| *at);
    let mut merged: Vec<(usize, LineStyle)> = Vec::with_capacity(lines.len());
    for (at, style) in lines {
        match merged.last_mut() {
            Some((last, merged_style)) if *last == at => merged_style.merge(style),
            _ => merged.push((at, style)),
        }
    }
    merged
}

struct Walk<'a> {
    text: &'a str,
    selection: Option<&'a [Range<usize>]>,
    /// How many quotes the node walked is in.
    quotes: usize,
    looks: Vec<Look>,
}

impl Walk<'_> {
    fn touches(&self, from: usize, to: usize) -> bool {
        self.selection
            .is_some_and(|ranges| ranges.iter().any(|r| r.start <= to && r.end >= from))
    }

    fn line_start(&self, at: usize) -> usize {
        self.text[..at].rfind('\n').map_or(0, |i| i + 1)
    }

    fn line_end(&self, at: usize) -> usize {
        self.text[at..].find('\n').map_or(self.text.len(), |i| at + i)
    }

    /// Whether a range touches the lines from `from` to `to`.
    fn on_lines(&self, from: usize, to: usize) -> bool {
        self.touches(self.line_start(from), self.line_end(to))
    }

    fn hide(&mut self, from: usize, to: usize) {
        if from < to {
            self.looks.push(Look::Hide(from..to));
        }
    }

    fn mark(&mut self, from: usize, to: usize, style: Style) {
        if from < to {
            self.looks.push(Look::Mark(from..to, style));
        }
    }

    /// The ">" on the line after `from` that `passed` others are before, with only spaces between them.
    fn quote_mark(&self, from: usize, passed: usize) -> Option<usize> {
        let mut marks = (self.text[from..].bytes().enumerate())
            .take_while(|(_, b)| matches!(b, b'>' | b' ' | b'\t'))
            .filter(|(_, b)| *b == b'>');
        marks.nth(passed).map(|(i, _)| from + i)
    }

    /// The start of each line from the one `from` is on to the one `to` is on.
    fn line_starts(&self, from: usize, to: usize) -> Vec<usize> {
        let mut starts = vec![self.line_start(from)];
        let to = to.min(self.text.len());
        for (i, c) in self.text[from..to].char_indices() {
            if c == '\n' {
                starts.push(from + i + 1);
            }
        }
        // A node's end just after a line break is on the line before it.
        if to > from && self.text.as_bytes()[to - 1] == b'\n' {
            starts.pop();
        }
        starts
    }

    fn lines(&mut self, from: usize, to: usize, style: impl Fn(usize, bool) -> LineStyle) {
        let starts = self.line_starts(from, to);
        let last = starts.len().saturating_sub(1);
        for (i, at) in starts.into_iter().enumerate() {
            self.looks.push(Look::Line(at, style(i, i == last)));
        }
    }

    fn space(&self, at: usize) -> bool {
        self.text.as_bytes().get(at) == Some(&b' ')
    }

    fn children(&mut self, node: &Node) {
        if let Some(children) = node.children() {
            for child in children {
                self.node(child);
            }
        }
    }

    fn node(&mut self, node: &Node) {
        let Some((from, to)) = node.position().map(|p| (p.start.offset, p.end.offset)) else {
            return self.children(node);
        };
        let to = to.min(self.text.len());
        match node {
            Node::Strong(_) | Node::Emphasis(_) | Node::Delete(_) => {
                let style = match node {
                    Node::Strong(_) => Style::Strong,
                    Node::Emphasis(_) => Style::Emphasis,
                    _ => Style::Strikethrough,
                };
                self.mark(from, to, style);
                if !self.touches(from, to) {
                    let (open, close) = self.inline_marks(node, from, to);
                    self.hide(from, open);
                    self.hide(close, to);
                }
                self.children(node);
            }
            Node::InlineCode(_) => {
                let source = &self.text[from..to];
                let n = source.bytes().take_while(|&b| b == b'`').count();
                if n == 0 || source.len() < 2 * n {
                    return;
                }
                self.mark(from + n, to - n, Style::Code);
                if !self.touches(from, to) {
                    self.hide(from, from + n);
                    self.hide(to - n, to);
                }
            }
            Node::Link(_) => {
                let source = &self.text[from..to];
                if source.starts_with('<') && source.ends_with('>') {
                    // An autolink, `<https://…>`.
                    self.mark(from + 1, to - 1, Style::Link);
                    if !self.touches(from, to) {
                        self.hide(from, from + 1);
                        self.hide(to - 1, to);
                    }
                } else if source.starts_with('[') {
                    let close = node
                        .children()
                        .and_then(|c| c.last())
                        .and_then(Node::position)
                        .map_or(from + 1, |p| p.end.offset);
                    if !self.text[close..to].starts_with("](") {
                        return self.children(node);
                    }
                    self.mark(from + 1, close, Style::Link);
                    // An address on the next line ("](" then a line break) stays as typed, as gasho-web keeps it.
                    if !self.touches(from, to) && !self.text[close..to].contains('\n') {
                        self.hide(from, from + 1);
                        self.hide(close, to);
                    }
                    self.children(node);
                } else {
                    // A web address written on its own.
                    self.mark(from, to, Style::Link);
                }
            }
            Node::Text(_) => {
                // An escape, `\*`: its backslash is hidden. The text of one may start after its backslash.
                let from = if from > 0 && self.text.as_bytes()[from - 1] == b'\\' {
                    from - 1
                } else {
                    from
                };
                let source = &self.text[from..to];
                let mut bytes = source.bytes().enumerate().peekable();
                while let Some((i, b)) = bytes.next() {
                    if b == b'\\' && bytes.peek().is_some_and(|&(_, next)| next.is_ascii_punctuation()) {
                        bytes.next();
                        if !self.touches(from + i, from + i + 2) {
                            self.hide(from + i, from + i + 1);
                        }
                    }
                }
            }
            Node::Image(_) | Node::Html(_) | Node::Table(_) => {}
            Node::Blockquote(_) => {
                self.lines(from, to, |_, _| LineStyle {
                    quote: true,
                    ..LineStyle::default()
                });
                // On its first line it may be after a list's mark; on the others, after those of the quotes it is in.
                // A line that goes on without its mark has none to hide.
                let marks: Vec<usize> = (self.line_starts(from, to).into_iter().enumerate())
                    .filter_map(|(i, start)| match i {
                        0 => self.quote_mark(from, 0),
                        _ => self.quote_mark(start, self.quotes),
                    })
                    .collect();
                for mark in marks {
                    if !self.on_lines(mark, mark + 1) {
                        self.hide(mark, mark + 1 + usize::from(self.space(mark + 1)));
                    }
                }
                self.quotes += 1;
                self.children(node);
                self.quotes -= 1;
            }
            Node::List(list) => {
                if !list.ordered {
                    for item in &list.children {
                        let Some(p) = item.position() else { continue };
                        let at = p.start.offset;
                        if matches!(self.text.as_bytes().get(at), Some(b'-' | b'*' | b'+')) && !self.touches(at, at + 2)
                        {
                            self.looks.push(Look::Bullet(at..at + 1));
                        }
                    }
                }
                self.children(node);
            }
            Node::Code(_) => {
                // A fenced block starts at its fence, an indented one at its indent.
                let open = &self.text[from..to];
                let fence = open.chars().next().filter(|c| *c == '`' || *c == '~');
                let Some(fence) = fence else {
                    // Indented code.
                    return self.lines(from, to, |i, last| LineStyle {
                        code_block: true,
                        code_first: i == 0,
                        code_last: last,
                        ..LineStyle::default()
                    });
                };
                let n = open.chars().take_while(|c| *c == fence).count();
                let close_at = self.line_starts(from, to).last().copied().unwrap_or(from);
                // A full-width space after the marks is code: they close nothing.
                let close_line = self.text[close_at..self.line_end(close_at)].trim_ascii();
                let closed = close_at > from && close_line.len() >= n && close_line.chars().all(|c| c == fence);
                let hidden = !self.on_lines(from, to);
                self.lines(from, to, |i, last| LineStyle {
                    code_block: true,
                    code_first: i == 0,
                    code_last: last,
                    fence: hidden && (i == 0 || (last && closed)),
                    ..LineStyle::default()
                });
                if hidden {
                    let open_end = self.line_end(from);
                    let open_start = self.line_start(from);
                    self.hide(open_start, open_end);
                    if closed {
                        let end = self.line_end(close_at);
                        self.hide(close_at, end);
                    }
                }
            }
            Node::Heading(heading) => {
                let start = self.line_start(from);
                let end = self.line_end(from);
                let line = &self.text[start..end];
                let indent = line.len() - line.trim_start_matches(' ').len();
                // A setext heading (a line of "=" or "-" under it) is drawn as typed, as gasho-web draws it.
                if !line[indent..].starts_with('#') {
                    return self.children(node);
                }
                self.looks.push(Look::Line(
                    start,
                    LineStyle {
                        heading: heading.depth,
                        ..LineStyle::default()
                    },
                ));
                if !self.on_lines(from, to) {
                    let open = start + indent;
                    let open_end = open + line[indent..].bytes().take_while(|&b| b == b'#').count();
                    self.hide(open, open_end + usize::from(self.space(open_end)));
                    // A closing sequence, "## Title ##".
                    let trimmed = line.trim_end_matches(' ');
                    let hashes = trimmed.len() - trimmed.trim_end_matches('#').len();
                    let close = start + trimmed.len() - hashes;
                    if hashes > 0 && close > open_end && self.text.as_bytes()[close - 1] == b' ' {
                        self.hide(close - 1, start + trimmed.len());
                    }
                }
                self.children(node);
            }
            _ => self.children(node),
        }
    }

    /// Where the opening mark of a strong, emphasis or strikethrough ends, and where its closing mark starts: around
    /// its children.
    fn inline_marks(&self, node: &Node, from: usize, to: usize) -> (usize, usize) {
        let children = node.children().map(Vec::as_slice).unwrap_or_default();
        let open = children.first().and_then(Node::position).map(|p| p.start.offset);
        let close = children.last().and_then(Node::position).map(|p| p.end.offset);
        match (open, close) {
            (Some(open), Some(close)) => (open, close),
            _ => {
                let c = self.text.as_bytes()[from];
                let n = self.text[from..to]
                    .bytes()
                    .take_while(|&b| b == c)
                    .count()
                    .min((to - from) / 2);
                (from + n, to - n)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(text: &str, cursor: Option<usize>) -> String {
        let tree = parse(text).unwrap();
        let selection = cursor.map(|at| at..at);
        let looks = looks(&tree, text, selection.as_ref().map(std::slice::from_ref));
        let mut out = String::new();
        for (i, c) in text.char_indices() {
            if looks.iter().any(|l| matches!(l, Look::Hide(r) if r.contains(&i))) {
                continue;
            }
            if looks.iter().any(|l| matches!(l, Look::Bullet(r) if r.start == i)) {
                out.push('•');
                continue;
            }
            out.push(c);
        }
        out
    }

    fn marks(text: &str) -> Vec<(&str, Style)> {
        let tree = parse(text).unwrap();
        looks(&tree, text, None)
            .into_iter()
            .filter_map(|l| match l {
                Look::Mark(r, style) => Some((&text[r], style)),
                _ => None,
            })
            .collect()
    }

    /// The lines of code blocks: where each starts, and whether it is the first, the last and a hidden fence.
    fn code_lines(text: &str, cursor: Option<usize>) -> Vec<(usize, bool, bool, bool)> {
        let tree = parse(text).unwrap();
        let selection = cursor.map(|at| at..at);
        line_styles(&looks(&tree, text, selection.as_ref().map(std::slice::from_ref)))
            .into_iter()
            .filter(|(_, s)| s.code_block)
            .map(|(at, s)| (at, s.code_first, s.code_last, s.fence))
            .collect()
    }

    #[test]
    fn the_inline_marks_are_hidden_away_from_the_cursor() {
        let text = "**太字** と `code` と *斜め* と ~~消し~~";
        assert_eq!(shown(text, None), "太字 と code と 斜め と 消し");
        assert_eq!(
            marks(text),
            [
                ("**太字**", Style::Strong),
                ("code", Style::Code),
                ("*斜め*", Style::Emphasis),
                ("~~消し~~", Style::Strikethrough)
            ]
        );
        // The cursor in or next to one shows its marks.
        assert_eq!(shown(text, Some(2)), "**太字** と code と 斜め と 消し");
        assert_eq!(
            shown(text, Some(text.find(" と").unwrap())),
            "**太字** と code と 斜め と 消し"
        );
        assert_eq!(
            shown(text, Some(text.find("code").unwrap())),
            "太字 と `code` と 斜め と 消し"
        );
    }

    #[test]
    fn a_heading_s_marks_are_hidden_off_its_line() {
        let text = "# 見出し\n本文";
        assert_eq!(shown(text, Some(text.len())), "見出し\n本文");
        assert_eq!(shown(text, Some(0)), text);
        let tree = parse(text).unwrap();
        assert_eq!(
            line_styles(&looks(&tree, text, None)),
            [(
                0,
                LineStyle {
                    heading: 1,
                    ..LineStyle::default()
                }
            )]
        );
        assert_eq!(shown("## 閉じる ##", None), "閉じる");
        assert_eq!(
            shown("見出し\n===", None),
            "見出し\n===",
            "a setext heading stays as typed"
        );
    }

    #[test]
    fn a_link_shows_its_text() {
        let text = "[Gasho](https://example.com) と <https://a.example> と https://b.example";
        assert_eq!(shown(text, None), "Gasho と https://a.example と https://b.example");
        assert_eq!(
            marks(text),
            [
                ("Gasho", Style::Link),
                ("https://a.example", Style::Link),
                ("https://b.example", Style::Link)
            ]
        );
        assert_eq!(shown("[参照]", None), "[参照]", "a reference alone is text");
    }

    #[test]
    fn a_quote_and_a_list_are_drawn_without_their_marks() {
        let text = "> 引用\n> 続き\n\n- 一つ\n- 二つ\n\n1. 番号";
        assert_eq!(shown(text, None), "引用\n続き\n\n• 一つ\n• 二つ\n\n1. 番号");
        let tree = parse(text).unwrap();
        let quotes: Vec<usize> = line_styles(&looks(&tree, text, None))
            .into_iter()
            .filter(|(_, s)| s.quote)
            .map(|(at, _)| at)
            .collect();
        assert_eq!(quotes, [0, text.find("> 続き").unwrap()]);
        // The cursor on a line shows its mark.
        assert_eq!(shown(text, Some(1)), "> 引用\n続き\n\n• 一つ\n• 二つ\n\n1. 番号");
        let at = text.find("- 二つ").unwrap();
        assert_eq!(shown(text, Some(at + 1)), "引用\n続き\n\n• 一つ\n- 二つ\n\n1. 番号");
    }

    // gasho-web hides each `QuoteMark` with the space after it.
    #[test]
    fn a_quote_in_a_quote_or_in_a_list_is_drawn_without_its_marks_too() {
        for (text, drawn) in [
            ("> > a\n> > b", "a\nb"),
            (">> a\n>>b", "a\nb"),
            ("> > > a", "a"),
            ("- > a\n  > b", "• a\n  b"),
            ("1. > a", "1. a"),
            ("> - > a\n>   > b", "• a\n  b"),
            // Lines that go on without the marks, or with one of them.
            ("> > a\n> b\nc", "a\nb\nc"),
        ] {
            assert_eq!(shown(text, None), drawn, "{text}");
        }
        // The cursor on a line shows its marks alone.
        assert_eq!(shown("> > a\n> > b", Some(0)), "> > a\nb");
        assert_eq!(shown("- > a\n  > b", Some(9)), "• a\n  > b");
    }

    #[test]
    fn a_fenced_code_block_hides_its_fences_off_its_lines() {
        let text = "前\n```rust\nlet a = 1;\n```\n後";
        assert_eq!(shown(text, Some(0)), "前\n\nlet a = 1;\n\n後");
        let at = text.find("let").unwrap();
        assert_eq!(shown(text, Some(at)), text);
        let tree = parse(text).unwrap();
        let styles = line_styles(&looks(&tree, text, Some(std::slice::from_ref(&(0..0)))));
        let fence = |s: &LineStyle| (s.code_block, s.code_first, s.code_last, s.fence);
        assert_eq!(
            styles.iter().map(|(_, s)| fence(s)).collect::<Vec<_>>(),
            [
                (true, true, false, true),
                (true, false, false, false),
                (true, false, true, true)
            ]
        );
    }

    #[test]
    fn an_unclosed_code_block_may_end_in_a_letter_of_many_bytes() {
        // Each text, what is drawn of it without the focus and with the cursor at its end, and where its lines start.
        for (text, away, inside, starts) in [
            ("```\n日本", "\n日本", "```\n日本", vec![0, 4]),
            ("```あ", "", "```あ", vec![0]),
            ("~~~なるほど", "", "~~~なるほど", vec![0]),
            ("> ```\n> あ", "\nあ", "```\n> あ", vec![0, 6]),
            ("```\n😀", "\n😀", "```\n😀", vec![0, 4]),
            // A full-width space after the fence: the fence closes nothing, and is code.
            (
                "```\na\n```\u{3000}",
                "\na\n```\u{3000}",
                "```\na\n```\u{3000}",
                vec![0, 4, 6],
            ),
        ] {
            assert_eq!(shown(text, None), away, "{text}");
            assert_eq!(shown(text, Some(text.len())), inside, "{text}");
            let last = starts.len() - 1;
            let lines = |hidden: bool| -> Vec<_> {
                (starts.iter().enumerate())
                    .map(|(i, at)| (*at, i == 0, i == last, hidden && i == 0))
                    .collect()
            };
            assert_eq!(code_lines(text, None), lines(true), "{text}");
            assert_eq!(code_lines(text, Some(text.len())), lines(false), "{text}");
        }
    }

    // 4rtofl/Gasho.Epic#1779: markdown-rs 1.0.0 panics on it from "1." on.
    #[test]
    fn a_numbered_list_after_a_bullet_s_unclosed_code_block_is_drawn_as_it_is_typed() {
        let text = "- ```\n1. a";
        for end in 1..=text.len() {
            assert!(parse(&text[..end]).is_some(), "{:?}", &text[..end]);
        }
        assert_eq!(shown(text, Some(text.len())), "• ```\n1. a");
        assert_eq!(shown(text, None), "\n1. a");
    }

    // 4rtofl/Gasho.Epic#1779: markdown-rs still panics on it with the fix Cargo.toml has it with.
    #[test]
    fn a_text_the_parser_panics_on_has_no_looks() {
        assert_eq!(parse("- [\n  -|\n><"), None);
    }

    #[test]
    fn an_indented_code_block_that_starts_with_a_fence_s_mark_stays_as_typed() {
        for text in ["前\n\n    ~/bin/run.sh\n    ls", "前\n\n    ```js\n    ls"] {
            let second = text.find("    ls").unwrap();
            for cursor in [None, Some(0), Some(text.len())] {
                assert_eq!(shown(text, cursor), text);
                assert_eq!(
                    code_lines(text, cursor),
                    [(5, true, false, false), (second, false, true, false)],
                    "{text}"
                );
            }
        }
    }

    #[test]
    fn an_escape_hides_its_backslash() {
        assert_eq!(shown(r"\*そのまま\*", None), "*そのまま*");
        // The cursor shows the backslash of the escape it touches only.
        assert_eq!(shown(r"\*そのまま\*", Some(0)), r"\*そのまま*");
    }
}
