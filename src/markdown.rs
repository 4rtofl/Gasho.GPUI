//! Markdown blocks and inline styling for conversation text and file previews.

use ::markdown::{Constructs, ParseOptions, mdast};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    /// `#` to `###`; more `#` are drawn as `###`.
    Heading {
        level: u8,
        spans: Vec<Inline>,
    },
    /// Between fences of ``` or ~~~, as written. A fence never closed runs to the end of the text.
    CodeBlock {
        lang: Option<String>,
        code: String,
    },
    List {
        ordered: bool,
        items: Vec<ListItem>,
    },
    Table {
        alignments: Vec<Alignment>,
        rows: Vec<Vec<Vec<Inline>>>,
    },
    /// The lines after `>`, read as blocks of their own.
    Quote(Vec<Block>),
    Paragraph(Vec<Inline>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alignment {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListItem {
    /// The number written before it, in an ordered list.
    pub number: Option<u64>,
    /// How far it is indented, by two spaces (a tab counts as one step), for a list within a list.
    pub depth: usize,
    pub spans: Vec<Inline>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inline {
    Text(String),
    Code(String),
    Bold(String),
    Strong(Vec<Inline>),
    Italic(Vec<Inline>),
    Strike(Vec<Inline>),
    Link { label: Vec<Inline>, url: String },
    TaskMarker(bool),
}

pub fn parse(text: &str) -> Vec<Block> {
    parse_document(text, true)
}

pub fn parse_basic(text: &str) -> Vec<Block> {
    parse_document(text, false)
}

fn parse_document(text: &str, gfm: bool) -> Vec<Block> {
    let lines: Vec<&str> = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).collect();
    parse_lines(&lines, gfm)
}

fn parse_lines(lines: &[&str], gfm: bool) -> Vec<Block> {
    let parse_inline = if gfm { inlines } else { basic_inlines };
    let mut blocks = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        let line = lines[at];
        if line.trim().is_empty() {
            at += 1;
            continue;
        }
        if let Some((fence, lang)) = fence_open(line) {
            at += 1;
            let mut code = Vec::new();
            while at < lines.len() && !fence_close(lines[at], fence) {
                code.push(lines[at]);
                at += 1;
            }
            // Past the closing fence, or the end when there was none.
            at += 1;
            blocks.push(Block::CodeBlock {
                lang,
                code: code.join("\n"),
            });
        } else if let Some((level, rest)) = heading(line) {
            blocks.push(Block::Heading {
                level,
                spans: parse_inline(rest.trim()),
            });
            at += 1;
        } else if quote(line).is_some() {
            let mut inner = Vec::new();
            while let Some(rest) = lines.get(at).and_then(|l| quote(l)) {
                inner.push(rest);
                at += 1;
            }
            blocks.push(Block::Quote(parse_lines(&inner, gfm)));
        } else if let Some(first) = list_item(line) {
            let ordered = first.0.number.is_some();
            let mut items: Vec<(ListItem, String)> = Vec::new();
            while at < lines.len() {
                let line = lines[at];
                match list_item(line) {
                    Some((item, text)) if item.number.is_some() == ordered => items.push((item, text.to_owned())),
                    Some(_) => break,
                    // An indented line goes on with the item above it.
                    None if !line.trim().is_empty() && line.starts_with([' ', '\t']) && !starts_block(line) => {
                        if let Some((_, text)) = items.last_mut() {
                            text.push('\n');
                            text.push_str(line.trim());
                        }
                    }
                    None => break,
                }
                at += 1;
            }
            blocks.push(Block::List {
                ordered,
                items: items
                    .into_iter()
                    .map(|(mut item, text)| {
                        item.spans = if gfm { task_inlines(&text) } else { basic_inlines(&text) };
                        item
                    })
                    .collect(),
            });
        } else if gfm && let Some((table, count)) = table(&lines[at..]) {
            blocks.push(table);
            at += count;
        } else {
            let mut paragraph = Vec::new();
            while at < lines.len() && !lines[at].trim().is_empty() && !starts_block(lines[at]) {
                // Its indent kept: code pasted without a fence keeps its shape.
                paragraph.push(lines[at].trim_end());
                at += 1;
            }
            blocks.push(Block::Paragraph(parse_inline(&paragraph.join("\n"))));
        }
    }
    blocks
}

fn task_inlines(text: &str) -> Vec<Inline> {
    if let Some(rest) = text.get(3..).filter(|rest| rest.starts_with([' ', '\t', '\n'])) {
        let checked = match &text[..3] {
            "[x]" | "[X]" => Some(true),
            "[ ]" | "[\t]" => Some(false),
            _ => None,
        };
        if let Some(checked) = checked {
            let mut spans = vec![Inline::TaskMarker(checked)];
            spans.extend(inlines(rest.trim_start()));
            return spans;
        }
    }
    inlines(text)
}

fn table(lines: &[&str]) -> Option<(Block, usize)> {
    let separator = lines.get(1)?.trim();
    if !separator.contains(['|', ':'])
        || !separator.contains('-')
        || !separator
            .bytes()
            .all(|b| matches!(b, b'|' | b':' | b'-' | b' ' | b'\t'))
    {
        return None;
    }
    let count = 2 + lines[2..]
        .iter()
        .take_while(|line| !line.trim().is_empty() && !starts_block(line))
        .count();
    let mut source = String::new();
    for line in &lines[..count] {
        let line = line.trim_start();
        // A leading pipe keeps markdown-rs from trying a list marker before the table row.
        if !line.starts_with('|') {
            source.push('|');
        }
        source.push_str(line);
        source.push('\n');
    }
    let options = ParseOptions {
        constructs: Constructs {
            gfm_table: true,
            ..inline_options().constructs
        },
        ..ParseOptions::default()
    };
    let mdast::Node::Root(root) = ::markdown::to_mdast(&source, &options).ok()? else {
        return None;
    };
    let mdast::Node::Table(table) = root.children.into_iter().next()? else {
        return None;
    };
    let count = table.position?.end.line;
    let alignments: Vec<_> = table
        .align
        .into_iter()
        .map(|align| match align {
            mdast::AlignKind::Center => Alignment::Center,
            mdast::AlignKind::Right => Alignment::Right,
            _ => Alignment::Left,
        })
        .collect();
    let rows = table
        .children
        .into_iter()
        .filter_map(|row| match row {
            mdast::Node::TableRow(row) => {
                let mut cells: Vec<_> = row
                    .children
                    .into_iter()
                    .take(alignments.len())
                    .filter_map(|cell| match cell {
                        mdast::Node::TableCell(cell) => Some(convert_inlines(cell.children, &source)),
                        _ => None,
                    })
                    .collect();
                cells.resize_with(alignments.len(), Vec::new);
                Some(cells)
            }
            _ => None,
        })
        .collect();
    Some((Block::Table { alignments, rows }, count))
}

/// Whether `line` starts a block other than a paragraph, which ends the paragraph or the list item before it.
fn starts_block(line: &str) -> bool {
    fence_open(line).is_some() || heading(line).is_some() || quote(line).is_some() || list_item(line).is_some()
}

/// The fence's character and length, and the language written after it.
fn fence_open(line: &str) -> Option<((char, usize), Option<String>)> {
    let line = line.trim_start();
    let mark = line.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let length = line.chars().take_while(|c| *c == mark).count();
    if length < 3 {
        return None;
    }
    let info = line[length..].trim();
    // A backtick in the info string would make it inline code, as in CommonMark.
    if mark == '`' && info.contains('`') {
        return None;
    }
    let lang = info.split_whitespace().next().map(str::to_owned);
    Some(((mark, length), lang))
}

fn fence_close(line: &str, (mark, length): (char, usize)) -> bool {
    let line = line.trim();
    line.chars().count() >= length && line.chars().all(|c| c == mark)
}

/// The level and the text of a heading: `#`s, then a space.
fn heading(line: &str) -> Option<(u8, &str)> {
    let line = line.trim_start();
    let hashes = line.bytes().take_while(|b| *b == b'#').count();
    if hashes == 0 {
        return None;
    }
    let rest = &line[hashes..];
    if !(rest.is_empty() || rest.starts_with([' ', '\t'])) {
        return None;
    }
    Some((hashes.min(3) as u8, rest))
}

/// What follows `>` and the one space after it.
fn quote(line: &str) -> Option<&str> {
    let rest = line.trim_start().strip_prefix('>')?;
    Some(rest.strip_prefix(' ').unwrap_or(rest))
}

/// `- `, `* ` or a number with `. `, and the text after it.
fn list_item(line: &str) -> Option<(ListItem, &str)> {
    let body = line.trim_start();
    let indent = &line[..line.len() - body.len()];
    let depth = indent.chars().map(|c| if c == '\t' { 2 } else { 1 }).sum::<usize>() / 2;
    let (number, rest) = if let Some(rest) = body.strip_prefix(['-', '*']) {
        (None, rest)
    } else {
        let digits = body.bytes().take_while(u8::is_ascii_digit).count();
        let rest = body[digits..].strip_prefix('.')?;
        (Some(body[..digits].parse().ok()?), rest)
    };
    if !rest.starts_with([' ', '\t']) {
        return None;
    }
    let item = ListItem {
        number,
        depth,
        spans: vec![],
    };
    Some((item, rest.trim()))
}

pub fn inlines(text: &str) -> Vec<Inline> {
    let Ok(mdast::Node::Root(root)) = ::markdown::to_mdast(text, &inline_options()) else {
        return basic_inlines(text);
    };
    let mut spans = Vec::new();
    let mut end = 0;
    for node in root.children {
        if let mdast::Node::Paragraph(paragraph) = node
            && let Some(position) = paragraph.position
        {
            if end < position.start.offset {
                spans.push(Inline::Text(text[end..position.start.offset].to_owned()));
            }
            spans.extend(convert_inlines(paragraph.children, text));
            end = position.end.offset;
        }
    }
    // Keep the original parser's whitespace and code span behavior for existing syntax.
    if spans
        .iter()
        .any(|span| !matches!(span, Inline::Text(_) | Inline::Code(_) | Inline::Bold(_)))
    {
        if end < text.len() {
            spans.push(Inline::Text(text[end..].to_owned()));
        }
        spans
    } else {
        basic_inlines(text)
    }
}

fn inline_options() -> ParseOptions {
    ParseOptions {
        constructs: Constructs {
            block_quote: false,
            code_fenced: false,
            code_indented: false,
            definition: false,
            heading_atx: false,
            heading_setext: false,
            html_flow: false,
            html_text: false,
            list_item: false,
            thematic_break: false,
            gfm_autolink_literal: true,
            gfm_strikethrough: true,
            ..Constructs::default()
        },
        ..ParseOptions::default()
    }
}

fn convert_inlines(nodes: Vec<mdast::Node>, source: &str) -> Vec<Inline> {
    nodes
        .into_iter()
        .map(|node| match node {
            mdast::Node::Text(text) => Inline::Text(text.value),
            mdast::Node::InlineCode(code) => Inline::Code(code.value),
            mdast::Node::Strong(strong) => {
                let stars = strong
                    .position
                    .is_some_and(|p| source[p.start.offset..].starts_with("**"));
                let children = convert_inlines(strong.children, source);
                match (&children[..], stars) {
                    ([Inline::Text(text)], true) => Inline::Bold(text.clone()),
                    _ => Inline::Strong(children),
                }
            }
            mdast::Node::Emphasis(emphasis) => Inline::Italic(convert_inlines(emphasis.children, source)),
            mdast::Node::Delete(delete) => Inline::Strike(convert_inlines(delete.children, source)),
            mdast::Node::Link(link) => Inline::Link {
                label: convert_inlines(link.children, source),
                url: link.url,
            },
            mdast::Node::Break(_) => Inline::Text("\n".to_owned()),
            node => Inline::Text(
                node.position()
                    .map_or_else(String::new, |p| source[p.start.offset..p.end.offset].to_owned()),
            ),
        })
        .collect()
}

/// The inline code and bold of `text`. A mark never closed is text as written.
fn basic_inlines(text: &str) -> Vec<Inline> {
    let mut spans = Vec::new();
    let mut plain = String::new();
    let mut rest = text;
    while let Some(at) = rest.find(['`', '*']) {
        plain.push_str(&rest[..at]);
        rest = &rest[at..];
        if rest.starts_with('`') {
            let ticks = rest.bytes().take_while(|b| *b == b'`').count();
            let fence = &rest[..ticks];
            let after = &rest[ticks..];
            match closing_ticks(after, ticks) {
                Some(end) if !after[..end].trim().is_empty() => {
                    push_text(&mut spans, &mut plain);
                    spans.push(Inline::Code(trim_one_space(&after[..end]).to_owned()));
                    rest = &after[end + ticks..];
                }
                _ => {
                    plain.push_str(fence);
                    rest = after;
                }
            }
        } else if let Some(after) = rest.strip_prefix("**") {
            match after.find("**") {
                Some(end) if !after[..end].trim().is_empty() => {
                    push_text(&mut spans, &mut plain);
                    spans.push(Inline::Bold(after[..end].to_owned()));
                    rest = &after[end + 2..];
                }
                _ => {
                    plain.push_str("**");
                    rest = after;
                }
            }
        } else {
            plain.push('*');
            rest = &rest[1..];
        }
    }
    plain.push_str(rest);
    push_text(&mut spans, &mut plain);
    spans
}

/// Where a run of exactly `ticks` backticks starts in `text`.
fn closing_ticks(text: &str, ticks: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'`' {
            let run = bytes[at..].iter().take_while(|b| **b == b'`').count();
            if run == ticks {
                return Some(at);
            }
            at += run;
        } else {
            at += 1;
        }
    }
    None
}

/// `` ` a ` `` holds "a": one space at each end is the room around the backticks, as in CommonMark.
fn trim_one_space(code: &str) -> &str {
    match code.strip_prefix(' ').and_then(|c| c.strip_suffix(' ')) {
        Some(inner) if !inner.is_empty() => inner,
        _ => code,
    }
}

fn push_text(spans: &mut Vec<Inline>, plain: &mut String) {
    if !plain.is_empty() {
        spans.push(Inline::Text(std::mem::take(plain)));
    }
}
