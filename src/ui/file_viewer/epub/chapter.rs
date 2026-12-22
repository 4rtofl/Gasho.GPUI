// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A chapter of a book (XHTML) as the blocks a Markdown text is drawn by, and the pictures between them. The styles of
//! the book are not read: its text is drawn as the app's, across the page. The reading of kanji (`ruby`) is put after
//! them in brackets.

use std::collections::HashSet;
use std::mem;
use std::rc::Rc;

use gasho_gpui::markdown::{Block, Inline, List, ListItem, Table, opens, safe_href};

use super::xml::{Element, Node};
use crate::ui::conversation_pick::boundary;
use crate::ui::fonts::is_cjk;

/// The most text of a chapter, in bytes: as much as of a text file.
const MAX_TEXT: usize = 1024 * 1024;
/// What a block, or a table's cell, counts for as text, so that empty ones do not go on without end.
const BLOCK_ROOM: usize = 8;
/// How deep lists and quotations are in each other. What is deeper is drawn as if it were in the last of them. The
/// answer is JSON, which serde_json reads 128 deep, and a list in a list takes five of them.
const MAX_NESTED: usize = 12;
const MAX_COLUMNS: usize = 100;
/// The line between two others that is left empty, which Markdown has no block for.
const EMPTY_LINE: &str = "\u{a0}";

/// What a chapter is made of, in its order.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Flow {
    Block(Block),
    /// A picture, from the file `href` leads to.
    Picture {
        href: Option<String>,
        alt: String,
    },
    /// The place of this name, which is at what comes next.
    Anchor(String),
}

/// What the chapter `root` is made of, with those of its places whose names are in `wanted`; and whether it was cut for
/// its length.
pub(super) fn flows(root: &Element, wanted: &HashSet<String>) -> (Vec<Flow>, bool) {
    let mut writer = Writer {
        wanted,
        written: Vec::new(),
        line: Line::default(),
        heading: None,
        nested: 0,
        room: MAX_TEXT,
        cut: false,
    };
    writer.children(root, &Style::default());
    writer.end_line();
    (writer.written, writer.cut)
}

/// How a stretch of text is set.
#[derive(Debug, Clone, Default, PartialEq)]
struct Style {
    strong: bool,
    emphasis: bool,
    strike: bool,
    code: bool,
    link: Option<Rc<str>>,
}

impl Style {
    fn with(&self, change: impl FnOnce(&mut Style)) -> Style {
        let mut style = self.clone();
        change(&mut style);
        style
    }

    fn set(&self, text: String) -> Inline {
        let mut span = if self.code {
            Inline::Code(text)
        } else {
            Inline::Text(text)
        };
        if self.strike {
            span = Inline::Strike(vec![span]);
        }
        if self.emphasis {
            span = Inline::Emphasis(vec![span]);
        }
        if self.strong {
            span = Inline::Strong(vec![span]);
        }
        span
    }
}

enum Piece {
    Text(String, Style),
    Break,
}

/// The text of the paragraph being written.
#[derive(Default)]
struct Line {
    pieces: Vec<Piece>,
    /// The white space after the last piece: how it is set, and whether the line of the file ends in it.
    space: Option<(Style, bool)>,
}

impl Line {
    /// Adds `text`, its white space as one space, as a browser does; but where a line of the file ends between two
    /// letters of Japanese or Chinese, which are written without spaces, as none.
    fn text(&mut self, text: &str, style: &Style) {
        for c in text.chars() {
            if c.is_ascii_whitespace() {
                let ends = matches!(c, '\n' | '\r');
                match &mut self.space {
                    Some((_, ended)) => *ended |= ends,
                    None => self.space = Some((style.clone(), ends)),
                }
                continue;
            }
            if let Some((space, ended)) = self.space.take()
                && let Some(Piece::Text(before, _)) = self.pieces.last()
                && !(ended && is_cjk(c) && before.chars().next_back().is_some_and(is_cjk))
            {
                self.letter(' ', &space);
            }
            self.letter(c, style);
        }
    }

    fn letter(&mut self, c: char, style: &Style) {
        match self.pieces.last_mut() {
            Some(Piece::Text(text, last)) if last == style => text.push(c),
            _ => self.pieces.push(Piece::Text(c.into(), style.clone())),
        }
    }

    fn is_empty(&self) -> bool {
        self.pieces.is_empty()
    }

    /// Whether nothing of it is seen.
    fn is_blank(&self) -> bool {
        self.pieces.iter().all(|piece| match piece {
            Piece::Text(text, _) => text.trim().is_empty(),
            Piece::Break => true,
        })
    }

    /// Its text, without the line breaks at its ends.
    fn spans(mut self) -> Vec<Inline> {
        let is_break = |piece: &Piece| matches!(piece, Piece::Break);
        while self.pieces.last().is_some_and(is_break) {
            self.pieces.pop();
        }
        let mut spans: Vec<Inline> = Vec::new();
        for piece in self.pieces.into_iter().skip_while(is_break) {
            let (text, style) = match piece {
                Piece::Text(text, style) => (text, style),
                Piece::Break => {
                    spans.push(Inline::Break);
                    continue;
                }
            };
            let span = style.set(text);
            let Some(link) = style.link else {
                spans.push(span);
                continue;
            };
            match spans.last_mut() {
                Some(Inline::Link { label, url }) if url.as_str() == &*link => label.push(span),
                _ => spans.push(Inline::Link {
                    label: vec![span],
                    url: link.to_string(),
                }),
            }
        }
        spans
    }
}

struct Writer<'a> {
    wanted: &'a HashSet<String>,
    written: Vec<Flow>,
    line: Line,
    /// The level of the heading that the text is in.
    heading: Option<u8>,
    /// How many lists, quotations and tables the text is in.
    nested: usize,
    /// How much more text there may be, in bytes.
    room: usize,
    cut: bool,
}

impl Writer<'_> {
    fn children(&mut self, element: &Element, style: &Style) {
        for node in &element.children {
            if self.cut {
                return;
            }
            self.node(node, style);
        }
    }

    fn node(&mut self, node: &Node, style: &Style) {
        match node {
            Node::Text(text) => self.text(text, style),
            Node::Element(element) => self.element(element, style),
        }
    }

    fn element(&mut self, element: &Element, style: &Style) {
        if element.attribute("hidden").is_some() {
            return;
        }
        let name = element.name.as_str();
        let is_box = is_box(name);
        if is_box {
            self.end_line();
        }
        self.anchors(element);
        // The number of a page of the printed book, in the middle of its text.
        if element.has_word("type", "pagebreak") {
            return;
        }
        match name {
            "audio" | "head" | "iframe" | "script" | "style" | "template" | "title" | "video" => {}
            "br" => self.line_break(),
            "hr" => self.block(Block::Rule),
            "img" => self.image(element, style),
            "svg" => self.drawing(element),
            "pre" => self.preformatted(element),
            "ruby" => self.ruby(element, style),
            "sup" => self.raised(element, style, superscript),
            "sub" => self.raised(element, style, subscript),
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                let outer = self.heading.replace(name.as_bytes()[1] - b'0');
                self.children(element, style);
                self.end_line();
                self.heading = outer;
            }
            "blockquote" if self.nested < MAX_NESTED => self.quotation(element, style),
            "menu" | "ol" | "ul" if self.nested < MAX_NESTED => self.list(element, style),
            "table" if self.nested < MAX_NESTED => self.table(element, style),
            "a" => {
                let link = (element.attribute("href").and_then(safe_href)).filter(|link| opens(link));
                match link {
                    Some(link) => self.children(element, &style.with(|style| style.link = Some(link.into()))),
                    None => self.children(element, style),
                }
            }
            "b" | "dt" | "strong" => self.children(element, &style.with(|style| style.strong = true)),
            "cite" | "dfn" | "em" | "i" | "var" => self.children(element, &style.with(|style| style.emphasis = true)),
            "del" | "s" | "strike" => self.children(element, &style.with(|style| style.strike = true)),
            "code" | "kbd" | "samp" | "tt" => self.children(element, &style.with(|style| style.code = true)),
            _ => self.children(element, style),
        }
        if is_box {
            self.end_line();
        }
    }

    fn text(&mut self, text: &str, style: &Style) {
        let text = self.fitting(text);
        self.line.text(text, style);
    }

    /// As much of `text` as there is room for.
    fn fitting<'t>(&mut self, text: &'t str) -> &'t str {
        let fitting = &text[..boundary(text, self.room)];
        self.room -= fitting.len();
        self.cut |= fitting.len() < text.len();
        fitting
    }

    fn flow(&mut self, flow: Flow) {
        self.room = self.room.saturating_sub(BLOCK_ROOM);
        self.cut |= self.room == 0;
        self.written.push(flow);
    }

    fn block(&mut self, block: Block) {
        self.flow(Flow::Block(block));
    }

    fn anchors(&mut self, element: &Element) {
        let name = element.attribute("name").filter(|_| element.name == "a");
        for anchor in [element.attribute("id"), name].into_iter().flatten() {
            if self.wanted.contains(anchor) {
                self.written.push(Flow::Anchor(anchor.to_owned()));
            }
        }
    }

    fn line_break(&mut self) {
        // The line that a picture was on ends with it.
        if self.line.is_empty() && matches!(self.written.last(), Some(Flow::Picture { .. })) {
            return;
        }
        self.line.space = None;
        self.line.pieces.push(Piece::Break);
    }

    /// Ends the paragraph or the heading being written. An empty one between two others stays, as a novel has them
    /// between its scenes, but one alone.
    fn end_line(&mut self) {
        let line = mem::take(&mut self.line);
        if line.is_empty() {
            return;
        }
        if line.is_blank() {
            let empty = Block::Paragraph(vec![Inline::Text(EMPTY_LINE.into())]);
            let before = self.written.iter().rfind(|flow| !matches!(flow, Flow::Anchor(_)));
            if matches!(before, Some(Flow::Block(block)) if *block != empty) {
                self.block(empty);
            }
            return;
        }
        let spans = line.spans();
        self.block(match self.heading {
            Some(level) => Block::Heading { level, spans },
            None => Block::Paragraph(spans),
        });
    }

    fn image(&mut self, element: &Element, style: &Style) {
        let alt = element.attribute("alt").unwrap_or_default().trim();
        // A letter that the fonts do not have, drawn as a picture in the text.
        let is_letter = (element.attribute("class").unwrap_or_default())
            .split_ascii_whitespace()
            .any(|class| class.starts_with("gaiji"));
        if is_letter && !alt.is_empty() {
            self.text(alt, style);
        } else {
            self.picture(element.attribute("src"), alt);
        }
    }

    fn picture(&mut self, href: Option<&str>, alt: &str) {
        self.end_line();
        self.flow(Flow::Picture {
            href: href.map(str::to_owned),
            alt: alt.to_owned(),
        });
    }

    /// An SVG in the page: the pictures it lays out, as covers are laid out. Other drawings are not drawn.
    fn drawing(&mut self, svg: &Element) {
        let images = svg.all("image");
        for image in &images {
            self.picture(image.attribute("href"), "");
        }
        if images.is_empty() {
            let title = svg.find("title").map(Element::text).unwrap_or_default();
            self.picture(None, &title);
        }
    }

    fn preformatted(&mut self, element: &Element) {
        let text = element.text_as_written();
        let code = self.fitting(text.trim_matches('\n')).to_owned();
        if !code.is_empty() {
            self.block(Block::CodeBlock {
                lang: "text".into(),
                code,
                open: None,
            });
        }
    }

    /// Kanji, and after them their reading in brackets.
    fn ruby(&mut self, element: &Element, style: &Style) {
        let mut reading = String::new();
        self.ruby_base(element, style, &mut reading);
        // Dots beside the letters, which stress them.
        let is_stress = |c| {
            matches!(
                c,
                '・' | '﹅' | '﹆' | '●' | '○' | '◎' | '•' | '◦' | '▲' | '△' | '丶' | 'ヽ' | '、'
            )
        };
        if !reading.chars().all(is_stress) {
            self.text(&format!("（{reading}）"), style);
        }
    }

    /// Writes what the readings in `element` are of, and adds them to `reading`.
    fn ruby_base(&mut self, element: &Element, style: &Style, reading: &mut String) {
        for node in &element.children {
            match node {
                Node::Element(part) => match part.name.as_str() {
                    "rt" => reading.push_str(&part.text()),
                    "rtc" => part.all("rt").iter().for_each(|rt| reading.push_str(&rt.text())),
                    "rp" => {}
                    "rb" => self.ruby_base(part, style, reading),
                    _ => self.element(part, style),
                },
                Node::Text(text) => self.text(text, style),
            }
        }
    }

    /// A text above or below the line (`letter`), where Unicode has all of its letters there.
    fn raised(&mut self, element: &Element, style: &Style, letter: fn(char) -> Option<char>) {
        match element.text().chars().map(letter).collect::<Option<String>>() {
            Some(raised) if !raised.is_empty() => self.text(&raised, style),
            _ => self.children(element, style),
        }
    }

    /// What `write` writes, apart from what is written already.
    fn apart(&mut self, write: impl FnOnce(&mut Self)) -> Vec<Flow> {
        let before = mem::take(&mut self.written);
        self.nested += 1;
        write(self);
        self.end_line();
        self.nested -= 1;
        mem::replace(&mut self.written, before)
    }

    /// A quotation, in parts where a picture is in it.
    fn quotation(&mut self, element: &Element, style: &Style) {
        let mut blocks = Vec::new();
        for flow in self.apart(|writer| writer.children(element, style)) {
            match flow {
                Flow::Block(block) => blocks.push(block),
                Flow::Anchor(_) => self.written.push(flow),
                Flow::Picture { .. } => {
                    if !blocks.is_empty() {
                        self.block(Block::Quote(mem::take(&mut blocks)));
                    }
                    self.written.push(flow);
                }
            }
        }
        if !blocks.is_empty() {
            self.block(Block::Quote(blocks));
        }
    }

    /// A list, in parts where a picture is in it: what is after the picture in its item is after the list, and the
    /// items after that one are in a list whose numbers go on.
    fn list(&mut self, element: &Element, style: &Style) {
        let ordered = element.name == "ol";
        let first = element.attribute("start").and_then(|start| start.trim().parse().ok());
        let mut number: u32 = first.filter(|_| ordered).unwrap_or(1);
        let mut start = number;
        let mut items = Vec::new();
        for node in &element.children {
            if self.cut {
                break;
            }
            if matches!(node, Node::Text(text) if text.trim().is_empty()) {
                continue;
            }
            if items.is_empty() && ordered {
                start = number;
            }
            let mut blocks = Vec::new();
            let mut parted = false;
            for flow in self.apart(|writer| writer.node(node, style)) {
                match flow {
                    Flow::Block(block) if !parted => blocks.push(block),
                    Flow::Block(_) | Flow::Anchor(_) => self.written.push(flow),
                    Flow::Picture { .. } => {
                        if !blocks.is_empty() {
                            items.push(item(mem::take(&mut blocks)));
                        }
                        self.items(ordered, start, mem::take(&mut items));
                        self.written.push(flow);
                        parted = true;
                    }
                }
            }
            if !parted {
                items.push(item(blocks));
            }
            number = number.saturating_add(1);
        }
        self.items(ordered, start, items);
    }

    fn items(&mut self, ordered: bool, start: u32, items: Vec<ListItem>) {
        if items.is_empty() {
            return;
        }
        let is_paragraph = |block: &&Block| matches!(block, Block::Paragraph(_));
        let loose = (items.iter()).any(|item| item.blocks.iter().filter(is_paragraph).count() > 1);
        self.block(Block::List(List {
            ordered,
            start,
            loose,
            items,
        }));
    }

    /// A table, with the pictures in it after it. One of a single column only lays the page out, and is drawn as what
    /// is in it.
    fn table(&mut self, element: &Element, style: &Style) {
        let mut rows = Vec::new();
        rows_of(element, &mut rows);
        if rows.iter().all(|row| cells(row).count() < 2) {
            return self.children(element, style);
        }
        for caption in element.elements().filter(|part| part.name == "caption") {
            self.element(caption, style);
        }
        let mut table: Vec<Vec<Vec<Inline>>> = Vec::new();
        // For each column, how many more rows the cell above goes on in.
        let mut spanned: Vec<usize> = Vec::new();
        let mut pictures = Vec::new();
        for row in rows {
            if self.cut {
                break;
            }
            let mut line: Vec<Vec<Inline>> = Vec::new();
            for cell in cells(row) {
                while spanned.get(line.len()).is_some_and(|rows| *rows > 0) {
                    spanned[line.len()] -= 1;
                    line.push(Vec::new());
                }
                let columns = span(cell, "colspan").min(MAX_COLUMNS.saturating_sub(line.len()));
                let rows = span(cell, "rowspan");
                let mut text = Vec::new();
                for flow in self.apart(|writer| writer.element(cell, style)) {
                    match flow {
                        Flow::Block(block) => write_in_cell(block, &mut text),
                        Flow::Anchor(_) => self.written.push(flow),
                        Flow::Picture { .. } => pictures.push(flow),
                    }
                }
                for _ in 0..columns {
                    if spanned.len() == line.len() {
                        spanned.push(0);
                    }
                    spanned[line.len()] = rows - 1;
                    line.push(mem::take(&mut text));
                }
            }
            while line.len() < spanned.len() {
                spanned[line.len()] = spanned[line.len()].saturating_sub(1);
                line.push(Vec::new());
            }
            self.room = self.room.saturating_sub(line.len() * BLOCK_ROOM);
            self.cut |= self.room == 0;
            table.push(line);
        }
        let columns = spanned.len();
        for line in &mut table {
            line.resize(columns, Vec::new());
        }
        if !table.is_empty() {
            // Its first row, whether the book says that it is the heading or not.
            let head = table.remove(0);
            self.block(Block::Table(Table {
                aligns: vec![None; columns],
                head,
                rows: table,
            }));
        }
        self.written.append(&mut pictures);
    }
}

/// Whether the element `name` stands on lines of its own.
#[rustfmt::skip]
fn is_box(name: &str) -> bool {
    matches!(
        name,
        "address" | "article" | "aside" | "blockquote" | "body" | "caption" | "center" | "dd" | "details" | "dialog"
            | "div" | "dl" | "dt" | "fieldset" | "figcaption" | "figure" | "footer" | "form" | "h1" | "h2" | "h3" | "h4"
            | "h5" | "h6" | "header" | "hgroup" | "hr" | "html" | "legend" | "li" | "main" | "menu" | "nav" | "ol" | "p"
            | "pre" | "section" | "summary" | "table" | "tbody" | "td" | "tfoot" | "th" | "thead" | "tr" | "ul"
    )
}

fn item(blocks: Vec<Block>) -> ListItem {
    ListItem { checked: None, blocks }
}

/// The rows of the table `element`, and not those of a table in it.
fn rows_of<'a>(element: &'a Element, rows: &mut Vec<&'a Element>) {
    for part in element.elements() {
        match part.name.as_str() {
            "tr" => rows.push(part),
            "tbody" | "tfoot" | "thead" => rows_of(part, rows),
            _ => {}
        }
    }
}

fn cells(row: &Element) -> impl Iterator<Item = &Element> {
    row.elements().filter(|cell| matches!(cell.name.as_str(), "td" | "th"))
}

/// How many columns or rows `cell` goes over.
fn span(cell: &Element, attribute: &str) -> usize {
    cell.attribute(attribute)
        .and_then(|span| span.trim().parse().ok())
        .unwrap_or(1)
        .max(1)
}

/// Adds `block` to the text of a table's cell, which has lines and no blocks.
fn write_in_cell(block: Block, text: &mut Vec<Inline>) {
    let mut line = |spans: Vec<Inline>| {
        if !text.is_empty() && !spans.is_empty() {
            text.push(Inline::Break);
        }
        text.extend(spans);
    };
    match block {
        Block::Paragraph(spans) | Block::Heading { spans, .. } => line(spans),
        Block::CodeBlock { code, .. } => code.lines().for_each(|code| line(vec![Inline::Code(code.to_owned())])),
        Block::List(list) => {
            for (i, item) in list.items.into_iter().enumerate() {
                let mut spans = vec![Inline::Text(if list.ordered {
                    format!("{}. ", list.start as usize + i)
                } else {
                    "・".into()
                })];
                let mut words = Vec::new();
                item.blocks
                    .into_iter()
                    .for_each(|block| write_in_cell(block, &mut words));
                spans.append(&mut words);
                line(spans);
            }
        }
        Block::Quote(blocks) => blocks.into_iter().for_each(|block| write_in_cell(block, text)),
        Block::Table(table) => {
            for row in std::iter::once(table.head).chain(table.rows) {
                let cells: Vec<_> = row.into_iter().filter(|cell| !cell.is_empty()).collect();
                line(cells.join(&Inline::Text("　".into())));
            }
        }
        Block::Rule | Block::Html(_) => {}
    }
}

fn superscript(c: char) -> Option<char> {
    Some(match c {
        '0' => '⁰',
        '1' => '¹',
        '2' => '²',
        '3' => '³',
        '4'..='9' => char::from_u32('⁴' as u32 + c as u32 - '4' as u32)?,
        '+' => '⁺',
        '-' | '−' => '⁻',
        '=' => '⁼',
        '(' => '⁽',
        ')' => '⁾',
        'i' => 'ⁱ',
        'n' => 'ⁿ',
        _ => return None,
    })
}

fn subscript(c: char) -> Option<char> {
    Some(match c {
        '0'..='9' => char::from_u32('₀' as u32 + c as u32 - '0' as u32)?,
        '+' => '₊',
        '-' | '−' => '₋',
        '=' => '₌',
        '(' => '₍',
        ')' => '₎',
        _ => return None,
    })
}
