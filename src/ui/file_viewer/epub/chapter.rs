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

use super::super::formats::extension;
use super::math::{self, Formula};
use super::xml::{Element, Node};
use crate::ui::conversation_pick::boundary;
use crate::ui::fonts::is_cjk;

/// The most text of a chapter, in bytes: more than a long novel, which some books have in one file.
const MAX_TEXT: usize = 4 * 1024 * 1024;
/// What a block, a table's cell, or a stretch of text set in one way counts for as text besides: each has its names in the
/// answer, whose length is limited (`reader.rs`).
const BLOCK_ROOM: usize = 16;
/// How deep lists and quotations are in each other. What is deeper is drawn as if it were in the last of them. The
/// answer is JSON, which serde_json reads 128 deep, and a list in a list takes five of them.
const MAX_NESTED: usize = 12;
const MAX_COLUMNS: usize = 100;
/// The most lines of a paragraph, items of a list, or blocks of a quotation in one part of a chapter ([`parted`]).
const MAX_LINES: usize = 40;

/// What a chapter is made of, in its order.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Flow {
    Block(Block),
    /// A picture, from the file `href` leads to.
    Picture {
        href: Option<String>,
        alt: String,
    },
    /// A drawing in the page: an SVG as it is written there.
    Drawing {
        svg: String,
        alt: String,
    },
    /// The place of this name, which is at what comes next.
    Anchor(String),
}

/// What the chapter `root` is made of, with those of its places whose names are in `wanted`; and whether it was cut for
/// its length. `is_letter` tells of where a picture is whether it is as small as a letter.
pub(super) fn flows(
    root: &Element,
    wanted: &HashSet<String>,
    is_letter: &mut dyn FnMut(&str) -> bool,
) -> (Vec<Flow>, bool) {
    let mut writer = Writer {
        wanted,
        is_letter,
        in_contents: false,
        quotes: 0,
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

/// `block` in parts to be drawn right under each other: a paragraph of many lines, as a book that was a text file has, a
/// long list, or a long quotation, as which a whole chapter may be written for its margins. Only what is in view is drawn
/// then.
pub(super) fn parted(block: Block) -> Vec<Block> {
    match block {
        Block::Paragraph(spans) => {
            let mut parts = vec![Vec::new()];
            let mut lines = 1;
            for span in spans {
                if matches!(span, Inline::Break) {
                    lines += 1;
                    if lines > MAX_LINES {
                        lines = 1;
                        parts.push(Vec::new());
                        continue;
                    }
                }
                parts.last_mut().expect("there is one").push(span);
            }
            parts.into_iter().map(Block::Paragraph).collect()
        }
        Block::List(mut list) => {
            let mut parts = Vec::new();
            while list.items.len() > MAX_LINES {
                let rest = list.items.split_off(MAX_LINES);
                let start = list.start.saturating_add(MAX_LINES as u32);
                let more = List {
                    items: rest,
                    start,
                    ..list
                };
                parts.push(Block::List(mem::replace(&mut list, more)));
            }
            parts.push(Block::List(list));
            parts
        }
        Block::Quote(mut blocks) => {
            let mut parts = Vec::new();
            while blocks.len() > MAX_LINES {
                let rest = blocks.split_off(MAX_LINES);
                parts.push(Block::Quote(mem::replace(&mut blocks, rest)));
            }
            parts.push(Block::Quote(blocks));
            parts
        }
        block => vec![block],
    }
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

impl Piece {
    /// Whether nothing of it is seen.
    fn is_blank(&self) -> bool {
        match self {
            Self::Text(text, _) => text.trim().is_empty(),
            Self::Break => true,
        }
    }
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
        self.pieces.iter().all(Piece::is_blank)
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
    is_letter: &'a mut dyn FnMut(&str) -> bool,
    /// Whether the text is in a table of contents, whose lines have no numbers but those written.
    in_contents: bool,
    /// How many quotations of `q` the text is in.
    quotes: usize,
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
            self.child(node, element, style);
        }
    }

    /// `node`, which is in `element`.
    fn child(&mut self, node: &Node, element: &Element, style: &Style) {
        match node {
            Node::Element(image) if image.name == "img" && self.stands_for_a_letter(image, element) => {
                self.anchors(image);
                self.text(alt(image), style);
            }
            node => self.node(node, style),
        }
    }

    /// Whether `image`, which is in `element`, is there for a letter that the fonts do not have: it is small, in a text,
    /// and said to be one; or the book calls it so.
    fn stands_for_a_letter(&mut self, image: &Element, element: &Element) -> bool {
        if alt(image).is_empty() || is_hidden(image) {
            return false;
        }
        // One that is not in the fonts may have a mark after it for its form.
        let mut letters = alt(image).chars().skip(1);
        let is_one = letters.all(|c| matches!(c, '\u{fe00}'..='\u{fe0f}' | '\u{e0100}'..='\u{e01ef}'));
        let is_written = |node: &Node| matches!(node, Node::Text(text) if !text.trim().is_empty());
        is_gaiji(element)
            || (is_one
                && (!self.line.is_blank() || element.children.iter().any(is_written))
                && image.attribute("src").is_some_and(|src| (self.is_letter)(src)))
    }

    fn node(&mut self, node: &Node, style: &Style) {
        match node {
            Node::Text(text) => self.text(text, style),
            Node::Element(element) => self.element(element, style),
        }
    }

    fn element(&mut self, element: &Element, style: &Style) {
        if is_hidden(element) {
            // The contents may lead to it, as to a heading that is there for them alone.
            self.anchors(element);
            return;
        }
        let name = element.name.as_str();
        let is_box = is_box(name) || element.has_word("role", "tab");
        if is_box {
            self.end_line();
        }
        self.anchors(element);
        // The number of a page of the printed book, in the middle of its text.
        if element.has_word("type", "pagebreak") || element.has_word("role", "doc-pagebreak") {
            return;
        }
        // As KaTeX, MathJax and MediaWiki write a formula: beside its MathML, which would be there twice, is what draws
        // it.
        let has_class = |class: &str| element.has_word("class", class);
        if (has_class("katex") || has_class("mwe-math-element") || name == "mjx-container")
            && let Some(math) = element.find("math")
        {
            return self.element(math, style);
        }
        match name {
            name if is_no_text(name) => {}
            "br" => self.line_break(),
            "hr" => self.block(Block::Rule),
            "img" => self.image(element, style),
            "svg" => self.drawing(element),
            "pre" => self.preformatted(element),
            "ruby" => self.ruby(element, style),
            "sup" => self.raised(element, style, math::superscript, '^'),
            "sub" => self.raised(element, style, math::subscript, '_'),
            "math" => self.formula(element, style),
            "embed" | "object" => self.object(element, style),
            "q" => self.quoted(element, style),
            // What is for a reader that knows the case's language, or for any other.
            "switch" => match element.find("default").or_else(|| element.find("case")) {
                Some(case) => self.children(case, style),
                None => self.children(element, style),
            },
            "nav" => {
                let outer = mem::replace(&mut self.in_contents, true);
                self.children(element, style);
                self.end_line();
                self.in_contents = outer;
            }
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                let outer = self.heading.replace(name.as_bytes()[1] - b'0');
                self.children(element, style);
                self.end_line();
                self.heading = outer;
            }
            "blockquote" if self.nested < MAX_NESTED => self.quotation(element, style),
            "menu" | "ol" | "ul" if self.nested < MAX_NESTED => self.list(element, style),
            "table" if self.nested < MAX_NESTED => self.table(element, style),
            "a" => match link_of(element) {
                Some(link) => self.children(element, &style.with(|style| style.link = Some(link.into()))),
                None if is_note(element) => self.raised(element, style, math::superscript, '^'),
                None => self.children(element, style),
            },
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
                self.end_lines_before();
                self.written.push(Flow::Anchor(anchor.to_owned()));
            }
        }
    }

    /// Ends the paragraph being written before its last line, as a place is at that one: some books have a chapter in a
    /// paragraph whose lines are parted by `br`.
    fn end_lines_before(&mut self) {
        let is_break = |piece: &Piece| matches!(piece, Piece::Break);
        let Some(at) = self.line.pieces.iter().rposition(is_break) else {
            return;
        };
        if self.line.pieces[..at].iter().all(Piece::is_blank) {
            return;
        }
        let last = Line {
            pieces: self.line.pieces.split_off(at + 1),
            space: self.line.space.take(),
        };
        self.end_line();
        self.line = last;
    }

    fn line_break(&mut self) {
        // The line that a picture was on ends with it.
        let is_picture = matches!(self.written.last(), Some(Flow::Picture { .. } | Flow::Drawing { .. }));
        if self.line.is_empty() && is_picture {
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
        self.room = self.room.saturating_sub(line.pieces.len() * BLOCK_ROOM);
        if line.is_blank() {
            let empty = empty_line();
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
        let alt = alt(element);
        if is_gaiji(element) && !alt.is_empty() {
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

    /// An SVG in the page. Of one that only lays pictures out, as covers are laid out, the pictures.
    fn drawing(&mut self, svg: &Element) {
        let (mut images, mut shapes) = (Vec::new(), false);
        drawn_in(svg, &mut images, &mut shapes);
        if shapes {
            self.end_line();
            self.flow(Flow::Drawing {
                svg: svg.source.clone(),
                alt: svg.find("title").map(Element::text).unwrap_or_default(),
            });
            return;
        }
        for image in images {
            self.picture(image.attribute("href"), "");
        }
    }

    /// Something of another kind: a picture; or, of what is not shown here, what the page has in its place.
    fn object(&mut self, element: &Element, style: &Style) {
        const PICTURES: [&str; 6] = ["gif", "jpeg", "jpg", "png", "svg", "webp"];
        let address = if element.name == "embed" { "src" } else { "data" };
        let data = element.attribute(address).unwrap_or_default();
        let is_picture = match element.attribute("type") {
            Some(kind) => kind.trim().starts_with("image/"),
            None => is_one_of(data, &PICTURES),
        };
        if is_picture && !data.is_empty() {
            self.picture(Some(data), &element.text());
        } else {
            self.children(element, style);
        }
    }

    /// A quotation in a text, whose marks the page does not have.
    fn quoted(&mut self, element: &Element, style: &Style) {
        let is_inner = self.quotes % 2 == 1;
        let [open, close] = match (element.text().contains(is_cjk), is_inner) {
            // 「」, and 『』 in them: they go with the words of the book, whatever language the screens are in, and so are
            // no text of `locales/`. Nor are the other marks written by their numbers below.
            (true, false) => ["\u{300c}", "\u{300d}"],
            (true, true) => ["\u{300e}", "\u{300f}"],
            (false, false) => ["“", "”"],
            (false, true) => ["‘", "’"],
        };
        self.quotes += 1;
        self.text(open, style);
        self.children(element, style);
        self.text(close, style);
        self.quotes -= 1;
    }

    fn formula(&mut self, element: &Element, style: &Style) {
        let is_apart = element.attribute("display") == Some("block");
        if is_apart {
            self.end_line();
        }
        match math::read(element) {
            Formula::Line(line) => self.text(&line, style),
            Formula::Source(source) => self.text(&source, &style.with(|style| style.code = true)),
        }
        if is_apart {
            self.end_line();
        }
    }

    fn preformatted(&mut self, element: &Element) {
        let mut code = String::new();
        self.write_code(element, &mut code);
        self.code(&code);
    }

    /// Adds the text in `element` to `code`, which ends at a picture; but one as small as a letter, as those that number
    /// its lines are, is there by its name.
    fn write_code(&mut self, element: &Element, code: &mut String) {
        for node in &element.children {
            let part = match node {
                Node::Text(text) => {
                    code.push_str(text);
                    continue;
                }
                Node::Element(part) => part,
            };
            // Its lines may be boxes, each of which is on its own.
            let is_line = is_box(&part.name) && !matches!(part.name.as_str(), "td" | "th");
            let end_line = |code: &mut String| {
                if is_line && !code.is_empty() && !code.ends_with('\n') {
                    code.push('\n');
                }
            };
            end_line(code);
            match part.name.as_str() {
                _ if is_hidden(part) => {}
                name if is_no_text(name) => {}
                "br" => code.push('\n'),
                "rp" | "rt" => {}
                "math" => {
                    let (Formula::Line(formula) | Formula::Source(formula)) = math::read(part);
                    code.push_str(&formula);
                }
                "img" => {
                    let (src, alt) = (part.attribute("src"), alt(part));
                    if !alt.is_empty() && src.is_some_and(|src| (self.is_letter)(src)) {
                        code.push_str(&format!("({alt})"));
                    } else {
                        self.code(&mem::take(code));
                        self.picture(src, alt);
                    }
                }
                _ => self.write_code(part, code),
            }
            end_line(code);
        }
    }

    fn code(&mut self, code: &str) {
        let code = code.replace("\r\n", "\n").replace('\r', "\n");
        let code = self.fitting(code.trim_matches('\n')).to_owned();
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
        self.ruby_base(element, style, &mut reading, true);
        self.reading(&mut reading, style);
    }

    /// Writes `reading`, that of the letters before it, which then is none.
    fn reading(&mut self, reading: &mut String, style: &Style) {
        // Dots beside the letters, which stress them: ・, 丶, ヽ and 、 among them.
        let is_stress = |c| {
            matches!(
                c,
                '\u{30fb}'
                    | '﹅'
                    | '﹆'
                    | '●'
                    | '○'
                    | '◎'
                    | '•'
                    | '◦'
                    | '▲'
                    | '△'
                    | '\u{4e36}'
                    | '\u{30fd}'
                    | '\u{3001}'
            )
        };
        if !reading.chars().all(is_stress) {
            self.line.space = None;
            self.text(&format!("\u{ff08}{reading}\u{ff09}"), style);
        }
        reading.clear();
    }

    /// Writes what the readings in `element` are of, and adds them to `reading`. Before letters without one, as the kana
    /// between kanji or after them, what is read by then is written. `is_empty` is whether the reading that comes after
    /// `element` is empty, or there is none.
    fn ruby_base(&mut self, element: &Element, style: &Style, reading: &mut String, mut is_empty: bool) {
        // The same at each of the nodes.
        let mut without: Vec<bool> = (element.children.iter().rev())
            .map(|node| match node {
                Node::Element(part) if part.name == "rt" => {
                    is_empty = part.text().trim().is_empty();
                    false
                }
                _ => is_empty,
            })
            .collect();
        without.reverse();
        let mut is_after_reading = false;
        for (node, without) in element.children.iter().zip(without) {
            // What parts a reading from what is after it is not of the text.
            if is_after_reading && matches!(node, Node::Text(text) if text.trim_ascii().is_empty()) {
                continue;
            }
            is_after_reading = matches!(node, Node::Element(part) if matches!(part.name.as_str(), "rp" | "rt" | "rtc"));
            if without && !reading.is_empty() {
                self.reading(reading, style);
            }
            match node {
                Node::Element(part) => match part.name.as_str() {
                    "rt" => reading.push_str(part.text().trim()),
                    "rtc" => (part.all("rt").iter()).for_each(|rt| reading.push_str(rt.text().trim())),
                    "rp" => {}
                    "rb" => self.ruby_base(part, style, reading, without),
                    _ => self.element(part, style),
                },
                Node::Text(text) => self.text(text, style),
            }
        }
    }

    /// A text above or below the line ([`math::beside`]): in parts, where a link out of the book is in it, or a picture.
    fn raised(&mut self, element: &Element, style: &Style, letter: fn(char) -> Option<char>, mark: char) {
        let raised = |text: &str| math::beside(text, letter, mark).filter(|raised| !raised.is_empty());
        let Some(whole) = raised(&element.text()) else {
            return self.children(element, style);
        };
        if !has_parts(element) {
            return self.text(&whole, style);
        }
        for node in &element.children {
            match node {
                Node::Text(text) => self.text(raised(text).as_deref().unwrap_or(text), style),
                Node::Element(part) if !is_picture(part) && raised(&part.text()).is_some() => match link_of(part) {
                    Some(link) => {
                        let style = style.with(|style| style.link = Some(link.into()));
                        self.raised(part, &style, letter, mark);
                    }
                    None => self.raised(part, style, letter, mark),
                },
                node => self.child(node, element, style),
            }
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

    /// A quotation, in parts where a picture is in it, or a place that is gone to.
    fn quotation(&mut self, element: &Element, style: &Style) {
        let mut blocks = Vec::new();
        for flow in self.apart(|writer| writer.children(element, style)) {
            if let Flow::Block(block) = flow {
                blocks.push(block);
                continue;
            }
            if !blocks.is_empty() {
                self.block(Block::Quote(mem::take(&mut blocks)));
            }
            self.written.push(flow);
        }
        if !blocks.is_empty() {
            self.block(Block::Quote(blocks));
        }
    }

    /// A list, in parts where a picture is in it: what is after the picture in its item is after the list, and the
    /// items after that one are in a list whose numbers go on. So are the items from one with a place that is gone to,
    /// and from one that the book gives another number than the next.
    fn list(&mut self, element: &Element, style: &Style) {
        let ordered = element.name == "ol" && !self.in_contents;
        let kind = ordered.then(|| element.attribute("type").unwrap_or("1"));
        let is_reversed = ordered && element.attribute("reversed").is_some();
        let first = element.attribute("start").and_then(|start| start.trim().parse().ok());
        let mut number: u32 = first.filter(|_| ordered).unwrap_or_else(|| {
            let is_item = |item: &&Element| item.name == "li" && !is_hidden(item);
            if is_reversed {
                element.elements().filter(is_item).count() as u32
            } else {
                1
            }
        });
        let step: i32 = if is_reversed { -1 } else { 1 };
        let mut start = number;
        let mut items: Vec<ListItem> = Vec::new();
        for node in &element.children {
            if self.cut {
                break;
            }
            let is_none = match node {
                Node::Text(text) => text.trim().is_empty(),
                Node::Element(element) => is_hidden(element),
            };
            if is_none {
                continue;
            }
            let own = match node {
                Node::Element(item) if item.name == "li" => Some(item),
                _ => None,
            };
            let given = own.filter(|_| ordered).and_then(|item| item.attribute("value"));
            let given = (given.and_then(|value| value.trim().parse::<u32>().ok())).filter(|given| *given != number);
            // The numbers of the app's lists only go up: where they go down, each item is a list.
            if given.is_some() || (is_reversed && own.is_some()) {
                self.items(kind, start, mem::take(&mut items));
                number = given.unwrap_or(number);
            }
            if items.is_empty() && ordered {
                start = number;
            }
            // A list right in a list, as many books write it, is of the item before it.
            let goes_on = matches!(node, Node::Element(list) if matches!(list.name.as_str(), "menu" | "ol" | "ul"));
            let flows = self.apart(|writer| writer.node(node, style));
            let mut checked = own.and_then(checked);
            let mut blocks = Vec::new();
            if goes_on {
                let Some(item) = items.pop() else {
                    self.written.extend(flows);
                    continue;
                };
                (checked, blocks) = (item.checked, item.blocks);
            }
            // What is between the items is one as well, but where there is nothing of it, as of the number of a page.
            let mut is_item = own.is_some();
            let mut parted = false;
            for flow in flows {
                match flow {
                    Flow::Block(block) if !parted => {
                        is_item = true;
                        blocks.push(block);
                    }
                    Flow::Anchor(_) if !parted => {
                        self.items(kind, start, mem::take(&mut items));
                        if ordered {
                            start = if goes_on {
                                number.saturating_add_signed(-step)
                            } else {
                                number
                            };
                        }
                        self.written.push(flow);
                    }
                    Flow::Block(_) | Flow::Anchor(_) => self.written.push(flow),
                    Flow::Picture { .. } | Flow::Drawing { .. } => {
                        // One that begins with it still has its number.
                        if !blocks.is_empty() || (ordered && own.is_some() && !parted) {
                            let blocks = mem::take(&mut blocks);
                            items.push(ListItem {
                                checked,
                                mark: None,
                                blocks,
                            });
                        }
                        self.items(kind, start, mem::take(&mut items));
                        self.written.push(flow);
                        parted = true;
                    }
                }
            }
            if !parted && (is_item || goes_on) {
                items.push(ListItem {
                    checked,
                    mark: None,
                    blocks,
                });
            }
            if is_item && !goes_on {
                number = number.saturating_add_signed(step);
            }
        }
        self.items(kind, start, items);
    }

    /// Writes `items`, those of an `ol` of the kind `kind` (its `type`), or of an `ul`.
    fn items(&mut self, kind: Option<&str>, start: u32, mut items: Vec<ListItem>) {
        if items.is_empty() {
            return;
        }
        // Its number is as high as a line, also where a picture is under it.
        for item in items.iter_mut().filter(|item| item.blocks.is_empty()) {
            item.blocks.push(empty_line());
        }
        // The lists of the app have numbers alone: a letter, which the text may speak of, is at the start of its item.
        let label = |number: u32| kind.and_then(|kind| lettered(number, kind));
        let ordered = kind.is_some() && label(start).is_none();
        if !ordered {
            for (number, item) in (start..).zip(&mut items) {
                let Some(label) = label(number) else {
                    break;
                };
                let label = Inline::Text(format!("{label}. "));
                match item.blocks.first_mut() {
                    Some(Block::Paragraph(spans)) => spans.insert(0, label),
                    _ => item.blocks.insert(0, Block::Paragraph(vec![label])),
                }
            }
        }
        self.room = self.room.saturating_sub(items.len() * BLOCK_ROOM);
        let is_paragraph = |block: &&Block| matches!(block, Block::Paragraph(_));
        let loose = (items.iter()).any(|item| item.blocks.iter().filter(is_paragraph).count() > 1);
        self.block(Block::List(List {
            ordered,
            start,
            loose,
            items,
        }));
    }

    /// A table. A row with a picture in it is out of the table, whose cells have lines alone: what is in its cells is drawn
    /// one after another, between the rows before it and those after it, which are under the same heading. So are the rows
    /// from one with a place that is gone to. A table of a single column only lays the page out, and is drawn as what is
    /// in it.
    fn table(&mut self, element: &Element, style: &Style) {
        let mut rows = Vec::new();
        rows_of(element, false, &mut rows);
        if rows.iter().all(|(row, _)| cells(row).count() < 2) {
            return self.children(element, style);
        }
        for caption in element.elements().filter(|part| part.name == "caption") {
            self.element(caption, style);
        }
        let mut table = Rows::default();
        // For each column, how many more rows the cell above goes on in.
        let mut spanned: Vec<usize> = Vec::new();
        // How many columns a cell begins in, or is before one that does: those that a cell only goes over are none.
        let mut columns: usize = 0;
        for (row, is_head) in rows {
            if self.cut {
                break;
            }
            let mut line: Vec<Vec<Inline>> = Vec::new();
            let mut parts: Vec<Vec<Flow>> = vec![self.apart(|writer| writer.anchors(row))];
            for cell in cells(row) {
                while spanned.get(line.len()).is_some_and(|rows| *rows > 0) {
                    spanned[line.len()] -= 1;
                    line.push(Vec::new());
                }
                let over = span(cell, "colspan").min(MAX_COLUMNS.saturating_sub(line.len()));
                columns = columns.max((line.len() + 1).min(MAX_COLUMNS));
                let rows = span(cell, "rowspan");
                let flows = self.apart(|writer| writer.element(cell, style));
                let mut text = Vec::new();
                for flow in &flows {
                    if let Flow::Block(block) = flow {
                        write_in_cell(block.clone(), &mut text);
                    }
                }
                parts.push(flows);
                if over == 0
                    && let Some(last) = line.last_mut()
                {
                    // There are no more columns.
                    if !last.is_empty() && !text.is_empty() {
                        last.push(Inline::Break);
                    }
                    last.append(&mut text);
                }
                for _ in 0..over {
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
            // One that only draws a line between the others, as TeX4ht has them, or is empty above them, is not seen.
            let is_rule = |flow: &Flow| matches!(flow, Flow::Block(Block::Rule));
            let is_unseen =
                line.iter().all(Vec::is_empty) && (table.head.is_none() || parts.iter().flatten().any(is_rule));
            let is_picture = |flow: &Flow| matches!(flow, Flow::Picture { .. } | Flow::Drawing { .. });
            if parts.iter().flatten().any(is_picture) {
                self.rows(&mut table, columns);
                self.written.extend(parts.into_iter().flatten());
            } else {
                let is_anchor = |flow: &Flow| matches!(flow, Flow::Anchor(_));
                let mut anchors = parts.into_iter().flatten().filter(is_anchor).peekable();
                if anchors.peek().is_some() && !table.rows.is_empty() {
                    self.rows(&mut table, columns);
                }
                self.written.extend(anchors);
                if is_unseen {
                    continue;
                }
                if table.head.is_none() && is_head {
                    table.head = Some(line);
                } else {
                    // Without a heading, that of the app's table is empty, and not drawn.
                    table.head = table.head.or(Some(Vec::new()));
                    table.rows.push(line);
                }
            }
        }
        self.rows(&mut table, columns);
    }

    /// Writes the rows of `table` that are not yet, which has `columns`.
    fn rows(&mut self, table: &mut Rows, columns: usize) {
        let Some(head) = &table.head else {
            return;
        };
        if table.rows.is_empty() && table.is_begun {
            return;
        }
        table.is_begun = true;
        let whole = |mut line: Vec<Vec<Inline>>| {
            line.resize(columns, Vec::new());
            line
        };
        self.block(Block::Table(Table {
            aligns: vec![None; columns],
            head: whole(head.clone()),
            rows: mem::take(&mut table.rows).into_iter().map(whole).collect(),
        }));
    }
}

/// A line that is left empty, which Markdown has no block for.
fn empty_line() -> Block {
    Block::Paragraph(vec![Inline::Text("\u{a0}".into())])
}

/// Whether the page has `element` not drawn: but for what a reader opens from the text, a note or the tabs that are not
/// open, which nothing does here.
fn is_hidden(element: &Element) -> bool {
    let is_none = |rule: &str| {
        rule.split_once(':').is_some_and(|(name, value)| {
            name.trim().eq_ignore_ascii_case("display") && value.trim().to_ascii_lowercase().starts_with("none")
        })
    };
    let is_undrawn = || (element.attribute("style")).is_some_and(|style| style.split(';').any(is_none));
    let is_opened = element.name == "aside" || element.has_word("role", "tabpanel");
    !is_opened && (element.attribute("hidden").is_some() || is_undrawn())
}

/// Whether the element `name` has nothing that is read as a text.
fn is_no_text(name: &str) -> bool {
    matches!(
        name,
        "audio" | "head" | "iframe" | "script" | "style" | "template" | "title" | "video"
    )
}

/// The rows of a table, as they are read.
#[derive(Default)]
struct Rows {
    head: Option<Vec<Vec<Inline>>>,
    /// Those under it that are not written yet.
    rows: Vec<Vec<Vec<Inline>>>,
    /// Whether it is written, with some of its rows or none.
    is_begun: bool,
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

/// The number `number` as an `ol` of the type `kind` has it: A, B, C, or I, II, III. None where that is a number.
fn lettered(number: u32, kind: &str) -> Option<String> {
    const NUMERALS: [(u32, &str); 13] = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    if !(1..4000).contains(&number) {
        return None;
    }
    let (mut rest, mut label) = (number, String::new());
    match kind {
        "A" | "a" => {
            while rest > 0 {
                rest -= 1;
                label.insert(0, char::from(b'A' + (rest % 26) as u8));
                rest /= 26;
            }
        }
        "I" | "i" => {
            for (value, letters) in NUMERALS {
                while rest >= value {
                    rest -= value;
                    label.push_str(letters);
                }
            }
        }
        _ => return None,
    }
    if kind.starts_with(|c: char| c.is_ascii_lowercase()) {
        label.make_ascii_lowercase();
    }
    Some(label)
}

/// The rows of the table `element`, and not those of a table in it, in the order they are shown in: the foot may be
/// written before the body. With each, whether it is a heading: in the `thead` (`is_head`), or of `th` alone, but for
/// what is over those of the rows, which may be empty.
fn rows_of<'a>(element: &'a Element, is_head: bool, rows: &mut Vec<(&'a Element, bool)>) {
    let is_foot = |part: &&Element| part.name == "tfoot";
    let (feet, others): (Vec<&Element>, Vec<&Element>) = element.elements().partition(is_foot);
    let is_blank = |cell: &&Element| cell.name == "td" && cell.text().trim().is_empty();
    let names_columns = |row: &Element| {
        let mut named = cells(row).skip_while(is_blank).peekable();
        named.peek().is_some() && named.all(|cell| cell.name == "th")
    };
    for part in others.into_iter().chain(feet) {
        match part.name.as_str() {
            "tr" => rows.push((part, is_head || names_columns(part))),
            "tbody" | "tfoot" | "thead" => rows_of(part, part.name == "thead", rows),
            _ => {}
        }
    }
}

/// Whether `href` is a file with one of `extensions`.
fn is_one_of(href: &str, extensions: &[&str]) -> bool {
    let path = href.split(['?', '#']).next().unwrap_or_default();
    extension(path).is_some_and(|extension| extensions.iter().any(|other| extension.eq_ignore_ascii_case(other)))
}

fn alt(image: &Element) -> &str {
    image.attribute("alt").unwrap_or_default().trim()
}

/// What `element` opens out of the book, where it is a link that does.
fn link_of(element: &Element) -> Option<String> {
    let href = element.attribute("href").filter(|_| element.name == "a");
    href.and_then(safe_href).filter(|link| opens(link))
}

/// Whether what is in `element` is more than its text: a link out of the book, or a picture.
fn has_parts(element: &Element) -> bool {
    (element.elements()).any(|part| is_picture(part) || link_of(part).is_some() || has_parts(part))
}

fn is_picture(element: &Element) -> bool {
    matches!(element.name.as_str(), "embed" | "img" | "object" | "svg")
}

/// Whether the link `element` is the number of a note, which the styles of many books raise.
fn is_note(element: &Element) -> bool {
    // Pandoc's, and InDesign's.
    const CLASSES: [&str; 3] = ["footnote-ref", "_idFootnoteLink", "_idEndnoteLink"];
    let leads_to_one = element.has_word("type", "noteref")
        || element.has_word("role", "doc-noteref")
        || CLASSES.iter().any(|class| element.has_word("class", class));
    // And not the words that the note is of: 1, a, iv.
    let is_number = |text: String| {
        let letters = || text.chars().filter(char::is_ascii_alphabetic);
        letters().count() <= 1 || letters().all(|c| matches!(c, 'i' | 'v' | 'x'))
    };
    leads_to_one && is_number(element.text())
}

/// Whether the task that `item`, or what is first in it, is of is done. None where it is no task.
fn checked(item: &Element) -> Option<bool> {
    let is_blank = |node: &&Node| matches!(node, Node::Text(text) if text.trim().is_empty());
    let Some(Node::Element(first)) = item.children.iter().find(|node| !is_blank(node)) else {
        return None;
    };
    match first.name.as_str() {
        "input" if first.attribute("type") == Some("checkbox") => Some(first.attribute("checked").is_some()),
        "div" | "label" | "p" | "span" => checked(first),
        _ => None,
    }
}

/// Whether the book calls what is in `element` a letter that the fonts do not have, drawn as a picture in the text.
fn is_gaiji(element: &Element) -> bool {
    (element.attribute("class").unwrap_or_default())
        .split_ascii_whitespace()
        .any(|class| class.starts_with("gaiji"))
}

/// What the SVG `element` draws: the pictures in it, and whether there is anything else.
fn drawn_in<'a>(element: &'a Element, images: &mut Vec<&'a Element>, shapes: &mut bool) {
    for part in element.elements() {
        match part.name.as_str() {
            "image" => images.push(part),
            "circle" | "ellipse" | "foreignobject" | "line" | "path" | "polygon" | "polyline" | "rect" | "text"
            | "use" => *shapes = true,
            // What others are drawn with.
            "clippath" | "defs" | "filter" | "marker" | "mask" | "pattern" | "symbol" => {}
            _ => drawn_in(part, images, shapes),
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
                    "\u{30fb}".into()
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
                line(cells.join(&Inline::Text("\u{3000}".into())));
            }
        }
        Block::Rule | Block::Html(_) => {}
    }
}
