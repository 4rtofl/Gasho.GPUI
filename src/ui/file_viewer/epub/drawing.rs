// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A drawing of a book (SVG), written again to be drawn by itself. What draws it (usvg) opens the pictures an SVG leads
//! to as files of this computer, or of another that its name leads to: those of the book are put in it instead, and no
//! other is left. Nothing of the SVG is passed on as it is written, so that none is hidden in what is read otherwise.

use std::collections::HashMap;

use gasho_gpui::attachment::base64_encode;
use quick_xml::Reader;
use quick_xml::escape::{escape, resolve_html5_entity, unescape_with};
use quick_xml::events::{BytesStart, Event};

/// The most the pictures in a drawing take together, in bytes.
const MAX_PICTURES: usize = 32 * 1024 * 1024;
/// What the names in a drawing may begin with, which the page it is in may say alone.
const NAMESPACES: [(&str, &str); 4] = [
    ("xmlns", "http://www.w3.org/2000/svg"),
    ("xmlns:svg", "http://www.w3.org/2000/svg"),
    ("xmlns:xlink", "http://www.w3.org/1999/xlink"),
    ("xmlns:epub", "http://www.idpf.org/2007/ops"),
];

/// `svg` with the pictures it has from elsewhere in it, each as `picture` gives it for where it leads to: a PNG, a JPEG, a
/// GIF or a WebP. One it gives nothing for is left out.
pub(super) fn alone(svg: &str, picture: &mut dyn FnMut(&str) -> Option<Vec<u8>>) -> String {
    let mut reader = Reader::from_str(svg);
    let config = reader.config_mut();
    config.check_end_names = false;
    config.allow_unmatched_ends = true;
    config.allow_dangling_amp = true;
    let mut writer = Writer {
        written: String::with_capacity(svg.len()),
        entities: HashMap::new(),
        outermost: true,
        room: MAX_PICTURES,
        picture,
    };
    loop {
        match reader.read_event() {
            Ok(Event::Start(tag)) => writer.tag(&tag, ">"),
            Ok(Event::Empty(tag)) => writer.tag(&tag, "/>"),
            Ok(Event::End(tag)) => {
                writer.written.push_str("</");
                writer.written.push_str(tag.name().into_inner());
                writer.written.push('>');
            }
            Ok(Event::Text(text)) => writer.text(&text),
            Ok(Event::CData(text)) => writer.text(&text),
            Ok(Event::GeneralRef(letter)) => {
                let text = match letter.resolve_char_ref() {
                    Ok(Some(c)) => c.to_string(),
                    _ => writer.entity(&letter).unwrap_or_default().to_owned(),
                };
                writer.text(&text);
            }
            Ok(Event::DocType(declared)) => writer.entities = entities(&declared),
            // What is not closed is not drawn.
            Ok(Event::Eof) | Err(_) => return writer.written,
            Ok(Event::Comment(_) | Event::Decl(_) | Event::PI(_)) => {}
        }
    }
}

/// The names that `declared`, what the file says of its type, has for texts, as Adobe Illustrator writes its namespaces.
fn entities(declared: &str) -> HashMap<String, String> {
    (declared.split("<!ENTITY").skip(1))
        .filter_map(|entity| {
            let (name, value) = entity.trim_start().split_once(|c: char| c.is_ascii_whitespace())?;
            let value = value.trim_start();
            let quote = value.chars().next().filter(|c| matches!(c, '"' | '\''))?;
            let (value, _) = value[1..].split_once(quote)?;
            Some((name.to_owned(), value.to_owned()))
        })
        .collect()
}

struct Writer<'a> {
    written: String,
    entities: HashMap<String, String>,
    /// Whether no element is written yet.
    outermost: bool,
    /// How much more its pictures may take.
    room: usize,
    picture: &'a mut dyn FnMut(&str) -> Option<Vec<u8>>,
}

impl Writer<'_> {
    fn entity(&self, name: &str) -> Option<&str> {
        (self.entities.get(name).map(String::as_str)).or_else(|| resolve_html5_entity(name))
    }

    fn text(&mut self, text: &str) {
        self.written.push_str(&escape(text));
    }

    fn attribute(&mut self, name: &str, value: &str) {
        self.written.push(' ');
        self.written.push_str(name);
        self.written.push_str("=\"");
        self.text(value);
        self.written.push('"');
    }

    /// Writes the start of an element, which `end` ends.
    fn tag(&mut self, tag: &BytesStart, end: &str) {
        self.written.push('<');
        self.written.push_str(tag.name().into_inner());
        let is_picture = matches!(tag.local_name().into_inner(), "image" | "feImage");
        let mut names: Vec<&str> = Vec::new();
        let mut attributes = tag.html_attributes();
        attributes.with_checks(false);
        for attribute in attributes.flatten() {
            let name = attribute.key.into_inner();
            if names.contains(&name) {
                continue;
            }
            names.push(name);
            let value = match unescape_with(&attribute.value, |name| self.entity(name)) {
                Ok(value) => value.into_owned(),
                Err(_) => attribute.value.to_string(),
            };
            if !is_picture || attribute.key.local_name().into_inner() != "href" {
                self.attribute(name, &value);
            } else if let Some(bytes) = (self.picture)(&value).filter(|bytes| bytes.len() <= self.room)
                && let Ok(format) = image::guess_format(&bytes)
            {
                self.room -= bytes.len();
                let kind = format.to_mime_type();
                self.attribute(name, &format!("data:{kind};base64,{}", base64_encode(&bytes)));
            }
        }
        if self.outermost {
            self.outermost = false;
            for (name, namespace) in NAMESPACES {
                if !names.contains(&name) {
                    self.attribute(name, namespace);
                }
            }
        }
        self.written.push_str(end);
    }
}
