// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The XML of a book (its package, its contents and its chapters) as a tree, read as far as it can be: many books have
//! chapters that are not well formed, or have the names of letters that HTML alone has.

use std::borrow::Cow;

use encoding_rs::{Encoding, WINDOWS_1252};
use quick_xml::Reader;
use quick_xml::escape::{resolve_html5_entity, unescape_with};
use quick_xml::events::{BytesRef, BytesStart, Event};
use quick_xml::name::QName;

/// How deep the elements of the tree go, which is walked by functions that call themselves. What is in deeper ones is
/// put in the last of them.
const MAX_DEPTH: usize = 100;
/// The elements of HTML that have nothing in them, and that HTML does not close.
const EMPTY: [&str; 9] = ["br", "col", "embed", "hr", "img", "input", "link", "meta", "wbr"];

#[derive(Debug)]
pub(super) enum Node {
    Element(Element),
    Text(String),
}

/// An element, its name and its attributes' in lower case and without their prefixes.
#[derive(Debug, Default)]
pub(super) struct Element {
    pub(super) name: String,
    attributes: Vec<(String, String)>,
    pub(super) children: Vec<Node>,
    /// An SVG as it is written, whose names are not all in lower case. Empty for others, and for one in another.
    pub(super) source: String,
    /// Where it starts in the file.
    start: usize,
}

impl Element {
    pub(super) fn attribute(&self, name: &str) -> Option<&str> {
        (self.attributes.iter())
            .find(|(attribute, _)| attribute == name)
            .map(|(_, value)| value.as_str())
    }

    /// Whether `word` is one of the words of the attribute `name`, whatever its prefix.
    pub(super) fn has_word(&self, name: &str, word: &str) -> bool {
        (self.attributes.iter())
            .filter(|(attribute, _)| attribute == name)
            .any(|(_, value)| value.split_ascii_whitespace().any(|other| other == word))
    }

    pub(super) fn elements(&self) -> impl Iterator<Item = &Element> {
        self.children.iter().filter_map(|node| match node {
            Node::Element(element) => Some(element),
            Node::Text(_) => None,
        })
    }

    /// The first element called `name` in this one, however deep.
    pub(super) fn find(&self, name: &str) -> Option<&Element> {
        self.elements().find_map(|element| {
            if element.name == name {
                Some(element)
            } else {
                element.find(name)
            }
        })
    }

    /// Every element called `name` in this one, however deep, in their order.
    pub(super) fn all(&self, name: &str) -> Vec<&Element> {
        let mut found = Vec::new();
        self.find_all(name, &mut found);
        found
    }

    fn find_all<'a>(&'a self, name: &str, found: &mut Vec<&'a Element>) {
        for element in self.elements() {
            if element.name == name {
                found.push(element);
            }
            element.find_all(name, found);
        }
    }

    /// The text in it on one line, without the readings of its kanji.
    pub(super) fn text(&self) -> String {
        self.on_one_line(None)
    }

    /// As [`Self::text`], with what its pictures are called where that does not say it.
    pub(super) fn label(&self) -> String {
        self.on_one_line(Some(&self.text()))
    }

    fn on_one_line(&self, beside_pictures: Option<&str>) -> String {
        let mut text = String::new();
        self.write_text(beside_pictures, &mut text);
        text.split_ascii_whitespace().collect::<Vec<_>>().join(" ")
    }

    fn write_text(&self, beside_pictures: Option<&str>, text: &mut String) {
        for node in &self.children {
            match node {
                Node::Text(words) => text.push_str(words),
                Node::Element(element) => match element.name.as_str() {
                    "br" => text.push('\n'),
                    // Nor a formula once more in TeX.
                    "annotation" | "annotation-xml" | "rp" | "rt" => {}
                    "img" => {
                        let alt = element.attribute("alt").unwrap_or_default().trim();
                        if beside_pictures.is_some_and(|words| !words.contains(alt)) {
                            text.push_str(alt);
                        }
                    }
                    _ => element.write_text(beside_pictures, text),
                },
            }
        }
    }
}

pub(super) struct Document {
    /// What the elements that are in no other are in.
    pub(super) root: Element,
    /// Whether it was read to its end.
    pub(super) whole: bool,
}

pub(super) fn parse(bytes: &[u8]) -> Document {
    let text = decoded(bytes);
    // A reader from `start` on, or from after the marks of the encoding there: it passes over one, and does not count it.
    let from = |start: usize| {
        let start = text.len() - text[start..].trim_start_matches('\u{feff}').len();
        let mut reader = Reader::from_str(&text[start..]);
        let config = reader.config_mut();
        config.check_end_names = false;
        config.allow_unmatched_ends = true;
        config.allow_dangling_amp = true;
        (reader, start)
    };
    // And where in the file it started.
    let (mut reader, mut began) = from(0);
    let mut tree = Tree {
        file: &text,
        read: began,
        ..Tree::default()
    };
    let whole = loop {
        let start = tree.read;
        let next = &text[start..];
        let passed = if is_sign(next) {
            tree.text("<");
            Some(1)
        } else {
            comment(next)
        };
        if let Some(passed) = passed {
            (reader, began) = from(start + passed);
            tree.read = began;
            continue;
        }
        let event = reader.read_event();
        tree.read = began + reader.buffer_position() as usize;
        match event {
            Ok(Event::Start(tag)) => {
                let element = element(&tag, start);
                let empty = EMPTY.contains(&element.name.as_str());
                tree.open(element);
                if empty {
                    tree.close();
                }
            }
            Ok(Event::Empty(tag)) => {
                tree.open(element(&tag, start));
                tree.close();
            }
            Ok(Event::End(tag)) => tree.close_to(&named(tag.name())),
            Ok(Event::Text(text)) => tree.text(&text),
            Ok(Event::CData(text)) => tree.text(&text),
            Ok(Event::GeneralRef(letter)) => tree.text(&resolved(&letter)),
            Ok(Event::Eof) => break true,
            Ok(_) => {}
            Err(_) => break false,
        }
    };
    while !tree.open.is_empty() {
        tree.close();
    }
    Document { root: tree.root, whole }
}

/// Whether `text` begins with a `<` of the text itself, as of `x < y`, which the page should have as `&lt;`: a browser
/// takes it for one where no name of HTML follows. Read as a tag, it would take the text up to the next `>` with it.
fn is_sign(text: &str) -> bool {
    text.strip_prefix('<').is_some_and(|after| {
        !after.starts_with(|c: char| c.is_ascii_alphabetic() || matches!(c, '/' | '!' | '?' | '_'))
    })
}

/// How long what `text` begins with is, where HTML takes it for a comment to the next `>`: `<?…>`, and `<!…>` that is
/// nothing it knows, as Word's `<![if …]>`. XML has other ends for them, and would find none.
fn comment(text: &str) -> Option<usize> {
    let is_known = |after: &str| {
        let is_type = (after.get(..7)).is_some_and(|name| name.eq_ignore_ascii_case("doctype"));
        is_type || after.starts_with("--") || after.starts_with("[CDATA[")
    };
    let is_one = text.starts_with("<?") || text.strip_prefix("<!").is_some_and(|after| !is_known(after));
    is_one.then(|| text.find('>').map_or(text.len(), |end| end + 1))
}

/// The text of a file of a book, which is in UTF-8 or UTF-16; or, in books older than their format, in what the file says
/// that it is in.
pub(super) fn decoded(bytes: &[u8]) -> Cow<'_, str> {
    let utf_16 = |unit: fn([u8; 2]) -> u16| {
        let units = bytes[2..].as_chunks::<2>().0;
        let text: String = char::decode_utf16(units.iter().map(|pair| unit(*pair)))
            .map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER))
            .collect();
        Cow::Owned(text)
    };
    match bytes {
        [0xfe, 0xff, ..] => utf_16(u16::from_be_bytes),
        [0xff, 0xfe, ..] => utf_16(u16::from_le_bytes),
        [0xef, 0xbb, 0xbf, text @ ..] => String::from_utf8_lossy(text),
        text => match (str::from_utf8(text), declared(text)) {
            (Ok(text), _) => text.into(),
            (Err(_), Some(encoding)) => encoding.decode_without_bom_handling(text).0,
            (Err(_), None) => String::from_utf8_lossy(text),
        },
    }
}

/// The encoding that the page `bytes` says it is in: `<?xml encoding="…"?>`, or `<meta charset="…">`.
fn declared(bytes: &[u8]) -> Option<&'static Encoding> {
    let start = String::from_utf8_lossy(&bytes[..bytes.len().min(1024)]);
    let label = ["encoding=", "charset="].iter().find_map(|name| {
        let (_, after) = start.split_once(name)?;
        (after.trim_start_matches(['"', '\'']))
            .split(['"', '\'', ' ', ';', '?', '/', '>'])
            .next()
    })?;
    // Not UTF-16, in which that would not be read.
    Encoding::for_label(label.as_bytes()).filter(|encoding| encoding.is_ascii_compatible())
}

/// The name of an element as [`Element`] has it. Word's `o:p`, which it has at the end of each paragraph, is no `p`, and
/// its `st1:address`, which it has around one in a text, no `address`.
fn named(name: QName) -> String {
    let is_of_word = (name.prefix()).is_some_and(|prefix| matches!(prefix.into_inner(), "o" | "st1"));
    let own = if is_of_word {
        name.into_inner()
    } else {
        name.local_name().into_inner()
    };
    own.to_ascii_lowercase()
}

fn element(tag: &BytesStart, start: usize) -> Element {
    let mut attributes = tag.html_attributes();
    attributes.with_checks(false);
    // Those without a prefix come first: the `type` of an `ol` is not its `epub:type`.
    let (own, others): (Vec<_>, Vec<_>) =
        (attributes.flatten()).partition(|attribute| attribute.key.prefix().is_none());
    Element {
        name: named(tag.name()),
        attributes: (own.into_iter().chain(others))
            .map(|attribute| {
                let value = match unescape_with(&attribute.value, resolve_html5_entity) {
                    Ok(value) => value.into_owned(),
                    Err(_) => attribute.value.to_string(),
                };
                (attribute.key.local_name().into_inner().to_ascii_lowercase(), value)
            })
            .collect(),
        children: Vec::new(),
        source: String::new(),
        start,
    }
}

/// Whether the element `open` ends where `next` starts right in it: HTML lets a page leave the ends of these out.
fn ends_at(open: &Element, next: &Element) -> bool {
    let is_link = |element: &Element| element.attribute("href").is_some();
    let (is_in_link, name) = (is_link(open) && !is_link(next), next.name.as_str());
    match open.name.as_str() {
        // A place in a link is in it.
        "a" => name == "a" && !is_in_link,
        "li" | "p" | "tr" => name == open.name,
        "dd" | "dt" => matches!(name, "dd" | "dt"),
        "head" => name == "body",
        "td" | "th" => matches!(name, "td" | "th" | "tr"),
        _ => false,
    }
}

/// What `&…;` stands for; itself, when nothing is known by that name.
fn resolved(letter: &BytesRef) -> String {
    if let Ok(Some(c)) = letter.resolve_char_ref() {
        // No letters in Unicode: HTML takes their numbers for those of Windows.
        return match c {
            '\u{80}'..='\u{9f}' => WINDOWS_1252.decode_without_bom_handling(&[c as u8]).0.into_owned(),
            _ => c.into(),
        };
    }
    let name: &str = letter;
    match resolve_html5_entity(name) {
        Some(text) => text.to_owned(),
        None => format!("&{name};"),
    }
}

#[derive(Default)]
struct Tree<'a> {
    file: &'a str,
    /// How much of the file is read.
    read: usize,
    root: Element,
    /// The elements whose end is not read yet, each in the one before it.
    open: Vec<Element>,
    /// How many of them are SVGs.
    drawings: usize,
}

impl Tree<'_> {
    /// The element that what is read next is in.
    fn innermost(&mut self) -> &mut Element {
        match self.open.len().min(MAX_DEPTH) {
            0 => &mut self.root,
            depth => &mut self.open[depth - 1],
        }
    }

    fn text(&mut self, text: &str) {
        // Where a word may be hyphenated, gpui would break it without a hyphen.
        let text = text.replace('\u{ad}', "");
        let children = &mut self.innermost().children;
        if let Some(Node::Text(before)) = children.last_mut() {
            before.push_str(&text);
        } else {
            children.push(Node::Text(text));
        }
    }

    fn open(&mut self, element: Element) {
        while self.open.last().is_some_and(|open| ends_at(open, &element)) {
            self.close();
        }
        self.drawings += usize::from(element.name == "svg");
        self.open.push(element);
    }

    fn close(&mut self) {
        let Some(mut closed) = self.open.pop() else {
            return;
        };
        if closed.name == "svg" {
            self.drawings -= 1;
            if self.drawings == 0 {
                closed.source = self.file.get(closed.start..self.read).unwrap_or_default().to_owned();
            }
        }
        // What is in a deeper one is in the innermost already.
        if self.open.len() < MAX_DEPTH || EMPTY.contains(&closed.name.as_str()) {
            self.innermost().children.push(Node::Element(closed));
        }
    }

    /// Closes the innermost element called `name`, and those in it that are not closed, as a browser does.
    fn close_to(&mut self, name: &str) {
        if let Some(at) = self.open.iter().rposition(|element| element.name == name) {
            while self.open.len() > at {
                self.close();
            }
        }
    }
}
