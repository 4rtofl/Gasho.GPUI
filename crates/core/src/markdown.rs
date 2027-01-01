// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! Markdown as gasho-web draws it with react-markdown (`components/markdown.tsx`): CommonMark with GitHub's extensions
//! (remark-gfm) and a single newline as a line break (remark-breaks). markdown-rs builds the same syntax tree as remark
//! (both are micromark's), which [`parse`] reads into the blocks and spans gasho-gpui's `ui::markdown_view` draws.

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::LazyLock;

use ::markdown::{ParseOptions, mdast};
use serde::{Deserialize, Serialize};

use crate::i18n;

pub mod card;

/// wasm-plugins (4rtofl/Gasho.GPUI#840, docs/canary.md): whether how much is read is bounded, in Gasho Canary alone: how
/// many marks a line of Markdown has, how deep they go and how much an image holds decoded. What a plugin's view shows
/// comes from pages and comments of anyone's; a reply is read by the same code, and bounded with it. It is here, not in
/// `trial`: this file is of none of the app's state.
pub const BOUNDED: bool = cfg!(feature = "canary");

/// What becomes of the raw HTML in a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Html {
    /// Left out, its text kept: Claude's text, a plan and a file (`MarkdownText`, react-markdown's `skipHtml`).
    Skip,
    /// Shown as typed: what the user typed (`UserMarkdown`).
    Text,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Block {
    /// `#` to `######`.
    Heading {
        level: u8,
        spans: Vec<Inline>,
    },
    Paragraph(Vec<Inline>),
    /// A fenced or an indented code block. `lang` is the first word after the fence, as far as gasho-web's `Pre` reads
    /// it (`[\w+#.-]+`), or "text".
    CodeBlock {
        lang: String,
        code: String,
        /// Whether its closing fence is not there (yet), as a card's parser reads it (gasho-web's `MarkdownBlocks`);
        /// none where the parser does not say (`MarkdownText`), but for a Mermaid's fence not closed.
        open: Option<bool>,
    },
    List(List),
    Quote(Vec<Block>),
    Table(Table),
    /// `---`, `***` or `___`.
    Rule,
    /// Raw HTML between the blocks, shown as typed ([`Html::Text`]) with its white space collapsed.
    Html(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct List {
    pub ordered: bool,
    /// The number of its first item, which the others count on from.
    pub start: u32,
    /// Whether a blank line is between its items, or in one: its paragraphs are then paragraphs, with room around them.
    pub loose: bool,
    pub items: Vec<ListItem>,
}

impl List {
    /// A task list (`contains-task-list`): an item of it has a box.
    pub fn has_tasks(&self) -> bool {
        self.items.iter().any(|item| item.checked.is_some())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListItem {
    /// A task's box: `[x]` checked, `[ ]` not.
    pub checked: Option<bool>,
    /// Where the `[` of its box is in the text, in bytes: none where another box than one right after its bullet may be
    /// it, and in a card.
    pub mark: Option<usize>,
    pub blocks: Vec<Block>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Table {
    /// One for each column: none when its delimiter has no colon.
    pub aligns: Vec<Option<Alignment>>,
    pub head: Vec<Vec<Inline>>,
    /// Each with a cell for each column: the missing ones empty, the ones past the last column left out.
    pub rows: Vec<Vec<Vec<Inline>>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Alignment {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Inline {
    Text(String),
    /// A line break: a newline in a paragraph, as remark-breaks makes it.
    Break,
    Code(String),
    Strong(Vec<Inline>),
    Emphasis(Vec<Inline>),
    Strike(Vec<Inline>),
    /// `url` as written: [`safe_href`] says whether it may be opened.
    Link {
        label: Vec<Inline>,
        url: String,
    },
    /// Shown as a link to it (`画像：…`); in Claude's replies, as a picture.
    Image {
        alt: String,
        url: String,
    },
}

/// What `read` returns, or none if it panics. markdown-rs does on a few texts (4rtofl/Gasho.Epic#1779), and they are read
/// on the thread that draws the screen, which a panic would end the app from. The panic is still told, by its hook. On the
/// web a panic aborts, and none is caught: there is only the fix Cargo.toml has markdown-rs with.
pub(crate) fn caught<T>(read: impl FnOnce() -> T + std::panic::UnwindSafe) -> Option<T> {
    std::panic::catch_unwind(read).ok()
}

/// `text` as react-markdown with remark-gfm and remark-breaks reads it, or as it is written where markdown-rs panics on
/// it.
pub fn parse(text: &str, html: Html) -> Vec<Block> {
    caught(|| read(text, html)).unwrap_or_else(|| as_written(text))
}

fn read(text: &str, html: Html) -> Vec<Block> {
    if !text.is_empty()
        && !text.starts_with('\u{feff}')
        // A branch per byte keeps the compiler from vectorizing this check. Stop at the first chunk with markup.
        && text.as_bytes().chunks(64).all(|chunk| {
            chunk.iter().fold(true, |plain, b| plain & (!b.is_ascii() | b.is_ascii_alphanumeric()))
        })
    {
        return as_written(text);
    }
    if let Some((lang, body)) = text.strip_prefix("```").and_then(|s| s.split_once('\n'))
        && lang.bytes().all(|b| b.is_ascii_alphanumeric())
        && let Some(code) = body.strip_suffix('\n').unwrap_or(body).strip_suffix("\n```")
        && !code.contains('\r')
        && !code.contains('\0')
        && !code.contains('`')
    {
        return vec![Block::CodeBlock {
            lang: code_language(Some(lang)),
            code: code.to_owned(),
            open: None,
        }];
    }
    if BOUNDED && over_marked(text) {
        return as_written(text);
    }
    parse_gfm(text, html)
}

/// `text` as it is written, not read as Markdown.
pub fn as_written(text: &str) -> Vec<Block> {
    vec![Block::Paragraph(vec![Inline::Text(text.to_owned())])]
}

/// A line that starts with more marks than these is no Markdown anyone writes, and markdown-rs takes the longer to read
/// the more there are.
const MOST_MARKS: usize = 100;

/// How many marks of quotes, lists and footnotes `line` starts with, one after another, and what follows them.
fn marks(line: &str) -> (usize, &str) {
    let mut count = 0;
    let mut rest = line.trim_start_matches(BLANK);
    while let Some(after) = after_mark(rest) {
        count += 1;
        rest = after.trim_start_matches(BLANK);
    }
    (count, rest)
}

const BLANK: [char; 2] = [' ', '\t'];

/// Whether a line of `text` starts with more marks than [`MOST_MARKS`]. Those of a code block are none, and its lines
/// are not counted where it is sure to be one: between two fences, the first at the start of its line, with nothing
/// before it that could take it for something else. From where it is not, every line is counted.
fn over_marked(text: &str) -> bool {
    let over = |line: &str| marks(line).0 > MOST_MARKS;
    // The fence the lines are after, and whether one of them has too many, should it not be closed.
    let mut fence: Option<(char, usize)> = None;
    let mut held = false;
    // A row of a table may look like a fence.
    let mut table = false;
    let mut sure = true;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let lines = (text.split('\n')).flat_map(|line| line.strip_suffix('\r').unwrap_or(line).split('\r'));
    for line in lines {
        if let Some((mark, size)) = fence {
            let inner = line.trim_start_matches(BLANK);
            let after = inner.trim_start_matches(mark);
            if inner.len() - after.len() < size || !after.trim_matches(BLANK).is_empty() {
                held |= over(line);
                continue;
            }
            let indent = &line[..line.len() - inner.len()];
            if indent.len() > 3 || indent.contains('\t') {
                // As far in as this, it is a line of the code.
                if held {
                    return true;
                }
                sure = false;
            }
            (fence, held) = (None, false);
            continue;
        }
        let (count, rest) = marks(line);
        if count > MOST_MARKS {
            return true;
        }
        if !sure {
            continue;
        }
        fence = opening(line).filter(|_| !table);
        if fence.is_none() {
            sure = !["<", "```", "~~~"].iter().any(|starts| rest.starts_with(starts));
            table = match line.trim_matches(BLANK) {
                "" => false,
                _ => table || (rest.contains('-') && rest.chars().all(|c| "-:| \t".contains(c))),
            };
        }
    }
    held
}

/// The mark of the fence `line` is, at its start, and how many there are: one that opens a code block.
fn opening(line: &str) -> Option<(char, usize)> {
    let mark = line.chars().next().filter(|mark| matches!(mark, '`' | '~'))?;
    let after = line.trim_start_matches(mark);
    let size = line.len() - after.len();
    (size >= 3 && (mark == '~' || !after.contains('`'))).then_some((mark, size))
}

/// What follows the mark `text` starts with, if it does with one.
fn after_mark(text: &str) -> Option<&str> {
    if let Some(after) = text.strip_prefix('>') {
        return Some(after);
    }
    if let Some(note) = text.strip_prefix("[^") {
        // A bracket or a backslash of its name may be escaped.
        let mut name = note.char_indices();
        while let Some((at, char)) = name.next() {
            match char {
                ']' => return note[at + 1..].strip_prefix(':'),
                '[' | ' ' | '\t' => return None,
                '\\' if note[at + 1..].starts_with(['[', ']', '\\']) => _ = name.next(),
                _ => {}
            }
        }
        return None;
    }
    let digits = text.bytes().take_while(u8::is_ascii_digit).count();
    let after = match digits {
        0 => text.strip_prefix(['-', '+', '*'])?,
        1..=9 => text[digits..].strip_prefix(['.', ')'])?,
        _ => return None,
    };
    (after.is_empty() || after.starts_with([' ', '\t'])).then_some(after)
}

/// How many quotes, lists and footnotes hold one another as they are read, and, in a line of text, how many emphases and
/// links.
const DEEPEST: usize = 32;

/// `nodes`, `deep` of them in, without those deeper than [`DEEPEST`]: what they hold is in their place. What reads
/// and draws the nodes goes into them as deep as they go, on the stack.
fn shallow(mut nodes: Vec<mdast::Node>, deep: usize) -> Vec<mdast::Node> {
    let mut out = Vec::with_capacity(nodes.len());
    // The next one last.
    nodes.reverse();
    while let Some(mut node) = nodes.pop() {
        let deeper = match &node {
            mdast::Node::Blockquote(_)
            | mdast::Node::List(_)
            | mdast::Node::FootnoteDefinition(_)
            | mdast::Node::Emphasis(_)
            | mdast::Node::Strong(_)
            | mdast::Node::Delete(_)
            | mdast::Node::Link(_)
            | mdast::Node::LinkReference(_) => deep + 1,
            // The text in it starts anew.
            mdast::Node::Paragraph(_) | mdast::Node::Heading(_) | mdast::Node::Table(_) => 0,
            _ => deep,
        };
        let of_list = matches!(node, mdast::Node::List(_));
        if let Some(children) = node.children_mut() {
            let held = std::mem::take(children);
            if deeper > DEEPEST {
                for mut child in held.into_iter().rev() {
                    // An item is none without its list.
                    match child.children_mut().filter(|_| of_list) {
                        Some(of_item) => nodes.extend(std::mem::take(of_item).into_iter().rev()),
                        None => nodes.push(child),
                    }
                }
                continue;
            }
            *children = shallow(held, deeper);
        }
        out.push(node);
    }
    out
}

fn parse_gfm(text: &str, html: Html) -> Vec<Block> {
    let options = ParseOptions::gfm();
    let mut source = Cow::Borrowed(text);
    // Where a `|` was put in it.
    let mut added: Vec<usize> = Vec::new();
    loop {
        // Only MDX's syntax can fail to parse.
        let Ok(mdast::Node::Root(root)) = ::markdown::to_mdast(&source, &options) else {
            return as_written(text);
        };
        let nodes = if BOUNDED {
            shallow(root.children, 0)
        } else {
            root.children
        };
        let mut cut = Vec::new();
        if source.contains('|') {
            find_cut_rows(&source, &nodes, &mut cut);
        }
        if cut.is_empty() {
            let mut reader = Reader {
                html,
                source: &source,
                added,
                definitions: HashMap::new(),
                notes: HashMap::new(),
                cited: RefCell::default(),
            };
            if source.contains('[') {
                reader.collect_definitions(&nodes);
            }
            let mut blocks = reader.blocks(nodes);
            blocks.extend(reader.footnotes());
            return blocks;
        }
        cut.sort_unstable();
        for at in &mut added {
            let before = *at;
            *at += cut.iter().filter(|&&cut| cut <= before).count();
        }
        added.extend(cut.iter().enumerate().map(|(i, at)| at + i));
        let mut mended = source.into_owned();
        for at in cut.into_iter().rev() {
            mended.insert(at, '|');
        }
        source = Cow::Owned(mended);
    }
}

/// Where a table's row was read as a paragraph after it: markdown-rs (unlike micromark, which remark uses) never tries a
/// table's row at a line starting with `*`, `_`, `#`, `` ` `` or `~`, so a row with no `|` before its first cell that
/// starts so ends the table. A `|` put before it makes it the row it is, as in gasho-web.
fn find_cut_rows(source: &str, nodes: &[mdast::Node], cut: &mut Vec<usize>) {
    for pair in nodes.windows(2) {
        if let [mdast::Node::Table(table), mdast::Node::Paragraph(paragraph)] = pair
            && let (Some(table), Some(paragraph)) = (&table.position, &paragraph.position)
            && paragraph.start.line == table.end.line + 1
            && matches!(
                source.as_bytes().get(paragraph.start.offset),
                Some(b'*' | b'_' | b'#' | b'`' | b'~')
            )
        {
            cut.push(paragraph.start.offset);
        }
    }
    for node in nodes {
        if let Some(children) = node.children() {
            find_cut_rows(source, children, cut);
        }
    }
}

struct Reader<'a> {
    html: Html,
    /// The text it reads, and where a `|` was put in that ([`parse_gfm`]).
    source: &'a str,
    added: Vec<usize>,
    /// The URL of each `[label]: url`, by its label as references name it.
    definitions: HashMap<String, String>,
    /// What each `[^label]: note` says, by its label.
    notes: HashMap<String, Vec<mdast::Node>>,
    /// The labels of the footnotes referred to, in the order of their first reference (their numbers), and how many
    /// times each is.
    cited: RefCell<Vec<(String, usize)>>,
}

impl Reader<'_> {
    /// Where the `[` of the box of the task `item` is in the text as it was given ([`ListItem::mark`]).
    fn mark(&self, item: &mdast::ListItem) -> Option<usize> {
        item.checked?;
        let starts = self.source.get(item.position.as_ref()?.start.offset..)?;
        let after = after_mark(starts.trim_start_matches([' ', '\t']))?;
        let at = self.source.len() - after.trim_start_matches([' ', '\t']).len();
        let there = matches!(self.source.get(at..at + 3)?, "[ ]" | "[x]" | "[X]");
        there.then(|| at - self.added.iter().filter(|&&added| added < at).count())
    }

    /// The definitions of links and footnotes: the first one of each label, as in CommonMark.
    fn collect_definitions(&mut self, nodes: &[mdast::Node]) {
        for node in nodes {
            match node {
                mdast::Node::Definition(definition) => {
                    self.definitions
                        .entry(definition.identifier.clone())
                        .or_insert_with(|| definition.url.clone());
                }
                mdast::Node::FootnoteDefinition(note) => {
                    self.notes
                        .entry(note.identifier.clone())
                        .or_insert_with(|| note.children.clone());
                }
                _ => {}
            }
            if let Some(children) = node.children() {
                self.collect_definitions(children);
            }
        }
    }

    /// The footnotes referred to, at the end as remark-rehype puts them: a numbered list, each with a link back.
    fn footnotes(&self) -> Option<Block> {
        let mut items = Vec::new();
        // A note can refer to another one, which is numbered after it.
        loop {
            let Some((label, times)) = self.cited.borrow().get(items.len()).cloned() else {
                break;
            };
            let mut blocks = self.blocks(self.notes.get(&label).cloned().unwrap_or_default());
            if !matches!(blocks.last(), Some(Block::Paragraph(_))) {
                blocks.push(Block::Paragraph(Vec::new()));
            }
            if let Some(Block::Paragraph(spans)) = blocks.last_mut() {
                // A link back to each reference: `↩`, `↩2`, … (the number is superscript in gasho-web).
                for time in 1..=times {
                    if !spans.is_empty() {
                        push_text(spans, " ");
                    }
                    let (mark, at) = match time {
                        1 => ("↩".to_owned(), String::new()),
                        n => (format!("↩{n}"), format!("-{n}")),
                    };
                    spans.push(Inline::Link {
                        label: vec![Inline::Text(mark)],
                        url: format!("#user-content-fnref-{label}{at}"),
                    });
                }
            }
            items.push(ListItem {
                checked: None,
                mark: None,
                blocks,
            });
        }
        (!items.is_empty()).then_some(Block::List(List {
            ordered: true,
            start: 1,
            loose: true,
            items,
        }))
    }

    fn blocks(&self, nodes: Vec<mdast::Node>) -> Vec<Block> {
        nodes.into_iter().filter_map(|node| self.block(node)).collect()
    }

    fn block(&self, node: mdast::Node) -> Option<Block> {
        Some(match node {
            mdast::Node::Paragraph(paragraph) => {
                let spans = self.text_block(paragraph.children);
                // A paragraph of HTML left out has nothing to draw.
                if spans.is_empty() {
                    return None;
                }
                Block::Paragraph(spans)
            }
            mdast::Node::Heading(heading) => Block::Heading {
                level: heading.depth,
                spans: self.text_block(heading.children),
            },
            mdast::Node::Code(code) => {
                let lang = code_language(code.lang.as_deref());
                let written = code.position.as_ref();
                let written = written.and_then(|at| self.source.get(at.start.offset..at.end.offset));
                Block::CodeBlock {
                    open: (is_mermaid(&lang) && written.is_some_and(fence_is_open)).then_some(true),
                    lang,
                    code: code.value,
                }
            }
            mdast::Node::List(list) => {
                let loose = list.spread
                    || list
                        .children
                        .iter()
                        .any(|item| matches!(item, mdast::Node::ListItem(item) if item.spread));
                Block::List(List {
                    ordered: list.ordered,
                    start: list.start.unwrap_or(1),
                    loose,
                    items: list
                        .children
                        .into_iter()
                        .filter_map(|item| match item {
                            mdast::Node::ListItem(item) => Some(ListItem {
                                checked: item.checked,
                                mark: self.mark(&item),
                                blocks: self.blocks(item.children),
                            }),
                            _ => None,
                        })
                        .collect(),
                })
            }
            mdast::Node::Blockquote(quote) => Block::Quote(self.blocks(quote.children)),
            mdast::Node::Table(table) => self.table(table),
            mdast::Node::ThematicBreak(_) => Block::Rule,
            mdast::Node::Html(html) => match self.html {
                Html::Skip => return None,
                Html::Text => {
                    let mut text = Vec::new();
                    push_text(&mut text, &html.value);
                    match text.pop() {
                        Some(Inline::Text(text)) => Block::Html(text),
                        _ => return None,
                    }
                }
            },
            _ => return None,
        })
    }

    fn table(&self, table: mdast::Table) -> Block {
        let aligns: Vec<_> = table
            .align
            .iter()
            .map(|align| match align {
                mdast::AlignKind::Left => Some(Alignment::Left),
                mdast::AlignKind::Center => Some(Alignment::Center),
                mdast::AlignKind::Right => Some(Alignment::Right),
                mdast::AlignKind::None => None,
            })
            .collect();
        let mut rows = table.children.into_iter().filter_map(|row| match row {
            mdast::Node::TableRow(row) => {
                let mut cells: Vec<_> = row
                    .children
                    .into_iter()
                    .take(aligns.len())
                    .map(|cell| match cell {
                        mdast::Node::TableCell(cell) => self.text_block(cell.children),
                        _ => Vec::new(),
                    })
                    .collect();
                cells.resize_with(aligns.len(), Vec::new);
                Some(cells)
            }
            _ => None,
        });
        let head = rows.next().unwrap_or_else(|| vec![Vec::new(); aligns.len()]);
        Block::Table(Table {
            head,
            rows: rows.collect(),
            aligns,
        })
    }

    /// The spans of a block of text: without the spaces at its start and end, which the screen does not show.
    fn text_block(&self, nodes: Vec<mdast::Node>) -> Vec<Inline> {
        let mut spans = self.inlines(nodes);
        if let Some(Inline::Text(first)) = spans.first_mut() {
            first.drain(..first.len() - first.trim_start_matches(css_space).len());
        }
        if let Some(Inline::Text(last)) = spans.last_mut() {
            last.truncate(last.trim_end_matches(css_space).len());
        }
        spans.retain(|span| !matches!(span, Inline::Text(text) if text.is_empty()));
        spans
    }

    fn inlines(&self, nodes: Vec<mdast::Node>) -> Vec<Inline> {
        let mut spans = Vec::with_capacity(nodes.len());
        for node in nodes {
            self.inline(node, &mut spans);
        }
        spans
    }

    fn inline(&self, node: mdast::Node, spans: &mut Vec<Inline>) {
        match node {
            mdast::Node::Text(text)
                if !matches!(spans.last(), Some(Inline::Text(_)))
                    && !text.value.is_empty()
                    && !text.value.contains(['\n', '\r', '\t', '\x0c'])
                    && !text.value.contains("  ") =>
            {
                spans.push(Inline::Text(text.value));
            }
            mdast::Node::Text(text) => push_lines(spans, &text.value),
            mdast::Node::Break(_) => spans.push(Inline::Break),
            mdast::Node::InlineCode(code) => spans.push(Inline::Code(code.value)),
            mdast::Node::Strong(strong) => spans.push(Inline::Strong(self.inlines(strong.children))),
            mdast::Node::Emphasis(emphasis) => spans.push(Inline::Emphasis(self.inlines(emphasis.children))),
            mdast::Node::Delete(delete) => spans.push(Inline::Strike(self.inlines(delete.children))),
            mdast::Node::Link(link) => spans.push(Inline::Link {
                label: self.inlines(link.children),
                url: link.url,
            }),
            mdast::Node::LinkReference(link) => spans.push(Inline::Link {
                label: self.inlines(link.children),
                url: self.definitions.get(&link.identifier).cloned().unwrap_or_default(),
            }),
            mdast::Node::Image(image) => spans.push(Inline::Image {
                alt: image.alt,
                url: image.url,
            }),
            mdast::Node::ImageReference(image) => spans.push(Inline::Image {
                alt: image.alt,
                url: self.definitions.get(&image.identifier).cloned().unwrap_or_default(),
            }),
            mdast::Node::Html(html) => {
                if self.html == Html::Text {
                    push_text(spans, &html.value);
                }
            }
            mdast::Node::FootnoteReference(reference) => {
                let mut cited = self.cited.borrow_mut();
                let number = match cited.iter().position(|(label, _)| *label == reference.identifier) {
                    Some(at) => {
                        cited[at].1 += 1;
                        at + 1
                    }
                    None => {
                        cited.push((reference.identifier.clone(), 1));
                        cited.len()
                    }
                };
                spans.push(Inline::Link {
                    label: vec![Inline::Text(number.to_string())],
                    url: format!("#user-content-fn-{}", reference.identifier),
                });
            }
            _ => {}
        }
    }
}

/// gasho-web's `Pre` names a block's language by `/language-([\w+#.-]+)/` of its class, or "text".
fn code_language(lang: Option<&str>) -> String {
    let lang = lang.unwrap_or_default();
    let end = lang
        .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '+' | '#' | '.' | '-')))
        .unwrap_or(lang.len());
    if end == 0 {
        "text".to_owned()
    } else {
        lang[..end].to_owned()
    }
}

/// Whether a block of code in `lang` is a Mermaid's text, which says a diagram.
pub fn is_mermaid(lang: &str) -> bool {
    lang.eq_ignore_ascii_case("mermaid")
}

/// Whether the fenced block of code `written`, from its first fence on, has no fence that closes it.
fn fence_is_open(written: &str) -> bool {
    let written = written.trim();
    let Some(mark @ ('`' | '~')) = written.chars().next() else {
        return false;
    };
    let fence = written.chars().take_while(|&c| c == mark).count();
    let Some((_, last)) = written.rsplit_once('\n') else {
        return true;
    };
    // In a quote, its mark is before the fence.
    let last = last.trim_start_matches([' ', '\t', '>']);
    last.len() < fence || last.chars().any(|c| c != mark)
}

/// `text` with each newline a line break, as remark-breaks turns them: the spaces and tabs before it go with it, and
/// the screen drops those after it at the start of the line.
fn push_lines(spans: &mut Vec<Inline>, text: &str) {
    let mut lines = text.split('\n').peekable();
    let mut first = true;
    while let Some(line) = lines.next() {
        let mut line = line.strip_suffix('\r').unwrap_or(line);
        if !first {
            spans.push(Inline::Break);
            line = line.trim_start_matches(css_space);
        }
        if lines.peek().is_some() {
            line = line.trim_end_matches([' ', '\t']);
        }
        first = false;
        push_text(spans, line);
    }
}

/// `text` as the screen shows it (`white-space: normal`): each run of spaces, tabs and newlines one space.
fn push_text(spans: &mut Vec<Inline>, text: &str) {
    if text.is_empty() {
        return;
    }
    if !matches!(spans.last(), Some(Inline::Text(_))) {
        spans.push(Inline::Text(String::with_capacity(text.len())));
    }
    let Some(Inline::Text(last)) = spans.last_mut() else {
        return;
    };
    for c in text.chars() {
        if !css_space(c) {
            last.push(c);
        } else if !last.ends_with(' ') {
            last.push(' ');
        }
    }
}

/// What CSS collapses as white space.
fn css_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r' | '\u{c}')
}

/// What a link opens, as gasho-web's `safeHref` (`components/ui/ai-response.tsx`) gives it: only http, https and
/// mailto, never with a user name or a password in it, normalized as the browser's URL parser writes it; a relative
/// reference (`/docs`, `#節`) as written. None when the text must not be a link.
pub fn safe_href(raw: &str) -> Option<String> {
    let value = raw.trim_matches(js_space);
    if value.is_empty() || value.chars().any(|c| matches!(c, '\0'..='\u{1f}' | '\u{7f}')) {
        return None;
    }
    let url = relative_base().join(value).ok()?;
    if is_relative(&url) {
        return Some(value.to_owned());
    }
    if !matches!(url.scheme(), "http" | "https" | "mailto") || !url.username().is_empty() || url.password().is_some() {
        return None;
    }
    Some(url.into())
}

/// Whether `href`, as [`safe_href`] gave it, leaves the page: not a relative reference, which opens nothing outside a
/// browser.
pub fn opens(href: &str) -> bool {
    relative_base().join(href).is_ok_and(|url| !is_relative(&url))
}

/// Where `href`, as [`safe_href`] gave it, goes, as gasho-web's card names it in a link's `title` (`hostOf`): its host
/// without `www.`, `email` for an address, and nothing for a relative reference.
pub fn host_of(href: &str) -> String {
    match relative_base().join(href) {
        Ok(url) if is_relative(&url) => String::new(),
        Ok(url) if url.scheme() == "mailto" => "email".to_owned(),
        Ok(url) => url
            .host_str()
            .map(|host| host.strip_prefix("www.").unwrap_or(host).to_owned())
            .unwrap_or_default(),
        Err(_) => String::new(),
    }
}

/// The origin gasho-web resolves a link against (`new URL(value, base)`), to tell a relative reference.
fn relative_base() -> &'static url::Url {
    static BASE: LazyLock<url::Url> = LazyLock::new(|| url::Url::parse("https://relative.invalid").expect("a URL"));
    &BASE
}

fn is_relative(url: &url::Url) -> bool {
    url.scheme() == "https" && url.host_str() == Some("relative.invalid") && url.port().is_none()
}

/// What JavaScript's `String.prototype.trim` takes off, and its `\s` matches.
pub fn js_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}'
    )
}

/// What ends a line for JavaScript's `.`, which matches anything else.
pub(crate) fn js_line_end(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// Whether an image of `blocks` is the one at `url`.
#[cfg(feature = "canary")]
pub fn shows_image(blocks: &[Block], url: &str) -> bool {
    fn in_line(spans: &[Inline], url: &str) -> bool {
        spans.iter().any(|span| match span {
            Inline::Image { url: of, .. } => of == url,
            Inline::Strong(spans) | Inline::Emphasis(spans) | Inline::Strike(spans) => in_line(spans, url),
            Inline::Link { label, .. } => in_line(label, url),
            Inline::Text(_) | Inline::Break | Inline::Code(_) => false,
        })
    }
    blocks.iter().any(|block| match block {
        Block::Heading { spans, .. } | Block::Paragraph(spans) => in_line(spans, url),
        Block::List(list) => list.items.iter().any(|item| shows_image(&item.blocks, url)),
        Block::Quote(blocks) => shows_image(blocks, url),
        Block::Table(table) => {
            let mut cells = table.head.iter().chain(table.rows.iter().flatten());
            cells.any(|cell| in_line(cell, url))
        }
        Block::CodeBlock { .. } | Block::Rule | Block::Html(_) => false,
    })
}

/// Each item of the lists of `blocks`, those in others too.
#[cfg(feature = "canary")]
fn each_item(blocks: &[Block], visit: &mut dyn FnMut(&ListItem)) {
    for block in blocks {
        match block {
            Block::List(list) => {
                for item in &list.items {
                    visit(item);
                    each_item(&item.blocks, visit);
                }
            }
            Block::Quote(blocks) => each_item(blocks, visit),
            _ => {}
        }
    }
}

/// Where the boxes of the tasks of `blocks` are in their text ([`ListItem::mark`]), in the order they are written.
#[cfg(feature = "canary")]
pub fn task_marks(blocks: &[Block]) -> Vec<usize> {
    let mut marks = Vec::new();
    each_item(blocks, &mut |item| marks.extend(item.mark));
    marks.sort_unstable();
    marks.dedup();
    marks
}

/// `blocks` with the task whose box is at `mark` checked, or not.
#[cfg(feature = "canary")]
pub fn with_task(blocks: &[Block], mark: usize, checked: bool) -> Vec<Block> {
    let again = |blocks: &[Block]| with_task(blocks, mark, checked);
    (blocks.iter())
        .map(|block| match block {
            Block::List(list) => Block::List(List {
                items: (list.items.iter())
                    .map(|item| ListItem {
                        checked: if item.mark == Some(mark) {
                            Some(checked)
                        } else {
                            item.checked
                        },
                        mark: item.mark,
                        blocks: again(&item.blocks),
                    })
                    .collect(),
                ..*list
            }),
            Block::Quote(blocks) => Block::Quote(again(blocks)),
            block => block.clone(),
        })
        .collect()
}

/// `blocks` with the URLs of their images and links that `image` and `link` have another for in their place.
#[cfg(feature = "canary")]
pub fn in_place(
    blocks: &[Block],
    image: &dyn Fn(&str) -> Option<String>,
    link: &dyn Fn(&str) -> Option<String>,
) -> Vec<Block> {
    let again = |blocks: &[Block]| in_place(blocks, image, link);
    let line = |spans: &[Inline]| in_place_in_line(spans, image, link);
    let row = |cells: &Vec<Vec<Inline>>| cells.iter().map(|cell| line(cell)).collect();
    (blocks.iter())
        .map(|block| match block {
            Block::Heading { level, spans } => Block::Heading {
                level: *level,
                spans: line(spans),
            },
            Block::Paragraph(spans) => Block::Paragraph(line(spans)),
            Block::List(list) => Block::List(List {
                items: (list.items.iter())
                    .map(|item| ListItem {
                        blocks: again(&item.blocks),
                        ..*item
                    })
                    .collect(),
                ..*list
            }),
            Block::Quote(blocks) => Block::Quote(again(blocks)),
            Block::Table(table) => Block::Table(Table {
                aligns: table.aligns.clone(),
                head: row(&table.head),
                rows: table.rows.iter().map(row).collect(),
            }),
            block @ (Block::CodeBlock { .. } | Block::Rule | Block::Html(_)) => block.clone(),
        })
        .collect()
}

#[cfg(feature = "canary")]
fn in_place_in_line(
    spans: &[Inline],
    image: &dyn Fn(&str) -> Option<String>,
    link: &dyn Fn(&str) -> Option<String>,
) -> Vec<Inline> {
    let again = |spans: &[Inline]| in_place_in_line(spans, image, link);
    (spans.iter())
        .map(|span| match span {
            Inline::Strong(spans) => Inline::Strong(again(spans)),
            Inline::Emphasis(spans) => Inline::Emphasis(again(spans)),
            Inline::Strike(spans) => Inline::Strike(again(spans)),
            Inline::Link { label, url } => Inline::Link {
                label: again(label),
                url: link(url).unwrap_or_else(|| url.clone()),
            },
            Inline::Image { alt, url } => Inline::Image {
                alt: alt.clone(),
                url: image(url).unwrap_or_else(|| url.clone()),
            },
            span @ (Inline::Text(_) | Inline::Break | Inline::Code(_)) => span.clone(),
        })
        .collect()
}

/// `url` as it is told from others: Markdown writes some of its letters in another way than its text has them.
#[cfg(feature = "canary")]
pub fn same_url(url: &str) -> String {
    url::Url::parse(url).map_or_else(|_| url.to_owned(), String::from)
}

/// What an image is shown as: `画像：` and its description, or its address when it has none (`ImageLink`).
pub fn image_label(alt: &str, url: &str) -> String {
    let shown = if alt.is_empty() {
        safe_href(url).unwrap_or_default()
    } else {
        alt.to_owned()
    };
    i18n::text_with("conversation-image-named", [("name", shown.into())])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_s_host_is_named_without_www_an_address_as_email_and_a_relative_one_not() {
        assert_eq!(host_of("https://www.example.com/a?b"), "example.com");
        assert_eq!(host_of("http://Docs.RS:8080/x"), "docs.rs");
        assert_eq!(host_of("mailto:me@example.com"), "email");
        assert_eq!(host_of("./notes.md"), "");
        assert_eq!(host_of("#top"), "");
    }

    /// 4rtofl/Gasho.GPUI#840: footnotes defined in one another are read as deep as quotes and lists are.
    #[test]
    fn footnotes_in_one_another_are_read_32_deep() {
        fn deep(nodes: &[mdast::Node]) -> usize {
            let of = |node: &mdast::Node| {
                let own = usize::from(matches!(node, mdast::Node::FootnoteDefinition(_)));
                own + node.children().map_or(0, |children| deep(children))
            };
            nodes.iter().map(of).max().unwrap_or(0)
        }
        let source = "[^a]: ".repeat(300) + "底";
        let Ok(mdast::Node::Root(root)) = ::markdown::to_mdast(&source, &ParseOptions::gfm()) else {
            panic!("it is read");
        };
        assert!(deep(&root.children) > DEEPEST);
        assert_eq!(deep(&shallow(root.children, 0)), DEEPEST);
    }

    #[test]
    fn markup_and_multibyte_characters_at_a_chunk_boundary_match_gfm() {
        for n in [62, 63, 64, 65, 127, 128] {
            for end in ["日本語🦀", "**bold**", " &amp; ", "\n# heading", "\0"] {
                let source = "a".repeat(n) + end;
                assert_eq!(
                    parse(&source, Html::Skip),
                    parse_gfm(&source, Html::Skip),
                    "{n} {end:?}"
                );
            }
        }
    }

    #[test]
    fn shortcuts_match_gfm() {
        for source in [
            "日本語。",
            "abc123",
            "\u{feff}先頭",
            "a\u{feff}b",
            "a &amp; b",
            "www.example.org",
            "```rs\nlet x = 1;\n```",
            "```\n\n```\n",
            "```rust\n\t行\n\n```",
            "```\n\0\n```",
            "```\n```\n\n```",
        ] {
            assert_eq!(parse(source, Html::Skip), parse_gfm(source, Html::Skip), "{source:?}");
        }
    }
}
