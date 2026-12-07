//! The Markdown of a transcript's text, read into the few blocks and inline marks the screen draws: headings, fenced
//! code, lists, quotes and paragraphs, with inline code and bold. What it does not know stays as written.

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
    /// The lines after `>`, read as blocks of their own.
    Quote(Vec<Block>),
    Paragraph(Vec<Inline>),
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
}

pub fn parse(text: &str) -> Vec<Block> {
    let lines: Vec<&str> = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).collect();
    parse_lines(&lines)
}

fn parse_lines(lines: &[&str]) -> Vec<Block> {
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
                spans: inlines(rest.trim()),
            });
            at += 1;
        } else if quote(line).is_some() {
            let mut inner = Vec::new();
            while let Some(rest) = lines.get(at).and_then(|l| quote(l)) {
                inner.push(rest);
                at += 1;
            }
            blocks.push(Block::Quote(parse_lines(&inner)));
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
                    .map(|(item, text)| ListItem {
                        spans: inlines(&text),
                        ..item
                    })
                    .collect(),
            });
        } else {
            let mut paragraph = Vec::new();
            while at < lines.len() && !lines[at].trim().is_empty() && !starts_block(lines[at]) {
                // Its indent kept: code pasted without a fence keeps its shape.
                paragraph.push(lines[at].trim_end());
                at += 1;
            }
            blocks.push(Block::Paragraph(inlines(&paragraph.join("\n"))));
        }
    }
    blocks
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

/// The inline code and bold of `text`. A mark never closed is text as written.
pub fn inlines(text: &str) -> Vec<Inline> {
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
