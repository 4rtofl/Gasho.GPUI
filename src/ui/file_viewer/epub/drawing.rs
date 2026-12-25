// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! A drawing of a book (SVG), written again to be drawn by itself. What draws it (usvg) opens the pictures an SVG leads
//! to as files of this computer, or of another that its name leads to: those of the book are put in it instead, and no
//! other is left. Nothing of the SVG is passed on as it is written, so that none is hidden in what is read otherwise.
//! Nor does it draw HTML, as which Mermaid writes the words of its diagrams: their words are put in its place.

use std::collections::{BTreeMap, HashMap};
use std::mem;

use gasho_gpui::attachment::base64_encode;
use quick_xml::Reader;
use quick_xml::escape::{escape, resolve_html5_entity, unescape_with};
use quick_xml::events::{BytesStart, Event};

use crate::ui::fonts::is_cjk;

/// The most the pictures in a drawing take together, in bytes.
const MAX_PICTURES: usize = 32 * 1024 * 1024;
const SVG: &str = "http://www.w3.org/2000/svg";
const XLINK: &str = "http://www.w3.org/1999/xlink";
/// What else a page has names for, which nothing is drawn by.
const OTHER: &str = "http://www.idpf.org/2007/ops";
/// How large the words in HTML are told to be, and how high a line of them is at most, as Mermaid has them.
const LETTER: f32 = 16.;
const LINE: f32 = 24.;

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
        outermost: None,
        prefixes: BTreeMap::from([(String::new(), SVG)]),
        room: MAX_PICTURES,
        switches: 0,
        html: None,
        picture,
    };
    loop {
        match reader.read_event() {
            // What is not closed is not drawn.
            Ok(Event::Eof) | Err(_) => return writer.end(),
            Ok(Event::Start(tag)) if writer.html.is_some() => writer.html_tag(tag.local_name().into_inner(), 1),
            Ok(Event::Empty(tag)) if writer.html.is_some() => writer.html_tag(tag.local_name().into_inner(), 0),
            Ok(Event::End(tag)) if writer.html.is_some() => writer.html_tag(tag.local_name().into_inner(), -1),
            Ok(Event::Start(tag)) if tag.local_name().into_inner() == "foreignObject" && writer.switches == 0 => {
                writer.html = Some(Html::of(&tag));
            }
            Ok(Event::Start(tag)) => {
                writer.switches += usize::from(tag.local_name().into_inner() == "switch");
                writer.tag(&tag, ">");
            }
            Ok(Event::Empty(tag)) => writer.tag(&tag, "/>"),
            Ok(Event::End(tag)) => {
                let is_switch = tag.local_name().into_inner() == "switch";
                writer.switches = writer.switches.saturating_sub(usize::from(is_switch));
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

/// The HTML in a box of a drawing (`foreignObject`).
struct Html {
    /// Where the box is, and how wide and high it is: 0 where that is not said in numbers.
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    /// The words in it, on the lines it has.
    words: String,
    /// How many elements the words read next are in, in the box.
    depth: usize,
}

impl Html {
    fn of(tag: &BytesStart) -> Self {
        let mut attributes = tag.html_attributes();
        attributes.with_checks(false);
        let attributes: Vec<(String, f32)> = (attributes.flatten())
            .filter_map(|attribute| {
                Some((
                    attribute.key.into_inner().to_owned(),
                    attribute.value.trim().parse().ok()?,
                ))
            })
            .collect();
        let number = |name: &str| (attributes.iter().find(|(own, _)| own == name)).map_or(0., |(_, number)| *number);
        Self {
            x: number("x"),
            y: number("y"),
            width: number("width"),
            height: number("height"),
            words: String::new(),
            depth: 0,
        }
    }

    /// Its words, on the lines they have; or on more, about as wide as the box, where it is high enough for them.
    fn lines(&self) -> Vec<String> {
        let lines: Vec<String> = (self.words.lines())
            .map(|line| line.split_ascii_whitespace().collect::<Vec<_>>().join(" "))
            .filter(|line| !line.trim().is_empty())
            .collect();
        let most = if self.height > 0. {
            (self.height / LINE).round() as usize
        } else {
            usize::MAX
        };
        if self.width <= 0. || most <= lines.len() {
            return lines;
        }
        // How wide they are is a guess: a line that is a little wider has room.
        let mut widest = self.width.max(LETTER) * 1.1;
        loop {
            let folded: Vec<String> = lines.iter().flat_map(|line| folded(line, widest)).collect();
            if folded.len() <= most {
                return folded;
            }
            widest *= 1.1;
        }
    }
}

/// `line` in parts, each about as wide as `widest` at most.
fn folded(line: &str, widest: f32) -> Vec<String> {
    let mut parts = Vec::new();
    let (mut part, mut wide) = (String::new(), 0.);
    for word in line.split_inclusive(|c: char| c == ' ' || is_cjk(c)) {
        let letters = word.trim_end().chars();
        let own: f32 = letters.map(|c| if is_cjk(c) { LETTER } else { 0.55 * LETTER }).sum();
        if wide > 0. && wide + own > widest {
            parts.push(mem::take(&mut part));
            wide = 0.;
        }
        part.push_str(word);
        wide += own;
        if word.ends_with(' ') {
            wide += 0.3 * LETTER;
        }
    }
    parts.push(part);
    parts
}

struct Writer<'a> {
    written: String,
    entities: HashMap<String, String>,
    /// The end of the attributes of the outermost element, once it is written, and the prefixes it says.
    outermost: Option<(usize, Vec<String>)>,
    /// What the names in the drawing begin with, and what that is of where the outermost element does not say so: the
    /// page the drawing is in may.
    prefixes: BTreeMap<String, &'static str>,
    /// How much more its pictures may take.
    room: usize,
    /// How many `switch` what is read is in. One has more for what draws no HTML.
    switches: usize,
    /// The HTML being read.
    html: Option<Html>,
    picture: &'a mut dyn FnMut(&str) -> Option<Vec<u8>>,
}

impl Writer<'_> {
    fn entity(&self, name: &str) -> Option<&str> {
        (self.entities.get(name).map(String::as_str)).or_else(|| resolve_html5_entity(name))
    }

    /// The drawing, with what its names begin with said.
    fn end(mut self) -> String {
        if let Some((at, own)) = self.outermost {
            let missing: String = (self.prefixes.iter())
                .filter(|(prefix, _)| !own.contains(prefix))
                .map(|(prefix, namespace)| {
                    let colon = if prefix.is_empty() { "" } else { ":" };
                    format!(r#" xmlns{colon}{prefix}="{namespace}""#)
                })
                .collect();
            self.written.insert_str(at, &missing);
        }
        self.written
    }

    fn text(&mut self, text: &str) {
        match &mut self.html {
            Some(html) => html
                .words
                .extend(text.chars().map(|c| if c.is_ascii_whitespace() { ' ' } else { c })),
            None => self.written.push_str(&escape(text)),
        }
    }

    /// Reads the tag of an element called `name` in HTML, which goes `deeper` by so much; and writes the words of the
    /// box, in the middle of it, where it is the box's end.
    fn html_tag(&mut self, name: &str, deeper: isize) {
        const LINES: [&str; 8] = ["br", "div", "h1", "h2", "h3", "li", "p", "tr"];
        let Some(html) = &mut self.html else {
            return;
        };
        if LINES.contains(&name) {
            html.words.push('\n');
        }
        // Nothing is in it, and HTML does not close it.
        if name == "br" {
            return;
        }
        let Some(depth) = html.depth.checked_add_signed(deeper) else {
            let Html {
                x, y, width, height, ..
            } = *html;
            let lines = html.lines();
            self.html = None;
            let high = if height > 0. {
                (height / lines.len() as f32).min(LINE)
            } else {
                LINE
            };
            for (i, line) in lines.iter().enumerate() {
                let (x, middle) = (x + width / 2., y + height / 2.);
                let y = middle + (i as f32 - (lines.len() - 1) as f32 / 2.) * high;
                let line = escape(line.trim());
                self.written.push_str(&format!(
                    r#"<text x="{x}" y="{y}" dy="0.35em" text-anchor="middle">{line}</text>"#
                ));
            }
            return;
        };
        html.depth = depth;
    }

    fn attribute(&mut self, name: &str, value: &str) {
        self.written.push(' ');
        self.written.push_str(name);
        self.written.push_str("=\"");
        self.text(value);
        self.written.push('"');
    }

    /// Notes what `name`, an element's or an attribute's, begins with.
    fn named(&mut self, name: &str, is_attribute: bool) {
        let Some((prefix, own)) = name.split_once(':') else {
            return;
        };
        let namespace = match own {
            _ if !is_attribute => SVG,
            "href" => XLINK,
            _ => OTHER,
        };
        let is_known = matches!(prefix, "" | "xml" | "xmlns");
        if !is_known && (namespace != OTHER || !self.prefixes.contains_key(prefix)) {
            self.prefixes.insert(prefix.to_owned(), namespace);
        }
    }

    /// Writes the start of an element, which `end` ends.
    fn tag(&mut self, tag: &BytesStart, end: &str) {
        self.written.push('<');
        self.written.push_str(tag.name().into_inner());
        self.named(tag.name().into_inner(), false);
        let is_picture = matches!(tag.local_name().into_inner(), "image" | "feImage");
        let mut names: Vec<&str> = Vec::new();
        let mut attributes = tag.html_attributes();
        attributes.with_checks(false);
        for attribute in attributes.flatten() {
            let name = attribute.key.into_inner();
            if names.contains(&name) {
                continue;
            }
            // What draws it knows no such feature, and would draw what draw.io has for that: that it cannot be drawn.
            if name == "requiredFeatures" && attribute.value.trim().ends_with("#Extensibility") {
                continue;
            }
            names.push(name);
            self.named(name, true);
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
        if self.outermost.is_none() {
            let own = (names.iter())
                .filter_map(|name| {
                    if *name == "xmlns" {
                        Some("")
                    } else {
                        name.strip_prefix("xmlns:")
                    }
                })
                .map(str::to_owned)
                .collect();
            self.outermost = Some((self.written.len(), own));
        }
        self.written.push_str(end);
    }
}
