// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! The XML of a book (its package, its contents and its chapters) as a tree, read as far as it can be: many books have
//! chapters that are not well formed, or have the names of letters that HTML alone has.

use std::borrow::Cow;

use quick_xml::Reader;
use quick_xml::escape::{resolve_html5_entity, unescape_with};
use quick_xml::events::{BytesRef, BytesStart, Event};

/// How deep the elements of the tree go, which is walked by functions that call themselves. What is in deeper ones is
/// put in the last of them.
const MAX_DEPTH: usize = 100;
/// The elements of HTML that have nothing in them, and that HTML does not close.
const EMPTY: [&str; 8] = ["br", "col", "hr", "img", "input", "link", "meta", "wbr"];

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
}

impl Element {
    pub(super) fn attribute(&self, name: &str) -> Option<&str> {
        (self.attributes.iter())
            .find(|(attribute, _)| attribute == name)
            .map(|(_, value)| value.as_str())
    }

    /// Whether `word` is one of the words of the attribute `name`.
    pub(super) fn has_word(&self, name: &str, word: &str) -> bool {
        self.attribute(name)
            .is_some_and(|value| value.split_ascii_whitespace().any(|other| other == word))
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
        let mut text = String::new();
        self.write_text(&mut text);
        text.split_ascii_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// The text in it as it is written, for `pre`.
    pub(super) fn text_as_written(&self) -> String {
        let mut text = String::new();
        self.write_text(&mut text);
        text.replace('\r', "")
    }

    fn write_text(&self, text: &mut String) {
        for node in &self.children {
            match node {
                Node::Text(words) => text.push_str(words),
                Node::Element(element) => match element.name.as_str() {
                    "br" => text.push('\n'),
                    "rp" | "rt" => {}
                    _ => element.write_text(text),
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
    let mut reader = Reader::from_str(&text);
    let config = reader.config_mut();
    config.check_end_names = false;
    config.allow_unmatched_ends = true;
    config.allow_dangling_amp = true;
    let mut tree = Tree::default();
    let whole = loop {
        match reader.read_event() {
            Ok(Event::Start(tag)) => {
                let element = element(&tag);
                let empty = EMPTY.contains(&element.name.as_str());
                tree.open.push(element);
                if empty {
                    tree.close();
                }
            }
            Ok(Event::Empty(tag)) => {
                tree.open.push(element(&tag));
                tree.close();
            }
            Ok(Event::End(tag)) => tree.close_to(&tag.local_name().into_inner().to_ascii_lowercase()),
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

/// The text of a file of a book, which is in UTF-8 or UTF-16.
fn decoded(bytes: &[u8]) -> Cow<'_, str> {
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
        text => String::from_utf8_lossy(text),
    }
}

fn element(tag: &BytesStart) -> Element {
    let mut attributes = tag.html_attributes();
    attributes.with_checks(false);
    Element {
        name: tag.local_name().into_inner().to_ascii_lowercase(),
        attributes: attributes
            .flatten()
            .map(|attribute| {
                let value = match unescape_with(&attribute.value, resolve_html5_entity) {
                    Ok(value) => value.into_owned(),
                    Err(_) => attribute.value.to_string(),
                };
                (attribute.key.local_name().into_inner().to_ascii_lowercase(), value)
            })
            .collect(),
        children: Vec::new(),
    }
}

/// What `&…;` stands for; itself, when nothing is known by that name.
fn resolved(letter: &BytesRef) -> String {
    if let Ok(Some(c)) = letter.resolve_char_ref() {
        return c.into();
    }
    let name: &str = letter;
    match resolve_html5_entity(name) {
        Some(text) => text.to_owned(),
        None => format!("&{name};"),
    }
}

#[derive(Default)]
struct Tree {
    root: Element,
    /// The elements whose end is not read yet, each in the one before it.
    open: Vec<Element>,
}

impl Tree {
    /// The element that what is read next is in.
    fn innermost(&mut self) -> &mut Element {
        match self.open.len().min(MAX_DEPTH) {
            0 => &mut self.root,
            depth => &mut self.open[depth - 1],
        }
    }

    fn text(&mut self, text: &str) {
        let children = &mut self.innermost().children;
        if let Some(Node::Text(before)) = children.last_mut() {
            before.push_str(text);
        } else {
            children.push(Node::Text(text.to_owned()));
        }
    }

    fn close(&mut self) {
        let Some(closed) = self.open.pop() else {
            return;
        };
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
